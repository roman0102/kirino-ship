use kirino_ship_core::{
    build_extension_payload, build_push_plan, export_payload_file,
    generate_github_actions_workflow, inspect_image_file, load_config, pack_all_channels,
    probe_butler, run_butler_push, run_preflight, save_config, scaffold_starter_config,
    serve_local_bridge, ButlerChannelPlan, ButlerProbe, ButlerPushOptions, ButlerPushResult,
    ImageDimensions, PackSummary, PreflightReport, ProjectPreset, ShipConfig, ShipExtensionPayload,
    DEFAULT_BRIDGE_PORT,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use tauri::{AppHandle, Emitter, State};

struct BridgeHandle {
    running: bool,
    port: u16,
    stop_flag: Option<Arc<AtomicBool>>,
    shared_payload: Option<Arc<RwLock<ShipExtensionPayload>>>,
}

struct AppState {
    bridge: Mutex<BridgeHandle>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            bridge: Mutex::new(BridgeHandle {
                running: false,
                port: DEFAULT_BRIDGE_PORT,
                stop_flag: None,
                shared_payload: None,
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeStatus {
    pub running: bool,
    pub port: u16,
    pub endpoint: String,
}

#[derive(Debug, Clone, Serialize)]
struct PushLogEvent {
    line: String,
}

#[derive(Debug, Clone, Serialize)]
struct PushDoneEvent {
    results: Vec<ButlerPushResult>,
    error: Option<String>,
}

fn base_dir_from_str(base_dir: &str) -> PathBuf {
    let trimmed = base_dir.trim();
    if trimmed.is_empty() {
        PathBuf::from(".")
    } else {
        PathBuf::from(trimmed)
    }
}

#[tauri::command]
fn load_ship_config_cmd(path: String) -> Result<ShipConfig, String> {
    load_config(Path::new(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_ship_config_cmd(path: String, config: ShipConfig) -> Result<(), String> {
    save_config(Path::new(&path), &config).map_err(|e| e.to_string())
}

#[tauri::command]
fn init_ship_config_cmd(
    dir: String,
    preset: ProjectPreset,
    itch_user: String,
    itch_project: String,
    title: String,
) -> Result<(String, ShipConfig), String> {
    let cfg = scaffold_starter_config(preset, &itch_user, &itch_project, &title);
    let out_path = Path::new(&dir).join("ship.toml");
    save_config(&out_path, &cfg).map_err(|e| e.to_string())?;
    Ok((out_path.display().to_string(), cfg))
}

#[tauri::command]
fn run_preflight_cmd(config: ShipConfig, base_dir: String) -> PreflightReport {
    run_preflight(&config, &base_dir_from_str(&base_dir))
}

#[tauri::command]
fn pack_channels_cmd(config: ShipConfig, base_dir: String) -> Result<PackSummary, String> {
    pack_all_channels(&config, &base_dir_from_str(&base_dir)).map_err(|e| e.to_string())
}

#[tauri::command]
fn probe_butler_cmd() -> ButlerProbe {
    probe_butler()
}

#[tauri::command]
fn build_push_plan_cmd(
    config: ShipConfig,
    base_dir: String,
    opts: ButlerPushOptions,
) -> Vec<ButlerChannelPlan> {
    build_push_plan(&config, &base_dir_from_str(&base_dir), &opts)
}

#[tauri::command]
fn start_butler_push_cmd(
    app: AppHandle,
    config: ShipConfig,
    base_dir: String,
    opts: ButlerPushOptions,
) -> Result<(), String> {
    let base = base_dir_from_str(&base_dir);
    std::thread::spawn(move || {
        let res = run_butler_push(&config, &base, &opts, |line| {
            let _ = app.emit(
                "kirino-ship://push-log",
                PushLogEvent {
                    line: line.to_string(),
                },
            );
        });
        match res {
            Ok(results) => {
                let _ = app.emit(
                    "kirino-ship://push-done",
                    PushDoneEvent {
                        results,
                        error: None,
                    },
                );
            }
            Err(err) => {
                let _ = app.emit(
                    "kirino-ship://push-done",
                    PushDoneEvent {
                        results: Vec::new(),
                        error: Some(err.to_string()),
                    },
                );
            }
        }
    });
    Ok(())
}

#[tauri::command]
fn export_payload_cmd(
    config: ShipConfig,
    base_dir: String,
    out_path: String,
) -> Result<ShipExtensionPayload, String> {
    export_payload_file(&config, &base_dir_from_str(&base_dir), Path::new(&out_path))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn generate_ci_workflow_cmd(config: ShipConfig) -> String {
    generate_github_actions_workflow(&config)
}

#[tauri::command]
fn write_ci_workflow_cmd(config: ShipConfig, out_path: String) -> Result<String, String> {
    let yaml = generate_github_actions_workflow(&config);
    let p = Path::new(&out_path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    fs::write(p, &yaml).map_err(|e| e.to_string())?;
    Ok(p.display().to_string())
}

#[tauri::command]
fn inspect_image_cmd(path: String) -> Result<ImageDimensions, String> {
    inspect_image_file(Path::new(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_bridge_status_cmd(state: State<'_, AppState>) -> Result<BridgeStatus, String> {
    let guard = state.bridge.lock().map_err(|_| "bridge lock poisoned")?;
    Ok(BridgeStatus {
        running: guard.running,
        port: guard.port,
        endpoint: format!("http://127.0.0.1:{}/payload", guard.port),
    })
}

#[tauri::command]
fn sync_local_bridge_cmd(
    state: State<'_, AppState>,
    config: ShipConfig,
    base_dir: String,
    enable: bool,
    port: Option<u16>,
) -> Result<BridgeStatus, String> {
    let target_port = port.unwrap_or(DEFAULT_BRIDGE_PORT);
    let mut guard = state.bridge.lock().map_err(|_| "bridge lock poisoned")?;

    if !enable {
        if let Some(flag) = guard.stop_flag.take() {
            flag.store(true, Ordering::Relaxed);
        }
        guard.running = false;
        guard.shared_payload = None;
        return Ok(BridgeStatus {
            running: false,
            port: guard.port,
            endpoint: format!("http://127.0.0.1:{}/payload", guard.port),
        });
    }

    let payload = build_extension_payload(&config, &base_dir_from_str(&base_dir))
        .map_err(|e| e.to_string())?;

    if guard.running && guard.port == target_port {
        if let Some(ref shared) = guard.shared_payload {
            if let Ok(mut w) = shared.write() {
                *w = payload;
            }
        }
        return Ok(BridgeStatus {
            running: true,
            port: guard.port,
            endpoint: format!("http://127.0.0.1:{}/payload", guard.port),
        });
    }

    if let Some(flag) = guard.stop_flag.take() {
        flag.store(true, Ordering::Relaxed);
    }

    let shared = Arc::new(RwLock::new(payload));
    let stop_flag = Arc::new(AtomicBool::new(false));
    let shared_clone = Arc::clone(&shared);
    let stop_clone = Arc::clone(&stop_flag);

    std::thread::spawn(move || {
        let _ = serve_local_bridge(target_port, shared_clone, stop_clone);
    });

    guard.running = true;
    guard.port = target_port;
    guard.stop_flag = Some(stop_flag);
    guard.shared_payload = Some(shared);

    Ok(BridgeStatus {
        running: true,
        port: target_port,
        endpoint: format!("http://127.0.0.1:{}/payload", target_port),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            load_ship_config_cmd,
            save_ship_config_cmd,
            init_ship_config_cmd,
            run_preflight_cmd,
            pack_channels_cmd,
            probe_butler_cmd,
            build_push_plan_cmd,
            start_butler_push_cmd,
            export_payload_cmd,
            generate_ci_workflow_cmd,
            write_ci_workflow_cmd,
            inspect_image_cmd,
            get_bridge_status_cmd,
            sync_local_bridge_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Kirino Ship");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_ci_workflow_from_starter_config() {
        let cfg = scaffold_starter_config(ProjectPreset::Tauri, "kirinogo", "kirino-go", "Kirino Go");
        let yaml = generate_ci_workflow_cmd(cfg);
        assert!(yaml.contains("kirinogo/kirino-go:windows-desktop"));
        assert!(yaml.contains("BUTLER_API_KEY"));
    }
}

use crate::config::{resolve_rel, ShipConfig, WrapMode};
use crate::packager::resolve_packed_artifact_path;
use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

pub const DEFAULT_BRIDGE_PORT: u16 = 47891;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeChannelGuide {
    pub channel: String,
    pub platform_label: String,
    pub display_name: String,
    pub recommended_filename: String,
    pub manual_web_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeStorePayload {
    pub title: String,
    pub tagline: String,
    pub tagline_chars: usize,
    pub classification: String,
    pub description_html: String,
    pub tags: Vec<String>,
    pub website_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeDevlogPayload {
    pub title: String,
    pub kind: String,
    pub body_markdown: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeAssetsPayload {
    pub cover_path: String,
    pub banner_path: String,
    pub screenshot_paths: Vec<String>,
}

/// Strictly-typed JSON payload consumed by the Kirino Ship Helper Chrome/Edge Extension.
/// Contains zero credentials or tokens — only store metadata & form copy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipExtensionPayload {
    pub schema_version: u32,
    pub generator: String,
    pub generated_at: String,
    pub itch_user: String,
    pub itch_project: String,
    pub version: String,
    pub store_page_url: String,
    pub edit_game_hint_url: String,
    pub store: BridgeStorePayload,
    pub devlog: BridgeDevlogPayload,
    pub assets: BridgeAssetsPayload,
    pub channels: Vec<BridgeChannelGuide>,
}

/// Compile a `ShipConfig` into the Chrome Extension payload JSON struct.
pub fn build_extension_payload(cfg: &ShipConfig, base_dir: &Path) -> Result<ShipExtensionPayload> {
    let description_html = cfg.resolve_description_html(base_dir)?;
    let devlog_md = cfg.resolve_devlog_markdown(base_dir)?;
    let tagline = cfg.store.tagline.trim().to_string();
    let tagline_chars = tagline.chars().count();

    let channels = cfg
        .channels
        .iter()
        .filter(|c| c.enabled)
        .map(|ch| {
            let artifact = if ch.wrap == WrapMode::None {
                resolve_rel(base_dir, &ch.source)
            } else {
                resolve_packed_artifact_path(cfg, base_dir, ch)
            };
            let recommended_filename = artifact
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(&ch.source)
                .to_string();
            BridgeChannelGuide {
                channel: ch.name.clone(),
                platform_label: ch.platform.itch_os_label().to_string(),
                display_name: if ch.display_name.trim().is_empty() {
                    ch.name.clone()
                } else {
                    ch.display_name.clone()
                },
                recommended_filename,
                manual_web_only: ch.manual_web_only,
            }
        })
        .collect();

    let resolve_opt = |raw: &str| {
        if raw.trim().is_empty() {
            String::new()
        } else {
            resolve_rel(base_dir, raw).display().to_string()
        }
    };

    Ok(ShipExtensionPayload {
        schema_version: 1,
        generator: format!("kirino-ship/{}", env!("CARGO_PKG_VERSION")),
        generated_at: Utc::now().to_rfc3339(),
        itch_user: cfg.itch_user.trim().to_string(),
        itch_project: cfg.itch_project.trim().to_string(),
        version: cfg.version.trim().to_string(),
        store_page_url: format!(
            "https://{}.itch.io/{}",
            cfg.itch_user.trim(),
            cfg.itch_project.trim()
        ),
        edit_game_hint_url: "https://itch.io/dashboard".to_string(),
        store: BridgeStorePayload {
            title: cfg.store.title.trim().to_string(),
            tagline,
            tagline_chars,
            classification: cfg.store.classification.trim().to_string(),
            description_html,
            tags: cfg.store.tags.clone(),
            website_url: cfg.store.website_url.trim().to_string(),
        },
        devlog: BridgeDevlogPayload {
            title: cfg.devlog.title.trim().to_string(),
            kind: cfg.devlog.kind.trim().to_string(),
            body_markdown: devlog_md,
        },
        assets: BridgeAssetsPayload {
            cover_path: resolve_opt(&cfg.assets.cover),
            banner_path: resolve_opt(&cfg.assets.banner),
            screenshot_paths: cfg
                .assets
                .screenshots
                .iter()
                .filter(|s| !s.trim().is_empty())
                .map(|s| resolve_opt(s))
                .collect(),
        },
        channels,
    })
}

/// Write `kirino-ship-payload.json` to disk for manual import into the Chrome Extension.
pub fn export_payload_file(
    cfg: &ShipConfig,
    base_dir: &Path,
    out_path: &Path,
) -> Result<ShipExtensionPayload> {
    let payload = build_extension_payload(cfg, base_dir)?;
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(&payload)?;
    fs::write(out_path, json)
        .with_context(|| format!("Failed to write payload JSON: {}", out_path.display()))?;
    Ok(payload)
}

#[derive(Debug, Clone)]
pub struct BridgeServerConfig {
    pub port: u16,
}

impl Default for BridgeServerConfig {
    fn default() -> Self {
        Self {
            port: DEFAULT_BRIDGE_PORT,
        }
    }
}

/// Run a lightweight, zero-dependency, read-only localhost HTTP server (`127.0.0.1:<port>`)
/// so the Chrome Extension can pull the latest payload in 1 click without file picking.
pub fn serve_local_bridge(
    port: u16,
    shared_payload: Arc<RwLock<ShipExtensionPayload>>,
    stop_flag: Arc<AtomicBool>,
) -> Result<()> {
    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr)
        .with_context(|| format!("Failed to bind Kirino Ship local bridge on {}", addr))?;
    listener.set_nonblocking(true)?;

    while !stop_flag.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let _ = handle_bridge_connection(&mut stream, &shared_payload);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(60));
            }
            Err(_) => {
                std::thread::sleep(Duration::from_millis(120));
            }
        }
    }
    Ok(())
}

fn handle_bridge_connection(
    stream: &mut std::net::TcpStream,
    shared_payload: &Arc<RwLock<ShipExtensionPayload>>,
) -> Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }
    let method = parts[0];
    let path = parts[1];

    let mut origin = String::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("Origin") {
                origin = v.trim().to_string();
            }
        }
    }

    let allow_origin = if origin.starts_with("chrome-extension://")
        || origin.starts_with("moz-extension://")
        || origin == "https://itch.io"
        || origin.starts_with("http://127.0.0.1")
        || origin.starts_with("http://localhost")
    {
        origin
    } else {
        "chrome-extension://*".to_string()
    };

    if method == "OPTIONS" {
        let resp = format!(
            "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: {}\r\nAccess-Control-Allow-Methods: GET, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            allow_origin
        );
        stream.write_all(resp.as_bytes())?;
        return Ok(());
    }

    if method != "GET" {
        write_json_response(stream, "405 Method Not Allowed", &allow_origin, r#"{"error":"method_not_allowed"}"#)?;
        return Ok(());
    }

    match path {
        "/health" => {
            let body = format!(
                r#"{{"ok":true,"service":"kirino-ship-bridge","version":"{}"}}"#,
                env!("CARGO_PKG_VERSION")
            );
            write_json_response(stream, "200 OK", &allow_origin, &body)?;
        }
        "/payload" => {
            let guard = shared_payload.read().map_err(|_| anyhow::anyhow!("poisoned lock"))?;
            let body = serde_json::to_string_pretty(&*guard)?;
            write_json_response(stream, "200 OK", &allow_origin, &body)?;
        }
        _ => {
            write_json_response(stream, "404 Not Found", &allow_origin, r#"{"error":"not_found"}"#)?;
        }
    }
    Ok(())
}

fn write_json_response(
    stream: &mut std::net::TcpStream,
    status: &str,
    allow_origin: &str,
    body: &str,
) -> Result<()> {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: {}\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        allow_origin,
        body.len(),
        body
    );
    stream.write_all(resp.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{scaffold_starter_config, ProjectPreset};
    use tempfile::TempDir;

    #[test]
    fn exports_clean_extension_payload_json() {
        let dir = TempDir::new().unwrap();
        let cfg = scaffold_starter_config(ProjectPreset::Tauri, "kirinogo", "kirino-go", "Kirino Go");
        let out = dir.path().join("kirino-ship-payload.json");
        let payload = export_payload_file(&cfg, dir.path(), &out).unwrap();
        assert_eq!(payload.itch_user, "kirinogo");
        assert_eq!(payload.channels.len(), 3);
        assert!(out.is_file());
    }
}

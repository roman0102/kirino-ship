use crate::config::{resolve_rel, ShipConfig, WrapMode};
use crate::packager::{pack_all_channels, resolve_packed_artifact_path};
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButlerProbe {
    pub installed: bool,
    pub binary_path: Option<String>,
    pub version: Option<String>,
    pub install_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButlerChannelPlan {
    pub channel: String,
    pub platform_label: String,
    pub display_name: String,
    pub target: String,
    pub artifact_path: String,
    pub artifact_exists: bool,
    pub manual_web_only: bool,
    pub args: Vec<String>,
    pub command_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButlerPushOptions {
    pub dry_run: bool,
    pub if_changed: bool,
    pub auto_pack: bool,
    pub channel_filter: Option<String>,
}

impl Default for ButlerPushOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            if_changed: true,
            auto_pack: true,
            channel_filter: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButlerPushResult {
    pub channel: String,
    pub target: String,
    pub exit_code: i32,
    pub success: bool,
    pub dry_run: bool,
    pub command_preview: String,
    pub logs: Vec<String>,
}

/// Probe whether official `butler` CLI is installed on the host machine.
pub fn probe_butler() -> ButlerProbe {
    let bin = if cfg!(windows) { "butler.exe" } else { "butler" };
    match Command::new(bin).arg("-V").output() {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let err_text = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let version = if !text.is_empty() {
                Some(text)
            } else if !err_text.is_empty() {
                Some(err_text)
            } else {
                Some("installed".into())
            };
            ButlerProbe {
                installed: true,
                binary_path: Some(bin.into()),
                version,
                install_url: "https://itch.io/docs/butler/installing.html".into(),
            }
        }
        _ => ButlerProbe {
            installed: false,
            binary_path: None,
            version: None,
            install_url: "https://itch.io/docs/butler/installing.html".into(),
        },
    }
}

/// Build deterministic `butler push` plans for all enabled channels (or a single filtered channel).
pub fn build_push_plan(
    cfg: &ShipConfig,
    base_dir: &Path,
    opts: &ButlerPushOptions,
) -> Vec<ButlerChannelPlan> {
    let base_target = cfg.itch_target();
    let version = cfg.version.trim().trim_start_matches('v').to_string();

    cfg.channels
        .iter()
        .filter(|c| c.enabled)
        .filter(|c| {
            opts.channel_filter
                .as_deref()
                .map(|f| f.is_empty() || c.name == f)
                .unwrap_or(true)
        })
        .map(|ch| {
            let artifact = if ch.wrap == WrapMode::None {
                resolve_rel(base_dir, &ch.source)
            } else {
                resolve_packed_artifact_path(cfg, base_dir, ch)
            };
            let artifact_str = artifact.display().to_string();
            let target = format!("{}:{}", base_target, ch.name);
            let mut args = vec![
                "push".to_string(),
                artifact_str.clone(),
                target.clone(),
                "--userversion".to_string(),
                version.clone(),
            ];
            if opts.if_changed {
                args.push("--if-changed".to_string());
            }
            if opts.dry_run {
                args.push("--dry-run".to_string());
            }
            let preview = format!(
                "butler {}",
                args.iter()
                    .map(|a| shell_quote(a))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            ButlerChannelPlan {
                channel: ch.name.clone(),
                platform_label: ch.platform.itch_os_label().to_string(),
                display_name: if ch.display_name.trim().is_empty() {
                    ch.name.clone()
                } else {
                    ch.display_name.clone()
                },
                target,
                artifact_path: artifact_str,
                artifact_exists: artifact.exists(),
                manual_web_only: ch.manual_web_only,
                args,
                command_preview: preview,
            }
        })
        .collect()
}

/// Execute `butler push` across planned channels, streaming output lines via `on_line`.
pub fn run_butler_push<F>(
    cfg: &ShipConfig,
    base_dir: &Path,
    opts: &ButlerPushOptions,
    mut on_line: F,
) -> Result<Vec<ButlerPushResult>>
where
    F: FnMut(&str),
{
    if opts.auto_pack {
        on_line("[kirino-ship] Running Auto-Pack for wrapped channels...");
        let summary = pack_all_channels(cfg, base_dir)?;
        for ch in &summary.channels {
            if ch.wrap_mode != WrapMode::None {
                on_line(&format!(
                    "[pack] {} -> {} ({})",
                    ch.channel, ch.output_path, ch.notes
                ));
            }
        }
    }

    let plans = build_push_plan(cfg, base_dir, opts);
    if plans.is_empty() {
        return Err(anyhow!("No enabled channels matched push options."));
    }

    let probe = probe_butler();
    if !probe.installed && !opts.dry_run {
        return Err(anyhow!(
            "butler CLI is not installed on PATH. Install from {} or use Copy Command mode.",
            probe.install_url
        ));
    }

    let mut results = Vec::new();
    for plan in plans {
        let mut logs = Vec::new();
        let header = format!("[push] {} -> {}", plan.channel, plan.target);
        on_line(&header);
        logs.push(header);

        if opts.dry_run && !probe.installed {
            let line = format!("[dry-run] Would execute: {}", plan.command_preview);
            on_line(&line);
            logs.push(line);
            results.push(ButlerPushResult {
                channel: plan.channel,
                target: plan.target,
                exit_code: 0,
                success: true,
                dry_run: true,
                command_preview: plan.command_preview,
                logs,
            });
            continue;
        }

        if !plan.artifact_exists {
            let msg = format!(
                "[error] Artifact missing for `{}`: {}",
                plan.channel, plan.artifact_path
            );
            on_line(&msg);
            logs.push(msg);
            results.push(ButlerPushResult {
                channel: plan.channel,
                target: plan.target,
                exit_code: 1,
                success: false,
                dry_run: opts.dry_run,
                command_preview: plan.command_preview,
                logs,
            });
            continue;
        }

        let bin = probe.binary_path.as_deref().unwrap_or("butler");
        let mut child = Command::new(bin)
            .args(&plan.args)
            .current_dir(base_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("Failed to spawn `{}`", bin))?;

        if let Some(stdout) = child.stdout.take() {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                on_line(&line);
                logs.push(line);
            }
        }
        if let Some(stderr) = child.stderr.take() {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let tagged = format!("[stderr] {}", line);
                on_line(&tagged);
                logs.push(tagged);
            }
        }

        let status = child.wait()?;
        let code = status.code().unwrap_or(-1);
        results.push(ButlerPushResult {
            channel: plan.channel,
            target: plan.target,
            exit_code: code,
            success: status.success(),
            dry_run: opts.dry_run,
            command_preview: plan.command_preview,
            logs,
        });
    }

    Ok(results)
}

/// Generate a complete, zero-touch `.github/workflows/ship-itch.yml` GitHub Actions workflow.
/// Users only need to add `BUTLER_API_KEY` to their repository Secrets once!
pub fn generate_github_actions_workflow(cfg: &ShipConfig) -> String {
    let target = cfg.itch_target();
    let release_repo = if cfg.github.release_repo.trim().is_empty() {
        "${{ github.repository }}".to_string()
    } else {
        cfg.github.release_repo.trim().to_string()
    };

    let mut push_steps = String::new();
    for ch in cfg.channels.iter().filter(|c| c.enabled) {
        let filename = Path::new(&ch.source)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&ch.source);
        if ch.wrap == WrapMode::LinuxAppimageItchZip {
            push_steps.push_str(&format!(
                r#"          # Auto-wrap Linux AppImage ({channel}) with .itch.toml + 0755 FUSE-fallback launcher
          if [ -f "release-assets/{filename}" ]; then
            mkdir -p stage-{channel}
            cp "release-assets/{filename}" "stage-{channel}/"
            chmod 0755 "stage-{channel}/{filename}"
            cat > "stage-{channel}/launch-app.sh" <<'LAUNCH'
#!/usr/bin/env sh
set -eu
DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
APPIMAGE="${{DIR}}/{filename}"
chmod +x "${{APPIMAGE}}" 2>/dev/null || true
if [ ! -e /dev/fuse ] || [ ! -r /dev/fuse ] || [ ! -w /dev/fuse ] || {{ ! command -v fusermount3 >/dev/null 2>&1 && ! command -v fusermount >/dev/null 2>&1; }}; then
  export APPIMAGE_EXTRACT_AND_RUN=1
fi
exec "${{APPIMAGE}}" "$@"
LAUNCH
            chmod 0755 "stage-{channel}/launch-app.sh"
            printf '[[actions]]\nname = "play"\npath = "launch-app.sh"\n' > "stage-{channel}/.itch.toml"
            butler push "stage-{channel}" "{target}:{channel}" --userversion "$VERSION" --if-changed
          fi
"#,
                channel = ch.name,
                filename = filename,
                target = target
            ));
        } else {
            push_steps.push_str(&format!(
                r#"          if [ -e "release-assets/{filename}" ]; then
            butler push "release-assets/{filename}" "{target}:{channel}" --userversion "$VERSION" --if-changed
          fi
"#,
                channel = ch.name,
                filename = filename,
                target = target
            ));
        }
    }

    format!(
        r#"# Generated by Kirino Ship (https://github.com/roman0102/kirino-ship)
# One-time setup: Add your itch.io API key as repository secret `BUTLER_API_KEY`
# (Generate at https://itch.io/user/settings/api-keys)
name: Ship to itch.io (butler)

on:
  release:
    types: [published]
  workflow_dispatch:
    inputs:
      tag:
        description: "Release tag to push (e.g. v0.8.0)"
        required: true
        type: string

jobs:
  push-itch:
    runs-on: ubuntu-latest
    steps:
      - name: Install official itch.io butler CLI
        run: |
          curl -fsSL -o butler.zip https://broth.itch.zone/butler/linux-amd64/LATEST/archive/default
          unzip -q butler.zip -d /usr/local/bin
          chmod +x /usr/local/bin/butler
          butler -V

      - name: Download release artifacts
        env:
          GH_TOKEN: ${{{{ secrets.GITHUB_TOKEN }}}}
        run: |
          TAG="${{{{ inputs.tag || github.event.release.tag_name }}}}"
          echo "TAG=$TAG" >> "$GITHUB_ENV"
          echo "VERSION=${{TAG#v}}" >> "$GITHUB_ENV"
          mkdir -p release-assets
          gh release download "$TAG" -R "{release_repo}" -D release-assets

      - name: Push all channels to {target}
        env:
          BUTLER_API_KEY: ${{{{ secrets.BUTLER_API_KEY }}}}
        run: |
          set -euo pipefail
{push_steps}
"#,
        release_repo = release_repo,
        target = target,
        push_steps = push_steps
    )
}

fn shell_quote(s: &str) -> String {
    if s.chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | ':' | '='))
    {
        s.to_string()
    } else {
        format!("\"{}\"", s.replace('"', "\\\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{scaffold_starter_config, ProjectPreset};
    use tempfile::TempDir;

    #[test]
    fn generates_versionless_butler_commands_and_ci_yaml() {
        let dir = TempDir::new().unwrap();
        let cfg = scaffold_starter_config(ProjectPreset::Tauri, "kirinogo", "kirino-go", "Kirino Go");
        let plan = build_push_plan(&cfg, dir.path(), &ButlerPushOptions::default());
        assert_eq!(plan.len(), 3);
        assert_eq!(plan[0].target, "kirinogo/kirino-go:windows-desktop");
        assert!(plan[0].command_preview.contains("--userversion 0.1.0"));
        assert!(plan[0].command_preview.contains("--if-changed"));

        let yaml = generate_github_actions_workflow(&cfg);
        assert!(yaml.contains("BUTLER_API_KEY"));
        assert!(yaml.contains("APPIMAGE_EXTRACT_AND_RUN=1"));
        assert!(yaml.contains("kirinogo/kirino-go:linux-appimage-desktop"));
    }
}

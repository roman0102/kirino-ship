use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use kirino_ship_core::{
    build_extension_payload, build_push_plan, export_payload_file,
    generate_github_actions_workflow, load_config, pack_all_channels, probe_butler,
    run_butler_push, run_preflight, save_config, scaffold_starter_config, serve_local_bridge,
    ButlerPushOptions, PreflightSeverity, ProjectPreset, DEFAULT_BRIDGE_PORT,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};

#[derive(Parser)]
#[command(
    name = "kirino-ship",
    version,
    about = "Kirino Ship — 100% Free & Local itch.io Preflight Auditor, Packager, Butler Auto-Pusher & Chrome Extension Bridge"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Copy, Clone, ValueEnum)]
enum CliPreset {
    Generic,
    Unity,
    Godot,
    Webgl,
    Tauri,
}

impl From<CliPreset> for ProjectPreset {
    fn from(value: CliPreset) -> Self {
        match value {
            CliPreset::Generic => ProjectPreset::Generic,
            CliPreset::Unity => ProjectPreset::Unity,
            CliPreset::Godot => ProjectPreset::Godot,
            CliPreset::Webgl => ProjectPreset::Webgl,
            CliPreset::Tauri => ProjectPreset::Tauri,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a new ship.toml manifest
    Init {
        /// Output directory (defaults to current directory)
        #[arg(default_value = ".")]
        dir: PathBuf,
        /// itch.io username
        #[arg(long, default_value = "your-itch-user")]
        user: String,
        /// itch.io game URL slug
        #[arg(long, default_value = "my-indie-game")]
        project: String,
        /// Store page display title
        #[arg(long, default_value = "My Indie Game")]
        title: String,
        /// Engine / packaging preset
        #[arg(long, value_enum, default_value_t = CliPreset::Generic)]
        preset: CliPreset,
    },
    /// Run S01-S14 pure-Rust itch.io preflight audit
    Check {
        /// Path to ship.toml
        #[arg(default_value = "ship.toml")]
        config: PathBuf,
        /// Emit machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Auto-wrap Linux AppImages (.itch.toml + 0755 FUSE fallback) & fix WebGL HTML5 ZIPs
    Pack {
        /// Path to ship.toml
        #[arg(default_value = "ship.toml")]
        config: PathBuf,
        /// Emit machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Push builds to itch.io via official butler CLI (or print copy-ready commands with --dry-run)
    Push {
        /// Path to ship.toml
        #[arg(default_value = "ship.toml")]
        config: PathBuf,
        /// Preview butler commands without uploading
        #[arg(long)]
        dry_run: bool,
        /// Push only a single named channel
        #[arg(long)]
        channel: Option<String>,
        /// Disable butler --if-changed optimization
        #[arg(long)]
        no_if_changed: bool,
        /// Skip auto-packing wrapped channels before pushing
        #[arg(long)]
        no_auto_pack: bool,
    },
    /// Export kirino-ship-payload.json for the Kirino Ship Helper Chrome/Edge Extension
    ExportPayload {
        /// Path to ship.toml
        #[arg(default_value = "ship.toml")]
        config: PathBuf,
        /// Output JSON path
        #[arg(long, default_value = "kirino-ship-payload.json")]
        out: PathBuf,
    },
    /// Generate a zero-touch GitHub Actions workflow (.github/workflows/ship-itch.yml)
    CiGen {
        /// Path to ship.toml
        #[arg(default_value = "ship.toml")]
        config: PathBuf,
        /// Destination workflow YAML path
        #[arg(long, default_value = ".github/workflows/ship-itch.yml")]
        out: PathBuf,
    },
    /// Start read-only localhost HTTP bridge (127.0.0.1) for 1-click Chrome Extension sync
    Bridge {
        /// Path to ship.toml
        #[arg(default_value = "ship.toml")]
        config: PathBuf,
        /// Localhost port (default 47891)
        #[arg(long, default_value_t = DEFAULT_BRIDGE_PORT)]
        port: u16,
    },
    /// Check local butler CLI availability
    ProbeButler,
}

fn config_base_dir(config_path: &Path) -> PathBuf {
    config_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf()
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init {
            dir,
            user,
            project,
            title,
            preset,
        } => {
            let out_path = dir.join("ship.toml");
            let cfg = scaffold_starter_config(preset.into(), &user, &project, &title);
            save_config(&out_path, &cfg)?;
            println!("Created {}", out_path.display());
            println!("Next: run `kirino-ship check {}`", out_path.display());
        }
        Commands::Check { config, json } => {
            let cfg = load_config(&config)?;
            let base = config_base_dir(&config);
            let report = run_preflight(&cfg, &base);
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "Kirino Ship Preflight — {} v{} (Tagline {}/{})",
                    report.project,
                    report.version,
                    report.summary.tagline_chars,
                    report.summary.tagline_limit
                );
                for f in &report.findings {
                    let badge = match f.severity {
                        PreflightSeverity::Pass => "PASS",
                        PreflightSeverity::Warn => "WARN",
                        PreflightSeverity::Error => "FAIL",
                    };
                    let ch = f
                        .channel
                        .as_deref()
                        .map(|c| format!(" [{}]", c))
                        .unwrap_or_default();
                    println!("  [{}] {}{} — {}", badge, f.code, ch, f.title);
                    if f.severity != PreflightSeverity::Pass {
                        println!("         {}", f.detail);
                    }
                }
                println!(
                    "Summary: {} passed, {} warnings, {} errors (shippable={})",
                    report.summary.passed,
                    report.summary.warnings,
                    report.summary.errors,
                    report.summary.shippable
                );
            }
            if !report.summary.shippable {
                std::process::exit(2);
            }
        }
        Commands::Pack { config, json } => {
            let cfg = load_config(&config)?;
            let base = config_base_dir(&config);
            let summary = pack_all_channels(&cfg, &base)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&summary)?);
            } else {
                println!("Kirino Ship Auto-Pack -> {}", summary.out_dir);
                for ch in &summary.channels {
                    println!(
                        "  [{}] {} ({:.2} MB) — {}",
                        ch.channel,
                        ch.output_path,
                        ch.size_bytes as f64 / (1024.0 * 1024.0),
                        ch.notes
                    );
                }
            }
        }
        Commands::Push {
            config,
            dry_run,
            channel,
            no_if_changed,
            no_auto_pack,
        } => {
            let cfg = load_config(&config)?;
            let base = config_base_dir(&config);
            let opts = ButlerPushOptions {
                dry_run,
                if_changed: !no_if_changed,
                auto_pack: !no_auto_pack,
                channel_filter: channel,
            };
            let probe = probe_butler();
            if dry_run && !probe.installed {
                if opts.auto_pack {
                    let _ = pack_all_channels(&cfg, &base);
                }
                let plans = build_push_plan(&cfg, &base, &opts);
                println!("Butler not installed locally — showing copy-ready push commands:");
                for p in plans {
                    println!("  # {} ({})", p.channel, p.display_name);
                    println!("  {}", p.command_preview);
                }
                return Ok(());
            }
            let results = run_butler_push(&cfg, &base, &opts, |line| println!("{}", line))?;
            let failed = results.iter().filter(|r| !r.success).count();
            if failed > 0 {
                anyhow::bail!("{} channel push(es) failed.", failed);
            }
        }
        Commands::ExportPayload { config, out } => {
            let cfg = load_config(&config)?;
            let base = config_base_dir(&config);
            let payload = export_payload_file(&cfg, &base, &out)?;
            println!(
                "Exported Chrome Extension payload -> {} ({} channels, tagline {}/100 chars)",
                out.display(),
                payload.channels.len(),
                payload.store.tagline_chars
            );
        }
        Commands::CiGen { config, out } => {
            let cfg = load_config(&config)?;
            let yaml = generate_github_actions_workflow(&cfg);
            if let Some(parent) = out.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            fs::write(&out, yaml)
                .with_context(|| format!("Failed to write workflow: {}", out.display()))?;
            println!("Generated GitHub Actions itch.io workflow -> {}", out.display());
            println!("Next: add secret `BUTLER_API_KEY` in GitHub Repo Settings -> Secrets -> Actions.");
        }
        Commands::Bridge { config, port } => {
            let cfg = load_config(&config)?;
            let base = config_base_dir(&config);
            let payload = build_extension_payload(&cfg, &base)?;
            let shared = Arc::new(RwLock::new(payload));
            let stop = Arc::new(AtomicBool::new(false));
            println!(
                "Kirino Ship Local Bridge listening on http://127.0.0.1:{} (Ctrl+C to stop)",
                port
            );
            println!("Open itch.io Edit Game / Devlog page and click Kirino Ship Helper extension.");
            serve_local_bridge(port, shared, stop)?;
        }
        Commands::ProbeButler => {
            let p = probe_butler();
            println!("{}", serde_json::to_string_pretty(&p)?);
        }
    }

    Ok(())
}

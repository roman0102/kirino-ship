use crate::config::{resolve_rel, ChannelPlatform, ShipConfig, WrapMode};
use crate::image_meta::inspect_image_file;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::path::Path;
use walkdir::WalkDir;
use zip::ZipArchive;

/// itch.io enforces a strict tagline length limit (~100 chars on the edit form).
pub const TAGLINE_HARD_LIMIT: usize = 100;
pub const TAGLINE_RECOMMENDED_LIMIT: usize = 85;
/// itch.io HTML5/WebGL default zip limits: 500 MB extracted / 1000 files.
pub const WEBGL_MAX_SIZE_BYTES: u64 = 500 * 1024 * 1024;
pub const WEBGL_MAX_FILE_COUNT: usize = 1000;
/// itch.io standard per-file upload cap without special request (1 GB).
pub const ITCH_STANDARD_MAX_FILE_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PreflightSeverity {
    Pass,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightFinding {
    pub code: String,
    pub severity: PreflightSeverity,
    pub title: String,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    pub auto_fixable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightSummary {
    pub total: usize,
    pub passed: usize,
    pub warnings: usize,
    pub errors: usize,
    pub shippable: bool,
    pub tagline_chars: usize,
    pub tagline_limit: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightReport {
    pub project: String,
    pub version: String,
    pub summary: PreflightSummary,
    pub findings: Vec<PreflightFinding>,
}

/// Run all 14 deterministic itch.io preflight checks (`S01`–`S14`) in pure Rust.
pub fn run_preflight(cfg: &ShipConfig, base_dir: &Path) -> PreflightReport {
    let mut findings = Vec::new();

    // S01: Tagline length & itch.io target sanity
    let tagline_chars = cfg.store.tagline.trim().chars().count();
    if cfg.itch_user.trim().is_empty() || cfg.itch_project.trim().is_empty() {
        findings.push(PreflightFinding {
            code: "S01".into(),
            severity: PreflightSeverity::Error,
            title: "Missing itch.io user or project slug".into(),
            detail: "Set `itch_user` and `itch_project` in ship.toml (e.g. `kirinogo` / `kirino-go`).".into(),
            channel: None,
            auto_fixable: false,
            fix_hint: Some("Fill itch.io username & URL slug in Step 1.".into()),
        });
    } else if tagline_chars == 0 {
        findings.push(PreflightFinding {
            code: "S01".into(),
            severity: PreflightSeverity::Error,
            title: "Short description (tagline) is empty".into(),
            detail: "itch.io cards rely on your short description for discovery.".into(),
            channel: None,
            auto_fixable: false,
            fix_hint: Some("Write a crisp pitch under 85 characters.".into()),
        });
    } else if tagline_chars > TAGLINE_HARD_LIMIT {
        findings.push(PreflightFinding {
            code: "S01".into(),
            severity: PreflightSeverity::Error,
            title: format!(
                "Tagline too long ({} / {} chars)",
                tagline_chars, TAGLINE_HARD_LIMIT
            ),
            detail: format!(
                "itch.io rejects or truncates taglines over {} characters. Current text exceeds by {} chars.",
                TAGLINE_HARD_LIMIT,
                tagline_chars - TAGLINE_HARD_LIMIT
            ),
            channel: None,
            auto_fixable: false,
            fix_hint: Some("Trim tagline to <= 85 characters so it fits cleanly on itch.io cards.".into()),
        });
    } else if tagline_chars > TAGLINE_RECOMMENDED_LIMIT {
        findings.push(PreflightFinding {
            code: "S01".into(),
            severity: PreflightSeverity::Warn,
            title: format!(
                "Tagline close to itch.io limit ({} / {} chars)",
                tagline_chars, TAGLINE_HARD_LIMIT
            ),
            detail: "Within itch.io's limit, though <= 85 chars prevents mobile card ellipsis.".into(),
            channel: None,
            auto_fixable: false,
            fix_hint: None,
        });
    } else {
        findings.push(PreflightFinding {
            code: "S01".into(),
            severity: PreflightSeverity::Pass,
            title: format!("Tagline length optimal ({} / {} chars)", tagline_chars, TAGLINE_HARD_LIMIT),
            detail: format!("Target `{}` ready with crisp card-safe tagline.", cfg.itch_target()),
            channel: None,
            auto_fixable: false,
            fix_hint: None,
        });
    }

    // S02: HTML description presence & forbidden tag scan
    match cfg.resolve_description_html(base_dir) {
        Err(err) => findings.push(PreflightFinding {
            code: "S02".into(),
            severity: PreflightSeverity::Error,
            title: "Description HTML file unreadable".into(),
            detail: err.to_string(),
            channel: None,
            auto_fixable: false,
            fix_hint: Some("Verify `description_html_file` path or paste inline HTML.".into()),
        }),
        Ok(html) => {
            let trimmed = html.trim();
            if trimmed.is_empty() {
                findings.push(PreflightFinding {
                    code: "S02".into(),
                    severity: PreflightSeverity::Warn,
                    title: "Store page description is empty".into(),
                    detail: "Add HTML copy so players understand features, controls, and platforms.".into(),
                    channel: None,
                    auto_fixable: false,
                    fix_hint: None,
                });
            } else {
                let lower = trimmed.to_ascii_lowercase();
                let mut disallowed = Vec::new();
                for tag in ["<script", "<iframe", "<style", "javascript:"] {
                    if lower.contains(tag) {
                        disallowed.push(tag);
                    }
                }
                if !disallowed.is_empty() {
                    findings.push(PreflightFinding {
                        code: "S02".into(),
                        severity: PreflightSeverity::Error,
                        title: "Disallowed HTML stripped by itch.io sanitizer".into(),
                        detail: format!(
                            "Found `{}` which itch.io automatically strips or rejects on save.",
                            disallowed.join(", ")
                        ),
                        channel: None,
                        auto_fixable: false,
                        fix_hint: Some("Remove <script>, <iframe>, <style>, and javascript: URLs.".into()),
                    });
                } else {
                    findings.push(PreflightFinding {
                        code: "S02".into(),
                        severity: PreflightSeverity::Pass,
                        title: format!("Store HTML description clean ({} chars)", trimmed.chars().count()),
                        detail: "No stripped tags (<script>/<iframe>/<style>) detected.".into(),
                        channel: None,
                        auto_fixable: false,
                        fix_hint: None,
                    });
                }
            }
        }
    }

    // S03: Cover image check (recommended 630x500, min 315x250, ratio ~1.26)
    if cfg.assets.cover.trim().is_empty() {
        findings.push(PreflightFinding {
            code: "S03".into(),
            severity: PreflightSeverity::Warn,
            title: "Cover image not configured".into(),
            detail: "itch.io recommends a 630x500 PNG/JPG/GIF cover image for browse listings.".into(),
            channel: None,
            auto_fixable: false,
            fix_hint: Some("Set `assets.cover` to a 630x500 image.".into()),
        });
    } else {
        let p = resolve_rel(base_dir, &cfg.assets.cover);
        if !p.exists() {
            findings.push(PreflightFinding {
                code: "S03".into(),
                severity: PreflightSeverity::Error,
                title: "Cover image file missing".into(),
                detail: format!("File not found: {}", p.display()),
                channel: None,
                auto_fixable: false,
                fix_hint: None,
            });
        } else {
            match inspect_image_file(&p) {
                Err(e) => findings.push(PreflightFinding {
                    code: "S03".into(),
                    severity: PreflightSeverity::Error,
                    title: "Cover image unreadable".into(),
                    detail: e.to_string(),
                    channel: None,
                    auto_fixable: false,
                    fix_hint: None,
                }),
                Ok(dim) => {
                    let ratio = dim.width as f64 / (dim.height.max(1) as f64);
                    if dim.width < 315 || dim.height < 250 {
                        findings.push(PreflightFinding {
                            code: "S03".into(),
                            severity: PreflightSeverity::Error,
                            title: format!("Cover image below minimum ({}x{})", dim.width, dim.height),
                            detail: "itch.io requires at least 315x250 (630x500 strongly recommended).".into(),
                            channel: None,
                            auto_fixable: false,
                            fix_hint: None,
                        });
                    } else if (ratio - 1.26).abs() > 0.12 {
                        findings.push(PreflightFinding {
                            code: "S03".into(),
                            severity: PreflightSeverity::Warn,
                            title: format!("Cover aspect ratio non-standard ({}x{})", dim.width, dim.height),
                            detail: format!("Aspect ratio {:.2}:1 will be cropped on itch.io cards (target 630x500 = 1.26:1).", ratio),
                            channel: None,
                            auto_fixable: false,
                            fix_hint: None,
                        });
                    } else {
                        findings.push(PreflightFinding {
                            code: "S03".into(),
                            severity: PreflightSeverity::Pass,
                            title: format!("Cover image verified ({}x{})", dim.width, dim.height),
                            detail: format!("{} ({:.1} KB) matches itch.io card aspect ratio.", cfg.assets.cover, dim.size_bytes as f64 / 1024.0),
                            channel: None,
                            auto_fixable: false,
                            fix_hint: None,
                        });
                    }
                }
            }
        }
    }

    // S04: Optional banner check
    if !cfg.assets.banner.trim().is_empty() {
        let p = resolve_rel(base_dir, &cfg.assets.banner);
        if !p.exists() {
            findings.push(PreflightFinding {
                code: "S04".into(),
                severity: PreflightSeverity::Warn,
                title: "Banner image file not found".into(),
                detail: format!("Configured banner missing: {}", p.display()),
                channel: None,
                auto_fixable: false,
                fix_hint: None,
            });
        } else if let Ok(dim) = inspect_image_file(&p) {
            let sev = if dim.width > 1600 || dim.height > 600 {
                PreflightSeverity::Warn
            } else {
                PreflightSeverity::Pass
            };
            findings.push(PreflightFinding {
                code: "S04".into(),
                severity: sev,
                title: format!("Banner image ({}x{})", dim.width, dim.height),
                detail: if sev == PreflightSeverity::Pass {
                    "Clean page header dimensions (itch.io sweet spot: 960x280).".into()
                } else {
                    "Banner is very tall/wide; itch.io recommends 960x280 so content stays above the fold.".into()
                },
                channel: None,
                auto_fixable: false,
                fix_hint: None,
            });
        }
    }

    // S05: Screenshots count & readability
    let mut valid_shots = 0usize;
    let mut missing_shots = Vec::new();
    for s in &cfg.assets.screenshots {
        if s.trim().is_empty() {
            continue;
        }
        let p = resolve_rel(base_dir, s);
        if p.exists() && inspect_image_file(&p).is_ok() {
            valid_shots += 1;
        } else {
            missing_shots.push(s.clone());
        }
    }
    if !missing_shots.is_empty() {
        findings.push(PreflightFinding {
            code: "S05".into(),
            severity: PreflightSeverity::Error,
            title: format!("{} screenshot file(s) missing or invalid", missing_shots.len()),
            detail: format!("Check paths: {}", missing_shots.join(", ")),
            channel: None,
            auto_fixable: false,
            fix_hint: None,
        });
    } else if valid_shots < 3 {
        findings.push(PreflightFinding {
            code: "S05".into(),
            severity: PreflightSeverity::Warn,
            title: format!("Only {} screenshot(s) attached (3+ recommended)", valid_shots),
            detail: "itch.io store pages convert best with 3–6 crisp gameplay/UI screenshots.".into(),
            channel: None,
            auto_fixable: false,
            fix_hint: None,
        });
    } else {
        findings.push(PreflightFinding {
            code: "S05".into(),
            severity: PreflightSeverity::Pass,
            title: format!("{} verified screenshot(s) ready", valid_shots),
            detail: "All screenshot headers decoded cleanly.".into(),
            channel: None,
            auto_fixable: false,
            fix_hint: None,
        });
    }

    // S12: Devlog completeness
    match cfg.resolve_devlog_markdown(base_dir) {
        Err(e) => findings.push(PreflightFinding {
            code: "S12".into(),
            severity: PreflightSeverity::Error,
            title: "Devlog markdown file unreadable".into(),
            detail: e.to_string(),
            channel: None,
            auto_fixable: false,
            fix_hint: None,
        }),
        Ok(body) => {
            if cfg.devlog.title.trim().is_empty() || body.trim().is_empty() {
                findings.push(PreflightFinding {
                    code: "S12".into(),
                    severity: PreflightSeverity::Warn,
                    title: "Devlog draft incomplete (optional)".into(),
                    detail: "Posting a Major Update Devlog notifies all itch.io followers automatically.".into(),
                    channel: None,
                    auto_fixable: false,
                    fix_hint: None,
                });
            } else {
                findings.push(PreflightFinding {
                    code: "S12".into(),
                    severity: PreflightSeverity::Pass,
                    title: format!("Devlog ready ({})", cfg.devlog.kind),
                    detail: format!("\"{}\" ({} chars)", cfg.devlog.title.trim(), body.trim().chars().count()),
                    channel: None,
                    auto_fixable: false,
                    fix_hint: None,
                });
            }
        }
    }

    // Channel-level checks (S06-S11, S13, S14)
    let enabled_channels: Vec<_> = cfg.channels.iter().filter(|c| c.enabled).collect();
    if enabled_channels.is_empty() {
        findings.push(PreflightFinding {
            code: "S13".into(),
            severity: PreflightSeverity::Error,
            title: "No enabled release channels".into(),
            detail: "Add at least one build channel (Windows, macOS, Linux, or HTML5 WebGL).".into(),
            channel: None,
            auto_fixable: false,
            fix_hint: None,
        });
    }

    for ch in enabled_channels {
        let ch_name = ch.name.clone();
        // S11: Versioned channel name trap (causes duplicate slots & loses Display Name!)
        if channel_contains_version(&ch.name) {
            findings.push(PreflightFinding {
                code: "S11".into(),
                severity: PreflightSeverity::Warn,
                title: format!("Channel `{}` embeds a version number", ch.name),
                detail: "Using versionless channel names (e.g. `windows-desktop` instead of `win-v0.8.0`) lets itch.io overwrite in-place and preserve Display Name & OS checkboxes forever!".into(),
                channel: Some(ch_name.clone()),
                auto_fixable: false,
                fix_hint: Some("Rename channel without version suffix and pass version via `--userversion`.".into()),
            });
        } else {
            findings.push(PreflightFinding {
                code: "S11".into(),
                severity: PreflightSeverity::Pass,
                title: format!("Channel `{}` uses stable versionless name", ch.name),
                detail: format!("itch.io preserves Display Name (\"{}\") and OS flags across future updates.", ch.display_name),
                channel: Some(ch_name.clone()),
                auto_fixable: false,
                fix_hint: None,
            });
        }

        let src = resolve_rel(base_dir, &ch.source);
        if !src.exists() {
            findings.push(PreflightFinding {
                code: "S13".into(),
                severity: PreflightSeverity::Error,
                title: format!("Build source missing for `{}`", ch.name),
                detail: format!("Path does not exist: {}", src.display()),
                channel: Some(ch_name.clone()),
                auto_fixable: false,
                fix_hint: Some("Build your game or update the source path in Step 2.".into()),
            });
            continue;
        }

        // Compute total size + check junk/secret files (S13 + S14)
        let (total_bytes, junk_hits) = inspect_build_size_and_junk(&src);
        if total_bytes > ITCH_STANDARD_MAX_FILE_BYTES {
            findings.push(PreflightFinding {
                code: "S13".into(),
                severity: PreflightSeverity::Warn,
                title: format!(
                    "Channel `{}` exceeds 1 GB ({:.1} MB)",
                    ch.name,
                    total_bytes as f64 / (1024.0 * 1024.0)
                ),
                detail: "Standard itch.io web uploads cap at 1 GB; `butler push` supports larger builds cleanly.".into(),
                channel: Some(ch_name.clone()),
                auto_fixable: false,
                fix_hint: None,
            });
        }
        if !junk_hits.is_empty() {
            findings.push(PreflightFinding {
                code: "S14".into(),
                severity: PreflightSeverity::Warn,
                title: format!("Junk or sensitive files inside `{}`", ch.name),
                detail: format!("Detected: {}", junk_hits.join(", ")),
                channel: Some(ch_name.clone()),
                auto_fixable: ch.wrap == WrapMode::WebglCleanZip,
                fix_hint: Some("Remove `.env`, `.git`, `.DS_Store`, `*.pdb`, or run Auto-Pack to strip junk.".into()),
            });
        } else {
            findings.push(PreflightFinding {
                code: "S14".into(),
                severity: PreflightSeverity::Pass,
                title: format!("No leaked secrets or junk files in `{}`", ch.name),
                detail: format!("Scanned {:.2} MB cleanly.", total_bytes as f64 / (1024.0 * 1024.0)),
                channel: Some(ch_name.clone()),
                auto_fixable: false,
                fix_hint: None,
            });
        }

        // Platform-specific checks (S06–S10)
        match ch.platform {
            ChannelPlatform::WebglHtml5 => {
                audit_webgl_channel(&src, &ch_name, ch.wrap, &mut findings);
            }
            ChannelPlatform::LinuxAppimage => {
                audit_linux_appimage_channel(&src, &ch_name, ch.wrap, &mut findings);
            }
            ChannelPlatform::LinuxDeb | ChannelPlatform::LinuxRpm => {
                if !ch.manual_web_only {
                    findings.push(PreflightFinding {
                        code: "S08".into(),
                        severity: PreflightSeverity::Warn,
                        title: format!("`{}` uses .deb/.rpm (skipped by itch desktop app)", ch.name),
                        detail: "itch.io desktop app classifies .deb/.rpm as 'Oh no tier' and won't auto-install them. Mark `manual_web_only = true` and ship a `linux-appimage` channel for 1-click itch app launch.".into(),
                        channel: Some(ch_name.clone()),
                        auto_fixable: false,
                        fix_hint: Some("Label Display Name as 'Web download · manual install' & add a Linux AppImage channel.".into()),
                    });
                } else {
                    findings.push(PreflightFinding {
                        code: "S08".into(),
                        severity: PreflightSeverity::Pass,
                        title: format!("`{}` marked as manual web-only .deb/.rpm", ch.name),
                        detail: "Clearly separated from itch desktop app channels.".into(),
                        channel: Some(ch_name.clone()),
                        auto_fixable: false,
                        fix_hint: None,
                    });
                }
            }
            ChannelPlatform::MacosArm64
            | ChannelPlatform::MacosX64
            | ChannelPlatform::MacosUniversal => {
                let ext = src.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
                if src.is_file() && !matches!(ext.as_str(), "dmg" | "zip" | "gz" | "pkg") {
                    findings.push(PreflightFinding {
                        code: "S09".into(),
                        severity: PreflightSeverity::Warn,
                        title: format!("Unusual macOS artifact extension for `{}`", ch.name),
                        detail: format!("Expected `.dmg`, `.zip`, or `.app` directory; found `{}`.", src.display()),
                        channel: Some(ch_name.clone()),
                        auto_fixable: false,
                        fix_hint: None,
                    });
                } else {
                    findings.push(PreflightFinding {
                        code: "S09".into(),
                        severity: PreflightSeverity::Pass,
                        title: format!("macOS build format valid for `{}`", ch.name),
                        detail: format!("Ready for `{}` ({}).", ch.name, ch.platform.itch_os_label()),
                        channel: Some(ch_name.clone()),
                        auto_fixable: false,
                        fix_hint: None,
                    });
                }
            }
            ChannelPlatform::Windows => {
                if src.is_dir() && !src.join(".itch.toml").exists() {
                    findings.push(PreflightFinding {
                        code: "S10".into(),
                        severity: PreflightSeverity::Warn,
                        title: format!("Windows folder `{}` has no `.itch.toml`", ch.name),
                        detail: "Adding a tiny `.itch.toml` ensures the itch desktop app launches your exact `.exe` instead of guessing.".into(),
                        channel: Some(ch_name.clone()),
                        auto_fixable: true,
                        fix_hint: Some("Generate `.itch.toml` pointing to your game `.exe`.".into()),
                    });
                } else {
                    findings.push(PreflightFinding {
                        code: "S10".into(),
                        severity: PreflightSeverity::Pass,
                        title: format!("Windows artifact ready for `{}`", ch.name),
                        detail: format!("Verified source: {}", ch.source),
                        channel: Some(ch_name.clone()),
                        auto_fixable: false,
                        fix_hint: None,
                    });
                }
            }
            _ => {}
        }
    }

    let passed = findings
        .iter()
        .filter(|f| f.severity == PreflightSeverity::Pass)
        .count();
    let warnings = findings
        .iter()
        .filter(|f| f.severity == PreflightSeverity::Warn)
        .count();
    let errors = findings
        .iter()
        .filter(|f| f.severity == PreflightSeverity::Error)
        .count();

    PreflightReport {
        project: cfg.itch_target(),
        version: cfg.version.clone(),
        summary: PreflightSummary {
            total: findings.len(),
            passed,
            warnings,
            errors,
            shippable: errors == 0,
            tagline_chars,
            tagline_limit: TAGLINE_HARD_LIMIT,
        },
        findings,
    }
}

fn channel_contains_version(name: &str) -> bool {
    let bytes = name.as_bytes();
    for i in 0..bytes.len() {
        if (bytes[i] == b'v' || bytes[i] == b'V') && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit() {
            return true;
        }
        if bytes[i] == b'.'
            && i > 0
            && i + 1 < bytes.len()
            && bytes[i - 1].is_ascii_digit()
            && bytes[i + 1].is_ascii_digit()
        {
            return true;
        }
    }
    false
}

fn inspect_build_size_and_junk(path: &Path) -> (u64, Vec<String>) {
    let mut total_bytes = 0u64;
    let mut junk = Vec::new();
    let check_name = |name: &str, junk: &mut Vec<String>| {
        let lower = name.to_ascii_lowercase();
        let is_junk = lower == ".ds_store"
            || lower == "thumbs.db"
            || lower == ".env"
            || lower.starts_with(".env.")
            || lower.ends_with(".pdb")
            || lower.contains("__macosx")
            || lower.contains("/.git/")
            || lower == ".git";
        if is_junk && junk.len() < 8 && !junk.contains(&name.to_string()) {
            junk.push(name.to_string());
        }
    };

    if path.is_dir() {
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file() {
                if let Ok(m) = p.metadata() {
                    total_bytes += m.len();
                }
            }
            if let Ok(rel) = p.strip_prefix(path) {
                let s = rel.to_string_lossy().replace('\\', "/");
                if let Some(fname) = p.file_name().and_then(|n| n.to_str()) {
                    check_name(fname, &mut junk);
                }
                if s.contains("/.git/") || s.starts_with(".git/") {
                    check_name(".git", &mut junk);
                }
            }
        }
    } else if let Ok(meta) = fs::metadata(path) {
        total_bytes = meta.len();
        if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("zip"))
            .unwrap_or(false)
        {
            if let Ok(f) = File::open(path) {
                if let Ok(mut archive) = ZipArchive::new(f) {
                    for i in 0..archive.len() {
                        if let Ok(entry) = archive.by_index(i) {
                            let name = entry.name().to_string();
                            let base = Path::new(&name)
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or(&name);
                            check_name(base, &mut junk);
                            if name.contains("__MACOSX") {
                                check_name("__MACOSX", &mut junk);
                            }
                        }
                    }
                }
            }
        }
    }
    (total_bytes, junk)
}

fn audit_webgl_channel(src: &Path, ch_name: &str, wrap: WrapMode, findings: &mut Vec<PreflightFinding>) {
    if src.is_dir() {
        let has_root_index = src.join("index.html").is_file();
        let mut file_count = 0usize;
        let mut total_size = 0u64;
        for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
            if entry.path().is_file() {
                file_count += 1;
                total_size += entry.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
        if !has_root_index {
            findings.push(PreflightFinding {
                code: "S06".into(),
                severity: PreflightSeverity::Error,
                title: format!("WebGL folder `{}` missing root `index.html`", ch_name),
                detail: "itch.io HTML5 embeds require `index.html` at the root of your web build.".into(),
                channel: Some(ch_name.to_string()),
                auto_fixable: wrap == WrapMode::WebglCleanZip,
                fix_hint: Some("Place `index.html` at root or run Auto-Pack (`webgl-clean-zip`) to flatten single wrapper folders.".into()),
            });
        } else if file_count > WEBGL_MAX_FILE_COUNT || total_size > WEBGL_MAX_SIZE_BYTES {
            findings.push(PreflightFinding {
                code: "S06".into(),
                severity: PreflightSeverity::Error,
                title: format!("WebGL build `{}` exceeds itch.io HTML5 quota", ch_name),
                detail: format!(
                    "Found {} files ({:.1} MB). itch.io HTML5 embeds cap at {} files and 500 MB.",
                    file_count,
                    total_size as f64 / (1024.0 * 1024.0),
                    WEBGL_MAX_FILE_COUNT
                ),
                channel: Some(ch_name.to_string()),
                auto_fixable: false,
                fix_hint: Some("Bundle assets or compress textures/audio under 500 MB and 1000 files.".into()),
            });
        } else {
            findings.push(PreflightFinding {
                code: "S06".into(),
                severity: PreflightSeverity::Pass,
                title: format!("WebGL HTML5 build `{}` verified", ch_name),
                detail: format!(
                    "Root `index.html` found ({} files, {:.2} MB — within itch.io's 500 MB / 1000 file limit).",
                    file_count,
                    total_size as f64 / (1024.0 * 1024.0)
                ),
                channel: Some(ch_name.to_string()),
                auto_fixable: false,
                fix_hint: None,
            });
        }
    } else if src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("zip"))
        .unwrap_or(false)
    {
        match File::open(src).and_then(|f| {
            ZipArchive::new(f).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        }) {
            Err(e) => findings.push(PreflightFinding {
                code: "S06".into(),
                severity: PreflightSeverity::Error,
                title: format!("WebGL ZIP unreadable for `{}`", ch_name),
                detail: e.to_string(),
                channel: Some(ch_name.to_string()),
                auto_fixable: false,
                fix_hint: None,
            }),
            Ok(mut zip) => {
                let mut has_root_index = false;
                let mut nested_index: Option<String> = None;
                let mut extracted_size = 0u64;
                let count = zip.len();
                for i in 0..count {
                    if let Ok(entry) = zip.by_index(i) {
                        let name = entry.name().to_string();
                        extracted_size += entry.size();
                        if name == "index.html" {
                            has_root_index = true;
                        } else if name.ends_with("/index.html") && nested_index.is_none() {
                            nested_index = Some(name);
                        }
                    }
                }
                if !has_root_index {
                    let can_fix = nested_index.is_some();
                    findings.push(PreflightFinding {
                        code: "S06".into(),
                        severity: if can_fix && wrap == WrapMode::WebglCleanZip {
                            PreflightSeverity::Warn
                        } else {
                            PreflightSeverity::Error
                        },
                        title: format!("WebGL ZIP `{}` missing root `index.html`", ch_name),
                        detail: match nested_index {
                            Some(n) => format!(
                                "Found nested `{}` instead of root `index.html` — itch.io will show a 404 blank embed unless flattened!",
                                n
                            ),
                            None => "No `index.html` found anywhere in ZIP.".into(),
                        },
                        channel: Some(ch_name.to_string()),
                        auto_fixable: can_fix,
                        fix_hint: Some("Click Auto-Pack (`webgl-clean-zip`) to flatten the nested folder automatically.".into()),
                    });
                } else if count > WEBGL_MAX_FILE_COUNT || extracted_size > WEBGL_MAX_SIZE_BYTES {
                    findings.push(PreflightFinding {
                        code: "S06".into(),
                        severity: PreflightSeverity::Error,
                        title: format!("WebGL ZIP `{}` exceeds itch.io HTML5 quota", ch_name),
                        detail: format!(
                            "{} entries, {:.1} MB extracted (limit: 1000 files / 500 MB).",
                            count,
                            extracted_size as f64 / (1024.0 * 1024.0)
                        ),
                        channel: Some(ch_name.to_string()),
                        auto_fixable: false,
                        fix_hint: None,
                    });
                } else {
                    findings.push(PreflightFinding {
                        code: "S06".into(),
                        severity: PreflightSeverity::Pass,
                        title: format!("WebGL ZIP `{}` ready for browser embed", ch_name),
                        detail: format!(
                            "Root `index.html` present ({} entries, {:.2} MB extracted).",
                            count,
                            extracted_size as f64 / (1024.0 * 1024.0)
                        ),
                        channel: Some(ch_name.to_string()),
                        auto_fixable: false,
                        fix_hint: None,
                    });
                }
            }
        }
    }
}

fn audit_linux_appimage_channel(
    src: &Path,
    ch_name: &str,
    wrap: WrapMode,
    findings: &mut Vec<PreflightFinding>,
) {
    let fname = src
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if fname.ends_with(".appimage") {
        if wrap == WrapMode::LinuxAppimageItchZip {
            findings.push(PreflightFinding {
                code: "S07".into(),
                severity: PreflightSeverity::Pass,
                title: format!("Linux AppImage `{}` configured for auto-wrap", ch_name),
                detail: "Kirino Ship will auto-wrap `.itch.toml` + `0755` FUSE-fallback `launch.sh` + `0755` AppImage before pushing.".into(),
                channel: Some(ch_name.to_string()),
                auto_fixable: true,
                fix_hint: None,
            });
        } else {
            findings.push(PreflightFinding {
                code: "S07".into(),
                severity: PreflightSeverity::Warn,
                title: format!("Raw `.AppImage` in `{}` lacks `.itch.toml` & FUSE fallback", ch_name),
                detail: "Raw AppImages can fail inside the itch desktop app when FUSE2 is missing or executable bits are stripped.".into(),
                channel: Some(ch_name.to_string()),
                auto_fixable: true,
                fix_hint: Some("Enable `wrap = \"linux-appimage-itch-zip\"` and run Auto-Pack.".into()),
            });
        }
    } else if fname.ends_with(".zip") {
        // Audit existing itch-ready AppImage zip for `.itch.toml` + executable permissions!
        if let Ok(f) = File::open(src) {
            if let Ok(mut zip) = ZipArchive::new(f) {
                let mut has_manifest = false;
                let mut exec_ok = false;
                for i in 0..zip.len() {
                    if let Ok(entry) = zip.by_index(i) {
                        let name = entry.name();
                        if name == ".itch.toml" {
                            has_manifest = true;
                        }
                        if name.ends_with(".sh") || name.to_ascii_lowercase().ends_with(".appimage") {
                            if let Some(mode) = entry.unix_mode() {
                                if mode & 0o111 != 0 {
                                    exec_ok = true;
                                }
                            }
                        }
                    }
                }
                if has_manifest && exec_ok {
                    findings.push(PreflightFinding {
                        code: "S07".into(),
                        severity: PreflightSeverity::Pass,
                        title: format!("Linux itch AppImage ZIP `{}` passed manifest + `0755` check", ch_name),
                        detail: "Contains `.itch.toml` and Unix executable (`+x`) launcher bits.".into(),
                        channel: Some(ch_name.to_string()),
                        auto_fixable: false,
                        fix_hint: None,
                    });
                } else {
                    findings.push(PreflightFinding {
                        code: "S07".into(),
                        severity: PreflightSeverity::Error,
                        title: format!("Linux AppImage ZIP `{}` missing `.itch.toml` or `+x` bits", ch_name),
                        detail: format!(
                            "has `.itch.toml`={}, has Unix `+x` mode={}. itch desktop app will fail to launch!",
                            has_manifest, exec_ok
                        ),
                        channel: Some(ch_name.to_string()),
                        auto_fixable: true,
                        fix_hint: Some("Point `source` to the raw `.AppImage` with `wrap = \"linux-appimage-itch-zip\"`.".into()),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{scaffold_starter_config, ProjectPreset};
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn catches_long_tagline_and_disallowed_html_and_nested_webgl_zip() {
        let dir = TempDir::new().unwrap();
        let mut cfg = scaffold_starter_config(ProjectPreset::Webgl, "kirinogo", "demo", "Demo");
        cfg.store.tagline = "A".repeat(120);
        cfg.store.description_html = "<p>Hi</p><script>alert(1)</script>".into();

        // Create a broken nested WebGL zip (`build/index.html` instead of `index.html`)
        let zip_path = dir.path().join("web.zip");
        {
            let f = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts = zip::write::SimpleFileOptions::default();
            zw.start_file("my-game-web/index.html", opts).unwrap();
            zw.write_all(b"<html><body>hi</body></html>").unwrap();
            zw.finish().unwrap();
        }
        cfg.channels[0].source = "web.zip".into();
        cfg.channels[0].wrap = WrapMode::None;
        cfg.channels[0].name = "html5-v0.1.0".into();

        let report = run_preflight(&cfg, dir.path());
        assert!(!report.summary.shippable);
        assert!(report.findings.iter().any(|f| f.code == "S01" && f.severity == PreflightSeverity::Error));
        assert!(report.findings.iter().any(|f| f.code == "S02" && f.severity == PreflightSeverity::Error));
        assert!(report.findings.iter().any(|f| f.code == "S06" && f.severity == PreflightSeverity::Error && f.auto_fixable));
        assert!(report.findings.iter().any(|f| f.code == "S11" && f.severity == PreflightSeverity::Warn));
    }
}

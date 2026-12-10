use crate::config::{resolve_rel, ChannelConfig, ShipConfig, WrapMode};
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackChannelReport {
    pub channel: String,
    pub wrap_mode: WrapMode,
    pub source_path: String,
    pub output_path: String,
    pub size_bytes: u64,
    pub entries_written: usize,
    pub stripped_junk_count: usize,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackSummary {
    pub out_dir: String,
    pub channels: Vec<PackChannelReport>,
}

/// Generate a minimal valid `.itch.toml` launch manifest.
pub fn generate_itch_toml(launch_path: &str) -> String {
    format!(
        "[[actions]]\nname = \"play\"\npath = \"{}\"\n",
        launch_path.replace('"', "\\\"")
    )
}

/// Wrap a Linux `.AppImage` into an itch.io desktop-app-ready `.zip`:
/// - `.itch.toml` (`0644`) pointing to `launch-app.sh`
/// - `launch-app.sh` (`0755`) with automatic FUSE fallback (`APPIMAGE_EXTRACT_AND_RUN=1`)
/// - `<name>.AppImage` (`0755`) with Unix executable bits preserved inside the ZIP header!
pub fn wrap_linux_appimage_for_itch(
    appimage_path: &Path,
    out_zip_path: &Path,
) -> Result<PackChannelReport> {
    if !appimage_path.is_file() {
        return Err(anyhow!(
            "Linux AppImage file not found: {}",
            appimage_path.display()
        ));
    }
    if let Some(parent) = out_zip_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let appimage_name = appimage_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("Invalid AppImage filename"))?
        .to_string();

    let launcher_name = "launch-app.sh";
    let launcher_script = format!(
        r#"#!/usr/bin/env sh
set -eu

DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
APPIMAGE="${{DIR}}/{appimage_name}"

chmod +x "${{APPIMAGE}}" 2>/dev/null || true

# Automatic FUSE fallback for minimal distros, containers, or Steam Deck/immutable OSes
if [ ! -e /dev/fuse ] || [ ! -r /dev/fuse ] || [ ! -w /dev/fuse ] || {{ ! command -v fusermount3 >/dev/null 2>&1 && ! command -v fusermount >/dev/null 2>&1; }}; then
  export APPIMAGE_EXTRACT_AND_RUN=1
fi

exec "${{APPIMAGE}}" "$@"
"#
    );
    let manifest = generate_itch_toml(launcher_name);

    let file = File::create(out_zip_path)
        .with_context(|| format!("Failed to create output zip: {}", out_zip_path.display()))?;
    let mut zw = ZipWriter::new(file);

    let opts_644 = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o100644);
    let opts_755 = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o100755);

    zw.start_file(".itch.toml", opts_644)?;
    zw.write_all(manifest.as_bytes())?;

    zw.start_file(launcher_name, opts_755)?;
    zw.write_all(launcher_script.as_bytes())?;

    zw.start_file(&appimage_name, opts_755)?;
    let mut src_file = File::open(appimage_path)?;
    std::io::copy(&mut src_file, &mut zw)?;

    zw.finish()?;

    let size_bytes = fs::metadata(out_zip_path)?.len();
    Ok(PackChannelReport {
        channel: String::new(),
        wrap_mode: WrapMode::LinuxAppimageItchZip,
        source_path: appimage_path.display().to_string(),
        output_path: out_zip_path.display().to_string(),
        size_bytes,
        entries_written: 3,
        stripped_junk_count: 0,
        notes: format!(
            "Wrapped `{}` with `.itch.toml` (0644) + FUSE-fallback `{}` (0755) + AppImage (0755).",
            appimage_name, launcher_name
        ),
    })
}

/// Normalize a WebGL / HTML5 folder or `.zip` into an itch.io-ready ZIP:
/// - Strips single wrapper root folder if `index.html` is nested inside `<folder>/index.html`
/// - Removes `.DS_Store`, `__MACOSX`, `Thumbs.db`, `.git/`, `.env`
/// - Verifies `index.html` sits at ZIP root!
pub fn fix_webgl_zip(source: &Path, out_zip_path: &Path) -> Result<PackChannelReport> {
    if !source.exists() {
        return Err(anyhow!("WebGL source not found: {}", source.display()));
    }
    if let Some(parent) = out_zip_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut entries_written = 0usize;
    let mut stripped_junk_count = 0usize;
    let mut has_root_index = false;

    let out_file = File::create(out_zip_path)
        .with_context(|| format!("Failed to create WebGL zip: {}", out_zip_path.display()))?;
    let mut zw = ZipWriter::new(out_file);
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .unix_permissions(0o100644);

    if source.is_dir() {
        // Detect if `index.html` is inside a single subdirectory wrapper
        let effective_root = find_effective_webgl_dir(source);
        for entry in WalkDir::new(&effective_root).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let rel = p
                .strip_prefix(&effective_root)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/");
            if is_junk_entry(&rel) {
                stripped_junk_count += 1;
                continue;
            }
            if rel == "index.html" {
                has_root_index = true;
            }
            zw.start_file(&rel, opts)?;
            let mut f = File::open(p)?;
            std::io::copy(&mut f, &mut zw)?;
            entries_written += 1;
        }
    } else {
        // Input is an existing ZIP — inspect for nested `prefix/index.html`
        let in_file = File::open(source)?;
        let mut archive = ZipArchive::new(in_file)
            .with_context(|| format!("Failed to open WebGL ZIP: {}", source.display()))?;

        let strip_prefix = detect_zip_index_prefix(&mut archive);

        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            if entry.is_dir() {
                continue;
            }
            let raw_name = entry.name().replace('\\', "/");
            if is_junk_entry(&raw_name) {
                stripped_junk_count += 1;
                continue;
            }
            let clean_name = if let Some(ref pref) = strip_prefix {
                match raw_name.strip_prefix(pref) {
                    Some(rest) if !rest.is_empty() => rest.to_string(),
                    _ => continue,
                }
            } else {
                raw_name
            };
            if is_junk_entry(&clean_name) {
                stripped_junk_count += 1;
                continue;
            }
            if clean_name == "index.html" {
                has_root_index = true;
            }
            let mut data = Vec::new();
            entry.read_to_end(&mut data)?;
            zw.start_file(&clean_name, opts)?;
            zw.write_all(&data)?;
            entries_written += 1;
        }
    }

    zw.finish()?;

    if !has_root_index {
        return Err(anyhow!(
            "Repacked WebGL ZIP `{}` still has no root `index.html`!",
            out_zip_path.display()
        ));
    }

    let size_bytes = fs::metadata(out_zip_path)?.len();
    Ok(PackChannelReport {
        channel: String::new(),
        wrap_mode: WrapMode::WebglCleanZip,
        source_path: source.display().to_string(),
        output_path: out_zip_path.display().to_string(),
        size_bytes,
        entries_written,
        stripped_junk_count,
        notes: format!(
            "Clean WebGL ZIP ready ({} files, root `index.html` verified, {} junk stripped).",
            entries_written, stripped_junk_count
        ),
    })
}

fn find_effective_webgl_dir(dir: &Path) -> PathBuf {
    if dir.join("index.html").is_file() {
        return dir.to_path_buf();
    }
    if let Ok(rd) = fs::read_dir(dir) {
        let subdirs: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| {
                p.is_dir()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| !n.starts_with('.') && n != "__MACOSX")
                        .unwrap_or(false)
            })
            .collect();
        if subdirs.len() == 1 && subdirs[0].join("index.html").is_file() {
            return subdirs[0].clone();
        }
    }
    dir.to_path_buf()
}

fn detect_zip_index_prefix(archive: &mut ZipArchive<File>) -> Option<String> {
    let mut nested_prefix: Option<String> = None;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().replace('\\', "/");
            if name == "index.html" {
                return None;
            }
            if let Some(prefix) = name.strip_suffix("index.html") {
                if !is_junk_entry(&name) && nested_prefix.is_none() {
                    nested_prefix = Some(prefix.to_string());
                }
            }
        }
    }
    nested_prefix
}

fn is_junk_entry(rel_path: &str) -> bool {
    let lower = rel_path.to_ascii_lowercase();
    if lower.starts_with("__macosx/") || lower.contains("/__macosx/") {
        return true;
    }
    if lower.starts_with(".git/") || lower.contains("/.git/") {
        return true;
    }
    let fname = Path::new(&lower)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&lower);
    fname == ".ds_store"
        || fname == "thumbs.db"
        || fname == ".env"
        || fname.starts_with(".env.")
        || fname.ends_with(".pdb")
}

/// Resolve the final uploadable artifact path for a channel (using packed output when `wrap != None`).
pub fn resolve_packed_artifact_path(cfg: &ShipConfig, base_dir: &Path, ch: &ChannelConfig) -> PathBuf {
    let out_dir = cfg.resolve_out_dir(base_dir);
    let slug = cfg.itch_project.trim();
    let ver = cfg.version.trim();
    match ch.wrap {
        WrapMode::None => resolve_rel(base_dir, &ch.source),
        WrapMode::LinuxAppimageItchZip => {
            out_dir.join(format!("{}_v{}_{}-itch.zip", slug, ver, ch.name))
        }
        WrapMode::WebglCleanZip => {
            out_dir.join(format!("{}_v{}_{}-web.zip", slug, ver, ch.name))
        }
    }
}

/// Run automatic wrapping/packaging across all enabled channels with `wrap != None`.
pub fn pack_all_channels(cfg: &ShipConfig, base_dir: &Path) -> Result<PackSummary> {
    let out_dir = cfg.resolve_out_dir(base_dir);
    fs::create_dir_all(&out_dir)?;

    let mut reports = Vec::new();
    for ch in cfg.channels.iter().filter(|c| c.enabled) {
        let src = resolve_rel(base_dir, &ch.source);
        match ch.wrap {
            WrapMode::None => {
                let size_bytes = if src.is_file() {
                    fs::metadata(&src).map(|m| m.len()).unwrap_or(0)
                } else {
                    0
                };
                reports.push(PackChannelReport {
                    channel: ch.name.clone(),
                    wrap_mode: WrapMode::None,
                    source_path: src.display().to_string(),
                    output_path: src.display().to_string(),
                    size_bytes,
                    entries_written: 0,
                    stripped_junk_count: 0,
                    notes: "Pass-through (pushed directly without repackaging).".into(),
                });
            }
            WrapMode::LinuxAppimageItchZip => {
                let out_path = resolve_packed_artifact_path(cfg, base_dir, ch);
                let mut rep = wrap_linux_appimage_for_itch(&src, &out_path)?;
                rep.channel = ch.name.clone();
                reports.push(rep);
            }
            WrapMode::WebglCleanZip => {
                let out_path = resolve_packed_artifact_path(cfg, base_dir, ch);
                let mut rep = fix_webgl_zip(&src, &out_path)?;
                rep.channel = ch.name.clone();
                reports.push(rep);
            }
        }
    }

    Ok(PackSummary {
        out_dir: out_dir.display().to_string(),
        channels: reports,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn wraps_linux_appimage_with_0755_permissions_and_itch_toml() {
        let dir = TempDir::new().unwrap();
        let fake_app = dir.path().join("MyGame_v0.1.0_amd64.AppImage");
        fs::write(&fake_app, b"#!/bin/sh\necho hi\n").unwrap();
        let out_zip = dir.path().join("out/mygame-itch.zip");

        let rep = wrap_linux_appimage_for_itch(&fake_app, &out_zip).unwrap();
        assert_eq!(rep.entries_written, 3);

        let f = File::open(&out_zip).unwrap();
        let mut zip = ZipArchive::new(f).unwrap();
        let manifest = zip.by_name(".itch.toml").unwrap();
        assert_eq!(manifest.unix_mode().unwrap() & 0o777, 0o644);
        drop(manifest);

        let launcher = zip.by_name("launch-app.sh").unwrap();
        assert_eq!(launcher.unix_mode().unwrap() & 0o777, 0o755);
        drop(launcher);

        let app = zip.by_name("MyGame_v0.1.0_amd64.AppImage").unwrap();
        assert_eq!(app.unix_mode().unwrap() & 0o777, 0o755);
    }

    #[test]
    fn fixes_nested_webgl_zip_and_strips_junk() {
        let dir = TempDir::new().unwrap();
        let bad_zip = dir.path().join("nested.zip");
        {
            let f = File::create(&bad_zip).unwrap();
            let mut zw = ZipWriter::new(f);
            let opts = SimpleFileOptions::default();
            zw.start_file("dist-web/index.html", opts).unwrap();
            zw.write_all(b"<html></html>").unwrap();
            zw.start_file("dist-web/main.js", opts).unwrap();
            zw.write_all(b"console.log(1)").unwrap();
            zw.start_file("dist-web/.DS_Store", opts).unwrap();
            zw.write_all(b"junk").unwrap();
            zw.start_file("__MACOSX/._index.html", opts).unwrap();
            zw.write_all(b"junk").unwrap();
            zw.finish().unwrap();
        }
        let clean_zip = dir.path().join("clean.zip");
        let rep = fix_webgl_zip(&bad_zip, &clean_zip).unwrap();
        assert_eq!(rep.entries_written, 2);
        assert_eq!(rep.stripped_junk_count, 2);

        let f = File::open(&clean_zip).unwrap();
        let mut zip = ZipArchive::new(f).unwrap();
        assert!(zip.by_name("index.html").is_ok());
        assert!(zip.by_name("main.js").is_ok());
    }
}

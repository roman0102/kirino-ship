# Kirino Ship

**100% Free & Open-Source (MIT) itch.io Preflight Auditor, Auto-Packager, Butler Pusher & Assisted Browser Form-Fill Helper** — built by [KirinoLoot](https://kirinoloot.com/go).

> Stop manually deleting old builds, re-checking OS boxes, renaming Display Names, hitting "tagline too long" errors, or shipping broken WebGL / Linux AppImage bundles on itch.io.

---

## What's Inside (3-in-1 Toolkit · Zero Passwords · 100% Local)

| Component | Purpose |
|---|---|
| **Desktop Workbench (`apps/desktop/`)** | ~4 MB Tauri v2 + React 19 app in Obsidian × Kirino Purple & Mint (`EN` / `中文` / `日本語` / `한국어`) guiding you through 4 simple steps: Store Page → Channels → Preflight → Ship. |
| **Standalone CLI (`kirino-ship`)** | Pure-Rust headless binary (`init`, `check`, `pack`, `push`, `export-payload`, `ci-gen`, `bridge`) for local scripts & CI pipelines. |
| **Chrome / Edge Extension (`extension/`)** | Manifest V3 assisted form-filler. Pulls your active draft from `127.0.0.1:47891` (or `kirino-ship-payload.json`) and fills Title, Tagline, HTML Description, Devlog, and a Display Name copy overlay on your logged-in itch.io tab — **never touches passwords or captchas**. |

---

## 14 Pure-Rust itch.io Preflight Rules (`S01`–`S14`)

- **S01**: Live **Tagline ≤ 100 chars** gate (warns at >85 chars so cards never truncate).
- **S02**: Store HTML sanitizer check (flags `<script>`, `<iframe>`, `<style>`, `javascript:` stripped by itch.io).
- **S03 / S04 / S05**: Pure-Rust PNG/JPEG/GIF/WebP header check for **630×500 Cover**, **960×280 Banner**, and **3+ Screenshots**.
- **S06**: **WebGL / HTML5 ZIP auditor** — catches nested `<folder>/index.html`, >500 MB extracted, or >1,000 files; **1-click Auto-Fix** flattens the ZIP and strips `.DS_Store` / `__MACOSX`.
- **S07**: **Linux AppImage itch-app auto-wrapper** — packages `.itch.toml` (`0644`) + FUSE-fallback `launch-app.sh` (`0755`, auto-sets `APPIMAGE_EXTRACT_AND_RUN=1`) + `.AppImage` (`0755`) so the itch desktop app installs & launches in 1 click.
- **S08**: Flags `.deb` / `.rpm` ("Oh no tier" skipped by itch desktop app) unless explicitly labeled `manual_web_only = true`.
- **S09 / S10**: macOS & Windows `.itch.toml` launch manifest sanity checks.
- **S11**: **Versionless Channel Name advisor** — reminds you to use stable channel names (`windows-desktop` instead of `win-v0.8.0`) so itch.io permanently keeps your Display Name & OS checkboxes across future releases!
- **S12 / S13 / S14**: Devlog check, build size check, and leaked-junk guard (`.env`, `.git`, `.DS_Store`, `*.pdb`).

---

## Quick Start (30 Seconds)

### 1. CLI
```bash
# Scaffold ship.toml (presets: generic, unity, godot, webgl, tauri)
kirino-ship init . --user your-name --project my-game --title "My Game" --preset webgl

# Run S01-S14 pure-Rust preflight check
kirino-ship check ship.toml

# Auto-wrap Linux AppImage & flatten WebGL ZIPs
kirino-ship pack ship.toml

# Differential push via official butler CLI (or --dry-run to preview commands)
kirino-ship push ship.toml --dry-run

# Generate a zero-touch GitHub Actions workflow (.github/workflows/ship-itch.yml)
kirino-ship ci-gen ship.toml

# Start local read-only bridge for the Chrome Extension
kirino-ship bridge ship.toml
```

### 2. Chrome / Edge Extension (`extension/`)
1. Open `chrome://extensions` (or `edge://extensions`) and enable **Developer mode**.
2. Click **Load unpacked** and select this repository's `extension/` folder.
3. Open your already-logged-in **itch.io Edit Game** or **New Devlog** page.
4. Click **Kirino Ship Helper** → **Fill Store Listing** or **Fill Devlog** → review the Mint-highlighted fields and click **Save / Publish**.

---

## 中文简介

**Kirino Ship** 是 KirinoLoot 推出的 **100% 免费开源（MIT）itch.io 一键体检、自动封装与上架工具**（包含桌面端 App、纯 Rust 命令行与 Chrome/Edge 辅助填表扩展）：

1. **彻底告别手动传包**：用固定渠道名对接官方 `butler` 差分推送，或一键生成 `.github/workflows/ship-itch.yml`（只需填一次 `BUTLER_API_KEY`），以后每次发版全平台安装包自动覆盖更新，永久保留 Display Name 和平台勾选。
2. **上架前 S01–S14 零坑拦截**：实时卡死 100 字以内 Tagline、检查 630×500 封面与 960×280 横幅尺寸、一键自动修复套娃 WebGL ZIP（把 `index.html` 提到根目录并清理 `.DS_Store`）、一键把 Linux `.AppImage` 封成 itch 客户端可直接安装的 `.zip`（内置 `.itch.toml` + `0755` 防 FUSE 崩溃启动脚本）。
3. **商店页 & Devlog 1 秒回填**：桌面端开启本地桥（`127.0.0.1:47891`）后，在你自己已登录的 itch.io 编辑页点一下 Chrome/Edge 扩展，自动填入标题、简介、HTML 描述与 Devlog，肉眼核对点 Save 即可（不碰密码、不绕验证码，100% 合规）。

---

## Development & Tests

```bash
# Core Rust library + CLI E2E tests
cargo test --workspace

# Tauri Desktop Rust backend tests
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml

# Desktop frontend build
pnpm --dir apps/desktop install --frozen-lockfile
pnpm --dir apps/desktop build
```

License: **MIT** · Part of [KirinoLoot](https://kirinoloot.com/go)

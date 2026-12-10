# AGENTS.md — Kirino Ship Engineering Contract

1. **Zero Credentials & Strict Compliance**:
   - Never store itch.io passwords, scrape cookies, or bypass CAPTCHA/anti-bot gates.
   - Binary uploads use ONLY official `butler` CLI (`BUTLER_API_KEY` or `butler login`).
   - Browser extension (`extension/`) ONLY fills fields on pages the user has already opened while logged in, highlighting filled inputs so the user reviews and manually clicks Save/Publish.
2. **100% Local & Deterministic**:
   - Zero LLM calls, zero telemetry, zero cloud accounts.
   - All preflight checks (`S01`–`S14`), image header parsing, WebGL ZIP flattening, and Linux AppImage wrapping run locally in pure Rust (`crates/kirino-ship-core`).
3. **Visual Design System**:
   - Obsidian dark surfaces (`#090b0f`–`#1b2336`), Kirino Purple (`#6b33d2` / `#a78bfa`), KirinoLoot Mint (`#2edba8`), Danger Red (`#ef5350`). Zero amber/yellow accents.
4. **Verification Before Every Commit**:
   - `cargo test --workspace`
   - `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml`
   - `pnpm --dir apps/desktop build`
   - `node --check extension/popup.js && node --check extension/content.js`

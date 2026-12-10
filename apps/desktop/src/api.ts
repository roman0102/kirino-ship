import type {
  BridgeStatus,
  ButlerChannelPlan,
  ButlerProbe,
  ButlerPushOptions,
  ButlerPushResult,
  PackSummary,
  PreflightFinding,
  PreflightReport,
  ShipConfig,
} from "./types";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriEnv(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

export function createKirinoGoSampleConfig(): ShipConfig {
  return {
    schema_version: 1,
    itch_user: "kirinogo",
    itch_project: "kirino-go",
    version: "0.8.0",
    out_dir: ".ship-out",
    store: {
      title: "Kirino Go",
      tagline:
        "~5 MB Game Rule Compiler, 2D/3D Asset Studio & AI Workspace (Free 5-Engine Bridge)",
      classification: "Tools",
      description_html_file: "",
      description_html: `<h2>Compile your game rules, 2D/3D assets &amp; AI tools in one calm local workspace.</h2>
<p><strong>Kirino Go (v0.8.0)</strong> is a ~5 MB, 100% local-first Rule Compiler, 2D/3D Asset Studio &amp; Multi-Tool AI Collaboration Workspace.</p>
<ul>
  <li><strong>Slack × Codex Multi-Tool Workspace</strong> — Activity Feed, To-Do List, Codex Assistant, Claude Assistant, Blender 3D &amp; Sync to Engine.</li>
  <li><strong>5-Engine Free Bridge</strong> — Unreal Engine 5, Godot 4, Unity C#, TypeScript / TapTap Maker, Roblox Luau.</li>
</ul>`,
      tags: ["gamedev", "tools", "godot", "unity", "unreal-engine", "roblox"],
      website_url: "https://kirinoloot.com/go",
    },
    assets: {
      cover: "store/cover-630x500.png",
      banner: "store/banner-960x280.png",
      screenshots: [
        "store/07_activity_en.png",
        "store/08_codex_en.png",
        "store/09_assets_en.png",
        "store/10_cmdk_en.png",
      ],
    },
    devlog: {
      title:
        "Kirino Go v0.8.0: Multi-Tool AI Collaboration Workspace, Kirino Purple & Mint Redesign & Guided UI",
      kind: "major-update",
      body_markdown_file: "",
      body_markdown: `We just shipped **Kirino Go v0.8.0** — introducing a Slack × Codex Multi-Tool Collaboration Workspace, Obsidian × Kirino Purple & Mint redesign, and beginner-friendly 4-language UI.\n\n### Highlights\n- Project-safe local CLI runner (\`codex\`, \`claude\`, \`blender\`, \`kirino\`) with Copy-Command fallback\n- \`Ctrl/Cmd+K\` Global Command Palette & 3-step beginner starter cards\n- 100% Free across Windows, macOS & Linux`,
    },
    github: {
      release_repo: "roman0102/kirino-go-releases",
      tag_prefix: "v",
    },
    channels: [
      {
        name: "windows-desktop",
        platform: "windows",
        source: "dist/Kirino.Go_v0.8.0_x64-setup.exe",
        display_name: "Windows Installer (x64)",
        wrap: "none",
        manual_web_only: false,
        launch_executable: "",
        enabled: true,
      },
      {
        name: "macos-arm64-desktop",
        platform: "macos-arm64",
        source: "dist/Kirino.Go_v0.8.0_aarch64.dmg",
        display_name: "macOS Apple Silicon (ARM64)",
        wrap: "none",
        manual_web_only: false,
        launch_executable: "",
        enabled: true,
      },
      {
        name: "macos-x64-desktop",
        platform: "macos-x64",
        source: "dist/Kirino.Go_v0.8.0_x64.dmg",
        display_name: "macOS Intel (x64)",
        wrap: "none",
        manual_web_only: false,
        launch_executable: "",
        enabled: true,
      },
      {
        name: "linux-appimage-desktop",
        platform: "linux-appimage",
        source: "dist/Kirino.Go_v0.8.0_amd64.AppImage",
        display_name: "Linux Portable AppImage (itch app ready)",
        wrap: "linux-appimage-itch-zip",
        manual_web_only: false,
        launch_executable: "",
        enabled: true,
      },
      {
        name: "linux-deb-desktop",
        platform: "linux-deb",
        source: "dist/Kirino.Go_v0.8.0_amd64.deb",
        display_name: "Linux Debian/Ubuntu (.deb manual install)",
        wrap: "none",
        manual_web_only: true,
        launch_executable: "",
        enabled: true,
      },
    ],
  };
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export async function pickTomlFile(): Promise<string | null> {
  if (!isTauriEnv()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    multiple: false,
    filters: [{ name: "Kirino Ship TOML", extensions: ["toml"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function saveTomlDialog(defaultName = "ship.toml"): Promise<string | null> {
  if (!isTauriEnv()) return null;
  const { save } = await import("@tauri-apps/plugin-dialog");
  return save({
    defaultPath: defaultName,
    filters: [{ name: "TOML", extensions: ["toml"] }],
  });
}

export async function loadShipConfig(path: string): Promise<ShipConfig> {
  if (isTauriEnv()) {
    return tauriInvoke<ShipConfig>("load_ship_config_cmd", { path });
  }
  return createKirinoGoSampleConfig();
}

export async function saveShipConfig(path: string, config: ShipConfig): Promise<void> {
  if (isTauriEnv()) {
    await tauriInvoke<void>("save_ship_config_cmd", { path, config });
    return;
  }
  localStorage.setItem("kirino-ship-draft", JSON.stringify(config));
}

export async function runPreflight(
  config: ShipConfig,
  baseDir: string
): Promise<PreflightReport> {
  if (isTauriEnv()) {
    return tauriInvoke<PreflightReport>("run_preflight_cmd", { config, baseDir });
  }
  return browserMockPreflight(config);
}

export async function packChannels(config: ShipConfig, baseDir: string): Promise<PackSummary> {
  if (isTauriEnv()) {
    return tauriInvoke<PackSummary>("pack_channels_cmd", { config, baseDir });
  }
  return {
    out_dir: config.out_dir || ".ship-out",
    channels: config.channels
      .filter((c) => c.enabled)
      .map((c) => ({
        channel: c.name,
        wrap_mode: c.wrap,
        source_path: c.source,
        output_path:
          c.wrap === "linux-appimage-itch-zip"
            ? `${config.out_dir}/${config.itch_project}_v${config.version}_${c.name}-itch.zip`
            : c.wrap === "webgl-clean-zip"
              ? `${config.out_dir}/${config.itch_project}_v${config.version}_${c.name}-web.zip`
              : c.source,
        size_bytes: c.wrap === "linux-appimage-itch-zip" ? 86500000 : 12400000,
        entries_written: c.wrap === "linux-appimage-itch-zip" ? 3 : 1,
        stripped_junk_count: 0,
        notes:
          c.wrap === "linux-appimage-itch-zip"
            ? "Wrapped with .itch.toml (0644) + FUSE-fallback launch-app.sh (0755) + AppImage (0755)."
            : c.wrap === "webgl-clean-zip"
              ? "Clean WebGL ZIP ready (root index.html verified)."
              : "Pass-through (pushed directly).",
      })),
  };
}

export async function probeButler(): Promise<ButlerProbe> {
  if (isTauriEnv()) {
    return tauriInvoke<ButlerProbe>("probe_butler_cmd");
  }
  return {
    installed: true,
    binary_path: "butler",
    version: "v15.32.0 (preview)",
    install_url: "https://itch.io/docs/butler/installing.html",
  };
}

export async function buildPushPlan(
  config: ShipConfig,
  baseDir: string,
  opts: ButlerPushOptions
): Promise<ButlerChannelPlan[]> {
  if (isTauriEnv()) {
    return tauriInvoke<ButlerChannelPlan[]>("build_push_plan_cmd", { config, baseDir, opts });
  }
  const targetBase = `${config.itch_user}/${config.itch_project}`;
  return config.channels
    .filter((c) => c.enabled)
    .map((c) => {
      const artifact =
        c.wrap === "linux-appimage-itch-zip"
          ? `${config.out_dir}/${config.itch_project}_v${config.version}_${c.name}-itch.zip`
          : c.wrap === "webgl-clean-zip"
            ? `${config.out_dir}/${config.itch_project}_v${config.version}_${c.name}-web.zip`
            : c.source;
      const args = [
        "push",
        artifact,
        `${targetBase}:${c.name}`,
        "--userversion",
        config.version,
        ...(opts.if_changed ? ["--if-changed"] : []),
        ...(opts.dry_run ? ["--dry-run"] : []),
      ];
      return {
        channel: c.name,
        platform_label: c.platform,
        display_name: c.display_name || c.name,
        target: `${targetBase}:${c.name}`,
        artifact_path: artifact,
        artifact_exists: true,
        manual_web_only: c.manual_web_only,
        args,
        command_preview: `butler ${args.join(" ")}`,
      };
    });
}

export async function startButlerPush(
  config: ShipConfig,
  baseDir: string,
  opts: ButlerPushOptions,
  onLog: (line: string) => void,
  onDone: (results: ButlerPushResult[], error?: string | null) => void
): Promise<void> {
  if (isTauriEnv()) {
    const { listen } = await import("@tauri-apps/api/event");
    const unlistenLog = await listen<{ line: string }>("kirino-ship://push-log", (ev) => {
      onLog(ev.payload.line);
    });
    const unlistenDone = await listen<{
      results: ButlerPushResult[];
      error?: string | null;
    }>("kirino-ship://push-done", (ev) => {
      unlistenLog();
      unlistenDone();
      onDone(ev.payload.results, ev.payload.error);
    });
    await tauriInvoke<void>("start_butler_push_cmd", { config, baseDir, opts });
    return;
  }

  // Browser preview simulation
  const plans = await buildPushPlan(config, baseDir, opts);
  onLog("[kirino-ship] Preview mode — simulating differential butler push...");
  const results: ButlerPushResult[] = [];
  for (const p of plans) {
    await new Promise((r) => setTimeout(r, 180));
    onLog(`[push] ${p.channel} -> ${p.target}`);
    onLog(`  $ ${p.command_preview}`);
    onLog(`  ✓ Delta signature matched & uploaded cleanly (0.8s)`);
    results.push({
      channel: p.channel,
      target: p.target,
      exit_code: 0,
      success: true,
      dry_run: opts.dry_run,
      command_preview: p.command_preview,
      logs: [],
    });
  }
  onDone(results, null);
}

export async function generateCiWorkflow(config: ShipConfig): Promise<string> {
  if (isTauriEnv()) {
    return tauriInvoke<string>("generate_ci_workflow_cmd", { config });
  }
  const target = `${config.itch_user}/${config.itch_project}`;
  const repo = config.github.release_repo || "${{ github.repository }}";
  const lines = config.channels
    .filter((c) => c.enabled)
    .map(
      (c) =>
        `          butler push "release-assets/${c.source.split("/").pop()}" "${target}:${c.name}" --userversion "$VERSION" --if-changed`
    )
    .join("\n");
  return `# Generated by Kirino Ship (https://github.com/roman0102/kirino-ship)
name: Ship to itch.io (butler)

on:
  release:
    types: [published]

jobs:
  push-itch:
    runs-on: ubuntu-latest
    steps:
      - name: Install butler
        run: |
          curl -fsSL -o butler.zip https://broth.itch.zone/butler/linux-amd64/LATEST/archive/default
          unzip -q butler.zip -d /usr/local/bin && chmod +x /usr/local/bin/butler
      - name: Download release assets from ${repo}
        env:
          GH_TOKEN: \${{ secrets.GITHUB_TOKEN }}
        run: |
          TAG="\${{ github.event.release.tag_name }}"
          echo "VERSION=\${TAG#v}" >> "$GITHUB_ENV"
          mkdir -p release-assets
          gh release download "$TAG" -R "${repo}" -D release-assets
      - name: Push channels to ${target}
        env:
          BUTLER_API_KEY: \${{ secrets.BUTLER_API_KEY }}
        run: |
${lines}
`;
}

export async function syncLocalBridge(
  config: ShipConfig,
  baseDir: string,
  enable: boolean
): Promise<BridgeStatus> {
  if (isTauriEnv()) {
    return tauriInvoke<BridgeStatus>("sync_local_bridge_cmd", {
      config,
      baseDir,
      enable,
      port: 47891,
    });
  }
  return {
    running: enable,
    port: 47891,
    endpoint: "http://127.0.0.1:47891/payload",
  };
}

export async function exportPayloadJson(
  config: ShipConfig,
  baseDir: string
): Promise<string> {
  if (isTauriEnv()) {
    const outPath = `${baseDir || "."}/kirino-ship-payload.json`;
    await tauriInvoke("export_payload_cmd", { config, baseDir, outPath });
    return outPath;
  }
  const payload = {
    schema_version: 1,
    generator: "kirino-ship/0.1.0",
    generated_at: new Date().toISOString(),
    itch_user: config.itch_user,
    itch_project: config.itch_project,
    version: config.version,
    store: {
      ...config.store,
      tagline_chars: Array.from(config.store.tagline).length,
    },
    devlog: config.devlog,
    assets: {
      cover_path: config.assets.cover,
      banner_path: config.assets.banner,
      screenshot_paths: config.assets.screenshots,
    },
    channels: config.channels
      .filter((c) => c.enabled)
      .map((c) => ({
        channel: c.name,
        platform_label: c.platform,
        display_name: c.display_name || c.name,
        recommended_filename: c.source.split("/").pop() || c.source,
        manual_web_only: c.manual_web_only,
      })),
  };
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "kirino-ship-payload.json";
  a.click();
  URL.revokeObjectURL(url);
  return "kirino-ship-payload.json";
}

function browserMockPreflight(cfg: ShipConfig): PreflightReport {
  const findings: PreflightFinding[] = [];
  const taglineChars = Array.from(cfg.store.tagline.trim()).length;

  if (taglineChars === 0 || taglineChars > 100) {
    findings.push({
      code: "S01",
      severity: "error",
      title: `Tagline length invalid (${taglineChars} / 100 chars)`,
      detail: "itch.io rejects or truncates short descriptions longer than 100 characters.",
      auto_fixable: false,
      fix_hint: "Trim to <= 85 characters in Step 1.",
    });
  } else {
    findings.push({
      code: "S01",
      severity: taglineChars > 85 ? "warn" : "pass",
      title: `Tagline length optimal (${taglineChars} / 100 chars)`,
      detail: `Target \`${cfg.itch_user}/${cfg.itch_project}\` card-safe tagline.`,
      auto_fixable: false,
    });
  }

  const lowerHtml = cfg.store.description_html.toLowerCase();
  const hasBadHtml = ["<script", "<iframe", "<style", "javascript:"].some((t) =>
    lowerHtml.includes(t)
  );
  findings.push({
    code: "S02",
    severity: hasBadHtml ? "error" : "pass",
    title: hasBadHtml
      ? "Disallowed HTML tags stripped by itch.io"
      : `Store HTML clean (${Array.from(cfg.store.description_html).length} chars)`,
    detail: hasBadHtml
      ? "Remove <script>, <iframe>, <style>, or javascript: links."
      : "No disallowed HTML tags detected.",
    auto_fixable: false,
  });

  findings.push({
    code: "S03",
    severity: cfg.assets.cover.trim() ? "pass" : "warn",
    title: cfg.assets.cover.trim()
      ? "Cover image configured (630×500 target)"
      : "Cover image missing",
    detail: cfg.assets.cover.trim() || "Add a 630×500 PNG/JPG cover image.",
    auto_fixable: false,
  });

  findings.push({
    code: "S05",
    severity: cfg.assets.screenshots.filter((s) => s.trim()).length >= 3 ? "pass" : "warn",
    title: `${cfg.assets.screenshots.filter((s) => s.trim()).length} screenshot(s) ready`,
    detail: "3–6 screenshots recommended for best itch.io store conversion.",
    auto_fixable: false,
  });

  for (const ch of cfg.channels.filter((c) => c.enabled)) {
    const hasVer = /v\d|\d\.\d/i.test(ch.name);
    findings.push({
      code: "S11",
      severity: hasVer ? "warn" : "pass",
      channel: ch.name,
      title: hasVer
        ? `Channel \`${ch.name}\` contains a version number`
        : `Channel \`${ch.name}\` uses stable versionless name`,
      detail: hasVer
        ? "Remove version suffix so itch.io preserves Display Name & OS checkboxes across releases."
        : `Preserves "${ch.display_name || ch.name}" across future updates.`,
      auto_fixable: false,
    });

    if (ch.platform === "linux-appimage") {
      findings.push({
        code: "S07",
        severity: ch.wrap === "linux-appimage-itch-zip" ? "pass" : "warn",
        channel: ch.name,
        title:
          ch.wrap === "linux-appimage-itch-zip"
            ? `Linux AppImage \`${ch.name}\` auto-wrap enabled`
            : `Raw AppImage \`${ch.name}\` lacks .itch.toml & FUSE fallback`,
        detail:
          ch.wrap === "linux-appimage-itch-zip"
            ? "Auto-wraps .itch.toml + 0755 FUSE-fallback launch-app.sh + 0755 AppImage."
            : "Enable Linux itch-ready ZIP wrapping to prevent FUSE2 launch failures.",
        auto_fixable: true,
      });
    } else if (ch.platform === "linux-deb" || ch.platform === "linux-rpm") {
      findings.push({
        code: "S08",
        severity: ch.manual_web_only ? "pass" : "warn",
        channel: ch.name,
        title: ch.manual_web_only
          ? `\`${ch.name}\` marked as manual web-only .deb/.rpm`
          : `\`${ch.name}\` uses .deb/.rpm (skipped by itch desktop app)`,
        detail: "itch desktop app ignores .deb/.rpm — pair with an AppImage channel for 1-click play.",
        auto_fixable: false,
      });
    }
  }

  const passed = findings.filter((f) => f.severity === "pass").length;
  const warnings = findings.filter((f) => f.severity === "warn").length;
  const errors = findings.filter((f) => f.severity === "error").length;

  return {
    project: `${cfg.itch_user}/${cfg.itch_project}`,
    version: cfg.version,
    summary: {
      total: findings.length,
      passed,
      warnings,
      errors,
      shippable: errors === 0,
      tagline_chars: taglineChars,
      tagline_limit: 100,
    },
    findings,
  };
}

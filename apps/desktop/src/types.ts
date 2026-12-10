export type Locale = "zh" | "en" | "ja" | "ko";

export type ProjectPreset = "generic" | "unity" | "godot" | "webgl" | "tauri";

export type ChannelPlatform =
  | "windows"
  | "macos-arm64"
  | "macos-x64"
  | "macos-universal"
  | "linux-appimage"
  | "linux-deb"
  | "linux-rpm"
  | "linux-tar"
  | "webgl-html5"
  | "android"
  | "source"
  | "other";

export type WrapMode = "none" | "linux-appimage-itch-zip" | "webgl-clean-zip";

export interface StoreListingConfig {
  title: string;
  tagline: string;
  classification: string;
  description_html_file: string;
  description_html: string;
  tags: string[];
  website_url: string;
}

export interface StoreAssetsConfig {
  cover: string;
  banner: string;
  screenshots: string[];
}

export interface DevlogConfig {
  title: string;
  kind: string;
  body_markdown_file: string;
  body_markdown: string;
}

export interface GitHubSyncConfig {
  release_repo: string;
  tag_prefix: string;
}

export interface ChannelConfig {
  name: string;
  platform: ChannelPlatform;
  source: string;
  display_name: string;
  wrap: WrapMode;
  manual_web_only: boolean;
  launch_executable: string;
  enabled: boolean;
}

export interface ShipConfig {
  schema_version: number;
  itch_user: string;
  itch_project: string;
  version: string;
  out_dir: string;
  store: StoreListingConfig;
  assets: StoreAssetsConfig;
  devlog: DevlogConfig;
  github: GitHubSyncConfig;
  channels: ChannelConfig[];
}

export type PreflightSeverity = "pass" | "warn" | "error";

export interface PreflightFinding {
  code: string;
  severity: PreflightSeverity;
  title: string;
  detail: string;
  channel?: string;
  auto_fixable: boolean;
  fix_hint?: string;
}

export interface PreflightReport {
  project: string;
  version: string;
  summary: {
    total: number;
    passed: number;
    warnings: number;
    errors: number;
    shippable: boolean;
    tagline_chars: number;
    tagline_limit: number;
  };
  findings: PreflightFinding[];
}

export interface PackChannelReport {
  channel: string;
  wrap_mode: WrapMode;
  source_path: string;
  output_path: string;
  size_bytes: number;
  entries_written: number;
  stripped_junk_count: number;
  notes: string;
}

export interface PackSummary {
  out_dir: string;
  channels: PackChannelReport[];
}

export interface ButlerProbe {
  installed: boolean;
  binary_path?: string | null;
  version?: string | null;
  install_url: string;
}

export interface ButlerChannelPlan {
  channel: string;
  platform_label: string;
  display_name: string;
  target: string;
  artifact_path: string;
  artifact_exists: boolean;
  manual_web_only: boolean;
  args: string[];
  command_preview: string;
}

export interface ButlerPushOptions {
  dry_run: boolean;
  if_changed: boolean;
  auto_pack: boolean;
  channel_filter?: string | null;
}

export interface ButlerPushResult {
  channel: string;
  target: string;
  exit_code: number;
  success: boolean;
  dry_run: boolean;
  command_preview: string;
  logs: string[];
}

export interface BridgeStatus {
  running: boolean;
  port: number;
  endpoint: string;
}

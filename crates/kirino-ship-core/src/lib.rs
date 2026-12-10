//! Kirino Ship Core — Pure-Rust itch.io Preflight Auditor, Packager, Butler Bridge & Browser Payload Compiler.
//!
//! Zero LLM calls, zero telemetry, zero cloud accounts, 100% local & deterministic.

pub mod bridge_payload;
pub mod butler;
pub mod config;
pub mod image_meta;
pub mod packager;
pub mod preflight;

pub use bridge_payload::{
    build_extension_payload, export_payload_file, serve_local_bridge, BridgeChannelGuide,
    BridgeServerConfig, ShipExtensionPayload, DEFAULT_BRIDGE_PORT,
};
pub use butler::{
    build_push_plan, generate_github_actions_workflow, probe_butler, run_butler_push,
    ButlerChannelPlan, ButlerProbe, ButlerPushOptions, ButlerPushResult,
};
pub use config::{
    load_config, save_config, scaffold_starter_config, ChannelConfig, ChannelPlatform,
    DevlogConfig, GitHubSyncConfig, ProjectPreset, ShipConfig, StoreAssetsConfig,
    StoreListingConfig, WrapMode,
};
pub use image_meta::{inspect_image_file, ImageDimensions, ImageFormat};
pub use packager::{
    fix_webgl_zip, generate_itch_toml, pack_all_channels, wrap_linux_appimage_for_itch,
    PackChannelReport, PackSummary,
};
pub use preflight::{
    run_preflight, PreflightFinding, PreflightReport, PreflightSeverity, PreflightSummary,
};

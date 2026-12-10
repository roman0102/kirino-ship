use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Starter presets supported by `kirino-ship init`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectPreset {
    Generic,
    Unity,
    Godot,
    Webgl,
    Tauri,
}

impl Default for ProjectPreset {
    fn default() -> Self {
        Self::Generic
    }
}

/// Target platform classification for an itch.io release channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChannelPlatform {
    Windows,
    MacosArm64,
    MacosX64,
    MacosUniversal,
    LinuxAppimage,
    LinuxDeb,
    LinuxRpm,
    LinuxTar,
    WebglHtml5,
    Android,
    Source,
    Other,
}

impl ChannelPlatform {
    pub fn itch_os_label(&self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::MacosArm64 | Self::MacosX64 | Self::MacosUniversal => "macOS",
            Self::LinuxAppimage | Self::LinuxDeb | Self::LinuxRpm | Self::LinuxTar => "Linux",
            Self::WebglHtml5 => "HTML5 / Web (Play in browser)",
            Self::Android => "Android",
            Self::Source => "Source / Other",
            Self::Other => "Other",
        }
    }
}

/// Optional automatic packaging transform applied before `butler push`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WrapMode {
    /// Push source file or directory as-is.
    None,
    /// Wrap a Linux `.AppImage` into an itch-app-ready `.zip` containing `.itch.toml`,
    /// an executable `launch.sh` with automatic FUSE fallback, and `0755` AppImage.
    LinuxAppimageItchZip,
    /// Normalize a WebGL / HTML5 folder or `.zip` so `index.html` is guaranteed at ZIP root
    /// and junk files (`.DS_Store`, `__MACOSX`, `.git`) are stripped.
    WebglCleanZip,
}

impl Default for WrapMode {
    fn default() -> Self {
        Self::None
    }
}

/// Root configuration stored in `ship.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipConfig {
    /// Schema version (currently `1`).
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    /// itch.io username or studio slug (e.g., `kirinogo`).
    pub itch_user: String,
    /// itch.io project URL slug (e.g., `kirino-go`).
    pub itch_project: String,
    /// Semantic version string without leading `v` (e.g., `0.8.0`).
    pub version: String,
    /// Output staging directory for auto-wrapped artifacts (relative to `ship.toml`).
    #[serde(default = "default_out_dir")]
    pub out_dir: String,
    /// Store page fields (title, tagline, description, tags, links).
    pub store: StoreListingConfig,
    /// Visual store assets (cover, banner, screenshots).
    #[serde(default)]
    pub assets: StoreAssetsConfig,
    /// Optional Devlog announcement content for this release.
    #[serde(default)]
    pub devlog: DevlogConfig,
    /// Optional GitHub Releases sync metadata (for CI workflow generation).
    #[serde(default)]
    pub github: GitHubSyncConfig,
    /// Ordered list of build channels to preflight, wrap, and push via `butler`.
    #[serde(default)]
    pub channels: Vec<ChannelConfig>,
}

fn default_schema_version() -> u32 {
    1
}

fn default_out_dir() -> String {
    ".ship-out".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreListingConfig {
    /// Public display title on itch.io.
    pub title: String,
    /// Short description / tagline (itch.io enforces ~100 char soft/hard limit; <= 90 recommended).
    pub tagline: String,
    /// Classification (e.g. `Games`, `Tools`, `Game assets`).
    #[serde(default = "default_classification")]
    pub classification: String,
    /// Optional path to an HTML description file (relative to `ship.toml`).
    #[serde(default)]
    pub description_html_file: String,
    /// Inline HTML description (used when `description_html_file` is empty).
    #[serde(default)]
    pub description_html: String,
    /// Up to 10 itch.io discovery tags.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional project homepage URL.
    #[serde(default)]
    pub website_url: String,
}

fn default_classification() -> String {
    "Games".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoreAssetsConfig {
    /// Path to cover image (recommended 630x500 PNG/JPG/GIF).
    #[serde(default)]
    pub cover: String,
    /// Path to optional page banner image (recommended 960x280).
    #[serde(default)]
    pub banner: String,
    /// Ordered list of screenshot paths.
    #[serde(default)]
    pub screenshots: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DevlogConfig {
    /// Devlog post title.
    #[serde(default)]
    pub title: String,
    /// Category: `major-update`, `devlog`, `postmortem`, `announcement`.
    #[serde(default = "default_devlog_kind")]
    pub kind: String,
    /// Optional path to Markdown file containing the devlog body.
    #[serde(default)]
    pub body_markdown_file: String,
    /// Inline Markdown body (used when `body_markdown_file` is empty).
    #[serde(default)]
    pub body_markdown: String,
}

fn default_devlog_kind() -> String {
    "major-update".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GitHubSyncConfig {
    /// Optional `owner/repo` hosting signed release assets (e.g., `roman0102/kirino-go-releases`).
    #[serde(default)]
    pub release_repo: String,
    /// Optional URL template prefix for downloading release builds in CI.
    #[serde(default)]
    pub tag_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelConfig {
    /// Stable versionless butler channel name (e.g., `windows-desktop`, `html5`, `linux-appimage`).
    /// Keeping version numbers OUT of channel names preserves itch.io Display Name & OS flags across releases!
    pub name: String,
    /// Platform classification.
    pub platform: ChannelPlatform,
    /// Local file or directory path (relative to `ship.toml` or absolute).
    pub source: String,
    /// Recommended human-readable Display Name on itch.io (e.g., `Windows Installer (x64)`).
    #[serde(default)]
    pub display_name: String,
    /// Optional automatic repackaging step before pushing.
    #[serde(default)]
    pub wrap: WrapMode,
    /// Set true for `.deb`/`.rpm` or manual-only archives that the itch desktop app skips.
    #[serde(default)]
    pub manual_web_only: bool,
    /// Optional custom executable name inside a folder/AppImage when generating `.itch.toml`.
    #[serde(default)]
    pub launch_executable: String,
    /// Enable/disable channel without deleting it.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    true
}

impl ShipConfig {
    /// Resolve `itch_user/itch_project` butler target base.
    pub fn itch_target(&self) -> String {
        format!("{}/{}", self.itch_user.trim(), self.itch_project.trim())
    }

    /// Resolve the effective HTML description content (reading file if configured).
    pub fn resolve_description_html(&self, base_dir: &Path) -> Result<String> {
        if !self.store.description_html_file.trim().is_empty() {
            let p = resolve_rel(base_dir, &self.store.description_html_file);
            return fs::read_to_string(&p)
                .with_context(|| format!("Failed to read description HTML file: {}", p.display()));
        }
        Ok(self.store.description_html.clone())
    }

    /// Resolve the effective Devlog Markdown content (reading file if configured).
    pub fn resolve_devlog_markdown(&self, base_dir: &Path) -> Result<String> {
        if !self.devlog.body_markdown_file.trim().is_empty() {
            let p = resolve_rel(base_dir, &self.devlog.body_markdown_file);
            return fs::read_to_string(&p)
                .with_context(|| format!("Failed to read devlog markdown file: {}", p.display()));
        }
        Ok(self.devlog.body_markdown.clone())
    }

    /// Resolve the staging output directory path.
    pub fn resolve_out_dir(&self, base_dir: &Path) -> PathBuf {
        resolve_rel(base_dir, &self.out_dir)
    }
}

/// Resolve a relative path against `base_dir`, or return as-is if already absolute.
pub fn resolve_rel(base_dir: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw.trim());
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        base_dir.join(p)
    }
}

/// Load and parse a `ship.toml` file.
pub fn load_config(path: &Path) -> Result<ShipConfig> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("Failed to read config file: {}", path.display()))?;
    let cfg: ShipConfig = toml::from_str(&raw)
        .with_context(|| format!("Failed to parse TOML in {}", path.display()))?;
    Ok(cfg)
}

/// Serialize and save a `ship.toml` file cleanly.
pub fn save_config(path: &Path, cfg: &ShipConfig) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let body = toml::to_string_pretty(cfg).context("Failed to serialize ShipConfig to TOML")?;
    let with_header = format!(
        "# Kirino Ship manifest (https://github.com/roman0102/kirino-ship)\n# Keep channel names version-free so itch.io preserves Display Name & OS flags across releases!\n\n{}",
        body
    );
    fs::write(path, with_header)
        .with_context(|| format!("Failed to write config file: {}", path.display()))?;
    Ok(())
}

/// Build a friendly starter `ShipConfig` for a given engine/game preset.
pub fn scaffold_starter_config(
    preset: ProjectPreset,
    itch_user: &str,
    itch_project: &str,
    title: &str,
) -> ShipConfig {
    let channels = match preset {
        ProjectPreset::Webgl => vec![ChannelConfig {
            name: "html5".into(),
            platform: ChannelPlatform::WebglHtml5,
            source: "builds/web".into(),
            display_name: "Play in Browser (HTML5 / WebGL)".into(),
            wrap: WrapMode::WebglCleanZip,
            manual_web_only: false,
            launch_executable: String::new(),
            enabled: true,
        }],
        ProjectPreset::Tauri => vec![
            ChannelConfig {
                name: "windows-desktop".into(),
                platform: ChannelPlatform::Windows,
                source: "dist/app-x64-setup.exe".into(),
                display_name: "Windows Installer (x64)".into(),
                wrap: WrapMode::None,
                manual_web_only: false,
                launch_executable: String::new(),
                enabled: true,
            },
            ChannelConfig {
                name: "macos-arm64-desktop".into(),
                platform: ChannelPlatform::MacosArm64,
                source: "dist/app-aarch64.dmg".into(),
                display_name: "macOS Apple Silicon (ARM64)".into(),
                wrap: WrapMode::None,
                manual_web_only: false,
                launch_executable: String::new(),
                enabled: true,
            },
            ChannelConfig {
                name: "linux-appimage-desktop".into(),
                platform: ChannelPlatform::LinuxAppimage,
                source: "dist/app-amd64.AppImage".into(),
                display_name: "Linux Portable AppImage (itch app ready)".into(),
                wrap: WrapMode::LinuxAppimageItchZip,
                manual_web_only: false,
                launch_executable: String::new(),
                enabled: true,
            },
        ],
        ProjectPreset::Unity | ProjectPreset::Godot | ProjectPreset::Generic => vec![
            ChannelConfig {
                name: "windows-x64".into(),
                platform: ChannelPlatform::Windows,
                source: "builds/windows".into(),
                display_name: "Windows (64-bit)".into(),
                wrap: WrapMode::None,
                manual_web_only: false,
                launch_executable: String::new(),
                enabled: true,
            },
            ChannelConfig {
                name: "macos-universal".into(),
                platform: ChannelPlatform::MacosUniversal,
                source: "builds/macos".into(),
                display_name: "macOS (Apple Silicon & Intel)".into(),
                wrap: WrapMode::None,
                manual_web_only: false,
                launch_executable: String::new(),
                enabled: true,
            },
            ChannelConfig {
                name: "linux-x64".into(),
                platform: ChannelPlatform::LinuxTar,
                source: "builds/linux".into(),
                display_name: "Linux (64-bit)".into(),
                wrap: WrapMode::None,
                manual_web_only: false,
                launch_executable: String::new(),
                enabled: true,
            },
            ChannelConfig {
                name: "html5".into(),
                platform: ChannelPlatform::WebglHtml5,
                source: "builds/webgl".into(),
                display_name: "Web Playable (HTML5)".into(),
                wrap: WrapMode::WebglCleanZip,
                manual_web_only: false,
                launch_executable: String::new(),
                enabled: true,
            },
        ],
    };

    ShipConfig {
        schema_version: 1,
        itch_user: itch_user.to_string(),
        itch_project: itch_project.to_string(),
        version: "0.1.0".to_string(),
        out_dir: default_out_dir(),
        store: StoreListingConfig {
            title: title.to_string(),
            tagline: "Fast, cozy indie game built with love — playable on Windows, macOS, Linux & Web."
                .to_string(),
            classification: if matches!(preset, ProjectPreset::Tauri) {
                "Tools".to_string()
            } else {
                "Games".to_string()
            },
            description_html_file: String::new(),
            description_html: format!(
                "<h2>{}</h2>\n<p>Replace this with your game pitch, controls, and feature highlights.</p>\n<ul>\n  <li><strong>Feature 1</strong> — Clear, punchy player benefit.</li>\n  <li><strong>Feature 2</strong> — Zero-friction controls &amp; replayability.</li>\n</ul>",
                title
            ),
            tags: vec!["indie".into(), "singleplayer".into()],
            website_url: String::new(),
        },
        assets: StoreAssetsConfig {
            cover: "store/cover-630x500.png".into(),
            banner: "store/banner-960x280.png".into(),
            screenshots: vec![
                "store/screenshot-01.png".into(),
                "store/screenshot-02.png".into(),
                "store/screenshot-03.png".into(),
            ],
        },
        devlog: DevlogConfig {
            title: format!("{} v0.1.0 is now live!", title),
            kind: "major-update".into(),
            body_markdown_file: String::new(),
            body_markdown: "### What's New\n- Initial release shipped cleanly with **Kirino Ship**!\n- Tested across desktop and web channels.".into(),
        },
        github: GitHubSyncConfig {
            release_repo: String::new(),
            tag_prefix: "v".into(),
        },
        channels,
    }
}

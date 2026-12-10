import { useEffect, useMemo, useState } from "react";
import {
  CheckCircle2,
  ClipboardCopy,
  FileCode2,
  FolderOpen,
  Package,
  Play,
  Plus,
  Radio,
  RefreshCw,
  Rocket,
  Save,
  ShieldCheck,
  Sparkles,
  Trash2,
} from "lucide-react";
import {
  buildPushPlan,
  createKirinoGoSampleConfig,
  exportPayloadJson,
  generateCiWorkflow,
  loadShipConfig,
  packChannels,
  pickTomlFile,
  probeButler,
  runPreflight,
  saveShipConfig,
  saveTomlDialog,
  startButlerPush,
  syncLocalBridge,
} from "./api";
import { I18N } from "./i18n";
import type {
  BridgeStatus,
  ButlerChannelPlan,
  ButlerProbe,
  ChannelConfig,
  ChannelPlatform,
  Locale,
  PreflightReport,
  ShipConfig,
  WrapMode,
} from "./types";

type StepId = "store" | "channels" | "preflight" | "ship";

const PLATFORMS: { value: ChannelPlatform; label: string }[] = [
  { value: "windows", label: "Windows" },
  { value: "macos-arm64", label: "macOS (Apple Silicon ARM64)" },
  { value: "macos-x64", label: "macOS (Intel x64)" },
  { value: "macos-universal", label: "macOS (Universal)" },
  { value: "linux-appimage", label: "Linux (AppImage · itch app)" },
  { value: "linux-deb", label: "Linux (.deb manual web)" },
  { value: "linux-rpm", label: "Linux (.rpm manual web)" },
  { value: "linux-tar", label: "Linux (.tar.gz / folder)" },
  { value: "webgl-html5", label: "HTML5 / WebGL (Play in browser)" },
  { value: "android", label: "Android (.apk)" },
  { value: "other", label: "Other / CLI" },
];

export default function App() {
  const [locale, setLocale] = useState<Locale>("zh");
  const t = I18N[locale];

  const [step, setStep] = useState<StepId>("store");
  const [configPath, setConfigPath] = useState<string>("");
  const [config, setConfig] = useState<ShipConfig>(() => createKirinoGoSampleConfig());
  const [descMode, setDescMode] = useState<"edit" | "preview">("edit");
  const [preflight, setPreflight] = useState<PreflightReport | null>(null);
  const [onlyIssues, setOnlyIssues] = useState(false);

  const [butler, setButler] = useState<ButlerProbe>({
    installed: false,
    install_url: "https://itch.io/docs/butler/installing.html",
  });
  const [pushMode, setPushMode] = useState<"direct" | "copy">("direct");
  const [dryRun, setDryRun] = useState(false);
  const [plans, setPlans] = useState<ButlerChannelPlan[]>([]);
  const [pushing, setPushing] = useState(false);
  const [pushLogs, setPushLogs] = useState<string[]>([]);

  const [bridge, setBridge] = useState<BridgeStatus>({
    running: false,
    port: 47891,
    endpoint: "http://127.0.0.1:47891/payload",
  });

  const [ciModalYaml, setCiModalYaml] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);

  const baseDir = useMemo(() => {
    if (!configPath) return ".";
    const idx = Math.max(configPath.lastIndexOf("/"), configPath.lastIndexOf("\\"));
    return idx > 0 ? configPath.slice(0, idx) : ".";
  }, [configPath]);

  const taglineChars = useMemo(
    () => Array.from(config.store.tagline.trim()).length,
    [config.store.tagline]
  );

  function showToast(msg: string) {
    setToast(msg);
    window.setTimeout(() => {
      setToast((cur) => (cur === msg ? null : cur));
    }, 2600);
  }

  useEffect(() => {
    probeButler().then((p) => {
      setButler(p);
      if (!p.installed) setPushMode("copy");
    });
  }, []);

  useEffect(() => {
    runPreflight(config, baseDir).then(setPreflight);
    buildPushPlan(config, baseDir, {
      dry_run: dryRun,
      if_changed: true,
      auto_pack: true,
      channel_filter: null,
    }).then(setPlans);
    if (bridge.running) {
      syncLocalBridge(config, baseDir, true).then(setBridge).catch(() => {});
    }
  }, [config, baseDir, dryRun]);

  async function handleOpenConfig() {
    const picked = await pickTomlFile();
    if (!picked) {
      setConfig(createKirinoGoSampleConfig());
      showToast(t.loadDemo);
      return;
    }
    const loaded = await loadShipConfig(picked);
    setConfigPath(picked);
    setConfig(loaded);
  }

  async function handleSaveConfig() {
    let target = configPath;
    if (!target) {
      const picked = await saveTomlDialog("ship.toml");
      target = picked || "ship.toml";
      setConfigPath(target);
    }
    await saveShipConfig(target, config);
    showToast(t.savedToast);
  }

  async function handlePackAll() {
    try {
      const summary = await packChannels(config, baseDir);
      const wrappedCount = summary.channels.filter((c) => c.wrap_mode !== "none").length;
      setPushLogs((prev) => [
        ...prev,
        `[pack] Output -> ${summary.out_dir}`,
        ...summary.channels.map((c) => `  • ${c.channel}: ${c.notes}`),
      ]);
      showToast(`${t.packedToast} (${wrappedCount})`);
    } catch (e) {
      showToast(String(e));
    }
  }

  async function handlePushAll() {
    if (pushMode === "copy" || !butler.installed) {
      const allCmds = plans.map((p) => p.command_preview).join("\n");
      await navigator.clipboard.writeText(allCmds);
      showToast(t.copiedToast);
      return;
    }
    setPushing(true);
    setPushLogs([]);
    try {
      await startButlerPush(
        config,
        baseDir,
        { dry_run: dryRun, if_changed: true, auto_pack: true, channel_filter: null },
        (line) => setPushLogs((prev) => [...prev, line]),
        (results, error) => {
          setPushing(false);
          if (error) {
            setPushLogs((prev) => [...prev, `[error] ${error}`]);
          } else {
            const ok = results.filter((r) => r.success).length;
            setPushLogs((prev) => [
              ...prev,
              `[done] ${ok}/${results.length} channel(s) pushed cleanly.`,
            ]);
          }
        }
      );
    } catch (e) {
      setPushing(false);
      setPushLogs((prev) => [...prev, `[error] ${String(e)}`]);
    }
  }

  async function handleToggleBridge() {
    const next = !bridge.running;
    const st = await syncLocalBridge(config, baseDir, next);
    setBridge(st);
    showToast(st.running ? t.bridgeOn : "Bridge stopped");
  }

  async function handleExportPayload() {
    const path = await exportPayloadJson(config, baseDir);
    showToast(`Exported -> ${path}`);
  }

  async function handleOpenCiModal() {
    const yaml = await generateCiWorkflow(config);
    setCiModalYaml(yaml);
  }

  function updateChannel(index: number, patch: Partial<ChannelConfig>) {
    setConfig((prev) => ({
      ...prev,
      channels: prev.channels.map((c, i) => (i === index ? { ...c, ...patch } : c)),
    }));
  }

  function addChannel() {
    const next: ChannelConfig = {
      name: `channel-${config.channels.length + 1}`,
      platform: "webgl-html5",
      source: "builds/web",
      display_name: "Play in Browser (HTML5 / WebGL)",
      wrap: "webgl-clean-zip",
      manual_web_only: false,
      launch_executable: "",
      enabled: true,
    };
    setConfig((prev) => ({ ...prev, channels: [...prev.channels, next] }));
  }

  function removeChannel(index: number) {
    setConfig((prev) => ({
      ...prev,
      channels: prev.channels.filter((_, i) => i !== index),
    }));
  }

  const visibleFindings = useMemo(() => {
    if (!preflight) return [];
    return onlyIssues
      ? preflight.findings.filter((f) => f.severity !== "pass")
      : preflight.findings;
  }, [preflight, onlyIssues]);

  return (
    <div className="ks-shell">
      <header className="ks-topbar">
        <div className="ks-brand-wrap">
          <img src="/logo.png" alt="Kirino Ship" className="ks-brand-logo" />
          <span className="ks-brand-name">{t.appName}</span>
          <span className="ks-brand-ver">v0.1.0</span>
          <span className="ks-pill-mint">{t.freeBadge}</span>
          <span className="ks-pill-purple">{t.localBadge}</span>
        </div>

        <div className="ks-top-actions">
          <button className="ks-btn" onClick={handleOpenConfig}>
            <FolderOpen size={14} />
            {t.openConfig}
          </button>
          <button className="ks-btn ks-btn-mint" onClick={handleSaveConfig}>
            <Save size={14} />
            {t.saveConfig}
          </button>
          <select
            className="ks-select"
            style={{ width: 92, padding: "5px 8px" }}
            value={locale}
            onChange={(e) => setLocale(e.target.value as Locale)}
            aria-label="Language"
          >
            <option value="zh">中文</option>
            <option value="en">EN</option>
            <option value="ja">日本語</option>
            <option value="ko">한국어</option>
          </select>
        </div>
      </header>

      <aside className="ks-sidebar">
        <nav className="ks-steps" aria-label="Release workflow">
          <button
            className={`ks-step-btn ${step === "store" ? "active" : ""}`}
            onClick={() => setStep("store")}
          >
            <Sparkles size={16} className="ks-step-icon" />
            <div>
              <div className="ks-step-title">{t.step1Title}</div>
              <div className="ks-step-sub">{t.step1Sub}</div>
            </div>
          </button>

          <button
            className={`ks-step-btn ${step === "channels" ? "active" : ""}`}
            onClick={() => setStep("channels")}
          >
            <Package size={16} className="ks-step-icon" />
            <div>
              <div className="ks-step-title">{t.step2Title}</div>
              <div className="ks-step-sub">{t.step2Sub}</div>
            </div>
          </button>

          <button
            className={`ks-step-btn ${step === "preflight" ? "active" : ""}`}
            onClick={() => setStep("preflight")}
          >
            <ShieldCheck size={16} className="ks-step-icon" />
            <div>
              <div className="ks-step-title">{t.step3Title}</div>
              <div className="ks-step-sub">{t.step3Sub}</div>
            </div>
          </button>

          <button
            className={`ks-step-btn ${step === "ship" ? "active" : ""}`}
            onClick={() => setStep("ship")}
          >
            <Rocket size={16} className="ks-step-icon" />
            <div>
              <div className="ks-step-title">{t.step4Title}</div>
              <div className="ks-step-sub">{t.step4Sub}</div>
            </div>
          </button>
        </nav>

        <div className="ks-sidebar-foot">
          <div className="ks-status-row">
            <span>
              <span
                className={`ks-dot ${preflight?.summary.shippable ? "ks-dot-mint" : "ks-dot-danger"}`}
              />
              Preflight
            </span>
            <strong>
              {preflight ? `${preflight.summary.passed}/${preflight.summary.total}` : "—"}
            </strong>
          </div>
          <div className="ks-status-row">
            <span>
              <span className={`ks-dot ${butler.installed ? "ks-dot-mint" : "ks-dot-purple"}`} />
              butler CLI
            </span>
            <strong>{butler.installed ? "OK" : "Copy"}</strong>
          </div>
          <div className="ks-status-row">
            <span>
              <span className={`ks-dot ${bridge.running ? "ks-dot-mint" : "ks-dot-purple"}`} />
              Chrome Bridge
            </span>
            <strong>{bridge.running ? "LIVE" : "OFF"}</strong>
          </div>
        </div>
      </aside>

      <main className="ks-main">
        <div className="ks-container">
          {step === "store" && (
            <>
              <section className="ks-card">
                <div className="ks-card-head">
                  <h2 className="ks-card-title">
                    <Sparkles size={16} color="#a78bfa" />
                    {t.step1Title}
                  </h2>
                  <button
                    className="ks-btn"
                    onClick={() => {
                      setConfig(createKirinoGoSampleConfig());
                      showToast(t.loadDemo);
                    }}
                  >
                    {t.loadDemo}
                  </button>
                </div>

                <div className="ks-grid-3">
                  <label className="ks-field">
                    <span className="ks-label">{t.itchUser}</span>
                    <input
                      className="ks-input"
                      value={config.itch_user}
                      onChange={(e) => setConfig({ ...config, itch_user: e.target.value })}
                    />
                  </label>
                  <label className="ks-field">
                    <span className="ks-label">{t.itchProject}</span>
                    <input
                      className="ks-input"
                      value={config.itch_project}
                      onChange={(e) => setConfig({ ...config, itch_project: e.target.value })}
                    />
                  </label>
                  <label className="ks-field">
                    <span className="ks-label">{t.version}</span>
                    <input
                      className="ks-input"
                      value={config.version}
                      onChange={(e) => setConfig({ ...config, version: e.target.value })}
                    />
                  </label>
                </div>

                <div className="ks-grid-2" style={{ marginTop: 12 }}>
                  <label className="ks-field">
                    <span className="ks-label">{t.gameTitle}</span>
                    <input
                      className="ks-input"
                      value={config.store.title}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          store: { ...config.store, title: e.target.value },
                        })
                      }
                    />
                  </label>
                  <label className="ks-field">
                    <span className="ks-label">{t.classification}</span>
                    <select
                      className="ks-select"
                      value={config.store.classification}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          store: { ...config.store, classification: e.target.value },
                        })
                      }
                    >
                      <option value="Games">Games</option>
                      <option value="Tools">Tools</option>
                      <option value="Game assets">Game assets</option>
                    </select>
                  </label>
                </div>

                <div className="ks-field" style={{ marginTop: 12 }}>
                  <div className="ks-label">
                    <span>{t.tagline}</span>
                    <span style={{ color: taglineChars > 100 ? "#ef5350" : "#2edba8" }}>
                      {taglineChars} / 100
                    </span>
                  </div>
                  <input
                    className="ks-input"
                    value={config.store.tagline}
                    onChange={(e) =>
                      setConfig({
                        ...config,
                        store: { ...config.store, tagline: e.target.value },
                      })
                    }
                  />
                  <div className="ks-meter-bar">
                    <div
                      className={`ks-meter-fill ${taglineChars > 100 ? "over" : ""}`}
                      style={{ width: `${Math.min(100, taglineChars)}%` }}
                    />
                  </div>
                  <span className={`ks-hint ${taglineChars > 100 ? "err" : "ok"}`}>
                    {taglineChars > 100 ? t.taglineHintOver : t.taglineHintOk}
                  </span>
                </div>

                <div className="ks-field" style={{ marginTop: 14 }}>
                  <div className="ks-label">
                    <span>{t.descriptionHtml}</span>
                    <div className="ks-seg">
                      <button
                        type="button"
                        className={descMode === "edit" ? "active" : ""}
                        onClick={() => setDescMode("edit")}
                      >
                        {t.editMode}
                      </button>
                      <button
                        type="button"
                        className={descMode === "preview" ? "active" : ""}
                        onClick={() => setDescMode("preview")}
                      >
                        {t.previewMode}
                      </button>
                    </div>
                  </div>
                  {descMode === "edit" ? (
                    <textarea
                      className="ks-textarea"
                      style={{ minHeight: 165 }}
                      value={config.store.description_html}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          store: { ...config.store, description_html: e.target.value },
                        })
                      }
                    />
                  ) : (
                    <div
                      className="ks-html-preview"
                      dangerouslySetInnerHTML={{ __html: config.store.description_html }}
                    />
                  )}
                </div>
              </section>

              <section className="ks-card">
                <div className="ks-card-head">
                  <h3 className="ks-card-title">{t.devlogSection}</h3>
                </div>
                <div className="ks-grid-2">
                  <label className="ks-field">
                    <span className="ks-label">{t.devlogTitle}</span>
                    <input
                      className="ks-input"
                      value={config.devlog.title}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          devlog: { ...config.devlog, title: e.target.value },
                        })
                      }
                    />
                  </label>
                  <label className="ks-field">
                    <span className="ks-label">{t.devlogKind}</span>
                    <select
                      className="ks-select"
                      value={config.devlog.kind}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          devlog: { ...config.devlog, kind: e.target.value },
                        })
                      }
                    >
                      <option value="major-update">Major Update</option>
                      <option value="devlog">Devlog</option>
                      <option value="announcement">Announcement</option>
                      <option value="postmortem">Postmortem</option>
                    </select>
                  </label>
                </div>
                <label className="ks-field" style={{ marginTop: 10 }}>
                  <span className="ks-label">{t.devlogBody}</span>
                  <textarea
                    className="ks-textarea"
                    value={config.devlog.body_markdown}
                    onChange={(e) =>
                      setConfig({
                        ...config,
                        devlog: { ...config.devlog, body_markdown: e.target.value },
                      })
                    }
                  />
                </label>
              </section>

              <section className="ks-card">
                <div className="ks-card-head">
                  <h3 className="ks-card-title">{t.assetsSection}</h3>
                </div>
                <div className="ks-grid-2">
                  <label className="ks-field">
                    <span className="ks-label">{t.coverLabel}</span>
                    <input
                      className="ks-input"
                      value={config.assets.cover}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          assets: { ...config.assets, cover: e.target.value },
                        })
                      }
                    />
                  </label>
                  <label className="ks-field">
                    <span className="ks-label">{t.bannerLabel}</span>
                    <input
                      className="ks-input"
                      value={config.assets.banner}
                      onChange={(e) =>
                        setConfig({
                          ...config,
                          assets: { ...config.assets, banner: e.target.value },
                        })
                      }
                    />
                  </label>
                </div>
                <label className="ks-field" style={{ marginTop: 10 }}>
                  <span className="ks-label">{t.screenshotsLabel}</span>
                  <textarea
                    className="ks-textarea"
                    style={{ minHeight: 82 }}
                    value={config.assets.screenshots.join("\n")}
                    onChange={(e) =>
                      setConfig({
                        ...config,
                        assets: {
                          ...config.assets,
                          screenshots: e.target.value
                            .split("\n")
                            .map((s) => s.trim())
                            .filter(Boolean),
                        },
                      })
                    }
                  />
                </label>
              </section>
            </>
          )}

          {step === "channels" && (
            <>
              <div className="ks-tip-banner">{t.versionlessTip}</div>

              <section className="ks-card">
                <div className="ks-card-head">
                  <h2 className="ks-card-title">
                    <Package size={16} color="#a78bfa" />
                    {t.step2Title} ({config.channels.length})
                  </h2>
                  <div className="ks-flex-row">
                    <button className="ks-btn ks-btn-mint" onClick={handlePackAll}>
                      <Package size={14} />
                      {t.autoPackAll}
                    </button>
                    <button className="ks-btn ks-btn-primary" onClick={addChannel}>
                      <Plus size={14} />
                      {t.addChannel}
                    </button>
                  </div>
                </div>

                <div style={{ display: "flex", flexDirection: "column", gap: 12 }}>
                  {config.channels.map((ch, idx) => (
                    <div key={`${ch.name}-${idx}`} className="ks-channel-item">
                      <div className="ks-grid-3">
                        <label className="ks-field">
                          <span className="ks-label">{t.channelName}</span>
                          <input
                            className="ks-input"
                            value={ch.name}
                            onChange={(e) => updateChannel(idx, { name: e.target.value })}
                          />
                        </label>
                        <label className="ks-field">
                          <span className="ks-label">{t.channelPlatform}</span>
                          <select
                            className="ks-select"
                            value={ch.platform}
                            onChange={(e) =>
                              updateChannel(idx, {
                                platform: e.target.value as ChannelPlatform,
                              })
                            }
                          >
                            {PLATFORMS.map((p) => (
                              <option key={p.value} value={p.value}>
                                {p.label}
                              </option>
                            ))}
                          </select>
                        </label>
                        <label className="ks-field">
                          <span className="ks-label">{t.channelDisplay}</span>
                          <input
                            className="ks-input"
                            value={ch.display_name}
                            onChange={(e) =>
                              updateChannel(idx, { display_name: e.target.value })
                            }
                          />
                        </label>
                      </div>

                      <div className="ks-grid-2">
                        <label className="ks-field">
                          <span className="ks-label">{t.channelSource}</span>
                          <input
                            className="ks-input"
                            value={ch.source}
                            onChange={(e) => updateChannel(idx, { source: e.target.value })}
                          />
                        </label>
                        <label className="ks-field">
                          <span className="ks-label">{t.channelWrap}</span>
                          <select
                            className="ks-select"
                            value={ch.wrap}
                            onChange={(e) =>
                              updateChannel(idx, { wrap: e.target.value as WrapMode })
                            }
                          >
                            <option value="none">{t.wrapNone}</option>
                            <option value="linux-appimage-itch-zip">{t.wrapAppimage}</option>
                            <option value="webgl-clean-zip">{t.wrapWebgl}</option>
                          </select>
                        </label>
                      </div>

                      <div
                        style={{
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "space-between",
                        }}
                      >
                        <label className="ks-flex-row" style={{ fontSize: 12, color: "#b8c3dc" }}>
                          <input
                            type="checkbox"
                            checked={ch.manual_web_only}
                            onChange={(e) =>
                              updateChannel(idx, { manual_web_only: e.target.checked })
                            }
                          />
                          {t.manualWebOnly}
                        </label>
                        <button
                          className="ks-btn ks-btn-danger"
                          style={{ padding: "4px 9px", fontSize: 11.5 }}
                          onClick={() => removeChannel(idx)}
                        >
                          <Trash2 size={13} />
                          {t.remove}
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              </section>
            </>
          )}

          {step === "preflight" && preflight && (
            <section className="ks-card">
              <div className="ks-card-head">
                <div>
                  <h2 className="ks-card-title">
                    <ShieldCheck
                      size={17}
                      color={preflight.summary.shippable ? "#2edba8" : "#ef5350"}
                    />
                    {preflight.summary.shippable ? t.shippableReady : t.shippableBlocked}
                  </h2>
                  <div className="ks-hint" style={{ marginTop: 4 }}>
                    PASS {preflight.summary.passed} · WARN {preflight.summary.warnings} · FAIL{" "}
                    {preflight.summary.errors} · Tagline {preflight.summary.tagline_chars}/
                    {preflight.summary.tagline_limit}
                  </div>
                </div>

                <div className="ks-flex-row">
                  <div className="ks-seg">
                    <button
                      type="button"
                      className={!onlyIssues ? "active" : ""}
                      onClick={() => setOnlyIssues(false)}
                    >
                      {t.filterAll}
                    </button>
                    <button
                      type="button"
                      className={onlyIssues ? "active" : ""}
                      onClick={() => setOnlyIssues(true)}
                    >
                      {t.filterIssues}
                    </button>
                  </div>
                  <button
                    className="ks-btn"
                    onClick={() => runPreflight(config, baseDir).then(setPreflight)}
                  >
                    <RefreshCw size={14} />
                    {t.runPreflight}
                  </button>
                </div>
              </div>

              <div style={{ display: "flex", flexDirection: "column", gap: 9 }}>
                {visibleFindings.map((f, idx) => (
                  <div key={`${f.code}-${idx}`} className={`ks-finding ${f.severity}`}>
                    <div style={{ display: "flex", gap: 10, alignItems: "flex-start" }}>
                      <span className={`ks-code-badge ${f.severity}`}>{f.code}</span>
                      <div>
                        <div style={{ fontWeight: 600 }}>
                          {f.title}
                          {f.channel && (
                            <span
                              style={{
                                marginLeft: 8,
                                fontSize: 11,
                                color: "#a78bfa",
                                fontFamily: "ui-monospace, monospace",
                              }}
                            >
                              [{f.channel}]
                            </span>
                          )}
                        </div>
                        <div className="ks-hint" style={{ marginTop: 2 }}>
                          {f.detail}
                        </div>
                        {f.fix_hint && (
                          <div className="ks-hint ok" style={{ marginTop: 4 }}>
                            → {f.fix_hint}
                          </div>
                        )}
                      </div>
                    </div>
                    {f.auto_fixable && (
                      <button
                        className="ks-btn ks-btn-mint"
                        style={{ flexShrink: 0 }}
                        onClick={handlePackAll}
                      >
                        <Package size={13} />
                        Auto-Fix
                      </button>
                    )}
                  </div>
                ))}
              </div>
            </section>
          )}

          {step === "ship" && (
            <>
              <section className="ks-card">
                <div className="ks-card-head">
                  <div>
                    <h2 className="ks-card-title">
                      <Rocket size={16} color="#2edba8" />
                      {t.butlerCardTitle}
                    </h2>
                    <div className="ks-hint" style={{ marginTop: 3 }}>
                      {butler.installed
                        ? `${t.butlerDetected} (${butler.version || "ready"})`
                        : t.butlerMissing}
                    </div>
                  </div>
                  <div className="ks-seg">
                    <button
                      type="button"
                      className={pushMode === "direct" ? "active" : ""}
                      onClick={() => setPushMode("direct")}
                    >
                      {t.directPushMode}
                    </button>
                    <button
                      type="button"
                      className={pushMode === "copy" ? "active" : ""}
                      onClick={() => setPushMode("copy")}
                    >
                      {t.copyCmdMode}
                    </button>
                  </div>
                </div>

                <div className="ks-flex-row" style={{ marginBottom: 12 }}>
                  <label className="ks-flex-row" style={{ fontSize: 12.5, color: "#b8c3dc" }}>
                    <input
                      type="checkbox"
                      checked={dryRun}
                      onChange={(e) => setDryRun(e.target.checked)}
                    />
                    {t.dryRunLabel}
                  </label>
                  <button
                    className="ks-btn ks-btn-primary"
                    disabled={pushing}
                    onClick={handlePushAll}
                  >
                    {pushMode === "direct" && butler.installed ? (
                      <>
                        <Play size={14} />
                        {t.pushAllNow}
                      </>
                    ) : (
                      <>
                        <ClipboardCopy size={14} />
                        {t.copyAllCmds}
                      </>
                    )}
                  </button>
                  <button className="ks-btn ks-btn-mint" onClick={handleOpenCiModal}>
                    <FileCode2 size={14} />
                    {t.ciGenBtn}
                  </button>
                </div>

                <div className="ks-terminal">
                  {pushLogs.length > 0
                    ? pushLogs.join("\n")
                    : plans
                        .map((p) => `# ${p.display_name} (${p.platform_label})\n${p.command_preview}`)
                        .join("\n\n")}
                </div>
              </section>

              <section className="ks-card">
                <div className="ks-card-head">
                  <div>
                    <h2 className="ks-card-title">
                      <Radio size={16} color="#a78bfa" />
                      {t.bridgeCardTitle}
                    </h2>
                    <div className="ks-hint" style={{ marginTop: 3 }}>
                      {t.bridgeDesc}
                    </div>
                  </div>
                </div>

                <div className="ks-flex-row" style={{ marginBottom: 12 }}>
                  <button
                    className={`ks-btn ${bridge.running ? "ks-btn-mint" : "ks-btn-primary"}`}
                    onClick={handleToggleBridge}
                  >
                    <CheckCircle2 size={14} />
                    {bridge.running ? t.bridgeOn : t.bridgeOff}
                  </button>
                  <button className="ks-btn" onClick={handleExportPayload}>
                    <Save size={14} />
                    {t.exportPayloadBtn}
                  </button>
                </div>

                <div className="ks-steps-box">
                  <strong style={{ color: "#eef2fb" }}>{t.bridgeStepsTitle}</strong>
                  <div>{t.bridgeStep1}</div>
                  <div>{t.bridgeStep2}</div>
                  <div>{t.bridgeStep3}</div>
                </div>
              </section>
            </>
          )}
        </div>
      </main>

      {ciModalYaml && (
        <div className="ks-modal-backdrop" onClick={() => setCiModalYaml(null)}>
          <div className="ks-modal" onClick={(e) => e.stopPropagation()}>
            <div className="ks-card-head" style={{ marginBottom: 0 }}>
              <h3 className="ks-card-title">{t.ciModalTitle}</h3>
              <div className="ks-flex-row">
                <button
                  className="ks-btn ks-btn-mint"
                  onClick={async () => {
                    await navigator.clipboard.writeText(ciModalYaml);
                    showToast(t.copiedToast);
                  }}
                >
                  <ClipboardCopy size={14} />
                  {t.copyYaml}
                </button>
                <button className="ks-btn" onClick={() => setCiModalYaml(null)}>
                  ✕
                </button>
              </div>
            </div>
            <div className="ks-hint">{t.ciModalDesc}</div>
            <pre className="ks-terminal" style={{ maxHeight: "55vh", margin: 0 }}>
              {ciModalYaml}
            </pre>
          </div>
        </div>
      )}

      {toast && <div className="ks-toast">{toast}</div>}
    </div>
  );
}

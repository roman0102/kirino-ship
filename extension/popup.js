const BRIDGE_URL = "http://127.0.0.1:47891/payload";

const I18N = {
  zh: {
    subtitle: "itch.io 本地一键填表助手 · 零密码",
    syncBtn: "同步本地",
    importJson: "导入 kirino-ship-payload.json",
    fillStore: "一键填入商店主页（标题 / 简介 / HTML）",
    fillDevlog: "一键填入 Devlog 更新日志",
    showOverlay: "在页面显示 Display Name 复制浮窗",
    safetyNote: "仅填入表单，不触碰密码与验证码 · 由你核对后点 Save",
    bridgeChecking: "正在检测本地 Kirino Ship...",
    bridgeOk: "本地桥已连接 (127.0.0.1:47891)",
    bridgeOffline: "未检测到本地桥（可导入 JSON）",
    sourceBridge: "来源：本地实时同步",
    sourceFile: "来源：已导入 JSON",
    notItchTab: "请先打开 itch.io 的 Edit game 或 New Devlog 页面再点填入。",
    filledOk: "已填入：",
    noFieldsFound: "当前页面未找到对应表单字段，请确认已在 Edit game 或 New Devlog 编辑页。",
    overlayShown: "已在页面右下角显示 Display Name 一键复制浮窗！",
    jsonInvalid: "JSON 文件格式无效，请使用 kirino-ship export-payload 导出的文件。",
  },
  en: {
    subtitle: "Local itch.io form-fill helper · zero credentials",
    syncBtn: "Sync Local",
    importJson: "Load kirino-ship-payload.json",
    fillStore: "Fill Store Listing (Title / Tagline / HTML)",
    fillDevlog: "Fill Devlog Post (Title / Markdown)",
    showOverlay: "Show Display Name Copy Overlay on Page",
    safetyNote: "Fills fields only — never touches passwords or captchas. Review & click Save.",
    bridgeChecking: "Checking local Kirino Ship bridge...",
    bridgeOk: "Local bridge connected (127.0.0.1:47891)",
    bridgeOffline: "Local bridge offline (load JSON instead)",
    sourceBridge: "Source: Live Local Bridge",
    sourceFile: "Source: Imported JSON",
    notItchTab: "Open an itch.io Edit Game or New Devlog page first.",
    filledOk: "Filled: ",
    noFieldsFound: "No matching itch.io form inputs detected on this tab.",
    overlayShown: "Toggled Display Name checklist overlay on the page!",
    jsonInvalid: "Invalid payload JSON. Export one using Kirino Ship.",
  },
};

let lang = "zh";
let activePayload = null;

function t(key) {
  return (I18N[lang] && I18N[lang][key]) || I18N.en[key] || key;
}

function applyLocale() {
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const k = el.getAttribute("data-i18n");
    if (k) el.textContent = t(k);
  });
}

function setFeedback(msg, isError = false) {
  const el = document.getElementById("feedback");
  el.textContent = msg;
  el.classList.remove("ks-hidden", "ks-feedback-err");
  if (isError) el.classList.add("ks-feedback-err");
}

function renderPayload(payload, sourceLabel) {
  activePayload = payload;
  const card = document.getElementById("summary-card");
  card.classList.remove("ks-hidden");
  document.getElementById("payload-source").textContent = sourceLabel;
  document.getElementById("sum-title").textContent = payload.store?.title || payload.itch_project || "Untitled";
  document.getElementById("sum-version").textContent = `v${payload.version || "0.0.0"}`;
  document.getElementById("sum-target").textContent = `${payload.itch_user || "?"}/${payload.itch_project || "?"}`;

  const tagline = payload.store?.tagline || "";
  const count = Array.from(tagline).length;
  const meter = document.getElementById("sum-tagline-meter");
  meter.textContent = `${count} / 100`;
  meter.classList.toggle("ks-meter-over", count > 100);
  document.getElementById("sum-tagline-preview").textContent = tagline || "—";

  const chCount = Array.isArray(payload.channels) ? payload.channels.length : 0;
  document.getElementById("sum-channels").textContent =
    lang === "zh" ? `${chCount} 个发布渠道` : `${chCount} channel(s)`;
  document.getElementById("sum-devlog").textContent = payload.devlog?.title
    ? `Devlog: ${payload.devlog.kind || "update"}`
    : "Devlog: —";

  document.getElementById("btn-fill-store").disabled = false;
  document.getElementById("btn-fill-devlog").disabled = !payload.devlog?.title && !payload.devlog?.body_markdown;
  document.getElementById("btn-toggle-overlay").disabled = chCount === 0;
}

async function syncFromLocalBridge() {
  const dot = document.getElementById("bridge-dot");
  const status = document.getElementById("bridge-status");
  dot.className = "ks-dot ks-dot-idle";
  status.textContent = t("bridgeChecking");

  try {
    const res = await fetch(BRIDGE_URL, { cache: "no-store" });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    dot.className = "ks-dot ks-dot-ok";
    status.textContent = t("bridgeOk");
    renderPayload(data, t("sourceBridge"));
    chrome.storage.local.set({ kirinoShipPayload: data });
  } catch {
    dot.className = "ks-dot ks-dot-warn";
    status.textContent = t("bridgeOffline");
    chrome.storage.local.get(["kirinoShipPayload"], (items) => {
      if (items && items.kirinoShipPayload) {
        renderPayload(items.kirinoShipPayload, t("sourceFile"));
      }
    });
  }
}

async function sendToActiveTab(message) {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab || !tab.id || !tab.url || !tab.url.startsWith("https://itch.io/")) {
    setFeedback(t("notItchTab"), true);
    return;
  }
  try {
    const resp = await chrome.tabs.sendMessage(tab.id, message);
    if (!resp) {
      setFeedback(t("noFieldsFound"), true);
      return;
    }
    if (message.type === "TOGGLE_UPLOADS_OVERLAY") {
      setFeedback(t("overlayShown"), false);
      return;
    }
    if (resp.filled && resp.filled.length > 0) {
      setFeedback(`${t("filledOk")}${resp.filled.join(" · ")}`, false);
    } else {
      setFeedback(t("noFieldsFound"), true);
    }
  } catch {
    setFeedback(t("notItchTab"), true);
  }
}

document.addEventListener("DOMContentLoaded", () => {
  chrome.storage.local.get(["kirinoShipLang"], (items) => {
    if (items && (items.kirinoShipLang === "en" || items.kirinoShipLang === "zh")) {
      lang = items.kirinoShipLang;
    }
    applyLocale();
    syncFromLocalBridge();
  });

  document.getElementById("btn-lang").addEventListener("click", () => {
    lang = lang === "zh" ? "en" : "zh";
    chrome.storage.local.set({ kirinoShipLang: lang });
    applyLocale();
    if (activePayload) {
      renderPayload(activePayload, document.getElementById("payload-source").textContent);
    }
  });

  document.getElementById("btn-sync-bridge").addEventListener("click", syncFromLocalBridge);

  document.getElementById("file-payload").addEventListener("change", (ev) => {
    const file = ev.target.files && ev.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      try {
        const parsed = JSON.parse(String(reader.result || "{}"));
        if (!parsed.store) throw new Error("missing store");
        chrome.storage.local.set({ kirinoShipPayload: parsed });
        renderPayload(parsed, t("sourceFile"));
        setFeedback(`Loaded ${file.name}`, false);
      } catch {
        setFeedback(t("jsonInvalid"), true);
      }
    };
    reader.readAsText(file);
  });

  document.getElementById("btn-fill-store").addEventListener("click", () => {
    if (!activePayload) return;
    sendToActiveTab({ type: "FILL_STORE", payload: activePayload });
  });

  document.getElementById("btn-fill-devlog").addEventListener("click", () => {
    if (!activePayload) return;
    sendToActiveTab({ type: "FILL_DEVLOG", payload: activePayload });
  });

  document.getElementById("btn-toggle-overlay").addEventListener("click", () => {
    if (!activePayload) return;
    sendToActiveTab({ type: "TOGGLE_UPLOADS_OVERLAY", payload: activePayload });
  });
});

/**
 * Kirino Ship Helper — Safe, Assisted itch.io Form-Fill Content Script.
 * Never automates login, passwords, or captchas. Highlights filled fields in Kirino Mint
 * so the creator visually reviews before clicking Save / Publish.
 */
(() => {
  function setNativeValue(el, value) {
    if (!el || value == null) return false;
    const proto =
      el.tagName === "TEXTAREA"
        ? window.HTMLTextAreaElement.prototype
        : el.tagName === "SELECT"
          ? window.HTMLSelectElement.prototype
          : window.HTMLInputElement.prototype;
    const descriptor = Object.getOwnPropertyDescriptor(proto, "value");
    if (descriptor && descriptor.set) {
      descriptor.set.call(el, value);
    } else {
      el.value = value;
    }
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
    highlightField(el);
    return true;
  }

  function highlightField(el) {
    if (!el || !el.style) return;
    el.style.outline = "2px solid #2edba8";
    el.style.outlineOffset = "2px";
    el.style.boxShadow = "0 0 0 4px rgba(46, 219, 168, 0.18)";
  }

  function firstMatch(selectors) {
    for (const sel of selectors) {
      const el = document.querySelector(sel);
      if (el) return el;
    }
    return null;
  }

  function fillRichHtmlOrTextarea(textareaSelectors, htmlContent) {
    if (!htmlContent) return false;
    const ta = firstMatch(textareaSelectors);
    let updated = false;
    if (ta) {
      setNativeValue(ta, htmlContent);
      updated = true;
    }
    // Sync itch.io's visual rich-text editor (Redactor / contenteditable) if visible next to the textarea
    const container = ta ? ta.closest(".input_row, .field, .redactor-box, form") : document;
    const rich = container
      ? container.querySelector(".redactor-editor[contenteditable='true'], .ql-editor[contenteditable='true']")
      : null;
    if (rich) {
      rich.innerHTML = htmlContent;
      rich.dispatchEvent(new Event("input", { bubbles: true }));
      highlightField(rich);
      updated = true;
    }
    return updated;
  }

  function showToast(text) {
    const id = "kirino-ship-toast";
    let el = document.getElementById(id);
    if (!el) {
      el = document.createElement("div");
      el.id = id;
      Object.assign(el.style, {
        position: "fixed",
        top: "18px",
        right: "18px",
        zIndex: "2147483647",
        background: "#111622",
        color: "#eef1f8",
        border: "1px solid #2edba8",
        borderRadius: "10px",
        padding: "10px 14px",
        fontSize: "13px",
        fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
        boxShadow: "0 10px 28px rgba(0,0,0,0.45)",
      });
      document.body.appendChild(el);
    }
    el.textContent = text;
    clearTimeout(el._timer);
    el._timer = setTimeout(() => el.remove(), 5500);
  }

  function fillStoreForm(payload) {
    const filled = [];
    const store = payload.store || {};

    const titleInput = firstMatch([
      'input[name="game[title]"]',
      "#game_title",
      'input[name="title"]',
    ]);
    if (titleInput && store.title && setNativeValue(titleInput, store.title)) {
      filled.push("Title");
    }

    const taglineInput = firstMatch([
      'input[name="game[short_text]"]',
      "#game_short_text",
      'input[name="short_text"]',
    ]);
    if (taglineInput && store.tagline) {
      const safeTagline = Array.from(store.tagline).slice(0, 100).join("");
      if (setNativeValue(taglineInput, safeTagline)) {
        filled.push(`Tagline (${Array.from(safeTagline).length}/100)`);
      }
    }

    if (
      store.description_html &&
      fillRichHtmlOrTextarea(
        ['textarea[name="game[description]"]', "#game_description", 'textarea[name="description"]'],
        store.description_html
      )
    ) {
      filled.push("Description HTML");
    }

    const classSelect = firstMatch([
      'select[name="game[classification]"]',
      "#game_classification",
    ]);
    if (classSelect && store.classification) {
      const want = store.classification.toLowerCase();
      const map = {
        games: "game",
        game: "game",
        tools: "tool",
        tool: "tool",
        "game assets": "assets",
        assets: "assets",
      };
      const targetVal = map[want] || want;
      const opt = Array.from(classSelect.options).find(
        (o) => o.value.toLowerCase() === targetVal || o.textContent.toLowerCase().includes(want)
      );
      if (opt && setNativeValue(classSelect, opt.value)) {
        filled.push("Classification");
      }
    }

    if (filled.length > 0) {
      showToast(`✦ Kirino Ship filled: ${filled.join(", ")} — review & click Save.`);
    }
    return { ok: true, filled };
  }

  function fillDevlogForm(payload) {
    const filled = [];
    const devlog = payload.devlog || {};

    const titleInput = firstMatch([
      'input[name="post[title]"]',
      'input[name="devlog[title]"]',
      "#post_title",
      'input[name="title"]',
    ]);
    if (titleInput && devlog.title && setNativeValue(titleInput, devlog.title)) {
      filled.push("Devlog Title");
    }

    const bodyText = devlog.body_markdown || "";
    if (
      bodyText &&
      fillRichHtmlOrTextarea(
        [
          'textarea[name="post[body]"]',
          'textarea[name="devlog[body]"]',
          "#post_body",
          'textarea[name="body"]',
        ],
        bodyText
      )
    ) {
      filled.push("Devlog Body");
    }

    const kindSelect = firstMatch([
      'select[name="post[kind]"]',
      'select[name="post[type]"]',
      'select[name="kind"]',
    ]);
    if (kindSelect && devlog.kind) {
      const norm = devlog.kind.toLowerCase().replace(/[-_\s]/g, "");
      const opt = Array.from(kindSelect.options).find((o) => {
        const v = o.value.toLowerCase().replace(/[-_\s]/g, "");
        const tx = o.textContent.toLowerCase().replace(/[-_\s]/g, "");
        return v === norm || tx.includes(norm);
      });
      if (opt && setNativeValue(kindSelect, opt.value)) {
        filled.push("Category");
      }
    }

    if (filled.length > 0) {
      showToast(`✎ Kirino Ship filled Devlog: ${filled.join(", ")} — review & Publish.`);
    }
    return { ok: true, filled };
  }

  function toggleUploadsOverlay(payload) {
    const id = "kirino-ship-uploads-overlay";
    const existing = document.getElementById(id);
    if (existing) {
      existing.remove();
      return { ok: true, open: false };
    }

    const panel = document.createElement("aside");
    panel.id = id;
    Object.assign(panel.style, {
      position: "fixed",
      bottom: "18px",
      right: "18px",
      width: "360px",
      maxHeight: "70vh",
      overflowY: "auto",
      zIndex: "2147483646",
      background: "#0e121c",
      color: "#eef1f8",
      border: "1px solid #6b33d2",
      borderRadius: "12px",
      padding: "12px",
      fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif",
      fontSize: "12px",
      boxShadow: "0 16px 40px rgba(0,0,0,0.6)",
    });

    const header = document.createElement("div");
    Object.assign(header.style, {
      display: "flex",
      justifyContent: "space-between",
      alignItems: "center",
      marginBottom: "8px",
      paddingBottom: "8px",
      borderBottom: "1px solid #262f45",
    });
    const title = document.createElement("strong");
    title.textContent = `Kirino Ship · v${payload.version || ""} Display Names`;
    title.style.color = "#a78bfa";
    const closeBtn = document.createElement("button");
    closeBtn.textContent = "✕";
    Object.assign(closeBtn.style, {
      background: "transparent",
      border: "none",
      color: "#93a0bb",
      cursor: "pointer",
      fontSize: "14px",
    });
    closeBtn.onclick = () => panel.remove();
    header.append(title, closeBtn);
    panel.appendChild(header);

    const channels = Array.isArray(payload.channels) ? payload.channels : [];
    for (const ch of channels) {
      const row = document.createElement("div");
      Object.assign(row.style, {
        background: "#151b29",
        border: "1px solid #262f45",
        borderRadius: "8px",
        padding: "8px 9px",
        marginBottom: "6px",
      });
      const top = document.createElement("div");
      Object.assign(top.style, {
        display: "flex",
        justifyContent: "space-between",
        alignItems: "center",
        gap: "6px",
      });
      const nameEl = document.createElement("span");
      nameEl.textContent = ch.display_name || ch.channel;
      nameEl.style.fontWeight = "600";

      const copyBtn = document.createElement("button");
      copyBtn.textContent = "Copy";
      Object.assign(copyBtn.style, {
        background: "rgba(46, 219, 168, 0.15)",
        color: "#2edba8",
        border: "1px solid rgba(46, 219, 168, 0.4)",
        borderRadius: "6px",
        padding: "2px 8px",
        cursor: "pointer",
        fontSize: "11px",
        flexShrink: "0",
      });
      copyBtn.onclick = async () => {
        try {
          await navigator.clipboard.writeText(ch.display_name || ch.channel);
          copyBtn.textContent = "Copied ✓";
          setTimeout(() => (copyBtn.textContent = "Copy"), 1500);
        } catch {
          copyBtn.textContent = "Failed";
        }
      };
      top.append(nameEl, copyBtn);

      const meta = document.createElement("div");
      meta.style.color = "#93a0bb";
      meta.style.fontSize = "11px";
      meta.style.marginTop = "4px";
      meta.textContent = `${ch.platform_label} · ${ch.recommended_filename}${ch.manual_web_only ? " (manual web)" : ""}`;

      row.append(top, meta);
      panel.appendChild(row);
    }

    document.body.appendChild(panel);
    return { ok: true, open: true };
  }

  // Expose pure helper for automated testing as well as Chrome message listener
  window.__KIRINO_SHIP_CONTENT__ = {
    fillStoreForm,
    fillDevlogForm,
    toggleUploadsOverlay,
  };

  if (typeof chrome !== "undefined" && chrome.runtime && chrome.runtime.onMessage) {
    chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
      if (!msg || !msg.type) return;
      if (msg.type === "FILL_STORE") {
        sendResponse(fillStoreForm(msg.payload || {}));
      } else if (msg.type === "FILL_DEVLOG") {
        sendResponse(fillDevlogForm(msg.payload || {}));
      } else if (msg.type === "TOGGLE_UPLOADS_OVERLAY") {
        sendResponse(toggleUploadsOverlay(msg.payload || {}));
      }
    });
  }
})();

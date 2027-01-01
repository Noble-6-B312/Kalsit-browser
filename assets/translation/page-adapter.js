(() => {
  "use strict";

  const API_KEY = "__kalsitPageTranslationV1";
  const SKIP_SELECTOR = [
    "script", "style", "noscript", "template", "code", "pre", "kbd", "samp",
    "var", "textarea", "input", "select", "option", "button", "svg", "math",
    "canvas", "iframe", "object", "embed", "audio", "video", "title",
    "[aria-hidden='true']", "[translate='no']", "[data-kalsit-no-translate]"
  ].join(",");
  const MAX_NODES = 5000;
  const MAX_TOTAL_BYTES = 512 * 1024;
  const MAX_BATCH_BYTES = 48 * 1024;
  const MAX_BATCH_NODES = 100;
  const encoder = new TextEncoder();
  let nextSession = 1;
  let session = null;

  function byteLength(value) {
    return encoder.encode(value).byteLength;
  }

  function isExcluded(node) {
    if (document.body.matches(SKIP_SELECTOR) || document.body.isContentEditable ||
        document.body.hasAttribute("hidden")) return true;
    let element = node.parentElement;
    while (element && element !== document.body) {
      if (element.matches(SKIP_SELECTOR) || element.isContentEditable ||
          element.hasAttribute("hidden") || element.getAttribute("role") === "textbox") {
        return true;
      }
      element = element.parentElement;
    }
    return !element || !document.body;
  }

  function splitWhitespace(value) {
    const match = value.match(/^(\s*)([\s\S]*?)(\s*)$/u);
    if (!match || !match[2]) return null;
    return { leading: match[1], content: match[2], trailing: match[3] };
  }

  function begin() {
    if (!document.body) return { ok: false, error: "document-body-unavailable" };
    if (session) restore(session.token);

    const entries = [];
    let totalBytes = 0;
    let skippedByLimit = false;
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    let node;

    while ((node = walker.nextNode())) {
      if (entries.length >= MAX_NODES || totalBytes >= MAX_TOTAL_BYTES) {
        skippedByLimit = true;
        break;
      }
      if (isExcluded(node)) continue;

      const original = node.data;
      const parts = splitWhitespace(original);
      if (!parts) continue;

      const size = byteLength(parts.content);
      if (size === 0 || size > MAX_BATCH_BYTES) continue;
      if (totalBytes + size > MAX_TOTAL_BYTES) {
        skippedByLimit = true;
        break;
      }

      const id = entries.length + 1;
      entries.push({
        id,
        node,
        original,
        leading: parts.leading,
        content: parts.content,
        trailing: parts.trailing,
        applied: null
      });
      totalBytes += size;
    }

    let token;
    try {
      token = crypto.randomUUID();
    } catch (_) {
      token = String(performance.timeOrigin) + "-" + String(performance.now()) +
        "-" + String(nextSession++);
    }
    session = { token, entries, totalBytes };
    return {
      ok: true,
      token,
      count: entries.length,
      bytes: totalBytes,
      truncated: skippedByLimit
    };
  }

  function getBatch(token, offset) {
    if (!session || token !== session.token ||
        !Number.isSafeInteger(offset) || offset < 0 || offset > session.entries.length) {
      return { ok: false, error: "stale-document-session" };
    }

    const items = [];
    let bytes = 0;
    let index = offset;
    while (index < session.entries.length && items.length < MAX_BATCH_NODES) {
      const entry = session.entries[index];
      const size = byteLength(entry.content);
      if (items.length > 0 && bytes + size > MAX_BATCH_BYTES) break;
      items.push({ id: entry.id, text: entry.content });
      bytes += size;
      index += 1;
    }
    return { ok: true, token: session.token, items, nextOffset: index, done: index >= session.entries.length };
  }

  function apply(token, translations) {
    if (!session || token !== session.token || !Array.isArray(translations) ||
        translations.length > MAX_BATCH_NODES) {
      return { ok: false, error: "stale-or-invalid-translation-batch", applied: 0 };
    }

    let applied = 0;
    for (const item of translations) {
      if (!item || !Number.isSafeInteger(item.id) ||
          typeof item.text !== "string" || byteLength(item.text) > MAX_BATCH_BYTES) continue;
      const entry = session.entries[item.id - 1];
      if (!entry || entry.id !== item.id || !entry.node.isConnected ||
          entry.node.data !== entry.original) continue;

      const translated = entry.leading + item.text + entry.trailing;
      entry.node.data = translated;
      entry.applied = translated;
      applied += 1;
    }
    return { ok: true, applied };
  }

  function restore(token) {
    if (!session || token !== session.token) {
      return { ok: false, error: "stale-document-session", restored: 0 };
    }
    let restored = 0;
    for (const entry of session.entries) {
      if (entry.applied !== null && entry.node.isConnected &&
          entry.node.data === entry.applied) {
        entry.node.data = entry.original;
        restored += 1;
      }
      entry.applied = null;
    }
    return { ok: true, restored };
  }

  function dispose(token) {
    if (!session || token !== session.token) return false;
    restore(token);
    session = null;
    return true;
  }

  if (Object.prototype.hasOwnProperty.call(window, API_KEY)) return;
  Object.defineProperty(window, API_KEY, {
    configurable: false,
    enumerable: false,
    writable: false,
    value: Object.freeze({ begin, getBatch, apply, restore, dispose })
  });
})();
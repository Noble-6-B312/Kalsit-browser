/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

/*
 * Kalsit translation worker.
 * Rust supplies verified internal asset URLs; the worker fetches local files directly.
 * Bergamot's generated JS runtime must be packaged beside this worker.
 */
"use strict";

// The runtime is loaded only when Rust explicitly initializes a language model.
// This keeps worker startup independent from optional engine assets.
let runtimeLoaded = false;

function loadBergamotRuntime() {
  if (runtimeLoaded) return;
  importScripts("./bergamot-translator.js");
  if (typeof self.loadBergamot !== "function") {
    throw new Error("Bergamot runtime does not expose loadBergamot.");
  }
  runtimeLoaded = true;
}

const MAX_TEXT_BYTES = 64 * 1024;
const MAX_BATCH_BYTES = 48 * 1024;
const MAX_BATCH_ITEMS = 100;
const MAX_PENDING = 16;
const ALIGNMENTS = Object.freeze({
  model: 256, lex: 64, vocab: 64, qualityModel: 64, srcvocab: 64, trgvocab: 64,
});

let engine = null;
let initialized = false;
let initializing = false;
let shuttingDown = false;
const pending = new Set();

function sendError(type, messageId, error) {
  const event = {
    type,
    error: { message: error instanceof Error ? error.message : String(error) },
  };
  if (messageId !== undefined) event.messageId = messageId;
  self.postMessage(event);
}

function validatePair(source, target) {
  const valid = value =>
    typeof value === "string" &&
    /^[A-Za-z]{2,3}(?:-[A-Za-z0-9]{2,8})*$/.test(value);
  if (!valid(source) || !valid(target)) throw new Error("Invalid language tag.");
  if (source.toLowerCase() === target.toLowerCase()) {
    throw new Error("Source and target languages must differ.");
  }
}

function validateAssetUrl(path) {
  if (typeof path !== "string" || !path.startsWith("/translation/") ||
      /[\\\\?#%]/.test(path) || path.split("/").some(part => part === "." || part === "..")) {
    throw new Error("Invalid internal translation asset path.");
  }
  const url = new URL(path, self.location.href);
  if (url.protocol !== self.location.protocol || url.host !== self.location.host) {
    throw new Error("Translation assets must use the internal Kalsit origin.");
  }
  return url.href;
}

function validatePayload(payload, source, target) {
  if (!payload || typeof payload.wasmUrl !== "string") {
    throw new Error("Missing Bergamot WASM asset URL.");
  }
  validateAssetUrl(payload.wasmUrl);
  const models = payload.translationModelPayloads;
  if (!Array.isArray(models) || models.length !== 1) {
    throw new Error("This milestone requires exactly one translation model.");
  }
  const model = models[0];
  if (model.sourceLanguage !== source || model.targetLanguage !== target) {
    throw new Error("Model language pair does not match worker initialization.");
  }
  const files = model.languageModelFiles;
  if (!files || typeof files.model !== "string" || typeof files.lex !== "string" ||
      !(typeof files.vocab === "string" ||
        (typeof files.srcvocab === "string" && typeof files.trgvocab === "string"))) {
    throw new Error("Translation model is missing required files.");
  }
  for (const [kind, path] of Object.entries(files)) {
    if (!Object.prototype.hasOwnProperty.call(ALIGNMENTS, kind) || typeof path !== "string") {
      throw new Error("Invalid model file: " + kind);
    }
    validateAssetUrl(path);
  }
}

const MAX_ASSET_BYTES = 128 * 1024 * 1024;
const MAX_ENGINE_BYTES = 256 * 1024 * 1024;

async function fetchAsset(path) {
  const url = validateAssetUrl(path);
  const response = await fetch(url, {
    method: "GET",
    credentials: "omit",
    cache: "no-store",
    redirect: "error",
    mode: "same-origin",
  });
  if (!response.ok) throw new Error("Unable to load local translation asset (HTTP " + response.status + ").");
  if (response.url) {
    const finalUrl = new URL(response.url);
    if (finalUrl.protocol !== self.location.protocol || finalUrl.host !== self.location.host) {
      throw new Error("Translation asset redirected outside the internal origin.");
    }
  }
  const declaredLength = Number(response.headers.get("content-length") || 0);
  if (declaredLength > MAX_ASSET_BYTES) throw new Error("Translation asset exceeds the per-file size limit.");
  const buffer = await response.arrayBuffer();
  if (buffer.byteLength === 0 || buffer.byteLength > MAX_ASSET_BYTES) {
    throw new Error("Translation asset is empty or exceeds the per-file size limit.");
  }
  return buffer;
}

async function loadEnginePayload(payload) {
  const modelDescriptors = payload.translationModelPayloads;
  let estimatedTotal = 0;
  const wasmBuffer = await fetchAsset(payload.wasmUrl);
  estimatedTotal += wasmBuffer.byteLength;
  if (estimatedTotal > MAX_ENGINE_BYTES) throw new Error("Translation engine exceeds the total memory limit.");
  const translationModelPayloads = [];
  for (const descriptor of modelDescriptors) {
    const languageModelFiles = {};
    const entries = Object.entries(descriptor.languageModelFiles);
    for (const [kind, path] of entries) {
      const buffer = await fetchAsset(path);
      estimatedTotal += buffer.byteLength;
      if (estimatedTotal > MAX_ENGINE_BYTES) throw new Error("Translation engine exceeds the total memory limit.");
      languageModelFiles[kind] = { buffer };
    }
    translationModelPayloads.push({
      sourceLanguage: descriptor.sourceLanguage,
      targetLanguage: descriptor.targetLanguage,
      languageModelFiles,
    });
  }
  return { bergamotWasmArrayBuffer: wasmBuffer, translationModelPayloads };
}

function modelConfig() {
  const values = {
    "beam-size": "1",
    normalize: "1.0",
    "word-penalty": "0",
    "max-length-break": "128",
    "mini-batch-words": "1024",
    workspace: "128",
    "max-length-factor": "2.0",
    "skip-cost": "true",
    "cpu-threads": "0",
    quiet: "true",
    "quiet-translation": "true",
    "gemm-precision": "int8shiftAlphaAll",
    alignment: "soft",
  };
  const indent = "            ";
  let result = "\n";
  for (const [key, value] of Object.entries(values)) {
    result += indent + key + ": " + value + "\n";
  }
  return result + indent;
}

function createModel(bergamot, payload) {
  const aligned = {};
  for (const [kind, file] of Object.entries(payload.languageModelFiles)) {
    const memory = new bergamot.AlignedMemory(file.buffer.byteLength, ALIGNMENTS[kind]);
    memory.getByteArrayView().set(new Uint8Array(file.buffer));
    aligned[kind] = memory;
  }

  const vocab = new bergamot.AlignedMemoryList();
  if (aligned.vocab) {
    vocab.push_back(aligned.vocab);
  } else {
    vocab.push_back(aligned.srcvocab);
    vocab.push_back(aligned.trgvocab);
  }

  return new bergamot.TranslationModel(
    payload.sourceLanguage,
    payload.targetLanguage,
    modelConfig(),
    aligned.model,
    aligned.lex || null,
    vocab,
    aligned.qualityModel || null
  );
}

async function initialize(data) {
  if (initialized || engine || initializing || shuttingDown) {
    throw new Error("Worker cannot be initialized more than once.");
  }

  initializing = true;
  try {
    validatePair(data.sourceLanguage, data.targetLanguage);
    validatePayload(data.enginePayload, data.sourceLanguage, data.targetLanguage);
    loadBergamotRuntime();
    const enginePayload = await loadEnginePayload(data.enginePayload);
    if (shuttingDown) return;

    const wasm = enginePayload.bergamotWasmArrayBuffer;
    const bergamot = await new Promise((resolve, reject) => {
      let settled = false;
      let module;
      module = self.loadBergamot({
        // Match Firefox's measured 40 MiB starting heap; Emscripten can grow it as needed.
        INITIAL_MEMORY: 41943040,
        print: function () {},
        onAbort: function () {
          if (!settled) {
            settled = true;
            reject(new Error("Bergamot WASM initialization failed."));
          }
        },
        onRuntimeInitialized: async function () {
          // Emscripten may invoke this before the captured module variable is fully assigned.
          // Yield one microtask, matching Mozilla's Bergamot initialization sequence.
          await Promise.resolve();
          if (!settled) {
            settled = true;
            resolve(module);
          }
        },
        wasmBinary: wasm,
      });
    });
    if (shuttingDown) return;

    const model = createModel(bergamot, enginePayload.translationModelPayloads[0]);
    const service = new bergamot.BlockingService({ cacheSize: 0 });
    engine = {
      sourceLanguage: data.sourceLanguage,
      bergamot: bergamot,
      model: model,
      service: service,
    };
    initialized = true;
    self.postMessage({ type: "initialization-success" });
  } finally {
    initializing = false;
  }
}

function cleanText(sourceText) {
  const match = /^(\s*)(.*?)(\s*)$/s.exec(sourceText);
  if (!match) throw new Error("Unable to preserve source whitespace.");
  return {
    before: match[1],
    text: match[2].replaceAll("\u00AD", ""),
    after: match[3],
  };
}

function translate(messageId, sourceText) {
  if (!initialized || !engine || shuttingDown) throw new Error("Worker is not ready.");
  if (!Number.isSafeInteger(messageId) || messageId <= 0) {
    throw new Error("Invalid message ID.");
  }
  if (typeof sourceText !== "string" || sourceText.trim().length === 0) {
    throw new Error("Translation text is empty.");
  }
  if (new TextEncoder().encode(sourceText).byteLength > MAX_TEXT_BYTES) {
    throw new Error("Translation text exceeds 64 KiB.");
  }
  if (sourceText.includes("\0")) throw new Error("Translation text contains NUL.");
  if (pending.has(messageId)) throw new Error("Duplicate message ID.");
  if (pending.size >= MAX_PENDING) throw new Error("Translation queue is full.");

  pending.add(messageId);
  try {
    const cleaned = cleanText(sourceText);
    if (!cleaned.text) {
      self.postMessage({
        type: "translation-response",
        messageId: messageId,
        targetText: sourceText,
        inferenceMilliseconds: 0,
      });
      return;
    }

    const start = performance.now();
    const messages = new engine.bergamot.VectorString();
    const options = new engine.bergamot.VectorResponseOptions();
    let responses;
    try {
      messages.push_back(cleaned.text);
      options.push_back({
        qualityScores: false,
        alignment: false,
        html: false,
        sentenceMappings: false,
      });
      responses = engine.service.translate(engine.model, messages, options);
      self.postMessage({
        type: "translation-response",
        messageId: messageId,
        targetText: cleaned.before + responses.get(0).getTranslatedText() + cleaned.after,
        inferenceMilliseconds: performance.now() - start,
      });
    } finally {
      if (responses && typeof responses.delete === "function") responses.delete();
      if (options && typeof options.delete === "function") options.delete();
      if (messages && typeof messages.delete === "function") messages.delete();
    }
  } finally {
    pending.delete(messageId);
  }
}


function translateBatch(batchId, items) {
  if (!initialized || !engine || shuttingDown) throw new Error("Worker is not ready.");
  if (!Number.isSafeInteger(batchId) || batchId <= 0 || !Array.isArray(items) ||
      items.length === 0 || items.length > MAX_BATCH_ITEMS) {
    throw new Error("Invalid translation batch.");
  }
  if (pending.has(batchId)) throw new Error("Duplicate batch ID.");
  if (pending.size >= MAX_PENDING) throw new Error("Translation queue is full.");

  const ids = new Set();
  const encoder = new TextEncoder();
  let totalBytes = 0;
  const cleanedItems = [];
  for (const item of items) {
    if (!item || !Number.isSafeInteger(item.id) || item.id <= 0 || ids.has(item.id) ||
        typeof item.text !== "string" || item.text.trim().length === 0 ||
        item.text.includes("\0")) {
      throw new Error("Invalid text item in translation batch.");
    }
    ids.add(item.id);
    const size = encoder.encode(item.text).byteLength;
    if (size > MAX_BATCH_BYTES || totalBytes + size > MAX_BATCH_BYTES) {
      throw new Error("Translation batch exceeds 48 KiB.");
    }
    totalBytes += size;
    cleanedItems.push({ id: item.id, original: item.text, cleaned: cleanText(item.text) });
  }

  pending.add(batchId);
  try {
    const start = performance.now();
    const messages = new engine.bergamot.VectorString();
    const options = new engine.bergamot.VectorResponseOptions();
    let responses;
    try {
      for (const item of cleanedItems) {
        messages.push_back(item.cleaned.text);
        options.push_back({
          qualityScores: false,
          alignment: false,
          html: false,
          sentenceMappings: false,
        });
      }
      responses = engine.service.translate(engine.model, messages, options);
      const translations = cleanedItems.map((item, index) => ({
        id: item.id,
        text: item.cleaned.before +
          responses.get(index).getTranslatedText() +
          item.cleaned.after,
      }));
      self.postMessage({
        type: "translation-batch-response",
        batchId,
        translations,
        inferenceMilliseconds: performance.now() - start,
      });
    } finally {
      if (responses && typeof responses.delete === "function") responses.delete();
      if (options && typeof options.delete === "function") options.delete();
      if (messages && typeof messages.delete === "function") messages.delete();
    }
  } finally {
    pending.delete(batchId);
  }
}

function sendBatchError(batchId, error) {
  self.postMessage({
    type: "translation-batch-error",
    batchId,
    error: { message: error instanceof Error ? error.message : String(error) },
  });
}

self.addEventListener("message", async function (event) {
  const data = event.data;
  if (!data || typeof data.type !== "string") return;

  if (data.type === "initialize") {
    try {
      await initialize(data);
    } catch (error) {
      self.postMessage({
        type: "initialization-error",
        error: error instanceof Error ? error.message : String(error),
      });
    }
    return;
  }

  if (data.type === "shutdown") {
    shuttingDown = true;
    pending.clear();
    engine = null;
    initialized = false;
    self.close();
    return;
  }

  if (data.type === "translation-request") {
    try {
      translate(data.messageId, data.sourceText);
    } catch (error) {
      sendError("translation-error", data.messageId, error);
    }
    return;
  }

  if (data.type === "translation-batch-request") {
    try {
      translateBatch(data.batchId, data.items);
    } catch (error) {
      sendBatchError(data.batchId, error);
    }
  }
});

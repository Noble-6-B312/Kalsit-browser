/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

/*
 * Kalsit translation worker.
 * The Rust/model manager supplies verified, decompressed ArrayBuffers.
 * Bergamot's generated JS runtime must be packaged beside this worker.
 */
"use strict";

// Packaged beside worker.js; no remote script or page-controlled URL is used.
importScripts("./bergamot-translator.js");

const MAX_TEXT_BYTES = 64 * 1024;
const MAX_PENDING = 16;
const ALIGNMENTS = Object.freeze({
  model: 256, lex: 64, vocab: 64, qualityModel: 64, srcvocab: 64, trgvocab: 64,
});

let engine = null;
let initialized = false;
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

function validatePayload(payload, source, target) {
  if (!payload || !(payload.bergamotWasmArrayBuffer instanceof ArrayBuffer)) {
    throw new Error("Missing Bergamot WASM buffer.");
  }
  const models = payload.translationModelPayloads;
  if (!Array.isArray(models) || models.length !== 1) {
    throw new Error("This milestone requires exactly one translation model.");
  }
  const model = models[0];
  if (model.sourceLanguage !== source || model.targetLanguage !== target) {
    throw new Error("Model language pair does not match worker initialization.");
  }
  const files = model.languageModelFiles;
  if (!files || !files.model || !files.lex ||
      !(files.vocab || (files.srcvocab && files.trgvocab))) {
    throw new Error("Translation model is missing required files.");
  }
  for (const [kind, file] of Object.entries(files)) {
    if (!Object.prototype.hasOwnProperty.call(ALIGNMENTS, kind) ||
        !file || !(file.buffer instanceof ArrayBuffer) || file.buffer.byteLength === 0) {
      throw new Error("Invalid model file: " + kind);
    }
  }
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
  if (initialized || engine || shuttingDown) {
    throw new Error("Worker cannot be initialized more than once.");
  }
  validatePair(data.sourceLanguage, data.targetLanguage);
  validatePayload(data.enginePayload, data.sourceLanguage, data.targetLanguage);

  if (typeof self.loadBergamot !== "function") {
    throw new Error("Bergamot runtime missing; package bergamot-translator.js with Kalsit.");
  }

  const wasm = data.enginePayload.bergamotWasmArrayBuffer;
  const bergamot = await new Promise((resolve, reject) => {
    let settled = false;
    let module;
    module = self.loadBergamot({
      INITIAL_MEMORY: 234291200,
      print: function () {},
      onAbort: function () {
        if (!settled) {
          settled = true;
          reject(new Error("Bergamot WASM initialization failed."));
        }
      },
      onRuntimeInitialized: function () {
        if (!settled) {
          settled = true;
          resolve(module);
        }
      },
      wasmBinary: wasm,
    });
  });

  const model = createModel(bergamot, data.enginePayload.translationModelPayloads[0]);
  const service = new bergamot.BlockingService({ cacheSize: 0 });
  engine = {
    sourceLanguage: data.sourceLanguage,
    bergamot: bergamot,
    model: model,
    service: service,
  };
  initialized = true;
  self.postMessage({ type: "initialization-success" });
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

self.addEventListener("message", async function (event) {
  const data = event.data;
  if (!data || typeof data.type !== "string") return;

  if (data.type === "initialize") {
    try {
      await initialize(data);
    } catch (error) {
      self.postMessage({\n        type: "initialization-error",\n        error: error instanceof Error ? error.message : String(error),\n      });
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
  }
});

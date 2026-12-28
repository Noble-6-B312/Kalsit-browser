/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

/*
 * Kalsit translation worker.
 *
 * Load bergamot-translator.js from the same packaged directory before this
 * worker. The Rust/model manager supplies already verified, decompressed
 * ArrayBuffers in the initialize message; this worker never downloads models.
 */
"use strict";

const MAX_TEXT_BYTES = 64 * 1024;
const MAX_PENDING = 16;
const MODEL_FILE_ALIGNMENTS = Object.freeze({
  model: 256,
  lex: 64,
  vocab: 64,
  qualityModel: 64,
  srcvocab: 64,
  trgvocab: 64,
});

let engine = null;
let initialized = false;
let shuttingDown = false;
const pending = new Set();

function postError(type, messageId, error) {
  self.postMessage({
    type,
    ...(messageId === undefined ? {} : { messageId }),
    error: { message: error instanceof Error ? error.message : String(error) },
  });
}

function validateLanguagePair(sourceLanguage, targetLanguage) {
  const validTag = value =>
    typeof value === "string" &&
    /^[A-Za-z]{2,3}(?:-[A-Za-z0-9]{2,8})*$/.test(value);

  if (!validTag(sourceLanguage) || !validTag(targetLanguage)) {
    throw new Error("Invalid source or target language tag.");
  }
  if (sourceLanguage.toLowerCase() === targetLanguage.toLowerCase()) {
    throw new Error("Source and target languages must be different.");
  }
}

function validateEnginePayload(payload, sourceLanguage, targetLanguage) {
  if (!payload || !(payload.bergamotWasmArrayBuffer instanceof ArrayBuffer)) {
    throw new Error("Initialization is missing the Bergamot WASM buffer.");
  }
  if (!Array.isArray(payload.translationModelPayloads) ||
      payload.translationModelPayloads.length !== 1) {
    throw new Error("The first Kalsit milestone requires exactly one translation model.");
  }

  const model = payload.translationModelPayloads[0];
  if (model.sourceLanguage !== sourceLanguage ||
      model.targetLanguage !== targetLanguage) {
    throw new Error("The supplied model does not match the selected language pair.");
  }

  const files = model.languageModelFiles;
  if (!files || !files.model || !files.lex ||
      !(files.vocab || (files.srcvocab && files.trgvocab))) {
    throw new Error("The translation model is missing required files.");
  }

  for (const [fileType, file] of Object.entries(files)) {
    if (!Object.hasOwn(MODEL_FILE_ALIGNMENTS, fileType) ||
        !file || !(file.buffer instanceof ArrayBuffer) ||
        file.buffer.byteLength === 0) {
      throw new Error(`Invalid model file: ${fileType}`);
    }
  }
}

function generateTextConfig() {
  const settings = {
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
  return "\n" + Object.entries(settings)
    .map(([key, value]) => `${indent}${key}: ${value}\n`)
    .join("") + indent;
}

function constructModel(bergamot, payload) {
  const files = payload.languageModelFiles;
  const aligned = {};

  for (const [fileType, file] of Object.entries(files)) {
    const alignment = MODEL_FILE_ALIGNMENTS[fileType];
    const memory = new bergamot.AlignedMemory(file.buffer.byteLength, alignment);
    memory.getByteArrayView().set(new Uint8Array(file.buffer));
    aligned[fileType] = memory;
  }

  const vocabList = new bergamot.AlignedMemoryList();
  if (aligned.vocab) {
    vocabList.push_back(aligned.vocab);
  } else {
    vocabList.push_back(aligned.srcvocab);
    vocabList.push_back(aligned.trgvocab);
  }

  return new bergamot.TranslationModel(
    payload.sourceLanguage,
    payload.targetLanguage,
    generateTextConfig(),
    aligned.model,
    aligned.lex || null,
    vocabList,
    aligned.qualityModel || null
  );
}

async function initialize(data) {
  if (initialized || engine || shuttingDown) {
    throw new Error("The translation worker cannot be initialized twice.");
  }

  const { sourceLanguage, targetLanguage, enginePayload } = data;
  validateLanguagePair(sourceLanguage, targetLanguage);
  validateEnginePayload(enginePayload, sourceLanguage, targetLanguage);

  if (typeof self.loadBergamot !== "function") {
    throw new Error("Bergamot runtime is missing. Package bergamot-translator.js beside worker.js.");
  }

  const bergamot = await new Promise((resolve, reject) => {
    let settled = false;
    const module = self.loadBergamot({
      INITIAL_MEMORY: 234291200,
      print: () => {},
      onAbort: () => {
        if (!settled) {
          settled = true;
          reject(new Error("Bergamot WASM initialization failed."));
        }
      },
      onRuntimeInitialized: () => {
        if (!settled) {
          settled = true;
          resolve(module);
        }
      },
      wasmBinary: enginePayload.bergamotWasmArrayBuffer,
    });
  });

  const model = constructModel(
    bergamot,
    enginePayload.translationModelPayloads[0]
  );
  const service = new bergamot.BlockingService({ cacheSize: 0 });

  engine = { sourceLanguage, targetLanguage, bergamot, model, service };
  initialized = true;
  self.postMessage({ type: "initialization-success" });
}

function cleanText(sourceLanguage, sourceText) {
  const match = /^(\\s*)(.*?)(\\s*)$/s.exec(sourceText);
  if (!match) {
    throw new Error("Unable to preserve source whitespace.");
  }
  return {
    before: match[1],
    text: match[2].replaceAll("\\u00AD", ""),
    after: match[3],
  };
}

function translate(messageId, sourceText) {
  if (!initialized || !engine || shuttingDown) {
    throw new Error("The translation worker is not ready.");
  }
  if (!Number.isSafeInteger(messageId) || messageId <= 0) {
    throw new Error("Invalid translation message ID.");
  }
  if (typeof sourceText !== "string" || sourceText.trim().length === 0) {
    throw new Error("Translation text is empty.");
  }
  if (new TextEncoder().encode(sourceText).byteLength > MAX_TEXT_BYTES) {
    throw new Error("Translation text exceeds the 64 KiB limit.");
  }
  if (sourceText.includes("\\0")) {
    throw new Error("Translation text contains a NUL character.");
  }
  if (pending.has(messageId)) {
    throw new Error("Duplicate translation message ID.");
  }
  if (pending.size >= MAX_PENDING) {
    throw new Error("Translation queue is full.");
  }

  pending.add(messageId);
  try {
    const cleaned = cleanText(engine.sourceLanguage, sourceText);
    if (!cleaned.text) {
      self.postMessage({
        type: "translation-response",
        messageId,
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
      const targetText = responses.get(0).getTranslatedText();
      self.postMessage({
        type: "translation-response",
        messageId,
        targetText: cleaned.before + targetText + cleaned.after,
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

self.addEventListener("message", async event => {
  const data = event.data;
  if (!data || typeof data.type !== "string") return;

  if (data.type === "initialize") {
    try {
      await initialize(data);
    } catch (error) {
      postError("initialization-error", undefined, error);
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
      postError("translation-error", data.messageId, error);
    }
  }
});

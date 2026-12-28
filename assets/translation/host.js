/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

"use strict";

(function () {
  const CHANNEL = window.webkit && window.webkit.messageHandlers &&
    window.webkit.messageHandlers.kalsitTranslation;

  function notifyNative(message) {
    if (!CHANNEL) throw new Error("Native translation message channel is unavailable.");
    CHANNEL.postMessage(JSON.stringify(message));
  }

  let worker = null;
  let closed = false;

  function fail(message) {
    try {
      notifyNative({ kind: "host-error", message: String(message) });
    } catch (_) {
      // No recovery is possible when the native bridge itself is unavailable.
    }
  }

  function createWorker() {
    if (worker) return worker;
    if (closed) throw new Error("Translation host is closed.");

    const instance = new Worker(new URL("./worker.js", window.location.href), {
      name: "kalsit-translation",
      type: "classic"
    });
    instance.addEventListener("message", function (event) {
      try {
        notifyNative({ kind: "worker-event", payload: event.data });
      } catch (error) {
        fail(error instanceof Error ? error.message : error);
      }
    });
    instance.addEventListener("error", function (event) {
      if (worker === instance) worker = null;
      instance.terminate();
      fail(event.message || "Translation worker failed.");
    });
    instance.addEventListener("messageerror", function () {
      if (worker === instance) worker = null;
      instance.terminate();
      fail("Translation worker sent an unreadable message.");
    });
    worker = instance;
    return instance;
  }

  window.KalsitTranslation = Object.freeze({
    send: function (command) {
      if (closed) throw new Error("Translation host is closed.");
      if (!command || typeof command !== "object" || Array.isArray(command) ||
          !["initialize", "translation-request", "translation-batch-request", "shutdown"].includes(command.type)) {
        throw new TypeError("Invalid native translation command.");
      }
      if (command.type === "shutdown") {
        closed = true;
        if (worker) {
          // Let the worker process shutdown and release its WASM context itself.
          worker.postMessage(command);
          worker = null;
        }
        return;
      }
      try {
        createWorker().postMessage(command);
      } catch (error) {
        fail(error instanceof Error ? error.message : error);
        throw error;
      }
    }
  });

  try {
    notifyNative({ kind: "host-ready" });
  } catch (error) {
    fail(error instanceof Error ? error.message : error);
  }
})();

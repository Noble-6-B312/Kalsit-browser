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
      // There is no recovery path if the native bridge itself is unavailable.
    }
  }

  try {
    worker = new Worker(new URL("./worker.js", window.location.href), {
      name: "kalsit-translation",
      type: "classic"
    });
    worker.addEventListener("message", function (event) {
      try {
        notifyNative({ kind: "worker-event", payload: event.data });
      } catch (error) {
        fail(error instanceof Error ? error.message : error);
      }
    });
    worker.addEventListener("error", function (event) {
      fail(event.message || "Translation worker failed.");
    });
    worker.addEventListener("messageerror", function () {
      fail("Translation worker sent an unreadable message.");
    });
    window.KalsitTranslation = Object.freeze({
      send: function (command) {
        if (closed || !worker) throw new Error("Translation host is closed.");
        if (!command || typeof command !== "object" || Array.isArray(command) ||
            !["initialize", "translation-request", "shutdown"].includes(command.type)) {
          throw new TypeError("Invalid native translation command.");
        }
        worker.postMessage(command);
        if (command.type === "shutdown") {
          closed = true;
          worker = null;
        }
      }
    });
    notifyNative({ kind: "host-ready" });
  } catch (error) {
    fail(error instanceof Error ? error.message : error);
  }
})();

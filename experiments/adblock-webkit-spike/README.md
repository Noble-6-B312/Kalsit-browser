# Kalsit — adblock-rust / WebKitGTK isolated spike

This experiment checks the proposed integration without changing the browser runtime or its root Cargo manifest.

## What it tests

- A local first-party document must load even though the fixture contains a broad host-block rule. This exercises the converter's final first-party-document exception.
- `/blocked.js` must not reach the local HTTP server.
- `/allowed.js` must reach the server through an explicit exception.
- The cosmetic rule `127.0.0.1##.ad-slot` must hide the fixture element. The page reports the computed style to the local server as `/result?display=none`.

The server binds only to `127.0.0.1`; the fixture does not download lists or contact external hosts.

## Run on Debian 13

From the repository root:

```sh
cargo run --manifest-path experiments/adblock-webkit-spike/Cargo.toml
```

A successful run displays a PASS message in the window and prints the observed request paths in the terminal. If conversion, WebKit compilation, or one of the behaviors fails, the window reports the observed failure instead.

The first build may download Rust crates. The experiment uses adblock-rust 0.14.0 with its `content-blocking` feature and webkit6 0.6.1. It does not add either dependency to the browser's root `Cargo.toml`.

## Scope and limitations

This is a deterministic compatibility spike, not a production adblock implementation. It does not download filter lists, implement list updates, maintain site settings, count blocked requests in the browser UI, or claim full Brave Shields parity. Passing this fixture is necessary but not sufficient for production integration.

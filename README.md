# Rhovian

A lightweight, privacy-focused desktop web browser for Linux, built with Rust, GTK 4 and WebKitGTK 6.0.

> **Status:** early technical prototype. The repository contains a minimal GTK window, a WebKit view, and basic navigation controls. It has not yet been compiled or tested on a desktop session.

## Current scope

- Linux desktop, initially Debian 13.
- Native GTK 4 interface.
- WebKitGTK 6.0 as the initial engine candidate.
- Basic address entry, back, forward, and reload controls.
- No browser-owned telemetry, mandatory account, or synchronization service.
- No Chromium/Blink dependency.

The engine remains subject to compatibility testing before it is treated as a final architectural decision.

## Build prerequisites (Debian 13)

Install the native development packages:

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev
```

Install a Rust toolchain that satisfies the crate requirements, then run:

```sh
cargo check
cargo run
```

The current prototype starts at `https://example.com`. The address bar accepts a website address; entries without a URI scheme are opened using HTTPS. Search-engine queries are not implemented yet.

## Development principles

1. Avoid duplicated responsibilities.
2. Do not drift away from the browser's core purpose.
3. Keep dependencies and features justified.
4. Never present unimplemented or untested work as complete.
5. Prefer mature components over reinventing them.
6. Validate web compatibility before premature performance tuning.

## Planned milestones

1. Verify the native build and launch on Debian 13 / Wayland.
2. Verify address entry, navigation history, redirects, and load-state behavior.
3. Test real-world compatibility, media playback, permissions, and basic stability.
4. Add tabs and persistent browser data only after the single-view foundation is sound.
5. Design and test privacy protections.
6. Measure performance and memory use before optimizing.
7. Package reproducible Debian `.deb` builds.

## License

The project license has not yet been finalized. Do not assume that the Cargo manifest metadata grants a license; the repository license file must be added before distribution.

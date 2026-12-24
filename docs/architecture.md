# Architecture notes

## Current technical baseline

- **Language:** Rust.
- **Desktop UI:** GTK 4 through gtk-rs.
- **Initial web engine candidate:** WebKitGTK 6.0 through the `webkit6` crate.
- **Initial target:** Debian 13, KDE Plasma, Wayland.
- **Distribution target:** Debian package (`.deb`) after the application is stable.

This is a starting point for a technical prototype, not a final architecture guarantee.

## Why this stack

GTK 4 is a mature native Linux UI toolkit and integrates with the desktop environment. WebKitGTK provides an embeddable web engine without bringing Chromium/Blink into the project. Using the system WebKitGTK library also allows Debian's security updates to update the engine independently of the browser application.

## Engine acceptance gate

Do not build substantial browser features on top of the engine until the prototype has been checked against:

- Common modern websites and authentication flows.
- JavaScript-heavy applications.
- Video and audio playback.
- WebGL and WebAssembly.
- Downloads and file uploads.
- Media permissions and device access.
- Long sessions, multiple pages, and recovery after a renderer failure.

If the engine has isolated integration problems, fix those in the browser. If it has structural compatibility gaps that prevent the target sites from working, reassess the engine before investing in a large UI or storage layer. Do not add a second engine as a workaround.

## Threading and event loop

GTK objects belong to the GTK main thread. Keep UI and WebView operations on that thread and use the GLib main loop. Do not add Tokio by default. Introduce background workers only for work that genuinely benefits from them, such as filter-list processing or database operations, and return UI updates through supported main-context mechanisms.

## Privacy boundaries

The browser itself must not add telemetry, advertising identifiers, mandatory accounts, or background connections without a documented user-facing purpose. The engine and system libraries are separate components and must be audited rather than assumed to have identical privacy properties.

Do not store passwords in SQLite or plaintext configuration files. A future credential feature should use the desktop's Secret Service / KDE Wallet integration and remain optional.

## Performance policy

Measure before optimizing. Record the test machine, OS, engine version, workload, tab count, duration, and measurement method. Do not claim per-tab memory precision unless the platform exposes reliable attribution.

## Design constraints

- Keep the first implementation small and understandable.
- Avoid duplicate abstractions and premature crate splitting.
- Prefer maintained libraries over custom implementations.
- Keep engine-specific code behind a narrow boundary only when that boundary reduces real coupling.
- Treat compatibility, security updates, and stability as requirements—not optional polish.

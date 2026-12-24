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

## Content blocking research

### Preferred candidate: Brave's adblock-rust

The official `brave/adblock-rust` project is the Rust library used by Brave's native blocker. It supports network rules, cosmetic rules, resource replacements, hosts syntax, and uBlock Origin syntax extensions.

Repository: https://github.com/brave/adblock-rust

The crate exposes an optional `content-blocking` feature that converts supported ABP-style network and cosmetic rules into Apple's content-blocking rule representation. Its `FilterSet::into_content_blocking` conversion requires a debug-enabled `FilterSet` so original rules can be retained; it returns both converted rules and the original filter lines that were successfully converted. This gives Rhovian a way to measure conversion coverage rather than assuming every rule made it through.

### WebKitGTK integration route to validate

WebKitGTK provides `UserContentFilterStore` to compile and persist JSON content-filter rule sets, and `UserContentManager` to attach loaded filters to a WebView. The proposed bridge is:

1. Download only explicitly configured filter lists, with source, version/date, and update behavior recorded.
2. Parse the lists with `adblock-rust` and convert the supported subset to WebKit's content-blocking JSON representation.
3. Record total parsed rules, successfully converted rules, and unsupported/unconverted rules. Do not silently claim full Brave/uBlock compatibility.
4. Save the compiled filter through WebKit's filter store and attach it to the relevant content manager.
5. Rebuild filters off the GTK main thread where safe; perform WebKit/GTK object operations on the GTK main thread.
6. Keep per-site protection controls and an easy temporary disable path.

This is a promising integration route, not yet an implemented or runtime-validated feature. The exact Rust API and JSON serialization path must be checked against the pinned `webkit6` / WebKitGTK versions before adding dependencies or code.

### Compatibility and breakage policy

- Start with a small, conservative set of well-maintained lists; do not enable every list by default.
- Preserve first-party site functionality as a priority. Do not use aggressive scriptlet injection or cosmetic rules as an initial default.
- Provide a clear per-site allow/disable control and a global off switch.
- Test sign-in, video, streaming, web apps, payments, downloads, and embedded content with protection on and off.
- Treat false positives as bugs: collect the matched rule/source where possible and add a regression case before changing defaults.
- Do not silently fall back to a second blocker or engine. If WebKit's filter format cannot represent an important rule class, document the limitation and reassess the integration.

### Dependency decision

Do not add `adblock` to `Cargo.toml` yet. First prove that the WebKitGTK filter-store bridge works with a tiny local test list and verify how much of a representative list converts. The current prototype has not been compiled or tested, and Actions must remain unused while its quota is exhausted.

## Threading and event loop

GTK objects belong to the GTK main thread. Keep UI and WebView operations on that thread and use the GLib main loop. Do not add Tokio by default. Introduce background workers only for work that genuinely benefits from them, such as filter-list processing or database operations, and return UI updates through supported main-context mechanisms.

## Privacy boundaries

The browser itself must not add telemetry, advertising identifiers, mandatory accounts, or background connections without a documented user-facing purpose. The engine and system libraries are separate components and must be audited rather than assumed to have identical privacy properties.

Filter-list downloads are external network activity: list URLs, update cadence, and the fact that the browser contacts those sources must be documented and controllable. Do not download lists from hidden or undisclosed sources.

Do not store passwords in SQLite or plaintext configuration files. A future credential feature should use the desktop's Secret Service / KDE Wallet integration and remain optional.

## Performance policy

Measure before optimizing. Record the test machine, OS, engine version, workload, tab count, duration, and measurement method. Do not claim per-tab memory precision unless the platform exposes reliable attribution.

## Design constraints

- Keep the first implementation small and understandable.
- Avoid duplicate abstractions and premature crate splitting.
- Prefer maintained libraries over custom implementations.
- Keep engine-specific code behind a narrow boundary only when that boundary reduces real coupling.
- Treat compatibility, security updates, and stability as requirements—not optional polish.

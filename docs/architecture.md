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

## Start page and navigation

The start page is a native GTK view inside a `GtkStack`, not a remote website or a generated HTML document. It makes no network request on startup. The existing toolbar address entry is reused for both the start page and normal browsing; there is no second search field to keep synchronized. The Home button returns to the start page and clears the address entry. Back, Forward, and Reload are disabled while the native start page is visible; on a web page their enabled state follows WebKit's navigation history and current URI. Stop is enabled only while a web page is loading. Selecting a history item switches to the WebKit view and loads that address.

The start page is intentionally minimal: product name and a short instruction. Quick links, news feeds, weather, and other remote content are excluded until there is a demonstrated need and a clear privacy decision.

## Navigation history

The first session history list is bounded to 30 committed page addresses. It is a convenience list for reopening recently visited pages, not the browser's chronological back/forward stack; WebKit remains authoritative for back/forward navigation. Users can clear the list immediately from its popover. No URLs are written to disk at this stage. Persistent history requires a later privacy decision, retention controls, and a clear-history action before storage is introduced.

## Browser architecture references and tabs

GNOME Web (Epiphany) is the primary architecture reference because it uses GTK and WebKitGTK. Firefox is a reference for security concepts such as site isolation and process boundaries; WebKitGTK remains the authority for engine behavior and security advisories. These projects are studied, not copied. No upstream implementation code, branding, or assets are imported. Any future code reuse requires a separate license and security review.

Production now uses a GTK `Notebook` with one WebKit view per tab. Each tab has its own native start page and per-tab navigation/load state; the window owns the shared toolbar, selected-tab routing, recent-pages list, and one normal WebKit `NetworkSession` shared by ordinary tabs. New, select, close, reorder, last-tab replacement, page-requested `window.close()`, and related popup tabs for `target=_blank` / `window.open()` are implemented in source. Popup tabs use `related_view` and wait for `ready-to-show` before presentation. The isolated Libadwaita and GTK widget spikes remain available for comparison, but production currently uses GTK-only widgets to avoid an extra dependency. The separate `experiments/webkit-tabs-spike/` remains a reference implementation, while `experiments/webkit-popup-spike/` remains a minimal reference for WebKit's `create` / `ready-to-show` lifecycle. Background-tab events must never overwrite the active tab's address bar or status. KDE appearance, keyboard behavior, close lifecycle, concurrent loads, and process recovery remain unverified until local runtime testing.

WebKitGTK 6.0 moved networking APIs to NetworkSession. Ordinary tabs should share one explicitly owned persistent session; future private tabs must use a separate ephemeral session. Do not create one persistent session per tab or treat suppressing history entries as private browsing. See [WebKit session model](webkit-session-model.md) for the API migration and ownership rules.

See [browser reference and security audit](browser-reference-audit.md) for source links, license cautions, confirmed architecture notes, and the tab design checklist. The isolated widget spikes and production ownership rules are specified in [tab implementation plan](tab-implementation-plan.md), and the static widget lifecycle review is in [ui lifecycle audit](ui-lifecycle-audit.md).

## Content blocking

Brave's `adblock-rust` is the leading candidate for parsing and converting standard filter lists. WebKitGTK's native content-filter store compiles JSON rules for evaluation in its resource-loading path; the design also supports cosmetic CSS actions. The `webkit6 0.6.1` binding exposes save/load/attach and filter-removal APIs. This is the preferred integration experiment because it avoids a custom per-request callback in Rhovian.

This is not full Brave blocker parity. The converter targets Apple's content-blocking representation and explicitly cannot represent several advanced rule families, including scriptlets, redirects, CSP, removeparam, procedural cosmetic rules, and some advanced regex/domain conditions. WebKit format compatibility must be proven with a local integration spike on Debian 13 before the dependency is added.

A separate WebKit web-process extension is not a selected path. Its published Rust binding currently exposes a `send-request` callback with a nullability mismatch against the C API, and the signal does not directly provide all request context required by `adblock-rust` (resource type and initiating frame/document URL). WebKitGTK also warns that the web-process API may be removed in the future. Even a null-safe adapter would need to prove reliable request-context mapping before it could be considered. Rhovian must not depend on this extension for startup or ordinary navigation.

See [adblocking integration research](adblocking.md) for confirmed APIs, conversion limitations, the extension alternative, licensing notes, test plan, and release requirements.

## Web archive recovery

A Wayback Machine recovery action is a candidate convenience feature. Start with an explicit user-invoked action; do not silently send visited URLs to the Internet Archive. An automatic availability lookup may be considered later only with a clear opt-in because the URL (including potentially sensitive query parameters) is disclosed to an external service.

This is distinct from saving a page locally for offline reading. Do not add local page archiving to the same feature or imply that Wayback copies are guaranteed to exist.

See [web archive integration research](web-archive.md) for API behavior, privacy constraints, WebKit integration questions, and test cases.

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

# Epiphany reference audit

Status: initial architectural audit; no Epiphany code copied.

## Why Epiphany is the closest reference

GNOME Web (Epiphany) is a desktop browser built on WebKitGTK, the same rendering-engine integration used by Caldris. Its implementation is therefore a more direct reference for GTK/WebKit lifecycle and browser integration than a browser using a different engine.

Primary references:
- Source mirror: https://github.com/GNOME/epiphany
- Hacking and architecture notes: https://github.com/GNOME/epiphany/blob/main/HACKING.md
- WebKitGTK: https://webkitgtk.org/

## Architecture lessons worth carrying over

### Layering

Epiphany documents three broad layers:
- `src/`: application and user-interface behavior.
- `embed/`: browser view and WebKit integration.
- `lib/`: lower-level helpers without dependencies on higher layers.

Caldris is smaller, so it should not reproduce this directory structure mechanically. The useful principle is dependency direction: navigation and policy helpers should not depend on widgets; window code should coordinate UI and browser state; WebKit callbacks should remain close to the tab/view lifecycle.

### Application and window ownership

Epiphany uses a single application-level shell/controller and separate window/tab objects. Its GTK application is unique, so additional launches are delivered to the running process.

Caldris currently has most browser state created inside the `activate` callback in `src/main.rs`. That is workable for the current single-window prototype, but it is not yet a suitable home for desktop URI-open events. Before wiring the GTK `open` signal, the window-owned state should be moved behind one controller that can be reused by both activation and URI delivery. Do not bolt on a second parallel set of tabs or windows.

### WebKit process model

WebKitGTK separates the UI process from web-content and network processes. Related views may share a web process, and WebKit may change process assignment during navigation. Caldris should rely on WebKit's process model rather than inventing its own renderer isolation scheme.

A terminated web process must remain a recoverable tab-level condition; it must not be treated as proof that the entire browser process is safe to restart automatically.

## Caldris subsystem comparison

| Area | Current Caldris state | Reference value |
|---|---|---|
| Web rendering | WebKitGTK 6 WebView per tab | Reuse WebKit capabilities; avoid a second engine |
| Network/session | Shared NetworkSession for normal tabs | Study Epiphany's central ownership and profile boundaries |
| Tabs/popups | GTK Notebook, related WebViews, user-gesture popup gate | Compare lifecycle and close behavior; don't copy UI framework choices blindly |
| Permissions | Per-request confirmation, no persistence | Study origin-scoped decisions and revocation, but audit each permission type separately |
| Downloads | Dedicated downloads module using WebKit download signals | Compare destination policy, conflict handling, and failure recovery |
| Settings | Small XDG KeyFile for search provider | Study typed settings and migration; avoid importing GNOME-specific dependencies without need |
| Desktop integration | URI design documented; implementation pending | Use GtkApplication/GApplication open lifecycle and standard URI associations |

## Security and maintenance cautions

- A matching engine does not make another browser's code automatically safe to transplant. Review license, dependencies, assumptions, and current security advisories before adapting any implementation.
- Epiphany's own release history includes security fixes in browser features. Treat its code as a source of design evidence, not as a security guarantee.
- Do not copy GNOME-specific GSettings, libadwaita, WebExtensions, or profile assumptions unless Caldris has a concrete requirement for them.
- Keep WebKit's existing security/process boundaries intact. Avoid adding custom networking, script injection, or protocol handlers as shortcuts.
- No code from Epiphany has been copied into Caldris in this audit.

## Next implementation boundary

The next practical step is not a wholesale architecture rewrite. First extract the current window state into a single controller with a narrow method for opening a validated external URL. Then connect GTK's `open` signal using `ApplicationFlags::HANDLES_OPEN`. The desktop entry should advertise only `http` and `https`, once packaging metadata exists.

The URI validator has been added to `src/navigation.rs` separately and has focused unit tests. Runtime delivery, single-instance routing, and desktop registration remain unimplemented.

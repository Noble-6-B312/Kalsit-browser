# Caldris tab implementation plan

Status: the production application now uses a GTK `Notebook` tab strip with one WebKit view per tab. Ordinary tabs share one explicit `NetworkSession`; each tab has its own native start page, title, navigation state, and load/process failure state. New, select, close, reorder, and last-tab replacement paths are implemented in source. Local build and KDE runtime validation remain pending.

## First-stage widget comparison

The Libadwaita and GTK-only spikes remain separate so they can be compared on Debian 13 / KDE without selecting a production dependency before local testing. The first isolates the tab widget lifecycle; the second avoids an additional Libadwaita dependency. Neither has been accepted for production yet.

## Production session groundwork

`src/main.rs` creates one explicit `NetworkSession` for the browser window and passes it to every ordinary WebView. The session is retained by the window-level owner and tab records. This establishes the profile-level boundary used by production tabs. Persistence-path configuration and private browsing remain unimplemented. The session currently uses WebKit's default data/cache locations, so XDG directory policy remains unresolved.

## Production tabs

The production window now uses GTK `Notebook` rather than the isolated Libadwaita prototype. Each tab owns one WebKit view and a native GTK start page. The window owns the shared toolbar, selected-tab routing, one normal `NetworkSession`, and the in-memory recent-pages list.

Implemented in `src/main.rs`:
- Create, select, close, and reorder tabs.
- Replace the final closed tab with a fresh native start page.
- Share one normal `NetworkSession` across ordinary tabs.
- Keep per-tab load failures and web-process termination state.
- Handle page-requested closure through `WebView::close` using the same tab-removal path as the close button.
- Update shared controls only for the selected tab.
- Keep the recent-pages list shared across tabs and bounded to 30 committed addresses.

This is an initial source integration, not a runtime-validated browser feature. The tab strip's KDE appearance, keyboard navigation, rapid close/reorder behavior, multiple concurrent loads, and renderer recovery still require local tests. Related popup creation (`target=_blank` / `window.open()`) now creates hidden notebook tabs and presents them on `ready-to-show`. Production rejects create requests that WebKit does not mark as a user gesture; this is a basic unsolicited-popup filter, not a rate limit. The tab factory returns the WebView together with a weak reference to its owning page, avoiding a second map lookup in the popup callback. Page-requested `window.close()` is handled through the common tab-removal path. This remains source-level integration: rapid close, nested popup bursts, and simultaneous creation still need runtime validation. An initial session-owned download manager is now integrated in `src/downloads.rs`: it retains active `Download` objects independently of tabs, chooses a sanitized non-overwriting filename in GLib's user Downloads directory, displays estimated progress, and supports explicit cancellation. Its UI and filesystem behavior remain source-level only and require local validation. Permissions, private browsing, persistent WebKit data/cache paths, and session restore remain unimplemented.

## WebKit integration spike

The standalone Cargo project under `experiments/webkit-tabs-spike/` adds one real WebKitWebView per GtkNotebook page. It uses one explicitly created persistent `NetworkSession` shared by all views in the experiment.

The spike currently includes:
- One persistent session created once for the test window.
- One WebView per tab, each constructed with that same session.
- A local HTML start page, with no automatic external request.
- Independent per-tab URI/title/loading/navigation state held by each WebView.
- Shared address and navigation controls synchronized from the selected tab.
- Background load events gated so they cannot update the active tab's shared controls.
- New-tab, close-tab, reorder-tab and last-tab replacement behavior.
- Basic HTTP/HTTPS navigation only; search resolution is intentionally absent.

It does not yet implement private browsing, downloads, permission prompts, session restore, persistent XDG directory selection, or production-grade error/recovery UI. Popup handling has moved into production and should no longer be considered part of this spike's remaining scope. It is source-level work only and must not be described as compiled or runtime-tested.

## Production ownership model

### Window-level controller
Owns:
- The GTK `Notebook` tab widget currently used in production.
- Shared toolbar and address entry.
- Selected-page routing for Back, Forward, Reload, Stop, Home, and status.
- The normal persistent `NetworkSession`, shared by all ordinary tabs.
- Session-level visit history.
- Download manager and permission-request routing.

### Per-tab state
Owns:
- One WebKitWebView.
- Its current URI and page title.
- Loading, navigation failure, and web-process termination state.
- Back and forward availability.
- Per-tab status message.
- Any pending close or navigation confirmation state.

A tab page is the identity boundary. Signal handlers must update the shared toolbar only if their originating page is still the selected page. Background tabs may continue loading, but their events must not overwrite the active tab's address, title, or status.

## Navigation and event rules

1. Create a tab with a native start page; do not issue a network request automatically.
2. When a tab is selected, populate the toolbar from that tab's current state.
3. When a page event fires, first verify that its page is still attached and selected before touching window-level controls.
4. The address entry must never be used as the source of truth for a tab's URI; WebKit is authoritative.
5. Closing a tab must disconnect or safely invalidate its callbacks before its state is released.
6. A tab with an active download must not silently cancel that download on close. The download is owned by the browser window/download manager, not by the tab widget.
7. WebKit create/new-window requests require a deliberate policy. Do not discard a request silently or create an unattached WebView.
8. The final-tab policy is to create a new native start tab. This is an application decision, not assumed AdwTabView behavior.

## WebKit network sessions and data

WebKitGTK 6.0 moved networking ownership to `WebKitNetworkSession`. Do not design new code around the older assumption that `WebContext` or `WebsiteDataManager` owns all networking APIs.

- Ordinary tabs share one explicitly owned persistent `NetworkSession` for the browser profile. Pass that same object to each `WebView` at construction; do not create one persistent session per tab.
- Keep the session object alive at window/application scope for at least as long as its WebViews.
- Use a separate `NetworkSession::new_ephemeral()` for private browsing when that feature is implemented. Never pass the normal session to private views.
- Downloads are observed through the owning `NetworkSession`'s `download-started` signal, not the removed `WebContext::download-started` signal. `webkit6 0.6.1` exposes `connect_download_started`; each `Download` exposes destination selection, progress (`received-data` / estimated progress), failure, and completion signals. A future manager must retain each Download independently of its source tab, choose a collision-safe destination before transfer begins, and keep UI state at window/profile scope. The production manager now handles `download-started`, chooses a sanitized collision-free candidate in GLib's user Downloads directory, keeps `allow-overwrite` disabled, displays estimated progress, and supports cancellation. If GLib cannot resolve an existing Downloads directory, it cancels rather than writing to an unexpected location. The directory and race behavior still need runtime validation.
- Decide persistent data/cache directory policy using XDG locations before implementation. Do not hardcode a personal path or silently fall back to an undocumented location.

Private browsing remains out of scope for the first tab implementation. It must isolate cookies, website data, cache and other session-owned state; merely suppressing visit-history recording is insufficient.

## Dependencies and compatibility

The proposed Rust dependency is `libadwaita = 0.9.2`, whose documented GTK binding dependency line is `gtk4 ^0.11`, matching the current project's `gtk4 = 0.11.4` line.

Debian 13 package metadata lists `libadwaita-1-0` version `1.7.6-1~deb13u1`. The development package must be installed on build systems for native linking. This is a runtime dependency decision, not just a Cargo dependency.

Do not migrate the application to `AdwApplication` or `AdwApplicationWindow` just to use the tab widgets. Keep the existing GTK application/window shell and initialize the Libadwaita library as required by its API.

If the tab strip imposes unwanted Adwaita styling on KDE Plasma, or if package availability/visual integration is unsatisfactory, evaluate a GTK-only fallback before accepting the dependency.

## Acceptance criteria

- Builds against the pinned Rust crate graph and Debian 13 development libraries.
- Starts under KDE Plasma on Wayland.
- Tab strip is usable and visually acceptable with the user's GTK theme.
- New, select, close, reorder, and last-tab behavior are deterministic.
- Keyboard focus and accessible labels work.
- No background-page event can alter the active toolbar.
- No code is copied from Epiphany or Firefox.
- No browser feature is marked runtime-tested until it is actually exercised.

## Explicitly deferred

- Harden and validate popup lifecycle under real browsing, including rapid close and nested popup requests.
- Permission prompts and close confirmation with active work.
- Private browsing and isolated data stores.
- Session restore.
- Tab sleeping or memory optimization.
- Custom tab icons, branding, and visual polish.

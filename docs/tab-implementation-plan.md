# Caldris tab implementation plan

Status: two isolated widget spike sources added under `experiments/tab-widget-spike/` (Libadwaita) and `experiments/gtk-notebook-spike/` (GTK-only); local build and KDE runtime validation are still pending. Production tab implementation is not started.

## Scope of the first spike

The spike source now exists as a standalone Cargo project under `experiments/tab-widget-spike/`. It must answer whether Libadwaita's `AdwTabView` and `AdwTabBar` can be embedded in the existing GTK4 application on Debian 13 / KDE without forcing a GNOME application shell or global Adwaita styling. It is intentionally excluded from the root Cargo manifest.

The spike is deliberately small:
- One GTK application window.
- One `AdwTabView` and one `AdwTabBar` bound with `set_view`.
- A toolbar with New tab and Close tab actions.
- Each tab contains a simple native GTK page, not a WebKit view yet.
- A selected-page observer updates a small label with the selected tab's title.
- A close-page handler explicitly confirms a normal close using `close_page_finish`.
- Closing the last tab follows an explicit policy: after the close is completed and the page count reaches zero, create a fresh native start page. Do not assume AdwTabView creates one automatically or append a replacement before the closing operation completes.
- No tab persistence, session restore, tab suspension, pinned tabs, drag-out windows, or private browsing in this spike.

The current spike source implements native placeholder pages, new/close actions, selected-page title updates, explicit close confirmation, and a zero-page replacement policy driven by `n_pages` notification. These are source-level implementations only; they are not yet runtime-verified.

A static API pass also corrected the close-signal return type to use Libadwaita's re-exported `glib::Propagation`, avoiding an undeclared direct `glib` dependency. The spike initializes Libadwaita from GTK application's `startup` signal, as documented by the crate. This is source/API review, not a successful compilation.

## Why the spike uses native pages first

This isolates the tab widget lifecycle from WebKit's asynchronous navigation signals. It lets us verify Libadwaita initialization, GTK integration, selection, page titles, close requests, last-tab behavior, and KDE appearance without mixing in browser-specific state or security decisions.

Only after one of the widget approaches is accepted should a second spike put one WebKitWebView in each tab page.

## Production ownership model

### Window-level controller
Owns:
- The selected tab widget implementation (GTK-only or Libadwaita, not yet chosen).
- Shared toolbar and address entry.
- Selected-page routing for Back, Forward, Reload, Stop, Home, and status.
- The normal persistent `NetworkSession`, shared by all ordinary tabs.
- Session-level visit history.
- Download manager and permission-request routing.

### Per-tab state
Owns:
- One WebKitWebView.
- Its current URI and page title.
- Loading / load failure state.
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
- Downloads are observed through the owning `NetworkSession`'s `download-started` signal, not the removed `WebContext::download-started` signal.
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

- WebKit per-tab view wiring.
- Popup and target=_blank behavior.
- Downloads, permission prompts, and close confirmation with active work.
- Private browsing and isolated data stores.
- Session restore.
- Tab sleeping or memory optimization.
- Custom tab icons, branding, and visual polish.


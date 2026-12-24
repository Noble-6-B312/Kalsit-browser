# Browser reference audit

This document records external browser projects studied as architectural references. It is not a list of code to import.

## Review rules

1. Study behavior, architecture, and failure handling before considering implementation.
2. Prefer official project documentation and current source over blog posts or old snippets.
3. Do not copy implementation code, assets, icons, branding, UI text, or bundled resources by default.
4. If code reuse is ever proposed, first identify the exact file and lines, copyright holders, license, notices, dependencies, and compatibility with Caldris' eventual license. Obtain an explicit project decision before importing it.
5. Review security advisories and known limitations for every dependency. A mature upstream project is evidence to study, not proof that its code is bug-free.
6. Record what is confirmed, what is inferred, and what remains untested. Never mark a behavior verified from source inspection alone.

## Primary reference: GNOME Web (Epiphany)

Repository: https://github.com/GNOME/epiphany  
Upstream repository: https://gitlab.gnome.org/GNOME/epiphany  
License shown by the repository: GPL-3.0.

Relevant source and documentation:
- `HACKING.md`: https://github.com/GNOME/epiphany/blob/main/HACKING.md
- `src/ephy-tab-view.c`: https://github.com/GNOME/epiphany/blob/main/src/ephy-tab-view.c
- `src/ephy-tab-view.h`: https://github.com/GNOME/epiphany/blob/main/src/ephy-tab-view.h
- WebKitGTK project: https://webkitgtk.org/

### What we can learn

Epiphany documents a clear separation between its application window, tab container, per-tab embed, and WebKit view. Its developer notes describe one WebKit view per tab and a shared WebKit context. It also documents WebKit's multiprocess architecture: UI, web-content, and network processes are separate. WebKit may reuse a process for related views or swap processes during navigation, so “one tab equals one permanent OS process” must not be assumed.

Epiphany's current tab-view implementation uses Libadwaita's dynamic tab view and related page objects. This is a useful design reference for tab lifecycle, selected-page state, closing, and page metadata. It is not a reason to import Epiphany's code or add Libadwaita without evaluating the dependency and its impact on Debian/KDE packaging.

Its developer guide also explicitly warns about XSS when inserting untrusted values into web content, including page titles and URLs, and points developers to context-sensitive output encoding. Caldris should avoid generating HTML from untrusted page metadata wherever possible; native GTK labels and safe text APIs are preferable.

### What we will not assume

- Epiphany's process model or security settings are not automatically Caldris' settings.
- A WebKit view per tab does not guarantee a dedicated process per tab.
- A shared context does not mean all profile data should be shared between normal and private browsing.
- Epiphany's GPL-3.0 license is not permission to copy code into a project with an undecided license without checking compatibility and obligations.
- The presence of mature code does not mean every implementation detail is bug-free or appropriate for Caldris.

## Security reference: Mozilla Firefox

Documentation: https://source.firefox.dev/docs/overview/gecko.html  
Browser architecture: https://source.firefox.dev/docs/browser/overview.html  
Source: https://github.com/mozilla-firefox/firefox

Firefox is useful for studying site isolation, process boundaries, IPC, and recovery strategies. Its Fission model is substantially more complex than Caldris' current WebKitGTK prototype. We should learn the threat-model concepts, not attempt to reproduce Firefox's process architecture in our small GTK application.

## Engine security: WebKitGTK

Project: https://webkitgtk.org/  
Security advisories: https://webkitgtk.org/security.html

WebKitGTK publishes dated security advisories and recommends using current stable releases. These advisories demonstrate why Caldris must track the system WebKitGTK security update level and must not treat the browser application's own code review as a substitute for engine patching.

The engine's multiprocess design is a useful security boundary, but it is not a guarantee against every renderer compromise, IPC flaw, sandbox escape, or UI-process bug. Caldris must not weaken the engine's sandbox or security settings for convenience or performance without a documented threat analysis.

## Tab architecture investigation for Caldris

Before implementing tabs, the design must answer these questions:

- A tab owns one WebKitWebView and its independent navigation state.
- The browser window owns the tab collection and selected-tab state.
- A single, explicitly managed WebKit context is used for the normal profile unless testing demonstrates a reason otherwise.
- Private browsing, if added, must use a separate ephemeral context/profile rather than sharing persistent website data.
- Closing a tab must disconnect or release its UI callbacks and remove the view cleanly; callbacks from a closed or background tab must not overwrite the active tab's address bar, status, or navigation controls.
- Switching tabs must restore that tab's URI, title, loading state, back/forward state, and stop/reload state.
- Opening links in a new tab, popup handling, and related-view creation must be designed explicitly; do not silently discard WebKit's create-window requests.
- A crash or process termination in one page must not destroy the whole application; recovery behavior must be visible and testable.
- Memory usage must be measured with multiple real pages before adding automatic tab suspension. Never discard or suspend active media, downloads, uploads, or other work.

### GTK implementation options

GTK 4's `GtkStack` displays one child at a time but does not itself provide tab management. A custom tab strip over a stack is possible, but Caldris would own selection, close, reordering, accessibility, and lifecycle behavior.

Libadwaita's `AdwTabView` is specifically designed as a dynamic tab container for browser-like applications, with page objects, selection, close requests, reordering, and companion tab-bar widgets. It is a candidate, not yet a selected dependency. Before choosing it, check the available Debian 13 package/runtime version, Rust binding version, API compatibility, and whether the extra dependency is justified for a KDE-targeted application.

Do not add either approach until the Rust bindings and exact API surface have been checked against the project's pinned crate versions.

## Tab-container API compatibility check (Debian 13 / current Rust crates)

Checked against the published Rust bindings and Debian Trixie package metadata:

- Debian 13 provides `libadwaita-1-0` and `libadwaita-1-dev` version `1.7.6-1~deb13u1` in the package metadata consulted.
- The published `libadwaita` Rust crate `0.9.2` depends on `gtk4 ^0.11`, matching the major Rust GTK binding line already used by this project (`gtk4 0.11.4`).
- The `AdwTabView` Rust API exposes `new`, `append`, `insert`, `page`, `selected_page`, `set_selected_page`, `close_page`, and `close_page_finish`.
- The native widget is a dynamic page container; the visible tab strip is a separate `AdwTabBar` connected to the view.
- Closing is a request/confirmation lifecycle: the `close-page` signal handler must call `close_page_finish`. This is important if Caldris later needs to confirm closing a tab with an active download or other work.
- Debian 13's available system library version is newer than the minimum API line required by the Rust binding, but this does not replace a local compile and runtime check.

Official references:
- Debian runtime package: https://packages.debian.org/trixie/libs/libadwaita-1-0
- Debian development package: https://packages.debian.org/trixie/libadwaita-1-dev
- Rust crate and dependency versions: https://docs.rs/crate/libadwaita/0.9.2
- Rust TabView API: https://docs.rs/libadwaita/0.9.2/libadwaita/struct.TabView.html
- AdwTabView behavior: https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1.7/class.TabView.html
- Close-page contract: https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1.7/signal.TabView.close-page.html

### Current recommendation

Prefer an `AdwTabView` + `AdwTabBar` spike over a hand-written tab strip. This avoids reimplementing selection, close requests, reordering, and page ownership. Use them as widgets inside the existing GTK application; do not migrate the whole app to `AdwApplication` or `AdwApplicationWindow` just to obtain tabs.

This remains conditional on a visual integration check in KDE Plasma. Libadwaita is GNOME-oriented and may impose visual styling that does not match KDE's GTK theme. The tab widgets should be tested without adopting Adwaita header bars, window layouts, or global design conventions. If the result looks inconsistent or adds unwanted theming, fall back to GTK-only widgets.

Do not add the dependency until the spike confirms:
1. Debian 13 package availability on the target architecture.
2. Rust crate / GTK binding compatibility with the project's exact dependency graph.
3. Tab switching does not leak background-page events into the active toolbar.
4. Close-page confirmation and last-tab behavior are deterministic.
5. New-window requests from WebKit are either handled intentionally or explicitly rejected with a safe fallback.
6. KDE appearance, keyboard navigation, accessibility, and memory use are acceptable.

### Proposed tab ownership model

- Window controller owns the `AdwTabView`, `AdwTabBar`, address bar, navigation toolbar, and session-level history.
- Each tab page owns one `WebKitWebView` plus its page-specific state (URI, title, loading, back/forward availability, and pending close state).
- The normal browsing profile owns the shared persistent WebKit context and website data manager. Individual tabs do not create isolated persistent stores.
- Private mode is a separate future profile with an ephemeral context and data store; it must not be simulated by merely hiding history.
- Only the selected page may update the shared address bar, window title, status text, and navigation button states.
- Every signal callback must be scoped to its originating page and ignored after that page is detached/closed.
- Downloads and permission requests must be tracked independently of the selected tab.
- A tab close must not silently cancel a download without an explicit policy.
- The initial tab is the native local start page. Do not create a remote default homepage request.

No dependency or application code has been changed by this API evaluation.

## Follow-up: exact tab APIs and integration constraints

The current Rust binding documentation was checked for the concrete widget methods and signals:

- `adw::TabView::new()` creates the tab container.
- `adw::TabView::append(&child)` adds a page and returns its `TabPage`.
- `adw::TabView::connect_selected_page_notify(...)` reports selection changes. The window controller should use this signal to refresh shared controls from the selected page only.
- `adw::TabView::connect_close_page(...)` receives a page-close request. The handler must call `close_page_finish(page, confirm)`; returning event-stop prevents the default handler from independently deciding the result.
- `adw::TabBar::new()` creates the visible tab strip; `set_view(Some(&tab_view))` binds it to the tab container.
- `TabPage::set_title(...)` updates the label shown by the tab bar. The title must be treated as untrusted page content and passed as plain text, never interpolated into markup or HTML.
- `TabView` allows the page count to reach zero. Caldris must explicitly implement its last-tab policy; it must not assume the widget automatically creates a replacement page.
- The crate documentation identifies `TabView` as intended for dynamic tabbed applications including web browsers.

WebKitGTK Rust documentation confirms that `WebView::new()` creates a view with the default WebKit `WebContext`. This supports a first spike using the default context for normal tabs, but we must still confirm the data-store and process behavior on the Debian runtime. The spike must not create a separate context for every ordinary tab. Private browsing remains a separate future design requiring an explicitly ephemeral context/data store.

The `WebView::create` signal is nullable at the C API level and its Rust binding marks the signal return nullable. Popup/new-window handling must be inspected carefully before adding support; no WebView should be created and then orphaned. Until a deliberate policy is implemented, the spike should not silently claim to support target=_blank or script-created windows.

References:
- TabView Rust API: https://docs.rs/libadwaita/0.9.2/libadwaita/struct.TabView.html
- TabBar Rust API: https://docs.rs/libadwaita/0.9.2/libadwaita/struct.TabBar.html
- TabPage Rust API: https://docs.rs/libadwaita/0.9.2/libadwaita/struct.TabPage.html
- TabView selected-page signal implementation: https://world.pages.gitlab.gnome.org/Rust/libadwaita-rs/stable/latest/docs/src/libadwaita/auto/tab_view.rs.html
- WebView Rust API: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- WebKit WebView create signal binding metadata: https://docs.rs/crate/webkit6/0.6.1/source/Gir.toml


### Additional lifecycle finding: zero-page state

The `close-page` signal is a request that must be completed with `close_page_finish`; it is not itself a guarantee that a replacement page will be created. The widget can reach a zero-page state. Caldris must observe page-count changes and create a native start page after the final page is actually removed, rather than trying to append a replacement before the close has completed. Selection changes must be handled separately because closing a selected page may select an adjacent page automatically.

This ordering must be verified in the isolated widget spike: close the final page, observe the page-count transition to zero, append the replacement page, and confirm it becomes selected. Also test closing a selected page when other pages remain, to ensure the adjacent page's selection notification is reflected correctly.

Debian Trixie package metadata currently lists `libadwaita-1-dev` as `1.7.6-1~deb13u1`. The package depends on GTK development headers and provides native development files; it is therefore a build-time system dependency in addition to the Rust crate. Check the exact target architecture and installed GTK version on the actual Debian 13 machine before adopting it.

## Current conclusion

Epiphany is the primary architecture reference because it shares GTK and WebKitGTK. Firefox is a security-model reference. WebKitGTK is the authoritative engine and security reference.

No Epiphany or Firefox implementation code has been copied into Caldris. Tab implementation remains a design/research task until the dependency and lifecycle choices above are resolved.

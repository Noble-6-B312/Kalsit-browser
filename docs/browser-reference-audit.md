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

## Current conclusion

Epiphany is the primary architecture reference because it shares GTK and WebKitGTK. Firefox is a security-model reference. WebKitGTK is the authoritative engine and security reference.

No Epiphany or Firefox implementation code has been copied into Caldris. Tab implementation remains a design/research task until the dependency and lifecycle choices above are resolved.

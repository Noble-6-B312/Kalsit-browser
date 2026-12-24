# External URI handling

Status: architecture decision; desktop integration and URI delivery are not implemented yet.

## Goal

Caldris must behave like a normal Linux desktop browser when another application asks the desktop to open a web link. This is separate from WebKit's in-page popup mechanism.

Examples include:
- A chat client asking the desktop to open an HTTPS link.
- A game opening its account sign-in page in the default browser.
- An OAuth flow returning to a game through a loopback HTTP callback or a game-owned URI scheme.

## Separate the three routes

### 1. Desktop-to-browser web navigation

The desktop integration advertises Caldris as a handler for the standard `http` and `https` URI types through its `.desktop` entry. It must not claim ownership of every URI scheme.

The application should use the GApplication open-URI/open-files lifecycle with the appropriate application flag. The URI handler should:
1. Receive the URI as an external request, not as trusted address-bar text.
2. Parse it with the URL library.
3. Accept only web destinations supported by the browser's external-link policy.
4. Reject malformed input and embedded credentials.
5. Route accepted destinations to the existing browser instance and create/select a tab according to the browser's tab policy.
6. Avoid logging full URLs, which may contain sensitive query parameters or authentication tokens.

If the application is not running, activation should create the normal browser window and process the queued URI. If it is already running, the request should be delivered to that instance rather than spawning an unrelated second profile/window.

### 2. Game sign-in and return paths

Opening a game's HTTPS sign-in page is ordinary external web navigation.

A return through a loopback URL (for example, an HTTP callback on localhost) is still an HTTP navigation. Caldris must not take over the loopback listener: the game or its authentication helper owns that local endpoint. The browser only navigates to the callback URL requested by the authentication flow.

A game-specific URI scheme is normally registered by the game or its launcher. Caldris must not register itself as a catch-all handler or intercept such schemes. If a future integration explicitly requires a browser-owned callback scheme, it needs a documented registration, ownership model, validation rules, and a clear user-visible trust decision.

### 3. Web page to native application

A website attempting to launch a native application is a separate WebKit policy/permission decision. It must not be conflated with desktop applications asking Caldris to open a web URL, nor with `target=_blank` / `window.open()`.

External application launches should be reviewed individually and presented to the user where appropriate. Do not silently execute arbitrary schemes.

## Avoid hardcoded policy

- Keep the desktop's standard web-handler declarations in packaging metadata, not scattered through Rust callbacks.
- Keep URI parsing/validation in a small navigation boundary shared by address-bar and external navigation, while retaining different trust/source context for each.
- Do not hardcode application-specific names, game callback ports, localhost endpoints, or vendor URI schemes.
- Do not assume every external request should open a new window. Reuse the running application and apply one documented tab-routing policy.
- Search-provider choice, history retention, and profile paths are separate user/application policy decisions; do not smuggle them into the external URI handler.
- Use XDG/GIO facilities and platform metadata rather than personal filesystem paths or guessed environment-specific locations.

## Security and privacy constraints

- Only advertise schemes Caldris actually intends to handle.
- Validate external URIs before navigation; reject credentials and malformed URLs.
- Do not downgrade HTTPS to HTTP or reinterpret an unsupported scheme as a search query.
- Never write full authentication URLs or callback query strings to logs/history diagnostics.
- Do not claim ownership of custom schemes used by games, launchers, password managers, or other desktop applications.
- Keep external URI delivery independent of WebKit's `is_user_gesture()` popup filter. An operating-system request is not a WebKit popup and must not be rejected by that filter.

## Implementation sequence

1. Add the desktop entry and standard `http`/`https` MIME declarations when packaging metadata is introduced.
2. Configure the GTK application to handle URI-open requests and route them to a single application/window controller.
3. Refactor window-owned navigation state behind that controller so activation and external-open events share one routing path.
4. Add focused tests for accepted HTTP/HTTPS URLs, malformed URLs, credentials, unsupported schemes, and duplicate/open-while-running delivery.
5. Validate manually with a second application on Debian/KDE, including a loopback sign-in callback.
6. Only then consider user-configurable custom protocol integrations, based on a concrete use case.

No implementation or runtime behavior is claimed by this design note.

## Reference behavior checked

The design follows documented desktop/browser behavior rather than application-specific integrations:

- Firefox documents that links opened from other applications are sent to the system's default browser, including on KDE Plasma. Caldris should participate through the desktop's normal default-application mechanism, not detect Discord or individual games.
- GLib documents that a unique `GApplication` routes activation/open requests to the primary instance over the session bus; the `open` signal is intended for incoming files/URIs when the application advertises the corresponding handling flag.
- The desktop entry declares only the URI schemes the application supports. GNOME's integration guidance documents the `x-scheme-handler/<scheme>` MIME declarations and URI command-line field.
- GTK/GIO's default-application APIs resolve handlers by URI scheme; Caldris should not try to become a handler for schemes owned by other applications.

References:
- Firefox default browser behavior (including KDE): https://support.mozilla.org/en-US/kb/change-your-default-browser
- GLib GApplication lifecycle and primary-instance behavior: https://gnome.pages.gitlab.gnome.org/gtk/gio/class.Application.html
- GLib GApplication open signal: https://gnome.pages.gitlab.gnome.org/gtk/gio/method.Application.open.html
- GNOME desktop URI scheme registration guidance: https://developer-gnome-org-gabrielteixeira-f2aba77fbe97f0b9c8a4ce0e5bb.pages.gitlab.gnome.org/documentation/guidelines/maintainer/integrating.html
- GIO URI-scheme default application lookup: https://gnome.pages.gitlab.gnome.org/gtk/gio/iface.AppInfo.html

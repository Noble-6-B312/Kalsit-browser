# External URI handling

Status: strict URI validation, GTK application-level URI delivery, and a source desktop entry are implemented; installation/registration and runtime verification remain pending.

## Goal

Caldris must behave like a normal Linux desktop browser when another application asks the desktop to open a web link. This is separate from WebKit's in-page popup mechanism.

Examples include:
- A chat client asking the desktop to open an HTTPS link.
- A game opening its account sign-in page in the default browser.
- An OAuth flow returning to a game through a loopback HTTP callback or a game-owned URI scheme.

## Separate the three routes

### 1. Desktop-to-browser web navigation

`data/dev.rhovian.Browser.desktop` advertises Caldris for the standard `http` and `https` URI types. The entry uses the application ID as its desktop filename and passes incoming URI arguments through `%U`. It must not claim ownership of every URI scheme.

The application uses the GApplication open-URI/open-files lifecycle with the appropriate application flag. The URI handler:
1. Receives the URI as an external request, not as trusted address-bar text.
2. Parses it with the URL library.
3. Accepts only web destinations supported by the browser's external-link policy.
4. Rejects malformed input and embedded credentials.
5. Routes accepted destinations to the existing browser instance and creates/selects a tab according to the browser's tab policy.
6. Avoids writing full URLs to application logs or diagnostic output.

If the application is not running, activation creates the normal browser window and processes the queued URI. If it is already running, the request should be delivered to that instance rather than spawning an unrelated second profile/window.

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
- Do not write full authentication URLs or callback query strings to application logs or diagnostic output.
- The current recent-pages list is a user-visible, in-memory feature and stores committed page addresses as received, including query strings. It is not a diagnostic log; a separate history privacy policy remains future work.
- Do not claim ownership of custom schemes used by games, launchers, password managers, or other desktop applications.
- Keep external URI delivery independent of WebKit's `is_user_gesture()` popup filter. An operating-system request is not a WebKit popup and must not be rejected by that filter.

## Implementation sequence

1. [x] Add a desktop entry with only the standard `http` and `https` MIME declarations.
2. [x] Configure the GTK application with `HANDLES_OPEN` and receive URI-open requests through `connect_open`.
3. [x] Add a shared browser controller so activation and external-open events use the same window, tabs, session, and history.
4. [x] Add focused validator tests for accepted HTTP/HTTPS URLs, malformed URLs, credentials, and unsupported schemes. Tests are written but not yet executed.
5. [ ] Install the desktop entry through Debian packaging or a documented local installation path, then refresh the desktop MIME database.
6. [ ] Validate manually with a second application on Debian/KDE, including a loopback sign-in callback and delivery to an already-running instance.
7. Only then consider user-configurable custom protocol integrations, based on a concrete use case.

Implementation notes: `src/navigation.rs` exposes `parse_external_uri`, which accepts only absolute HTTP(S) URLs and rejects credentials or unsupported schemes. `src/main.rs` enables `HANDLES_OPEN`, validates the complete incoming GFile URI batch before activating the application, and returns without opening a window when every URI is invalid or unsupported. Accepted URLs are routed through a shared `BrowserController`. The first accepted URL reuses an empty start tab; subsequent accepted URLs open additional tabs. The controller presents the existing window. The desktop entry is present in source and a local install target is documented, but installation, default-handler selection, and runtime behavior have not yet been verified.


## Local installation (Debian/Linux)

The repository includes a small `Makefile` for installing the release binary and desktop entry without introducing a packaging framework prematurely.

1. Build as the regular user: `make release`.
2. Install system-wide: `sudo make install`.
3. Or install for the current user: `make install PREFIX="$HOME/.local"`.
4. To stage files for a future package build, use `make install DESTDIR="/path/to/staging" PREFIX=/usr`.
5. Remove a system-wide installation with `sudo make uninstall`; for a user installation, use the same `PREFIX` without `sudo`.

The install target copies the executable to `$(PREFIX)/bin` and the desktop entry to `$(PREFIX)/share/applications`. It refreshes the desktop MIME database when `update-desktop-database` is available. It does not silently change the user's default browser; that choice remains in KDE's application settings.

The release target is intentionally separate from installation so that `sudo` is never used to run Cargo. The Makefile also supports `DESTDIR` staging, which can be reused by future Debian packaging. This is an installation helper, not yet a signed or distributable `.deb` package.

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

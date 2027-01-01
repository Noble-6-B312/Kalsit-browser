# Kalsit

Navegador web de escritorio ligero y centrado en la privacidad para Linux, desarrollado con Rust, GTK 4 y WebKitGTK 6.0.

Kalsit is a lightweight, privacy-focused desktop web browser for Linux, built with Rust, GTK 4 and WebKitGTK 6.0.

> **Estado / Status:** prototipo funcional en desarrollo / working prototype in development. La aplicación tiene navegación básica, historial en memoria, pestañas dinámicas AdwTabView con una vista WebKit por pestaña y una sesión normal compartida. El código aún no se ha compilado ni probado en una sesión de escritorio.
>
> The application has basic navigation, in-memory history, dynamic AdwTabView tabs with one WebKit view per tab, and a shared normal session. The code has not yet been compiled or tested in a desktop session.

## Alcance actual / Current scope

- Escritorio Linux; inicialmente Debian 13. / Linux desktop; initially Debian 13.
- Interfaz nativa GTK 4. / Native GTK 4 interface with libadwaita's dynamic tab widgets.
- WebKitGTK 6.0 como motor inicial candidato. / WebKitGTK 6.0 as the initial engine candidate.
- Página de inicio local, sin solicitudes de red al abrir la aplicación. / Local start page with no network request on application launch.
- Barra de dirección reutilizada para búsquedas y navegación desde cualquier página. / One address bar reused for search and navigation from any page.
- Navegación atrás/adelante, inicio, recarga y detener carga. / Back/forward navigation, home, reload, and stop loading.
- Atajos de teclado básicos: `Ctrl+L` enfoca y selecciona la barra de direcciones, `Ctrl+T` abre una pestaña, `Ctrl+W` cierra la pestaña actual y `Ctrl+R` recarga. / Basic keyboard shortcuts: `Ctrl+L` focuses and selects the address bar, `Ctrl+T` opens a tab, `Ctrl+W` closes the current tab, and `Ctrl+R` reloads.
- Barra de marcadores persistente con guardado de la página actual, apertura y eliminación de entradas desde el administrador; almacenamiento local limitado y validado a destinos HTTP(S). / Persistent bookmarks bar with save-current-page, open, and remove actions in its manager; bounded local storage restricted to validated HTTP(S) destinations.
- Página de nueva pestaña con buscador, accesos rápidos y distribución adaptable mediante FlowBox. / New-tab page with search, quick links, and an adaptive FlowBox layout.
- Selector de cinco paisajes ilustrados en la página de nueva pestaña; la elección se guarda en la configuración local y se restaura al abrir Kalsit. / Five illustrated start-page landscapes; the selection is saved locally and restored when Kalsit starts.
- Selector de cinco paisajes ilustrados en la página de nueva pestaña: aurora, atardecer, bosque, océano y noche. El cambio afecta al fondo de esa pestaña; las nuevas pestañas comienzan con Aurora. / Five illustrated start-page landscapes: aurora, sunset, forest, ocean, and night. The selection applies to that tab; new tabs start with Aurora.
- **Historial** compartido entre pestañas, limitado a las últimas 30 direcciones confirmadas durante la sesión, con opción **Borrar historial reciente**. / Shared **history** across tabs, limited to the last 30 committed session addresses, with a **Clear history** action.
- Pestañas AdwTabView: crear, seleccionar, cerrar y reordenar mediante arrastre. Cerrar la última pestaña termina la aplicación. / AdwTabView tabs: create, select, close, and reorder by dragging. Closing the final tab exits the application.
- Indicador de captura multimedia por pestaña; al activarlo detiene la captura de cámara, micrófono o pantalla de esa página. / Per-tab media-capture indicator; activating it stops that page's camera, microphone, or display capture.
- Una vista WebKit por pestaña; las pestañas normales comparten una sesión de red. / One WebKit view per tab; ordinary tabs share one network session.
- Gestor inicial de descargas ligado a `NetworkSession`: lista, progreso estimado, cancelación, nombres saneados y selección de nombres que no sobrescriben archivos existentes. / Initial `NetworkSession`-owned download manager: list, estimated progress, cancellation, sanitized filenames, and non-overwriting destination selection.
- Las solicitudes `target=_blank` y `window.open()` crean pestañas relacionadas, presentadas cuando WebKit emite `ready-to-show`; no abren ventanas GTK independientes. / `target=_blank` and `window.open()` requests create related tabs, presented when WebKit emits `ready-to-show`; they do not open separate GTK windows.
- Los enlaces `mailto:`, `tel:`, `sms:`, `discord:` y `steam:` solo se entregan al manejador de escritorio después de un gesto del usuario y una confirmación; los demás esquemas externos se bloquean. / `mailto:`, `tel:`, `sms:`, `discord:`, and `steam:` links are handed to the desktop handler only after a user gesture and confirmation; other external schemes are blocked.
- Las solicitudes de permisos de WebKit muestran un diálogo por petición con el contexto de la pestaña y la capacidad solicitada; el origen de la página principal no garantiza identificar el frame iniciador y permitir o rechazar no crea permisos permanentes. / WebKit permission requests show a per-request dialog with the tab context and requested capability; the main-page origin is not guaranteed to be the initiating frame, and allowing or denying does not create persistent grants.
- La aplicación recibe solicitudes externas mediante GTK/GApplication y las enruta a la ventana principal existente. Solo acepta URI HTTP/HTTPS. La entrada de escritorio para esos esquemas está en `data/dev.rhovian.Browser.desktop`, pero su instalación, selección como navegador predeterminado y las pruebas reales siguen pendientes. / The application receives external requests through GTK/GApplication and routes them to the existing primary window. It accepts only HTTP/HTTPS URIs. The desktop entry for those schemes is in `data/dev.rhovian.Browser.desktop`, but installation, selection as the default browser, and real-world testing remain pending.
- Selector compacto de buscador con DuckDuckGo, Google y Bing; el proveedor activo se guarda en un archivo GLib KeyFile dentro del directorio XDG de configuración. Las búsquedas se envían únicamente al proveedor elegido al pulsar Intro. / Compact search-engine selector with DuckDuckGo, Google, and Bing; the active provider is saved in a GLib KeyFile under the XDG configuration directory. Searches are sent only to the selected provider when Enter is pressed.
- Sin telemetría propia, cuentas obligatorias ni servicio de sincronización. / No browser-owned telemetry, mandatory account, or synchronization service.
- Las descargas pueden abrirse manualmente con el manejador del escritorio tras confirmación; no hay una lista cerrada de extensiones. / Downloads can be opened manually with the desktop handler after confirmation; there is no closed extension allowlist.
- La protección antiphishing todavía no está implementada. El prototipo de listas se conserva, pero no descarga ni actualiza feeds automáticamente; cualquier conexión de mantenimiento deberá activarse explícitamente desde una futura opción. / Anti-phishing protection is not implemented yet. The feed prototype is retained, but it does not download or refresh lists automatically; any maintenance connection must be explicitly enabled through a future setting.
- Sin dependencia de Chromium/Blink. / No Chromium/Blink dependency.

El motor todavía debe superar pruebas de compatibilidad antes de considerarse una decisión arquitectónica definitiva.

The engine remains subject to compatibility testing before it is treated as a final architectural decision.

## Requisitos de compilación / Build prerequisites (Debian 13)

Instala los paquetes de desarrollo nativos / Install the native development packages:

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev libwebkitgtk-6.0-dev

Kalsit uses libadwaita 1.4 or newer for native adaptive window breakpoints. / Kalsit requires libadwaita 1.4 or newer for native adaptive window breakpoints.
```

Instala una versión de Rust que cumpla los requisitos del proyecto y ejecuta / Install a Rust toolchain that satisfies the project requirements, then run:

```sh
cargo check
cargo run
```

La aplicación abre una página de inicio local y no carga un sitio externo hasta que se introduce una dirección o búsqueda. En la barra, dominios con punto, localhost y direcciones IP se interpretan como destinos HTTPS si no llevan esquema; HTTP/HTTPS explícitos y `about:blank` se aceptan. Las palabras y frases se buscan con el proveedor seleccionado (DuckDuckGo, Google o Bing). Los esquemas no admitidos y las credenciales incrustadas se rechazan. El Historial se mantiene solo en memoria, no se guarda entre sesiones y no sustituye al historial atrás/adelante gestionado por WebKit.

The application opens a local start page and does not load an external site until an address or search is entered. In the address bar, dotted domains, localhost, and IP addresses without a scheme are treated as HTTPS destinations; explicit HTTP/HTTPS and `about:blank` are accepted. Words and phrases are searched with the selected provider (DuckDuckGo, Google, or Bing). Unsupported schemes and embedded credentials are rejected. History is session-only and does not replace WebKit's back/forward navigation history.

La lógica de historial, resolución, codificación de búsquedas y lectura/escritura de preferencias tiene pruebas unitarias escritas, pero todavía no se ha ejecutado una compilación ni las pruebas en Debian 13.

The history, address-resolution, search-encoding, and preference load/save logic has unit tests, but neither a build nor the tests have yet been run on Debian 13.

La página de inicio incluye el paisaje nocturno de Kalsit y conserva otros fondos seleccionables. El emblema SVG se usa como logo del navegador y como icono de escritorio; `make install` lo instala en el tema hicolor del sistema. / The start page includes the Kalsit night landscape and keeps other selectable backgrounds. The SVG emblem is used as the browser logo and desktop application icon; `make install` installs it into the system hicolor icon theme.

## Instalación local / Local installation

Para probar la integración con el escritorio, primero compila como usuario normal y después instala:

```sh
make release
sudo make install
```

Para instalar solo en tu cuenta, sin privilegios administrativos:

```sh
make install PREFIX="$HOME/.local"
```

La entrada de escritorio se instala junto al ejecutable y anuncia únicamente enlaces HTTP/HTTPS. Después, selecciona Kalsit como navegador predeterminado desde la configuración de aplicaciones de KDE. La instalación no cambia esa preferencia automáticamente.

Para desinstalar, utiliza `sudo make uninstall` (o el mismo `PREFIX` usado en una instalación de usuario). Esto es una instalación local desde el código fuente, no un paquete Debian `.deb`.

## Principios de desarrollo / Development principles

1. Evitar responsabilidades duplicadas. / Avoid duplicated responsibilities.
2. No desviarse del propósito principal del navegador. / Do not drift away from the browser's core purpose.
3. Justificar cada dependencia y función. / Keep dependencies and features justified.
4. No presentar trabajo inexistente o sin probar como terminado. / Never present unimplemented or untested work as complete.
5. Preferir componentes maduros antes que reinventarlos. / Prefer mature components over reinventing them.
6. Comprobar la compatibilidad web antes de optimizar prematuramente. / Validate web compatibility before premature performance tuning.

## Próximas etapas / Planned milestones

1. Verificar la compilación nativa y el inicio en Debian 13 / Wayland. / Verify the native build and launch on Debian 13 / Wayland.
2. Verificar direcciones, búsquedas, historial de navegación, redirecciones y estado de carga. / Verify address entry, searches, navigation history, redirects, and load-state behavior.
3. Probar compatibilidad real, reproducción multimedia, permisos y estabilidad básica. / Test real-world compatibility, media playback, permissions, and basic stability.
4. Validar localmente las pestañas, el cierre/reordenamiento, las cargas simultáneas y las descargas en KDE/Wayland. / Validate tabs, close/reorder behavior, concurrent loads, and downloads locally on KDE/Wayland.
5. Ampliar las preferencias solo cuando exista una necesidad clara, incluida la gestión segura de proveedores personalizados. / Extend preferences only when there is a clear need, including safe custom-provider management.
6. Diseñar y probar las protecciones de privacidad. / Design and test privacy protections.
7. Medir rendimiento y memoria antes de optimizar. / Measure performance and memory use before optimizing.
8. Preparar paquetes Debian `.deb` reproducibles. / Package reproducible Debian `.deb` builds.

## Licencia / License

La licencia del proyecto todavía no se ha definido. No asumas que los metadatos de Cargo conceden una licencia; se debe añadir el archivo de licencia del repositorio antes de distribuirlo.

The project license has not yet been finalized. Do not assume that the Cargo manifest metadata grants a license; the repository license file must be added before distribution.

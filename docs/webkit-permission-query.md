# Integración de consultas de permisos WebKit

Estado: consultas de estado conectadas a cada vista y precarga de decisiones persistentes de notificaciones conectada al `WebContext`; la UI y la autorización efectiva persistente siguen pendientes. No implica que la UI permita guardar nuevas decisiones.

## API Rust confirmada

En `webkit6 0.6.1` existen los siguientes elementos públicos:

- `WebViewExt::connect_query_permission_state`: callback con firma `Fn(&WebView, &PermissionStateQuery) -> bool`.
- `PermissionStateQuery::name()`: devuelve `Option<GString>`.
- `PermissionStateQuery::security_origin()`: devuelve `Option<SecurityOrigin>`.
- `PermissionStateQuery::finish(PermissionState)`: completa la consulta.
- `SecurityOrigin::to_str()`: representación del origen; también expone `protocol()`, `host()` y `port()`.
- `SecurityOrigin::for_uri()`: construye el objeto que WebKit necesita para precargar permisos de notificaciones desde un origen ya validado.
- `PermissionState`: variantes `Granted`, `Denied` y `Prompt` (enum no exhaustivo).

La señal está disponible desde WebKit 2.40, por lo que forma parte de la API de WebKitGTK 6.0 y de la versión 2.54.x usada como objetivo de Debian 13.

## Semántica que debe conservar Caldris

1. El callback debe responder únicamente a consultas que Caldris reconoce y puede resolver con un origen válido.
2. Si falta el nombre, el origen o el descriptor no está en la lista explícita de capacidades, no se debe inventar una equivalencia. Se deja que WebKit aplique el comportamiento predeterminado `Prompt`.
3. Para una consulta reconocida, se convierte el origen proporcionado por WebKit a `OriginKey` mediante la validación canónica ya existente. No se usa `WebView::uri()` como sustituto del origen de la consulta.
4. `Ask` se traduce a `PermissionState::Prompt`, nunca a `Granted`.
5. `Allow` y `Deny` reflejan exclusivamente una decisión explícita que ya fue guardada correctamente. La integración actual asocia la consulta a la pestaña que contiene el `WebView`; el gestor conserva el alcance temporal por ID de pestaña, aunque todavía no hay UI para crear esas decisiones.
6. La consulta de estado no concede por sí misma el acceso al dispositivo o capacidad. La autorización efectiva sigue dependiendo del flujo `permission-request` y de las limitaciones de atribución de origen documentadas en `permission-manager-design.md`.

WebKit indica que una consulta no atendida termina en `Prompt`. El callback puede finalizarla sincrónicamente con `finish()`; la API también permite retener la consulta para una respuesta asíncrona, pero Caldris no necesita esa complejidad para leer una política local en memoria.

## Integración actual

Cada `WebView` conecta `query-permission-state` al mismo `PermissionManager` compartido. El callback solo responde a los cuatro nombres reconocidos por `Capability::from_webkit_name` y a un `SecurityOrigin` que pueda normalizarse como origen HTTP(S) válido. Los casos ausentes, desconocidos o inválidos devuelven `false`, dejando que WebKit aplique `Prompt`. Para los casos reconocidos, `Ask` se convierte en `Prompt`, `Allow` en `Granted` y `Deny` en `Denied`. `notifications` se excluye temporalmente del callback: su estado se integrará mediante la precarga de `WebContext`, no como una consulta ordinaria.

El gestor se abre antes de crear la primera pestaña. Si la ruta no puede prepararse o el documento existente no supera la validación, Caldris muestra un error y no arranca con una política vacía; el archivo existente no se sustituye. Al cerrar una pestaña se limpian sus decisiones temporales.

Esta conexión solo responde a consultas de estado. No guarda nuevas decisiones, no concede por sí misma permisos a dispositivos y no cambia el diálogo genérico `permission-request`. La interfaz para crear/revocar decisiones y la coordinación especial de notificaciones siguen pendientes.

## Notificaciones: camino separado

Las notificaciones requieren además `WebContext::connect_initialize_notification_permissions` y `WebContext::initialize_notification_permissions`. Esta conexión ya está instalada sobre el `WebContext` compartido después de abrir y validar el `PermissionManager`, y antes de crear la primera pestaña.

En cada señal, Caldris lee el documento persistido y usa `PermissionDocument::notification_origins()` para obtener las listas de orígenes permitidos y denegados. Ese método puro solo incluye entradas `Notifications` con decisión persistente `Allow` o `Deny`; las decisiones temporales por pestaña no se incluyen porque la API de WebKit aplica la precarga al proceso web, no a una pestaña individual. Hay una prueba unitaria para verificar que no se filtren permisos de otras capacidades. La lista se pasa a `initialize_notification_permissions()` incluso cuando está vacía, para mantener sincronizado el estado inicial del proceso.

Esta precarga tiene dos consecuencias importantes:

- Para los orígenes incluidos en las listas, WebKit no emitirá después `NotificationPermissionRequest`.
- Solo afecta a procesos web que todavía no se han creado; no revoca ni reconfigura retroactivamente procesos existentes.

Por tanto, la integración debe conservar un único `WebContext` compartido, consultar la política actual dentro de la señal de inicialización y no simular revocación inmediata. Guardar o cambiar una decisión de notificaciones deberá esperar al siguiente proceso web para tener efecto garantizado. Los procesos ya existentes no se reconfiguran retroactivamente. `notifications` sigue excluido de `Capability::from_webkit_name`: no se debe reflejar una decisión temporal en una consulta de estado cuando la precarga efectiva solo conoce las decisiones persistentes.

## Orden de implementación

1. ~~Conectar las consultas de estado con el gestor local compartido.~~ Hecho en `src/main.rs`; pendiente de compilación y pruebas locales.
2. Añadir pruebas de la conversión entre `Decision` y `PermissionState`, así como del rechazo de origen ausente/no canónico.
3. ~~Conectar la precarga de notificaciones en el `WebContext` compartido.~~ Hecho en `src/main.rs`; pendiente de compilación y prueba con procesos web nuevos.
4. Diseñar cómo las decisiones nuevas se reflejan en procesos web ya existentes, sin afirmar que la precarga los revoca.
5. Mantener `permission-request` en modo conservador hasta que el origen iniciador de cada subtipo pueda atribuirse con fiabilidad.

## Referencias consultadas

- Rust `WebView` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- Rust `PermissionStateQuery` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/struct.PermissionStateQuery.html
- Rust `PermissionState` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/enum.PermissionState.html
- Rust `SecurityOrigin` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/struct.SecurityOrigin.html
- WebKitGTK 6.0, señal `query-permission-state`: https://webkitgtk.org/reference/webkit2gtk/stable/signal.WebView.query-permission-state.html
- WebKitGTK 6.0, `PermissionStateQuery`: https://webkitgtk.org/reference/webkit2gtk/stable/struct.PermissionStateQuery.html
- Rust `WebContext` y precarga de notificaciones: https://world.pages.gitlab.gnome.org/rust/webkit6-rs/stable/latest/docs/webkit6/struct.WebContext.html

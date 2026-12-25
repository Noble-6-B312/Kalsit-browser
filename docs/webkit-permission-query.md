# Integración de consultas de permisos WebKit

Estado: investigación de API completada; la señal todavía no está conectada al navegador. Este documento no implica que los permisos persistentes estén activos.

## API Rust confirmada

En `webkit6 0.6.1` existen los siguientes elementos públicos:

- `WebViewExt::connect_query_permission_state`: callback con firma `Fn(&WebView, &PermissionStateQuery) -> bool`.
- `PermissionStateQuery::name()`: devuelve `Option<GString>`.
- `PermissionStateQuery::security_origin()`: devuelve `Option<SecurityOrigin>`.
- `PermissionStateQuery::finish(PermissionState)`: completa la consulta.
- `SecurityOrigin::to_str()`: representación del origen; también expone `protocol()`, `host()` y `port()`.
- `PermissionState`: variantes `Granted`, `Denied` y `Prompt` (enum no exhaustivo).

La señal está disponible desde WebKit 2.40, por lo que forma parte de la API de WebKitGTK 6.0 y de la versión 2.54.x usada como objetivo de Debian 13.

## Semántica que debe conservar Caldris

1. El callback debe responder únicamente a consultas que Caldris reconoce y puede resolver con un origen válido.
2. Si falta el nombre, el origen o el descriptor no está en la lista explícita de capacidades, no se debe inventar una equivalencia. Se deja que WebKit aplique el comportamiento predeterminado `Prompt`.
3. Para una consulta reconocida, se convierte el origen proporcionado por WebKit a `OriginKey` mediante la validación canónica ya existente. No se usa `WebView::uri()` como sustituto del origen de la consulta.
4. `Ask` se traduce a `PermissionState::Prompt`, nunca a `Granted`.
5. `Allow` y `Deny` reflejan exclusivamente una decisión explícita que ya fue guardada correctamente. Una decisión temporal puede afectar la consulta de la pestaña correspondiente una vez que la integración pueda asociar de forma segura el identificador de pestaña.
6. La consulta de estado no concede por sí misma el acceso al dispositivo o capacidad. La autorización efectiva sigue dependiendo del flujo `permission-request` y de las limitaciones de atribución de origen documentadas en `permission-manager-design.md`.

WebKit indica que una consulta no atendida termina en `Prompt`. El callback puede finalizarla sincrónicamente con `finish()`; la API también permite retener la consulta para una respuesta asíncrona, pero Caldris no necesita esa complejidad para leer una política local en memoria.

## Notificaciones: camino separado

Las notificaciones requieren además `WebContext::connect_initialize_notification_permissions` y `WebContext::initialize_notification_permissions`.

La señal se emite antes de crear un nuevo proceso web. En ese momento, la aplicación debe construir las listas de `SecurityOrigin` permitidos y denegados a partir de las decisiones persistentes validadas y pasarlas a `initialize_notification_permissions()`.

Esta precarga tiene dos consecuencias importantes:

- Para los orígenes incluidos en las listas, WebKit no emitirá después `NotificationPermissionRequest`.
- Solo afecta a procesos web que todavía no se han creado; no revoca ni reconfigura retroactivamente procesos existentes.

Por tanto, la integración debe conservar un único `WebContext` compartido, consultar la política actual dentro de la señal de inicialización y no simular revocación inmediata. Guardar o cambiar una decisión de notificaciones deberá esperar al siguiente proceso web para tener efecto garantizado.

## Orden de implementación

1. Conectar las consultas de estado con el gestor local compartido. Resolver solo capacidades y orígenes reconocidos; dejar el resto en `Prompt`.
2. Añadir pruebas de la conversión entre `Decision` y `PermissionState`, así como del rechazo de origen ausente/no canónico.
3. Conectar la precarga de notificaciones en el `WebContext` compartido.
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

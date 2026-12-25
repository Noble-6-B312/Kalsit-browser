# Diseño del gestor de permisos

Estado: modelo puro, almacenamiento local, respuesta a consultas `query-permission-state` y precarga de notificaciones para nuevos procesos WebKit conectados; interfaz y autorización efectiva persistente pendientes. No representa un gestor de permisos completo.

## Objetivo

Dar al usuario controles comprensibles por sitio y por pestaña para cámara, micrófono, ubicación, notificaciones y otras capacidades que WebKit exponga. El diseño toma como referencia el Permission Manager de Firefox y los controles de sitio de Brave, pero conserva el modelo de seguridad y las API reales de WebKitGTK.

## Modelo de decisión

Una decisión persistente, cuando sea segura, se identifica por:

- **Origen exacto**: esquema + host normalizado + puerto efectivo. No usar solo dominio registrable.
- **Capacidad**: identificador interno estable de Caldris, no texto traducido ni nombre GType libre.
- **Decisión**: `Ask`, `Allow` o `Deny`.
- **Alcance**: persistente para el perfil o temporal para una pestaña.

Reglas:

1. El valor predeterminado es `Ask`; ausencia de registro nunca significa `Allow`.
2. No se admiten comodines, coincidencias por sufijo ni herencia automática a subdominios.
3. Un permiso temporal pertenece a una pestaña y desaparece al cerrarla.
4. Revocar una decisión persistente debe impedir que nuevas solicitudes la reutilicen.
5. El modo privado futuro debe mantener sus decisiones en memoria y eliminarlas al cerrar la sesión privada.
6. Los tipos desconocidos siguen denegándose; añadir una capacidad requiere una revisión explícita.
7. La UI debe distinguir «permiso guardado», «permiso temporal» y «captura actualmente activa». Son estados diferentes.

## Lo que ofrece WebKitGTK 6.0 / webkit6 0.6.1

### Consultas de estado

`WebView::query-permission-state` entrega un `PermissionStateQuery` con:

- `name()`: nombre de la capacidad consultada.
- `security_origin()`: origen asociado a esa consulta.
- `finish(PermissionState)`: respuesta `Granted`, `Denied` o `Prompt`.

La consulta de estado no debe confundirse con la autorización efectiva de cada solicitud. Si Caldris no maneja una consulta, WebKit documenta que el estado vuelve a `Prompt`. La futura implementación debe responder desde la política real y no responder `Granted` solo para hacer desaparecer un aviso.

### Solicitudes de permiso

La señal `permission-request` entrega un objeto genérico con `allow()` y `deny()`. No se debe asumir que cada subtipo expone el origen iniciador. En la implementación actual, la pestaña se muestra únicamente como contexto informativo y se advierte que una solicitud podría proceder de un frame incrustado.

**Bloqueo de diseño:** no persistir una concesión procedente de `permission-request` hasta que Caldris pueda atribuir esa solicitud a un origen fiable. El origen de la pestaña no prueba que el documento principal haya iniciado la solicitud.

### Notificaciones

Las notificaciones tienen un camino adicional. `WebContext::initialize_notification_permissions` acepta listas de `SecurityOrigin` permitidos y denegados. Para esos orígenes, WebKit no genera después un `NotificationPermissionRequest`; la precarga es necesaria porque una página puede consultar el estado antes de pedir mostrar una notificación.

La precarga solo afecta a procesos web que todavía no se han creado. Caldris ya conecta `initialize-notification-permissions` en el `WebContext` compartido, después de abrir el gestor y antes de crear la primera pestaña. En cada señal usa `PermissionDocument::notification_origins()` para proyectar únicamente decisiones persistentes `Notifications` (`Allow`/`Deny`), convierte los orígenes en objetos `SecurityOrigin` mediante `SecurityOrigin::for_uri()` y llama a `initialize_notification_permissions()`. La proyección está cubierta por una prueba unitaria que excluye capacidades distintas de notificaciones. No incluye decisiones temporales por pestaña: WebKit aplica esta lista al proceso, no a una pestaña individual. Guardar o revocar notificaciones no reconfigura retroactivamente procesos existentes; el cambio tendrá efecto garantizado cuando se cree otro proceso web. El descriptor `notifications` sigue fuera de `query-permission-state` para no reflejar decisiones temporales que la precarga no puede aplicar.

### Contexto y sesión de red

WebKit 6 separa `WebContext` y `NetworkSession`:

- `WebContext` agrupa aspectos comunes de las vistas y expone la señal de precarga de notificaciones.
- `NetworkSession` contiene la sesión de red y los datos del sitio persistentes/efímeros.
- `WebView` expone getters para consultar su contexto y sesión.
- El builder de `WebView` permite asignar explícitamente `web_context` y `network_session`.

Caldris crea una `NetworkSession` persistente compartida entre pestañas. Desde el commit `fe4bb900d29433a6429324b39df15e5f7ef9f181`, también obtiene una sola vez `WebContext::default()` y lo conserva en `BrowserController`; cada vista normal se construye con ese contexto explícito y con la `NetworkSession` persistente existente. Las ventanas emergentes siguen usando `related_view(source)` para conservar la relación con la vista que las abrió. No se crea un contexto por pestaña ni se sustituye la sesión de red. El uso explícito del contexto predeterminado busca hacer visible la arquitectura que antes dependía de la selección implícita de WebKit, sin cambiar el perfil a uno nuevo.

## Referencias de diseño de otros navegadores

- **Firefox**: almacena decisiones por origen y tipo de permiso, con valores separados para permitir, denegar y preguntar; también contempla permisos temporales por pestaña que se eliminan al cerrarla.
- **Brave**: ofrece controles generales y controles por sitio desde la interfaz de información del sitio.
- **Caldris**: adopta la separación entre origen/capacidad/decisión y el alcance temporal, pero no copia el almacenamiento interno ni la implementación de otro navegador.

El módulo `src/permissions.rs` implementa el modelo independiente de WebKit: origen exacto normalizado, capacidades explícitas, decisiones persistentes, precedencia de decisiones temporales por pestaña y validación del documento versionado. `src/permission_store.rs` aporta el gestor y almacenamiento transaccional. Desde el commit `64ab2f0`, cada `WebView` conecta `query-permission-state` a ese gestor: el callback usa el `SecurityOrigin` de la consulta, solo resuelve descriptores reconocidos (`camera`, `microphone`, `geolocation`, `clipboard-read`) y deja el resto en el `Prompt` predeterminado. `notifications` se mantiene fuera de ese callback y su precarga específica ya está conectada en `WebContext` para procesos web nuevos. Al cerrar una pestaña limpia sus decisiones temporales. El gestor se carga antes de crear la primera vista; un documento corrupto o una ruta insegura impiden iniciar el navegador, en lugar de sustituir la política por una vacía. Esta integración no crea ni revoca decisiones desde la UI y no concede por sí misma acceso efectivo a cámara, micrófono u otros recursos. El mapeo de nombres para consultas se limita a los descriptores conocidos `camera`, `microphone`, `geolocation` y `clipboard-read`; `notifications` se reserva para la inicialización específica del `WebContext`, y nombres no reconocidos permanecen fuera del modelo. Fullscreen y pointer lock siguen siendo eventos de solicitud, no se presumen descriptores consultables.

## Fases previstas

1. **Contexto explícito (implementado, pendiente de prueba local)**: conservar un único `WebContext::default()` en `BrowserController`, asignarlo explícitamente a las vistas normales y mantener `related_view(source)` para ventanas emergentes. La `NetworkSession` persistente permanece sin cambios.
2. **Modelo puro y pruebas (implementado, pendiente de ejecutar)**: `src/permissions.rs` define origen canónico, capacidades admitidas, decisiones y precedencia temporal/persistente. Incluye pruebas para puertos, esquemas, IDN, subdominios, duplicados, versiones y capacidades desconocidas.
3. **Persistencia y gestor transaccional (implementados, pendientes de prueba local)**: `src/permission_store.rs` guarda el documento versionado en el directorio privado de datos de Caldris y expone `PermissionManager`: carga la política, mantiene las decisiones temporales en memoria y solo publica una decisión persistente después de que el guardado termina correctamente. Limita el archivo a 256 KiB, rechaza enlaces simbólicos y archivos no regulares, valida el esquema y los campos, y reemplaza mediante temporal en el mismo directorio, `fsync` y `rename`. Los archivos nuevos se restringen a `0600` y el directorio a `0700` en Unix. Si la lectura falla o el documento está corrupto, devuelve un error; no lo sobrescribe automáticamente. No guardar decisiones de capacidades cuyo origen no sea fiable.
4. **Consultas de estado (integradas, pendientes de prueba local)**: `query-permission-state` usa el origen que entrega WebKit y responde según el modelo; los nombres desconocidos permanecen en `Prompt`.
5. **Notificaciones (precarga conectada, pendiente de prueba local)**: aplicar decisiones persistentes durante `initialize-notification-permissions`; los procesos existentes no se reconfiguran y los cambios requieren un proceso nuevo para tener efecto garantizado.
6. **Solicitudes efectivas y revocación**: conectar solo los tipos cuya atribución de origen sea demostrablemente correcta; conservar `Ask` para el resto.
7. **Interfaz**: panel de permisos del sitio, lista global de permisos guardados y revocación. La limpieza de decisiones temporales al cerrar pestaña ya está conectada.

No se debe presentar el gestor como completo hasta comprobar los flujos con procesos web nuevos y existentes en Debian 13.

## Referencias

- Firefox Permission Manager: https://source.firefox.dev/docs/permissions/manager.html
- Firefox permisos temporales por pestaña: https://source.firefox.dev/docs/permissions/browser-scoped.html
- Brave, configuración de permisos globales y por sitio: https://support.brave.app/hc/en-us/articles/360018205431-How-do-I-change-site-permissions
- WebKitGTK, `WebContext::initialize_notification_permissions`: https://webkitgtk.org/reference/webkit2gtk/stable/method.WebContext.initialize_notification_permissions.html
- Rust `WebContext` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebContext.html
- Rust `WebView` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- Rust `PermissionStateQuery` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/struct.PermissionStateQuery.html
- Rust `PermissionState` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/enum.PermissionState.html
- WebKitGTK 6.0, migración y separación de `WebContext` / `NetworkSession`: https://github.com/WebKit/WebKit/blob/main/Source/WebKit/gtk/migrating-to-webkitgtk-6.0.md

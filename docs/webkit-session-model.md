# WebKitGTK 6.0: modelo de sesiones para pestañas

Estado: modelo de arquitectura documentado y spike de integración escrito con las bindings Rust `webkit6 0.6.1`. El código todavía no está compilado ni probado en ejecución.

## Cambio de API que condiciona el diseño

WebKitGTK 6.0 trasladó la gestión de red desde las APIs antiguas de `WebContext` / `WebsiteDataManager` a `NetworkSession`.

- Existe una sesión persistente global por defecto.
- Se pueden crear sesiones persistentes explícitas con `NetworkSession::new(...)`.
- Se pueden crear sesiones efímeras con `NetworkSession::new_ephemeral()`.
- Varias `WebView` pueden compartir el mismo objeto `NetworkSession`.
- La sesión se asigna a la vista durante su construcción; en las bindings Rust actuales se expone el constructor builder de `WebView` y su propiedad `network_session`.
- La señal `download-started` se escucha en `NetworkSession`, no en `WebContext`.

## Política propuesta para Caldris

### Navegación normal

1. Crear una única sesión persistente normal para el perfil del navegador.
2. Mantenerla en el controlador de ventana o en un propietario de perfil de vida más larga que todas las pestañas.
3. Construir cada nueva WebView normal con exactamente esa sesión compartida.
4. No crear una sesión persistente independiente por pestaña: dividiría cookies y otros datos que normalmente deben compartirse entre pestañas.
5. La sesión normal de producción usa directorios explícitos derivados de GLib/XDG: `user_data_dir()/rhovian-browser/webkit-data` para datos web y `user_cache_dir()/rhovian-browser/webkit-cache` para caché. El arranque crea ambos directorios y muestra un error si no puede prepararlos; no cae silenciosamente en otra ubicación.

#### Perfil normal implementado

`src/profile.rs` crea una única `NetworkSession` persistente con rutas explícitas:
- Datos web: directorio de datos XDG del usuario, bajo `rhovian-browser/webkit-data`.
- Caché: directorio de caché XDG del usuario, bajo `rhovian-browser/webkit-cache`.

Las carpetas se preparan antes de crear la sesión. Si el sistema no permite crearlas o sus rutas no pueden representarse como UTF-8 para la API de WebKit, la inicialización se detiene con un diálogo de error. Todas las pestañas normales continúan compartiendo esta sesión. No se han añadido todavía perfiles múltiples ni modo privado.

El historial reciente de Caldris sigue siendo una lista acotada en memoria (`src/history.rs`); no se persiste en disco y es independiente de los datos de sitios web gestionados por WebKit. Antes de guardar una entrada, conserva únicamente esquema, host, puerto y ruta: elimina credenciales embebidas, query strings y fragmentos para no retener contraseñas, búsquedas, códigos de un solo uso o tokens. Al abrir una entrada reciente se navega a esa dirección normalizada, por lo que una página que dependa de parámetros de consulta puede no restaurar exactamente el mismo estado. Esta protección no puede detectar secretos codificados dentro de segmentos de la ruta.

El control **Borrar historial reciente** vacía únicamente esta lista temporal en memoria. No elimina cookies, caché, almacenamiento local/IndexedDB, permisos de sitios, descargas ni la pila atrás/adelante de cada WebView. La interfaz incluye una aclaración de este alcance; no debe presentarse como una limpieza general de privacidad. La limpieza de datos web será una operación separada, con alcance por sitio o por perfil y confirmación explícita, después de definir qué categorías de datos puede borrar la API de WebKit.

El historial reciente tampoco sustituye al historial de navegación atrás/adelante que mantiene WebKit.

## Limpieza futura de datos web

La binding fijada en el proyecto, `webkit6 0.6.1`, expone el acceso desde `NetworkSession::website_data_manager()`. El administrador ofrece operaciones asíncronas:
- `fetch(types, cancellable, callback)` para enumerar los registros disponibles.
- `remove(types, website_data, cancellable, callback)` para retirar categorías de datos de registros concretos.
- `clear(types, timespan, cancellable, callback)` para retirar categorías de datos del perfil.

La futura interfaz debe distinguir claramente dos acciones:
1. **Eliminar datos de un sitio:** consultar los registros de WebKit y permitir seleccionar uno; no inferir el dominio a partir del historial reciente, porque ese historial elimina query y fragmento y no es el inventario de almacenamiento de WebKit.
2. **Borrar datos de navegación del perfil:** solicitar confirmación y usar las categorías explícitas de `WebsiteDataTypes`; mostrar el resultado de la operación asíncrona y no anunciar éxito antes de recibirlo.

WebKit documenta que `clear` con `timespan = 0` elimina todos los datos de los tipos seleccionados. También advierte que, por una limitación de implementación, `clear` con un intervalo distinto de cero actualmente no elimina cookies almacenadas. Por ello, no ofrecer todavía filtros de «última hora» o «últimos días» como si garantizasen una limpieza completa. La primera versión de limpieza, cuando se implemente y valide, debe limitarse a una operación explícita de todos los datos seleccionados del perfil; la limpieza selectiva por sitio puede usar `fetch` + `remove` y debe comprobarse con cookies, almacenamiento local, IndexedDB y cachés.

No borrar manualmente los directorios XDG mientras la sesión WebKit está activa. No incluir historial de descargas ni archivos descargados dentro de «datos del sitio»: son recursos separados con políticas propias. Tampoco presentar la limpieza del perfil como borrado seguro de copias, backups, swap o registros externos al navegador.

Fuentes de API para la versión fijada:
- `NetworkSession::website_data_manager`: https://docs.rs/webkit6/0.6.1/webkit6/struct.NetworkSession.html
- `WebsiteDataManager::fetch / remove / clear`: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebsiteDataManager.html
- `WebsiteData::name / size / types`: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebsiteData.html
- Limitación de limpieza por intervalo: https://api.pygobject.gnome.org/WebKit-6.0/class-WebsiteDataManager.html

## Navegación y apertura de aplicaciones externas

La señal `decide-policy` se aplica a las decisiones de navegación y creación de ventanas de cada `WebView`. Las redirecciones HTTP/HTTPS continúan bajo el control normal de WebKit; no se abren aplicaciones externas por una redirección web. Las navegaciones HTTP/HTTPS que incrustan usuario o contraseña en la URL se bloquean también, aunque procedan de un enlace dentro de una página.

Los esquemas `about:blank`, `data:`, `blob:` y `javascript:` se dejan a WebKit como esquemas internos del contenido web. Los enlaces `mailto:`, `tel:`, `sms:`, `discord:` y `steam:` se consideran candidatos para el manejador de escritorio, pero solo se entregan al sistema si la navegación procede de un gesto del usuario y este confirma en un diálogo. El diálogo muestra el tipo de aplicación solicitado, no la URI completa, que podría contener datos privados. El lanzamiento usa la API asíncrona de GIO y los errores se muestran al usuario.

Los esquemas externos no incluidos en esa lista se bloquean; tampoco se permite que una página active un manejador externo mediante una navegación sin gesto del usuario. La lista es intencionalmente pequeña: añadir otros esquemas requiere revisar su uso y su manejador esperado. La disponibilidad de una aplicación asociada depende de la configuración del escritorio; Caldris no instala ni elige manejadores por el usuario.

Las ventanas emergentes HTTP/HTTPS siguen la política existente: solo se crean para acciones con gesto del usuario y se presentan cuando WebKit emite `ready-to-show`. Los enlaces externos que abren aplicaciones no crean una pestaña vacía.

Los enlaces HTTP/HTTPS recibidos desde el escritorio (por ejemplo, un callback de inicio de sesión web) siguen entrando mediante `GApplication::open` y se validan antes de navegar. Los callbacks basados en esquemas personalizados no se registran como protocolos de Caldris: se entregan al manejador del sistema únicamente desde una acción web confirmada por el usuario.

## Solicitudes de permisos web

Cada nueva `WebView` conecta la señal `permission-request` de WebKit. Las solicitudes reconocidas muestran un diálogo Sí/No y no se conceden silenciosamente. La política actual es de decisión por solicitud: todavía no hay una base persistente de permisos por sitio ni una pantalla para revisar permisos concedidos.

La solicitud de cámara y micrófono se distingue según el tipo de dispositivo solicitado. También se reconocen ubicación, notificaciones, pantalla completa, bloqueo del puntero, portapapeles, información de dispositivos, acceso a datos de otro sitio, contenido multimedia protegido y WebXR.

Los tipos de permiso que Caldris no reconoce se deniegan automáticamente. Esto evita que una nueva clase de permiso de WebKit quede aprobable accidentalmente con un texto genérico que el usuario no entiende. Cuando se incorpore un tipo nuevo, primero habrá que identificar su impacto y añadir una descripción específica y pruebas.

El diálogo identifica explícitamente el contexto de la pestaña y muestra el origen HTTP(S) de la página principal con esquema y puerto cuando corresponde; no afirma que ese origen sea necesariamente quien inició la solicitud. El callback genérico recibe el `WebView` y el objeto `PermissionRequest`, cuya interfaz común solo expone `allow` y `deny`, no un origen universal. En `webkit6 0.6.1`, `UserMediaPermissionRequest` y `GeolocationPermissionRequest` tampoco exponen un método `security_origin`; `XRPermissionRequest` sí lo ofrece, pero solo con la feature `v2_52`, que no está habilitada por el proyecto. Por tanto, una solicitud iniciada por un iframe de otro origen no puede atribuirse de forma fiable usando esta señal genérica y el origen de la página principal. No crear permisos persistentes por sitio ni decisiones automáticas basadas en ese origen principal. Si el origen iniciador no puede obtenerse de una API específica para ese tipo de permiso, la interfaz debe seguir identificándolo como contexto de pestaña, no como origen solicitante.

No persistir concesiones por ahora. Una futura gestión por sitio debe basarse en el origen de seguridad que WebKit proporciona para cada tipo de solicitud, cuando esté disponible, y no en el texto visible ni en el historial reciente. Las decisiones deben poder revocarse desde una interfaz de permisos.

Matiz importante de la API fijada: `WebView::query-permission-state` sí está disponible en `webkit6 0.6.1`. Su `PermissionStateQuery` expone `name()` y `security_origin()`, y permite responder `Granted`, `Denied` o `Prompt`. Esta señal corresponde a consultas de estado de la Permissions API (por ejemplo, `navigator.permissions.query()`). no sustituye a `permission-request` ni demuestra por sí sola qué frame inició una solicitud real de cámara, micrófono o ubicación. Puede servir para reflejar en la web una decisión persistente futura, pero la concesión efectiva debe seguir validándose en el callback de solicitud y con un origen iniciador fiable para ese tipo concreto. Hasta entonces, Caldris mantiene el diálogo por solicitud y no persiste permisos.

## Navegación privada (futura)

1. Crear una sesión efímera separada para el conjunto de pestañas privadas.
2. Compartir esa sesión solo entre las pestañas que pertenezcan al mismo contexto privado, si se adopta ese modelo.
3. No reutilizar la sesión normal.
4. No confundir modo privado con ocultar entradas del historial: también deben quedar aislados los datos web y el almacenamiento gestionado por la sesión.
5. No prometer borrado absoluto de todo rastro del sistema operativo; el alcance debe documentarse con precisión.

La política exacta para varias ventanas privadas aún debe decidirse: una sesión efímera por ventana o una sesión efímera compartida por todo el grupo privado. No elegirlo por adelantado.

## Propiedad y cierre

- El propietario de perfil conserva una referencia fuerte a la sesión mientras existan vistas que la usan.
- Cada pestaña posee su propia WebView y estado de navegación.
- Cerrar una pestaña elimina su página y libera su WebView cuando no queden referencias necesarias.
- Cerrar una pestaña no debe destruir la sesión normal compartida ni afectar a otras vistas.
- Los eventos de descarga pertenecen a la sesión y deben continuar bajo un gestor de descargas de ventana/perfil; no deben depender de que la pestaña iniciadora siga abierta.
- `NetworkSession::connect_download_started` entrega un `Download` con referencia contada. El gestor debe conservarlo hasta `finished` y registrar por separado los errores recibidos por `failed`.
- La binding `webkit6 0.6.1` expone `connect_decide_destination`, `set_destination`, `connect_received_data`, `connect_failed`, `connect_finished`, `estimated_progress` y `received_data_length`.
- La decisión de destino ocurre antes de que comience la transferencia. Si Caldris maneja `decide-destination`, debe asignar un destino válido antes de permitir que la descarga continúe; no debe bloquear el hilo GTK esperando interacción. La documentación de WebKit permite dejar la decisión pendiente de forma asíncrona, pero esa ruta requiere una interfaz de selección y cancelación bien diseñada.
- La política inicial recomendada es usar el directorio Descargas del usuario, sanitizar el nombre sugerido y elegir un nombre libre sin sobrescribir. La ruta XDG/directorio especial debe obtenerse del sistema, no codificarse. Si no se puede determinar un destino seguro, cancelar con un estado comprensible en vez de escribir en una ubicación inesperada.
- El gestor debe mostrar estado y progreso sin retener referencias a pestañas cerradas. La cancelación explícita del usuario llama a `Download::cancel`; cerrar la pestaña de origen no debe hacerlo.

## Gestor inicial integrado

`src/downloads.rs` conecta `NetworkSession::download-started` con una lista GTK compartida. Conserva referencias fuertes a las descargas activas hasta `finished`, y las elimina de ese registro al finalizar. El callback de destino usa `glib::user_special_dir(UserDirectory::Downloads)`, sanea el nombre sugerido y busca un nombre libre con sufijo incremental. `allow-overwrite` permanece desactivado. La interfaz muestra progreso estimado y permite cancelar cada transferencia. Las filas terminadas se limitan a las 50 más recientes; las descargas activas nunca se retiran de la lista por ese límite. Si no existe un directorio Descargas resoluble, cancela la transferencia en lugar de guardar en una ruta alternativa inesperada.

El historial de descargas completadas se persiste localmente en `user_data_dir()/rhovian-browser/download-history.json`. Guarda como máximo 50 registros con solo el nombre saneado y el tamaño en bytes; no guarda URL de origen, contenido, tipo MIME ni ruta absoluta. Al iniciar, solo restaura registros cuyo archivo siga existiendo dentro del directorio Descargas configurado actualmente. Un JSON ilegible se ignora y comienza una lista vacía; si no puede prepararse el directorio de datos o escribirse el archivo temporal, la descarga continúa y el historial no se actualiza. La escritura usa un archivo temporal y renombrado para evitar dejar un JSON parcialmente escrito. En sistemas Unix, el directorio de datos de Caldris se restringe a permisos 0700 y el archivo de historial y su temporal a 0600; si no se pueden aplicar los permisos del directorio, el historial no se carga ni se guarda. En otras plataformas, estas restricciones POSIX no se aplican. Esta lista es metadato local, no un historial de navegación ni una garantía de que el archivo siga siendo seguro o confiable.

La apertura de un archivo descargado es siempre manual y requiere una segunda confirmación. «Abrir…» está disponible para cualquier archivo descargado que siga existiendo, sin una lista cerrada de extensiones: los usuarios pueden necesitar abrir ejecutables, scripts, paquetes, documentos web u otros formatos con herramientas que hayan instalado. Antes de entregar la URI local a GIO, Caldris vuelve a comprobar que el archivo exista. No invoca un shell ni ejecuta comandos propios; solicita al escritorio que abra el archivo con el manejador predeterminado configurado por el usuario. La confirmación advierte que solo deben abrirse archivos confiables, pero no garantiza que el contenido sea seguro ni impide que el manejador elegido ejecute un formato activo. La asociación y el comportamiento final dependen de las aplicaciones y preferencias del escritorio.

Este corte no incluye reanudar descargas, límites de concurrencia ni selección interactiva de destino. Cuando una descarga termina correctamente, la fila habilita «Mostrar carpeta»: solo esa acción explícita entrega la URI de la carpeta contenedora al manejador predeterminado del escritorio mediante GIO. Caldris no abre ni ejecuta el archivo descargado automáticamente. Si el escritorio no tiene un manejador para la carpeta, se muestra el error devuelto por GIO. La búsqueda de nombre libre más `allow-overwrite(false)` evita sobrescrituras silenciosas; ante una carrera de filesystem la descarga puede fallar, pero no debe reemplazar el archivo que apareció entretanto. Todo el flujo sigue pendiente de validación local.

Los nombres sugeridos se normalizan antes de construir el destino: se descartan componentes de ruta, se sustituyen separadores y caracteres no válidos, y se neutralizan controles Unicode bidireccionales que podrían hacer que una extensión o parte del nombre se muestre en un orden engañoso. El componente se limita a 240 bytes UTF-8 para dejar margen frente a límites comunes de filesystem. Esta normalización mejora la legibilidad y reduce riesgos de ruta/nombre; no valida el contenido descargado ni convierte un archivo en seguro para abrir.

## Modelo de procesos y aislamiento

WebKitGTK 6.0 mantiene el sandbox del proceso web obligatorio y el cambio de proceso entre sitios cruzados también es obligatorio. No asumir que una pestaña equivale a un proceso web exclusivo ni que compartir una NetworkSession implica compartir un único proceso web.

Caldris debe tratar cada WebView como identidad de pestaña y dejar que WebKit administre sus procesos. La interfaz debe tolerar que el proceso web asociado a una vista sea reemplazado durante navegación entre orígenes.

## Eventos y estado de la interfaz

Cada señal de una WebView debe actualizar primero el estado de su propia pestaña. Solo después puede reflejarse en la barra compartida si esa pestaña sigue seleccionada.

La selección activa es la única fuente para dirección, título, atrás/adelante, recargar/detener y estado de carga/error. Los eventos de pestañas en segundo plano pueden actualizar su propio estado, pero nunca sobrescribir los controles compartidos.

Los callbacks no deben formar ciclos de referencias fuertes entre ventana, controles, notebook, páginas y WebViews. En particular, una señal de una WebView no debe capturar referencias fuertes a controles que viven dentro de la misma ventana. Usar referencias débiles y comprobar su disponibilidad antes de actualizar la interfaz.

## Terminación inesperada del proceso web

WebKit emite `WebView::web-process-terminated` cuando el proceso web asociado termina anormalmente y entrega una razón. La binding Rust `webkit6 0.6.1` expone `connect_web_process_terminated` y el enum no exhaustivo `WebProcessTerminationReason`.

Política para el prototipo:
- Registrar la terminación en el estado de la pestaña afectada.
- Si está seleccionada, mostrar el motivo y ofrecer recarga manual.
- No recargar automáticamente: la página puede contener formularios o estado no recuperable.
- No cerrar la pestaña ni borrar su URI.
- Limpiar el aviso cuando el usuario inicie una navegación o recarga.

La recuperación automática, restauración de formularios y límites de reintentos requieren diseño y pruebas separados. No forman parte del spike.

## Spike de integración WebKit

Existe `experiments/webkit-tabs-spike/`, aislado del Cargo principal. Usa una sesión persistente explícita compartida por sus WebViews, una WebView por pestaña y una página inicial HTML local. Incluye navegación HTTP/HTTPS básica, controles sincronizados desde la pestaña activa, cierre/reordenamiento y reemplazo de la última pestaña.

El spike ahora usa referencias débiles para los controles compartidos en callbacks de WebView y registra terminaciones del proceso web por pestaña. No hace recarga automática.

La sesión del spike usa directorios predeterminados de WebKit. No comparte la configuración explícita XDG del perfil normal de producción; las rutas XDG y la separación de perfiles para el spike siguen fuera de su alcance. Tampoco incluye búsqueda, historial, descargas, ventanas emergentes, modo privado, restauración de sesión ni política de permisos. El manejo de ventanas emergentes se estudia por separado en `experiments/webkit-popup-spike/`.

## Errores de carga y recuperación

La señal `WebView::load-failed` se emite cuando falla una operación de carga. En `webkit6 0.6.1`, el callback Rust recibe la vista, el evento de carga, la URI fallida y un `glib::Error`, y devuelve `bool`.

Política del spike:
- Marcar un fallo genérico en el estado de la pestaña afectada; no conservar ni mostrar la URI fallida en el mensaje de estado, porque su query puede contener códigos de un solo uso o tokens de sesión.
- Actualizar el estado compartido solo si esa pestaña sigue seleccionada.
- Devolver `false` desde el callback para no suprimir el manejador predeterminado de WebKit; así se conserva su página de error estándar.
- Mantener el aviso genérico visible en la barra de estado hasta que comience una nueva navegación o una recarga explícita.
- No escribir URI fallidas completas en logs ni mensajes de diagnóstico.

Esto cubre errores ordinarios de carga, no terminaciones del proceso web, que siguen siendo un estado separado.

## Política para nuevas ventanas y enlaces

WebKit diferencia `NEW_WINDOW_ACTION` dentro de `decide-policy` y la señal `WebView::create`. La señal `create` solicita una nueva WebView; si se atiende, el handler debe devolver esa vista. La vista nueva debe construirse como relacionada con la WebView de origen mediante la propiedad construct-only `related-view`, para conservar la relación de proceso/sesión que WebKit espera.

Además, WebKit indica que la nueva vista no debe mostrarse al usuario hasta que emita `ready-to-show`. En la binding Rust `webkit6 0.6.1` existen `connect_create`, `WebViewBuilder::related_view` y `connect_ready_to_show`.

Existe ahora `experiments/webkit-popup-spike/`, aislado del Cargo principal. Conecta `create`, construye la nueva vista con `related_view(source_view)`, adjunta su página al `GtkNotebook` oculta y la hace visible/seleccionada solo al recibir `ready-to-show`. La integración de producción solo acepta solicitudes cuyo `NavigationAction::is_user_gesture()` sea verdadero; las aperturas automáticas sin gesto se rechazan. Esta señal es una primera barrera contra popups no solicitados, no un límite de tasa ni una garantía contra páginas abusivas. El callback devuelve la nueva WebView como `Option<gtk::Widget>`.

El spike mantiene el propietario de la página en el notebook y usa referencias débiles en el callback de presentación. No crea una ventana GTK separada. La relación `related-view` es construct-only y WebKit la usa para mantener la relación de proceso web y NetworkSession con la vista de origen.

El spike también instala un botón de cierre por pestaña y escucha `WebView::close`, señal emitida cuando la página solicita cerrar la vista (por ejemplo, mediante `window.close()`). Ambos caminos eliminan la misma página del notebook. Si se cierra la última, se crea una pestaña normal nueva para mantener la ventana utilizable. Los callbacks conservan referencias débiles al notebook y a la página.

Sigue siendo una prueba de ciclo de vida, no una política completa de ventanas: no gestiona diálogos modales, dimensiones/posición solicitadas, permisos, descargas ni límites contra creación abusiva de ventanas. No integrarlo en producción hasta compilarlo y probar cierres, múltiples solicitudes y navegación real.

## Production close requests

The production tab path listens to `WebView::close` as well as the GTK close button. Both use the same window-owned tab removal routine, including replacement of the final tab and preservation of the shared history/session owners. Production also handles `WebView::create`: it creates a related view with `related_view(source_view)`, attaches its tab hidden, and presents it only on `ready-to-show`. Nested create requests install the same handler recursively. This does not create separate GTK windows.

## Fuentes primarias consultadas

- Guía oficial de migración WebKitGTK 6.0: https://github.com/WebKit/WebKit/blob/main/Source/WebKit/gtk/migrating-to-webkitgtk-6.0.md
- Binding Rust WebView: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- Binding Rust NetworkSession: https://docs.rs/webkit6/0.6.1/webkit6/struct.NetworkSession.html
- Binding Rust WebView signals: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- WebKitGTK WebView create/ready-to-show: https://api.pygobject.gnome.org/WebKit-6.0/class-WebView.html

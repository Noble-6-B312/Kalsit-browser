# Kalsit — Plan 2: auditoría, estado y consolidación

> Documento operativo complementario de [Plan 1](KALSIT-PLAN.md). Este documento registra evidencia, auditorías, estado remoto, ramas, commits, validaciones y consolidación.
>
> - Repositorio: `Noble-6-B312/Kalsit-browser`
> - Rama única de trabajo vigente: `work/kalsit-consolidacion-2027`
> - Rama de respaldo inmutable: `backup/local-kalsit-2027`
> - `main` intacta; PR #4 no se fusiona ni se modifica sin autorización.
> - Última actualización: 02-01-2027
> - El árbol local del usuario no se sobrescribe ni se sincroniza automáticamente.

## Cómo usar este documento

- Mantener aquí el estado real, no duplicar toda la hoja de ruta del Plan 1.
- Cada tanda debe registrar objetivo, archivos, commit, evidencia de verificación, limitaciones y siguiente paso.
- Diferenciar revisión estática, CI, compilación local y pruebas manuales.
- No marcar una función como terminada solo porque existe su módulo, botón o callback.
- Actualizar las secciones existentes; no crear registros paralelos para el mismo tema.
- El Plan 1 conserva objetivos, arquitectura, reglas de las 4 D y decisiones técnicas generales.

## Estado vigente — 02-01-2027 (prevalece sobre auditorías históricas anteriores)

### Ramas y límites
- Rama activa: `work/kalsit-consolidacion-2027`.
- HEAD revisado antes de esta tanda: `9aea18fc3f20b8ae42c6be683bbdadc8e3b9f0f4` — corrección de propiedad de la tira de pestañas y filtro de historial, seguida de formato. No hay compilación ni pruebas locales registradas.
- Rama de respaldo: `backup/local-kalsit-2027`, no modificar.
- `main` permanece intacta. No hacer merge, no borrar ramas y no alterar PR #4 sin autorización.
- No usar GitHub Actions: cuota agotada. La compilación y las pruebas locales las ejecuta el usuario.
- No modificar ni sincronizar el árbol local del usuario; es una fuente distinta y debe compararse explícitamente antes de cualquier actualización.

### Refactors completados en la rama activa
- [x] Introducir `TabCreationContext` y `TabOpenOptions` para reducir argumentos de creación de pestañas.
- [x] Extraer el menú contextual a `src/ui/context_menu.rs`.
- [x] Extraer eventos de navegación/ciclo de vida, título/favicon y captura a `src/ui/tab_lifecycle.rs`.
- [x] Extraer cierre de pestañas a `src/ui/tabs.rs`.
- [x] Extraer creación de pestañas emergentes a `src/ui/popup.rs`.
- [x] Extraer consulta de estado de permisos a `src/ui/permission_events.rs`.
- [x] Extraer apertura de URI externa a `src/ui/browser_controller.rs`.
- [x] Extraer la inicialización de servicios compartidos a `src/browser_runtime.rs`: sesión persistente, contexto WebKit, política de notificaciones, permisos, runtime de amenazas, ajustes e historial.
- [~] Continuar reduciendo responsabilidades de `src/main.rs` con extracciones pequeñas y contratos explícitos. La composición GTK de la ventana sigue principalmente en `main.rs`.
- [~] Separar con criterio bootstrap/runtime de composición de ventana; la primera frontera ya existe, falta auditar y separar la composición UI sin crear módulos paralelos.

Commits de referencia:
- `7452301afdccd99e4595ef1ba65a2ae2da464f21` — contexto de creación de pestañas.
- `37fb2bbdc99348d49f465fcaf748952b639e13d5` — menú contextual.
- `40ea228313a2cef7abb6f9b9cd48514d806eea282` — ciclo de navegación.
- `ad0da959f965b55088223630e314fb81514d81cb` — título/favicon.
- `6bfffd2373ee35d768ddaff7e3c4ca2f7a6fb565` — captura multimedia.
- `4059ceb4515cb1b3d30798acb4c58ec8a9c5d7ab` — cierre de pestaña.
- `c35b7ce` — creación de pestañas relacionadas para popups.
- `a688e7abda30b1e4917e9520e836543423b93046` — consulta de estado de permisos.
- `4bc273956a261b36bad0edf069e2c0c9c75e5685` — apertura de URI externa.

### Verificación y limitaciones
- Las extracciones anteriores se revisaron estáticamente en GitHub; no se ejecutaron compilación ni pruebas en el equipo del usuario para estos commits.
- No afirmar que el estado actual compila o funciona hasta recibir evidencia local del usuario.
- La antigua referencia de rama activa a `fix/compilacion` queda **obsoleta**; se conserva en las entradas históricas únicamente para entender auditorías anteriores.
- Los antiguos estados del PR #4, CI #477/#485/#509 y snapshots de `fix/compilacion` son históricos y no describen el HEAD actual.

### Próxima secuencia
1. Seguir leyendo Plan 1 y Plan 2 antes de cada tanda.
2. Auditar los bloques restantes de composición GTK dentro de `connect_activate`; extraer una responsabilidad por vez y solo cuando sus dependencias y callbacks tengan una frontera clara.
3. Después de estabilizar esa separación, integrar las preferencias de protección por sitio con mecanismos reales de WebKitGTK; mantener desactivados los controles sin backend.
4. Retomar la matriz de pruebas locales cuando el usuario lo decida; registrar commit y resultados exactos.
5. Para cada función nueva, investigar primero soluciones existentes en WebKitGTK/GTK y proyectos de referencia; evaluar reimplementación Rust/FFI con licencia y acoplamiento documentados.

## 1. Resumen ejecutivo

| Área | Estado | Observación |
|---|---|---|
| Rama de trabajo | En uso | `work/kalsit-consolidacion-2027` |
| Verificación del HEAD actual | No verificada | Los resultados CI históricos no validan los commits posteriores; no usar Actions por ahora |
| Permisos por sitio | Parcial | Backend presente; ciclo completo de UI por terminar |
| Protección web | Parcial | ThreatRuntime antiphishing conectado a navegación; ITP activo; bloqueo de anuncios/rastreadores aún no integrado |
| Traducción del navegador | Parcial | Adaptador y estructuras; motor y enrutamiento integrados pendientes |
| POC CT2RS | Separada | No mezclar ni sobrescribir con cambios remotos |
| Perfiles | Base presente | Migración de identidad/rutas pendiente |
| Descargas e historial | Requieren validación funcional | CI no sustituye pruebas manuales |
| Consolidación | En curso | Trabajo concentrado en `work/kalsit-consolidacion-2027`; respaldo preservado |

## 2. Rama activa y verificación CI

### Registro histórico — rama `fix/compilacion` (31-12-2026)

- Estos datos describen una fase anterior y no el estado vigente: `fix/compilacion` partía de `ui/pestanas-propias` y estaba 19 commits por delante en aquella comparación.
- ~~Mantener `fix/compilacion` como única rama de integración durante esta fase.~~ Decisión sustituida el 02-01-2027 por `work/kalsit-consolidacion-2027`.

### Última CI aprobada

- Ejecución: [GitHub Actions #477](https://github.com/Noble-6-B312/Kalsit-browser/actions/runs/52999430498)
- Commit: `4e0ddec165a472c39b3962cf9b6a3babb84e6cb6`
- Resultado: formato aprobado, compilación aprobada, 138/138 pruebas aprobadas y Clippy aprobado.
- Esta evidencia corresponde a ese commit; cambios posteriores requieren su propia verificación.
- CI no demuestra que el navegador se haya probado manualmente ni que todas las funciones estén conectadas.

### Pendientes de CI

- [x] Quitar del workflow el auto-commit de correcciones de `rustfmt`. El formato se aplica en cambios controlados; CI verifica sin reescribir el código.
- [x] Limitar permisos del workflow a `contents: read`.
- [ ] Investigar `rust-version = "1.85"` en `Cargo.toml`: las dependencias GTK usadas en CI requirieron un toolchain estable posterior. Determinar el MSRV mínimo real y actualizar la declaración solo con evidencia.
- [ ] Mantener formato, compilación, tests y Clippy como verificaciones automáticas.

## 2.1 Ajustes de CI y reproducibilidad — 31-12-2026

- Commit del workflow: `4abaedad9aadb6c9343c086a25fb97e7c5ba8657` elimina el autoformato y el auto-commit. CI ahora ejecuta `cargo fmt --all -- --check`, compilación, pruebas y Clippy sin reescribir archivos.
- Commit: `6ff63efe803ff92e816deec8fa35c3d981c5272c` reduce permisos del token a `contents: read`, omite ejecuciones por cambios exclusivamente documentales y configura cancelación de ejecuciones obsoletas de la misma rama.
- Ejecución: [CI #485](https://github.com/Noble-6-B312/Kalsit-browser/actions/runs/53006898311), concluida correctamente. Formato, compilación, pruebas y Clippy aprobados para `6ff63efe803ff92e816deec8fa35c3d981c5272c`.
- Se comprobó que `Cargo.lock` no está versionado en `fix/compilacion`. Para una aplicación ejecutable conviene mantenerlo en el repositorio y usar `cargo check --locked` / `cargo test --locked` en CI una vez generado y revisado localmente.
- `Cargo.toml` declara `rust-version = "1.85"`, pero una ejecución anterior con Rust 1.85 falló porque las dependencias GTK seleccionadas requerían una versión posterior. La CI ya usa Rust estable; no se cambia aún el MSRV hasta identificar y comprobar el mínimo real.
- [ ] Generar y revisar `Cargo.lock` en el árbol local del usuario; no inventar ni fabricar el archivo desde una revisión remota.
- [ ] Determinar el MSRV real y alinear `rust-version`.
- [ ] Tras añadir el lockfile, usar flags `--locked` en CI para impedir resolución silenciosa de dependencias.
- [ ] Evaluar `cargo-deny` (herramienta de desarrollo, no dependencia del navegador) para revisar avisos de seguridad, licencias, fuentes y dependencias duplicadas; hacerlo después de añadir `Cargo.lock` y fijar la política de licencias.

## 3. Auditoría funcional

### 3.1 Permisos por sitio — [~] incompletos

**Lo que existe**
- Módulos de permisos y almacenamiento.
- Validación de origen y estructuras para decisiones temporales/persistentes.
- Pruebas unitarias de componentes.

**Hallazgo**
- El diálogo actual permite o deniega la solicitud presente. El propio texto del diálogo advierte que todavía no se guarda una preferencia temporal ni permanente.
- `PermissionManager::set_temporary` existe, pero no se usa desde el flujo de UI revisado. `set_persistent` se utiliza en el panel para revocar una entrada a `Ask`, pero no se encontró un camino de concesión persistente desde el diálogo.
- La UI de ajustes puede mostrar y revocar entradas persistentes; al no haber flujo de concesión conectado, la lista puede estar vacía en el uso normal.
- El almacén de permisos sí implementa validación, escritura atómica, permisos de archivo restrictivos y rechazo de archivos corruptos/symlinks.
- El manejador usa el URI de la pestaña como contexto visible, pero WebKit no expone un origen del frame solicitante en la interfaz genérica `WebKitPermissionRequest`; la API de `UserMediaPermissionRequest` expone los indicadores de audio/vídeo, no un método de origen. Por ello, una solicitud podría proceder de un iframe de otro origen. No se debe guardar una decisión bajo el origen de la pestaña sin una forma fiable de atribuir el solicitante.

**Decisión de seguridad**
- Mantener el comportamiento actual de resolver solo la solicitud actual hasta confirmar una atribución fiable del origen.
- No conectar `set_temporary` ni `set_persistent` usando automáticamente `view.uri()`: eso podría conceder a un sitio principal un permiso solicitado por contenido incrustado de terceros.
- Diseñar la futura UI de permisos por tipo de capacidad y con origen verificable; si WebKit no lo proporciona, conservar el permiso de una sola solicitud o denegar el recuerdo persistente.

**Siguiente trabajo**
- [ ] Documentar ciclo de vida por tipo de permiso, origen y perfil.
- [ ] Diseñar una atribución de origen segura antes de ofrecer recordar permisos.
- [ ] Conectar decisiones temporales y persistentes solo cuando el origen del solicitante sea fiable.
- [ ] Probar revocación, expiración y limpieza al cerrar pestañas.
- [ ] Probar aislamiento entre perfiles normales e incógnito.


### 3.1.1 Revisión detallada del flujo WebKit — 31-12-2026

**Puntos confirmados en `src/main.rs` y los módulos de permisos**
- `attach_permission_policy` está conectado a cada `WebView` y recibe `connect_permission_request`.
- Los tipos de solicitud conocidos se muestran con etiquetas específicas. Los tipos desconocidos se deniegan por defecto.
- La respuesta del diálogo es de una sola solicitud. Además, se invalida si la pestaña inicia otra navegación antes de que el usuario responda.
- Al cerrar una pestaña se ejecuta `PermissionManager::clear_tab` y se detiene la captura multimedia de esa vista.
- El almacén persistente rechaza symlinks, archivos no regulares, documentos demasiado grandes, JSON inválido y esquemas/orígenes no válidos. La escritura usa archivo temporal y reemplazo atómico.
- La navegación privada crea un `PermissionManager::ephemeral` sin ruta de disco.
- La consulta de estado de permisos usa `query.security_origin()` y consulta el modelo por origen/capacidad; no usa el URI de la pestaña para responder esa consulta.
- Las notificaciones persistentes se configuran al inicializar cada proceso WebKit mediante `connect_initialize_notification_permissions`.

**Límite crítico que permanece**
- El diálogo genérico muestra `view.uri()` como «Pestaña», pero el propio mensaje advierte que WebKit no expone a `WebKitPermissionRequest` un origen fiable del frame solicitante.
- Por tanto, no se puede convertir esa etiqueta en una clave persistente o temporal. En páginas con iframes, la solicitud podría proceder de un tercero.
- No se encontró una llamada desde el diálogo a `set_temporary` ni a `set_persistent` para conceder permisos. El uso actual de `set_persistent` en Settings es para revocar (decisión `Ask`).
- La API de consulta de estado sí puede recibir un `security_origin` explícito, pero no resuelve por sí sola la atribución del evento genérico de solicitud.

**Decisión**
- Mantener el diálogo actual como aprobación/denegación puntual y no añadir «recordar» todavía.
- No cambiar la política de origen ni asociar solicitudes a `view.uri()`.
- Antes de implementar persistencia, investigar si cada clase concreta de solicitud expone un origen verificable o si WebKit ofrece un mecanismo de permisos por origen más específico. Si no existe, la persistencia debe quedar deshabilitada para ese tipo.
- Las notificaciones requieren tratamiento separado por su API de inicialización a nivel de `WebContext`/proceso.

**Pruebas pendientes**
- [ ] Permiso solicitado desde un iframe del mismo origen.
- [ ] Permiso solicitado desde un iframe de origen distinto.
- [ ] Navegación mientras el diálogo está abierto: la respuesta antigua debe denegarse.
- [ ] Cierre de pestaña con diálogo abierto y con captura activa.
- [ ] Incógnito: ninguna decisión debe sobrevivir al cierre de sesión.
- [ ] Notificaciones: allow/deny persistente aplicado antes de crear procesos WebKit.
- [ ] Archivo corrupto o inseguro: el navegador no debe sustituirlo por una política vacía.

### 3.2 Protección contra sitios peligrosos — [~] módulos presentes, integración pendiente

**Lo que existe**
- Módulos separados para listas, metadatos, almacenamiento, estado, actualización, worker y servicio.

**Hallazgo**
- La revisión de `main.rs` no encontró la clasificación de cada URI durante la navegación ni el arranque del servicio de protección.
- La presencia de esos módulos no demuestra que la navegación esté protegida.

**Siguiente trabajo**
- [ ] Definir un único punto de intercepción de navegación.
- [ ] Verificar actualización, antigüedad e integridad de listas.
- [ ] Definir política segura ante fallos, falsos positivos y listas no disponibles.
- [ ] Probar URLs permitidas, bloqueadas, desconocidas y fallos de red.
- [ ] No bloquear navegación hasta validar la clasificación y la política de fallos.

### 3.2.1 Auditoría de protección de navegación — 31-12-2026

**Estado confirmado en `fix/compilacion`**
- `threat_guard::classify_uri` clasifica solo HTTP/HTTPS, omite URLs malformadas o con credenciales y compara el hostname exacto normalizado.
- La coincidencia exacta evita falsos positivos por sufijos y subdominios compartidos. No hereda coincidencias a subdominios porque todavía no hay política PSL.
- `threat_service::start_threat_service_async` carga la caché y actualiza cuando corresponde en un hilo dedicado; ante fallo de red conserva la caché verificada previa. Es una operación de una sola ejecución: el llamador debe iniciarla y consumir su canal.
- `threat_state` valida checksum local, tamaño, metadatos y frescura. Una caché caducada o con desfase de reloj se conserva como dato, pero el llamador debe tratar su frescura explícitamente.
- `threat_update` limita HTTPS al catálogo/feed Primary, desactiva redirecciones y compresión, impone límites de tiempo/tamaño y valida el SHA-256 anunciado por el proveedor antes de instalar.
- `threat_store` instala snapshots verificados de forma atómica y conserva el snapshot anterior ante errores.
- `main.rs` declara los módulos, pero la revisión completa no encontró llamadas a `start_threat_service_async` ni a `classify_uri`. Por tanto, la lista y el clasificador no protegen actualmente la navegación real.
- La política actual intercepta `NavigationAction` y `NewWindowAction` en `attach_navigation_policy`, valida esquemas/credenciales y es el punto natural para integrar la decisión local sin crear un segundo interceptor.

**Riesgos y decisiones antes de activar**
- El SHA-256 se obtiene del catálogo del mismo proveedor mediante HTTPS; detecta corrupción/inconsistencia, pero no equivale a una firma independiente del proveedor. No llamarlo verificación criptográfica de autoría.
- No tratar ausencia de caché, error de lectura o caché caducada como «sitio seguro». La UI debe distinguir protección activa, lista caducada, lista no disponible y actualización.
- La decisión de bloqueo debe aplicarse tanto a navegación normal como a ventanas nuevas, y cubrir redirecciones mediante cada nueva decisión de navegación.
- No bloquear recursos/subrecursos en esta primera fase: el clasificador actual es para destinos de navegación, no un filtro de red completo.
- No añadir PSL ni otra dependencia hasta definir y probar una política de coincidencia. La coincidencia exacta es conservadora y puede no detectar subdominios de dominios listados.
- No realizar I/O ni red en el callback GTK. Iniciar el servicio fuera del callback y entregar el resultado al hilo GTK mediante el canal o mecanismo equivalente seguro.

**Diseño de integración recomendado (aún no implementado)**
1. Crear rutas privadas y estables de caché/estado dentro del directorio de datos del perfil normal; decidir expresamente si incógnito comparte la lista verificada de solo lectura o se mantiene sin servicio. No duplicar descargas por perfil.
2. Iniciar una sola instancia del servicio al arrancar la aplicación normal y consumir el resultado en el hilo GTK sin bloquearlo.
3. Mantener el snapshot verificado en estado compartido inmutable y compartirlo con cada `WebView`.
4. Extender el `connect_decide_policy` existente: si hay coincidencia exacta, ignorar la navegación y mostrar advertencia clara con hostname; si no hay lista o está caducada, aplicar la política explícita de disponibilidad, sin fingir que la comprobación fue positiva.
5. Añadir controles para continuar una vez o volver atrás solo después de definir el modelo de excepciones, su duración y almacenamiento. No crear una lista blanca persistente implícita.
6. Añadir pruebas unitarias de decisión/estado y pruebas manuales de navegación, nueva ventana, redirección, caché ausente/caducada y fallo de actualización.

**No realizado en esta tanda**
- No se modificó código funcional, no se activó el bloqueo y no se afirmó protección en tiempo real.
- No se añadieron crates ni se ejecutó compilación local. CI #485 continúa siendo la última verificación exitosa conocida del código funcional.


### 3.2.2 Preparación de integración y revisión de duplicación — 31-12-2026

**Ciclo de vida confirmado**
- La aplicación construye el perfil persistente dentro de `app.connect_activate`, después de evitar crear una segunda ventana si ya existe `BrowserController`.
- `profile::threat_cache_paths()` prepara un directorio privado `rhovian-browser/threats` con rutas `primary.json` y `state.json`; el estado versión 2 puede apuntar a un snapshot inmutable `primary-<sha256>.json` dentro del mismo directorio.
- Las pestañas normales y las pestañas relacionadas comparten la sesión/contexto de la ventana. Incógnito crea una sesión efímera y un `PermissionManager` efímero; la protección de amenazas no debe crear una descarga por pestaña ni por perfil.
- `append_tab` es el punto común de creación de WebViews normales y relacionadas. El interceptor actual está conectado allí; no hace falta añadir otro interceptor.
- `BrowserController` controla la ventana y su ciclo de vida. El servicio debe iniciarse una vez por activación de ventana principal y el estado compartido debe vivir al menos tanto como las WebViews.

**Duplicación detectada para resolver antes de implementar**
- `threat_service::start_threat_service_async` ya implementa carga de caché + política de actualización + resultado único.
- `threat_worker::load_cache_async` y `threat_worker::refresh_async` exponen caminos alternativos de carga/actualización que no aparecen conectados al UI; `threat_service` ya reutiliza `threat_worker::refresh_versioned_snapshot` internamente.
- Decisión provisional: usar `threat_service` como orquestador único y mantener en `threat_worker` solo las primitivas internas de I/O/versionado necesarias. No borrar todavía las APIs alternativas: confirmar todas sus referencias en una revisión completa y añadir tests antes de retirar código.

**Diseño de integración refinado**
- Crear un único estado de protección compartido por ventana, con estado explícito `Loading`, `ReadyFresh`, `ReadyStale`, `Unavailable` y `UpdateFailed`; el snapshot utilizable se conserva separado del estado de actualización.
- Arrancar `start_threat_service_async` una sola vez tras preparar las rutas del perfil persistente. No arrancar en `append_tab`, en callbacks de navegación ni para cada pestaña.
- Sondear el `Receiver` desde el main loop GTK con un timeout breve/no bloqueante y detener el sondeo cuando llegue el resultado; no bloquear esperando `recv()` en el hilo GTK.
- Pasar una referencia compartida al estado de protección al contexto de creación de pestañas (o agruparlo en el contexto de ventana) para que todas las WebViews usen el mismo snapshot.
- Incógnito: reutilizar solo el snapshot verificado ya cargado en memoria, si la política y el aislamiento de privacidad lo permiten; nunca iniciar una descarga separada ni persistir decisiones/excepciones desde una sesión privada. Si no se puede garantizar esa separación, dejar la protección explícitamente no disponible en incógnito hasta definirlo.
- Para una coincidencia, interceptar tanto navegación como nueva ventana, ignorar la decisión y presentar una página/diálogo de advertencia que no exponga query strings ni credenciales. No añadir bypass persistente en esta fase.
- Antes de declarar «protección activa», mostrar claramente si el snapshot está fresco, caducado o ausente. Un fallo de actualización conserva el último snapshot verificado; no lo convierte en fresco.

**Próxima tanda de implementación**
1. Añadir el estado de runtime de protección y sus pruebas unitarias, sin tocar todavía el comportamiento de navegación.
2. Integrar el arranque único del servicio y el sondeo no bloqueante en la activación de la ventana.
3. Compartir el estado con `append_tab` y sus llamadas de creación relacionadas.
4. Conectar la clasificación al interceptor existente y añadir pruebas de regresión de navegación y nueva ventana.
5. Ejecutar CI completo; revisar diff y errores antes de continuar.

**Límites de esta revisión**
- Revisión estática de GitHub; no se compiló localmente ni se ejecutó la aplicación.
- No se modificó código funcional ni se añadieron dependencias.
- Las referencias globales de `load_cache_async` y `refresh_async` deben confirmarse en el árbol completo antes de retirar o consolidar esas funciones.

### 3.3 Traducción del navegador — [~] integración incompleta

**Lo que existe**
- `translation.rs` y `translation_page.rs` contienen estructuras de trabajo y adaptación de contenido.
- Existe trabajo de enrutamiento por pestaña en otra línea de desarrollo.

**Hallazgo**
- La revisión de `main.rs` en `fix/compilacion` no encontró integrada la ruta completa del worker/motor ni el enrutador por pestaña.
- `translation_router.rs` existe en otra línea de desarrollo, pero no está conectado al `main.rs` revisado.

**Siguiente trabajo**
- [ ] Auditar el enrutador y sus diferencias antes de recuperarlo.
- [ ] Completar ciclo de vida por pestaña, navegación y generación de documento.
- [ ] Probar selección de texto, página visible y contenido dinámico.
- [ ] Conectar el motor local solo cuando la POC supere sus pruebas de calidad, rendimiento y empaquetado.
- [ ] No añadir CTranslate2 al `Cargo.toml` principal antes de esa decisión.

**Límite:** la POC local `experiments/translation-ct2rs` permanece separada. No reemplazarla ni sincronizarla automáticamente desde GitHub.

### 3.4 Perfiles — [~] base existente; migración pendiente

- Hay separación entre almacenamiento persistente y sesiones privadas, directorios XDG y configuración de WebKit.
- Identificadores y rutas históricas aún incluyen `rhovian-browser` / `dev.rhovian.Browser`.
- [ ] Diseñar migración antes de cambiar nombre, App ID o rutas.
- [ ] Asegurar conservación de marcadores, historial, descargas, cookies, configuración y perfiles.

### 3.5 Descargas e historial — [~] requieren validación funcional

- Los módulos contienen lógica propia y pruebas automatizadas.
- [ ] Probar descarga normal, cancelación, nombre duplicado, destino no disponible, errores, persistencia y apertura del archivo.
- [ ] Probar registro de historial, navegación privada, borrado y persistencia.
- [ ] Registrar resultados manuales por separado de CI.

## 4. Inventario de ramas y recuperación

### Política

- No borrar, renombrar ni fusionar ramas durante la consolidación inicial.
- Recuperar cambios útiles mediante commits pequeños y revisables.
- No fusionar ramas completas solo para recuperar uno o dos archivos.
- No sincronizar el árbol local del usuario desde GitHub ni sobrescribir la POC local.
- Mantener `main` estable y fuera de los cambios hasta autorización expresa.

### Ramas identificadas

| Rama | Uso / estado |
|---|---|
| `main` | Principal; no modificar durante esta fase |
| `fix/compilacion` | Integración activa recomendada |
| `ui/pestanas-propias` | Base directa de la rama activa |
| `ui/kalsit-browser-chrome` | Trabajo histórico de UI |
| `ui/new-tab-experience` | Trabajo histórico de nueva pestaña |
| `ui/adw-tab-view` | Trabajo histórico de pestañas |
| `ui/tab-strip-separation` | Conserva cambios exclusivos que deben revisarse |
| `poc/conversion-marian` | Experimento de conversión; mantener aislado |

### Cambios exclusivos detectados

**`ui/tab-strip-separation`**
- Comparada con `fix/compilacion`, contiene 11 commits exclusivos y 636 commits que la separan de la historia de integración.
- El diff exclusivo visible incluye `src/tab_strip.rs` (107 líneas añadidas) y cambios en `src/main.rs` (52 adiciones, 28 eliminaciones).
- [x] Revisar el diff completo contra la base común `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`.
- [x] Comparar la implementación independiente con la arquitectura actual.
- [x] Decidir no recuperar el componente ni los cambios de integración de esa rama.
- No fusionar la rama completa.

**Resultado de la revisión (31-12-2026)**
- La rama antigua implementa `TabStrip` sobre `gtk::Notebook`, oculta las pestañas nativas y añade una barra visual propia.
- La rama activa ya utiliza `adw::TabView` como fuente de verdad y tiene una barra visual propia integrada en el chrome de Kalsit.
- La implementación actual de `refresh_custom_tab_strip` ya cubre favicon, selección, cierre con clic central, reordenamiento por arrastre, desplazamiento hasta la pestaña activa y modo compacto para muchas pestañas.
- El componente antiguo usa un mapa separado y depende de `gtk::Notebook`; portarlo completo duplicaría responsabilidades y exigiría adaptar su ciclo de vida a `adw::TabView`.
- La rama antigua tampoco aporta una dependencia externa nueva que justifique su recuperación.
- **Decisión:** conservar `fix/compilacion` sin cambios funcionales. Si se refactoriza la barra actual, hacerlo directamente desde la implementación activa y extraerla a un módulo propio sin cambiar `AdwTabView` como fuente de verdad.
- No se modificó ni eliminó `ui/tab-strip-separation`.

**Diferencias de `main` respecto a `fix/compilacion`**
- La comparación previa indicó que `main` contiene cuatro commits no presentes en `fix/compilacion`; la relación global de historias está divergida.
- Entre los cambios identificados hay recursos de marca y `src/translation_router.rs`.
- [ ] Revisar cada commit y recuperar selectivamente lo que siga siendo necesario.
- No fusionar `main`.

**`poc/conversion-marian`**
- La diferencia exclusiva detectada incluye `experiments/translation-ct2rs/README.md` y `convert_checkpoint.py`.
- [ ] Comparar contra el árbol local de la POC antes de cualquier recuperación.
- No copiar archivos remotos encima del trabajo local.

## 4.1 Revisión de cambios exclusivos de `main`

**Comparación registrada**
- Base de comparación: `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`.
- La comparación remota indicó cuatro commits exclusivos de `main` frente a `fix/compilacion`; la historia general sigue divergida.
- No se hizo merge ni se copiaron archivos.

**Enrutador de traducción**
- Commit revisado: [`7ba42e2`](https://github.com/Noble-6-B312/Kalsit-browser/commit/7ba42e2093605973ef84d41e8b806bd07e620263).
- Añade `src/translation_router.rs`: asignación de lotes a pestaña/generación, cancelación de trabajo obsoleto, límite global de 16 lotes y tres pruebas unitarias.
- La implementación parece una pieza útil para el diseño de traducción compartida, pero no está conectada a `main.rs`, no hay llamadas a `reserve`/`route` ni integración del worker en la rama activa.
- **Decisión:** no copiar un módulo aislado que no presta servicio todavía. Recuperarlo cuando se implemente el flujo real del worker por pestaña; adaptar y probar en conjunto con `translation.rs` y el ciclo de vida de las páginas.

**Recursos gráficos**
- Se revisaron los SVG sociales Discord, GitHub, Steam y YouTube. Son archivos sueltos; no se encontraron referencias a esos nombres en el `main.rs` antiguo ni en el código activo revisado.
- El SVG del dragón también existe en la rama activa, aunque su blob difiere del que está en `main`; no reemplazar la identidad visual activa sin comparación visual y aprobación.
- Los archivos `1798245470604.jpg` y `kalsit-fondo.png` son recursos binarios. La consulta de texto no permite verificar su contenido visual ni su uso.
- **Decisión:** no importar recursos sin referencia funcional o validación visual. Si se decide usarlos en «Acerca de Kalsit» o fondos, revisar licencia, procedencia, dimensiones y propósito primero.

**Dependencias**
- Ninguno de estos cambios justifica añadir una dependencia nueva. El router usa la biblioteca estándar de Rust y tipos ya existentes.

**Resultado**
- No hay un cambio funcional listo para recuperar de forma aislada. Se conserva `main` intacta y se difiere el router hasta integrar el motor de traducción.

## 5. Organización objetivo

- Un documento general: `docs/KALSIT-PLAN.md`.
- Un documento de seguimiento: `docs/KALSIT-PLAN-2.md` (este archivo).
- Una rama activa de integración: `fix/compilacion`.
- Una rama estable: `main`.
- Las ramas antiguas se conservan como referencias hasta comprobar que sus cambios útiles fueron recuperados.
- La POC de traducción continúa separada por su ciclo experimental.

## 6. Orden de consolidación

1. [ ] Auditar los cambios exclusivos de `ui/tab-strip-separation` y recuperar selectivamente `src/tab_strip.rs` y su integración.
2. [ ] Comparar los cuatro commits que faltan respecto a `main`; revisar recursos de marca y enrutador de traducción sin fusionar `main`.
3. [ ] Corregir el workflow para que CI verifique y no auto-commitee formato.
4. [ ] Alinear el MSRV declarado con el toolchain mínimo comprobado.
5. [ ] Completar el ciclo de permisos por sitio.
6. [ ] Integrar protección de navegación con política segura ante fallos.
7. [ ] Integrar traducción por pestaña y después evaluar el motor CT2RS sin mezclar la POC.
8. [ ] Probar manualmente descargas, historial, perfiles e incógnito.
9. [ ] Revisar el estado de todas las ramas y proponer limpieza solo cuando no se pierdan cambios.
10. [ ] Solo con autorización explícita, preparar una propuesta de consolidación hacia `main`.

## 7. Registro de tandas

### 31-12-2026 — Revisión de cambios exclusivos de main

- Se comparó `main` con `fix/compilacion` y se inspeccionaron los cambios exclusivos visibles.
- Se evaluó el router de traducción; tiene pruebas aisladas, pero no está conectado al worker ni al navegador.
- Los SVG sociales no tienen referencias detectadas; los fondos binarios no pudieron validarse visualmente mediante la revisión de texto.
- Decisión: no copiar código ni recursos huérfanos. Mantener `main` intacta y posponer el router hasta integrar el motor de traducción.

### 31-12-2026 — Revisión de ui/tab-strip-separation

- Se comparó la rama con su base común y se inspeccionaron `src/tab_strip.rs` y `src/main.rs`.
- La implementación antigua se basa en `gtk::Notebook`, mientras que la rama activa ya tiene `adw::TabView` y una barra propia con más capacidades.
- Decisión: no portar ni fusionar esos cambios; mantener la rama intacta como referencia histórica.
- No se añadieron dependencias. La solución actual usa GTK/libadwaita ya presentes.

### 31-12-2026 — Auditoría inicial y separación documental

- Se revisó estáticamente la integración de permisos, protección web, traducción, perfiles, descargas e historial en `fix/compilacion`.
- Se comprobó la relación de `fix/compilacion` con `ui/pestanas-propias`: 19 commits por delante, 0 por detrás.
- Se consultó CI #477: formato, compilación, 138 pruebas y Clippy aprobados.
- Se identificaron cambios exclusivos en `ui/tab-strip-separation`, commits de `main` ausentes de la rama activa y trabajo independiente en `poc/conversion-marian`.
- Estado: auditoría estática y revisión remota. No se ejecutó el navegador, no se hicieron pruebas manuales, no se compiló en el equipo del usuario y no se modificó código funcional.
- Siguiente paso: revisar y recuperar selectivamente el trabajo de `ui/tab-strip-separation`.

### Historial de commits de esta tanda

- Auditoría incorporada temporalmente al Plan 1 y luego separada en este documento.
- El Plan 1 conserva únicamente un enlace a este Plan 2.
- Los commits de esta reorganización documental se encuentran en la historia de `fix/compilacion`; no implican cambios de código funcional.

### 31-12-2026 — Auditoría detallada de permisos y CI

- Revisados `src/main.rs`, `src/permissions.rs` y `src/permission_store.rs` en `fix/compilacion`.
- Confirmado: solicitudes conocidas muestran diálogo, desconocidas se deniegan, la navegación invalida respuestas pendientes y el cierre de pestaña limpia decisiones temporales y detiene captura.
- Confirmado: incógnito usa almacenamiento efímero; persistencia valida el archivo y realiza escritura atómica; notificaciones se aplican al inicializar procesos WebKit.
- Riesgo pendiente: no hay origen verificable del frame en el evento genérico de solicitud. No conectar decisiones recordadas con el URI de la pestaña.
- No se modificó código funcional. La tanda fue auditoría estática.
- CI #485 terminó con éxito: formato, compilación, tests y Clippy aprobados en el commit `6ff63efe803ff92e816deec8fa35c3d981c5272c`.
- Próximo paso: investigar las APIs específicas de WebKit para atribución de origen y completar pruebas de ciclo de vida; después, pasar a la integración de protección contra sitios peligrosos.

### 31-12-2026 — Auditoría de protección de navegación

- Revisados `threat_guard.rs`, `threat_list.rs`, `threat_metadata.rs`, `threat_store.rs`, `threat_state.rs`, `threat_update.rs`, `threat_worker.rs`, `threat_service.rs` y `attach_navigation_policy` de `main.rs`.
- Confirmado: los módulos de lista, integridad, actualización, caché y clasificación existen; no se encontró integración de `start_threat_service_async` ni `classify_uri` en el navegador.
- Decisión: reutilizar el interceptor de navegación actual; no añadir otro callback paralelo ni dependencias todavía.
- Se documentó el límite de SHA-256 servido por el mismo proveedor HTTPS: no es firma independiente. También se registró política de caché caducada/no disponible y la necesidad de no bloquear el hilo GTK.
- No se modificó código funcional. Auditoría estática únicamente.
- Siguiente paso: definir e implementar estado de protección y arranque único del servicio; después conectar la clasificación al interceptor existente y ejecutar CI.

### 31-12-2026 — Preparación del runtime de protección

- Revisados el ciclo de activación de la ventana, `BrowserController`, `append_tab`, `profile::threat_cache_paths`, `threat_service` y `threat_worker`.
- Confirmado: existe ruta privada única para caché y estado; las pestañas normales/relacionadas comparten contexto y el servicio debe ser por ventana, no por pestaña.
- Detectadas APIs alternativas de carga/actualización en `threat_worker`; se propone `threat_service` como único orquestador y mantener primitivas internas hasta verificar referencias completas.
- Se especificó estado runtime fresco/caducado/no disponible, sondeo no bloqueante del canal y política explícita para incógnito.
- No se modificó código funcional. Próxima tanda: implementar estado runtime y pruebas unitarias antes de conectar el interceptor.

### 31-12-2026 — Primer estado runtime de protección

- Creado `src/threat_runtime.rs` como capa de estado en memoria, sin GTK, filesystem ni red.
- El runtime distingue `Loading`, `ActiveFresh`, `ActiveStale`, `Unavailable` y `UpdateFailed` (conservando la frescura de la caché anterior).
- El snapshot verificado se conserva mediante `Arc<CachedThreatList>` para compartirlo entre pestañas sin copiar la lista ni iniciar trabajadores duplicados.
- `classify()` devuelve `None` si no hay caché verificada; no convierte la ausencia de datos en `NoMatch` ni en una afirmación de seguridad.
- Añadidas siete pruebas unitarias para estado inicial, caché fresca/caducada, fallo de actualización con caché, ausencia de caché, snapshot compartido y re-verificación fallida.
- Registrado el módulo en `main.rs`, pero aún no está conectado a la activación de ventana ni al interceptor de navegación.
- No se ejecutó compilación ni tests: los cambios son remotos en GitHub. Requieren verificación CI antes de conectar el runtime.

### 31-12-2026 — Corrección de formato del runtime

- La primera ejecución CI #488 falló únicamente en `cargo fmt --all -- --check`; compilación, tests y Clippy quedaron omitidos por la secuencia del workflow.
- El diff indicó dos ajustes de formato en `src/threat_runtime.rs` (variante `Unavailable` y estructura del `match`).
- Corregidos ambos ajustes en el commit `380e178e33d489104fc46b53bb8ef161e054e964`; CI #489 quedó en cola al registrar esta nota.
- No hay evidencia todavía de compilación ni de ejecución de las siete pruebas. No conectar el runtime a navegación hasta obtener CI completo satisfactorio.


### 31-12-2026 — Integración inicial del runtime de amenazas

- CI #489 aprobó formato, compilación, tests y Clippy para el runtime aislado (`380e178e33d489104fc46b53bb8ef161e054e964`).
- Se inició la integración desde `main.rs`: el servicio se arranca una sola vez por activación de la aplicación y su resultado se recoge mediante sondeo GLib no bloqueante cada 250 ms. Los errores de preparación/ruta o arranque dejan el runtime en estado no disponible; no se interpretan como lista limpia.
- El mismo `Rc<RefCell<ThreatRuntime>>` se comparte entre pestañas, ventanas secundarias y pestañas privadas. El feed se descarga una sola vez y la lista verificada queda en memoria; no se añade persistencia de actividad privada.
- El interceptor existente `attach_navigation_policy` consulta la lista para navegaciones HTTP(S). Si hay coincidencia exacta de hostname, mantiene la decisión de WebKit pendiente y presenta una advertencia con las opciones «Volver» y «Continuar una vez». No se añade excepción persistente ni se inspeccionan subrecursos.
- Commits de esta tanda: `bd24a20` (arranque del servicio), `82b1b8c` / `ea6bdf1` (propagación y compartición del runtime), `05e1fc2` (aviso de coincidencias) y `4fea9aa` (ajuste de firma).
- CI #494 (`https://github.com/Noble-6-B312/Kalsit-browser/actions/runs/53009791586`) falló únicamente en `cargo fmt --check`; compilación, tests y Clippy quedaron omitidos. Se corrigió el formato de imports y del helper de sondeo en `0c6c28534ffd56db4244b81a9ec9c3cd8e964bd7`. La integración aún no se considera validada: falta una ejecución CI sobre ese commit.
- CI #495 confirmó que el formato estaba correcto y encontró un único error de ownership: el `Rc<RefCell<ThreatRuntime>>` se movía a la closure de nueva ventana. Se corrigió clonando el `Rc` antes de crear la closure (`80da764bab4fce2f433a4c4cf0dc38ba0990c39c`). También se corrigieron los saltos de línea literales de la advertencia (`44438cdc8a680613983935438333cfab7265dd9f`). CI #497 valida ambos cambios.
- Pendientes antes de dar por cerrada esta fase: verificar compilación y Clippy; exponer claramente el estado Loading/Active/Stale/Unavailable en la interfaz para no sugerir protección activa cuando falta caché; añadir pruebas de integración/manuales para navegación normal, ventanas nuevas, redirects, caché ausente/caducada y decisión de continuar una vez. No declarar protección completa ni activar subrecursos.


### 3.2.3 Centro de protección por sitio — diseño acordado, implementación pendiente

**Decisión de producto (31-12-2026)**
- El escudo de Kalsit será un centro de controles de protección por sitio, no solo un indicador del estado de la lista de amenazas.
- Ubicación: en la barra de navegación, inmediatamente a la derecha del campo de búsqueda/dirección y justo a la izquierda del botón del menú principal. No se coloca en la barra superior junto a los controles de ventana.
- El botón permanece visible en ventanas normales y privadas. Su panel contextual muestra el sitio actual, el estado general y los controles disponibles.
- Las opciones serán independientes y cada una tendrá estado real: activada, desactivada o no disponible/pendiente. No se presentarán controles funcionales hasta que exista un motor conectado.

**Catálogo inicial previsto**
- Sitios peligrosos: usa el runtime y la lista verificada ya integrados en navegación. El panel debe distinguir lista fresca, caducada, no disponible y error de actualización.
- Rastreadores y anuncios: módulos separados, desactivados/pendientes hasta auditar listas, licencias, actualización, falsos positivos y filtrado WebKit compatible.
- Cookies de terceros: pendiente de definir política compatible con WebKit y controles de almacenamiento por sitio.
- Protección contra huella digital: pendiente de investigación; no prometer resistencia ni alterar APIs sin medir compatibilidad.
- Scripts: no incluir un interruptor genérico hasta diseñar controles granulares y una recuperación clara de páginas rotas.
- HTTPS: estudiar como política de navegación/conexión separada; no confundirlo con filtrado de contenido.

**Modelo de preferencias**
- Preferencias globales como valor predeterminado y overrides explícitos por origen/sitio.
- El perfil normal podrá persistir los overrides localmente.
- Incógnito usará overrides efímeros y nunca escribirá preferencias privadas en el perfil normal.
- El panel compartirá la interfaz, pero cada protección conservará su propio módulo, política, pruebas y estado de disponibilidad.
- No permitir que un error de actualización o una lista ausente se muestre como protección activa.

**Estructura visual**
- Encabezado con dominio/origen del sitio y estado general.
- Sección «Protecciones» con filas independientes, descripción breve y control activable/desactivable cuando esté implementado.
- Para controles pendientes, mostrar disponibilidad y motivo; no simular interruptores.
- Resumen de la protección contra sitios peligrosos: estado de runtime y fecha de actualización solo si la metadata disponible la permite mostrar.
- Las excepciones por sitio deben limitarse al origen exacto y mostrar claramente su alcance. No usar coincidencias por sufijo ni heredar automáticamente a subdominios.

**Implementación por fases**
1. Resolver el aviso Clippy de la integración actual y dejar CI completamente verde.
2. Añadir el botón y panel contextual conectados al runtime real de sitios peligrosos.
3. Definir y probar el almacén de preferencias globales/por sitio y el aislamiento normal/incógnito antes de habilitar overrides persistentes.
4. Auditar e integrar filtros de rastreadores/anuncios como motores independientes.
5. Evaluar cookies, huella digital, scripts y HTTPS por separado, sin agregar dependencias ni permisos amplios sin justificación.

**Límites**
- Esta entrada registra diseño y alcance; todavía no se ha añadido el botón, el panel ni los toggles.
- No se han implementado bloqueo de anuncios/rastreadores, control de cookies, mitigación de huella digital ni bloqueo de scripts.
- La preferencia de usuario es que el escudo siga fijo junto a la barra de búsqueda y antes del menú principal; se descarta situarlo junto a los controles de ventana.

### 31-12-2026 — Resultado de CI #497 y siguiente corrección

- CI #497 para commit `44438cdc8a680613983935438333cfab7265dd9f`: formato, compilación y pruebas aprobados (145 pruebas en total entre los conjuntos reportados); Clippy falló.
- Diagnóstico exacto: `clippy::too_many_arguments` en `open_secondary_window` de `src/main.rs:714` (8 argumentos frente al máximo predeterminado de 7). No es un error de compilación ni un fallo de tests.
- No se añadirá un `allow` genérico sin necesidad: revisar agrupación del estado compartido de ventana y reducir argumentos con una estructura/contexto si el cambio es pequeño y seguro.
- La CI #497 no se considera verde. No se ha ejecutado el navegador ni se ha validado manualmente el diálogo de advertencia.


### 31-12-2026 — Primer panel del centro de protección

- CI #497 corregida para `2ce65880d175244802072ca6e46ec8c3c318e01a`: workflow completo aprobado; formato, compilación, pruebas y Clippy en verde.
- Commit `b9f7a1c1e51b669fc7fce79808e348b46f031310` añade el primer panel contextual de protección por sitio en `src/main.rs`.
- Ubicación confirmada: botón escudo al extremo derecho de la barra, después del indicador de descargas (normalmente oculto) e inmediatamente antes del menú principal. No se modifica la barra superior ni los controles de ventana.
- Al abrir el panel, el dominio se obtiene de la pestaña activa sin mostrar ruta, query ni credenciales. El estado y la fecha de lista proceden de `ThreatRuntime` y su caché verificada.
- El panel distingue carga, caché fresca, caché desactualizada, falta de lista y error de actualización con caché fresca/desactualizada.
- Se muestran rastreadores, anuncios, cookies de terceros, huella digital, scripts y política HTTPS como pendientes explícitos; no se presentan interruptores falsos ni se afirma que esos motores ya existan.
- **Alcance aún incompleto:** el escudo/panel es la primera fase visual y de lectura. Todavía no hay toggles operativos, preferencias globales/por sitio, persistencia de excepciones, ni controles efímeros de incógnito. La protección contra sitios peligrosos sigue siendo la política de navegación ya integrada y no tiene un switch de desactivación desde el panel.
- CI del nuevo commit `b9f7a1c` lanzada como run `53014016881`; se encontraba en cola al registrar esta nota. Código todavía no verificado por esa ejecución.


- Seguimiento CI del panel: la primera ejecución `53014016881` falló únicamente en `cargo fmt --all -- --check`; no llegó a compilación, pruebas ni Clippy. El log identificó diferencias de formato en el nuevo helper `refresh_threat_panel`, no un error de compilación.
- Se aplicó el formato exacto indicado por rustfmt en commit `e942fe819b43200cf5ed48ecb87cac1e8ca87b69`. La validación completa del panel queda pendiente de la siguiente CI; no declarar el cambio validado hasta que finalicen compilación, tests y Clippy.


### Diseño técnico previo — preferencias del centro de protección (31-12-2026)

- Auditoría de reutilización: `src/permissions.rs` ya contiene `OriginKey`, que normaliza orígenes HTTP(S), IDN y puertos predeterminados, rechaza credenciales y conserva separados esquema/puerto/subdominio. Su parser canónico y pruebas de no-herencia son una referencia sólida para la identidad por sitio.
- `src/permission_store.rs` aporta patrones de persistencia que conviene seguir (esquema versionado, rechazo de campos desconocidos/corrupción/symlinks, límites de tamaño, escritura atómica y permisos privados). No se debe reutilizar `PermissionManager` como almacén de protecciones: permisos web y protecciones de navegación son dominios distintos.
- Diseño propuesto: módulo puro independiente `site_protection` con catálogo tipado de protecciones, valores globales y overrides por `OriginKey`; almacén separado `site_protection_store`; sin GTK, WebKit, red ni filesystem en el modelo de política.
- Precedencia prevista: valor predeterminado global → override del origen exacto → estado de capacidad del motor. Si el motor no está implementado, el control se presenta como no disponible y ninguna preferencia debe fingir que produce protección.
- Incógnito: instancia efímera del modelo/overlay en memoria, no carga ni escribe el almacén persistente; al cerrar la sesión privada desaparecen sus cambios. No reutilizar el ID de pestaña como identidad de origen ni permitir herencia a subdominios.
- Antes de implementar: decidir catálogo/IDs estables y versión del esquema; definir migración/rechazo de versiones futuras; añadir pruebas para normalización IDN, puertos, HTTP frente a HTTPS, subdominios, origen inválido, precedencia global/sitio, corrupción, escritura fallida y aislamiento privado.
- Esta nota es diseño/auditoría; no introduce aún código ni controles operativos. La CI del panel sigue siendo el bloqueo previo.


### Primera implementación — modelo y almacén de preferencias del centro de protección (31-12-2026)

- CI del panel: ejecución `53014268225` completada con éxito en Debian; formato, compilación, pruebas y Clippy aprobados.
- Se incorporan `site_protection` y `site_protection_store`, independientes de `permissions` y `permission_store`.
- Catálogo tipado: sitios peligrosos, rastreadores, anuncios, cookies de terceros, huella digital, scripts y actualización HTTPS.
- Precedencia: override del origen exacto → valor global → valor predeterminado de preferencia. Los valores son intención guardada, no prueba de que exista un motor activo.
- Los orígenes se validan con `OriginKey`; no hay herencia a subdominios. Se rechazan esquemas no HTTP(S), credenciales y serializaciones no canónicas.
- El almacén es JSON versionado, límite 256 KiB, rechazo de symlinks/archivos no regulares/corrupción/campos desconocidos, escritura temporal atómica y permisos Unix 0600. Incógnito usa `SiteProtectionStore::ephemeral()` sin ruta ni escritura en disco.
- Ruta persistente separada: `~/.local/share/rhovian-browser/site-protection/preferences.json` (XDG real a través de GLib).
- Esta tanda implementa modelo y persistencia; no conecta aún los toggles del panel ni afirma que rastreadores/anuncios/huella/scripts/HTTPS estén protegidos. Integración con motores y UI queda pendiente tras CI.


### Corrección de formato del almacén de preferencias — 31-12-2026

- CI #53015240625 falló únicamente en `cargo fmt --all -- --check`; compilación, pruebas y Clippy se omitieron.
- El log señaló formato en los dos módulos nuevos y orden de módulos en `main.rs`/`lib.rs`, además de una línea larga en `profile.rs`. No hubo diagnóstico de compilación porque ese paso no se ejecutó.
- Se aplicó el formato indicado por rustfmt y se mantuvo el alcance funcional sin cambios. La siguiente CI debe validar formato, compilación, tests y Clippy antes de integrar el almacén al panel.


### Validación del almacén de preferencias y auditoría de integración — 31-12-2026

- La CI #508, sobre `14f013cd81970d5f30301a33fa89f2489df5addc`, aprobó formato, compilación y las 157 pruebas; Clippy falló por `clippy::items_after_test_module` en `src/profile.rs`: la función `site_protection_store_path()` estaba después del módulo de pruebas.
- Commit correctivo `94a075c904d1d23ed255d7cbf6a2c02a9cb2e787`: mueve la función antes de `#[cfg(test)] mod tests` sin cambiar su lógica.
- CI #509: [ejecución completa aprobada](https://github.com/Noble-6-B312/Kalsit-browser/actions/runs/53065441646). Formato, compilación, pruebas y Clippy pasaron. Es la evidencia vigente para el commit `94a075c`.
- Auditoría estática posterior: `site_protection` y `site_protection_store` están declarados en `src/lib.rs`; la ruta XDG `profile::site_protection_store_path()` está implementada. Sin embargo, no se encontró uso de `SiteProtectionStore::open`, `SiteProtectionStore::ephemeral` ni de sus setters desde `src/main.rs`. Por tanto, el almacén está probado como módulo independiente, pero todavía no participa en el ciclo de vida real del navegador.
- El panel actual sigue siendo de lectura: muestra el estado de `ThreatRuntime` y etiqueta las demás protecciones como pendientes. No se deben añadir interruptores hasta conectar de forma segura el almacén global/por origen y definir el estado real de capacidad de cada motor.
- **Siguiente fase recomendada:** integrar el almacén con el ciclo de vida de la aplicación y de las ventanas, con una instancia persistente para navegación normal y una instancia `ephemeral()` separada para incógnito. La UI debe mostrar preferencias efectivas diferenciadas de capacidad del motor; nunca presentar una preferencia activada como protección operativa si el motor no existe.
- Antes de conectar controles, añadir pruebas para aislamiento normal/incógnito, persistencia tras reinicio, overrides exactos de origen, cambios de pestaña/origen y errores de guardado. Evitar I/O de disco en callbacks GTK; persistir desde operaciones controladas y manejar errores visibles.
- No se modificó `main`, no se hizo merge/PR y no se alteró el árbol local del usuario.


### 01-01-2027 — Pruebas adicionales de aislamiento del almacén de protección

- Se revisó el ciclo de vida actual en `main.rs`: las ventanas secundarias normales reciben recursos compartidos del perfil; la navegación privada crea una sesión efímera por pestaña y las ventanas emergentes relacionadas reutilizan la sesión de su vista de origen.
- El almacén de preferencias todavía no se propaga por esos contextos. No se conectó a la UI ni se añadieron toggles.
- Se añadieron dos pruebas en `site_protection_store.rs`: aislamiento entre almacén persistente y efímero (incluida reapertura desde disco), y garantía de que un fallo de escritura no publica el estado candidato en memoria.
- Commit: `2133d7bb49b315d885e3ee2902daaaa5e13e0784`.
- La consulta inmediata de ejecuciones CI no devolvió una ejecución asociada al evento push. Por tanto, estas pruebas nuevas aún no se consideran ejecutadas ni validadas por CI.
- Siguiente paso: integrar una instancia persistente compartida en el controlador normal y una instancia efímera por contexto privado, propagándolas a pestañas y ventanas emergentes relacionadas. Después conectar únicamente la lectura de preferencias al panel; la disponibilidad del motor seguirá siendo un estado separado.
- No se modificó `main`, no se hizo merge/PR y no se tocó el árbol local del usuario.


### 01-01-2027 — Auditoría inicial para reducir ramas

- Ramas remotas encontradas: `main`, `fix/compilacion`, `poc/conversion-marian`, `ui/adw-tab-view`, `ui/kalsit-browser-chrome`, `ui/new-tab-experience`, `ui/pestanas-propias` y `ui/tab-strip-separation`.
- `ui/adw-tab-view`, `ui/kalsit-browser-chrome`, `ui/new-tab-experience` y `ui/pestanas-propias` son ancestros de `fix/compilacion` según la comparación de GitHub (0 commits exclusivos de esas ramas frente a fix). Son candidatas a cierre una vez revisado el estado del repositorio y confirmada la conservación de sus commits.
- `poc/conversion-marian` conserva 1 commit que no está en `fix/compilacion`; no cerrar hasta revisar y recuperar o documentar ese commit. `ui/tab-strip-separation` conserva 11 commits exclusivos; no cerrar hasta auditar su aporte, especialmente `src/tab_strip.rs`.
- `main` tiene 4 commits posteriores al ancestro común de las ramas de trabajo. El diff incluye `src/translation_router.rs` y recursos de identidad/imagen; estos cambios deben revisarse y recuperarse selectivamente antes de integrar fix.
- La rama `fix/compilacion` continúa 686 commits por delante y 4 por detrás de `main`; no hacer merge automático ni rebase destructivo.
- CI #510 falló únicamente en formato: rustfmt solicitó reubicar la llamada a `private.set_site(...).unwrap()` en `src/site_protection_store.rs`. Se corrigió con el commit `8563fe9eb292b630748a24d6dd9987b432a06b7c`.
- A la consulta posterior no se encontró ejecución CI ni estado de checks para ese commit. La corrección de formato está aplicada, pero compilación, pruebas y Clippy siguen pendientes de validación.
- No se eliminó ninguna rama, no se modificó `main`, no se hizo merge/PR y no se tocó el árbol local.


### Auditoría de recuperación de ramas — continuación (01-01-2027)

- Se confirmó que `poc/conversion-marian` tiene exactamente un commit exclusivo: `f9a6dd43529f990d1f269c1a1ffda80e644c0b8c`, con el mensaje «Corrige y verifica la conversion Marian a Safetensors (falta probar con pesos reales)».
- El cambio refuerza sustancialmente `experiments/translation-ct2rs/convert_checkpoint.py`: lectura independiente de tensores Flax/TensorFlow, normalización de nombres, reconstrucción de aliases y posiciones sinusoidales, comparación tensor a tensor antes y después de guardar Safetensors y metadatos de procedencia. También actualiza las instrucciones del POC.
- Este cambio pertenece al POC aislado y no debe trasladarse al runtime del navegador. Es importante conservarlo íntegro. La rama sigue divergiendo de `fix/compilacion` (un commit exclusivo y 110 commits de diferencia en la otra dirección); no es seguro eliminarla todavía.
- La rama `ui/tab-strip-separation` tiene 11 commits exclusivos, pero su diff final sobre el ancestro común solo modifica el orden de la barra y el cuaderno de pestañas e introduce `src/tab_strip.rs` basado en `GtkNotebook`. La arquitectura actual usa `AdwTabView`; importar ese módulo completo no es compatible ni recomendable. Se conserva la rama como referencia hasta decidir formalmente su cierre, sin copiar el módulo.
- Se revisó `src/translation_router.rs` de `main`. No es integrable directamente: depende de `crate::translation::WorkerEvent` y de variantes `TranslationBatchResponse/TranslationBatchError`, tipos que no existen en el módulo `translation.rs` actual de `fix/compilacion`. El módulo actual define tipos de solicitud/lote y validación; el adaptador de página mantiene su propio lote pendiente. No se debe añadir el router ni declarar su módulo sin rediseñarlo contra el protocolo real.
- Los cuatro commits exclusivos de `main` incluyen recursos de marca/imagen y el router anterior. La recuperación de recursos debe ser selectiva y comparar rutas/uso actual antes de copiar archivos; el router queda descartado como cherry-pick directo, no como idea de diseño.
- No se han eliminado ramas, no se ha modificado `main`, no se ha hecho merge/PR y no se ha tocado el árbol local.


### 01-01-2027 — Segunda pasada de consolidación de ramas

- Se repitieron las comparaciones de las ramas UI contra el HEAD remoto de `fix/compilacion`. Resultado: `ui/adw-tab-view`, `ui/kalsit-browser-chrome`, `ui/new-tab-experience` y `ui/pestanas-propias` tienen 0 commits exclusivos; sus historiales están contenidos en `fix/compilacion`. Son candidatas seguras para eliminación desde el punto de vista del historial Git, una vez confirmada la rama de trabajo vigente. No requieren merge ni copia de archivos.
- Aclaración importante sobre la UI: `ui/pestanas-propias` sí fue una de las ramas principales donde se desarrolló la barra propia de pestañas. Su `src/main.rs` contiene `AdwTabView` como fuente de estado y la barra personalizada `kalsit-tab-strip`. El HEAD actual de `fix/compilacion` también conserva esa implementación y sus funciones de refresco; además contiene cambios posteriores. Por ello no debe describirse `fix/compilacion` como una rama sin UI de pestañas propias.
- `ui/tab-strip-separation` sigue teniendo 11 commits exclusivos frente a `fix/compilacion`. La secuencia añade un componente de barra independiente, lo integra con pestañas basadas en `GtkNotebook`, ajusta cierre compacto, desplazamiento horizontal, botón de nueva pestaña y sincronización de selección. La implementación final no es compatible para copiarla íntegra: la arquitectura actual se basa en `AdwTabView`. Conservar como referencia histórica hasta proteger/documentar sus ideas; no fusionar ni copiar el módulo antiguo.
- `poc/conversion-marian` conserva 1 commit exclusivo, `f9a6dd43529f990d1f269c1a1ffda80e644c0b8c`. Se mantiene separada porque contiene trabajo específico de conversión y verificación del POC; no trasladarlo al runtime del navegador.
- La comparación confirma que las cuatro ramas UI citadas están contenidas, pero esta sesión no dispone de una operación GitHub para borrar referencias de ramas. Por tanto, se clasifican como listas para cierre, pero no se afirma que hayan sido eliminadas. No se usó force-push, no se movieron referencias y no se borró ninguna rama.
- Próximo paso: revisar los cuatro commits exclusivos de `main` y el uso real de sus recursos; después, cerrar manualmente las cuatro ramas UI contenidas cuando se disponga de la operación de eliminación, manteniendo `main`, `fix/compilacion`, `poc/conversion-marian` y `ui/tab-strip-separation` intactas por ahora.


### 01-01-2027 — Cierre de ramas UI y auditoría de `ui/tab-strip-separation`

- Se volvió a consultar GitHub después de la limpieza manual del usuario. Las ramas `ui/adw-tab-view`, `ui/kalsit-browser-chrome` y `ui/pestanas-propias` ya no existen. Quedan confirmadas como eliminadas; no se realizó ninguna operación de borrado desde el asistente.
- `ui/new-tab-experience` permanece porque el PR #1 («UI/new tab experience») sigue abierto. No eliminar la rama ni cerrar/modificar el PR hasta revisar y resolver expresamente ese trabajo.
- `ui/tab-strip-separation` permanece existente y no tiene un PR abierto asociado. La búsqueda encontró el PR #2 («Improve compact tab strip behavior»), cerrado sin merge el 01-01-2027; su head era `ui/pestanas-propias` y su base `ui/kalsit-browser-chrome`, ambas ramas ya eliminadas por el usuario. No debe confundirse ese PR cerrado con un PR pendiente de `ui/tab-strip-separation`.
- Se revalidó la comparación `fix/compilacion` → `ui/tab-strip-separation`: estado diverged, 11 commits exclusivos en la rama antigua y 690 commits en la dirección de `fix/compilacion`. El ancestro común es `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`.
- Los 11 commits exclusivos forman una implementación histórica basada en `GtkNotebook`: componente `src/tab_strip.rs`, sincronización de selección, cierre de pestañas, controles de captura, botón de nueva pestaña, desplazamiento horizontal y estilos compactos. El diff final toca `src/main.rs` (+52/-28) y añade `src/tab_strip.rs` (+107).
- Se comparó contra el HEAD actual de `fix/compilacion` (archivo `src/main.rs`, blob `97a67173589fa272ed471c6140c9174475ad0ef3`). La UI actual ya usa `AdwTabView` y una tira personalizada con desplazamiento horizontal, selección, cierre, reordenamiento por arrastre, ajuste compacto y desplazamiento automático de la pestaña activa. La captura multimedia ya se gestiona mediante estados de WebKit y se refleja en la página/pestaña actual.
- Conclusión: no hacer cherry-pick ni copiar el antiguo `src/tab_strip.rs`; supondría reintroducir `GtkNotebook` y duplicar una implementación reemplazada. No se detectó una pieza exclusiva que justifique integrar esos 11 commits en la arquitectura actual. La rama puede considerarse candidata a eliminación después de una última confirmación del usuario, pero se mantiene intacta por ahora como referencia histórica.
- No se modificó `main`, no se hizo merge/PR, no se alteró el POC de traducción y no se tocó el árbol local.


### 01-01-2027 — Revisión de cambios exclusivos de `main`

- Comparación actual contra `fix/compilacion`: `main` está divergida, con 4 commits exclusivos y 691 commits en la dirección de `fix/compilacion`. El ancestro común continúa siendo `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`. La base de comparación refleja el HEAD de `fix/compilacion` posterior a la actualización documental.
- Los cuatro commits exclusivos de `main` son: `7ba42e2093605973ef84d41e8b806bd07e620263` («Route shared translation worker events by tab»), `243be79aaf6ca8b422a285e93ea4af02b5f2677e`, `272a0e013650fad2ccf8b6fa30823e120bbce9e9` y `97364394686098bb9b3fb24ea484781ca85a3c1e` (subidas de recursos).
- El commit del router agrega `src/translation_router.rs` (142 líneas). Ya se había comprobado que sus contratos no coinciden con el módulo de traducción actual de `fix/compilacion`; no copiar ni hacer cherry-pick directo.
- Los commits de recursos agregan en la raíz `1798245470604.jpg`, `kalsit-fondo.png`, `kalsit-dragon.svg`, `discord.svg`, `github.svg`, `steam.svg` y `youtube.svg`. Los recursos de imagen y redes sociales no están presentes con esas rutas en `fix/compilacion`; no se copiarán a ciegas sin revisar su finalidad, licencia/procedencia, uso previsto y equivalentes en el catálogo de assets actual.
- El `kalsit-dragon.svg` de `main` no coincide con el que ya conserva `fix/compilacion`: SHA de main `018929e98aecae4cc624c71d9da84a09644a89eb`; SHA actual en fix `54277468c9d95bdab46e8d3c301314962c5d4966`. No sobrescribir el recurso actual.
- La nueva pestaña de `fix/compilacion` usa `shared_start_background_texture()`, `set_start_background()` y un selector de paisajes, además de `kalsit_asset_image("dragon", ...)`. La recuperación de los dos fondos de `main` requiere revisar el catálogo y la carga de fondos antes de decidir si alguno aporta una imagen que falte; no cambiar el fondo configurado ni sustituir assets existentes durante esta auditoría.
- Conclusión: mantener `main` intacta y no fusionar. El router no es compatible y los recursos requieren una revisión selectiva independiente. No se modificó `main`, no se copió ningún recurso, no se hizo merge/PR y no se tocó el árbol local.


## Consolidación de ramas — verificación posterior a la eliminación de ui/tab-strip-separation (01-01-2027)

- Se volvió a consultar la lista remota de ramas después de la confirmación del usuario. GitHub devuelve exactamente cuatro ramas: `fix/compilacion`, `main`, `poc/conversion-marian` y `ui/new-tab-experience`. Las ramas `ui/adw-tab-view`, `ui/kalsit-browser-chrome`, `ui/pestanas-propias` y `ui/tab-strip-separation` ya no aparecen.
- El PR #1 «UI/new tab experience» sigue abierto, con base `main` y head `ui/new-tab-experience`; no está fusionado. Por ello se conserva su rama hasta resolver expresamente el PR. No se cierra ni modifica el PR en esta auditoría.
- Revisión del único commit exclusivo de `poc/conversion-marian`: `f9a6dd43529f990d1f269c1a1ffda80e644c0b8c`, «Corrige y verifica la conversion Marian a Safetensors (falta probar con pesos reales)». Añade `scipy` a las dependencias Flax y sustituye la validación basada en mensajes de Transformers por lectura independiente de tensores Flax/TensorFlow, verificación tensor a tensor antes y después de guardar/recargar Safetensors, tratamiento explícito de alias de embeddings y posiciones sinusoidales, y hashes SHA-256 de los archivos Safetensors. Es trabajo técnico sustantivo y todavía declara pendiente la prueba con pesos reales; conservar la rama y no cherry-pickearla ni eliminarla.
- `main` continúa divergida respecto de `fix/compilacion`: el compare informa 4 commits exclusivos de main. Se identificaron: `97364394686098bb9b3fb24ea484781ca85a3c1e` (SVG del dragón), `272a0e013650fad2ccf8b6fa30823e120bbce9e9` (recursos de imagen), `243be79aaf6ca8b422a285e93ea4af02b5f2677e` (iconos de servicios) y `7ba42e2093605973ef84d41e8b806bd07e620263` (router de eventos de traducción por pestaña). El router sigue sin ser compatible con los contratos actuales; los recursos requieren selección individual y revisión de procedencia/licencia/uso. No fusionar ni copiar en bloque.
- No se realizaron cambios de código ni operaciones de merge. La única acción documental es este apunte en Plan 2, rama `fix/compilacion`. No se ha modificado `main`, las ramas conservadas ni el árbol local del usuario.

## Auditoría adicional de `main` y limpieza del router (2027-01-01)

### Router de traducción

- Se volvió a leer `main/src/translation_router.rs` y se buscó su uso en `main/src/main.rs`: el archivo no está declarado ni referenciado desde el punto de entrada. Era código huérfano.
- El router depende de `crate::translation::WorkerEvent`, `TranslationBatchResponse` y `TranslationBatchError`. Esos contratos no existen en `fix/compilacion/src/translation.rs`; el módulo vigente contiene `TranslationRequest`, `TranslationBatchItem`, `TranslatedBatchItem`, validación y `TranslationSession`.
- Se eliminó únicamente el archivo huérfano de `main` mediante el commit `a87ecfbe39728505073bf1ff44c228a6ee20ff9a` («Remove orphaned legacy translation event router»). No se eliminó ninguna API vigente ni se modificó `fix/compilacion`.
- Los tres tests del router histórico no justifican conservar una implementación desconectada y basada en tipos inexistentes. Si el futuro protocolo necesita enrutamiento por pestaña/generación, debe diseñarse sobre los contratos actuales y probarse como parte de esa integración.

### Recursos exclusivos de `main`: clasificación

- `1798245470604.jpg` (SHA `148730b96f997104e5989f7d1a6fbc82cf991bd5`) es exactamente el mismo blob que `fix/compilacion/data/kalsit-night-landscape.jpg). El recurso ya está conservado en la rama de trabajo con una ruta descriptiva.
- `kalsit-fondo.png` (SHA `381dcca492a7e7f84ef6cac1a0946b500e83e1a8`) muestra la misma composición del castillo lunar, en otro formato/tamaño. No se elimina en esta fase: podría ser una variante de mayor resolución y su procedencia/licencia no está documentada aquí.
- Los iconos raíz `discord.svg` y `youtube.svg` tienen los mismos SHA que `assets/icons/discord.svg` y `assets/icons/youtube.svg` de `fix/compilacion`. `github.svg` y `steam.svg` representan los mismos logotipos, pero con diferencias de color respecto a los recursos canónicos actuales. Son duplicados históricos candidatos a retirar durante la consolidación, después de comprobar referencias.
- `kalsit-dragon.svg` existe en ambas ramas con SHA distintos (`018929e98aecae4cc624c71d9da84a09644a89eb` en `main`; `54277468c9d95bdab46e8d3c301314962c5d4966` en `fix/compilacion`). No se reemplaza el recurso vigente ni se descarta la variante de `main` sin una comparación visual/procedencia adicional.
- No se ha hecho limpieza destructiva de imágenes ni iconos; los recursos restantes requieren verificar referencias y procedencia antes de decidir.

### Estado de la divergencia

- Tras eliminar el router huérfano, la comparación actual informa `fix/compilacion` 693 commits por delante y `main` 5 commits por delante, con el mismo ancestro común `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`. Los cinco commits exclusivos actuales incluyen los cuatro commits históricos de recursos más el commit de eliminación del router.
- La diferencia no se resuelve con un reset ni con un merge automático: primero hay que recuperar selectivamente los recursos válidos de `main`, documentar su procedencia y comprobar el estado de CI de `fix/compilacion`. La POC de traducción debe permanecer intacta.
- El PR #1 «UI/new tab experience» fue cerrado sin fusionar porque su head no contiene commits exclusivos frente a `fix/compilacion`; su contenido ya está integrado en la rama de trabajo.

### PR de consolidación #4 (borrador)

- Se abrió `https://github.com/Noble-6-B312/Kalsit-browser/pull/4`, desde `fix/compilacion` hacia `main`, en estado draft y sin fusionar.
- Snapshot al abrir: 694 commits, 84 archivos, 80.544 adiciones y 850 eliminaciones. GitHub informa `mergeable=false`; no se debe fusionar ni forzar mientras no se aclare la causa de la no fusionabilidad.
- No hay ejecuciones de GitHub Actions asociadas al HEAD consultadas para los eventos `push` ni `pull_request`. Esto no equivale a una validación satisfactoria. No se debe gastar cuota intentando relanzar workflows sin una decisión explícita.
- La lista de archivos del PR confirma que el conjunto incluye el trabajo de UI y arquitectura actual, documentación y la POC. El bloque `translation-ct2rs/models` contiene vocabulario y artefactos auxiliares (; no aparece `model.bin` en el árbol rastreado. Una anotación anterior mencionaba `convert_checkpoint.py.bak`, pero ese archivo no aparece en el árbol actual de `fix/compilacion` ni en `poc/conversion-marian`; podría ser una copia local no versionada o corresponder a otro estado histórico. La carpeta `experiments/translation-ct2rs` contiene el harness, corpus y código Rust de pruebas.
- La cifra elevada de adiciones se explica en buena parte por `shared_vocabulary.json` (1.276.136 bytes y 65.002 líneas), además de la documentación y código de la POC; no debe interpretarse como 80 mil líneas nuevas de lógica de navegador.
- El PR se mantiene como borrador. Próxima revisión: determinar por qué GitHub marca `mergeable=false`, inspeccionar los conflictos/solapamientos de los archivos principales y decidir cómo incorporar las variantes de recursos de `main`. No cerrar, fusionar ni hacer force-push sin revisar.

### Auditoría de solapamientos y estructura (continuación)

- Comparación actual de refs: `fix/compilacion` 695 commits por delante de `main`, `main` 5 por delante, ancestro común `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`. La divergencia continúa; no es un caso de avance lineal.
- Archivos principales modificados en ambas líneas desde el ancestro: `.github/workflows/ci.yml`, `Cargo.toml`, `Makefile`, `README.md`, `src/lib.rs` y `src/main.rs`. En particular, `src/main.rs` tiene un cambio de gran tamaño (4.033 adiciones / 383 eliminaciones en el diff de comparación) y no debe resolverse aceptando automáticamente una versión completa.
- `Cargo.toml`: la diferencia funcional necesaria para la UI moderna es la dependencia libadwaita (`adw` 0.9.2). No se debe quitar al consolidar.
- `Makefile`: la rama de trabajo instala y desinstala el icono de aplicación SVG; conservar esa mejora y comprobar que el recurso destino exista en el árbol.
- CI: la rama de trabajo instala libadwaita y una toolchain Rust estable, ejecuta `cargo test` además de fmt/check/clippy, y evita lanzar workflows por cambios solo documentales. Es una mejora deliberada, aunque requiere confirmar disponibilidad/compatibilidad de las dependencias en Debian trixie.
- `src/lib.rs`: la rama de trabajo exporta módulos de protección por sitio, fondos de inicio y traducción que no existen en main. Son capacidades nuevas, no código de main que deba reemplazarse.
- `src/main.rs`: main todavía usa `gtk::Notebook` y una estructura de controlador anterior; fix contiene `AdwTabView`, módulos UI y controladores adicionales. Mantener la implementación de fix como candidata de consolidación, pero revisar los puntos de política y ciclo de vida en el diff antes de fusionar.
- La rama de trabajo contiene dos raíces relacionadas con la POC: `experiments/translation-ct2rs/` (harness, scripts, corpus y código Rust) y `translation-ct2rs/models/` (artefactos de modelos y tokenizadores). No son carpetas equivalentes ni se deben borrar por coincidencia de nombre; sí necesitan una estructura final más clara y documentación de cómo se relacionan.
- El árbol rastreado no contiene `model.bin` del modelo CT2; sí contiene vocabularios y tokenizadores grandes. La presencia del supuesto `convert_checkpoint.py.bak` no está confirmada en los refs actuales. No se debe asumir que el repositorio contiene un modelo listo para ejecutar. Revisar si los artefactos de staging y el backup deben permanecer versionados, documentarse como insumos o excluirse del repositorio.
- El dragón de main y el de fix comparten la misma geometría SVG, pero difieren en el color principal (`#B1ACFF` vs `#B7A6FF`); no son dos diseños distintos. La variante actual de fix se mantiene como canónica por ahora; conservar la de main en el historial hasta verificar que no haya referencias externas.
- El estado `mergeable=false` reportado por GitHub para el PR #4 no se ha resuelto. La API posterior devolvió `mergeable_state=unknown`, así que no se afirma que existan conflictos concretos ni que el PR sea fusionable. Mantenerlo en draft y no fusionar.

### Revisión del conversor de la POC (1 de enero de 2027)

- Se verificó el árbol de fix/compilacion: translation-ct2rs/ contiene únicamente el directorio models/; los scripts de conversión viven en experiments/translation-ct2rs/.
- La ruta experiments/translation-ct2rs/convert_checkpoint.py.bak devuelve 404 en GitHub. Tampoco aparece en la raíz actual de translation-ct2rs/models/. La misma búsqueda en el árbol de poc/conversion-marian no lo muestra. Por tanto, no se puede clasificar ni eliminar desde GitHub: puede ser un archivo local sin seguimiento o pertenecer a un commit/ref anterior.
- El conversor vigente en fix/compilacion es experiments/translation-ct2rs/convert_checkpoint.py (blob SHA 7f2a51d16149fbed90c2b3be500828c945bb9625, 299 líneas). Usa explícitamente el cargador de Transformers para Flax o TensorFlow, comprueba el SHA-256 del checkpoint de origen, verifica la carga y el mapeo de pesos, exige confirmación de integridad para Flax y guarda el resultado en safetensors con procedencia. Rechaza el fallback inseguro a .bin.
- En poc/conversion-marian, la misma ruta tiene otro contenido y mayor tamaño (blob SHA 1051af8e6ae823c3929e980bbf371d3c0fed4cb7, 445 líneas). Incluye lógica manual para leer tensores Flax, mapear alias de pesos compartidos y reconstruir posiciones sinusoidales; no es simplemente una copia idéntica ni debe descartarse como basura.
- La versión de fix/compilacion es más corta y añade captura de advertencias del conversor Flax de Transformers 4.57.6, con validación positiva de que todos los pesos fuente y destino se mapearon. La versión de poc/conversion-marian conserva un camino de conversión manual que merece comparación técnica antes de declarar una superior. La diferencia de longitud por sí sola no demuestra que una sea más reciente o correcta.
- Ambos refs comparten el resto de los scripts de preparación/benchmark (mismos blob SHA para .gitignore, build_review_sheet.py, prepare_corpus.py, record_model_manifest.py, run_benchmarks.sh y smoke_test.sh). Sus README sí difieren.
- Decisión: no borrar, mover ni reemplazar el supuesto backup ni los conversores. El árbol de GitHub no refleja necesariamente la POC local más reciente; antes de cualquier limpieza se debe comparar con el directorio local del usuario y preservar sus correcciones ES→EN y EN→ES.
### Seguimiento de la POC: historial del conversor y estado del PR de consolidación (01-01-2027)

- Se consultó el historial de `experiments/translation-ct2rs/convert_checkpoint.py` en `fix/compilacion`. Los commits recientes de corrección del 28-12-2026 apuntan únicamente a ese archivo: `2b11c397` (diagnósticos de carga Flax), `c5df06bb` (compatibilidad TensorFlow/tf-keras), `a0820eb0` (validación de versiones TensorFlow/tf-keras) y `27c0ddc8` (exigir mapeo completo de pesos Flax). Los commits consultados muestran el conversor como único archivo modificado en cada uno.
- Esto aporta evidencia de una secuencia concentrada de correcciones del conversor, pero no demuestra por sí solo qué otros archivos pudo editar el usuario fuera de Git o subir manualmente en otros momentos. No inferir una lista completa de cambios locales a partir de este historial.
- Se mantiene como referencia provisional el conversor de `fix/compilacion` (SHA `7f2a51d16149fbed90c2b3be500828c945bb9625`) por sus validaciones explícitas y correcciones registradas. El conversor de `poc/conversion-marian` (SHA `1051af8e6ae823c3929e980bbf371d3c0fed4cb7`) sigue preservado como implementación alternativa con lógica manual; no se declara inferior ni se elimina.
- El PR #4 continúa abierto y en draft, sin merge. La consulta más reciente de GitHub devuelve `mergeable=false` y `mergeable_state=dirty`; a diferencia de la consulta anterior con estado `unknown`, ahora GitHub reporta un estado dirty compatible con conflictos de integración. Aún se debe obtener el diff/los archivos conflictivos exactos antes de elegir resoluciones. No fusionar ni forzar.
- El PR #4 refleja ahora 697 commits, 84 archivos, 80.577 adiciones y 850 eliminaciones en su snapshot remoto. Estas cifras pueden cambiar con nuevos commits; no son una medida de código funcional ni una validación de compilación.
- No se ejecutó CI, no se modificó código funcional, no se tocó `main`, no se alteraron ramas de la POC ni el árbol local del usuario.
### Identificación de la divergencia del PR #4 y corrección de rutas de la POC (01-01-2027)

- Se compararon los cambios de ambas ramas desde el ancestro común `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`: `main` modifica 7 rutas y `fix/compilacion` 84. La única ruta modificada en ambas ramas es `kalsit-dragon.svg`.
- Las dos versiones de `kalsit-dragon.svg` son una adición en cada rama con contenido distinto, por lo que el conflicto probable es de tipo add/add. La geometría SVG coincide y cambia el color principal: `main` usa `#B1ACFF` (SHA `018929e98aecae4cc624c71d9da84a09644a89eb`) y `fix/compilacion` usa `#B7A6FF` (SHA `54277468c9d95bdab46e8d3c301314962c5d4966`). La decisión previa mantiene la variante de `fix/compilacion` como canónica; si se resuelve el PR, esa es la opción coherente, conservando la otra en el historial de `main`.
- GitHub informa el PR #4 como `mergeable=false`, `mergeable_state=dirty`. La intersección de rutas desde el ancestro común apunta a `kalsit-dragon.svg` como único conflicto de contenido detectable por comparación de rutas. No se afirma que sea el único obstáculo interno de GitHub sin una operación de prueba de merge o detalle de conflictos del servidor.
- Corrección de una anotación anterior: `convert_checkpoint.py.bak` sí existe en GitHub, pero no en `experiments/translation-ct2rs/`. Su ruta exacta es `translation-ct2rs/models/opus-mt-es-en-ct2/convert_checkpoint.py.bak` (SHA `4177b3a0e83390342fe6e19842365a0a51caaf1e`, 440 líneas). La versión paralela en esa carpeta es `convert_checkpoint.py` (SHA `1051af8e6ae823c3929e980bbf371d3c0fed4cb7`, 444 líneas). Ambas contienen el camino manual Flax/TensorFlow; difieren en el mapeo de tensores y validaciones, por lo que el `.bak` no se elimina ni se etiqueta definitivamente como prescindible.
- Existe además un conversor separado en `experiments/translation-ct2rs/convert_checkpoint.py` (SHA `7f2a51d16149fbed90c2b3be500828c945bb9625`, 299 líneas), con un flujo distinto basado en Transformers y comprobaciones explícitas de carga/mapeo. No confundir estos dos directorios ni asumir que sus conversores son intercambiables.
- El PR #4 muestra actualmente 84 archivos, 80.585 adiciones y 850 eliminaciones. La comparación confirma que el único solapamiento de ruta entre ramas es el SVG del dragón; no obstante, el PR completo sigue sin fusionarse.
- No se resolvió el conflicto, no se hizo merge, no se ejecutó CI ni se cambió código funcional. Se preservan ambas variantes del dragón y todos los archivos de conversión de la POC.
### SVG canónico del dragón confirmado por el usuario (01-01-2027)

- El usuario proporcionó el SVG que debe usarse como referencia canónica. Se confirma el color principal `#B1ACFF`; queda revocada la decisión provisional anterior de preferir la variante `#B7A6FF` de `fix/compilacion`.
- Se actualizó `kalsit-dragon.svg` en `fix/compilacion` con el cambio de color correspondiente. El nuevo blob SHA es `018929e98aecae4cc624c71d9da84a09644a89eb`, idéntico al de la variante de `main`; por tanto, ambas ramas ya tienen el mismo contenido para esa ruta.
- Commit de actualización: `88a5d0d5891c78aec372e00b8a155b3514b071c3` (`Use canonical Kalsit dragon SVG color`). Esto prepara la ruta para que deje de ser un conflicto add/add de contenido al integrar el PR #4, pero no equivale a fusionar el PR ni confirma por sí solo que GitHub haya actualizado su estado de mergeabilidad.
- No se modificó `main`, no se fusionó el PR #4, no se ejecutó CI y no se alteró el árbol local del usuario.

### Estado del PR #4 tras adoptar el SVG canónico (01-01-2027)

- Se consultó de nuevo el PR #4 después del commit `08f71a87d8fc0ba4bf90b042592a3f45c4ce1223` (`Record canonical Kalsit dragon SVG`). GitHub informa `mergeable: true` y `mergeable_state: clean`: actualmente no detecta conflictos de integración.
- Snapshot consultado: abierto, draft, base `main`, head `fix/compilacion`; 701 commits, 84 archivos, 80.600 adiciones y 850 eliminaciones. Estos valores son el estado de la consulta y pueden cambiar con nuevos commits.
- La ejecución CI asociada al head del PR aparece completada con conclusión `success`. No se lanzó manualmente ninguna ejecución durante esta revisión. Esto no sustituye la compilación y prueba local en Debian 13 ni una revisión funcional de la UI.
- El diff del PR conserva los recursos exclusivos de `main` que no fueron modificados por `fix/compilacion`; no se eliminaron ni migraron los fondos e iconos de `main`. En particular, `kalsit-fondo.png` y las variantes de iconos deben seguir bajo revisión de procedencia/licencia y uso antes de cualquier limpieza.
- El PR sigue en borrador y no se fusionó. La siguiente revisión debe centrarse en la conservación de los recursos de `main`, los 84 archivos del diff y las pruebas locales; no iniciar otra ejecución de Actions sin decisión expresa del usuario.

### Auditoría de recursos exclusivos de `main` para PR #4 (01-01-2027)

- Se revisaron los recursos heredados de `main`: `1798245470604.jpg`, `kalsit-fondo.png`, `discord.svg`, `github.svg`, `steam.svg`, `youtube.svg`. El antiguo `src/translation_router.rs` ya no está presente en `main` tras la limpieza previa.
- `1798245470604.jpg` es el mismo blob que `data/kalsit-night-landscape.jpg` en la rama de trabajo; es un duplicado binario con distinto nombre/ruta.
- Los SVG de Discord y YouTube de la raíz de `main` coinciden con sus copias en `assets/icons/`. GitHub y Steam tienen variantes de color y no se deben tratar como duplicados exactos.
- `kalsit-fondo.png` es una variante del fondo del castillo distinta del JPG actual. No se elimina: falta determinar procedencia/licencia, calidad y si se quiere conservar como alternativa de personalización.
- No se encontró evidencia de referencias a los nombres de esos recursos en la búsqueda de código realizada; esta búsqueda no sustituye una revisión local completa de rutas dinámicas, CSS, documentación y empaquetado. Por tanto, no se declara ningún archivo seguro para borrar todavía.
- Recomendación: integrar conservando los recursos de `main`; después de la integración, hacer una auditoría de referencias y procedencia y solo entonces consolidar duplicados. No se borró ningún recurso.

### Auditoría de arquitectura de UI en PR #4 (01-01-2027)

Estado consultado: PR #4 abierto, draft, base `main`, head `fix/compilacion`, `mergeable=true`; HEAD `748599638b6b84c4531c28b85da052521510ebd1`. Esto indica que GitHub no detecta conflictos de merge en esta consulta, no que el código esté revisado o validado localmente.

#### Hallazgos estructurales

- `src/main.rs` tiene 4.954 líneas y sigue siendo el centro de composición de la aplicación. La extracción de `src/ui/` es parcial: `menu.rs` tiene 27 líneas y solo aporta `action_button`; `toolbar.rs` tiene 19 líneas y solo ensambla cinco widgets ya creados; `new_tab.rs` contiene 375 líneas con la vista de nueva pestaña.
- La composición real del menú principal permanece en `main.rs` (aprox. líneas 3.580–3.725) y sus callbacks/acciones continúan distribuidos en el mismo archivo hasta más allá de la línea 4.400. El nuevo módulo `ui::menu` no es todavía propietario del menú ni de su estado.
- `open_settings_window` permanece en `main.rs` (aprox. líneas 275–736), con creación de controles, persistencia, selección de tema/fondo, permisos y acciones de privacidad en una función extensa.
- `ui::toolbar::build` solo crea la fila visual. Los handlers de navegación, pestañas y controles siguen conectados desde `main.rs`; la función se llama tanto para la ventana principal como para ventanas secundarias.
- `ui::new_tab::build` sí extrae una vista sustancial, pero conserva acoplamiento con `main.rs`: `ui/mod.rs` reexporta numerosos tipos, stores `thread_local!`, funciones de fondos, buscadores y accesos definidos en el punto de entrada. El módulo no es todavía una unidad independiente con dependencias explícitas pequeñas.
- Hay duplicación de construcción visual del menú: el closure local `flat_row` en `main.rs` vuelve a crear la estructura icono/etiqueta/atajo que también implementa `ui::menu::action_button`. No son idénticos en márgenes y comportamiento, pero comparten responsabilidad.

#### Deuda de estilos

- `assets/kalsit-ui.css` tiene 345 líneas y varias reglas repetidas por acumulación de iteraciones visuales: `.kalsit-start-logo` aparece 4 veces; `button.kalsit-shortcut`, `.kalsit-shortcut-icon-tile`, `.kalsit-shortcut-icon-tile image` y `.kalsit-shortcut-label` aparecen 3 veces cada una; `.kalsit-search-pill` y sus selectores internos también se redefinen.
- Las redefiniciones pueden ser intencionales para corregir iteraciones, pero dificultan saber qué valor es canónico y aumentan el riesgo de regresión. Conviene consolidar cada selector en una regla final por componente, preservando el aspecto actual.
- `.kalsit-start-logo-backing` está definido en CSS, pero no se encontró uso en los archivos Rust de UI revisados; verificar referencias globales antes de retirarlo.

#### Evaluación y siguiente paso

- No se considera terminada la modularización. La dirección correcta es extraer por responsabilidades y contratos: primero estado/controladores compartidos de pestañas y navegación; después menú y configuración; mantener `main.rs` como punto de ensamblaje y arranque, no como contenedor de todas las vistas y callbacks.
- Antes de mover código, inventariar dependencias y callbacks de cada bloque para evitar crear ciclos `ui -> main -> ui` o duplicar estado. Definir structs de contexto específicos por vista en lugar de reexportar una lista amplia desde `ui/mod.rs`.
- No se modificó código funcional, no se ejecutó CI ni compilación local, no se tocó `main`, no se fusionó el PR y no se alteró el árbol local. Esta sección solo registra la auditoría estática del HEAD indicado.
### Auditoría de privacidad, permisos y protección contra amenazas (01-01-2027)

#### Protecciones realmente activas

- `src/profile.rs` activa explícitamente WebKit ITP (`set_itp_enabled(true)`) tanto en la sesión persistente como en la sesión efímera privada. Por tanto, la etiqueta general «Protección contra el rastreo» en Configuración tiene una base real: se refiere a la protección integrada de WebKit, no a un filtro propio de Kalsit.
- El almacenamiento de credenciales HTTP persistentes está desactivado explícitamente en ambas sesiones (`set_persistent_credential_storage_enabled(false)`).
- `src/threat_guard.rs` y `attach_navigation_policy` aplican la lista local verificada de dominios peligrosos durante navegación HTTP(S). Si hay coincidencia exacta, Kalsit muestra una advertencia y permite volver o continuar una sola vez. La ausencia de caché no se presenta como «sitio limpio».
- La clasificación compara hostname exacto y no hereda coincidencias a subdominios. Es una decisión explícita para evitar falsos positivos sin una política PSL; implica menor cobertura y debe mantenerse documentada.

#### Preferencias por sitio: modelo y persistencia, todavía sin conexión

- `src/site_protection.rs` define preferencias globales y por origen exacto para sitios peligrosos, rastreadores, anuncios, cookies de terceros, fingerprinting, scripts y actualización HTTPS. `src/site_protection_store.rs` implementa persistencia validada y un almacén efímero para sesiones privadas.
- El punto de entrada `src/main.rs` no importa ni utiliza `SiteProtectionStore`, `Protection` ni `site_protection_store_path`. La búsqueda en el archivo completo no encontró ninguna referencia de integración. El módulo está exportado por `src/lib.rs`, pero no hay conexión visible con la UI, la sesión WebKit ni los motores de protección.
- El panel de protección confirma el estado actual: rastreadores, anuncios, cookies de terceros, fingerprinting, scripts y HTTPS aparecen como «Pendiente»; no hay interruptores funcionales. La protección de sitios peligrosos sí existe por el flujo independiente de `ThreatRuntime`, pero todavía no consulta los overrides de `Protection::DangerousSites`.
- No confundir WebKit ITP activo con el futuro conjunto de controles granulares de Kalsit. La próxima integración debe conectar cada opción a un mecanismo real y reflejar el estado efectivo, incluidos los overrides por origen y el aislamiento privado. No mostrar interruptores activos mientras solo se persisten preferencias.

#### Revisión de permisos y almacenamiento

- `OriginKey` acepta solo HTTP(S), rechaza credenciales embebidas, normaliza IDN/puertos predeterminados y usa origen exacto. El documento rechaza versiones desconocidas, entradas `Ask` persistidas, orígenes no canónicos y pares origen/capacidad duplicados.
- `PermissionPolicy` separa decisiones persistentes de overrides temporales por pestaña. `PermissionManager::ephemeral()` mantiene las decisiones de navegación privada solo en memoria; la creación de la sesión privada también usa un `NetworkSession` efímero.
- `permission_store.rs`, `site_protection_store.rs` y `settings.rs` limitan el tamaño de archivos, rechazan enlaces simbólicos/archivos no regulares, validan antes de escribir, usan reemplazo atómico y restringen archivos a modo Unix `0600`. Los directorios del perfil se preparan con permisos `0700`.
- La implementación de permisos tiene una separación razonable entre modelo puro, almacenamiento y callbacks WebKit. No se detectó en esta lectura un motivo para reemplazarla por una dependencia grande.

#### Descarga y caché de amenazas

- `threat_update.rs` usa endpoints HTTPS fijos, desactiva redirecciones y compresión, fija timeouts y límites de tamaño, y valida bytes, cantidad, fecha y SHA-256 antes de instalar. `threat_metadata.rs` valida el feed Primary esperado; el contenido se parsea antes de reemplazar el snapshot.
- La descarga y verificación se ejecutan en un worker separado de GTK. `threat_service.rs` conserva una caché previamente verificada si falla la actualización y distingue estados fresh/stale/clock-skew. La ausencia de caché queda como protección no disponible, no como resultado limpio.
- `threat_worker.rs` instala snapshots versionados por SHA y actualiza después el sidecar de estado. Si falla la sincronización del directorio después del rename y antes de actualizar el sidecar, puede quedar un snapshot versionado huérfano; el sidecar anterior permanece como referencia. Es una cuestión de robustez/durabilidad para revisar, no evidencia de corrupción automática de la caché previa.

#### Identidad heredada pendiente

- Persisten identificadores históricos fuera de la identidad visible Kalsit: `APP_ID` es `dev.rhovian.Browser`, los directorios de WebKit usan `rhovian-browser`, y el User-Agent/nombres de workers de amenazas aún contienen `Caldris`/`caldris`.
- No hacer un reemplazo global todavía: el `APP_ID` y los directorios determinan rutas de perfil y datos del usuario. La migración de identidad debe definir compatibilidad y traslado de datos antes de cambiar esos identificadores. Mantenerlo como tarea separada de la limpieza arquitectónica.

#### Estado de esta revisión

- No se detectó una razón para desechar los modelos de permisos, persistencia o descarga de amenazas; son componentes separados con validación y límites explícitos.
- La brecha funcional prioritaria es integrar el modelo de protección por sitio con controles reales y estado por origen. Mantener las protecciones no implementadas claramente como pendientes.
- No se modificó código funcional, no se ejecutó CI ni compilación local, no se tocó `main`, no se fusionó el PR y no se alteró el árbol local. Esta entrada documenta revisión estática del HEAD `748599638b6b84c4531c28b85da052521510ebd1`.
### Plan de validación para primera ronda de pruebas internas (01-01-2027)

#### Punto de partida

- HEAD remoto de `fix/compilacion`: `1bec101873dbff520d7d13c7f6a035537ed449d5` (consulta del 01-01-2027). PR #4: abierto, draft, sin merge, 705 commits y 84 archivos; GitHub informa `mergeable=true`. Esto solo describe el estado de integración, no certifica compilación ni funcionamiento.
- `Cargo.toml`: paquete/binario `rhovian-browser` 0.1.0, edition 2024, `rust-version=1.85`; dependencias principales GTK4 0.11.4, libadwaita 0.9.2 y WebKitGTK 6 vía `webkit6` 0.6.1. El entorno del usuario (Debian 13, Rust 1.101, GTK 4.18, WebKitGTK 2.54) supera la versión mínima declarada, pero eso no sustituye la comprobación real.
- La revisión de código de GitHub es estática. No se ejecutaron `cargo check`, `cargo test`, `cargo run`, `cargo fmt` ni CI en esta auditoría. Todos los resultados de ejecución permanecen como NO VERIFICADOS.
- Antes de probar, comparar el árbol local del usuario con este HEAD. El árbol local es fuente de verdad para sus cambios no subidos; no sobrescribirlo ni sincronizarlo automáticamente. Elegir explícitamente qué copia se va a compilar.

#### Secuencia técnica inicial

1. Confirmar rama, commit y cambios locales; guardar un punto de restauración/commit antes de actualizar dependencias o tocar código.
2. `cargo fmt --check` para detectar formato inconsistente sin modificar archivos.
3. `cargo check` para validar compilación de desarrollo.
4. `cargo test` para ejecutar pruebas unitarias e integración existentes.
5. `cargo clippy --all-targets --all-features -- -D warnings` como diagnóstico posterior; no bloquear la primera ronda por warnings preexistentes sin revisarlos.
6. `cargo run` y pruebas manuales con perfil de prueba separado, sin arriesgar el perfil cotidiano.
7. Registrar cada resultado con commit exacto, comando, entorno, resultado y evidencia/error. No marcar una función como probada por el mero hecho de compilar.

#### Matriz funcional manual

| Área | Casos mínimos | Resultado esperado | Estado al iniciar |
|---|---|---|---|
| Arranque y cierre | Inicio limpio, cierre normal, segundo inicio | Ventana usable; sin bloqueo; datos persistentes recuperables | Pendiente de ejecutar |
| Navegación | URL HTTP/HTTPS, búsqueda, atrás, adelante, recargar, detener | Navegación correcta y controles sincronizados | Pendiente de ejecutar |
| Pestañas | Crear, cambiar, cerrar activa/inactiva, cerrar última, reordenar, abrir enlace en pestaña nueva | Identidad y selección coherentes; sin vistas huérfanas | Pendiente de ejecutar |
| Ventanas | Nueva ventana, varias ventanas, cerrar una, cerrar principal | Cada ventana conserva sus pestañas/estado sin cerrar otras por error | Pendiente de ejecutar |
| Nueva pestaña | Abrir, usar búsqueda, abrir accesos, fondo predeterminado y personalizado | UI estable; acciones abren destino correcto; fondo persiste | Pendiente de ejecutar |
| Menú y barra | Abrir/cerrar popovers, buscar acción, ejecutar cada acción, atajos | Acción correcta; popovers anclados y sin duplicar callbacks | Pendiente de ejecutar |
| Marcadores e historial | Añadir, abrir, quitar; visitar, buscar y borrar historial | Persistencia correcta y UI actualizada | Pendiente de ejecutar |
| Descargas | Descarga normal, cancelar, nombre duplicado, ruta sin permiso, archivo grande | Guardado/cancelación claros; no perder ni sobrescribir archivos silenciosamente | Pendiente de ejecutar |
| Configuración | Cambiar buscador, tema, fondo; reiniciar | Preferencias persisten y se aplican a ventanas pertinentes | Pendiente de ejecutar |
| Permisos | Permitir, denegar, recordar, revocar; cerrar/reabrir; pestaña privada | Origen correcto; decisiones temporales no sobreviven a su ámbito | Pendiente de ejecutar |
| Privacidad | Sesión privada, cookies/almacenamiento, cierre de sesión privada; ITP | Sesión efímera aislada; ITP activo en sesiones normal y privada | Pendiente de ejecutar |
| Sitios peligrosos | Coincidencia de lista, dominio normal, subdominio, lista ausente/desactualizada, permitir una vez | Advertencia solo ante coincidencia; estado de lista honesto; override de una sola navegación | Pendiente de ejecutar |
| Datos corruptos | JSON truncado, versión futura, archivo demasiado grande, symlink, permisos restrictivos | Fallo seguro y diagnóstico; no sobrescribir datos válidos silenciosamente | Pendiente de ejecutar |
| Estabilidad | 10/25/50 pestañas, páginas pesadas, varias ventanas, suspender/reanudar | Sin crash, bloqueo persistente ni crecimiento descontrolado | Pendiente de ejecutar |

#### Límites funcionales que deben quedar explícitos

- WebKit ITP está habilitado en las sesiones normal y privada; comprobar comportamiento observable en pruebas, sin atribuir a Kalsit capacidades de bloqueo que pertenezcan al motor de WebKit.
- La lista local verificada de sitios peligrosos tiene un flujo de clasificación y advertencia. La coincidencia actual es por hostname exacto; no hereda a subdominios. Incluir ese caso en las pruebas y documentar el alcance.
- Las preferencias granulares por sitio (rastreadores, anuncios, cookies de terceros, fingerprinting, scripts y actualización HTTPS) aún no están conectadas al motor/UI; se prueban como NO IMPLEMENTADAS, no como controles funcionales.
- No incluir la traducción CT2 en el criterio de aprobación del navegador general: es una POC separada y debe validarse con su propio corpus/harness y su estado local actual.
- No usar el perfil de usuario cotidiano para pruebas destructivas de borrado de datos, permisos o almacenamiento. Crear un perfil de prueba dedicado y confirmar rutas antes de ejecutar esas acciones.

#### Criterio de salida de la primera ronda

- Bloqueante: cualquier fallo de compilación, crash al arrancar/cerrar, pérdida/corrupción de datos, cruce entre sesiones privadas y normales, permiso concedido al origen equivocado o navegación peligrosa que se presenta como segura.
- Alto: acciones principales de pestañas/ventanas, navegación, descargas, historial, marcadores o configuración que no funcionan de forma reproducible.
- Medio: problemas visuales, etiquetas incorrectas, popovers, accesibilidad y rendimiento no crítico; registrar y priorizar, sin ocultar los defectos.
- Una ronda se considera completada solo cuando todos los casos mínimos se ejecutan y registran. La beta exige además corregir bloqueantes/altos, repetir regresiones y validar instalación/actualización en un entorno limpio.

#### Registro de ejecución

Usar una fila por ejecución: `fecha | commit | entorno | comando/caso | resultado (PASS/FAIL/BLOCKED/NOT RUN) | evidencia | issue/acción`. No rellenar PASS por inspección estática. Mantener el primer baseline separado de las rondas posteriores.

#### Restricciones de trabajo

- No ejecutar GitHub Actions sin autorización expresa; la cuota está limitada.
- No fusionar PR #4, no borrar ramas ni limpiar recursos durante esta primera ronda.
- No asumir que GitHub es más reciente que el árbol local. Revisar diff y pedir confirmación antes de sustituir archivos locales.
- No afirmar que el asistente compiló o probó el navegador si solo se inspeccionó el repositorio remoto.
### Revalidación de divergencia e integración del PR #4 tras la matriz de pruebas (01-01-2027)

- Tras el commit documental `b4c7280fded5a02752c3afdd22c69da4d7e9ebf2`, `fix/compilacion` está 706 commits por delante y 5 por detrás de `main`, con ancestro común `a1bf1a3b51d8cca4ef5995c969ffea17c5780fac`. El PR sigue abierto, draft y sin merge; el snapshot consultado indica 84 archivos modificados.
- La comparación `main...fix/compilacion` enumera siete rutas añadidas exclusivamente desde el ancestro común en `main`: `1798245470604.jpg`, `discord.svg`, `github.svg`, `kalsit-dragon.svg`, `kalsit-fondo.png`, `steam.svg` y `youtube.svg`. No deben borrarse por el mero hecho de no aparecer en la rama de trabajo; varias ya tienen equivalentes o variantes documentadas. La estrategia del PR debe conservar los recursos de `main` y dejar la limpieza para una auditoría posterior.
- Se observaron respuestas distintas de la API: `get_pr_info` devolvió `mergeable=false`, mientras que el objeto completo de `fetch_pr` devolvió `mergeable=true`. La comparación de commits confirma divergencia de cinco commits de base, pero no aporta un listado de conflictos. Por ello, el estado se registra como INCONSISTENTE/NO CONCLUYENTE, no como conflicto confirmado ni como autorización para fusionar.
- El diff de `.github/workflows/ci.yml` configura `paths-ignore` para `docs/**` y `**/*.md`; por tanto, el commit que solo actualiza Plan 2 no debe interpretarse como una nueva validación de CI. No se lanzó Actions.
- `Cargo.toml` en el head mantiene paquete/binario `rhovian-browser` 0.1.0, edition 2024 y `rust-version=1.85`; añade libadwaita 0.9.2. La revisión de manifiesto no prueba que el entorno local compile.
- Próximo paso seguro: comparar el árbol local del usuario con `fix/compilacion` y conservar sus cambios no subidos; luego ejecutar la matriz local con un perfil de prueba separado. En paralelo, si se requiere resolver la incertidumbre del PR, obtener la lista exacta de commits de `main` posteriores al ancestro común y revisar sus cambios antes de actualizar la rama. No hacer merge, reset, force-push ni limpieza.
- No se modificó código funcional, no se tocó `main`, no se fusionó el PR, no se ejecutó CI y no se alteró el árbol local.

### 02-01-2027 — Extracción inicial del runtime compartido

- Punto de partida: `075ab818b099fbb00743f30f7e0135fefb125280`.
- Commit de extracción: `6bc7ee57705f62fbc3d67d6d75992d2663bf3151` — `Extract shared browser runtime initialization`.
- Corrección de ownership/interior mutability: `71d91dbbcb1fe1402bc0676c685f6b419dbeb533` — `Preserve shared permission manager interior mutability`.
- Archivo nuevo: `src/browser_runtime.rs`. Añade `BrowserRuntime::initialize()` y un error de arranque con título/detalle. La inicialización agrupa sesión persistente, contexto WebKit, apertura del almacén de permisos, política de notificaciones, runtime de amenazas, ajustes e historial.
- `src/main.rs` ahora solicita el runtime y conserva la composición de GTK, configuración del tema, habilitación de favicons, pestañas, marcadores y controles de ventana.
- El helper del worker de amenazas se trasladó junto con la inicialización para mantener la responsabilidad y sus dependencias juntas.
- Reducción de `src/main.rs`: 4.592 → 4.483 líneas (109 líneas netas menos); nuevo módulo de aproximadamente 165 líneas. La reducción no es por sí misma un criterio de calidad: se conserva la frontera por responsabilidad.
- Revisión estática posterior: se corrigió explícitamente el tipo compartido del gestor de permisos a `Rc<RefCell<PermissionManager>>`, preservando el contrato usado por callbacks existentes.
- Ajuste de integración: `src/browser_runtime.rs` importa el prelude de WebKitGTK para los métodos de extensión usados al registrar la política de notificaciones.
- No se ejecutó `cargo fmt`, `cargo check`, `cargo test`, `cargo run` ni GitHub Actions. La compilación y las pruebas siguen pendientes en Debian.
- No se modificó `main`, la rama de respaldo, el PR #4 ni el árbol local.
- Siguiente paso: revisar los bloques restantes de composición GTK y extraer únicamente límites claros, sin mover grandes secciones ni crear capas vacías.

### 02-01-2027 — Extracción de la ventana de Configuración

- Punto de partida: `8367ea9b044824180daae6f66428c6fa680f4e28`.
- Commit de extracción: `e6b200f2376fb5ce266245850b78f138c8149a5e` — `Extract settings window into UI module`.
- Ajuste de visibilidad: `30e48bf65e71d7db563c55253eaa25284a04e7d0` — `Expose settings window entry point within crate`.
- Archivos modificados: `src/main.rs`, `src/ui/mod.rs`, nuevo `src/ui/settings_window.rs`.
- Se movieron la ventana de Configuración, la lista/revocación de permisos persistentes y sus callbacks de buscador, tema, fondos integrados y personalizados, y el acceso al diálogo de eliminación de datos.
- La llamada desde el menú ahora usa `ui::settings_window::open_settings_window`. Las funciones compartidas necesarias se exponen solo como `pub(crate)`; no se cambió su comportamiento ni la persistencia.
- `src/main.rs`: 4.483 → 3.927 líneas (556 líneas netas menos). El módulo nuevo tiene 574 líneas, incluyendo comentarios e imports.
- Revisión estática: módulo registrado en `src/ui/mod.rs`; punto de entrada de Configuración visible dentro del crate; los helpers requeridos permanecen definidos en `main.rs` y están expuestos al módulo.
- No se ejecutaron `cargo fmt`, `cargo check`, `cargo test`, `cargo run` ni GitHub Actions. Compilación y pruebas locales pendientes.
- No se modificó `main`, la rama de respaldo, el PR #4 ni el árbol local.
- Próximo paso: revisar las responsabilidades restantes de `connect_activate`; no extraer otro bloque hasta confirmar una frontera con menor acoplamiento.


### 02-01-2027 — Auditoría de ventanas normales y navegación privada

- Se volvió a comprobar el HEAD de trabajo antes de la auditoría: `654ed9ad694db58fc5f6c847eb9e6e3a68c566fc`.
- Archivos inspeccionados: `src/main.rs`, `src/ui/mod.rs`, `src/browser_runtime.rs` y ambos planes.
- `SecondaryWindowContext` / `open_secondary_window` construyen una ventana normal con estado de pestañas y controles propio. Comparten sesión persistente, WebContext, preferencias, PermissionManager, historial y ThreatRuntime con la aplicación.
- La acción «Incógnito» actual no abre una ventana privada: agrega una pestaña a la ventana activa. Crea una NetworkSession efímera y un PermissionManager efímero por activación; no entrega historial persistente a esa pestaña. La vista usa el WebContext compartido, por lo que no debe describirse como un proceso o contexto WebKit completamente separado.
- La ventana secundaria repite handlers y composición que también aparecen en la ventana principal. Extraerla ahora solo trasladaría un bloque con dependencias amplias y referencias a helpers/tipos de `main.rs`; no se identificó todavía una frontera de módulo limpia.
- **Decisión:** no cambiar código funcional ni extraer módulos en esta tanda. Siguiente paso: diseñar/inspeccionar la propiedad del estado por ventana y del runtime de aplicación; después decidir si conviene un constructor compartido para ventanas normales y privadas. Mantener separada la decisión de UX sobre una ventana privada dedicada.
- No se ejecutaron `cargo fmt`, `cargo check`, `cargo test`, `cargo run` ni GitHub Actions.


### 02-01-2027 — Auditoría del estado global y propiedad por ventana

- HEAD comprobado antes de la revisión: `a05ae7648f3fce882745706b5a3dfc7a8d2b9a12`.
- Revisados `src/main.rs`, `src/ui/browser_controller.rs`, `src/browser_runtime.rs`, `src/ui/mod.rs` y ambos planes.
- `BrowserController` almacena únicamente la ventana principal y sus dependencias; `open_secondary_window` crea el estado de la ventana secundaria localmente, sin registrarla en ese controlador.
- Hallazgo concreto: `CUSTOM_TAB_STRIP` es un `thread_local!` con un único `WeakRef<Box>`. La ventana principal lo registra al crear su tira personalizada; al crear otra tira se sobrescribe la referencia. Además, `append_tab` consulta esa referencia global desde los callbacks de título/favicon. Es un ámbito de hilo para un widget cuyo propietario real es una ventana; puede provocar refrescos cruzados o que la tira principal deje de actualizarse tras registrar otra.
- `HISTORY_FILTER` también es un único valor global de hilo; debe revisarse junto con el panel que lo consume para confirmar si mezcla búsquedas entre ventanas.
- No todos los globales son errores: cachés de texturas/favicons y stores compartidos pueden tener semántica legítimamente global; `SEARCH_PROVIDER_BUTTONS` parece un registro deliberado para actualizar botones de varias ventanas. No cambiar estos casos sin comprobar el ciclo de vida.
- **Decisión:** no extraer aún el constructor de ventanas. Prioridad siguiente: corregir el propietario de la tira de pestañas y revisar el filtro de historial; después evaluar un registro de ventanas/controladores para el manejo de URLs externas y el cierre. No se modificó código funcional en esta tanda.
- No se ejecutaron `cargo fmt`, `cargo check`, `cargo test`, `cargo run` ni GitHub Actions.


### 02-01-2027 — Comparación con GNOME Web/Epiphany: propiedad del estado por ventana

- Referencia consultada: documentación de arquitectura de Epiphany y código de `src/ephy-window.c`, `src/ephy-tab-view.c` y `src/ephy-tab-view.h` en GNOME/epiphany.
- Epiphany modela cada ventana con un `EphyWindow` que posee su `EphyTabView` y `AdwTabBar`. Los callbacks de selección y cantidad de pestañas se conectan a la instancia propietaria con `g_signal_connect_object`; la barra se enlaza a la vista de pestañas de esa instancia. El estado de aplicación verdaderamente compartido vive en `EphyShell`/`EphyEmbedShell`.
- Licencia de Epiphany: GPL-3.0-or-later (confirmada en encabezados del código). No se copió código; se toma solo el patrón arquitectónico.
- Confirmación en Kalsit: la ventana principal crea una tira personalizada `gtk::Box` y la registra en `CUSTOM_TAB_STRIP`. La ventana secundaria construye su propio `adw::TabView` y `adw::TabBar`, pero `append_tab` consulta el singleton `CUSTOM_TAB_STRIP` desde callbacks de título/favicon. El acoplamiento global es real y no requiere esperar a que se creen dos tiras personalizadas para ser innecesario: las pestañas secundarias pueden provocar refrescos de la tira principal.
- `HISTORY_FILTER` se usa únicamente en `refresh_history_list`, en el callback del campo de búsqueda y al borrar el historial. Solo se encontró un panel de historial construido en la ventana principal; no hay evidencia de mezcla actual entre paneles, pero el valor global es redundante frente al propio `GtkEntry`.
- **Decisión de implementación:** no crear todavía una clase/controlador genérico para todas las ventanas. Primera corrección acotada: añadir al `TabCreationContext` una referencia opcional a la tira personalizada propietaria (o su `WeakRef`), capturar esa referencia débil en `append_tab` y refrescar solo cuando exista. La ventana principal y `BrowserController` suministran su tira; las ventanas secundarias suministran `None` porque usan `AdwTabBar`. Propagar el mismo contexto en la creación de popups.
- En una corrección separada y pequeña, eliminar `HISTORY_FILTER` y usar el texto del `GtkEntry` como fuente de verdad de `refresh_history_list`. No añadir estado compartido nuevo.
- Posponer el registro de ventanas hasta que exista una necesidad funcional concreta de enrutar aperturas externas o coordinar cierre/limpieza entre ventanas. No introducir una abstracción solo para imitar Epiphany.
- Archivos previstos para la corrección de la tira: `src/main.rs`, `src/ui/browser_controller.rs` y `src/ui/popup.rs` (este último solo si el contexto requiere propagación explícita). El filtro del historial se limita a `src/main.rs`. Antes de editar, enumerar y revisar todos los constructores de `TabCreationContext`.
- Estado: investigación y revisión estática únicamente; no se modificó código funcional ni se ejecutaron `cargo fmt/check/test/run` o Actions.


### 02-01-2027 — Corrección de estado UI global tras estudiar Epiphany

- Punto de partida: commit documental `04ed9c26990aa34ce62a3e79990dc3b56c36aa2c` (comparación con `EphyWindow`/`EphyTabView`).
- Archivos modificados: `src/main.rs`, `src/ui/browser_controller.rs` y `src/ui/popup.rs`; ambos planes se actualizan en este commit.
- `CUSTOM_TAB_STRIP` deja de ser un `thread_local!`. `TabCreationContext` recibe una referencia débil opcional a la tira personalizada propietaria; `append_tab` captura esa referencia y solo refresca esa tira. La ventana secundaria, que utiliza `AdwTabBar`, pasa `None`. `BrowserController` retiene la referencia débil de la tira principal y el flujo de popups la propaga.
- `HISTORY_FILTER` se elimina. `refresh_history_list` recibe el texto actual del campo de búsqueda; al abrir el popover se lee ese mismo `GtkEntry` y al limpiar historial se refresca con consulta vacía.
- Revisión estática de la transformación: se actualizaron los siete literales de `TabCreationContext` en `main.rs`, el contexto del controlador y el contexto anidado de popups; no quedan referencias a `CUSTOM_TAB_STRIP` ni `HISTORY_FILTER`.
- No se ejecutaron `cargo fmt`, `cargo check`, `cargo test`, `cargo run` ni GitHub Actions. Se requiere validación local antes de considerar el cambio verificado.
- `main`, el respaldo, el PR #4 y el árbol local permanecen intactos.


## 02-01-2027 — Investigación de Brave Shields y selección de arquitectura

- HEAD de partida verificado: `9aea18fc3f20b8ae42c6be683bbdadc8e3b9f0f4` en `work/kalsit-consolidacion-2027`. Se leyeron Plan 1, Plan 2 y `docs/adblocking.md` antes de continuar.
- Inspeccionado el estado existente: `profile::create_persistent_session` y `create_ephemeral_session` activan ITP de WebKit; `ThreatRuntime`/`threat_guard` clasifican destinos peligrosos con una lista local. Esto último no es filtrado de anuncios ni interceptación de cada recurso.
- Consultado el repositorio oficial `brave/adblock-rust`: el crate independiente `adblock` está en Rust, versión upstream 0.14.0, edición 2024 y MPL-2.0. Expone parsing/matching y conversión a reglas de content-blocking. La licencia permite reutilización con obligaciones de avisos y disponibilidad de código fuente cubierto; no autoriza a redistribuir automáticamente listas de terceros.
- Revisada la capa Shields como conjunto de funciones, no como una biblioteca única. La UI/gestión por sitio y varias protecciones de Brave dependen de servicios e integración propios del navegador/Chromium; no se trasladarán a Kalsit. Se reutilizaría el motor Rust y se implementaría la política/UI propia.
- Se confirma la dirección técnica ya registrada en `docs/adblocking.md`: `adblock-rust` → content-blocking JSON → `WebKitUserContentFilterStore`/`UserContentManager`. La ruta `WebKitWebProcessExtension` no se elige como primera implementación: el binding auditado presenta una discrepancia de nullability y el callback no entrega contexto suficiente para clasificar correctamente todos los recursos.
- Protección a separar por capas: (1) anuncios/rastreadores mediante filtros, (2) cookies/almacenamiento mediante ITP y APIs WebKit, (3) fingerprinting como investigación aparte, (4) phishing mediante el ThreatRuntime ya existente. No duplicar ITP ni el feed antiphishing.
- **Archivos modificados en esta tanda:** `docs/adblocking.md`, `docs/KALSIT-PLAN.md` y `docs/KALSIT-PLAN-2.md`. Sin cambios funcionales ni dependencias añadidas.
- Siguiente paso: crear un spike aislado y determinista para comprobar conversión y aplicación real en WebKitGTK 2.54.5, con fixture local de bloqueo, excepción, documento y cosmético. Mantener el runtime normal de Kalsit intacto hasta superar esa prueba.
- No se ejecutaron `cargo fmt`, `cargo check`, `cargo test`, `cargo run` ni Actions. `main`, el respaldo, PR #4 y el árbol local permanecen intactos.


## 02-01-2027 — Spike aislado de adblock-rust + WebKitGTK

- HEAD de partida verificado: `2f6c8bcd1f4fa2d9af475a01a250025b0722ae27` en `work/kalsit-consolidacion-2027`. Se leyeron Plan 1, Plan 2 y `docs/adblocking.md` antes de editar.
- Confirmación estática de APIs contra `adblock 0.14.0` y `webkit6 0.6.1`: `FilterSet::new(true)`, `add_filter_list`, `into_content_blocking` (feature `content-blocking`), `UserContentFilterStore::new/save_future/load_future` y `UserContentManager::add_filter`.
- Archivos nuevos: `experiments/adblock-webkit-spike/Cargo.toml`, `src/main.rs` y `README.md`. El experimento mantiene las dependencias fuera del `Cargo.toml` y `Cargo.lock` raíz.
- La fixture usa exclusivamente un servidor HTTP de loopback. La regla de host bloquea recursos, el conversor añade la excepción de documento principal, dos excepciones permiten `/allowed.js` y `/result`, y una regla cosmética oculta `.ad-slot`. La página informa el estilo calculado al servidor para comprobar el filtro cosmético desde fuera del DOM.
- Criterio PASS esperado: `/index.html` y `/allowed.js` aparecen en el registro; `/blocked.js` no aparece; el navegador solicita `/result?display=none`. Cualquier resultado incompleto se muestra como tal en la ventana.
- No se modificó el navegador principal ni sus dependencias; no se añadió una lista externa ni se realiza tráfico fuera de `127.0.0.1`.
- La prueba está escrita, pero **no se ejecutó**: no afirmar compatibilidad funcional hasta que el usuario la corra en Debian 13/WebKitGTK 2.54.5.
- Decisión UI registrada por petición del usuario: añadir más adelante el acceso/panel de Protección del sitio junto a la barra de direcciones y reutilizar `kalsit-dragon.svg` como marca visual; no copiar el diseño de Brave. No se modifica la UI todavía.
- No se ejecutaron `cargo fmt/check/test/run` ni Actions. `main`, el respaldo, PR #4 y el árbol local permanecen intactos.
- Siguiente paso: ejecutar el spike localmente, corregir según el resultado y solo después decidir si se aprueba el motor y se diseña el panel de protección.


## 02-01-2027 — Preparación de GitHub Actions para el spike

- Se confirmó en el historial que el workflow CI existente tuvo ejecuciones exitosas el 1 de enero de 2027. El repositorio es público y el workflow usa un runner estándar GitHub-hosted, que GitHub documenta como gratuito e independiente de la cuota mensual de minutos.
- El CI existente no cubría la rama de consolidación; además, su workflow principal ignora cambios documentales y solo ejecuta en `main` y `fix/compilacion`.
- Se añadió `.github/workflows/adblock-spike.yml`, limitado a cambios del experimento en `work/kalsit-consolidacion-2027`. Usa Debian Trixie, WebKitGTK 6.0, GTK4 y Xvfb para compilar y ejecutar la fixture local sin pantalla física.
- Se ajustó el spike para devolver código de salida distinto de cero si falla la conversión, la carga del filtro o cualquiera de las cuatro comprobaciones; termina normalmente tras PASS para que CI no quede colgado.
- El commit que incorpora este workflow debe disparar la ejecución automáticamente. El resultado todavía no se conoce en el momento de registrar este cambio.
- El workflow no ejecuta el CI completo del navegador ni modifica `main`, el respaldo o PR #4. No se ejecuta nada en el árbol local.


## 02-01-2027 — Corrección tras primer CI del spike

- Primera ejecución `53331955714` falló durante `cargo build`, antes de ejecutar la fixture.
- Diagnóstico del log: `webkit6 0.6.1` genera referencias a `gtk::Accessible`, tipo que gtk-rs solo exporta con la feature `v4_10`; el spike no habilitaba esa feature en su dependencia GTK.
- El navegador principal ya solicita `gtk4/v4_10`; se alineó el spike con esa configuración sin modificar dependencias principales.
- El fallo coincide con un problema documentado en el empaquetado de `webkit6 0.6.1`, que se corrige solicitando `gtk4/v4_10` explícitamente.
- La corrección dispara una nueva ejecución del workflow. No considerar validado el motor hasta que compile y pase la fixture de red/cosmética.


## 02-01-2027 — Segundo resultado CI y corrección del entorno

- HEAD de partida: `c7d79c60c981ceb01be758a8719c0c58502258e1` en `work/kalsit-consolidacion-2027`.
- Segunda ejecución del workflow: `53332264902`. La compilación del spike terminó correctamente (`cargo build`, perfil dev).
- La prueba funcional no llegó a iniciar WebKit: `xvfb-run: error: xauth command not found` (exit code 3). Es una dependencia del entorno virtual de pantalla, no un fallo de `adblock-rust`, de la conversión ni de WebKitGTK.
- Corrección acotada: añadir el paquete Debian `xauth` a las dependencias del workflow. No se modifica el código del spike ni el `Cargo.toml` principal.
- Se permite este CI puntual porque el usuario autorizó probar el spike en GitHub Actions; no convierte Actions en dependencia general del proyecto.
- Resultado funcional: aún no probado. La siguiente ejecución debe demostrar carga del documento, bloqueo de `/blocked.js`, excepción de `/allowed.js` y ocultación cosmética comprobada por `/result?display=none`.
- Sin cambios en `main`, respaldo, PR #4 ni árbol local.


## 02-01-2027 — Tercera ejecución CI: primer fallo funcional

- Ejecución `53332807788`, commit probado `9fec1a7409e32e4bea4ca8dc7027b3c50e191406`: instalación, compilación y arranque de WebKit/Xvfb correctos.
- El servidor local solo registró `/index.html`; no recibió `/allowed.js`, `/blocked.js` ni `/result?display=none`. La fixture terminó con código 1 por resultado incompleto. Por tanto, el documento principal sí navegó, pero aún no se validó el bloqueo ni la excepción ni el filtro cosmético.
- Diagnóstico del patrón: el servidor usa un puerto loopback efímero. Las excepciones `@@||127.0.0.1^/allowed.js` y `@@||127.0.0.1^/result` exigían que la ruta siguiera inmediatamente al separador; en la URL real aparece `:<puerto>/`. El bloqueo de host sí alcanzaba esos recursos, por lo que también bloqueaba los recursos que debían quedar exceptuados.
- Corrección experimental: cambiar las excepciones a `@@||127.0.0.1^*/allowed.js` y `@@||127.0.0.1^*/result`, permitiendo consumir el puerto dinámico entre el separador y la ruta sin exceptuar `/blocked.js`.
- Esto es un defecto de la fixture/reglas de excepción, no evidencia de que WebKit ignore las excepciones en general. La corrección debe probarse en una nueva ejecución antes de afirmarlo.
- Próximo criterio: registrar `/index.html`, `/allowed.js` y `/result?display=none`; `/blocked.js` debe permanecer ausente. Si vuelve a fallar, inspeccionar el JSON convertido y los eventos de carga/errores JavaScript antes de tocar la integración.
- Sin cambios en el runtime del navegador, dependencia raíz, `main`, respaldo, PR #4 ni árbol local.


## 02-01-2027 — Cuarta ejecución CI: diagnóstico de conversión pendiente

- Ejecución `53333281780`, commit probado `2bee96a885e832537d734b2d1b56da30d7749319`: instalación de Debian Trixie, compilación del spike y arranque de WebKit/Xvfb correctos.
- La fixture volvió a registrar únicamente `/index.html`. No recibió `/allowed.js`, `/blocked.js` ni `/result?display=none`; por tanto, la corrección anterior del patrón de puerto no fue suficiente y la hipótesis no se considera confirmada.
- No se debe concluir aún que las excepciones de adblock-rust o WebKit estén rotas: el resultado también puede deberse a la forma exacta del JSON convertido o a un problema de ejecución/carga de scripts.
- Siguiente cambio acotado: imprimir en CI las líneas que el conversor declara convertidas y el JSON serializado que se guarda en WebKit. Después revisar el resultado antes de modificar patrones, añadir reglas o tocar el runtime del navegador.
- El motor sigue sin aprobarse; no se modifica el `Cargo.toml` raíz, la UI, `main`, el respaldo, PR #4 ni el árbol local.


## 02-01-2027 — Quinta ejecución CI: hallazgo en las excepciones

- Ejecución `53334933675`, commit `f7b70220ad8942facc62418fc55e5306907e238e`: compilación correcta; fixture fallida, solo se registró `/index.html`.
- El JSON de WebKit mostró que las reglas con `^*` generan expresiones como `127\\.0\\.0\\.1\\^.*/allowed\\.js`: el conversor escapa el caret como literal, por lo que no coincide con la URL real que contiene `:<puerto>`.
- Corrección experimental: usar `@@||127.0.0.1:*/*allowed.js` y `@@||127.0.0.1:*/*result*`, expresando el separador de puerto con `:` literal y el puerto/ruta con comodines. No se asume que funciona hasta inspeccionar el JSON nuevo y observar la fixture.
- Mantener la prueba aislada. Sin cambios en el runtime, `Cargo.toml` raíz, UI, `main`, respaldo, PR #4 ni árbol local.


## 02-01-2027 — Corrección de discrepancia entre documentación y fixture

- HEAD inspeccionado: `3d2ac37c014f7e7438d420b0a3cdbf0710a7be0a`. La ejecución `53335393139` seguía en compilación durante la inspección.
- Se detectó que el commit anterior registró los patrones explícitos de puerto en la documentación, pero `src/main.rs` conservaba las reglas antiguas `@@||127.0.0.1^*/allowed.js` y `@@||127.0.0.1^*/result`, incluso en la lista de líneas requeridas. Por tanto, no podía probar la hipótesis descrita en los documentos.
- Corrección aplicada en `FILTER_LIST` y `required`: `@@||127.0.0.1:*/*allowed.js` y `@@||127.0.0.1:*/*result*`. La siguiente CI será la primera que ejecute realmente esos patrones.
- No se cambia el motor, la conversión, la UI ni las dependencias del navegador. La prueba sigue aislada y el backend no está aprobado.


## 02-01-2027 — Resultado de la ejecución con código desincronizado

- La ejecución `53335393139` terminó en fallo, pero no llegó a ejecutar la fixture WebKit: `compile_fixture_rules` rechazó las excepciones porque `converted_lines` ya no contenía las reglas antiguas `^*` que la comprobación `required` todavía exigía.
- Esto confirma la discrepancia código/documentación detectada en la revisión; no aporta evidencia sobre si los patrones explícitos de puerto funcionan.
- Commit `c02a8b5ee1917d50d29f32d8a7b5faa0225f9019` corrige ambos lugares (`FILTER_LIST` y `required`) con los patrones explícitos. La ejecución `53335738774` es la primera que compila y ejecuta esa versión corregida; su resultado queda pendiente.
- No se integra el motor ni se toca el runtime/UI principal. El panel de Protección del sitio sigue aplazado hasta validar el backend.

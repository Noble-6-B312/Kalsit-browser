# WebKitGTK 6.0: modelo de sesiones para pestañas

Estado: modelo de arquitectura documentado y primer spike de integración escrito con las bindings Rust `webkit6 0.6.1`. El código todavía no está compilado ni probado en ejecución.

## Cambio de API que condiciona el diseño

WebKitGTK 6.0 trasladó la gestión de red desde las APIs antiguas de `WebContext` / `WebsiteDataManager` a `NetworkSession`.

- Existe una sesión persistente global por defecto.
- Se pueden crear sesiones persistentes explícitas con `NetworkSession::new(...)`.
- Se pueden crear sesiones efímeras con `NetworkSession::new_ephemeral()`.
- Varias `WebView` pueden compartir el mismo objeto `NetworkSession`.
- La sesión se asigna a la vista durante su construcción; en las bindings Rust actuales se expone el constructor builder de `WebView` y su propiedad `network_session`.
- La señal `download-started` se escucha en `NetworkSession`, no en `WebContext`.

No se debe aplicar a WebKitGTK 6.0 un diseño basado en constructores o señales eliminados de versiones anteriores.

## Política propuesta para Caldris

### Navegación normal

1. Crear una única sesión persistente normal para el perfil del navegador.
2. Mantenerla en el controlador de ventana o en un propietario de perfil de vida más larga que todas las pestañas.
3. Construir cada nueva WebView normal con exactamente esa sesión compartida.
4. No crear una sesión persistente independiente por pestaña: dividiría cookies y otros datos que normalmente deben compartirse entre pestañas.
5. Definir directorios persistentes de datos y caché mediante ubicaciones XDG antes de escribir código de producción. No fijar rutas personales ni asumir que el directorio de trabajo es una ubicación válida.

### Navegación privada (futura)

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

## Modelo de procesos y aislamiento

WebKitGTK 6.0 mantiene el sandbox del proceso web obligatorio y el cambio de proceso entre sitios cruzados también es obligatorio. No asumir que una pestaña equivale a un proceso web exclusivo ni que compartir una NetworkSession implica compartir un único proceso web.

Caldris debe tratar cada WebView como identidad de pestaña y dejar que WebKit administre sus procesos. La interfaz debe tolerar que el proceso web asociado a una vista sea reemplazado durante navegación entre orígenes.

## Eventos y estado de la interfaz

Cada señal de una WebView debe actualizar primero el estado de su propia pestaña. Solo después puede reflejarse en la barra compartida si esa pestaña sigue seleccionada.

La selección activa es la única fuente para:
- Dirección visible.
- Título de la pestaña.
- Atrás / adelante.
- Recargar / detener.
- Estado de carga y errores.

Los eventos de pestañas en segundo plano pueden actualizar su propio título, URI o estado, pero nunca deben sobrescribir la barra de dirección, botones o estado de la pestaña activa.

Los callbacks deben quedar invalidados o desconectados al destruir la pestaña. La mera comprobación de que una WebView sigue viva no basta: también hay que verificar que su página continúa asociada al controlador y que sigue seleccionada antes de tocar controles compartidos.

## Spike de integración WebKit

Existe ahora `experiments/webkit-tabs-spike/`, aislado del Cargo principal. Su código:

- Crea una `NetworkSession::new(None, None)` persistente por ventana de prueba.
- Construye cada WebView con esa misma sesión.
- Crea una WebView independiente por pestaña.
- Usa una página inicial HTML local para evitar solicitudes de red automáticas.
- Mantiene la relación pestaña/WebView en un registro propio.
- Sincroniza dirección y controles desde la vista seleccionada.
- Ignora para la barra compartida los eventos de carga de pestañas inactivas.
- Incluye atrás, adelante, recargar, detener, nueva pestaña, cierre y reemplazo de la última pestaña.

La sesión usa directorios predeterminados de WebKit solo para este experimento. No es todavía la política de almacenamiento de producción: las rutas XDG y la separación de perfiles siguen pendientes. La barra de dirección del spike acepta direcciones HTTP/HTTPS, no búsquedas.

El spike es revisión estática, no una prueba de compilación ni de ejecución. Aún deben validarse cambios rápidos de pestaña durante carga, cierre mientras navega, reordenamiento, restauración del estado visible y comportamiento en KDE.

## Política para nuevas ventanas y enlaces

La integración no debe ignorar silenciosamente solicitudes `target=_blank` o de nueva ventana. Antes de habilitarlas, definir y probar una política que cree una pestaña adjunta al controlador y devuelva la WebView esperada por WebKit. No crear una WebView huérfana ni cargar una vista que nunca se inserta en la interfaz.

## Fuentes primarias consultadas

- Guía oficial de migración WebKitGTK 6.0: https://github.com/WebKit/WebKit/blob/main/Source/WebKit/gtk/migrating-to-webkitgtk-6.0.md
- Binding Rust WebView: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- Binding Rust NetworkSession: https://docs.rs/webkit6/0.6.1/webkit6/struct.NetworkSession.html

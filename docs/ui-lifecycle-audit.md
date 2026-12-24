# Auditoría estática del ciclo de vida de widgets

Estado: revisión de código fuente; no equivale a compilación ni a prueba en ejecución.

## Hallazgo corregido en la aplicación principal

En `src/main.rs`, el callback del botón «Borrar historial» retenía una referencia fuerte al contenedor que era propietario del propio botón. Eso formaba un ciclo de referencias GTK:

`contenedor de historial → botón → callback → contenedor de historial`

El callback ahora conserva referencias débiles al contenedor, a la vista WebKit y al stack. Si alguno ya no existe, termina sin actuar.

## Hallazgo corregido en el spike WebKit

El primer diseño de `experiments/webkit-tabs-spike/` capturaba los controles compartidos de la ventana dentro de señales de WebView y del botón de cierre. Como la ventana posee el notebook, el notebook posee las páginas y cada página posee su WebView, una señal podía cerrar el ciclo:

`ventana/notebook → página → WebView → callback → controles de ventana`

Los controles compartidos ahora se conservan como `glib::WeakRef`. Los callbacks solo los actualizan si todavía existen. La etiqueta de pestaña también se actualiza mediante referencia débil. Esto elimina la ruta de retención fuerte identificada en la revisión estática.

## Terminación del proceso web

WebKit expone `WebView::web-process-terminated` con una razón de terminación. El spike ahora registra ese estado por pestaña y muestra un mensaje solo si esa pestaña está seleccionada.

Política deliberada:
- No recargar automáticamente después de una terminación inesperada.
- No descartar silenciosamente el estado de la página ni asumir que un formulario puede recuperarse.
- Mantener la pestaña y su dirección visibles.
- Permitir un intento explícito de recarga desde el control existente.
- Limpiar el estado de fallo al iniciar una navegación o recarga solicitada por el usuario.

Las razones conocidas en la binding son `Crashed`, `ExceededMemoryLimit` y `TerminatedByApi`; el enum es no exhaustivo y el código registra el valor con Debug para no asumir que solo existen esas variantes.

## Errores ordinarios de navegación en el spike WebKit

El spike ahora escucha WebView::load-failed y guarda el mensaje junto con la URI fallida en el estado de la pestaña correspondiente. La barra compartida solo cambia si esa pestaña sigue seleccionada. El callback devuelve false para permitir que WebKit conserve su página de error predeterminada; el texto de estado se presenta mediante GtkLabel, no como HTML. El error se limpia al comenzar otra navegación o al solicitar una recarga.

Esto es independiente de web-process-terminated: una carga fallida no implica necesariamente que el proceso web haya terminado.

## Spike aislado de ventanas nuevas y cierre

Se creó experiments/webkit-popup-spike/ para probar el contrato de WebKit sin modificar la app principal. El handler create devuelve una nueva WebView construida con related_view(source_view). Su página GTK queda adjunta al notebook pero oculta hasta ready-to-show; entonces se muestra y selecciona.

La propiedad related-view es construct-only. No se debe reemplazar por una WebView normal con solo la misma NetworkSession: la relación con la vista origen también importa para el modelo de procesos de WebKit. Los callbacks de ready-to-show conservan referencias débiles a la página y al notebook.

El spike ahora instala un botón de cierre en cada etiqueta de pestaña y escucha WebView::close. Ambos caminos llaman a la misma rutina: localizar la página, quitarla del notebook y, si era la última, crear una pestaña normal nueva. Los callbacks guardan referencias débiles al notebook y a la página; la sesión compartida se conserva explícitamente para crear el reemplazo. La prueba local incluye un botón que abre about:blank y solicita window.close() después de 1,5 segundos.

Pendiente de validación: probar varias solicitudes simultáneas, cerrar la ventana durante la preparación, verificar target=_blank y window.open(), comprobar el cierre por script y asegurar que no aparece una ventana GTK independiente. También faltan propiedades de tamaño/posición, diálogos y límites de creación abusiva.

## Otros comportamientos revisados

### GTK puro: `experiments/gtk-notebook-spike/`

- Cada botón de cierre conserva referencias débiles al notebook y a su página.
- Antes de quitar una página se vuelve a consultar su índice actual; no se reutiliza un índice que pudo cambiar al reordenar pestañas.
- La política de última pestaña crea una página nativa nueva cuando el contador queda en cero.

### Libadwaita: `experiments/tab-widget-spike/`

- El handler personalizado confirma el cierre con `close_page_finish(page, true)` y detiene la propagación.
- La creación de una nueva página al llegar a cero debe validarse con cierres repetidos y rápidos.

## Pendiente de validación local

- Compilar los tres spikes con las versiones fijadas en sus manifiestos.
- Probar clics rápidos en cerrar, cerrar una pestaña tras reordenar y cerrar repetidamente hasta llegar a la última.
- Navegar en dos pestañas y cambiar de selección mientras ambas cargan.
- Cerrar una pestaña durante navegación y comprobar que las restantes continúan.
- Provocar una terminación del proceso web en entorno de prueba y verificar que el aviso queda asociado a la pestaña correcta y que la recarga manual funciona.
- Verificar foco de teclado, accesibilidad, tema GTK en KDE Plasma y comportamiento con muchas pestañas.

No se declara resuelto ningún riesgo de ejecución a partir de esta revisión.

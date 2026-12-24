# Auditoría estática del ciclo de vida de widgets

Estado: revisión de código fuente; no equivale a compilación ni a prueba en ejecución.

## Hallazgo corregido

En `src/main.rs`, el callback del botón «Borrar historial» retenía una referencia fuerte al contenedor que era propietario del propio botón. Eso formaba un ciclo de referencias GTK:

`contenedor de historial → botón → callback → contenedor de historial`

El callback ahora conserva referencias débiles al contenedor, a la vista WebKit y al stack. Si alguno ya no existe, termina sin actuar. La lista sigue reconstruyéndose después de borrar el historial.

## Revisión de los prototipos de pestañas

### GTK puro: `experiments/gtk-notebook-spike/`

- La página se hace visible antes de insertarse en GtkNotebook; GTK documenta que una página no visible no puede seleccionarse con normalidad.
- Cada botón de cierre conserva referencias débiles al notebook y a su página, evitando que el callback prolongue su vida.
- Antes de quitar una página se vuelve a consultar su índice actual; esto evita depender de un índice que pudo cambiar al reordenar pestañas.
- La política de última pestaña se aplica después de `remove_page`: se crea una página nativa nueva cuando el contador queda en cero.
- Las pestañas se pueden reordenar y la barra es desplazable.

### Libadwaita: `experiments/tab-widget-spike/`

- El handler personalizado confirma el cierre con `close_page_finish(page, true)` y detiene la propagación para que el handler por defecto no procese la misma solicitud.
- La API permite completar el cierre dentro del handler; también permite diferirlo para comprobaciones asíncronas.
- El reemplazo de última pestaña observa el contador y solo crea una página cuando llega a cero.
- La creación de esa página vuelve a cambiar el contador, pero la condición de cero deja de cumplirse. Aun así, el comportamiento debe validarse en ejecución con cierres repetidos y rápidos.

## Pendiente de validación

- Compilar ambos spikes con las versiones fijadas en sus manifiestos.
- Probar clics rápidos en cerrar, cerrar la pestaña seleccionada tras reordenar, y cerrar repetidamente hasta llegar a la última.
- Verificar foco de teclado, accesibilidad, tema GTK en KDE Plasma y comportamiento con muchas pestañas.
- Al integrar WebKit, comprobar que cada callback de una pestaña se invalida o se desconecta al cerrarla y que una pestaña en segundo plano no actualiza la barra de la pestaña activa.

No se declara resuelto ningún riesgo de ejecución a partir de esta revisión estática.

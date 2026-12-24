# Caldris WebKit tab integration spike

Experimento aislado que conecta `GtkNotebook` con una `WebView` real por pestaña y comparte una sola `NetworkSession` persistente entre todas las pestañas normales.

## Dependencias en Debian 13

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev
```

Desde la raíz del repositorio:

```sh
cargo run --manifest-path experiments/webkit-tabs-spike/Cargo.toml
```

## Qué intenta comprobar

- Cada pestaña contiene una WebView independiente.
- Todas las WebView reciben la misma NetworkSession persistente.
- La sesión vive por encima de las pestañas y no se crea una sesión nueva al abrir cada una.
- Dirección, título y controles se sincronizan con la pestaña seleccionada.
- Los eventos de carga de una pestaña no seleccionada no deben sobrescribir el estado visible.
- Cerrar una pestaña no debe cerrar las demás; cerrar la última crea una pestaña nueva.
- La barra de pestañas se puede reordenar.

La página inicial se carga desde HTML local y no necesita una conexión. Para probar navegación, introduce una dirección HTTP o HTTPS. Este prototipo no incluye búsqueda, historial, descargas, ventanas emergentes, modo privado, restauración de sesión ni política de permisos.

## Estado

Código experimental revisado estáticamente. No se ha compilado ni probado en ejecución. No forma parte del Cargo principal y no modifica la aplicación de producción.

# Caldris tab widget spike

Experimento aislado para evaluar `AdwTabView` y `AdwTabBar` dentro de una aplicación GTK 4.

## Propósito

- Verificar creación, selección y cierre de páginas.
- Comprobar que la barra de pestañas refleja los títulos.
- Confirmar el cierre explícito mediante `close_page_finish`.
- Crear una nueva página nativa solo después de que el cierre de la última página haya terminado y `n_pages()` llegue a cero.
- Mantener el experimento separado de las dependencias y del código de producción del navegador.

No incluye WebKit, navegación, persistencia, sesiones, ventanas emergentes ni perfiles privados. No realiza solicitudes de red.

## Dependencias del sistema (Debian 13)

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libadwaita-1-dev
```

## Ejecutar

Desde la raíz del repositorio:

```sh
cargo run --manifest-path experiments/tab-widget-spike/Cargo.toml
```

## Validación manual pendiente

- Crear varias pestañas y seleccionar cada una.
- Cerrar una pestaña intermedia y la seleccionada.
- Cerrar la última y confirmar que aparece una nueva página de inicio.
- Repetir cierres rápidamente para detectar estados inconsistentes.
- Comprobar foco de teclado, accesibilidad y apariencia con el tema GTK de KDE Plasma.

Este código solo ha pasado una revisión estática de APIs. No se declara compilado ni probado en ejecución. La existencia del experimento no significa que Libadwaita haya sido aceptado como dependencia del navegador.

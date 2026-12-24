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

Desde este directorio:

```sh
cargo run
```

Este experimento todavía requiere validación local en Debian 13 / KDE Wayland. Su existencia no significa que Libadwaita haya sido aceptado como dependencia del navegador.

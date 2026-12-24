# Caldris GTK-only tab spike

Prototipo aislado de pestañas usando exclusivamente GTK 4 mediante GtkNotebook.

## Debian 13

```sh
sudo apt install build-essential pkg-config libgtk-4-dev
```

Desde la raíz del repositorio:

```sh
cargo run --manifest-path experiments/gtk-notebook-spike/Cargo.toml
```

## Incluye

- Crear y seleccionar pestañas.
- Cerrar desde el botón de la pestaña o desde la barra superior.
- Crear una página nativa nueva después de cerrar la última.
- Reordenar pestañas arrastrándolas.
- Desplazamiento de la barra cuando no caben todas las pestañas.

El cierre elimina primero la página; la política de última pestaña se aplica después de que remove_page termina. El prototipo no incluye WebKit ni realiza solicitudes de red.

Este es código experimental revisado estáticamente, todavía no compilado ni probado en ejecución.

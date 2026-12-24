# Caldris WebKit popup spike

Experimento aislado para comprobar el ciclo de vida de solicitudes de nueva ventana en WebKitGTK 6.0.

## Dependencias en Debian 13

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev
```

Desde la raíz del repositorio:

```sh
cargo run --manifest-path experiments/webkit-popup-spike/Cargo.toml
```

## Pruebas manuales previstas

1. Pulsar el enlace `target="_blank"`.
2. Pulsar el botón que llama a `window.open()`.
3. Abrir varias ventanas nuevas desde pestañas diferentes.
4. Comprobar que cada pestaña conserva su propio título.
5. Verificar que la nueva pestaña no aparece hasta `ready-to-show`.
6. Cerrar la ventana principal mientras hay pestañas emergentes en preparación.

Los dos enlaces de prueba apuntan a example.org y solo generan tráfico si se pulsan.

## Decisiones del experimento

- Cada nueva WebView se construye con `related_view(source_view)`, propiedad construct-only requerida por WebKit para relacionarla con la vista de origen.
- La sesión normal se comparte a través de esa relación; las pestañas creadas por el botón usan la sesión persistente explícita del experimento.
- La página GTK se adjunta al notebook pero permanece oculta hasta `ready-to-show`.
- El callback `create` devuelve la nueva WebView y no crea una ventana GTK independiente.
- Los callbacks de título y presentación usan referencias débiles a widgets para evitar ciclos de propiedad.

## Alcance y estado

No incluye permisos, descargas, diálogos JavaScript, cierre solicitado por `window.close()`, propiedades de tamaño/posición de ventana ni política de ventanas emergentes. El código está revisado estáticamente; no se ha compilado ni probado en ejecución. No forma parte del Cargo principal.

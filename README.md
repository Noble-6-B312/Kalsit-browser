# Rhovian

Navegador web de escritorio ligero y centrado en la privacidad para Linux, desarrollado con Rust, GTK 4 y WebKitGTK 6.0.

A lightweight, privacy-focused desktop web browser for Linux, built with Rust, GTK 4 and WebKitGTK 6.0.

> **Estado / Status:** prototipo técnico inicial / early technical prototype. El repositorio contiene una ventana GTK mínima, una vista WebKit y controles básicos de navegación. Todavía no se ha compilado ni probado en una sesión de escritorio.
>
> The repository contains a minimal GTK window, a WebKit view, and basic navigation controls, including a stop-loading action. It has not yet been compiled or tested on a desktop session.

## Alcance actual / Current scope

- Escritorio Linux; inicialmente Debian 13. / Linux desktop; initially Debian 13.
- Interfaz nativa GTK 4. / Native GTK 4 interface.
- WebKitGTK 6.0 como motor inicial candidato. / WebKitGTK 6.0 as the initial engine candidate.
- Campo de dirección validado, navegación atrás/adelante, recarga, detener carga y lista «Recent» con las últimas 30 direcciones de la sesión. / Validated address entry, back/forward navigation, reload, stop loading, and a “Recent” list of the last 30 addresses in the current session.
- Sin telemetría propia, cuentas obligatorias ni servicio de sincronización. / No browser-owned telemetry, mandatory account, or synchronization service.
- Sin dependencia de Chromium/Blink. / No Chromium/Blink dependency.

El motor todavía debe superar pruebas de compatibilidad antes de considerarse una decisión arquitectónica definitiva.

The engine remains subject to compatibility testing before it is treated as a final architectural decision.

## Requisitos de compilación / Build prerequisites (Debian 13)

Instala los paquetes de desarrollo nativos / Install the native development packages:

```sh
sudo apt install build-essential pkg-config libgtk-4-dev libwebkitgtk-6.0-dev
```

Instala una versión de Rust que cumpla los requisitos del proyecto y ejecuta / Install a Rust toolchain that satisfies the project requirements, then run:

```sh
cargo check
cargo run
```

El prototipo actual abre `https://example.com`. La barra normaliza dominios simples a HTTPS, acepta direcciones HTTP/HTTPS explícitas y `about:blank`, y rechaza esquemas no admitidos o credenciales incrustadas. La lista «Recent» se mantiene solo en memoria, no se guarda entre sesiones y no sustituye al historial atrás/adelante gestionado por WebKit. Las búsquedas mediante un motor de búsqueda todavía no están implementadas.

The current prototype starts at `https://example.com`. The address bar normalizes bare hostnames to HTTPS, accepts explicit HTTP/HTTPS addresses and `about:blank`, and rejects unsupported schemes or embedded credentials. Search-engine queries are not implemented yet. Esta lógica tiene pruebas unitarias escritas, pero todavía no se ha ejecutado una compilación ni las pruebas en Debian 13.

This logic has unit tests written, but neither a build nor the tests have yet been run on Debian 13.

## Principios de desarrollo / Development principles

1. Evitar responsabilidades duplicadas. / Avoid duplicated responsibilities.
2. No desviarse del propósito principal del navegador. / Do not drift away from the browser's core purpose.
3. Justificar cada dependencia y función. / Keep dependencies and features justified.
4. No presentar trabajo inexistente o sin probar como terminado. / Never present unimplemented or untested work as complete.
5. Preferir componentes maduros antes que reinventarlos. / Prefer mature components over reinventing them.
6. Comprobar la compatibilidad web antes de optimizar prematuramente. / Validate web compatibility before premature performance tuning.

## Próximas etapas / Planned milestones

1. Verificar la compilación nativa y el inicio en Debian 13 / Wayland. / Verify the native build and launch on Debian 13 / Wayland.
2. Verificar direcciones, historial de navegación, redirecciones y estado de carga. / Verify address entry, navigation history, redirects, and load-state behavior.
3. Probar compatibilidad real, reproducción multimedia, permisos y estabilidad básica. / Test real-world compatibility, media playback, permissions, and basic stability.
4. Añadir pestañas y datos persistentes solo cuando la base de una sola vista sea sólida. / Add tabs and persistent browser data only after the single-view foundation is sound.
5. Diseñar y probar las protecciones de privacidad. / Design and test privacy protections.
6. Medir rendimiento y memoria antes de optimizar. / Measure performance and memory use before optimizing.
7. Preparar paquetes Debian `.deb` reproducibles. / Package reproducible Debian `.deb` builds.

## Licencia / License

La licencia del proyecto todavía no se ha definido. No asumas que los metadatos de Cargo conceden una licencia; se debe añadir el archivo de licencia del repositorio antes de distribuirlo.

The project license has not yet been finalized. Do not assume that the Cargo manifest metadata grants a license; the repository license file must be added before distribution.

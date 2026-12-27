# Kalsit — Plan de desarrollo y estabilización

> Rama de trabajo: `ui/pestanas-propias`  
> Estado: documento vivo. Actualizarlo al cerrar cada tanda.  
> Restricción: no modificar `main` ni depender de GitHub Actions.

## Principios: las 4 D

1. **Duplicación:** reutilizar funciones maduras del proyecto y del motor WebKitGTK. No mantener dos implementaciones de la misma capacidad.
2. **Desviación:** cada cambio debe servir al objetivo de Kalsit: navegador completo, estable, seguro y eficiente. Evitar funciones decorativas y rediseños sin necesidad.
3. **Diluvio:** dividir el trabajo en tandas coherentes y revisables. No introducir cambios masivos que mezclen UI, arquitectura y comportamiento sin una razón clara.
4. **Disfraz:** no declarar una función terminada, compilada o probada sin evidencia. Distinguir siempre entre revisión estática, compilación y prueba funcional.

## Prioridad 0 — Estabilidad y compilación

- [ ] Ejecutar `cargo check` localmente y corregir todos los errores.
- [ ] Corregir warnings reales sin ocultarlos con atributos globales ni eliminar código útil.
- [ ] Ejecutar `cargo test` y resolver fallos.
- [ ] Probar `cargo run` en Debian 13 con KDE/Wayland.
- [ ] Mantener el selector de destino de descargas y los nombres/rutas elegidos por el usuario.
- [ ] Verificar concurrencia de varias descargas, cancelación, fallo y finalización.
- [ ] Revisar callbacks GTK/WebKit: ownership, ciclos de referencias y vida útil de widgets.

**Regla de aceptación:** no marcar como estable una tanda solo porque pasa el análisis estático. Registrar por separado check, tests y pruebas manuales.

## Prioridad 1 — Menú principal completo

Objetivo: cobertura funcional comparable a Firefox y Chrome, con identidad visual Kalsit (azul/violeta, compacto y coherente).

- [x] Buscador de opciones del menú.
- [x] Accesos rápidos de nueva pestaña, historial y descargas.
- [x] Zoom − / porcentaje / + y pantalla completa.
- [x] Buscar en la página y cerrar con Escape.
- [x] Imprimir.
- [x] Añadidas al menú las acciones Atrás, Adelante, Recargar y Detener; se habilitan/deshabilitan según el estado del WebView activo. Pendiente validación local de compilación y uso.
- [ ] Nueva ventana, solo si el ciclo de vida de ventanas está correctamente implementado.
- [ ] Biblioteca: marcadores, administrar marcadores, historial y descargas, sin duplicar accesos.
- [ ] Página: guardar página como, cuando el soporte WebKit y el formato estén definidos.
- [ ] Privacidad: borrar datos de navegación con selección clara de categorías y confirmación.
- [ ] Ayuda y Acerca de Kalsit.
- [ ] Mantener Salir fijo al pie.
- [ ] Filtrado del buscador: ocultar opciones no coincidentes sin romper separadores ni accesos rápidos.

No añadir cuentas, sincronización, extensiones, gestor de contraseñas ni opciones que no tengan backend funcional.

## Prioridad 2 — Menú contextual (clic derecho)

- [x] Añadir acción para abrir enlaces HTTP/HTTPS en pestaña nueva.
- [x] Añadir acción para abrir imágenes HTTP/HTTPS en pestaña nueva.
- [ ] Probar que la pestaña nueva conserva el perfil, sesión, permisos y configuración correctos.
- [ ] Completar acciones contextuales útiles según el objetivo: abrir en ventana nueva (si existe), copiar dirección del enlace, copiar imagen, guardar imagen, volver/adelante/recargar y acciones de selección.
- [ ] Conservar el menú nativo de WebKitGTK para edición, medios y funciones que el motor ya implementa.
- [ ] Mostrar acciones solo cuando el hit-test confirme que son aplicables.
- [ ] Evitar acciones duplicadas y destinos obsoletos al cerrar el menú.

## Prioridad 3 — Descargas

- [x] Indicador en la barra junto a ☰.
- [x] Estado de descarga activa y notificación al finalizar.
- [x] Estados de error/cancelación.
- [ ] Confirmar que el aviso dura aproximadamente cinco segundos sin ocultar descargas todavía activas.
- [ ] Verificar varias descargas simultáneas y orden de notificaciones.
- [ ] Verificar nombre, tamaño, abrir archivo y mostrar carpeta.
- [ ] Verificar que el diálogo de guardar respeta exactamente la ubicación y el nombre seleccionados.
- [ ] Revisar errores de permisos, rutas inexistentes y cancelación del selector.

## Prioridad 4 — Revisión de producto

- [ ] Comparar patrones maduros de Firefox, Chrome y Brave antes de implementar capacidades nuevas.
- [ ] Preferir APIs de WebKitGTK antes de duplicar funciones del motor.
- [ ] Revisar licencia, dependencias, mantenimiento, seguridad y compatibilidad antes de reutilizar código externo.
- [ ] Revisar accesibilidad, navegación por teclado, etiquetas y estados deshabilitados.
- [ ] Revisar consumo de CPU/RAM y fluidez; evitar animaciones y dependencias innecesarias.

## Registro de tandas

### Tanda UI / menú contextual / descargas
- Rama: `ui/pestanas-propias`.
- Archivos tocados en esta línea de trabajo: `src/main.rs`, `src/downloads.rs`.
- Se añadió indicador de descargas y acciones de abrir enlace/imagen en pestaña nueva.
- El usuario reportó errores de compilación E0382 y E0505 y un import sin uso. En la revisión posterior de la rama, el `Rc` se clona antes del callback, la ruta se gestiona sin moverla mientras está prestada y el import sin uso ya no aparece.
- **Compilación de esta revisión:** pendiente de ejecución local; no afirmar que está compilado.
- **Pruebas funcionales:** pendientes en Debian.

## Protocolo para cada tanda

1. Revisar el estado actual de la rama y los archivos afectados.
2. Identificar qué existe ya y qué puede reutilizarse.
3. Hacer un conjunto pequeño de cambios relacionados.
4. Revisar estáticamente errores, ownership, callbacks y estados.
5. No tocar `main`; no ejecutar GitHub Actions.
6. Informar archivos, commit, limitaciones y comandos de prueba.
7. El usuario valida localmente; incorporar el resultado al registro.

### Actualización — 2026-12-27 (resultado local del usuario y limpieza del warning)

- El usuario ejecutó `cargo check`: terminó correctamente, pero informó el warning `menu_section_label` is never used en `src/main.rs:64`.
- El usuario ejecutó `cargo test`: **123 pruebas aprobadas, 0 fallidas** (26 de biblioteca y 97 de aplicación).
- Se eliminó la función auxiliar `menu_section_label`, que tenía cero usos en el archivo revisado. Commit: `d384e37e934580f610b28d4f1fc654c6aee25571`.
- **Pendiente de verificación:** volver a ejecutar `cargo check` y `cargo test` después de este último cambio para confirmar que no quedan warnings ni regresiones.
- No hay confirmación de `cargo run` ni de pruebas manuales de GTK/WebKit.
- Se mantiene `docs/KALSIT-PLAN.md` como documento único de seguimiento para evitar dos hojas de ruta divergentes.

### Tanda — navegación en el menú y limpieza de warning (2026-12-27)

- Se eliminó `menu_section_label`, función sin referencias que causaba el único warning reportado por el usuario. Commit: `d384e37e934580f610b28d4f1fc654c6aee25571`.
- Se añadieron al menú ☰ las acciones Atrás, Adelante, Recargar y Detener. Cada acción opera sobre el WebView activo; Atrás/Adelante/Recargar/Detener se habilitan según el estado actual. Se añadieron términos al buscador del menú. Commit: `2d339dbe92c9e50009234145f5aef63161f6d91f`.
- El usuario reportó previamente `cargo check` correcto con un warning y `cargo test`: 123 aprobadas, 0 fallidas. Esos resultados son anteriores a estos dos commits.
- **No compilado ni probado localmente después de estos cambios.** Solicitar `cargo check` y `cargo test` al usuario antes de marcar la tanda como verificada.

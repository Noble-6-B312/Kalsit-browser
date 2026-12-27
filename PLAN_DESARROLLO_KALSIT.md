# Plan de desarrollo de Kalsit

Rama de trabajo: `ui/pestanas-propias`  
Repositorio: `Noble-6-B312/Kalsit-browser`

> Este documento es la referencia de alcance y seguimiento. No implica que las funciones enumeradas estén terminadas ni probadas. Actualizar su estado únicamente después de revisar el código y, para pruebas, contar con resultados reales.

## Reglas permanentes: las 4 D

1. **Duplicación:** reutilizar funciones y componentes existentes; evitar dos sistemas para la misma tarea.
2. **Desviación:** mantener el objetivo en un navegador ligero, estable, seguro y eficiente.
3. **Diluvio:** agrupar cambios relacionados y revisables; evitar modificaciones masivas o ajenas al objetivo.
4. **Disfraz:** no presentar como implementado, compilado o probado algo que no se haya verificado.

## Restricciones de trabajo

- Trabajar exclusivamente en `ui/pestanas-propias`.
- No modificar ni actualizar `main`; no fusionar ramas.
- No crear PR adicionales salvo petición expresa.
- No ejecutar ni depender de GitHub Actions.
- No cambiar el comportamiento de guardado de descargas ni ignorar la carpeta elegida por el usuario.
- Mantener la identidad visual de Kalsit; adoptar patrones maduros de Chrome, Firefox y Brave sin copiarlos ciegamente.
- Preferir las capacidades existentes de GTK4, libadwaita y WebKitGTK antes de duplicarlas.

## Estado conocido al iniciar este plan

- El usuario reportó errores de compilación en `src/downloads.rs`: E0382 (uso de un `Rc` después de moverlo a un callback) y E0505 (mover una ruta mientras estaba prestada).
- También reportó un warning por un import GIO sin uso en `src/main.rs`.
- En la versión revisada de la rama, el import GIO ya no aparece y el callback de descarga usa clones de `Rc`; la ruta de destino se clona al construir el resultado.
- Estas correcciones **no equivalen a una compilación verificada**. La compilación y las pruebas locales siguen pendientes de confirmación por el usuario.
- El menú contextual todavía necesita una auditoría funcional; en especial, “abrir enlace en otra pestaña” debe probarse en páginas reales.
- El menú principal necesita una comparación funcional más completa con Firefox y Chrome. No añadir acciones sin implementación real.

## Tanda A — Estabilización y calidad

- [ ] Ejecutar `cargo check` localmente y corregir todos los errores.
- [ ] Revisar cada warning de Rust: eliminar imports/variables innecesarios o corregir la causa; no silenciar warnings con atributos sin justificación.
- [ ] Ejecutar `cargo test` y corregir regresiones.
- [ ] Revisar callbacks GTK/WebKit: ownership de `Rc`, ciclos de referencias, widgets destruidos y señales duplicadas.
- [ ] Confirmar que las descargas mantienen el selector de destino y el nombre elegido.
- [ ] Probar descargas simultáneas, cancelación del selector, cancelación de transferencia y error real de red.
- [ ] No marcar esta tanda como completa hasta recibir resultados de compilación y pruebas.

## Tanda B — Menú principal ☰

Objetivo: cobertura útil comparable a los navegadores maduros, sin entradas ficticias.

- [ ] Inventariar acciones existentes y capacidades disponibles en WebKitGTK/GTK.
- [ ] Mantener buscador de acciones y accesos rápidos.
- [ ] Completar navegación: atrás, adelante, recargar/detener cuando corresponda.
- [ ] Completar biblioteca: marcadores, administrar marcadores, historial y descargas.
- [ ] Completar página: buscar, imprimir y guardar página cuando la API disponible lo permita.
- [ ] Completar zoom y pantalla completa con atajos coherentes.
- [ ] Revisar privacidad: borrar datos de navegación solo si el alcance y el almacenamiento están implementados correctamente.
- [ ] Mantener Acerca de y Salir.
- [ ] Usar separadores en lugar de títulos de grupo innecesarios; conservar el ancho compacto y el azul de Kalsit.
- [ ] No mostrar contraseñas, extensiones, cuenta, sincronización u otras funciones inexistentes.

## Tanda C — Menú contextual

- [ ] Auditar el menú contextual nativo y las acciones propias para no reemplazar funciones útiles de WebKitGTK.
- [ ] Corregir “Abrir enlace en una pestaña nueva” y verificar que conserva la URL correcta.
- [ ] Verificar “Abrir imagen en una pestaña nueva”.
- [ ] Evaluar acciones contextuales según el tipo de elemento: enlace, imagen, texto seleccionado, campo editable y página.
- [ ] Añadir solo acciones que tengan implementación segura y comprobable.
- [ ] Verificar pestañas en segundo plano/primer plano y el ciclo de vida al cerrar pestañas.

## Tanda D — Indicador y panel de descargas

- [ ] Indicador visible junto al botón ☰ con progreso de transferencias activas.
- [ ] Soporte de varias descargas simultáneas sin mezclar estados.
- [ ] Estado final claro: lista, fallida o cancelada.
- [ ] Aviso temporal con nombre y tamaño del archivo.
- [ ] Clic en el indicador abre el panel de descargas.
- [ ] Mantener el selector de ubicación y respetar exactamente la carpeta elegida.
- [ ] Revisar que los avisos temporales no oculten estados posteriores ni sobrevivan indebidamente al cierre de la ventana.

## Tanda E — Referencias y reutilización

- **Chrome:** organización del menú, accesos rápidos, zoom y acciones de página.
- **Firefox:** biblioteca, historial, marcadores, privacidad y gestión de datos.
- **Brave:** controles de protección por sitio solo si encajan con la arquitectura actual.
- **WebKitGTK:** preferir funciones nativas del motor para evitar duplicación.
- Antes de adaptar código externo, revisar licencia, compatibilidad, mantenimiento, dependencias y modelo de seguridad.

## Criterios de cierre

Una función solo pasa a “terminada” cuando:
1. Tiene una acción real y un comportamiento definido.
2. No duplica otra función existente.
3. Maneja errores y estados de cancelación.
4. No introduce warnings nuevos ni errores de compilación.
5. Tiene pruebas automatizadas cuando sea razonable y prueba manual cuando dependa de GTK/WebKit.
6. Se informa con claridad qué se modificó, qué se compiló y qué queda pendiente.

## Registro de cambios

| Fecha | Cambio | Estado |
|---|---|---|
| 2026-12-27 | Documento inicial de alcance y seguimiento | Plan publicado; no es una certificación de implementación |

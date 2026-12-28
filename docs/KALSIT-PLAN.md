# Kalsit — Plan maestro de desarrollo

> **Documento único de seguimiento.** Este archivo sustituye los planes anteriores de Kalsit; no mantener hojas de ruta paralelas.
>
> - Rama de trabajo: `ui/pestanas-propias`
> - Repositorio: `Noble-6-B312/Kalsit-browser`
> - Plataforma de desarrollo/prueba principal: Debian 13, KDE, Wayland.
> - Editor habitual: Zed.
> - Compilación y pruebas locales: las ejecuta el usuario.
> - Restricciones: no modificar `main`, no crear PR ni fusionar ramas sin petición expresa y no usar ni depender de GitHub Actions.

## Cómo mantener este plan

- `[x]` completado con evidencia suficiente.
- `[~]` iniciado o parcialmente implementado; falta validación o cobertura.
- `[ ]` pendiente.
- `[?]` requiere investigación o decisión antes de implementarse.
- No marcar una función como terminada solo porque existe un botón o callback.
- Actualizar este documento al cerrar cada tanda: archivos, commit, comprobaciones, limitaciones y siguiente paso.
- Cuando una decisión cambie, actualizar la sección correspondiente en lugar de conservar instrucciones contradictorias.

---

# 1. Objetivo del proyecto

Desarrollar **Kalsit**, un navegador de escritorio ligero, estable, seguro, eficiente y agradable de usar, construido en Rust con GTK4/libadwaita y WebKitGTK.

La meta no es reproducir íntegramente otro navegador ni acumular funciones. Kalsit debe aprovechar el motor y las bibliotecas existentes, ofrecer una experiencia coherente y añadir capacidades propias solo cuando tengan una utilidad clara.

Prioridades generales:

1. Estabilidad y comportamiento correcto.
2. Seguridad y privacidad.
3. Navegación y funciones esenciales completas.
4. Rendimiento y consumo razonable de recursos.
5. Interfaz clara, consistente y accesible.
6. Funciones avanzadas, solo después de revisar su viabilidad y mantenimiento.

**Principio rector: primero terminar bien lo esencial; después ampliar.**

# 2. Reglas permanentes: las 4 D

1. **Duplicación:** reutilizar lo que ya existe en Kalsit, GTK, WebKitGTK o bibliotecas adecuadas. No crear dos sistemas para la misma función.
2. **Desviación:** cada cambio debe acercar Kalsit a su objetivo. Evitar funciones decorativas, dependencias grandes sin justificación y rediseños innecesarios.
3. **Diluvio:** agrupar cambios relacionados en tandas revisables. No mezclar una reescritura visual, cambios de arquitectura y funciones nuevas sin una razón concreta.
4. **Disfraz:** no afirmar que algo está implementado, compilado, probado o estable sin evidencia. Distinguir revisión estática, compilación, pruebas automatizadas y pruebas manuales.

Reglas adicionales:

- No copiar código externo a ciegas.
- No trasladar sistemas completos que estén profundamente acoplados a otro navegador.
- No añadir botones que aparenten funcionar si no existe una acción real.
- No ocultar warnings relevantes ni resolverlos con supresiones globales.
- No introducir abstracciones vacías para funciones que todavía no tienen diseño.
- No sacrificar estabilidad por imitar una función de Chrome, Firefox o Brave.

# 3. Estado conocido del proyecto

Este estado refleja los datos comunicados y las revisiones anteriores; debe actualizarse con nuevas comprobaciones.

## Base técnica y entorno

- [x] Proyecto Rust con GTK4/libadwaita y WebKitGTK.
- [x] Rama de trabajo definida: `ui/pestanas-propias`.
- [x] Política de no tocar `main`.
- [x] Política de no depender de GitHub Actions.
- [x] El usuario realiza la compilación y las pruebas en Debian.
- [ ] Documentar con precisión las versiones efectivas de Rust, GTK, WebKitGTK y dependencias del entorno de compilación.
- [ ] Revisar dependencias directas y transitivas, licencias, mantenimiento y superficie de ataque.
- [ ] Establecer una línea base reproducible de consumo, arranque y navegación.

## Nueva pestaña e interfaz

- [x] Se creó la estructura inicial de UI separada en `src/ui/`.
- [x] La nueva pestaña fue compilada y ejecutada localmente por el usuario en una revisión anterior.
- [x] El usuario informó que `cargo check` terminó sin errores y que `cargo test` pasó 123 pruebas en aquella revisión.
- [x] El usuario confirmó que la nueva pestaña se acercaba a la maqueta visual acordada.
- [~] Revisar el recurso del dragón: se reportó que el símbolo se mezclaba visualmente con un halo de luna.
- [~] Definir y comprobar variantes del logotipo para tema claro y oscuro, sin duplicar recursos innecesariamente.
- [ ] Verificar la nueva pestaña en ambos temas y distintos tamaños de ventana.
- [ ] Revisar accesibilidad, escalado y navegación por teclado.

## Barra superior y menú

- [~] La barra superior está parcialmente separada en `src/ui/toolbar.rs`; revisar su estado actual antes de modificarla.
- [~] El menú sigue construido principalmente desde `src/main.rs`; valorar su extracción a `src/ui/menu.rs` sin cambiar comportamiento en el mismo paso.
- [ ] Resolver el recorte del menú que el usuario reportó.
- [ ] Revisar duplicaciones y cascada de reglas en `assets/kalsit-ui.css`; consolidar solo después de comprobar qué regla prevalece.
- [ ] Verificar el comportamiento visual de tema claro y oscuro.

## Verificaciones comunicadas

- El usuario informó de una ejecución de `cargo check` correcta y 123 pruebas aprobadas (26 de biblioteca y 97 de aplicación). Esos resultados corresponden a una revisión anterior y **no certifican automáticamente los commits posteriores**.
- Se eliminó una función auxiliar sin uso (`menu_section_label`) en un commit posterior.
- Se añadieron acciones de navegación al menú en una tanda posterior, pero esas modificaciones no tenían confirmación de compilación y pruebas locales en el último registro disponible.
- [ ] Solicitar y registrar una nueva ejecución de `cargo check`, `cargo test` y `cargo run` cuando la tanda actual esté lista.
- [ ] No confundir una comprobación anterior con la verificación del estado actual.

# 4. Estrategia para estudiar y reutilizar otros navegadores

Sí reutilizaremos código abierto cuando permita ahorrar trabajo de forma segura. La modularidad desigual entre navegadores es un riesgo real: muchas funciones dependen de su motor, framework, modelo de procesos, sistema de perfiles o arquitectura interna.

Por eso, la unidad de reutilización preferida será **una biblioteca, algoritmo, formato, protocolo o patrón bien delimitado**, no un subsistema completo copiado.

## Orden de preferencia

1. API nativa de WebKitGTK cuando ya resuelva correctamente la necesidad.
2. Bibliotecas independientes compatibles con Rust y con la arquitectura de Kalsit.
3. Componentes pequeños de proyectos GTK/WebKit, adaptados tras revisar sus dependencias.
4. Patrones de diseño y comportamiento de Firefox, Brave, Chrome u otros navegadores.
5. Implementaciones grandes de otros navegadores solo si se demuestra que pueden aislarse y mantenerse.

## Proyectos de referencia

### GNOME Web / Epiphany

- [ ] Revisar cómo integra WebKitGTK con GTK y GObject.
- [ ] Estudiar permisos, descargas, historial, marcadores, privacidad y extensiones.
- [ ] Identificar lógica independiente que pueda adaptarse a Rust.
- [ ] Revisar licencia, dependencias y acoplamiento de cada componente elegido.

**Uso previsto:** referencia técnica principal para patrones de integración GTK + WebKitGTK. No asumir que el código C se puede incorporar directamente a Kalsit.

### Orion para Linux

- [ ] Inspeccionar los componentes de perfiles, grupos de pestañas, bloqueo de contenido, contraseñas/autocompletado y extensiones.
- [ ] Identificar qué partes son independientes y cuáles dependen de la arquitectura interna.
- [ ] Comprobar la licencia del repositorio y la licencia individual de dependencias y componentes de terceros.
- [ ] Verificar el estado real de mantenimiento, actividad y seguridad antes de basar una función en él.

**Uso previsto:** fuente de investigación y posibles patrones/componentes. No asumir que el proyecto archivado o sus dependencias siguen mantenidos.

### Firefox

- [ ] Estudiar patrones maduros de permisos, privacidad, gestión de datos, historial, marcadores y UX.
- [ ] Buscar bibliotecas o algoritmos independientes cuando se necesite código reutilizable.
- [ ] Descartar como candidatos directos los componentes demasiado ligados a Gecko, XPCOM o servicios internos de Firefox.

**Uso previsto:** referencia de comportamiento, seguridad y experiencia de usuario; no copiar subsistemas grandes por defecto.

### Brave

- [ ] Investigar el uso de bibliotecas independientes para filtrado de anuncios y rastreadores.
- [ ] Evaluar reglas por sitio y controles de privacidad.
- [ ] Revisar licencias, dependencias y compatibilidad con WebKitGTK antes de adoptar cualquier componente.

**Uso previsto:** referencia para protección por sitio y filtrado; no replicar toda la arquitectura de Brave.

### Chromium / Chrome

- [ ] Consultar patrones de interfaz y funciones generales cuando sean útiles.
- [ ] Reutilizar únicamente soluciones independientes de Blink y de la arquitectura interna de Chromium.
- [ ] No incorporar componentes grandes del navegador solo por su popularidad.

**Uso previsto:** referencia de UX y comportamiento, no base técnica de Kalsit.

## Ficha obligatoria para cada componente externo

Antes de aprobar una reutilización, registrar:

| Criterio | Qué comprobar |
|---|---|
| Función | Qué problema concreto resuelve y qué parte se reutilizaría |
| Licencia | Licencia del proyecto, archivo y dependencias; obligaciones de atribución o distribución |
| Lenguaje | Rust, C, C++, JavaScript u otro |
| Acoplamiento | Si depende del motor, framework, procesos o servicios propios del proyecto |
| Dependencias | Tamaño, mantenimiento, transitivas y requisitos del sistema |
| Seguridad | Historial de vulnerabilidades, superficie de ataque y tratamiento de datos |
| Mantenimiento | Actividad, responsables, versiones y compatibilidad |
| Adaptación | Qué habría que modificar y cómo aislarlo |
| Decisión | Reutilizar, adaptar, tomar solo el patrón o descartar |

No incorporar una dependencia solo porque reduzca unas líneas de código. El coste de mantenimiento debe ser menor que el beneficio.

# 5. Auditoría de funciones antes de implementarlas

Primero se comprobará qué ofrece actualmente Kalsit y qué puede resolver WebKitGTK. Después se elegirá entre reutilizar, adaptar o implementar.

## Bloqueo de anuncios y rastreadores

- [?] Investigar `adblock-rust` y bibliotecas relacionadas.
- [?] Revisar las capacidades nativas de filtrado de contenido de WebKitGTK.
- [ ] Comparar compatibilidad con listas de filtros, actualización, excepciones por sitio y consumo.
- [ ] Diseñar controles transparentes para activar/desactivar protección por sitio.
- [ ] Decidir una única arquitectura de filtrado para evitar dos motores solapados.

**Dirección inicial:** priorizar una solución mantenible y compatible con WebKitGTK; no prometer paridad con Brave hasta verificar cobertura real.

## Contraseñas

- [?] Investigar integración con gestores externos, especialmente KeePassXC y Secret Service/libsecret.
- [ ] Revisar el soporte disponible en WebKitGTK y las posibilidades de autocompletado.
- [ ] Definir cómo se solicitan permisos y cómo se protege la comunicación con el gestor.
- [ ] Evaluar seguridad, bloqueo, desbloqueo, sincronización externa y recuperación.

**Dirección inicial:** preferir integrar un gestor externo seguro antes que crear un almacén propio de contraseñas. No guardar secretos en texto plano ni improvisar criptografía.

## Autocompletado de formularios

- [?] Revisar capacidades del motor y componentes independientes.
- [ ] Definir qué datos se pueden guardar, cómo se cifran y cómo se borran.
- [ ] Separar autocompletado de formularios de la gestión de contraseñas.
- [ ] Asegurar que el usuario pueda revisar, editar y desactivar los datos.

## Extensiones

- [?] Investigar los límites reales de WebKitGTK y el estado de soporte de WebExtensions.
- [ ] Revisar la implementación de Orion y Epiphany sin asumir compatibilidad directa.
- [ ] Estudiar permisos, aislamiento, instalación, actualización y desinstalación.
- [ ] Decidir si es viable una API compatible o si conviene un sistema más limitado.

**Dirección inicial:** no anunciar soporte general de extensiones hasta demostrar que existe una base segura y mantenible.

## Grupos de pestañas

- [?] Estudiar patrones de Chrome, Firefox y Orion.
- [ ] Diseñar una implementación propia y ligera si no existe una biblioteca independiente adecuada.
- [ ] Definir persistencia, restauración, colores/nombres y comportamiento al cerrar pestañas.
- [ ] Evitar que los grupos interfieran con perfiles o sesiones.

## Perfiles y sesiones

- [?] Auditar los contextos, gestores de datos y mecanismos de almacenamiento de WebKitGTK.
- [ ] Definir aislamiento de cookies, caché, permisos, historial y descargas.
- [ ] Comprobar persistencia y cierre correcto de cada perfil.
- [ ] Probar que las pestañas nuevas y ventanas mantienen el perfil esperado.

**Dirección inicial:** utilizar primero los mecanismos nativos de WebKitGTK; no crear un sistema paralelo si el motor ya ofrece el aislamiento requerido.

## Traducción

- [?] Investigar motores y bibliotecas abiertos que puedan ejecutarse localmente o integrarse sin servicio propietario obligatorio.
- [ ] Comparar calidad, tamaño, idiomas, consumo, privacidad y licencias.
- [ ] Definir claramente si la traducción es local o depende de un servicio externo.
- [ ] No enviar contenido de páginas a terceros sin consentimiento explícito.

## Importación y exportación de marcadores

- [ ] Revisar formatos comunes y parsers mantenidos.
- [ ] Soportar importación sin sobrescribir datos existentes accidentalmente.
- [ ] Validar duplicados, carpetas, caracteres y URLs.
- [ ] Probar exportación e importación de ida y vuelta.

## Otras funciones futuras

- [ ] Revisar gestor de permisos por sitio.
- [ ] Revisar limpieza selectiva de datos.
- [ ] Revisar restauración de sesiones y pestañas.
- [ ] Revisar lector PDF y funciones de medios antes de duplicar capacidades del motor.
- [ ] Revisar accesibilidad y navegación por teclado.
- [ ] Revisar traducción, compartir y sincronización solo después de evaluar privacidad, coste y mantenimiento.

# 6. Arquitectura interna: dirección, no reescritura prematura

La separación por responsabilidades es deseable, pero no se crearán módulos vacíos ni se moverá todo el código en una sola tanda.

Estructura orientativa para evaluar conforme el proyecto crezca:

- **Core:** navegación, pestañas, perfiles y relación con WebKitGTK.
- **Features:** marcadores, historial, descargas, privacidad, bloqueo de contenido, contraseñas, extensiones y traducción.
- **UI:** nueva pestaña, barra superior, menús, diálogos y ajustes.

Antes de crear un módulo:

1. identificar el código y estado existentes;
2. localizar quién lo llama y qué dependencias tiene;
3. definir una frontera clara;
4. mover o adaptar una responsabilidad cada vez;
5. mantener las llamadas y el comportamiento existentes;
6. revisar ownership, callbacks, ciclos de referencias y vida útil de widgets.

No introducir interfaces genéricas como `ContentBlockingBackend`, `PasswordStoreBackend` o `ExtensionBackend` hasta que exista una necesidad concreta y al menos una implementación real que justifique esa abstracción.

# 7. Interfaz y experiencia de usuario

## Lenguaje visual acordado

- [x] Identidad actual: Kalsit.
- [x] Interfaz oscura sobria, con superficies grises y acentos azul/violeta.
- [x] Preferencia por legibilidad, espaciado y coherencia frente a efectos decorativos.
- [ ] Comprobar que el tema claro también sea coherente y legible.
- [ ] Revisar accesibilidad, contraste, foco visible, etiquetas y tamaños.
- [ ] Evitar animaciones decorativas que afecten al rendimiento o al arranque.

## Nueva pestaña

Diseño acordado:

- Dragón de Kalsit grande, aproximadamente 100 px, a la izquierda.
- Nombre Kalsit destacado, aproximadamente 48 px, y subtítulo «Navega. Descubre. Explora.».
- Buscador de unos 52 px, lupa a la izquierda y selector de motor a la derecha.
- Accesos directos en tarjetas aproximadas de 95 × 95 px, icono de 36 px y texto de 13 px.
- Sin tarjetas promocionales.
- Mantener un diseño adaptable sin romper la distribución en ventanas pequeñas.

- [x] Primera versión integrada y probada localmente en una revisión anterior.
- [~] Corregir el recurso del dragón/halo y verificar variantes de tema.
- [ ] Validar visualmente tamaños, alineación, foco y navegación por teclado.

## Barra superior

Diseño acordado:

- Barra de pestañas compacta.
- Controles de navegación y botón Inicio.
- Barra de direcciones redondeada.
- Estrella de marcadores integrada.
- Accesos a extensiones y descargas cuando tengan backend real.
- Menú hamburguesa.
- Barra de marcadores completamente oculta cuando esté vacía.

- [ ] Auditar implementación actual y callbacks antes de modificar.
- [ ] Verificar adaptación de anchura, pestañas y foco.
- [ ] No añadir botones para funciones inexistentes.

## Menú principal

**Decisión vigente:** conservar los tres accesos grandes superiores del rediseño moderno de Chrome. No eliminarlos: forman parte de la referencia visual que se decidió imitar.

Accesos superiores:

1. Nueva pestaña.
2. Nueva ventana.
3. Nueva ventana privada/incógnito.

Resto del menú, en una vista compacta:

- Historial.
- Descargas.
- Marcadores y listas.
- Mostrar/ocultar barra de marcadores.
- Acciones de página y herramientas que tengan backend real.
- Acerca de Kalsit.
- Salir.

Herramientas previstas según backend disponible:

- Zoom −, porcentaje y +.
- Pantalla completa.
- Buscar en la página.
- Imprimir.
- Guardar página.
- Copiar enlace.
- Eliminar datos de navegación, con selección clara y confirmación.
- Búsqueda de acciones del menú.

Decisiones expresas:

- [x] Quitar **Recargar** y **Detener** del menú para evitar duplicación con la barra superior.
- [x] Mantener los tres accesos superiores de Nueva pestaña, Nueva ventana y Nueva ventana privada.
- [ ] Conservar el buscador de opciones y comprobar que filtre también los tres accesos superiores.
- [ ] Corregir el recorte del menú y comprobar que todas las opciones se puedan alcanzar.
- [ ] No añadir submenús o categorías desplegables por imitación automática; la propuesta actual es una vista compacta.
- [ ] No mostrar opciones ficticias o acciones sin backend.
- [ ] Mantener deshabilitados y claramente identificados los elementos que se decida mostrar como futuros, sin fingir que funcionan.
- [ ] No duplicar acciones que ya estén claramente disponibles en la barra superior.

Funciones que no se añadirán al menú hasta que exista implementación real y validada:

- gestor de contraseñas;
- extensiones;
- grupos de pestañas;
- Lens;
- traducción;
- transmisión;
- sincronización;
- compartir, si no existe un flujo funcional.

## Submenús y organización

- [?] Antes de una futura refactorización, estudiar cómo organizan los submenús otros navegadores y qué opciones reservan para funciones específicas.
- [ ] Usar esa investigación para decidir si alguna función de Kalsit realmente necesita submenú.
- [ ] No introducir niveles de navegación innecesarios ni rediseñar el menú sin una necesidad demostrada.

# 8. Auditoría del menú: estado conocido de acciones

La auditoría anterior de `src/main.rs` encontró estas acciones y zonas. Deben volver a contrastarse con la rama antes de tocar código:

- Nueva pestaña, Nueva ventana y Pestaña incógnito: se encontraron callbacks/controles; verificar funcionamiento actual de ventanas y privacidad.
- Historial y descargas: existen módulos y rutas de UI; verificar que cada acción abra la vista correcta.
- Zoom, pantalla completa, buscar en página e imprimir: se encontraron rutas funcionales en el código.
- Guardar página y copiar enlace: la auditoría posterior encontró callbacks reales; comprobar su comportamiento y errores.
- Eliminar datos de navegación: se encontró callback, pero debe revisarse si permite selección de categorías, confirmación y limpieza completa correcta.
- Marcadores y barra de marcadores: existe lógica en el proyecto; evitar duplicar el sistema y comprobar el estado actual.
- Búsqueda de motor: existe lógica de ajustes; decidir si su ubicación en el menú aporta algo o duplica el selector del buscador.
- Contraseñas, extensiones y otras funciones avanzadas: no había backend confirmado.

**Importante:** esta lista es una guía de auditoría previa, no una certificación del estado actual. Antes de cambiar una acción se debe inspeccionar su callback y recorrido completo.

# 9. Prioridades de ejecución

No intentar implementar todas las funciones en paralelo. Seguir este orden y revisar el plan al cerrar cada etapa.

## Etapa A — Cerrar la tanda de interfaz actual

- [ ] Revisar el estado de la rama y los archivos actuales.
- [ ] Corregir el dragón y el halo.
- [ ] Revisar el menú recortado.
- [ ] Quitar Recargar y Detener del menú, conservando sus controles en la barra superior.
- [ ] Mantener los tres accesos grandes superiores.
- [ ] Auditar callbacks de cada elemento y actualizar estados visuales.
- [ ] Revisar CSS duplicado sin eliminar reglas a ciegas.
- [ ] Entregar cambios agrupados para validación local.

## Etapa B — Estabilidad y comportamiento esencial

- [ ] Repetir `cargo check`.
- [ ] Repetir `cargo test`.
- [ ] Ejecutar `cargo run`.
- [ ] Probar navegación atrás/adelante/recargar/detener.
- [ ] Probar nueva pestaña, nueva ventana y ventana privada.
- [ ] Probar marcadores, historial y descargas.
- [ ] Probar impresión, zoom, pantalla completa y búsqueda en página.
- [ ] Probar guardar página, copiar enlace y borrar datos.
- [ ] Revisar errores de GTK/WebKit, ownership, callbacks y cierre de ventanas.
- [ ] Registrar resultados por separado; no marcar como estable sin prueba funcional.

## Etapa C — Auditoría de código reutilizable

- [ ] Auditar Epiphany y WebKitGTK para permisos, descargas, privacidad y perfiles.
- [ ] Auditar Orion por componentes y licencias, sin asumir que su código es modular.
- [ ] Auditar bibliotecas Rust de bloqueo de contenido.
- [ ] Evaluar integración de contraseñas con gestores externos.
- [ ] Revisar límites y opciones reales de extensiones.
- [ ] Elaborar matriz comparativa y decidir qué reutilizar, adaptar o descartar.
- [ ] No incorporar dependencias hasta cerrar la revisión de licencia, seguridad y mantenimiento.

## Etapa D — Privacidad y seguridad

- [ ] Auditoría de permisos por sitio.
- [ ] Limpieza selectiva de datos.
- [ ] Política de cookies y almacenamiento.
- [ ] Protección frente a contenido de rastreo, si la solución elegida supera la evaluación.
- [ ] Gestión segura de contraseñas mediante integración externa, si es viable.
- [ ] Revisión de aislamiento entre perfiles.
- [ ] Revisión de actualizaciones de listas y dependencias.
- [ ] Documentar qué datos se guardan y dónde.

## Etapa E — Funciones avanzadas

Solo después de validar la base:

- [ ] Grupos de pestañas.
- [ ] Perfiles y sesiones con aislamiento.
- [ ] Importar/exportar marcadores.
- [ ] Autocompletado.
- [ ] Traducción.
- [ ] Extensiones, si la viabilidad técnica y de seguridad queda demostrada.
- [ ] Funciones adicionales que aporten valor y no dupliquen WebKitGTK.

## Etapa F — Rendimiento, distribución y acabado

- [ ] Medir arranque, memoria, CPU y fluidez con escenarios repetibles.
- [ ] Revisar fugas, ciclos de referencias y recursos que no se liberan.
- [ ] Optimizar solo tras medir el problema.
- [ ] Estudiar una animación de inicio opcional y ligera; nunca debe retrasar el arranque.
- [ ] Preparar instalación para Debian, priorizando paquete `.deb`.
- [ ] Valorar Flatpak o AppImage después de resolver dependencias y distribución.
- [ ] Preparar documentación de instalación, permisos, privacidad y solución de problemas.

# 10. Seguridad, privacidad y licencias

- [ ] Revisar la superficie de ataque de cada función nueva.
- [ ] Validar URLs, esquemas, rutas y entradas externas.
- [ ] No ejecutar contenido de páginas en el contexto privilegiado de la aplicación.
- [ ] No exponer secretos en logs, mensajes de error o archivos de configuración sin protección.
- [ ] Evitar almacenar contraseñas o datos sensibles sin un diseño de seguridad revisado.
- [ ] Revisar licencias de dependencias directas, transitivas y código reutilizado.
- [ ] Mantener avisos de copyright y atribuciones exigidas.
- [ ] Registrar procedencia de código adaptado.
- [ ] No incorporar código abandonado o vulnerable sin una justificación y mitigación documentadas.

# 11. Protocolo de trabajo por tanda

1. Confirmar rama y estado actual del repositorio.
2. Leer los archivos implicados antes de editar.
3. Identificar la lógica existente y los callbacks reales.
4. Investigar alternativas maduras si la función lo requiere.
5. Definir alcance y criterios de aceptación.
6. Hacer cambios relacionados y limitados.
7. Revisar estáticamente errores, ownership, referencias, callbacks y estados.
8. No compilar en nombre del usuario ni afirmar que se compiló.
9. No usar GitHub Actions.
10. Entregar commit, archivos modificados, resumen, riesgos y comandos de validación local.
11. Incorporar al plan el resultado que el usuario comunique.
12. Solo entonces avanzar a la siguiente tanda.

## Comandos de validación local habituales

```bash
cargo check
cargo test
cargo run
```

Ejecutar los tres cuando el conjunto de cambios lo amerite; si una tanda requiere una prueba más específica, documentarla también.

# 12. Registro de trabajo y decisiones

## Decisiones vigentes

- Kalsit es el nombre del navegador.
- La rama activa de trabajo es `ui/pestanas-propias`.
- No modificar `main`, no abrir PR ni fusionar ramas sin autorización.
- No usar GitHub Actions.
- El usuario compila y prueba localmente en Debian.
- Reutilizar primero WebKitGTK y bibliotecas independientes.
- Estudiar Epiphany, Orion, Firefox, Brave y Chromium con criterios de compatibilidad, licencia, seguridad y mantenimiento.
- Mantener los tres accesos superiores del menú inspirados en Chrome.
- Quitar Recargar y Detener del menú porque ya están en la barra superior.
- No crear UI para funciones sin backend real.
- La propuesta actual del menú es una vista compacta; los submenús se decidirán solo después de investigar su utilidad.
- Priorizar estabilidad, privacidad, rendimiento y funciones terminadas frente a cantidad de opciones.

## Registro histórico conocido

### Nueva pestaña

- Se creó `src/ui/mod.rs` y la primera versión de `src/ui/new_tab.rs`, con integración desde `src/main.rs`.
- El usuario comunicó que `cargo check` no tuvo errores, `cargo test` aprobó 123 pruebas y `cargo run` inició correctamente en una revisión anterior.
- El usuario confirmó que el diseño visual se acercaba a la maqueta.
- Persisten observaciones visuales del dragón y su halo; no dar esa corrección por cerrada.

### Menú y descargas

- Se trabajó en `src/main.rs` y `src/downloads.rs`.
- Se añadieron indicador de descargas, estados y acciones contextuales para abrir enlaces e imágenes en pestaña nueva.
- Se reportaron errores de ownership E0382/E0505 en una revisión; se informó después de ajustes estáticos.
- Se detectó y corrigió un problema de GTK: algunos widgets se añadían a más de un padre. La corrección retiró inserciones duplicadas.
- Se eliminó `menu_section_label` por estar sin uso.
- Se añadieron acciones Atrás, Adelante, Recargar y Detener al menú en un commit posterior; **la decisión vigente ahora es retirar Recargar y Detener del menú**, manteniéndolos en la barra superior.
- Los resultados de compilación y tests comunicados anteriormente son anteriores a algunos de estos cambios. Se requiere nueva validación local.

### Historial de commits mencionados en el seguimiento

- `8269e88e7ff572639f1f4aa843b43623fd1569f8`: corrección de widgets GTK con padre duplicado.
- `d384e37e934580f610b28d4f1fc654c6aee25571`: eliminación de función auxiliar sin uso.
- `2d339dbe92c9e50009234145f5aef63161f6d91f`: acciones de navegación añadidas al menú; revisar con la decisión vigente de retirar Recargar y Detener del menú.

Los identificadores anteriores son referencias del historial compartido; confirmar el estado real de la rama antes de basar cambios en ellos.

---

# 13. Próximo paso inmediato

**Cerrar la tanda actual de interfaz y menú**, sin abrir todavía una implementación grande de funciones avanzadas:

1. Inspeccionar el estado actual de la rama.
2. Corregir el dragón/halo y el recorte del menú.
3. Mantener los tres accesos grandes superiores.
4. Quitar Recargar y Detener del menú.
5. Confirmar los callbacks y evitar opciones ficticias.
6. Entregar el cambio para que el usuario lo compile y pruebe.
7. Después iniciar la auditoría comparativa de código abierto por función, empezando por WebKitGTK/Epiphany y Orion.

**El plan es vivo:** iremos marcando, revisando y tachando tareas conforme exista evidencia. No se considera una promesa de que todas las funciones se implementarán; cada una debe superar la evaluación técnica antes de entrar en Kalsit.

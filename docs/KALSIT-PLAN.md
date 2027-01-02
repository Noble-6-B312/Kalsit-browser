# Kalsit — Plan maestro de desarrollo

> **Plan maestro vigente.** Define objetivos, arquitectura, decisiones y hoja de ruta. [Plan 2](KALSIT-PLAN-2.md) es su complemento operativo: auditorías, estado comprobado, ramas, commits y consolidación. No crear planes paralelos.
>
> - Rama de trabajo vigente: `work/kalsit-consolidacion-2027`
> - Rama de respaldo inmutable: `backup/local-kalsit-2027`
> - `main` permanece intacta; no fusionar ni eliminar ramas sin autorización.
> - Repositorio: `Noble-6-B312/Kalsit-browser`
> - Plataforma de desarrollo/prueba principal: Debian 13, KDE, Wayland.
> - Editor habitual: Zed.
> - Compilación y pruebas locales: las ejecuta el usuario.
> - Restricciones: no modificar `main`, no crear PR ni fusionar ramas sin petición expresa. GitHub Actions no es una dependencia del desarrollo; se permite CI puntual y acotado cuando el usuario lo autorice expresamente.

## Cómo mantener este plan

- `[x]` completado con evidencia suficiente.
- `[~]` iniciado o parcialmente implementado; falta validación o cobertura.
- `[ ]` pendiente.
- `[?]` requiere investigación o decisión antes de implementarse.
- No marcar una función como terminada solo porque existe un botón o callback.
- Antes de cada tanda, leer este plan y Plan 2; comprobar el estado remoto vigente y las decisiones previas.
- Actualizar ambos documentos al cerrar cada tanda: Plan 1 para decisiones/roadmap; Plan 2 para evidencia, archivos, commits, comprobaciones, limitaciones y siguiente paso.
- Marcar `[x]` lo completado con evidencia; usar `[~]` si falta validación; tachar (`~~texto~~`) o mover a historial lo obsoleto, duplicado o descartado, indicando brevemente el motivo.
- No borrar decisiones históricas útiles ni convertir inspecciones estáticas en pruebas ejecutadas.
- Cuando una decisión cambie, actualizar la sección correspondiente en lugar de conservar instrucciones contradictorias.

---

## Política permanente de investigación y reimplementación

Antes de diseñar una función, consultar este plan y Plan 2, revisar qué existe ya en Kalsit y estudiar si WebKitGTK, GTK o una biblioteca independiente resuelven la necesidad.

Cuando una función útil exista en código abierto escrito en C o C++:

1. Inspeccionar su implementación y delimitar el algoritmo o responsabilidad que interesa.
2. Revisar licencia, atribuciones, dependencias, mantenimiento, seguridad y acoplamiento con el motor/arquitectura original.
3. Preferir una reimplementación idiomática en Rust cuando sea viable y su coste de mantenimiento sea razonable.
4. Usar FFI/interoperabilidad para conservar el componente original solo cuando reescribirlo no compense y la frontera sea estable y segura.
5. Usar herramientas de traducción automática de código únicamente como ayuda; el resultado requiere revisión, pruebas y adaptación, nunca se considera Rust seguro por conversión automática.
6. Comparar comportamiento y rendimiento con casos verificables antes de dar la función por terminada.

No copiar subsistemas completos ni asumir que una versión Linux de otro navegador es compatible con Kalsit. La compatibilidad de una función se demuestra por sus dependencias y contratos, no por el lenguaje en que fue escrita.

**Referencias actuales:** Epiphany para integración GTK/WebKitGTK; Brave y adblock-rust para filtrado; Firefox para políticas de privacidad/permisos; Chromium para patrones de UX y funciones generales; Orion para estudiar límites de una arquitectura WebExtensions sobre WebKit. Son fuentes de investigación, no dependencias aprobadas automáticamente.

# 1. Objetivo del proyecto

Desarrollar **Kalsit**, un navegador de escritorio ligero, estable, seguro, eficiente y agradable de usar, construido en Rust con GTK4/libadwaita y WebKitGTK.

La meta no es reproducir íntegramente otro navegador ni acumular funciones. Kalsit debe aprovechar el motor y las bibliotecas existentes, ofrecer una experiencia coherente y añadir capacidades propias solo cuando tengan una utilidad clara.

Prioridades generales:

1. Estabilidad y comportamiento correcto.
2. Seguridad y privacidad.
3. Navegación y funciones esenciales completas.
4. Rendimiento competitivo y eficiencia de recursos: aspirar a superar a navegadores consolidados en cargas comparables, con resultados medibles.
5. Interfaz clara, consistente y accesible.
6. Funciones avanzadas, solo después de revisar su viabilidad y mantenimiento.

**Principio rector: primero conocer qué capacidades podemos construir y con qué tecnología; después diseñar e implementar la función y su interfaz.** No se debe descartar una función solo porque todavía no tenga backend en Kalsit. Se investiga su viabilidad, se decide una implementación y entonces se planifica su botón, ajustes y experiencia de usuario.

## Decisión técnica vigente — traducción (28-12-2026)

Esta sección prevalece sobre las auditorías históricas de traducción que aparecen más adelante en este documento. Los registros antiguos se conservan como historial de investigación, no como instrucciones vigentes de implementación.

- Kalsit **no reproducirá la infraestructura interna de Firefox/Gecko**: no adoptar Remote Settings, su canonicalización y cadena de firmas, sus actores/IPC, ni su catálogo, sincronización o distribución de modelos.
- Kalsit tendrá un sistema propio y acotado para catálogo, distribución, autenticidad, integridad, instalación, actualización y eliminación de modelos. Se prefiere un manifiesto versionado propio, firma detached sobre los bytes exactos del catálogo, hashes por archivo, límites estrictos, activación atómica y protección anti-rollback.
- El motor será intercambiable y no será dueño de la UI, detección de idioma, extracción/restauración DOM, ciclo de vida por pestaña ni privacidad.
- La prioridad funcional será: traducir texto seleccionado, traducir la página visible y manejar contenido dinámico. La traducción será local una vez descargados los modelos; no se enviará contenido de páginas a servicios externos sin consentimiento explícito.
- Se permite reutilizar motores y bibliotecas maduras, incluido estudiar Bergamot/Mozilla como referencia técnica, respetando licencias y atribución. No se copiará su integración de Firefox ni se asumirá que su infraestructura es necesaria.
- Candidato de prueba actual: CTranslate2 mediante el binding Rust `ct2rs`, en una prueba aislada con OPUS-MT inglés↔español, CTranslate2 4.9.2, oneDNN y GNU OpenMP. Es una hipótesis experimental, **no una selección definitiva**. La prueba debe validar conversión segura de modelos, compilación nativa, empaquetado Debian, calidad humana y consumo/latencia antes de cualquier integración.
- No añadir todavía CTranslate2, oneDNN ni otra dependencia de motor al `Cargo.toml` principal. La prueba vive en `experiments/translation-ct2rs/` y no autoriza cambios en UI o `src/main.rs`.
- La auditoría anterior de Bergamot/Remote Settings queda archivada como referencia histórica. Sus conclusiones sobre requisitos internos de Mozilla no son requisitos de Kalsit.

**Siguiente criterio de salida:** completar y evaluar la prueba aislada del motor. Si no supera calidad, rendimiento, coste de empaquetado y seguridad, comparar otro motor sin comprometer la arquitectura propia de Kalsit.

## Lenguajes y tecnologías

Kalsit no tiene que limitarse a un único lenguaje. Los navegadores reales combinan lenguajes y tecnologías según la responsabilidad de cada capa.

- **Rust:** lenguaje principal para la lógica propia de Kalsit, coordinación de funciones, estado y componentes nuevos cuando haya bibliotecas adecuadas.
- **C / GObject:** base de GTK, GLib, libadwaita y gran parte de las APIs de WebKitGTK. Se consume mediante bindings; no es necesario reescribir esas bibliotecas en Rust.
- **C++:** lenguaje de partes internas de WebKit y de proyectos como Orion Linux. Puede ser candidato para un componente aislado si la integración y el coste de mantenimiento lo justifican.
- **JavaScript:** lenguaje de páginas web y posible tecnología para extensiones, integración con DOM o componentes ejecutados dentro del entorno web. Nunca debe recibir privilegios nativos innecesarios.
- **CSS:** estilos de la interfaz y de páginas; mantener separados los estilos GTK y los estilos web.
- **Python:** posible herramienta o proceso auxiliar para tareas especializadas, prototipos o motores que no tengan bindings prácticos. Evitar exigir un entorno Python completo al usuario si existe una alternativa nativa más ligera.
- **Blueprint / XML / JSON / TOML y otros formatos:** definición de interfaces, recursos y configuración; no son sustitutos de la lógica del programa.

No añadir un lenguaje por moda ni convertir Kalsit en una colección de procesos. Cada tecnología debe tener una frontera clara, una función concreta, comunicación documentada y un coste de instalación/mantenimiento aceptable. Preferir una biblioteca integrada directamente cuando sea viable; usar procesos auxiliares solo cuando el aislamiento, la licencia o la arquitectura lo justifiquen.

La combinación exacta se decidirá por componente. Que un navegador use varios lenguajes no significa que debamos copiar toda su arquitectura.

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
- [x] Rama de trabajo vigente: `work/kalsit-consolidacion-2027` (actualizada el 02-01-2027).
- [x] Política de no tocar `main`.
- [x] Política de no depender de GitHub Actions para el desarrollo; CI puntual solo con autorización expresa del usuario.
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
- [?] Diseñar un acceso visible a **Protección del sitio** junto a la barra de direcciones y un panel contextual con el estado y controles del sitio; reutilizar como marca el SVG existente `kalsit-dragon.svg`, sin copiar la iconografía ni la UI de Brave. La implementación visual espera a que el backend de filtrado supere el spike.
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

- [x] Revisar su arquitectura general de integración WebKitGTK + GTK/GObject.
- [ ] Estudiar permisos, descargas, historial, marcadores, privacidad y extensiones.
- [ ] Identificar lógica independiente que pueda adaptarse a Rust.
- [ ] Revisar licencia, dependencias y acoplamiento de cada componente elegido.

**Uso previsto:** referencia técnica principal para patrones de integración GTK + WebKitGTK. No asumir que el código C se puede incorporar directamente a Kalsit.

### Orion para Linux

- [x] Inspeccionar la arquitectura general, el modelo de extensiones y el estado archivado del proyecto.
- [x] Identificar el fuerte acoplamiento del motor de extensiones con el core C++20, el puente WebKit y su infraestructura propia.
- [ ] Comprobar la licencia del repositorio y la licencia individual de dependencias y componentes de terceros.
- [ ] Verificar el estado real de mantenimiento, actividad y seguridad antes de basar una función en él.

**Uso previsto:** fuente de investigación y posibles patrones/componentes. No asumir que el proyecto archivado o sus dependencias siguen mantenidos.

### Firefox

- [x] Revisar a nivel general sus patrones de permisos, privacidad, perfiles y gestión de datos.
- [ ] Buscar bibliotecas o algoritmos independientes cuando se necesite código reutilizable.
- [ ] Descartar como candidatos directos los componentes demasiado ligados a Gecko, XPCOM o servicios internos de Firefox.

**Uso previsto:** referencia de comportamiento, seguridad y experiencia de usuario; no copiar subsistemas grandes por defecto.

### Brave

- [x] Investigar `adblock-rust` como biblioteca Rust independiente y confirmar su licencia MPL-2.0 y capacidades de filtrado.
- [x] Separar el motor reutilizable de la capa de producto Shields: filtros de red/cosméticos frente a controles por sitio, cookies, fingerprinting y otras protecciones específicas del navegador.
- [x] Comparar la ruta de conversión de `adblock-rust` con el filtro de contenido nativo de WebKitGTK y registrar limitaciones y riesgos de compatibilidad.
- [~] Evaluar la dependencia transitiva y realizar la prueba de integración mínima en Debian 13. CI compila y arranca WebKit. El JSON de diagnóstico reveló que `^*` se convirtió en `\\^.*` (busca un caret literal), no en una excepción para `:<puerto>`. Se cambia la fixture a excepciones con `:*` explícito para que el puerto variable quede cubierto por el comodín; pendiente verificar la expresión resultante y el comportamiento real. Todavía no se añade al `Cargo.toml` principal.
- [ ] Diseñar controles propios por sitio, contadores y gestión de listas una vez validado el backend.

**Decisión:** reutilizar el motor `adblock-rust` si supera la prueba aislada; implementar la integración y la UI de Kalsit sobre WebKitGTK. No importar Brave Core, sus componentes C++/Chromium ni afirmar paridad completa con Shields.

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

- [x] Investigar `adblock-rust` y confirmar MPL-2.0, capacidades y límites de conversión.
- [x] Revisar `WebKitUserContentFilterStore`, `UserContentFilter` y `UserContentManager` en la versión de bindings usada por Kalsit.
- [x] Elegir una única ruta inicial: `adblock-rust` convierte reglas a content-blocking JSON y WebKitGTK aplica el filtro nativo. La extensión web-process queda como alternativa bloqueada por problemas de contexto/nullability y mayor coste operativo.
- [x] Distinguir el `ThreatRuntime` antiphishing actual de la futura protección de anuncios/rastreadores; no duplicar ambos sistemas.
- [~] Comparar cobertura de listas, actualización, excepciones por sitio, reglas cosméticas y consumo mediante un spike local reproducible. Ya existe `experiments/adblock-webkit-spike/`, que convierte una fixture local con `adblock-rust 0.14.0`, la guarda/carga en WebKitGTK y comprueba documento, bloqueo, excepción y selector cosmético; falta que el usuario lo ejecute en Debian 13.
- [ ] Diseñar controles transparentes por sitio, contadores y gestión de listas cuando el backend demuestre compatibilidad.

**Decisión vigente:** `adblock-rust` es el candidato reutilizable; no añadir aún la dependencia al `Cargo.toml` principal. El spike está escrito, no validado en ejecución. No prometer paridad con Brave Shields.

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

## Extensiones — investigación y decisión provisional (29-12-2026)

### Qué ofrece cada proyecto

- **WebKitGTK:** su API `WebKitWebExtension` permite cargar una biblioteca en el proceso web, acceder al DOM y cooperar con la aplicación mediante los canales IPC de WebKit. Es una base de integración de bajo nivel, **no** una implementación automática del estándar WebExtensions de Chrome/Firefox. Deben revisarse además las APIs de contenido, permisos y ciclo de vida disponibles en la versión de WebKitGTK objetivo.
- **GNOME Web / Epiphany:** ha explorado soporte parcial de WebExtensions. La experiencia histórica del proyecto advierte que las extensiones antiguas acopladas a internals eran frágiles; su dirección preferida ha sido el estándar WebExtensions. La documentación técnica pública de la implementación parcial describe APIs como `runtime`, `storage`, `tabs`, `windows`, `downloads`, `menus` y `notifications`, pero también ausencias importantes (por ejemplo, `webRequest` en aquella implementación) y advierte que no todas las extensiones funcionarán. No tomar esa cobertura histórica como garantía de la versión actual.
- **Orion para Linux:** el repositorio abierto en octubre de 2026 documenta un motor WebExtensions propio que acepta formatos de manifiesto de Chrome y Firefox. Incluye instalación desde disco de extensiones empaquetadas y descomprimidas, gestor, permisos, botones y APIs parciales. La arquitectura separa UI GTK de un core C++20, una base SQLite y un puente WebKit propio; además usa un WebKit construido desde un submódulo. Su propio tracker API revela que varias superficies siguen siendo parciales, stubs o no despachan eventos; por ejemplo, scripting/content scripts y webRequest aparecen sin implementación efectiva y hay diferencias de soporte entre Linux y Windows. El proyecto fue archivado por Kagi en octubre de 2026. Es una referencia técnica valiosa, pero no una biblioteca pequeña ni una base lista para producción.
- **Chrome / Firefox:** sirven como referencia de UX y del modelo de permisos: permisos declarados, permisos opcionales solicitados al usarse, revisión de permisos, habilitar/deshabilitar, actualizar y desinstalar. La compatibilidad real depende de las APIs que implemente el navegador; compartir el formato de manifiesto no garantiza compatibilidad.

### Decisión provisional para Kalsit

**No integrar el motor completo de Orion ni prometer compatibilidad general con Chrome/Firefox.** Su diseño es valioso como referencia, pero su core C++20, puente RPC, modelo de perfiles, almacenamiento, WebKit modificado y runtime de extensiones forman un conjunto con alto coste de adaptación y mantenimiento para la base Rust + WebKitGTK de Kalsit.

La vía recomendada es incremental:

1. Diseñar primero un **gestor de extensiones propio de Kalsit**: catálogo local de extensiones instaladas, manifiestos validados, estado, permisos concedidos, habilitar/deshabilitar, actualizar y desinstalar. Mantener el control de archivos y rutas desde Rust.
2. Usar `WebKitWebExtension` y los mecanismos oficiales de WebKitGTK para el código que deba ejecutarse en el proceso web; no confundir esa API nativa con WebExtensions.
3. Definir una capa de compatibilidad WebExtensions pequeña y explícita, comenzando por APIs de menor riesgo y demanda demostrable (por ejemplo, `runtime`, `storage`, `tabs`, `action` y `contextMenus`). No declarar una API como soportada hasta tener pruebas de comportamiento y seguridad.
4. Mantener aislados los permisos sensibles: acceso a todos los sitios, lectura/modificación de páginas, cookies, historial, descargas, solicitudes de red, portapapeles y datos privados. Solicitar permisos opcionales en el momento de uso y mostrar origen, alcance y motivo.
5. Instalar primero desde paquetes locales verificables; un catálogo remoto requiere firma, hashes, revisión de procedencia, actualización segura y mecanismo de revocación. No descargar/ejecutar extensiones arbitrarias silenciosamente.
6. Evaluar la necesidad de APIs de interceptación de red antes de decidir compatibilidad con bloqueadores como uBlock Origin. No prometer que una extensión de Chrome o Firefox funcionará solo porque su manifiesto se pueda leer.

### Tareas pendientes

- [ ] Auditar la versión exacta de WebKitGTK usada por Kalsit y las APIs disponibles en sus bindings Rust.
- [ ] Inspeccionar en Orion los límites reales de su motor, tracker de compatibilidad, tests, licencias de terceros y dependencias del WebKit modificado.
- [ ] Contrastar la implementación de Epiphany con la versión actual del proyecto, no solo con documentación histórica.
- [ ] Elaborar matriz API por API: disponible en WebKitGTK, implementada en Orion/Epiphany, necesaria para extensiones prioritarias y coste/seguridad de adaptación.
- [ ] Elegir un primer conjunto pequeño de extensiones objetivo y probarlas de verdad antes de ampliar compatibilidad.
- [ ] Diseñar permisos, aislamiento entre perfiles/ventanas privadas, almacenamiento, firma/actualizaciones, desinstalación y recuperación ante fallos.
- [ ] Mantener visible el acceso **Extensiones**, pero desactivado hasta que exista un gestor y runtime funcionales, seguros y probados. No eliminarlo ni simular que está disponible.
- [ ] Decidir si el runtime requiere un componente separado en C/C++ o puede mantenerse con Rust + biblioteca nativa mínima; justificar cualquier puente.
- [ ] Definir política de distribución y revisión de extensiones antes de habilitar instalación desde Internet.

**Estado:** investigación documental inicial; no se ha implementado un gestor ni runtime en Kalsit.

## Grupos de pestañas

- [?] Estudiar patrones de Chrome, Firefox y Orion.
- [ ] Diseñar una implementación propia y ligera si no existe una biblioteca independiente adecuada.
- [ ] Definir persistencia, restauración, colores/nombres y comportamiento al cerrar pestañas.
- [ ] Evitar que los grupos interfieran con perfiles o sesiones.

## Perfiles y sesiones

- [?] Auditar los contextos, gestores de datos y mecanismos de almacenamiento de WebKitGTK.
- [ ] Definir aislamiento de cookies, caché, permisos, historial y descargas.- [ ] Comprobar persistencia y cierre correcto de cada perfil.- [ ] Probar que las pestañas nuevas y ventanas mantienen el perfil esperado.

**Dirección inicial:** utilizar primero los mecanismos nativos de WebKitGTK; no crear un sistema paralelo si el motor ya ofrece el aislamiento requerido.

## Traducción de páginas — auditoría prioritaria

La traducción es una capacidad deseada del navegador y debe investigarse desde el principio, no descartarse por no tener todavía un botón o backend.

Candidatos iniciales:

- **Bergamot / Firefox Translations:** motor de traducción neuronal local utilizado por Firefox. Bergamot adapta Marian NMT y expone una API WASM; requiere estudiar integración, tamaño de modelos, idiomas disponibles, licencias de código y modelos, memoria y compatibilidad fuera de Gecko.
- **Argos Translate:** motor abierto escrito en Python, con paquetes de modelos instalables y traducción local. Investigar si conviene integrarlo como biblioteca/proceso auxiliar o si su runtime y dependencias son demasiado pesados para Kalsit.
- **LibreTranslate:** API autoalojable basada en Argos Translate. Puede servir como backend opcional, pero no equivale a traducción integrada/offline por defecto; revisar AGPL-3.0, operación del servidor, privacidad y disponibilidad.
- **Otros motores locales:** investigar alternativas mantenidas y sus modelos, runtimes y licencias antes de elegir.

Tareas:

- [ ] Comparar calidad real para pares de idiomas útiles, incluido español ↔ inglés.
- [ ] Comprobar cobertura de idiomas y disponibilidad de modelos.
- [ ] Medir tamaño de descarga, almacenamiento, RAM, CPU y tiempo de traducción.
- [ ] Revisar si la traducción conserva HTML, enlaces, estructura, atributos y contenido dinámico sin romper la página.
- [ ] Estudiar detección de idioma, selección manual, exclusiones por sitio y restauración del texto original.
- [ ] Revisar licencias por separado: motor, código adaptador, modelos y datasets.
- [ ] Decidir si el modo local es la opción predeterminada y si se permite un servidor externo opcional.
- [ ] No enviar el contenido de páginas a terceros sin consentimiento explícito.
- [ ] Diseñar la UI de traducción después de seleccionar y validar un backend real.

**Dirección inicial:** priorizar traducción local y privacidad. No asumir que Bergamot puede integrarse directamente sin adaptar su capa de integración de Firefox; tampoco asumir que Argos será ligero solo por ser abierto.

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

### Estado de la extracción de runtime — 02-01-2027

- [x] Extraer la inicialización de servicios compartidos desde `main.rs` a `src/browser_runtime.rs` (sesión persistente, contexto WebKit, política de notificaciones, permisos, runtime de amenazas, ajustes e historial).
- [~] Mantener la composición de ventana y widgets GTK en `main.rs` bajo auditoría; identificar fronteras pequeñas antes de nuevas extracciones.
- [ ] Evaluar si el estado de ventana que hoy conserva `BrowserController` debe separarse del runtime compartido. No crear una abstracción `BrowserWindow` hasta demostrar que reduce acoplamiento y no duplica estado.
- [x] Extraer la ventana de Configuración y su gestión de preferencias a `src/ui/settings_window.rs`, conservando callbacks y persistencia existentes.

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

### Referencia visual aprobada: menú de Chrome compartido el 29-12-2026

La captura real compartida por el usuario es la referencia estructural principal. Kalsit debe conservar **la amplitud, jerarquía y densidad funcional** de ese menú: no reducirlo a cuatro accesos ni convertirlo en una lista mínima. La adaptación debe sentirse como Kalsit, no como una copia literal de Chrome.

Estructura objetivo:

1. **Aviso contextual superior (condicional):** una franja de seguridad/notificación cuando exista un aviso real que requiera atención. Ejemplo de referencia: contraseñas comprometidas. No mostrar contadores, alertas ni análisis de credenciales hasta que Kalsit tenga un servicio real que los respalde.
2. **Tres accesos grandes:** Nueva pestaña, Nueva ventana y Nueva ventana privada/incógnito.
3. **Sección «Tu Kalsit»:**
   - Perfil activo y selector/gestión de perfiles cuando el aislamiento de perfiles esté implementado.
   - Contraseñas y autocompletar, cuando exista una integración segura real.
   - Historial.
   - Descargas.
   - Marcadores y listas.
   - Grupos de pestañas, cuando exista backend.
   - Extensiones y permisos, cuando exista un gestor funcional.
   - Eliminar datos de navegación.
4. **Sección «Herramientas y acciones»:**
   - Control de zoom (−, porcentaje, +) y pantalla completa.
   - Imprimir.
   - Traducir, solo cuando el motor y el flujo estén integrados.
   - Buscar en esta pestaña.
   - Buscar y editar, si las funciones correspondientes existen.
   - Enviar, guardar y compartir, solo para acciones implementadas.
   - Más herramientas, para agrupar utilidades reales que no deban ocupar el primer nivel.
5. **Pie del menú:** Salir, Configuración y Ayuda. «Acerca de Kalsit» estará accesible desde Ayuda o Configuración, sin perder su contenido propio.
6. **Estado de administración:** no mostrar «Gestionado por tu organización» salvo que Kalsit implemente políticas de administración y el navegador esté realmente bajo una política activa.

### Identidad visual de Kalsit

- Mantener la jerarquía de bloques, separadores, filas, accesos superiores y controles compactos de la referencia.
- Usar el lenguaje visual existente de Kalsit: superficies oscuras sobrias, acentos azul/violeta, foco visible y espaciado coherente.
- Incorporar el símbolo/dragón de Kalsit de forma discreta en un punto de identidad (por ejemplo, cabecera o Acerca de), sin sustituir iconos funcionales por decoración.
- Adaptar nombres, iconografía, textos y detalles de interacción; no copiar logotipos, ilustraciones, marca ni textos propios de Chrome.
- Mantener el menú completo y navegable en ventanas pequeñas; permitir desplazamiento interno si hace falta, sin recortar opciones.
- El buscador debe filtrar **todas** las acciones y destinos visibles, incluidos zoom, pantalla completa, configuración, ayuda, Acerca de, perfiles y proveedores de búsqueda. Los contenedores/separadores vacíos deben desaparecer durante el filtrado.
- Los submenús se reservan para grupos que realmente necesitan una segunda capa (por ejemplo, perfiles, extensiones, compartir/guardar y más herramientas); no crear submenús solo por imitación.

### Reglas funcionales

- No mostrar acciones ficticias. Las funciones previstas pueden figurar en este plan, pero solo aparecen activas en el menú cuando tienen un recorrido real y probado.
- Las opciones futuras no deben presentarse como si ya estuvieran disponibles.
- No duplicar acciones que ya estén claramente disponibles en la barra superior.
- Quitar Recargar y Detener del menú; conservarlos en la barra superior.
- Conservar los tres accesos grandes superiores.
- La búsqueda del menú es una función esencial, no un adorno.

### Estado conocido de la implementación

La revisión estática del 29-12-2026 encontró el buscador parcial: no filtraba zoom, pantalla completa, Acerca de ni Salir; tampoco indexaba individualmente los proveedores del selector de búsqueda y podía dejar separadores vacíos. También encontró Recargar/Detener duplicados en el menú. Acerca de era un diálogo genérico y aún no existía una ventana de Configuración completa. Estos hallazgos deben volver a comprobarse en la rama antes de modificar código.

- [ ] Ajustar el menú implementado a esta estructura y a la referencia visual.
- [ ] Completar el índice de búsqueda para cada acción y destino.
- [ ] Corregir el desplazamiento/recorte y ocultar categorías vacías.
- [ ] Implementar una ventana de Configuración completa y funcional.
- [ ] Completar «Acerca de Kalsit» con versión, descripción, créditos, licencia, enlaces y un guiño visual discreto a Arknights, sin placeholders.
- [ ] Añadir funciones avanzadas solo después de validar sus backends.
- [ ] Incorporar la fila **Extensiones** al menú como acceso visible pero desactivado (estilo GTK insensitive, sin callback ni ventana falsa). Mantenerla desactivada hasta que el gestor y runtime estén implementados, aislados y probados. No eliminarla ni habilitarla por tener solo un manifiesto o prototipo.

## Submenús y organización

- [~] La referencia visual confirma que algunos submenús son útiles para secciones específicas; estudiar su patrón sin replicar toda la organización de Chrome.
- [ ] Antes de refactorizar, comparar los submenús de Chrome, Firefox, Brave y GNOME Web.
- [ ] Decidir qué secciones de Kalsit necesitan segundo nivel según volumen y acciones disponibles.
- [ ] Mantener accesibles las acciones frecuentes en el primer nivel y evitar profundidad innecesaria.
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

## Etapa A — Auditoría técnica de capacidades y componentes (prioridad inmediata)

Esta etapa se realiza antes de cerrar el diseño definitivo de todas las opciones de interfaz. El objetivo es descubrir qué funciones son viables, qué tecnologías necesitan y qué podemos reutilizar sin introducir dependencias innecesarias.

- [~] Auditar la base actual de Kalsit: primera pasada de módulos y punto de entrada; falta completar crates, bindings, dependencias nativas y puntos de integración.
- [ ] Crear un mapa de lenguajes y responsabilidades reales del proyecto.
- [ ] Auditar APIs nativas de WebKitGTK antes de buscar sustitutos externos.
- [ ] Estudiar Epiphany como referencia directa GTK + WebKitGTK.
- [ ] Estudiar Orion por módulos concretos, C++20, Blueprint, dependencias y licencias de terceros.
- [~] Evaluar traducción local mediante la prueba aislada `experiments/translation-ct2rs/`; CTranslate2/OPUS-MT es candidato experimental, no decisión de integración. Mantener el catálogo/distribución de modelos propios de Kalsit y no reproducir Remote Settings.
- [ ] Evaluar bloqueo de contenido: WebKitGTK y adblock-rust.
- [ ] Evaluar contraseñas/autocompletado: KeePassXC, Secret Service/libsecret y capacidades del motor.
- [~] Investigación inicial de extensiones: WebKitGTK aporta la API de proceso web, Epiphany tiene cobertura parcial histórica y Orion documenta un motor WebExtensions propio; falta matriz API/licencias/dependencias y prueba de concepto.
- [ ] Elaborar una matriz por función con lenguaje, licencia, dependencias, integración, consumo, mantenimiento, riesgos y recomendación.
- [ ] Separar las funciones en: reutilizar directamente, adaptar, integrar como servicio opcional, implementar en Rust, solo tomar el patrón o descartar.
- [ ] Actualizar el diseño del menú y ajustes con las funciones que hayan superado la evaluación.
- [ ] No incorporar dependencias ni copiar código hasta cerrar la ficha técnica y legal.

## Etapa B — Cerrar la tanda actual de interfaz

- [ ] Revisar el estado de la rama y los archivos actuales.
- [ ] Corregir el dragón y el halo.
- [ ] Revisar el menú recortado.
- [ ] Quitar Recargar y Detener del menú, conservando sus controles en la barra superior.
- [ ] Mantener los tres accesos grandes superiores.
- [ ] Auditar callbacks de cada elemento y actualizar estados visuales.
- [ ] Revisar CSS duplicado sin eliminar reglas a ciegas.
- [ ] Incorporar en la UI las capacidades aprobadas por la auditoría, sin mostrar acciones ficticias.
- [ ] Entregar cambios agrupados para validación local.

## Etapa C — Estabilidad y comportamiento esencial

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

## Etapa D — Privacidad y seguridad

- [ ] Auditoría de permisos por sitio.
- [ ] Limpieza selectiva de datos.
- [ ] Política de cookies y almacenamiento.
- [ ] Protección frente a contenido de rastreo, si la solución elegida supera la evaluación.
- [ ] Gestión segura de contraseñas mediante integración externa, si es viable.
- [ ] Revisión de aislamiento entre perfiles.
- [ ] Revisión de actualizaciones de listas y dependencias.
- [ ] Documentar qué datos se guardan y dónde.
## Etapa E — Funciones aprobadas por auditoría
Solo después de validar la base:

- [ ] Implementar traducción según la decisión técnica de la Etapa A.
- [ ] Implementar bloqueo de contenido según la decisión técnica de la Etapa A.
- [ ] Grupos de pestañas.
- [ ] Perfiles y sesiones con aislamiento.
- [ ] Importar/exportar marcadores.
- [ ] Autocompletado.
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
- Kalsit puede combinar Rust con C, C++, JavaScript, CSS y otros lenguajes si cada uno tiene una responsabilidad clara y una integración mantenible.
- La auditoría técnica precede al diseño definitivo de las opciones avanzadas de UI.
- Estudiar Epiphany, Orion, Firefox, Brave y Chromium con criterios de compatibilidad, licencia, seguridad y mantenimiento.
- La traducción local es una capacidad deseada. La arquitectura propia de catálogo, distribución, verificación y gestión de modelos prevalece; el motor sigue siendo intercambiable. CTranslate2/ct2rs está en evaluación aislada, sin dependencia en la aplicación principal.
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

**Continuar la consolidación arquitectónica antes de añadir nuevas funciones:**

1. Consultar ambos planes y comprobar el HEAD remoto antes de cada tanda.
2. Revisar los bloques restantes de composición GTK dentro de `connect_activate`; la ventana de Configuración ya está extraída y el siguiente bloque debe elegirse tras auditar sus dependencias, callbacks y estado compartido.
3. Extraer una responsabilidad por tanda y reutilizar los módulos existentes cuando corresponda; no crear capas vacías ni mover grandes bloques por volumen.
4. Evaluar si `BrowserController` mezcla estado de ventana y servicios compartidos, y decidir con evidencia si requiere una separación adicional.
5. Después de estabilizar la composición, conectar las preferencias de protección por sitio a mecanismos reales de WebKitGTK y mantener inactivos los controles sin backend.
6. Retomar las auditorías de componentes externos con la política de reimplementación Rust/FFI, revisando licencia, dependencias y acoplamiento.
7. Programar la validación local del estado resultante cuando el usuario esté listo.

**El plan es vivo:** iremos marcando, revisando y tachando tareas conforme exista evidencia. No se considera una promesa de que todas las funciones se implementarán; cada una debe superar la evaluación técnica antes de entrar en Kalsit.

### Reconciliación del plan — 28-12-2026

- Se corrigió la dirección de traducción para que el plan refleje el sistema propio de catálogo, distribución, autenticidad e instalación de modelos.
- Las investigaciones antiguas sobre Bergamot/Remote Settings se conservan como historial, pero ya no autorizan reproducir la infraestructura de Firefox.
- La prueba `experiments/translation-ct2rs/` permanece aislada y sin dependencia en el `Cargo.toml` principal. Su código, conversión de modelos y benchmarks aún no están validados por compilación/ejecución.
- No se modificó código de ejecución, UI ni `src/main.rs`; no se compiló, no se ejecutaron pruebas y no se usó GitHub Actions.
- Siguiente paso: cerrar de forma segura la conversión del modelo de prueba y completar la validación de la POC; después retomar las auditorías de WebKitGTK/Epiphany y las demás capacidades de la Etapa A.


## Hallazgos históricos — auditoría inicial de traducción y bloqueo

Este bloque conserva la investigación inicial realizada antes de la decisión técnica vigente del 28-12-2026. Sus recomendaciones sobre Bergamot como candidato principal, Argos y Remote Settings están supersedidas cuando contradigan la sección «Decisión técnica vigente — traducción». No utilizar estas conclusiones históricas como instrucciones de implementación.

### Traducción

| Candidato | Lenguaje / forma | Ventajas | Costes y dudas | Estado |
|---|---|---|---|---|
| Bergamot Translator | Núcleo C++; puede compilarse como biblioteca nativa o WASM con JavaScript | Diseñado para traducción neuronal en dispositivos de consumo; Firefox lo usa para traducción local | Integración de Firefox no es portable directamente; cadena CMake/Emscripten, modelos, memoria y adaptación HTML requieren evaluación | Investigar como candidato principal |
| Argos Translate | API Python; usa CTranslate2 nativo y modelos descargables | Offline, modelos por pares de idiomas, licencia MIT/CC0 declarada por el proyecto | Runtime Python y dependencias nativas; tamaño de modelos; proceso auxiliar o empaquetado adicional | Alternativa viable para prototipo, medir antes |
| LibreTranslate | Servicio/API autoalojable basado en Argos | Separación clara por HTTP y opción de servidor propio | No es motor embebido; requiere servicio y administración; AGPL-3.0 del servidor; datos salen del proceso local si se usa un servidor remoto | Opcional, no predeterminado |

Fuentes iniciales: Bergamot describe su núcleo de traducción Marian NMT y compilación nativa/WASM; Firefox explica su uso de WASM y la adaptación de HTML. Argos documenta su implementación Python, uso de CTranslate2, modelos instalables y licencia MIT/CC0. LibreTranslate declara AGPL-3.0 y se apoya en Argos.

**Conclusión provisional:** Bergamot merece la primera prueba de integración porque fue diseñado para traducción local dentro de un navegador y ofrece salida WASM, pero no se debe elegir hasta revisar la API, los modelos, las licencias de cada artefacto y el coste de adaptar el flujo HTML. Argos queda como alternativa con prototipo rápido, sujeto a medir el coste de Python/CTranslate2. LibreTranslate debe tratarse como proveedor opcional autoalojado, no como solución offline integrada.

### Bloqueo de anuncios y rastreadores

- `adblock-rust` es una biblioteca Rust usada por Brave; documenta bloqueo de red, filtros cosméticos, reemplazo de recursos, sintaxis Hosts y extensiones de uBlock Origin. El paquete Node declara MPL-2.0; antes de incorporar el crate hay que confirmar la licencia exacta del código Rust y sus dependencias en el repositorio/crate.
- Es un candidato atractivo para Kalsit porque comparte lenguaje principal y no obliga a importar el núcleo de Brave.
- Falta comprobar cómo conectar el motor con las solicitudes de red de WebKitGTK, qué APIs y callbacks existen en la versión usada por Kalsit y si el filtrado cosmético puede aislarse de forma segura.
- No asumir que instalar el crate por sí solo bloquea anuncios: hace falta integrar las decisiones del motor con las solicitudes y gestionar las listas de filtros.

**Conclusión provisional:** prioridad alta para prototipo de integración, pero no añadir todavía. Primero inspeccionar el crate, su licencia efectiva, sus dependencias y el puente de interceptación de WebKitGTK.

### Arquitectura multilenguaje observada

- Kalsit declara actualmente una aplicación Rust con bindings GTK4/libadwaita/WebKitGTK.
- Orion Linux combina UI GTK4/libadwaita, núcleo C++20 y archivos Blueprint; su repositorio está archivado y los componentes de terceros conservan licencias propias.
- Bergamot permite una integración C++ nativa o WASM/JavaScript.
- Argos usa Python como capa de biblioteca y CTranslate2 como runtime nativo.
- La decisión no será “un lenguaje para todo”, sino “la integración más sencilla y mantenible por componente”. Rust seguirá siendo la capa de coordinación de Kalsit cuando sea razonable.

## Actualización — 2026-12-27: auditoría técnica como prioridad

- El usuario decidió adelantar la auditoría técnica de componentes antes de cerrar la tanda visual del menú.
- Motivo: Kalsit debe investigar e incorporar capacidades deseadas (por ejemplo, traducción de páginas) en lugar de omitirlas simplemente porque todavía no existe un backend.
- Se reconoce que los navegadores son proyectos multilenguaje. Rust seguirá siendo el lenguaje principal de la lógica propia, pero C/C++, JavaScript, CSS, Python y formatos de interfaz/configuración pueden formar parte de la solución cuando exista una razón técnica y límites claros.
- Se revisó el `Cargo.toml` de la rama `ui/pestanas-propias`: actualmente declara `gtk4`, `libadwaita`, `webkit6`, `url`, `serde`, `serde_json`, `sha2` y `reqwest`. El código usa bindings Rust para GTK/WebKitGTK y módulos propios de la aplicación. Esta es una inspección parcial; falta revisar el árbol completo y dependencias transitivas/nativas.
- Candidatos iniciales de traducción:
  - Bergamot / Firefox Translations: traducción neuronal local, API WASM y modelos separados; investigar el acoplamiento de la integración Firefox, compatibilidad, tamaño y licencias de modelos.
  - Argos Translate: biblioteca Python local con modelos instalables; evaluar peso del runtime y si conviene proceso auxiliar.
  - LibreTranslate: API autoalojable basada en Argos; considerar solo como backend opcional, revisando AGPL-3.0 y privacidad.
- No se ha seleccionado ni integrado ningún motor de traducción. Esta actualización registra líneas de investigación, no una implementación.
- Próximo paso: completar matriz comparativa empezando por traducción, WebKitGTK/Epiphany y Orion; después adblock y gestores externos de contraseñas.

## HISTÓRICO SUPERSEDIDO — 2026-12-27: auditoría profunda de Bergamot / Firefox Translations

Esta revisión documental identifica una ruta moderna y más concreta que la referencia inicial al repositorio histórico:

### Fuente de motor que Firefox fija actualmente

- Firefox mantiene el archivo `toolkit/components/translations/bergamot-translator/moz.yaml`. Este declara como origen `https://github.com/mozilla/translations.git`, versión `v0.6.0`, revisión fijada `eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d` y licencia `MPL-2.0`.
- El repositorio `mozilla/translations` contiene `inference/`, el código de inferencia y los bindings WASM. Su archivo `inference/BERGAMOT_VERSION` también declara `v0.6.0`.
- Por tanto, para Kalsit la referencia de implementación preferente no será la extensión archivada `mozilla/firefox-translations`. Será el motor e inferencia de `mozilla/translations` en la revisión que Firefox fija, junto con la integración documentada en el árbol actual de Firefox.
- El fork `mozilla/bergamot-translator` existe y publica código MPL-2.0, pero no debe confundirse con la fuente exacta que Firefox fija en su manifiesto actual: el `moz.yaml` apunta a `mozilla/translations`.

### Qué aporta la integración moderna de Firefox

- El motor C++/Marian se compila a WebAssembly y se expone a JavaScript mediante bindings Emscripten.
- La API WASM incluye `BlockingService.translate()` para lotes de texto y `translateViaPivoting()` para traducción en dos etapas usando dos modelos.
- Los modelos necesitan archivos separados (modelo, shortlist léxico y vocabulario; algunos formatos admiten vocabularios de origen/destino separados y un modelo opcional de estimación de calidad). El adaptador debe validar y alinear esos archivos antes de crear el modelo.
- Firefox ejecuta la inferencia en un Web Worker, no en el hilo principal de interfaz. Usa mensajes/MessagePort y un proceso de inferencia separado para reducir privilegios y gestionar memoria.
- Firefox transfiere los ArrayBuffer después de cargar los datos en WASM para permitir que el recolector libere los buffers originales. Mantiene y destruye motores en caché según actividad para controlar el coste de memoria.
- La integración de página usa recorrido del DOM, caché LRU, observación de mutaciones y actualizaciones agrupadas. El código actual excluye elementos como `CODE`, `SCRIPT`, `STYLE`, `IFRAME`, `TEXTAREA` y contenido no visible/no traducible; conserva espacios y atributos seleccionados. Estos patrones son valiosos, pero sus actores, IPC y APIs de Gecko no se pueden copiar directamente.
- La documentación actual de Firefox declara requisito de SSE4.1 en plataformas x86 por el uso de SIMD en WASM. Kalsit debe comprobar compatibilidad del runtime en tiempo de ejecución y estudiar un artefacto alternativo sin SIMD si queremos cubrir CPUs antiguas; no asumir que todos los equipos podrán ejecutar el mismo WASM.

### Modelos, idiomas y licencia

- Los modelos son direccionales: por ejemplo, español→inglés e inglés→español son modelos distintos.
- Si falta un modelo directo, Firefox puede hacer una traducción pivote por inglés, con un máximo de un salto intermedio según su documentación.
- La identificación de idioma de Firefox usa CLD2, separada del motor Bergamot. No es necesario adoptar la detección de Firefox si una biblioteca pequeña o una API del motor resulta más apropiada.
- El repositorio de Mozilla declara MPL-2.0. Además, un colaborador de Mozilla confirmó explícitamente el 17-06-2026 que los pesos de modelos de la generación 3.x también se distribuyen bajo MPL-2.0; el asunto se cerró mediante el PR #1454 en agosto de 2026. Registrar y conservar avisos de licencia y procedencia de los modelos que se redistribuyan.
- El portal dinámico de modelos no permitió verificar en esta revisión el inventario exacto y tamaño de los pares español↔inglés. No marcar esos pares como disponibles hasta consultar el registro/manifest y verificar archivos, versiones, tamaños y hashes.

### Compatibilidad con WebKitGTK y dirección para Kalsit

- WebKitGTK 6.0 ofrece `WebKitUserContentManager`, scripts de usuario y canales de mensajes JS↔aplicación con posibilidad de seleccionar un mundo de scripts. Esto proporciona una vía para inyectar un adaptador DOM aislado y comunicarlo con Rust.
- La documentación de WebKitGTK 6.0 también mantiene `WebKitWebProcessExtension`, pero su API es de proceso web y aumenta el coste de integración nativa. No se adopta como primera opción; primero probar scripts de usuario y mundo aislado.
- Arquitectura candidata para un prototipo: Rust coordina preferencias, modelos, descargas verificadas y ciclo de vida; un adaptador JavaScript aislado inspecciona/actualiza el DOM; un Web Worker ejecuta el motor WASM y devuelve resultados por mensajes. Los recursos del motor y los modelos se descargan solo cuando el usuario solicita un par lingüístico, se guardan en caché y se verifican por SHA-256.
- La traducción debe ser local una vez descargados los modelos. No enviar contenido de páginas a servicios externos. Mostrar tamaño de descarga, progreso, idiomas y almacenamiento antes de descargar; permitir borrar modelos.
- Esta arquitectura es una hipótesis de integración, no una implementación aprobada. Falta verificar que WebKitGTK/JSC permita cargar el worker y WASM desde recursos locales de forma robusta, cómo afecta la CSP de cada sitio, qué APIs de mensajes sobreviven a navegación/cierre de pestaña y cómo se comporta el WASM con SIMD en el runtime instalado.
- No portar `TranslationsParent`, `TranslationsChild`, Gecko actors, Remote Settings ni su IPC. Adaptar solo el contrato WASM, el protocolo de mensajes y los algoritmos DOM que sean independientes del motor.
- El build oficial de Firefox usa un script Python, CMake, Emscripten y tareas Docker/Taskcluster para generar artefactos. Para Kalsit no conviene imponer ese toolchain a quien compile la aplicación; estudiar el consumo de artefactos precompilados versionados y verificables o mantener un proceso de actualización de proveedor separado.

### Evaluación provisional

**Bergamot / Mozilla Translations pasa a ser el candidato principal recomendado para un prototipo técnico**, con una precisión: usar el código y versión fijados por Firefox, no la extensión archivada. No se integra todavía ni se añade dependencia a Cargo.

| Criterio | Hallazgo | Evaluación |
|---|---|---|
| Motor | C++/Marian con bindings WASM/Emscripten | Adecuado como componente aislado |
| Fuente moderna | `mozilla/translations`, v0.6.0, revisión fijada por Firefox | Mejor punto de partida que la extensión antigua |
| Integración | Firefox depende de Gecko; Kalsit tendría que crear su puente WebKitGTK | Adaptable, no portable directamente |
| DOM | Lógica de traducción por lotes, exclusiones, caché, mutaciones y restauración | Reutilizar patrones; reimplementar adaptador para WebKit |
| Modelos | Direccionales, descargables por par y con pivote inglés | Viable; falta verificar pares y tamaños exactos || Licencia | Código y modelos confirmados MPL-2.0 | Compatible si se cumplen avisos y obligaciones |
| Rendimiento | WASM SIMD, worker y caché de motores | Prometedor; requiere medir RAM/CPU en Kalsit |
| Compatibilidad | Firefox documenta requisito SSE4.1 para SIMD WASM | Requiere detección y posible fallback |
| Distribución | Artefactos JS/WASM y modelos por separado | No incluir todos los modelos en el instalador |

**Siguiente investigación pendiente antes del prototipo:**

- [ ] Leer el manifiesto completo de modelos de producción y confirmar español→inglés e inglés→español, versión, tamaño comprimido/descomprimido y SHA-256.
- [ ] Verificar el hash y tamaño del WASM actual de Firefox y su compatibilidad exacta con el JS de la misma versión.
- [ ] Revisar el contrato completo de los bindings WASM, colas, cancelación, destrucción de modelos y manejo de errores.
- [ ] Comprobar con WebKitGTK 6.0/JSC la carga de WASM y Web Workers desde recursos locales y desde un mundo aislado de scripts.
- [ ] Diseñar un prototipo mínimo separado: traducir texto plano y después un documento HTML de prueba, sin tocar aún la UI principal.
- [ ] Medir memoria, CPU y latencia, y comprobar fallback si WASM SIMD no está disponible.
- [ ] Comparar calidad con ejemplos reproducibles español↔inglés antes de dar por aprobada la función.


### Actualización complementaria — puente WebKitGTK 6.0

- `WebKitUserScript` admite inyección al inicio o al final del documento, selección de marcos y listas de inclusión/exclusión de URI. La variante `new_for_world` permite ejecutar el adaptador en un mundo de scripts separado.
- Los mundos aislados de WebKit tienen acceso al DOM, pero no comparten las variables ni funciones JavaScript creadas por la página. Esto es una frontera útil para no exponer la API interna de Kalsit al JavaScript del sitio.
- `WebKitUserContentManager.register_script_message_handler(name, world_name)` ofrece un canal de mensajes del script hacia la aplicación. La API con respuesta está disponible desde WebKit 2.40. Hay que conectar las señales antes de registrar el handler para evitar carreras.
- La documentación de WebKitGTK 6.0 confirma que `WebKitWebProcessExtension` existe, pero la referencia lo trata como extensión de proceso web. No se elige para el primer prototipo: añade una biblioteca nativa y despliegue adicional, y no es necesaria hasta demostrar una limitación de los scripts de usuario.
- Las APIs de script de usuario y mundos aislados hacen plausible un adaptador DOM independiente del sitio; todavía no prueban que el worker WASM local pueda cargarse sin problemas en todos los orígenes. La CSP, los permisos de `Worker`, la carga de recursos locales y el soporte SIMD deben validarse con un prototipo real.
- **Criterio de seguridad:** el canal de mensajes no debe aceptar comandos arbitrarios del sitio. El script aislado solo debe enviar solicitudes estructuradas y datos mínimos; Rust debe validar origen, esquema, tamaño, estado de pestaña y operación permitida. No pasar referencias a objetos privilegiados ni evaluar código recibido del sitio.

Fuentes consultadas: documentación de WebKitGTK 6.0 para `UserScript`, `UserContentManager`, mundos aislados y `WebProcessExtension`. Esta ampliación sigue siendo una revisión documental; no se modificó el código fuente de Kalsit.


# 14. Rendimiento y eficiencia — objetivo competitivo

El rendimiento no es una optimización secundaria: es uno de los objetivos centrales de Kalsit. Queremos que sea un navegador realmente ligero y rápido, y aspiramos a que supere a navegadores populares y consolidados en escenarios comparables. No basta con que consuma menos RAM en una pestaña vacía ni con ganar microbenchmarks artificiales.

**Meta:** conseguir una experiencia más ágil y eficiente que las alternativas de referencia en las cargas de trabajo que Kalsit pueda controlar, sin sacrificar estabilidad, seguridad, privacidad, compatibilidad web ni funciones esenciales. No prometer superioridad universal: el resultado debe demostrarse por escenario y por versión.

## Métricas que se deben medir

- [ ] **Memoria:** RSS y, cuando sea posible, PSS del proceso principal, procesos WebKit y consumo total del navegador; memoria en reposo, por pestaña, con varias pestañas y después de cerrar/restaurar páginas.
- [ ] **CPU:** uso medio y picos durante reposo, carga, desplazamiento, reproducción multimedia y tareas en segundo plano.
- [ ] **Arranque:** tiempo desde la ejecución hasta que la ventana está lista y hasta que una página útil termina de cargar; separar arranque frío y caliente.
- [ ] **Navegación:** tiempo de respuesta, carga y renderizado; distinguir tiempo de red, procesamiento del motor y trabajo propio de Kalsit.
- [ ] **Interacción:** latencia al abrir/cerrar pestañas, cambiar entre ellas, escribir en la barra, desplazarse y mostrar menús.
- [ ] **Energía:** consumo o indicadores de energía disponibles en Linux, especialmente durante reproducción multimedia y uso prolongado en portátil.
- [ ] **Estabilidad:** bloqueos, cierres inesperados, crecimiento de memoria a lo largo del tiempo y recuperación de pestañas.
- [ ] **Coste de funciones:** medir por separado bloqueo de contenido, traducción, extensiones y otras funciones avanzadas; una función opcional no debe degradar toda la navegación cuando está inactiva.

## Método de comparación

- [ ] Establecer una línea base reproducible antes de optimizar.
- [ ] Comparar Kalsit con Firefox, Chrome/Chromium, Brave y GNOME Web/Epiphany cuando estén disponibles en el mismo equipo.
- [ ] Ejecutar las comparaciones en el mismo hardware, sistema, sesión gráfica, red, versión de páginas y condiciones; registrar versiones de navegador, motor y sistema.
- [ ] Usar perfiles de prueba equivalentes y limpios, mismos sitios y tareas, caché fría/caliente documentada y extensiones equivalentes (desactivadas salvo que la prueba evalúe una función concreta).
- [ ] Medir escenarios de una pestaña, varias pestañas, páginas pesadas, sitios dinámicos, multimedia, reposo con pestañas en segundo plano y sesiones largas.
- [ ] Repetir cada prueba varias veces, informar mediana y dispersión, y separar resultados medidos de estimaciones.
- [ ] Mantener un registro de regresiones y repetir las pruebas relevantes después de cambios en navegación, UI, WebKitGTK o funciones de fondo.
- [ ] Publicar las condiciones y comandos de medición para que el usuario pueda reproducirlos localmente; no depender de GitHub Actions.

## Principios de optimización

1. **Medir antes de tocar:** localizar el cuello de botella en Kalsit, WebKitGTK, la página, la red o el sistema operativo antes de cambiar código.
2. **No duplicar trabajo del motor:** preferir capacidades nativas de WebKitGTK y evitar procesar de nuevo contenido, caché o recursos que el motor ya administra.
3. **Coste bajo en reposo:** timers, observadores, sondeos, animaciones y tareas periódicas deben detenerse o reducirse cuando no sean necesarios.
4. **Pestañas en segundo plano:** estudiar suspensión, limitación de tareas y restauración segura; no romper audio, descargas, llamadas, formularios ni otras actividades legítimas.
5. **Memoria con límites claros:** evitar retener referencias, buffers, modelos y datos de páginas innecesariamente; liberar recursos al cerrar pestañas, ventanas o perfiles.
6. **Concurrencia controlada:** no bloquear el hilo de UI con tareas pesadas; usar workers o procesos auxiliares solo cuando su aislamiento y beneficio superen el coste de memoria y comunicación.
7. **Dependencias justificadas:** evaluar el coste de arranque, memoria, CPU y tamaño de distribución de cada biblioteca o servicio adicional.
8. **Funciones opcionales:** carga diferida cuando sea seguro y útil; no descargar ni inicializar motores/modelos (por ejemplo, traducción) hasta que se necesiten.
9. **Compilación y distribución:** evaluar perfiles de compilación, LTO, optimización de tamaño y opciones del sistema sin asumir que una build más agresiva siempre mejora la experiencia o estabilidad.
10. **No optimizar a costa de seguridad:** no desactivar aislamiento, sandbox, comprobaciones, protección de memoria ni privacidad para conseguir cifras artificiales.

## Criterios para considerar una mejora válida

- [ ] Cada optimización debe incluir problema observado, hipótesis, cambio, medición antes/después y posibles efectos secundarios.
- [ ] Una mejora de RAM no se acepta si provoca más CPU, latencia, consumo energético, fallos o pérdida de compatibilidad sin una compensación explícita y justificada.
- [ ] No declarar que Kalsit es «más rápido que Chrome» o «consume menos que Firefox» sin datos comparables, repetibles y con el escenario especificado.
- [ ] Mantener objetivos por escenario (por ejemplo, reposo, navegación con varias pestañas y multimedia), no una única cifra publicitaria.
- [ ] Priorizar mejoras que beneficien el uso real y no solo pruebas sintéticas.

**Estado actual:** objetivo incorporado al plan; todavía no existe una línea base ni evidencia comparativa suficiente para afirmar que Kalsit supera a otro navegador. La siguiente tarea es inventariar el consumo actual y definir un protocolo de medición reproducible en Debian 13.

## Actualización — 2026-12-27: modelos oficiales español ↔ inglés y ciclo de vida de Bergamot

Se consultó el registro de producción actual de Mozilla en Google Cloud Storage:
`https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/db/models.json`

El JSON observado declara generación `2026-12-28T00:42:40Z` (todavía 27 de diciembre en Guatemala). Se encontraron ambos sentidos como modelos de producción `base-memory`, con `releaseStatus: Release`:

| Dirección | Arquitectura / estado | Archivo del modelo | Tamaño descomprimido | SHA-256 descomprimido |
|---|---|---|---:|---|
| Español → inglés (`es-en`) | `base-memory` / Release | `model.esen.intgemm.alphas.bin.gz` | 31,561,787 bytes (~30.1 MiB) | `4aed7734152ae0045d1a69ae49c86cfda18f53c61f90e95e1d1de1c7c7c3b033` |
| Inglés → español (`en-es`) | `base-memory` / Release | `model.enes.intgemm.alphas.bin.gz` | 31,561,787 bytes (~30.1 MiB) | `3b1c399511c01c84c36fae5c0524df44096288efdc8236e182b5c97d7ad2244c` |

Rutas completas del registro:
- `models/es-en/retrain_hr_HbNjJ60BTwmVTbhfFxuduA/exported/`
- `models/en-es/retrain_hr_fix_names_CUAEXUHoQum_cFqh-ZAryw/exported/`

Cada dirección también incluye shortlist léxico y vocabulario. El JSON del registro GCS consultado no declara tamaño comprimido ni hashes de todos esos archivos. **Esto no significa que Mozilla carezca de esos metadatos:** los registros oficiales de Remote Settings v2 incluyen hash/tamaño del adjunto comprimido y hash/tamaño descomprimido. Para Kalsit deben usarse los registros Remote Settings como fuente operativa; no inferir el formato de compresión por el sufijo `.gz` de las rutas que muestra el índice GCS.

Métricas publicadas por Mozilla para el conjunto `flores200-plus` (referencia del modelo, no garantía de calidad en cualquier página):
- `es-en`: BLEU 26.85; chrF 58.0639; COMET22 0.8572.
- `en-es`: BLEU 27.5229; chrF 56.144; COMET22 0.8540.

### Qué significa para la primera versión de Kalsit

- [x] Confirmada la disponibilidad de los dos sentidos español ↔ inglés en producción.
- [x] Confirmada la arquitectura `base-memory`, con un peso principal descomprimido de ~30.1 MiB por dirección.
- [x] Confirmados los hashes SHA-256 del peso principal de ambas direcciones.
- [ ] Obtener tamaños comprimidos y metadatos verificables de todos los archivos (modelo, shortlist y vocabulario).
- [ ] Descargar bajo demanda solo el sentido que haga falta; no instalar los dos modelos por defecto ni incluirlos en el paquete inicial.
- [ ] Definir espacio en disco, progreso, reintento, cancelación, actualización y eliminación de cada paquete.
- [ ] Verificar hash después de descargar y antes de descomprimir/cargar. Limitar el tamaño descomprimido permitido y rechazar rutas/archivos inesperados.
- [ ] Mantener los artefactos de cada dirección como un conjunto indivisible y versionado: no mezclar modelo, shortlist o vocabulario de registros distintos.

### Artefactos WASM y proceso de construcción

- Firefox sigue fijando Bergamot en `mozilla/translations`, versión `v0.6.0`, revisión `eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d`, licencia MPL-2.0, mediante su `moz.yaml`.
- En el árbol actual de Firefox, `bergamot-translator.js` aparece como artefacto generado de 100,187 bytes. El WASM correspondiente no está versionado como archivo binario ordinario en ese directorio: el script oficial `build-bergamot.py` clona la revisión fijada, compila con la tarea `inference-build-wasm` (Docker por defecto, opción de ejecutar en host), aplica parches y genera `.wasm` y `.js`; después comprime el WASM con Zstandard a `.wasm.zst`.
- La declaración de 100,187 bytes corresponde al JS del árbol actual de Firefox, no al tamaño del WASM ni al tamaño total de descarga. No tratar el JS como un glue genérico: debe mantenerse emparejado con el WASM producido por exactamente la misma revisión y configuración.
- La construcción oficial usa CMake/Emscripten y el flujo de tareas de Mozilla. No se debe exigir Docker, Emscripten ni el toolchain completo a cada persona que compile Kalsit. La opción preferida sigue siendo consumir artefactos precompilados, versionados, con hashes y avisos de licencia; el proceso de actualización/proveedor se documentará aparte.
- [ ] Obtener el tamaño comprimido y SHA-256 del par WASM/JS que Kalsit vaya a fijar.
- [ ] Determinar si se distribuye WASM sin SIMD como fallback, o si se limita explícitamente la compatibilidad a equipos con SSE4.1.
- [ ] No copiar el JS actual de Firefox sin confirmar que corresponde al WASM y a la revisión fijada.

### Contrato y ciclo de vida observados en Firefox

- La API expone `BlockingService.translate()` para lotes de texto de un modelo y `translateViaPivoting()` para dos modelos cuando se necesita traducción pivote.
- Cada modelo necesita peso principal, shortlist léxico y vocabulario (compartido o separado en origen/destino). El binding declara alineación de memoria: 256 bytes para el modelo y 64 bytes para shortlist/vocabularios.
- Firefox carga el motor y los archivos de modelo en un Web Worker. Tras copiarlos a la memoria WASM transfiere los ArrayBuffers para que los buffers originales puedan liberarse; esto evita retener grandes copias JavaScript.
- El worker procesa las solicitudes mediante colas asociadas a la página/documento. Hay mensajes diferenciados para traducir, descartar una cola y cancelar una traducción individual.
- Firefox mantiene el motor/modelo en caché para reutilizarlo entre páginas; la capa de gestión termina el worker y libera el motor después de un periodo de inactividad. El código actual describe motores como pesados y usa un timeout de caché; Kalsit debe medir su propio punto de equilibrio antes de copiar el valor.
- Para Kalsit: conservar un único motor por dirección activa, evitar cargar ambos sentidos simultáneamente sin necesidad, cancelar el trabajo al navegar/cerrar pestaña y liberar el motor cuando ya no compense mantenerlo en RAM. El hilo GTK nunca debe ejecutar inferencia síncrona.
- [ ] Probar en WebKitGTK/JSC el Worker local, carga WASM, memoria máxima/crecimiento del heap y cancelación real.
- [ ] Medir RAM durante carga, traducción, caché inactiva y destrucción del motor.
- [ ] Verificar errores de carga parcial, falta de memoria, archivos corruptos, interrupción de descarga y cierre de pestaña durante una traducción.

### Compatibilidad del entorno GTK/WebKit

- El paquete Debian 13 `libwebkitgtk-6.0-4` aparece actualmente en la rama estable con versiones 2.54.x (la revisión exacta depende de la actualización de seguridad instalada). La crate declarada por Kalsit es `webkit6 = 0.6.1`; falta contrastar las APIs efectivamente expuestas por esa crate y el WebKitGTK instalado en la laptop.
- La API Rust documentada de `webkit6` expone `UserContentManager::register_script_message_handler(name, world_name)` y su variante con respuesta. El handler debe conectarse antes de registrarse para evitar carreras.
- Esto confirma la disponibilidad de un canal de mensajes en un mundo de scripts separado. Además, WebKit tiene una corrección upstream (bug 153622) para que los Web Workers creados desde un mundo aislado no queden sujetos a la CSP del mundo principal. Es una señal favorable para Kalsit, pero falta reproducirla en WebKitGTK 2.54.x con el binding y la configuración reales, incluida la carga del WASM y los orígenes de recursos. Los permisos de archivos locales no deben ampliarse globalmente para resolverlo.
- [ ] Consultar versión efectiva instalada y features de `webkit6 0.6.1` en el entorno de compilación del usuario.
- [ ] Crear un prototipo aislado que cargue un Worker desde un origen controlado por Kalsit, instancie WASM local y devuelva una traducción de texto plano.
- [ ] Probar CSP restrictiva, navegación entre orígenes, pestañas simultáneas y cierre/reinicio del Worker.
- [ ] Si el Worker local no resulta robusto, evaluar un esquema de recursos interno controlado por Kalsit o una integración nativa separada; no relajar permisos globales del navegador.

### Decisión provisional actualizada

**Bergamot sigue siendo el candidato principal para la traducción local de páginas y español ↔ inglés ya tiene modelos Release en ambos sentidos.** El siguiente hito no es construir la UI: es validar un prototipo técnico mínimo de Worker + WASM + modelo en WebKitGTK 6.0, con recursos servidos de forma segura y medición de memoria. Todavía no se añadió código ni dependencias a Kalsit.

### Hallazgo adicional — Worker aislado y CSP de las páginas

- WebKit incorporó la corrección upstream del bug 153622: los Web Workers iniciados desde un mundo aislado pueden omitir la CSP del mundo principal, igual que los scripts aislados. La propia corrección incluye pruebas para Worker normal y Worker creado desde Blob, precisamente para evitar que la política del sitio bloquee el worker de una extensión.
- Esto mejora la viabilidad del diseño: inyectar el adaptador en un mundo aislado de `WebKitUserScript` y crear el Worker desde ese mundo puede evitar que una CSP restrictiva de la página impida la traducción.
- No significa que debamos desactivar CSP ni relajar seguridad. El worker debe cargar únicamente recursos empaquetados/verificados por Kalsit; la página no debe poder modificar su código ni enviarle órdenes arbitrarias.
- [ ] Reproducir en WebKitGTK 2.54.x un Worker clásico y uno creado desde Blob desde el mundo aislado, usando páginas de prueba con `worker-src 'none'` y políticas restrictivas.
- [ ] Comprobar que el Worker puede recibir los buffers WASM/modelo sin duplicaciones excesivas y sin realizar solicitudes a orígenes controlados por la página.
- [ ] Confirmar comportamiento real de `fetch`, `WebAssembly.instantiate` y mensajes en el worker bajo el proceso web de WebKitGTK.

**Dirección de prototipo refinada:** mundo aislado de WebKit para el adaptador DOM + Worker iniciado desde ese mundo para inferencia + recursos de motor/modelos controlados por Kalsit. La ruta concreta para entregar WASM/modelos al Worker (transferencia de buffers o esquema interno) sigue abierta hasta medir y probar.

### Corrección importante — Remote Settings v2 y Zstandard (zstd)

La inspección del código actual de Firefox revela que la ruta de producción evolucionó respecto a los dumps antiguos:

- Firefox obtiene el nombre de las colecciones actuales mediante `TranslationsUtils`: `translations-models-v2` y `translations-wasm-v2`.
- `TranslationsParent.sys.mjs` fija actualmente `BERGAMOT_MAJOR_VERSION = 4` y acepta modelos de versión mayor 3 (`LANGUAGE_MODEL_MAJOR_VERSION_MIN/MAX = 3`). Por tanto, el motor WASM major 4 y los modelos major 3 son una combinación deliberada de la integración actual.
- El WASM se distribuye por la colección `translations-wasm-v2`; los modelos por `translations-models-v2`. No usar los dumps antiguos `translations-wasm.json` / `translations-models.json` como catálogo actual: son de la generación anterior.
- Firefox documenta que el WASM major 4 y los modelos major 3 se sirven comprimidos con **Zstandard (zstd)** y se descomprimen al cargarlos. Los archivos que aparecen como `.gz` en el índice GCS no deben usarse para deducir el formato de los adjuntos Remote Settings v2.
- El esquema oficial de registros en `translations.d.ts` contiene, para cada adjunto, `attachment.hash` y `attachment.size` (hash SHA-256 y bytes del archivo descargado), además de `decompressedHash` y `decompressedSize` (integridad y tamaño tras descomprimir). Los registros de modelos también declaran `sourceLanguage`, `targetLanguage`, `architecture`, `version`, `fileType` y `filter_expression`; los registros WASM incluyen `name`, `release`, `revision`, `license` y `version`.
- Firefox descomprime en su proceso de motor con `DecompressionStream("zstd")` antes de transferir los ArrayBuffers al Worker. La documentación oficial de Compression Streams de WebKit, en cambio, enumera Brotli, gzip, deflate y deflate-raw, pero no zstd. No asumir que JavaScriptCore de WebKitGTK 2.54 puede descomprimir zstd mediante la API web.
- **Consecuencia para Kalsit:** evaluar descompresión nativa en Rust, fuera del hilo GTK, con un crate Zstandard mantenido. Candidatos a comparar: `zstd` (binding al motor C; puede usar `pkg-config` del sistema o compilar el código incluido) y `ruzstd` (Rust puro, pero su documentación reconoce que es más lento que la implementación C). No añadir ninguno hasta comparar compatibilidad, licencias, dependencias, tamaño de build y rendimiento.
- Conservar en disco los adjuntos comprimidos si resulta conveniente y descomprimir bajo demanda al preparar el motor. Verificar primero hash/tamaño del adjunto descargado y después hash/tamaño descomprimido; aplicar límites de expansión y no confiar solo en el nombre o MIME.
- No cargar ni descomprimir modelos en el proceso GTK/UI. La preparación de buffers debe ejecutarse en un worker nativo separado y transferirlos al Worker WASM sin clonar innecesariamente los grandes ArrayBuffers.

Tareas revisadas:
- [x] Identificar las colecciones Remote Settings v2 activas desde el código de Firefox.
- [x] Confirmar la compatibilidad declarada: WASM major 4 con modelos major 3.
- [x] Confirmar el formato zstd de los adjuntos y el flujo de descompresión de Firefox.
- [x] Confirmar que WebKit Compression Streams no documenta soporte zstd.
- [ ] Consultar los registros actuales de `translations-models-v2` y `translations-wasm-v2` para fijar versiones, hashes, tamaños y filtros exactos de los archivos es↔en y WASM.
- [ ] Comparar crates Zstandard en Rust y elegir una estrategia que no imponga una dependencia de sistema inesperada.
- [ ] Verificar la descompresión de cada archivo con hashes y tamaños oficiales antes de cargar Bergamot.
- [ ] Medir pico de RAM durante descarga, descompresión, transferencia al Worker y copia a la memoria WASM.

**Estado corregido:** el candidato sigue siendo Bergamot v0.6.0 como código fuente, pero el contrato de distribución actual de Firefox es WASM major 4 + modelos major 3, mediante Remote Settings v2 y adjuntos zstd. No fijar un artefacto binario ni implementar el descargador hasta obtener los registros v2 y verificar el JS glue que corresponde al WASM major 4.

### Auditoría adicional — selección de registros, compatibilidad y licencia

La revisión directa del código actual de Firefox permitió precisar cómo selecciona los registros y qué implica para Kalsit:

- El cambio a WASM major 4 no es un rediseño del motor: el historial de versiones de `TranslationsParent.sys.mjs` describe el cambio 4.x como el nuevo formato de distribución comprimido con zstd, que se descomprime al cargar el motor. El código también explica que las generaciones de modelos se versionan por separado porque un mismo WASM puede admitir varios formatos de modelo.
- Firefox fija actualmente el rango de modelos aceptado en major 3–3 y el motor en major 4. No conviene interpretar esos números como una pareja de versiones que deban coincidir: son contratos distintos.
- Para el WASM, Firefox filtra por `name = "bergamot-translator"` y por el major compatible, y elige la versión compatible más alta. El registro contiene `release`, `revision`, `license`, `version` y metadatos del adjunto.
- Para modelos, Firefox elige la versión compatible más alta por archivo y por pareja de idiomas/variante. Después agrupa los archivos de cada pareja y conserva únicamente los que comparten exactamente la versión del archivo `fileType = "model"`. Esto evita mezclar, por ejemplo, un vocabulario antiguo con un modelo nuevo tras cambiar el formato de vocabularios.
- Los modelos pueden necesitar `model`, `lex` y un vocabulario compartido `vocab` o vocabularios separados `srcvocab`/`trgvocab`. `lex` es una shortlist léxica que Firefox puede excluir según su preferencia de configuración; Kalsit debe tratarla como parte del conjunto de archivos requerido por el registro/configuración elegido, no asumir que siempre existe ni que siempre se omite.
- Firefox verifica cobertura mediante inglés como idioma pivote para los pares indirectos. Si Kalsit comienza solo con español↔inglés, no necesita pivotar; si más adelante ofrece otros idiomas, deberá tener las dos direcciones necesarias a través del pivote y no anunciar una combinación sin cobertura real.
- La licencia de los pesos de modelos generation 3.x quedó aclarada por un colaborador de Mozilla en la issue [mozilla/translations #1434](https://github.com/mozilla/translations/issues/1434): los pesos tienen MPL-2.0, igual que el código/artefactos indicados allí. La issue fue cerrada como completada tras una actualización documental. Por tanto, la redistribución con Kalsit es viable bajo MPL-2.0, conservando los avisos y cumpliendo sus condiciones; no confundir esto con permiso para eliminar atribución.
- Los endpoints públicos de las colecciones v2 no devolvieron el JSON de registros durante esta revisión. No se inventan IDs, URLs de adjuntos, hashes ni tamaños comprimidos. Siguen pendientes los registros activos exactos para español↔inglés y el WASM 4.x; hasta obtenerlos, el plan no fija binarios concretos.

**Implicaciones para el gestor de modelos de Kalsit:**

1. Mantener un manifiesto local versionado que relacione motor, JS glue, modelos y archivos auxiliares; validar que el glue corresponde a la misma generación/revisión del WASM.
2. Seleccionar registros por major compatible y versión semántica, pero agrupar los archivos de cada pareja/variante y validar la versión común del conjunto antes de instalarlo.
3. Verificar SHA-256 y tamaño tanto del adjunto comprimido como del archivo descomprimido, además de imponer un límite de expansión y escribir mediante archivo temporal + reemplazo atómico.
4. Registrar origen, revisión, licencia y versión de cada artefacto. No descargar modelos de una pareja que Kalsit no vaya a ofrecer todavía.
5. Mantener inglés como pivote solo cuando se amplíe el catálogo más allá de español↔inglés; no descargar pares adicionales anticipadamente.

Tareas revisadas:
- [x] Confirmar en Firefox el algoritmo de selección de versión compatible para WASM y modelos.
- [x] Confirmar que los archivos de un mismo conjunto de modelo deben compartir la versión del archivo `model`.
- [x] Confirmar los componentes posibles del conjunto de archivos: modelo, shortlist léxica y vocabulario compartido o dividido.
- [x] Confirmar la compatibilidad versionada WASM 4.x ↔ modelos 3.x y que sus números no deben coincidir.
- [x] Obtener aclaración del titular del proyecto sobre MPL-2.0 para los pesos de modelos generation 3.x.
- [ ] Obtener los registros v2 activos exactos y sus adjuntos para es↔en y WASM 4.x.
- [ ] Obtener y fijar el JS glue de la misma generación/revisión del WASM seleccionado.


### Auditoría adicional — API oficial Remote Settings v2 y publicación de artefactos

Se revisó la documentación oficial actual de Remote Settings y la guía de Mozilla para Bergamot. Esto aclara cómo debe obtener Kalsit los metadatos sin depender de dumps antiguos ni de URLs de adjuntos adivinadas:

- Remote Settings v2 está en despliegue desde finales de 2025 y deja de ser una simple capa sobre Kinto. La especificación v2 recomienda usar el endpoint `changeset` para recuperar los registros y metadatos de una colección.
- La consulta de una colección sigue la forma `GET {SERVER}/buckets/{bucket}/collections/{collection}/changeset?_expected={timestamp}`. El parámetro `_expected` es obligatorio; puede usarse `0` para depender de la caducidad de caché o el timestamp conocido para invalidarla correctamente.
- Para adjuntos, primero se consulta la raíz del servidor. La base de CDN se obtiene de `capabilities.attachments.base_url`; cada registro proporciona `attachment.location`, `attachment.hash` y `attachment.size`. La URL de descarga se compone con la base oficial y la ubicación del registro, nunca con un host supuesto.
- La especificación exige que los clientes verifiquen tamaño y SHA-256 del archivo descargado. Para Kalsit esto se complementa con la verificación de `decompressedHash` y `decompressedSize` que declara el esquema específico de traducciones.
- La API v2 recomienda limitar las consultas a los endpoints documentados y no imitar rutas internas o hacer consultas arbitrarias al servidor. Kalsit debe seguir el contrato de cliente, almacenar timestamp de colección y sincronizar cambios de forma controlada.
- La documentación de Bergamot confirma que el script `build-bergamot.py` genera el WASM y el archivo JavaScript que lo integra con Firefox. La publicación se realiza con `upload-bergamot.py` hacia Remote Settings. Una actualización minor puede llegar por Remote Settings; un cambio incompatible requiere incrementar `BERGAMOT_MAJOR_VERSION` y seguir el ciclo de publicación de Firefox.
- La guía de publicación indica que los nuevos registros pueden comenzar filtrados a Nightly/builds locales mediante `filter_expression`, y que los cambios deben verificarse en Preview/Nightly antes de publicarse ampliamente. Por eso no basta con seleccionar el número de versión más alto: Kalsit también debe interpretar/validar el filtro de disponibilidad para no instalar un modelo que no esté destinado al canal estable.
- Los endpoints oficiales de las colecciones v2 fueron identificados, pero la herramienta de consulta web no pudo recuperar sus respuestas JSON en esta revisión. No se han obtenido todavía los IDs, versiones completas, filtros ni adjuntos exactos de los registros activos. Se mantiene la decisión de no inventarlos.

**Contrato de recuperación que deberá implementar o seguir el gestor de Kalsit:**

1. Consultar el root del servidor Remote Settings configurado y leer `capabilities.attachments.base_url`.
2. Consultar `translations-models-v2` y `translations-wasm-v2` por el endpoint `changeset`, usando `_expected` válido y conservando timestamp/metadata.
3. Aplicar los mismos criterios de compatibilidad de Firefox: motor WASM major 4; modelos major 3; versiones compatibles; filtros de disponibilidad; agrupación por pareja/variante y versión común del modelo.
4. Resolver cada adjunto usando `attachment.location` contra la base URL obtenida del servidor.
5. Descargar a un temporal, verificar tamaño y SHA-256 comprimidos, descomprimir fuera del hilo GTK con límite de expansión, verificar tamaño y hash descomprimidos, y solo entonces promover a caché.
6. Mantener un manifiesto que enlace WASM, JS glue y modelos por versión/revisión/licencia, evitando actualizar un componente de forma independiente.

Tareas revisadas:
- [x] Identificar la API oficial de lectura v2 y el endpoint `changeset`.
- [x] Confirmar que `_expected` es obligatorio.
- [x] Confirmar que la base URL de adjuntos se obtiene de `capabilities.attachments.base_url` y la ruta de cada archivo de `attachment.location`.
- [x] Confirmar verificación oficial de tamaño y SHA-256 de los adjuntos.
- [x] Confirmar el flujo de generación conjunta de WASM + JavaScript y publicación por Remote Settings.
- [ ] Recuperar y guardar los registros v2 activos de modelos es↔en y WASM 4.x.
- [ ] Confirmar los filtros JEXL efectivos de esos registros para canal estable.
- [ ] Fijar hashes, tamaños, URLs/locations, revisiones y licencia de cada artefacto seleccionado.
- [ ] Contrastar la versión/revisión del JS glue con el WASM descargado.


### Auditoría adicional — empaquetado Bergamot y opciones Zstandard

Se inspeccionaron directamente los scripts actuales de Firefox y su manifiesto de artefactos Taskcluster:

- `build-bergamot.py` obtiene la revisión fijada en `moz.yaml`, construye los artefactos desde `mozilla/translations`, conserva el JavaScript generado como `bergamot-translator.js` y comprime el WASM como `.wasm.zst`. La generación del JS y WASM pertenece al mismo proceso y revisión; Kalsit debe tratarlos como una unidad de versión, no descargar o actualizar uno por separado.
- El script oficial comprime el WASM con Zstandard nivel 19. El script de publicación actual registra el adjunto con MIME `application/zstd`, y almacena por separado hash/tamaño descomprimidos. Esto confirma que el formato comprimido no es una inferencia basada en la extensión del archivo.
- El manifiesto `taskcluster/kinds/fetch/translations-fetch.yml` contiene artefactos estáticos de CI para pruebas/paquetes de Firefox (incluye motor 4.0 y modelos tiny/base/base-memory de algunas parejas). No es el catálogo de Remote Settings v2 ni una lista completa de idiomas disponibles para usuarios. No usar sus URLs estáticas como sustituto del catálogo dinámico de producción.
- Ese manifiesto sí demuestra que Mozilla mantiene variantes de tamaño distintas (por ejemplo tiny y base-memory) y que las descargas comprimidas de modelos pueden tener tamaños sensiblemente diferentes. Kalsit deberá evaluar variantes por RAM, almacenamiento y calidad, no seleccionar una arquitectura solo por su nombre.

#### Comparación preliminar de crates

| Opción | Ventajas observadas | Costes / riesgos |
|---|---|---|
| `zstd` 0.14.x | Binding Rust de la implementación de referencia C; API de streaming `Read`; puede enlazar libzstd del sistema con `pkg-config` o compilar fuente incluida (`vendored`). Es la opción con mejor expectativa de velocidad. | Añade código C/FFI y una decisión de empaquetado: biblioteca del sistema o compilación vendorizada. La licencia del binding y la del código Zstandard deben conservarse en el inventario de licencias. |
| `ruzstd` 0.9.x | Descompresor Zstandard puro Rust, streaming, MIT y sin dependencia de libzstd C. | Su documentación reconoce menor velocidad que libzstd; publica mediciones de entre ~1.4x y ~3.5x más lento según el tipo de datos. Es un coste que debe medirse con los modelos reales de Kalsit. |

La crate `zstd` también expone una opción `rust-backend`, pero su documentación la describe como experimental y más lenta en la mayoría de benchmarks; no debe tratarse automáticamente como una solución Rust pura madura. La decisión queda abierta hasta medir los adjuntos reales en el entorno objetivo y revisar el coste de distribución.

**Dirección provisional:** mantener `zstd` como candidato preferente por rendimiento y compatibilidad con la implementación de referencia, evaluando primero el enlace con libzstd del sistema y después la alternativa vendorizada. Mantener `ruzstd` como alternativa si evitar la dependencia C aporta una ventaja concreta de distribución. No añadir ninguna crate todavía.

Tareas:
- [x] Inspeccionar el flujo real de generación JS/WASM y compresión zstd en los scripts de Firefox.
- [x] Distinguir los artefactos estáticos de Taskcluster del catálogo Remote Settings v2.
- [x] Comparar preliminarmente las opciones `zstd` y `ruzstd` con sus costes documentados.
- [ ] Obtener registros v2 activos y contrastar variantes/tamaños con el manifiesto de CI.
- [ ] Medir tiempo, RAM pico y expansión de los adjuntos reales con ambas opciones en Debian 13.
- [ ] Elegir estrategia de enlace/distribución y registrar licencias antes de añadir dependencias.


### Auditoría adicional — tamaño del catálogo y descarga selectiva

Una revisión reciente de Mozilla sobre su sincronización de Remote Settings detectó que la colección de modelos de traducción supera los 4 GB en adjuntos. El problema reportado no era que un solo modelo pesara varios gigabytes: el cliente de sincronización intentaba descargar todos los adjuntos de la colección aunque el flujo de dumps no los necesitara. Esto confirma que Kalsit debe separar estrictamente **consulta de metadatos** y **descarga de archivos**.

- Se consultó el endpoint raíz oficial de Remote Settings v2. Respondió con `capabilities.attachments.base_url`; el valor observado en esta consulta fue `https://firefox-settings-attachments.cdn.mozilla.net/`. Es un dato dinámico del servidor, no una URL que Kalsit deba fijar en código.
- Los endpoints `changeset` de `translations-models-v2` y `translations-wasm-v2` siguen sin poder recuperarse mediante el visor web, aunque el endpoint raíz sí respondió correctamente. No se deben inventar registros ni interpretar ese fallo del visor como inexistencia de las colecciones.
- La documentación y el incidente reciente refuerzan que el cliente debe leer los metadatos de los registros, aplicar filtros/compatibilidad y resolver adjuntos solo para el motor y los conjuntos de idioma elegidos. Nunca recorrer y descargar todos los attachments de la colección para construir el catálogo.
- El catálogo de idiomas puede derivarse de los metadatos de registros compatibles (idioma origen/destino, arquitectura, versión, tipo de archivo y filtro), pero la instalación de un idioma debe descargar solo el conjunto coherente de archivos de esa pareja/variante y la unidad WASM+JS correspondiente.
- La caché debe ser por artefacto verificado y reutilizable entre idiomas cuando el formato/versión lo permita; eliminar descargas parciales y no duplicar un modelo que ya está instalado. La actualización del catálogo no debe forzar la descarga de modelos.

Tareas:
- [x] Confirmar que la sincronización indiscriminada de adjuntos de la colección de traducciones puede implicar varios GB y debe evitarse.
- [x] Confirmar que la raíz v2 publica dinámicamente la base URL CDN de adjuntos.
- [ ] Recuperar los changesets completos mediante un cliente compatible con Remote Settings v2, sin descargar adjuntos.
- [ ] Medir el tamaño de la respuesta de metadatos y diseñar paginación/caché si el contrato lo requiere.
- [ ] Diseñar instalación bajo demanda por pareja/variante y reutilización de artefactos compartidos.



### Auditoría adicional — cliente Remote Settings v2 en Application Services

Se inspeccionó el cliente Rust de Mozilla en `mozilla/application-services` (módulo `components/remote_settings`) y su implementación real del contrato v2. Esto permite cerrar una duda importante del diseño de Kalsit: **consultar una colección no implica descargar sus adjuntos**.

- El cliente construye la URL de colección y solicita `/changeset?_expected=0`; cuando conserva un timestamp local, añade `_since=<timestamp>` para recibir solo cambios posteriores. La respuesta se interpreta como `changes`, `timestamp` y `metadata`, no como una descarga automática de binarios.
- Cada registro mantiene sus campos JSON y, si existe, un objeto `attachment` con `filename`, `mimetype`, `location`, `hash` y `size`. Por tanto, el catálogo de modelos y WASM puede formarse leyendo los registros y sus metadatos sin solicitar los bytes de los modelos.
- El contrato del cliente separa explícitamente `fetch_changeset()` de `fetch_attachment(location)`. La descarga del archivo es una operación posterior y explícita. Kalsit debe conservar esa separación: sincronizar metadatos ligeros primero y descargar únicamente los adjuntos seleccionados por el gestor de modelos.
- El cliente aplica `filter_expression` en el lado cliente mediante JEXL. En la implementación examinada, una expresión presente que no puede evaluarse se trata como no coincidente; los registros sin expresión se incluyen. Kalsit no debe asumir que el campo es decorativo ni seleccionar automáticamente la versión numéricamente más alta ignorando el filtro.
- El cliente mantiene estado local y timestamp de colección; los cambios incrementales incluyen tombstones con `deleted: true`, que deben retirar registros eliminados del catálogo local. El timestamp solo debe avanzar tras aplicar correctamente el changeset.
- La respuesta incluye metadata de colección y firmas. La implementación de Mozilla contempla verificación de firmas de contenido además de la verificación de hash/tamaño de cada adjunto. Para Kalsit, comprobar SHA-256 del archivo es necesario, pero no debe confundirse con autenticar por sí solo el origen de los metadatos: la estrategia de confianza/firma del changeset debe resolverse antes de distribuir modelos como oficiales.

**Implicación de arquitectura:** no hace falta descargar la colección de más de 4 GB ni consultar rutas privadas para descubrir idiomas. El cliente mínimo puede seguir el contrato público v2: leer root, leer changesets de las dos colecciones, persistir metadatos/timestamps y aplicar JEXL; después, resolver y descargar bajo demanda los adjuntos elegidos. Debe incluir límites de tamaño de respuesta, backoff, caché y validación de firmas conforme al contrato que Kalsit decida implementar.

Tareas:
- [x] Confirmar en el cliente Rust de Mozilla que changeset y descarga de adjuntos son operaciones separadas.
- [x] Confirmar la estructura de los registros y metadatos de adjuntos.
- [x] Confirmar sincronización incremental mediante `_since` y tratamiento de tombstones.
- [x] Confirmar que `filter_expression` se evalúa del lado cliente.
- [ ] Auditar en detalle el evaluador JEXL y el contexto de aplicación/canal que Firefox proporciona.
- [ ] Definir y documentar la verificación de firmas de los changesets para Kalsit.
- [ ] Recuperar los registros activos de las colecciones v2 sin descargar adjuntos y contrastarlos con los modelos es↔en.


### Auditoría adicional — JEXL y verificación de confianza

La inspección de `components/remote_settings/src/jexl_filter.rs`, `context.rs` y `signatures.rs` en `mozilla/application-services` permitió precisar dos riesgos que Kalsit debe resolver antes de consumir modelos oficiales.

#### Contexto JEXL y compatibilidad

- El cliente Rust de Mozilla construye el contexto bajo `env`. Sus campos normalizados incluyen `channel`, `version`, `locale`, `appinfo.ID`, `appinfo.OS`, `appinfo.os.name/version`, `formFactor`, `country` y `distribution`; este último toma `"default"` cuando no está configurado.
- El evaluador Rust usa `jexl_eval` y registra explícitamente el transform `versionCompare`. No debe suponerse que esto implementa automáticamente todos los transforms, campos avanzados u operadores documentados para Gecko.
- La documentación de Remote Settings enumera otros transforms/campos y advierte que algunos campos avanzados no están implementados en todos los clientes. Kalsit debe auditar las expresiones reales de los registros v2 y probar cada expresión con el evaluador elegido.
- No asignar `env.channel = "release"` solo para hacer coincidir filtros. Kalsit debe declarar una identidad de canal propia y reproducible; solo podrá presentar compatibilidad con un filtro de Mozilla cuando los campos usados tengan semántica equivalente. Campos desconocidos, expresiones no soportadas o resultados no booleanos deben excluir el registro y producir un diagnóstico, nunca ampliar la selección.

#### Firma de los cambios y política fail-closed

- El cliente Rust de Application Services obtiene `metadata.signatures`, acepta el modo `p384ecdsa`, descarga la cadena indicada por `x5u`, valida la cadena contra una raíz fijada para producción/no producción y comprueba la firma de contenido sobre JSON canónico de colección, timestamp y registros.
- La serialización firmada ordena los registros por ID y elimina campos específicos (`deleted` y adjuntos nulos) antes de construir el contenido `Content-Signature:\0...`. Kalsit no debe improvisar una serialización JSON distinta.
- **Advertencia importante:** el flujo actual de ese cliente realiza el sync y almacena los cambios antes de verificar la firma; ante error, conserva los datos y solo informa la falla (hay TODOs explícitos para endurecer este comportamiento). Esto es una decisión interna de ese cliente, no una política que Kalsit deba copiar.
- Política propuesta para Kalsit: verificar la firma del changeset antes de promover los registros nuevos a catálogo confiable; si faltan firmas, certificado, raíz confiable o algoritmo compatible, rechazar la actualización y mantener intacto el último catálogo verificado. Nunca descargar/instalar un adjunto basándose únicamente en metadatos no autenticados.
- Después de autenticar los metadatos, verificar también tamaño y SHA-256 del adjunto comprimido; tras descomprimir, comprobar tamaño y hash descomprimidos declarados. Son capas distintas de validación.

Tareas:
- [x] Identificar los campos del contexto JEXL expuestos por el cliente Rust de Mozilla.
- [x] Confirmar que el evaluador Rust registra `versionCompare` y no asumir compatibilidad completa con todos los transforms Gecko.
- [x] Revisar el flujo de firma de contenido, algoritmo `p384ecdsa`, cadena `x5u`, raíz de confianza y serialización canónica.
- [x] Detectar que el cliente Rust examinado conserva cambios incluso si la verificación falla; no replicar esa política en Kalsit.
- [ ] Recuperar los registros v2 activos y probar sus filtros reales contra un contexto de Kalsit explícito.
- [ ] Implementar pruebas de compatibilidad JEXL para cada filtro que aparezca en las colecciones de traducción.
- [ ] Definir y probar la raíz de confianza, rotación de certificados, caducidad, revocación y tratamiento de fallos de firma para producción.
- [ ] Confirmar el contrato de canonical JSON y la cobertura de firma para los changesets v2 actuales antes de implementar el verificador.


### Auditoría adicional — filtros de publicación de modelos de traducción

Se inspeccionó `ReleaseStatusCollector` en el repositorio oficial `mozilla/translations` (archivo `db/updater.py`). El pipeline de datos de Mozilla clasifica los modelos desplegados usando estas expresiones exactas:

| Expresión JEXL | Clasificación que asigna el pipeline |
|---|---|
| expresión vacía | Release |
| `env.appinfo.OS == 'Android'` | Release Android |
| `env.appinfo.OS != 'Android'` | Release Desktop |
| `env.channel == 'default' || env.channel == 'nightly'` | Nightly |

Hallazgos y límites:

- Esto proporciona ejemplos concretos de filtros que Kalsit deberá poder interpretar y probar, en particular la comparación de `env.appinfo.OS` y la combinación booleana de `env.channel`.
- La clasificación es lógica del pipeline de métricas de Mozilla, no una respuesta actual de Remote Settings v2 ni una garantía de que todos los registros presentes hoy usen únicamente esas cuatro expresiones.
- El código de ese pipeline todavía consulta un endpoint v1 para generar estadísticas de despliegue. No se debe usar ese endpoint v1 como sustituto del cliente v2 de producción ni asumir que el registro visto por el pipeline contiene exactamente el mismo esquema de adjuntos.
- La expresión Nightly `env.channel == 'default' || env.channel == 'nightly'` no debe aceptarse como Release. Kalsit debe excluirla de su catálogo estable.
- Los registros sin filtro se clasifican como Release por ese pipeline. Aun así, Kalsit debe validar versión, tipo de archivo, licencia, coherencia de grupo y firma; un filtro vacío no convierte un registro arbitrario en artefacto confiable.
- Se detectó que algunos tipos/interfaces auxiliares del repositorio `mozilla/translations` conservan nombres de campos heredados (`fromLang`, `toLang`, `fileType`) mientras que el visor actual usa `sourceLanguage`, `targetLanguage` y datos de exportación asociados. No mezclar esos esquemas sin comprobar el registro real de cada colección.

Tareas:
- [x] Obtener ejemplos reales de filtros de publicación usados por el pipeline de Mozilla.
- [x] Identificar el filtro Nightly y evitar clasificarlo como estable.
- [ ] Recuperar los records actuales v2 y confirmar qué filtros y esquema contienen hoy.
- [ ] Implementar pruebas JEXL con los cuatro ejemplos observados y con expresiones desconocidas/no soportadas.
- [ ] Definir un contexto propio de Kalsit sin fingir que su canal es Firefox Release.


### Reconciliación crítica — versión real de Firefox Translations y Remote Settings

Una nueva lectura directa del código actual de `mozilla/gecko-dev` en la rama `master` obliga a corregir varias conclusiones anteriores. **No debemos diseñar el cliente de Kalsit suponiendo que Firefox ya consume las colecciones Remote Settings v2 para Bergamot.** En el código consultado, Firefox sigue usando las colecciones v1 tradicionales:

- `TranslationsParent.sys.mjs` crea clientes para `translations-models` y `translations-wasm` (no `translations-models-v2` / `translations-wasm-v2`). La selección de modelos usa los campos `fromLang`, `toLang`, `fileType`, `variant` y `version`.
- El motor WASM de Firefox declara `BERGAMOT_MAJOR_VERSION = 3`; los modelos admitidos están entre major 1 y 2. La explicación del propio código indica que WASM 3.x incorpora ahorro de memoria, mientras que WASM 2.x introdujo cambios de segmentación necesarios para CJK.
- El `upload-bergamot.py` actual fija `REMOTE_SETTINGS_VERSION = "3.0"`, publica en la colección v1 `translations-wasm` y marca el artefacto con `application/wasm`. En el script consultado el archivo cargado es `bergamot-translator.wasm`, no un adjunto `.wasm.zst`.
- El filtro que publica ese script es `env.channel == 'nightly' || env.channel == 'default'`; corresponde a Nightly/local, no a Release estable.
- En la revisión actual de Firefox consultada, el `moz.yaml` fija `mozilla/translations` en `eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d` (release declarada `v0.6.0`, licencia MPL-2.0). La revisión anterior `1de4a085d3a7afb625c51a60aabb5ad298e4059f` ya no es el pin vigente de Firefox; cualquier artefacto JS/WASM de Kalsit debe asociarse a la revisión exacta que lo generó.
- El worker de Firefox inicializa WASM con `INITIAL_MEMORY = 234291200` bytes (~223.3 MiB) antes de cargar los pesos. Es una reserva base suficientemente grande como para que Kalsit mida memoria pico y número de motores concurrentes antes de decidir su política de caché.
- El worker admite `lex` opcional cuando la preferencia de lexical shortlisting está desactivada; exige vocabulario compartido (`vocab`) o el par (`srcvocab`, `trgvocab`). El tipo TypeScript del binding en `mozilla/translations` presenta un contrato más estricto para `lex`, por lo que no se debe usar ese archivo aislado como especificación completa del flujo Firefox: el cargador/worker y el constructor WASM deben revisarse juntos.

Fuentes primarias consultadas (rama y archivos concretos):
- `mozilla/gecko-dev/master/toolkit/components/translations/actors/TranslationsParent.sys.mjs` (blob `5a2be62a779f8ef26067cd3045a36f9339f48e50`).
- `mozilla/gecko-dev/master/toolkit/components/translations/translations.d.ts` (blob `52549bb15632b2fca73f59023cdd51249ecd81de`).
- `mozilla/gecko-dev/master/toolkit/components/translations/content/translations-engine.worker.js` (blob `327ccc4b245067c1ffa23fe5bafe00c9970ef6a8`).
- `mozilla/gecko-dev/master/toolkit/components/translations/bergamot-translator/upload-bergamot.py` (blob `a22b77b3181968ae2683770402bbbcf58eea73e7`).
- `mozilla/gecko-dev/master/toolkit/components/translations/bergamot-translator/moz.yaml` (blob `deecb24727befc876d2b2a1b8c1f52fa23eb088c`).
- `mozilla/translations/main/inference/wasm/bindings/bergamot-translator.d.ts` (blob `5f1a0f71ed28899acf646f52e7d42bc22d54d947`).

**Corrección de alcance:** Remote Settings v2 sigue siendo una API real y su contrato de firmas/changesets puede ser útil si Kalsit decide consumirla directamente; sin embargo, las colecciones v2 y los campos `sourceLanguage`/`targetLanguage`/`architecture` investigados anteriormente no quedan demostrados como el feed que consume Firefox en el código actual consultado. Tampoco queda demostrado que el WASM de producción usado por Firefox en esta revisión se distribuya comprimido con Zstandard. Esas observaciones deben quedar como investigación separada de v2, no como hechos del flujo Firefox actual.

**Decisión provisional para Kalsit:** no implementar todavía un cliente v2 ni fijar versiones/formatos basándose en las conclusiones anteriores. Primero identificar qué feed de producción se quiere consumir (el feed público que realmente usa Firefox o un catálogo v2 independiente), obtener sus registros reales y comprobar el binario asociado. Mantener la política de verificación criptográfica estricta y descarga selectiva; no copiar las debilidades del cliente de referencia.

Tareas:
- [x] Reconciliar las versiones de WASM/modelos que declara Firefox en el código actual.
- [x] Confirmar los nombres de las colecciones y el esquema de registros usados por Firefox en la rama consultada.
- [x] Confirmar el formato/MIME de publicación del WASM y el filtro de canal del script actual.
- [x] Identificar la reserva inicial de memoria WASM configurada por Firefox.
- [ ] Determinar si los registros v2 de traducción son un feed alternativo activo o una transición futura, y documentar su relación exacta con el feed v1.
- [ ] Obtener registros actuales del feed elegido para es↔en, incluidos IDs, versiones, adjuntos, tamaños y hashes.
- [ ] Medir memoria pico real de WASM + modelos y decidir límite de motores/modelos simultáneos.


### Publicación y selección de modelos — documentación histórica del feed v1

Se revisó también la documentación de publicación del repositorio histórico `mozilla/firefox-translations-models`. Aunque ese repositorio fue archivado y la documentación actual dirige el trabajo de entrenamiento a `mozilla/translations`, su guía de Remote Settings aporta detalles concretos sobre el ciclo de vida de los modelos:

- Los registros se publicaban en la colección `translations-models` del servidor Remote Settings de producción. El README muestra expresamente el panel de administración de esa colección.
- La versión semántica controla la disponibilidad por canal: `1.0a1` (alpha) solo local/Nightly; `1.0b1` (beta) en todos los canales excepto Release; una versión estable como `1.0` en todos los canales, incluido Release.
- La herramienta de publicación podía añadir un filtro de plataforma Desktop o Android. Para una versión estable, el filtro de plataforma restringe el registro a ese sistema operativo; para alpha, se combina con el filtro Nightly/local.
- La arquitectura del modelo se expresa como `tiny`, `base` o `base-memory`. La documentación describe tiny como más rápido y pequeño con menor calidad, base como mayor calidad pero más lento/grande y base-memory como menor huella de memoria con una ligera reducción de calidad.
- Los pesos históricos se alojaban en Git LFS dentro del repositorio, pero la documentación de la nueva tubería `mozilla/translations` indica que los modelos entrenados se alojan en Google Cloud Storage. No asumir que los archivos de GitHub son el origen de descarga actual de Firefox.
- La guía histórica señala que los registros/adjuntos se subían mediante una CLI y requerían aprobación antes de quedar disponibles. La publicación no equivale a que cualquier registro recién creado sea automáticamente confiable o estable.

**Qué resuelve y qué no:** esto explica cómo se diferenciaban las versiones de prueba y las de producción en el feed v1, y confirma que Kalsit debe seleccionar versiones Release explícitamente en vez de interpretar cualquier registro visible como estable. No proporciona los registros activos actuales ni prueba por sí solo qué versiones exactas están disponibles hoy. Tampoco sustituye la inspección de los registros reales y sus adjuntos.

Fuentes:
- `mozilla/firefox-translations-models/remote_settings/README.md` (documentación histórica de publicación y filtros).
- `mozilla/firefox-translations-models/README.md` (estado archivado y migración de evaluación/almacenamiento).
- `mozilla/translations/README.md` (pipeline actual y alojamiento de modelos en Google Cloud Storage).

Tareas:
- [x] Documentar las reglas históricas de versión alpha/beta/release y sus canales.
- [x] Documentar los filtros de plataforma y las arquitecturas de modelo conocidas.
- [ ] Confirmar si los registros Release actuales de `translations-models` siguen reflejando exactamente estas reglas históricas.
- [ ] Obtener registros activos y adjuntos para es↔en; verificar IDs, versiones, metadatos, tamaños, hashes y disponibilidad real.
- [ ] Confirmar el origen y la licencia de cada artefacto que Kalsit vaya a descargar, sin inferirlos únicamente del README del repositorio histórico.


### Registro público actual de modelos Mozilla — es↔en

Se consultó directamente el registro público enlazado desde el README oficial de `mozilla/translations`:

`https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/db/models.json`

La respuesta observada declara `generated: 2026-12-28T00:42:40Z` y un `baseUrl` de `https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data`. La fecha es UTC; corresponde a la tarde del 27 de diciembre en la zona horaria local de esta sesión. El registro contiene múltiples pares y estados Release/Nightly.

**Registros Release observados para español e inglés:**

| Dirección | Arquitectura | Estado | Tamaño descomprimido del modelo | SHA-256 descomprimido |
|---|---|---|---:|---|
| `es → en` | `base-memory` | Release | 31,561,787 bytes | `4aed7734152ae0045d1a69ae49c86cfda18f53c61f90e95e1d1de1c7c7c3b033` |
| `en → es` | `base-memory` | Release | 31,561,787 bytes | `3b1c399511c01c84c36fae5c0524df44096288efdc8236e182b5c97d7ad2244c` |

Ambos modelos incluyen tres archivos declarados en el registro:
- `model`: pesos Marian/Bergamot cuantizados `.intgemm.alphas.bin.gz`.
- `vocab`: vocabulario SentencePiece `.spm.gz`.
- `lexicalShortlist`: shortlist léxica `.s2t.bin.gz`.

Rutas relativas observadas:
- `es-en`: `models/es-en/retrain_hr_HbNjJ60BTwmVTbhfFxuduA/exported/`
- `en-es`: `models/en-es/retrain_hr_fix_names_CUAEXUHoQum_cFqh-ZAryw/exported/`

El tamaño y SHA-256 publicados en esos registros corresponden al modelo **descomprimido**, no al archivo gzip descargado. El registro consultado no publicó tamaño/hash para los vocabularios ni para los lexical shortlist en esos dos elementos. Kalsit no debe inventar verificaciones para esos archivos: tendrá que validar sus descargas con metadatos adicionales fiables, o definir cómo se verifica el conjunto completo antes de activarlo.

Las métricas publicadas para estos modelos incluyen BLEU, chrF, COMET y otras evaluaciones sobre `flores200-plus`. No deben presentarse como una garantía de calidad en cualquier página o dominio; sirven para comparar candidatos bajo el mismo conjunto de evaluación.

**Decisión técnica provisional:** para el primer prototipo de Kalsit, el registro GCS oficial es un candidato más sencillo para descubrir y descargar modelos que reproducir toda la infraestructura Remote Settings de Firefox. Esto no demuestra que Firefox use directamente este JSON en tiempo de ejecución: Firefox sigue teniendo su flujo Remote Settings v1 en el código auditado. Mantener separados:
1. El catálogo público de modelos y sus artefactos en GCS.
2. El mecanismo Remote Settings que Firefox usa para distribuir/seleccionar registros.
3. El catálogo propio que Kalsit podría mantener, con validación estricta y fuentes explícitas.

Antes de implementar descargas, falta verificar los hashes del archivo descargado contra el contenido descomprimido, averiguar si el registro tiene firma/autenticidad independiente y determinar cómo se versionan/revocan modelos. HTTPS por sí solo protege el transporte, pero no sustituye una política de integridad/autenticidad del catálogo ni una estrategia de rollback.

Fuentes primarias:
- `mozilla/translations/README.md`: enlaza el registro y declara compatibilidad Bergamot y licencia MPL-2.0 para los modelos.
- `models.json`: registro consultado directamente; generación `2026-12-28T00:42:40Z`.
- Firefox Source Docs: confirma que los modelos son unidireccionales y que Firefox puede usar un pivote inglés cuando no existe un par directo.

Tareas:
- [x] Encontrar el registro público actual de modelos de Mozilla.
- [x] Confirmar candidatos Release `es→en` y `en→es` y extraer arquitectura, tamaño/hash descomprimido y rutas.
- [x] Confirmar que ambos sentidos tienen modelos independientes y que no se trata de un modelo bidireccional.
- [ ] Verificar tamaños y hashes de los archivos descargados (modelo, vocabulario y shortlist) para ambos sentidos.
- [ ] Determinar autenticidad/firma del JSON de catálogo y estrategia segura de actualización/revocación.
- [ ] Comparar el consumo de memoria real de un modelo `base-memory` frente a `tiny` en el runtime que use Kalsit.
- [ ] Diseñar descarga selectiva: descargar solo el sentido requerido; evitar descargar ambos sentidos hasta que el usuario solicite traducir en ambas direcciones.


### Compatibilidad del runtime, CPU y confianza del catálogo — revisión adicional

#### SSE4.1: requisito del artefacto de Firefox, no una regla universal de Bergamot

Firefox Source Docs indica que su función de traducción se ofrece en dispositivos que soportan SSE4.1, porque el WASM distribuido requiere SIMD. El seguimiento de Mozilla en Bugzilla aclara que la restricción se aplica al habilitar WASM SIMD en Firefox para determinadas CPU x86; el equipo decidió no dar soporte a equipos x86 sin SSE4.1 para ese artefacto. No se debe generalizar esto a todo Bergamot ni a cualquier WASM compilado: es una decisión/limitación del binario SIMD y de su política de compatibilidad.

El equipo principal del usuario, Intel Core i5-8365U, sí declara SSE4.1, SSE4.2 y AVX2 en las especificaciones oficiales de Intel. Por tanto, el requisito de CPU no bloquea el desarrollo ni la primera prueba en ese equipo. Aun así, Kalsit debe detectar las capacidades del runtime y no deducirlas únicamente del nombre de CPU.

**Política propuesta para Kalsit:**
- Primera variante: WASM SIMD, si el runtime la valida.
- No compilar ni prometer todavía una variante scalar de Bergamot: hay que confirmar que el código actual y la toolchain admiten esa configuración, y medir la penalización.
- Si más adelante se ofrece una variante sin SIMD, seleccionar el artefacto mediante detección real de características WASM, no solo mediante detección de CPU.

#### WebKitGTK / JavaScriptCore

La serie WebKitGTK 2.54 anuncia soporte para JSPI, Multi-Memory y Relaxed SIMD en WebAssembly; WebKit ya documentó soporte para WASM SIMD en Safari 16.4. Esto hace razonable continuar con Bergamot WASM en el motor elegido por Kalsit, pero no sustituye una prueba real con la versión de JavaScriptCore/WebKitGTK instalada por Debian 13. La versión de sistema y las características habilitadas pueden diferir de la última versión upstream.

El motor debe ejecutarse fuera del hilo de interfaz, preferiblemente en un Worker dedicado, y la interfaz debe recibir solo progreso/resultados. No se debe usar el hilo principal para inicializar el WASM, cargar pesos o traducir lotes de texto.

#### Relación real entre el registro GCS y Remote Settings v2

Se encontró una precisión importante que faltaba en la nota anterior. El PR oficial `mozilla/translations#1317` (fusionado el 11 de diciembre de 2025) explica que:
- el registro/dashboard de modelos obtiene el estado de despliegue haciendo coincidir el hash del modelo con los registros Remote Settings;
- el UI Firefox Models usa la colección `translations-models-v2` para consultar esos hashes;
- el registro GCS y la colección Remote Settings tienen funciones distintas: GCS aloja artefactos/metadata y Remote Settings refleja el despliegue aprobado.

Esto significa que el campo `releaseStatus: "Release"` del JSON GCS no debe tratarse como una firma criptográfica del propio JSON. Es un estado de publicación derivado al correlacionar hashes con Remote Settings. El endpoint público v2 no pudo recuperarse como JSON legible en esta auditoría, así que aún no se han inspeccionado las firmas ni los adjuntos concretos para es↔en.

La documentación de Remote Settings explica que sus colecciones ofrecen contenido firmado verificado por el cliente, revisión/aprobación y adjuntos. Por ello, el camino más sólido para Kalsit es investigar la colección v2 como fuente de confianza para los metadatos de despliegue y enlazar cada artefacto GCS mediante su hash. No basta con descargar `models.json` por HTTPS y confiar en su etiqueta Release.

**Distinción que debe mantenerse:**
- El código de ejecución Firefox consultado anteriormente sigue instanciando `translations-models` y `translations-wasm` v1.
- El dashboard/registro de modelos usa `translations-models-v2` para obtener el estado de despliegue por hash.
- No afirmar que el runtime de Firefox ya migró a v2: el PR del dashboard no prueba esa migración.
- Los pesos publicados actualmente se declaran MPL-2.0 en el README oficial; una incidencia de Mozilla sobre la licencia de los nuevos pesos recibió confirmación explícita del mantenedor de que se mantiene MPL-2.0 y se cerró con una mejora de documentación.

#### Arquitectura recomendada para la primera integración

1. **Catálogo/descubrimiento:** consultar el registro público GCS para presentar pares, arquitectura y métricas, pero tratarlo como índice de descubrimiento no firmado.
2. **Confianza de publicación:** obtener metadatos Release desde Remote Settings v2, validar su firma/cadena según el protocolo oficial y correlacionar el hash de modelo. No aceptar Nightly ni versiones sin estado Release.
3. **Descarga:** descargar desde GCS con cliente nativo Rust (no depender de CORS del navegador), validar longitud/hash del contenido descomprimido y almacenar en caché atómica.
4. **Archivos auxiliares:** antes de aceptar vocabulario y shortlist, localizar sus hashes/tamaños en registros de confianza o metadatos verificables. Si no están publicados, no presentar el conjunto como completamente verificado; resolverlo con el esquema oficial de adjuntos o rechazar el paquete.
5. **Ejecución:** entregar los buffers verificados al Worker del motor sin bloquear la UI. Mantener un único motor activo por defecto y liberar buffers temporales después de la carga.
6. **DOM:** el traductor solo recibe bloques de texto seleccionados por el adaptador; nunca debe acceder a contraseñas, campos editables, scripts, estilos ni contenido de formularios.

Fuentes:
- Firefox Source Docs, Overview of Translations: requisito SSE4.1 y arquitectura WASM local.
- Mozilla Bugzilla 1811908: decisión de no soportar el binario WASM SIMD en CPU x86 sin SSE4.1.
- Intel ARK, i5-8365U: extensiones SSE4.1/SSE4.2/AVX2.
- WebKitGTK 2.54 highlights y WebKit Safari 16.4: soporte WebAssembly SIMD/Relaxed SIMD.
- `mozilla/translations#1317`: Remote Settings v2 usado por Firefox Models UI para correlacionar hashes y estado Release.
- `mozilla/remote-settings` docs: contenido firmado, revisión y adjuntos.
- `mozilla/translations#1434`: confirmación de MPL-2.0 para los pesos actuales.

Tareas:
- [x] Confirmar que el i5-8365U dispone de SSE4.1 según Intel.
- [x] Aclarar que SSE4.1 es una restricción del WASM SIMD/entorno Firefox, no una condición universal de Bergamot.
- [x] Confirmar que WebKitGTK 2.54 incorpora avances WASM relevantes, incluida Relaxed SIMD.
- [x] Confirmar que el dashboard GCS deriva el estado Release de hashes Remote Settings v2.
- [x] Confirmar MPL-2.0 para los pesos actuales mediante declaración del mantenedor.
- [ ] Obtener y verificar registros firmados v2 actuales para es↔en y asociarlos a todos los adjuntos.
- [ ] Probar WASM SIMD y Worker en la versión WebKitGTK/JSC real de Debian 13.
- [ ] Medir memoria pico, tiempos de carga y traducción en el equipo objetivo.
- [ ] Decidir si merece la pena compilar y mantener una variante WASM sin SIMD.


#### Verificación específica de Debian 13 (Trixie)

Se comprobó el paquete oficial de Debian estable para la API GTK 4 de WebKit:
- Paquete: `libwebkitgtk-6.0-4`.
- Fuente Debian Trixie: `webkit2gtk`.
- Versión publicada actualmente en la página de paquetes consultada: `2.54.5-1~deb13u1` (actualización de seguridad).

Esto acerca la versión distribuida por Debian 13 a la serie WebKitGTK 2.54 estudiada. No obstante, el equipo puede tener una versión distinta según arquitectura, repositorios y actualizaciones instaladas. La prueba del traductor debe registrar la versión real de WebKitGTK/JavaScriptCore y comprobar WASM SIMD y Worker en ejecución; no basta con el número de la versión de Debian.

Fuente: Debian Packages, paquete `libwebkitgtk-6.0-4` en Trixie y fuente `webkit2gtk`.

Tarea:
- [x] Comprobar que Debian 13 publica la API WebKitGTK GTK4 6.0 en la serie 2.54.
- [ ] Registrar la versión exacta instalada en el entorno del usuario y verificar SIMD/Worker en tiempo de ejecución.


### Remote Settings v2: integridad por archivo y política de cliente — auditoría adicional

La inspección del PR oficial `mozilla/translations#1317`, su implementación y la especificación vigente de Remote Settings permite precisar cómo debe verificarse el paquete:

#### No confundir los metadatos GCS con los adjuntos Remote Settings

- El PR #1317 añade `pipeline/quantize/save_metadata.py`. Su `metadata.json` se genera en el directorio exportado y contiene arquitectura, tamaño descomprimido y SHA-256 del **archivo de pesos del modelo**, además de configuración/estadísticas. El código calcula esos valores leyendo el archivo `.intgemm.alphas.bin.gz`; no calcula hashes ni tamaños del vocabulario o de la shortlist.
- El mismo PR hace coincidir ese hash del modelo con `decompressedHash` de Remote Settings v2 para derivar la etiqueta de despliegue que se muestra en el registro/dashboard. Por tanto, el hash de `metadata.json` no autentica automáticamente los archivos auxiliares.
- La guía de publicación de Mozilla confirma que cada archivo se publica como un registro/adjunto independiente. Los tipos incluyen `model`, `lex`, `vocab` y, para algunos modelos, `srcvocab` y `trgvocab`.
- La especificación de Remote Settings define para cada adjunto `attachment.location`, `attachment.hash` (SHA-256 del archivo adjunto) y `attachment.size`. El cliente debe comprobar hash y tamaño de la copia descargada. Para los modelos v2, el esquema de Firefox también expone `decompressedHash` y `decompressedSize`; estos sirven para validar el contenido descomprimido del artefacto cuando el registro los incluye.

**Política de validación para Kalsit:** por cada registro/archivo, validar primero la firma de la colección; después validar el tamaño y SHA-256 del adjunto descargado tal como se sirve; si el registro incluye hash/tamaño descomprimidos, descomprimir de forma limitada y validar también esos valores. No reutilizar el hash del modelo para dar por verificados vocabulario o shortlist. Si falta un campo obligatorio para un tipo de archivo, rechazar ese archivo o paquete hasta que exista una regla documentada y verificable.

#### API y sincronización: usar el contrato recomendado

La especificación actual indica que Remote Settings v2 empezó su despliegue a finales de 2025 y define como lectura recomendada el endpoint `/v2/buckets/{bucket}/collections/{collection}/changeset?_expected={timestamp}`; el parámetro `_expected` es obligatorio. El endpoint `/v1/.../records` que aparece en el PR del dashboard demuestra cómo esa UI consultaba los registros, pero no debe confundirse con el contrato recomendado de sincronización para un cliente nuevo.

La documentación de Remote Settings **desaconseja expresamente crear clientes ad hoc** por los costes de mantenimiento, seguridad y compatibilidad. Existe un cliente Rust de Mozilla dentro de application-services que implementa sincronización y verificación de firmas. Antes de escribir un cliente propio, Kalsit debe evaluar si puede reutilizar ese componente o, como mínimo, su implementación de validación. La tabla de capacidades documenta límites distintos entre clientes; no asumir que reutilizar el cliente Rust elimina la obligación de verificar hash/tamaño de cada adjunto.

#### Firma de colección y almacenamiento seguro

La especificación documenta el proceso de confianza: validar cadena X.509 desde `x5u`, raíz fijada en el cliente, identidad `signer_id` del certificado final y firma de los registros ordenados por ID y serializados con Canonical JSON; el modo documentado es ECDSA P-384/SHA-384. La firma protege la colección y sus metadatos; la integridad de cada binario descargado se completa comprobando `attachment.hash` y `attachment.size`.

Kalsit debe aplicar la verificación antes de hacer visibles los cambios en su caché persistente. Importación, actualización y timestamp deben confirmarse atómicamente solo después de validar firma, esquema, filtros y adjuntos requeridos. Un error de descarga, certificado, firma o hash debe conservar el último estado válido y no dejar registros parciales activos.

#### Estado de evidencia y límites

- El PR #1317 confirma el uso de `translations-models-v2` por el dashboard/registro para correlacionar hash del modelo y estado de despliegue; no demuestra que el runtime de Firefox haya migrado de sus colecciones v1.
- La especificación general confirma el formato de adjuntos y el proceso de firma, y la documentación de publicación confirma registros independientes por archivo.
- El endpoint de producción de la colección no pudo recuperarse como JSON legible durante esta sesión. Por ello, **todavía no están confirmados** los IDs, versiones, filtros, hashes, tamaños ni adjuntos concretos vigentes para es↔en. Tampoco se debe afirmar que se verificaron las firmas de esos registros específicos.
- No se ha cambiado código del navegador ni se ha compilado.

Fuentes primarias:
- `mozilla/translations#1317` y `pipeline/quantize/save_metadata.py`: metadatos exportados y correlación de hash del modelo con Remote Settings.
- `mozilla/firefox-translations-models/remote_settings/README.md`: publicación de registros/adjuntos por archivo y tipos de archivo.
- Remote Settings Client Specifications: API v2, cambiosets, firma de colección y verificación de adjuntos.
- Firefox `translations.d.ts`: campos de registro de modelos, incluidos `decompressedHash`, `decompressedSize` y `attachment`.

Tareas:
- [x] Confirmar que el `metadata.json` de GCS solo calcula hash/tamaño para el archivo de pesos, no para vocabulario ni shortlist.
- [x] Confirmar que Remote Settings representa cada adjunto con su propio hash y tamaño.
- [x] Documentar la API de cambios recomendada para v2 y la política de firma de colección.
- [ ] Obtener cambioset v2 real de producción para `translations-models-v2` y revisar registros es↔en.
- [ ] Verificar en esos registros concretos `attachment.hash/size`, `decompressedHash/Size`, tipos, versiones, filtros y rutas de los tres archivos.
- [ ] Evaluar reutilización del cliente Rust Mozilla Remote Settings y el tamaño/dependencias que introduciría en Kalsit.
- [ ] Diseñar sincronización y caché transaccionales: validar todo antes de activar o reemplazar datos.


### Cliente Rust Remote Settings de Mozilla: evaluación de reutilización

Se revisó el código actual de `mozilla/application-services/components/remote_settings` (rama `main`) y su documentación Rust. La conclusión es más matizada que «reutilizar el cliente oficial»:

#### Capacidades que sí podemos aprovechar como referencia

- El crate `remote_settings` está bajo MPL-2.0 y ya implementa cambiosets v2, almacenamiento SQLite, filtros JEXL, descargas de adjuntos y SHA-256/tamaño de adjuntos.
- La característica Cargo `signatures` activa la verificación de firma de colección. El verificador comprueba la cadena de certificados contra hashes raíz fijados, el nombre esperado del certificado final y las firmas ECDSA P-384; permite rotación si alguna firma de la lista es válida.
- `get_attachment()` verifica el tamaño y SHA-256 del adjunto descargado antes de guardarlo en su almacenamiento. La documentación advierte que no impone un límite máximo de tamaño, por lo que Kalsit necesitaría límites propios antes de asignar memoria o descomprimir.
- La API de alto nivel usa UniFFI y expone `RemoteSettingsService`, clientes por colección, registros y adjuntos.

#### Bloqueo de seguridad: el flujo de sincronización actual es fail-open

El código actual documenta explícitamente que la verificación de firma todavía es «fail-safe»/no bloqueante:
- `perform_sync_operation()` inserta los cambios recibidos en SQLite antes de comprobar la firma.
- `sync()` registra el error de verificación, pero conserva los datos sincronizados y devuelve un resultado no fatal.
- La API pública UniFFI `RemoteSettingsClient::sync()` descarta el error de verificación; el servicio lo reporta como telemetría, pero el cliente no revierte la colección.
- El propio código contiene TODO para restaurar los datos empaquetados y devolver error en vez de conservar cambios no verificados.

Por tanto, **no debemos integrar el crate tal cual como raíz de confianza para Kalsit**. Habilitar `signatures` no cambia por sí solo esta política de aceptación de datos. Tampoco debemos asumir que el método público `sync()` significa «colección verificada».

#### Coste de integración

El `Cargo.toml` del crate depende de varios componentes internos de `application-services` por rutas relativas (`viaduct`, `sql-support`, `error-support`, `metrics-support`, `firefox-versioning`, `rc_crypto`), además de UniFFI y SQLite bundled. No es un crate independiente listo para añadir desde crates.io. Incorporar todo el workspace añadiría superficie, dependencias y mantenimiento desproporcionados a Kalsit.

#### Decisión recomendada

1. No añadir ahora el workspace completo de application-services.
2. Usar su código como referencia primaria para el contrato de Remote Settings, JEXL, Canonical JSON, cadena de certificados y validación de adjuntos.
3. Evaluar por separado si puede extraerse/reutilizarse una unidad pequeña y mantenible de criptografía/verificación, sin copiar una implementación incompleta ni cambiar licencias.
4. Para Kalsit, diseñar el flujo transaccional estricto: descargar cambios a staging; validar esquema, filtros, firma y certificados; descargar solo los adjuntos requeridos con límites de tamaño; verificar hash/tamaño comprimidos y descomprimidos; y solo entonces confirmar timestamp, registros y archivos en caché. Cualquier error conserva íntegramente el último estado válido.
5. No reutilizar la política fail-open de sincronización actual de Mozilla. La compatibilidad con rotación de certificados debe conservarse, pero nunca debe permitir que una colección sin firma válida se active.

Fuentes:
- `mozilla/application-services/components/remote_settings/Cargo.toml`: dependencias, licencia y feature opcional `signatures`.
- `src/client.rs`: orden de escritura/verificación, comportamiento fail-open, anclas de certificados y validación SHA-256/tamaño de adjuntos.
- `src/signatures.rs`: serialización Canonical JSON y verificación criptográfica.
- Documentación Rust oficial de `RemoteSettingsClient` y especificación de Remote Settings.

Tareas:
- [x] Identificar cliente Rust oficial y licencia MPL-2.0.
- [x] Confirmar soporte de cambiosets, SQLite, filtros JEXL y validación SHA-256/tamaño de adjuntos.
- [x] Detectar que la verificación de firmas de la sincronización actual es no bloqueante y que los datos no verificados se conservan.
- [x] Confirmar que el crate depende de varios componentes internos y no es una dependencia autónoma trivial.
- [ ] Evaluar una extracción mínima de primitivas criptográficas compatibles con Kalsit, o implementar un cliente reducido siguiendo la especificación tras revisión.
- [ ] Definir límites de tamaño, descompresión segura, validación de campos y commit atómico de catálogo/adjuntos.
- [ ] Verificar registros v2 reales de es↔en y todos sus adjuntos antes de empezar el descargador.


### Evaluación de Rustls WebPKI + Ring para verificar Remote Settings

Se compararon las primitivas criptográficas de Mozilla con bibliotecas Rust independientes y se revisaron las APIs públicas de `rustls-webpki` y `ring`.

#### Hallazgos

- `rc_crypto` de Mozilla no es una biblioteca criptográfica autónoma: su `Cargo.toml` depende de `nss-as` y de componentes internos de application-services. Su verificador `contentsignature` usa ECDSA P-384/SHA-384, valida la cadena, comprueba vigencia, ancla raíz y hostname, y exige una firma de colección de 96 bytes.
- `ring` ofrece `ECDSA_P384_SHA384_FIXED` para la firma de colección Remote Settings (r||s, 96 bytes) y `ECDSA_P384_SHA384_ASN1` para firmas ECDSA dentro de certificados X.509. No se deben intercambiar ambos formatos.
- `rustls-webpki` proporciona construcción de cadena, validación temporal, comprobación de nombre DNS/SAN y anclas de confianza explícitas. Permite además un validador EKU personalizado y una función de revisión de la ruta ya validada.
- Hay una limitación que requiere tratamiento explícito: la API documentada de `rustls-webpki` valida Extended Key Usage (EKU), pero no sustituye una comprobación completa de la extensión X.509 Key Usage. La inspección adicional podría realizarse con `x509-parser`, siempre después de validar la ruta y sin relajar las restricciones.
- El cliente histórico `mozilla-services/remote-settings-client` contiene un `RingVerifier` que combina `ring` y `x509-parser`, pero no debe copiarse como solución actual: su implementación revisada comprueba el CN en lugar del SAN exigido por la especificación actual y no ofrece por sí sola todas las validaciones de restricciones de una ruta PKIX completa.
- La especificación oficial de Remote Settings desaconseja expresamente crear clientes ad hoc por los costes de seguridad y mantenimiento, y pide consultar al equipo de Remote Settings antes de desplegar otra implementación. Esto debe formar parte de la decisión de arquitectura de Kalsit.

#### Candidato de diseño, aún no aprobado

1. Usar `rustls-webpki` para validar la ruta de certificados contra una raíz explícitamente fijada por SHA-256.
2. Comprobar SAN contra el `signer_id` esperado; no aceptar CN como sustituto.
3. Validar vigencia, restricciones de CA, path length, algoritmos permitidos y EKU esperado.
4. Inspeccionar explícitamente Key Usage y cualquier extensión que el protocolo requiera y la biblioteca no valide.
5. Usar `ring` con `ECDSA_P384_SHA384_FIXED` para la firma de colección y el formato exacto Canonical JSON + prefijo `Content-Signature:\\x00`.
6. Mantener rotación de certificados solo cuando al menos una firma de la lista sea válida bajo una cadena aceptada.
7. Probar con certificados y cambiosets reales de producción, más fixtures negativos para raíz incorrecta, SAN incorrecto, EKU/Key Usage incorrectos, certificado expirado, firma truncada, firma DER en lugar de fixed y contenido canónico alterado.

No añadir dependencias ni implementar el verificador hasta completar esa matriz de pruebas y revisar las licencias/ versiones efectivas.

#### Colección y adjuntos: evidencia nueva y límites

- La raíz pública de Remote Settings v2 se pudo leer y devolvió dinámicamente `capabilities.attachments.base_url`. Kalsit debe obtener esta dirección del documento raíz, no fijarla en código.
- La documentación actual describe v2 como un despliegue gradual iniciado a finales de 2025 y exige el endpoint `/changeset?_expected=...`; el parámetro `_expected` es obligatorio. También especifica la firma de la colección, la identidad `signer_id` y los metadatos hash/tamaño de adjuntos.
- Un informe público de Bugzilla muestra a Firefox consultando la colección `translations-models-v2` mediante una ruta API `/v1/...`. Esto vuelve a confirmar que el nombre de la colección `-v2` no debe confundirse con la versión de API utilizada por el runtime.
- El endpoint de cambioset de producción no se pudo recuperar como JSON legible durante esta revisión. Por tanto, todavía no se conocen ni se han verificado los registros, firmas, IDs y adjuntos actuales es↔en. Los metadatos GCS tampoco se pudieron recuperar directamente en esta sesión.

Fuentes:
- Remote Settings Client Specifications: https://remote-settings.readthedocs.io/en/main/client-specifications.html
- rustls-webpki API: https://docs.rs/rustls-webpki/latest/webpki/struct.EndEntityCert.html
- rustls-webpki KeyUsage: https://docs.rs/rustls-webpki/latest/webpki/struct.KeyUsage.html
- ring fixed ECDSA signature format: https://docs.rs/ring/latest/ring/signature/static.ECDSA_P384_SHA384_FIXED.html
- Mozilla rc_crypto: https://github.com/mozilla/application-services/tree/main/components/support/rc_crypto
- Cliente histórico RingVerifier: https://github.com/mozilla-services/remote-settings-client/blob/2538d6a07c28a3966b996d52596807df8c37130d/src/client/signatures/ring_verifier.rs
- Bugzilla 2007024, comentario sobre la consulta a `translations-models-v2`: https://bugzilla.mozilla.org/show_bug.cgi?id=2007024

Tareas:
- [x] Confirmar que `rc_crypto` depende de NSS y de componentes internos de Mozilla.
- [x] Confirmar el formato fixed de 96 bytes de ECDSA P-384 para la firma de colección.
- [x] Identificar `rustls-webpki` + `ring` como candidato viable para un prototipo de verificación.
- [x] Identificar la necesidad de revisar Key Usage además de EKU.
- [x] Confirmar que la URL base de adjuntos debe obtenerse dinámicamente desde la raíz Remote Settings.
- [ ] Obtener el changeset real de `translations-models-v2` y sus certificados/firmas.
- [ ] Validar el candidato con certificados reales de Mozilla y una batería de casos negativos.
- [ ] Consultar al equipo de Remote Settings antes de adoptar un cliente derivado.
- [ ] Completar la evaluación de límites de tamaño, adjuntos y commit transaccional antes del descargador.
- [ ] No implementar todavía el descargador ni aceptar modelos basándose solo en el registro GCS.


### Reconciliación del estado actual de Firefox y las colecciones v2

Se volvió a comprobar el código actual de `mozilla/gecko-dev` en la rama `master`, en lugar de depender de notas históricas sobre la migración a colecciones v2.

#### Estado observado en el código actual

- Archivo: `toolkit/components/translations/actors/TranslationsParent.sys.mjs`.
- Revisión consultada: `5a2be62a779f8ef26067cd3045a36f9339f48e50`.
- `#getTranslationModelsRemoteClient()` instancia `lazy.RemoteSettings("translations-models")`.
- `#getTranslationsWasmRemoteClient()` instancia `lazy.RemoteSettings("translations-wasm")`.
- En este archivo no aparecen los nombres `translations-models-v2` ni `translations-wasm-v2`.
- El archivo declara `VERIFY_SIGNATURES_FROM_FS = false` y explica que Firefox no comprueba firmas al cargar archivos ya guardados en disco porque hacerlo requiere red y la traducción debe funcionar offline. Esto se refiere a la verificación local al cargar desde FS; no debe interpretarse como prueba de que Firefox no verifique la colección durante la sincronización remota.

Una incidencia de octubre de 2025 documentó que Firefox 145 pasó a consultar `translations-wasm-v2` y tuvo un problema temporal de filtros. La diferencia con el código actual consultado debe tratarse como una discrepancia entre revisiones/etapas históricas, no como prueba de que el runtime actual consuma v2. La conclusión válida para esta auditoría es la que se puede reproducir en la revisión de código consultada: los clientes creados por este archivo usan los nombres v1.

#### No confundir versión de colección y versión de API

La existencia de una colección llamada `translations-models-v2` no demuestra por sí sola que el consumidor use el endpoint HTTP `/v2`. La documentación oficial de Remote Settings describe `/v2` como una API cuyo despliegue empezó a finales de 2025 y recomienda el endpoint `/changeset?_expected=...`; también documenta el uso extendido de `/v1`. Son dimensiones distintas:
- nombre/esquema de la colección;
- versión del endpoint HTTP;
- versión del cliente y del contrato de firma.

No se debe construir una URL deduciendo la versión HTTP a partir del sufijo de la colección. El endpoint de producción de la colección de traducciones sigue pendiente de lectura directa y validación.

#### Consecuencias para Kalsit

1. Mantener separadas las implementaciones de API v1 y v2 hasta saber cuál es el contrato vigente de la colección objetivo.
2. No usar el estado `Release` de GCS como prueba de autenticidad.
3. Verificar la firma de la colección y los hashes/tamaños de cada adjunto durante la descarga.
4. Guardar un manifiesto local verificable (identidad del registro, versión, hash del adjunto, hash del contenido descomprimido, motor compatible y fecha de validación).
5. En sesiones offline, volver a comprobar la integridad local contra ese manifiesto, sin requerir una consulta de red. Si el manifiesto o archivo no coincide, aislar el archivo y no cargarlo.
6. No interpretar la política de Firefox de omitir la comprobación de firmas en cada lectura desde disco como una recomendación de omitir la verificación inicial o la integridad local.

#### Evidencia de los registros v2

Se encontró una implementación independiente que documenta el esquema observado para `translations-models-v2`: `sourceLanguage`, `targetLanguage`, `fileType`, `architecture`, `version`, `decompressedHash`, `decompressedSize`, adjuntos zstd y hash/tamaño comprimidos. Es una pista técnica útil para preparar el parser, pero no se considera evidencia primaria suficiente para aceptar modelos. Los registros reales de producción, filtros y firmas siguen sin estar recuperados ni verificados.

Fuentes:
- Código actual de Mozilla: https://github.com/mozilla/gecko-dev/blob/master/toolkit/components/translations/actors/TranslationsParent.sys.mjs (revisión `5a2be62a779f8ef26067cd3045a36f9339f48e50`).
- Tipos de Firefox: https://github.com/mozilla/gecko-dev/blob/master/toolkit/components/translations/translations.d.ts (revisión `52549bb15632b2fca73f59023cdd51249ecd81de`).
- Bugzilla 1994209, nota histórica sobre la transición a `translations-wasm-v2`: https://bugzilla.mozilla.org/show_bug.cgi?id=1994209
- Remote Settings Client Specifications: https://remote-settings.readthedocs.io/en/main/client-specifications.html
- Documentación independiente del esquema de `translations-models-v2` (solo referencia secundaria, no fuente de confianza): https://tangled.org/burrito.space/peek/blob/main/apps/desktop/features/translate/DESIGN.md

Tareas:
- [x] Volver a inspeccionar los nombres de colección usados por el código Firefox actual.
- [x] Confirmar que la comprobación de firmas desde FS está desactivada en el archivo actual consultado y delimitar qué significa.
- [x] Separar nombre de colección de versión de endpoint HTTP.
- [ ] Obtener los registros reales de producción y el contrato de API utilizado por la colección de modelos v2.
- [ ] Validar firmas y adjuntos reales para español ↔ inglés.
- [ ] Diseñar y documentar el manifiesto local y la verificación offline de archivos previamente aceptados.


### Esquema real del publicador oficial de `translations-models-v2`

Se inspeccionó directamente el código del repositorio público `mozilla/firefox-translations-models`, no solo documentación secundaria. El repositorio aparece archivado y de solo lectura desde el 15 de diciembre de 2025; sus archivos sirven como evidencia del publicador usado por Mozilla, pero no demuestran por sí solos que cada registro siga vigente hoy.

#### Hallazgos reproducibles en el código

- `remote_settings/client.py` define `COLLECTION = "translations-models-v2"`, pero las URLs de servidor terminan en `/v1`. Para producción usa el bucket `main-workspace`; el modo local usa `main`. Esto confirma con código de publicación que el sufijo `-v2` del nombre de colección no determina la versión HTTP.
- El publicador comprime cada archivo con Zstandard y compara los niveles 1 y 19, conservando el archivo comprimido más pequeño.
- El adjunto se publica como `application/zstd`.
- El registro incluye `name`, `sourceLanguage`, `targetLanguage`, `architecture`, `version`, `fileType`, `filter_expression`, `decompressedSize` y `decompressedHash`.
- El adjunto Remote Settings tiene sus propios campos `hash`, `size`, `filename`, `location` y `mimetype`.
- Los tipos de archivo que el publicador reconoce incluyen `model`, `lex`, `vocab`, `srcvocab`, `trgvocab` y `qualityModel`.
- El publicador deriva los idiomas y el tipo desde el nombre del archivo. Kalsit debe validar explícitamente los nombres y los campos, no confiar ciegamente en esa convención.
- Los filtros de publicación dependen de versión y plataforma. El publicador genera expresiones JEXL para canales `default`, `nightly`, `release` y restricciones Android/Desktop.

#### Distinción entre dos generaciones del esquema

El archivo actual de tipos compartidos en `mozilla/translations/utils/common/remote_settings.py` todavía describe el esquema anterior (`fromLang`, `toLang`, `variant`) y colecciones sin sufijo v2. En cambio, el publicador archivado `firefox-translations-models/remote_settings/common.py` describe `translations-models-v2` con `sourceLanguage`, `targetLanguage`, `architecture`, `decompressedHash` y `decompressedSize`.

No mezclar ambos contratos en un único parser permisivo. Kalsit debe identificar la colección/esquema esperado y validar un conjunto cerrado de campos requeridos; cualquier migración de esquema debe ser explícita y versionada.

#### Consecuencias para la implementación de Kalsit

1. La descarga de adjuntos v2 debe tratar el contenido de red como Zstandard, verificar primero `attachment.size` y `attachment.hash` sobre los bytes descargados y después verificar `decompressedSize` y `decompressedHash` sobre el contenido descomprimido.
2. Aplicar límites independientes al tamaño comprimido, tamaño descomprimido, ratio de expansión, tiempo y memoria. No reservar memoria basándose directamente en tamaños remotos sin límites.
3. No activar un modelo hasta que firma de colección, esquema, filtros, hash del adjunto y hash descomprimido hayan pasado la validación.
4. El filtro de plataforma/canal debe evaluarse con un contexto local controlado y una implementación JEXL compatible; no ejecutar expresiones remotas como código.
5. No fijar rutas de adjuntos ni asumir que el nombre del bucket es idéntico entre entornos. Usar metadatos del servidor y el contrato validado.

#### Fuentes primarias inspeccionadas

- `mozilla/firefox-translations-models/remote_settings/client.py`: publicador, colección, rutas /v1, bucket, compresión Zstandard, metadatos y filtros.
- `mozilla/firefox-translations-models/remote_settings/common.py`: tipos `Attachment` y `ModelRecord` del esquema v2.
- `mozilla/firefox-translations-models/remote_settings/README.md`: publicación y filtros por versión/plataforma.
- `mozilla/translations/utils/common/remote_settings.py`: tipos de la generación anterior.

Limitación: todavía no se recuperaron los registros firmados de producción ni se verificaron las firmas, los filtros, los IDs o los adjuntos actuales para español ↔ inglés. El código del publicador define cómo se construyen registros, pero no sustituye la validación de los registros que Kalsit descargará.

Tareas:
- [x] Confirmar con el publicador oficial que `translations-models-v2` se consulta a través de API `/v1`.
- [x] Confirmar los campos reales del registro y del adjunto v2.
- [x] Confirmar Zstandard y hashes/tamaños en ambas capas (adjunto y contenido descomprimido).
- [x] Identificar las expresiones JEXL de canal y plataforma generadas por el publicador.
- [ ] Recuperar registros firmados actuales de producción y validar el contrato completo.
- [ ] Confirmar filtros vigentes y construir fixtures para evaluación local segura de JEXL.
- [ ] Definir límites de descarga/descompresión y pruebas contra archivos truncados, expansiones excesivas y hashes incorrectos.
- [ ] No implementar todavía el descargador ni activar modelos sin verificación de confianza completa.


### Registro oficial actual de modelos: comprobación de español ↔ inglés (28-12-2026)

Se volvió a consultar directamente el índice público oficial de modelos de Mozilla en Google Cloud Storage:

`https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/db/models.json`

El documento declara `generated: 2026-12-28T00:42:40Z` y publica el `baseUrl` del bucket. En la instantánea consultada aparecen ambos sentidos español ↔ inglés con arquitectura `base-memory` y `releaseStatus: "Release"`.

#### Registros observados

| Dirección | Arquitectura | Estado del índice | Tamaño descomprimido del modelo | SHA-256 descomprimido |
|---|---|---|---:|---|
| es → en | base-memory | Release | 31,561,787 bytes | `4aed7734152ae0045d1a69ae49c86cfda18f53c61f90e95e1d1de1c7c7c3b033` |
| en → es | base-memory | Release | 31,561,787 bytes | `3b1c399511c01c84c36fae5c0524df44096288efdc8236e182b5c97d7ad2244c` |

Cada dirección contiene tres recursos: modelo Marian/Bergamot comprimido en gzip, vocabulario SentencePiece y lexical shortlist. Son dos modelos unidireccionales distintos; no existe un único modelo bidireccional. El índice no publica tamaño/hash de vocabulario ni shortlist en esos registros, por lo que no se puede deducir el tamaño total de descarga a partir de los 31.56 MB del modelo.

#### Métricas publicadas para FLORES200-plus

- es → en: BLEU 26.85; chrF 58.0639; COMET22 0.8572.
- en → es: BLEU 27.5229; chrF 56.144; COMET22 0.854.

Son métricas del conjunto de evaluación FLORES200-plus, no una garantía de calidad en cualquier página web ni una medición de rendimiento de Kalsit.

#### Límite de confianza: índice GCS no equivale a Remote Settings firmado

El índice GCS es útil para descubrir modelos, rutas, tamaños descomprimidos, hashes y estado de publicación. No contiene por sí mismo el registro Remote Settings completo ni su firma de colección; tampoco incluye los hashes/tamaños de adjuntos Zstandard de Remote Settings v2. Por tanto:

- No usar `releaseStatus` como raíz de confianza.
- No descargar/activar modelos únicamente porque aparezcan en `models.json`.
- Mantener la verificación del changeset firmado y de cada adjunto como requisito previo a la descarga confiable.
- Verificar después el contenido descomprimido con el tamaño y SHA-256 del índice/model record que corresponda, una vez establecida la cadena de confianza.
- No convertir las rutas GCS del índice en una API de sincronización propia sin evaluar el contrato y la política de uso.

#### Advertencia de Mozilla sobre clientes Remote Settings independientes

La especificación oficial de Remote Settings desaconseja expresamente crear clientes ad hoc, señala que la fragmentación aumenta el coste de mantenimiento y seguridad, y pide consultar al equipo de Remote Settings para validar una implementación nueva. También establece que los clientes v1 deben mantenerse lo más cerca posible de los clientes existentes; la API v2 continúa en despliegue gradual. Esta advertencia cambia el criterio de diseño: antes de implementar un sincronizador propio, Kalsit debe evaluar la reutilización de un cliente oficial compatible y consultar al equipo de Mozilla. No asumir que un parser reducido propio basta para cumplir el contrato operativo.

#### Fuentes primarias

- Índice oficial GCS, instantánea generada el 28-12-2026: https://storage.googleapis.com/moz-fx-translations-data--303e-prod-translations-data/db/models.json
- README oficial de `mozilla/translations`, que identifica GCS como alojamiento de modelos y declara MPL-2.0: https://github.com/mozilla/translations/blob/main/README.md
- Especificación oficial de clientes Remote Settings, secciones de API, firma y adjuntos: https://remote-settings.readthedocs.io/en/main/client-specifications.html
- Dashboard oficial de modelos publicados: https://mozilla.github.io/translations/firefox-models/

#### Estado actualizado

- [x] Confirmar en el índice oficial actual que es → en y en → es están publicados como `base-memory` Release.
- [x] Registrar tamaño y hash SHA-256 descomprimido de ambos modelos.
- [x] Confirmar que cada sentido requiere su propio modelo y que el índice lista modelo, vocabulario y lexical shortlist.
- [x] Registrar métricas FLORES200-plus sin tratarlas como garantía de calidad web.
- [x] Identificar que el índice GCS no sustituye los registros y firmas Remote Settings.
- [x] Incorporar la advertencia oficial de Mozilla contra clientes Remote Settings ad hoc.
- [ ] Recuperar y validar el changeset firmado real de `translations-models-v2`, incluidos metadatos, certificados, filtros y registros actuales de ambos sentidos.
- [ ] Consultar al equipo de Remote Settings de Mozilla y evaluar primero el cliente oficial reutilizable.
- [ ] Obtener y verificar los metadatos reales de adjuntos comprimidos (hash, tamaño, MIME y ubicación) para es ↔ en.
- [ ] Completar pruebas negativas de firma, esquema, filtros, adjuntos y descompresión antes de diseñar el descargador.


### Evaluación del cliente Rust oficial de Remote Settings (28-12-2026)

Se inspeccionó el cliente Rust de Mozilla en `mozilla/application-services`, revisión `a6b1d205afbf7cf118051ce97705ceb1c69288c2`, para comprobar si Kalsit puede reutilizarlo en lugar de crear un cliente independiente.

#### Lo que sí ofrece

- El crate `remote_settings` está publicado bajo MPL-2.0.
- Tiene un servicio y clientes por colección, caché SQLite, sincronización por changesets, descarga de adjuntos, filtros JEXL y manejo de backoff.
- La configuración actual del cliente Rust construye URLs de producción bajo `/v2`; no debe confundirse con el runtime Gecko de escritorio inspeccionado antes, que en la revisión consultada instanciaba las colecciones legacy `translations-models` y `translations-wasm`.
- La API permite crear un cliente por nombre de colección; la lista de colecciones empaquetadas por defecto incluye `translations-models` y `translations-wasm`, pero no `translations-models-v2`.

#### Por qué no es una dependencia directa adecuada todavía

- No es un crate independiente ligero: depende de componentes internos de Application Services, incluyendo `viaduct`, `error-support`, `metrics-support`, `sql-support` y `firefox-versioning`.
- Incluye SQLite mediante `rusqlite` con `bundled`, además de JEXL, UniFFI y otras dependencias.
- La verificación de firmas es una feature opcional (`signatures`) y no está activada por defecto. El changelog de la revisión consultada dice que esa feature no está habilitada en los builds distribuidos; además, el comportamiento actual conserva los datos sincronizados y registra el error de firma como no fatal mientras se prepara el endurecimiento.
- La feature de firmas depende de `rc_crypto`, que a su vez usa `nss-as` y código interno del workspace Mozilla. No es la alternativa pequeña y autónoma `rustls-webpki + ring` que se había considerado para un prototipo.
- La lista de datos empaquetados de la revisión consultada todavía no incluye `translations-models-v2`; aunque la API de cliente admite un nombre dinámico, no demuestra por sí sola compatibilidad validada con el esquema, filtros y adjuntos actuales de esa colección.

#### Decisión provisional

No integrar el workspace de Application Services completo ni depender del crate tal cual. Tampoco copiar solo su capa de firma sin validar el contrato de certificados, serialización y política de errores. Mantenerlo como referencia oficial de comportamiento y candidato a reutilización selectiva.

Antes de implementar un cliente propio o derivado, consultar al equipo de Remote Settings de Mozilla, tal como exige su recomendación para nuevos clientes. La decisión debe priorizar una integración oficialmente aceptada, verificación estricta de firmas y compatibilidad demostrada con `translations-models-v2`.

Fuentes primarias:
- Cargo.toml del cliente Rust: https://github.com/mozilla/application-services/blob/a6b1d205afbf7cf118051ce97705ceb1c69288c2/components/remote_settings/Cargo.toml
- API pública del cliente: https://github.com/mozilla/application-services/blob/a6b1d205afbf7cf118051ce97705ceb1c69288c2/components/remote_settings/src/lib.rs
- Configuración de endpoint /v2: https://github.com/mozilla/application-services/blob/a6b1d205afbf7cf118051ce97705ceb1c69288c2/components/remote_settings/src/config.rs
- Implementación de sincronización y colecciones empaquetadas: https://github.com/mozilla/application-services/blob/a6b1d205afbf7cf118051ce97705ceb1c69288c2/components/remote_settings/src/client.rs
- Verificación de firma: https://github.com/mozilla/application-services/blob/a6b1d205afbf7cf118051ce97705ceb1c69288c2/components/remote_settings/src/signatures.rs
- Dependencias NSS de `rc_crypto`: https://github.com/mozilla/application-services/blob/a6b1d205afbf7cf118051ce97705ceb1c69288c2/components/support/rc_crypto/Cargo.toml
- Changelog de Application Services: https://github.com/mozilla/application-services/blob/a6b1d205afbf7cf118051ce97705ceb1c69288c2/CHANGELOG.md

Tareas:
- [x] Comprobar que existe un cliente Rust oficial de Remote Settings.
- [x] Revisar licencia, dependencias, endpoint, caché, JEXL, adjuntos y API por colección.
- [x] Confirmar que su verificación de firmas es opcional y no está activada por defecto.
- [x] Confirmar el acoplamiento de `rc_crypto` a NSS y Application Services.
- [x] Descartar su integración directa como dependencia pequeña de Kalsit.
- [ ] Consultar a Mozilla si existe una vía de integración recomendada para un navegador GTK/WebKitGTK independiente.
- [ ] Confirmar con pruebas contra fixtures reales que cualquier opción elegida aplica fail-closed ante firmas inválidas.


### Comparación estática del Worker de Bergamot con Firefox actual (28-12-2026)

Se inspeccionó la implementación actual de Mozilla en el repositorio `mozilla-firefox/firefox`, archivo `toolkit/components/translations/content/translations-engine.worker.js`, y se comparó con `assets/translation/worker.js` de Kalsit.

#### Compatibilidad confirmada por código

- Firefox carga el runtime con `importScripts(".../bergamot-translator.js")` y usa el global `loadBergamot`. Kalsit carga el mismo tipo de runtime de forma diferida desde su Worker clásico y comprueba que `self.loadBergamot` exista.
- Ambos inicializan el WASM con `INITIAL_MEMORY = 41,943,040` bytes (40 MiB), suministran `wasmBinary` y esperan un microtask en `onRuntimeInitialized` antes de resolver el módulo.
- Ambos construyen los pesos en `AlignedMemory`, crean una lista `AlignedMemoryList`, instancian `TranslationModel` con el mismo orden de argumentos y crean `BlockingService({ cacheSize: 0 })`.
- Kalsit libera explícitamente `VectorString`, `VectorResponseOptions` y el vector de respuestas en bloques `finally`, siguiendo el patrón de gestión de memoria de Firefox.
- La configuración de Kalsit `int8shiftAlphaAll` coincide con los dos modelos españoles `base-memory` actuales, cuyos nombres terminan en `intgemm.alphas.bin`.

Esto confirma compatibilidad estructural de las llamadas con la API pública observada; no confirma ejecución real en JavaScriptCore ni que los binarios de motor estén empaquetados correctamente.

#### Diferencias que deben resolverse antes de ampliar idiomas

1. **Precisión GEMM:** Firefox selecciona `int8shiftAll` o `int8shiftAlphaAll` según el sufijo real del archivo del modelo. Kalsit deja `int8shiftAlphaAll` fijo. Es correcto para los modelos es ↔ en actuales, pero no es una regla general para cualquier modelo. Antes de admitir más arquitecturas, derivar la precisión de metadatos validados del modelo y rechazar sufijos desconocidos.
2. **Pivote inglés:** Firefox admite uno o dos modelos y llama a `translateViaPivoting()` cuando necesita pasar por inglés. El Worker de Kalsit construye y usa un solo modelo. Por tanto, la implementación actual solo cubre traducción directa; no debe anunciar pares indirectos ni cobertura general hasta implementar y probar el pivote.
3. **Liberación de buffers JS:** Firefox transfiere los ArrayBuffers del WASM y de los archivos de modelo después de copiarlos a memoria WASM para facilitar que se liberen las copias JS. Kalsit aún no lo hace. Es una optimización relevante para el pico de RAM, pero no copiarla a ciegas: hay que verificar primero si la versión efectiva de JavaScriptCore/WebKitGTK soporta de forma segura `ArrayBuffer.prototype.transfer()` o una alternativa de transferencia compatible.
4. **Limpieza de texto:** Firefox añade un ajuste específico de puntuación CJK además de conservar espacios y eliminar soft hyphens. Kalsit solo conserva espacios y elimina soft hyphens. No es un bloqueo para es ↔ en, pero se debe contemplar antes de declarar cobertura CJK.

#### Integración WebKitGTK todavía sin validar

- El runtime `bergamot-translator.js` y el binario `.wasm` no están presentes todavía en `assets/translation/`; la ruta de empaquetado debe producir artefactos fijados a una revisión y aplicar el parche GEMM de Mozilla.
- No se ha ejecutado el Worker dentro de JavaScriptCore/WebKitGTK. La carga de un Worker clásico y los `fetch()` al esquema personalizado `kalsit-translation://` siguen pendientes de una prueba mínima en WebKitGTK.
- El host usa un WebView dedicado que no está insertado en la jerarquía GTK. No se ha demostrado todavía que su ciclo de vida y ejecución de scripts funcionen sin realizarlo/parentarlo; no asumir que el handshake `host-ready` basta.
- La documentación de WebKit confirma que las marcas `secure`, `local` y `display-isolated` definen propiedades de seguridad del esquema, pero no prueban por sí solas la compatibilidad de Workers o Fetch con ese esquema personalizado.

#### Decisión técnica

No hace falta reescribir el Worker de Kalsit: la secuencia central de inicialización y construcción de Bergamot está alineada con Firefox. Los siguientes trabajos deben concentrarse en empaquetado reproducible de los artefactos, compatibilidad real del esquema/Worker en WebKitGTK, ciclo de vida del WebView oculto y gestión de memoria. No añadir UI hasta resolver estas incógnitas.

Fuentes:
- Worker actual de Firefox: https://github.com/mozilla-firefox/firefox/blob/main/toolkit/components/translations/content/translations-engine.worker.js
- Gestión de ciclo de vida del motor Firefox: https://github.com/mozilla-firefox/firefox/blob/main/toolkit/components/translations/content/translations-engine.sys.mjs
- WebKitGTK 6.0, seguridad de esquemas: https://webkitgtk.org/reference/webkitgtk/unstable/method.SecurityManager.register_uri_scheme_as_secure.html
- WebKitGTK, carga de URI en WebView: https://webkitgtk.org/reference/webkit2gtk/stable/method.WebView.load_uri.html

Tareas:
- [x] Comparar la inicialización WASM de Kalsit con el Worker actual de Firefox.
- [x] Confirmar por código la secuencia de 40 MiB y el microtask en `onRuntimeInitialized`.
- [x] Comparar la construcción de `TranslationModel` y `BlockingService`.
- [x] Identificar que la precisión GEMM fija de Kalsit solo es válida para los modelos actuales es ↔ en.
- [x] Identificar que Kalsit todavía no implementa el pivote inglés de Firefox.
- [x] Identificar la liberación de ArrayBuffers como una optimización pendiente y dependiente de compatibilidad JSCore.
- [ ] Crear/obtener artefactos Bergamot reproducibles desde la revisión fijada y aplicar el parche GEMM requerido.
- [ ] Probar Worker clásico, `importScripts`, Fetch y CSP bajo el esquema `kalsit-translation://` en WebKitGTK 2.54.
- [ ] Verificar y corregir el ciclo de vida del WebView host no parentado/realizado.
- [ ] Comprobar soporte de transferencia de ArrayBuffer en la versión efectiva de JavaScriptCore.
- [ ] Implementar precisión GEMM explícita y pivote inglés antes de ampliar el catálogo de idiomas.

### Actualización del pin y receta de compilación de Bergamot según Firefox actual (28-12-2026)

La inspección del moz.yaml en Firefox, revisión 852474798f107a0988f211a7efe068a092cecf21, revela que Mozilla ya avanzó el pin de mozilla/translations desde la revisión que se había registrado en la auditoría inicial.

- Release: v0.6.0.
- Revisión actualmente fijada por Firefox: eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d.
- Licencia declarada: MPL-2.0.
- La revisión anterior usada en el análisis inicial (1de4a085d3a7afb625c51a60aabb5ad298e4059f) está 74 commits detrás de la nueva revisión.

#### Compatibilidad de la API entre ambos pins

Se compararon en ambas revisiones:
- inference/wasm/CMakeLists.txt;
- inference/wasm/bindings/bergamot-translator.d.ts;
- inference/wasm/bindings/service_bindings.cpp;
- inference/wasm/patch-artifacts-import-gemm-module.sh.

Los cuatro archivos son idénticos entre los dos commits. El script inference/scripts/build-wasm.py sí tiene cambios, pero la diferencia detectada se limita al encabezado AUTO-GENERATED del JS resultante; la configuración de compilación, el parche GEMM, el wrapper loadBergamot(Module), y el toolchain Emscripten 3.1.8 siguen siendo los mismos en los fragmentos revisados. Esto no sustituye una prueba binaria, pero no se encontró un cambio de API WASM que rompa el Worker actual de Kalsit.

#### Flujo de build de Mozilla

El build-bergamot.py de Firefox:
1. Lee la revisión exacta desde moz.yaml.
2. Clona/actualiza mozilla/translations a ese commit.
3. Ejecuta la tarea inference-build-wasm, usando Docker por defecto (o host solo si se solicita explícitamente).
4. El script upstream fija Emscripten SDK 3.1.8 desde su submódulo.
5. Genera bergamot-translator.js y .wasm.
6. Aplica patch-artifacts-import-gemm-module.sh.
7. Envuelve el JS generado como loadBergamot(Module), añade instrumentación de crecimiento de memoria y comprime el WASM como Zstandard para el flujo de Firefox.

Para Kalsit, la parte esencial es fijar el commit y submódulos, reproducir el build, aplicar GEMM y conservar el JS/WASM sin modificaciones no documentadas. No se debe copiar el script completo de Firefox si eso obliga a incorporar su árbol de herramientas o Taskcluster. Se puede preparar un wrapper de mantenedor pequeño que invoque el build upstream fijado, pero solo después de validar las dependencias reales del script y la salida.

#### Decisión actualizada

- Adoptar como referencia de artefactos el pin que Firefox declara ahora: eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d.
- No seguir generando artefactos desde el pin antiguo sin una razón documentada.
- Mantener Emscripten 3.1.8 y el parche GEMM como parte del build reproducible.
- No exigir a los usuarios de Kalsit que instalen Emscripten o Docker para usar el navegador; esos requisitos corresponden al proceso de mantenimiento/publicación de artefactos, no al runtime.
- Registrar hash SHA-256, tamaño, versión del motor, commit fuente y parámetros de build de cada artefacto empaquetado.

Fuentes primarias:
- Firefox moz.yaml: https://github.com/mozilla-firefox/firefox/blob/852474798f107a0988f211a7efe068a092cecf21/toolkit/components/translations/bergamot-translator/moz.yaml
- Script de integración de Firefox: https://github.com/mozilla-firefox/firefox/blob/852474798f107a0988f211a7efe068a092cecf21/toolkit/components/translations/bergamot-translator/build-bergamot.py
- Documentación de build de Firefox: https://github.com/mozilla-firefox/firefox/blob/852474798f107a0988f211a7efe068a092cecf21/toolkit/components/translations/docs/resources/03_bergamot.md
- Build WASM upstream fijado: https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/inference/scripts/build-wasm.py
- API TypeScript WASM: https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/inference/wasm/bindings/bergamot-translator.d.ts
- Parche GEMM: https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/inference/wasm/patch-artifacts-import-gemm-module.sh

Tareas:
- [x] Reconsultar el pin real que Firefox mantiene en su moz.yaml actual.
- [x] Comparar la API WASM y el parche GEMM entre el pin anterior y el vigente.
- [x] Confirmar que el script upstream fija Emscripten 3.1.8 y genera el wrapper loadBergamot.
- [ ] Actualizar la referencia de fuente fijada en la futura receta de artefactos de Kalsit.
- [ ] Crear un wrapper de build reproducible y mínimo, sin incorporar Taskcluster ni el workspace de Firefox.
- [ ] Generar artefactos desde el nuevo pin en un entorno de mantenedor y verificar sus hashes.


#### Ejecución del build upstream sin Taskcluster ni Docker

Se inspeccionó inference/scripts/detect_docker.py y Taskfile.yml en el pin eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d.

- detect_docker.py permite ejecución en host si ALLOW_RUN_ON_HOST=1; sin esa variable exige ejecutarse dentro de Docker.
- El build-bergamot.py de Firefox invoca Task y usa Docker por defecto, por lo que no conviene copiar ese wrapper a Kalsit.
- El script upstream inference/scripts/build-wasm.py se puede ejecutar directamente con ALLOW_RUN_ON_HOST=1. Él mismo actualiza submódulos, instala/activa Emscripten 3.1.8, configura CMake, ejecuta make, aplica el parche GEMM y genera el JS con loadBergamot(Module).
- Este camino evita depender de Taskcluster, del wrapper de Firefox y de Docker; sí exige un entorno de mantenedor con git, Python 3, CMake, Make y las herramientas nativas necesarias para compilar. No se ha ejecutado el build.

La receta de Kalsit puede clonar el commit exacto, ejecutar el script upstream en modo host y copiar los dos artefactos resultantes al directorio de recursos del navegador. Antes de escribirla, falta revisar las dependencias nativas declaradas por el CMake del pin y decidir cómo fijar/verificar hashes de salida.


### Build de Bergamot: submódulos realmente necesarios y problema del build upstream (28-12-2026)

La revisión del árbol y CMake del pin eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d permitió concretar mejor el proceso de build.

#### Submódulos utilizados por la ruta WASM

La configuración WASM activa SentencePiece, intgemm y ONNX SGEMM. Los submódulos directamente relevantes son:

| Ruta | Revisión fijada |
|---|---|
| inference/3rd_party/emsdk | 2346baa7bb44a4a0571cc75f1986ab9aaa35aa03 (Emscripten 3.1.8) |
| inference/marian-fork/src/3rd_party/sentencepiece | ae41b7740d7006596bb9257e83340b2620db9d00 |
| inference/marian-fork/src/3rd_party/intgemm | f7401513da71758dacce52fed1c7855549abee59 |
| inference/marian-fork/src/3rd_party/onnxjs | 924924b08e9596b41aeebada4a172f026be95f5a |
| inference/marian-fork/src/3rd_party/onnxjs/deps/eigen | fff37f4ca0397af9ed7e04f3bd6b893a1ea2b08e |

La ruta WASM excluye explícitamente ssplit-cpp en inference/3rd_party/CMakeLists.txt. NCCL, FBGEMM y Ruy no son dependencias de la configuración WASM x86 actual. Los demás submódulos del repositorio incluyen componentes de entrenamiento y no deben descargarse sin necesidad.

#### Problema del script upstream de build

No conviene ejecutar directamente inference/scripts/build-wasm.py como receta final de Kalsit:

- ensure_git_submodules() ejecuta git submodule update --init --checkout --recursive desde la raíz sin limitar rutas. Eso puede descargar submódulos ajenos al build WASM.
- Además, inference/marian-fork/CMakeLists.txt contiene otro git submodule update --init --recursive --no-fetch sin comprobar el resultado. Aunque no descargue por red con --no-fetch, puede intentar recorrer submódulos que Kalsit no necesita.
- El build script upstream es válido para el flujo de desarrollo de Mozilla, pero no está optimizado para el paquete reducido que queremos mantener.

#### Receta de mantenedor que debe prepararse

La receta propia debe:
1. Clonar y fijar el repositorio exactamente en eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d.
2. Inicializar recursivamente solo los submódulos requeridos por la ruta WASM.
3. Usar el Emscripten SDK fijado por el submódulo, versión 3.1.8.
4. Evitar las dos actualizaciones globales de submódulos durante CMake; usar una modificación temporal y explícita del checkout de build, nunca alterar el código fuente del repositorio Kalsit ni actualizar dependencias arbitrariamente.
5. Configurar CMake con COMPILE_WASM=on, WORMHOLE=off y GIT_SUBMODULE=OFF; compilar con emmake.
6. Aplicar el parche GEMM upstream.
7. Generar el wrapper loadBergamot(Module) de forma reproducible, siguiendo la transformación documentada por Firefox.
8. Verificar que ambos artefactos esperados existan, registrar SHA-256/tamaño, commit fuente, commits de submódulos y versión Emscripten.
9. No copiar artefactos a assets/translation ni activarlos hasta que la verificación final termine correctamente.

No se ha creado todavía el script de build: falta revisar las dependencias transitivas de los tres submódulos y definir una forma limpia de omitir la actualización no acotada de submódulos en CMake sin mantener un fork del motor.

Fuentes:
- Build WASM del pin: https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/inference/scripts/build-wasm.py
- CMake principal de inferencia: https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/inference/CMakeLists.txt
- CMake de dependencias: https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/inference/marian-fork/src/3rd_party/CMakeLists.txt
- Submódulos fijados: https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/.gitmodules

### Corrección del ciclo de vida del WebView interno de traducción (28-12-2026)

La inspección del flujo real de creación de ventana mostró que TranslationHost construía el WebView y llamaba load_uri antes de insertarlo en cualquier jerarquía GTK. El widget quedaba retenido en Rust, pero sin padre GTK ni garantía de estar mapeado. Eso dejaba sin resolver la ejecución del documento host y su Worker.

Se corrigió el ciclo de vida en dos commits:
- TranslationHost ahora crea el WebView y registra sus callbacks, pero no carga el documento durante el constructor.
- Se añadió attach_to_overlay(), que inserta el WebView en un GtkOverlay de la ventana con tamaño 1×1, opacidad cero, sin eventos de puntero y sin foco. Los widgets overlay no afectan al tamaño mínimo/natural del hijo principal.
- Se añadió start(), que espera a que el WebView esté realmente mapeado en GTK (usa is_mapped() o el primer evento map) antes de llamar load_uri(). El inicio se solicita después de window.present().
- La ventana ahora usa GtkOverlay como raíz visual y mantiene la caja principal existente como hijo. No se ha añadido UI visible.

Esto elimina el estado de WebView completamente huérfano y hace que el documento host tenga un lugar en el árbol GTK de la ventana. No demuestra todavía que JavaScriptCore ejecute el Worker correctamente en todos los entornos; esa verificación sigue pendiente de una prueba local en WebKitGTK 2.54.

Fuentes:
- GtkOverlay no incorpora el tamaño de los overlays al medir el hijo principal: https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/struct.Overlay.html
- GtkOverlay::add_overlay: https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/struct.Overlay.html
- GtkWidget::set_can_target: https://docs.gtk.org/gtk4/method.Widget.set_can_target.html
- GtkWidget::set_focusable: https://docs.gtk.org/gtk4/method.Widget.set_focusable.html

Commits de Kalsit:
- 0797d8591bdc188296d8edfdfccad2b32f96f62e — primera inserción del WebView en overlay.
- 5b7b0c7017503e69fe8aea932f6b9dc589364718 — GtkOverlay como raíz de ventana.
- a8cb2f8f04cb9e6e949578bc09b88812ab021775 — separar attach de start.
- a659cb3a1e1bc229e5e7effd031d4a3254da5e31 — cargar host después de presentar la ventana.

Tareas:
- [x] Identificar submódulos que la ruta WASM realmente referencia.
- [x] Detectar la actualización global innecesaria de submódulos en el script upstream.
- [x] Detectar la segunda actualización no acotada en CMake de Marian.
- [x] Insertar el WebView de traducción en la jerarquía GTK sin alterar el diseño visible.
- [x] Diferir load_uri hasta después de presentar la ventana.
- [ ] Revisar dependencias transitivas de SentencePiece, intgemm y ONNXJS.
- [ ] Diseñar y revisar el parche temporal que evita las actualizaciones globales de submódulos.
- [ ] Crear la receta propia de build sin copiar Taskcluster ni el wrapper completo de Firefox.
- [ ] Probar en WebKitGTK real el handshake host-ready, Worker clásico, importScripts y Fetch sobre kalsit-translation://.

La inspección recursiva de los tres submódulos confirma que SentencePiece, intgemm y Emscripten no declaran submódulos anidados. ONNXJS sí declara uno: Eigen en inference/marian-fork/src/3rd_party/onnxjs/deps/eigen, fijado en fff37f4ca0397af9ed7e04f3bd6b893a1ea2b08e. Por tanto, el conjunto de checkout recursivo para WASM incluye cuatro rutas principales y el submódulo Eigen anidado dentro de ONNXJS.

- 12d60a503060027afe1b8cf5adb06c3be8f467e8 — esperar al estado mapped del WebView antes de cargar el host.


### Restricción de navegación del host interno de traducción (28-12-2026)

Se añadió una política explícita al WebView privilegiado de TranslationHost:

- En `NavigationAction`, el host solo acepta el URI exacto `kalsit-translation://assets/translation/host.html`.
- Si la decisión no puede convertirse a `NavigationPolicyDecision`, no contiene acción/request/URI o apunta a cualquier otro destino, se rechaza.
- Todas las decisiones `NewWindowAction` se rechazan; el host no puede abrir ventanas ni pestañas.
- Las demás decisiones se dejan al comportamiento normal de WebKit, ya que esta política no debe interferir con solicitudes de recursos como los scripts del host o el Worker.
- Se añadió una función pura con pruebas para la comparación exacta del URI autorizado y varios destinos no permitidos.

Esto limita las navegaciones del documento principal; no sustituye CSP ni la validación del esquema personalizado. Los recursos del host siguen gobernados por CSP y por el registro nativo del esquema. La política todavía requiere compilación y prueba manual del usuario para confirmar el comportamiento real en WebKitGTK instalado.

Referencias API verificadas para la dependencia exacta `webkit6 0.6.1`:
- `WebView::connect_decide_policy`: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- `NavigationPolicyDecision::navigation_action`: https://docs.rs/webkit6/0.6.1/webkit6/struct.NavigationPolicyDecision.html
- `NavigationAction::request`: https://docs.rs/webkit6/0.6.1/webkit6/struct.NavigationAction.html
- `URIRequest::uri`: https://docs.rs/webkit6/0.6.1/webkit6/struct.URIRequest.html
- `PolicyDecisionType`: https://docs.rs/webkit6/0.6.1/webkit6/enum.PolicyDecisionType.html
- Política `decide-policy` de WebKit: https://webkitgtk.org/reference/webkitgtk/stable/signal.WebView.decide-policy.html

Commit:
- 788f004f1a56cf0f79d271dd77d2a41d29fdf792 — restringir navegación del host.
- 00bb1f0a43b83f94f016f42495805095d918c630 — importar explícitamente el trait de conversión dinámica de GLib.

Tareas:
- [x] Restringir navegación del host al documento interno exacto.
- [x] Rechazar solicitudes de nuevas ventanas.
- [x] Añadir pruebas unitarias de la lista permitida de URI.
- [ ] Confirmar con compilación local que los bindings coinciden con la API documentada.
- [ ] Probar que el host carga normalmente y que el Worker clásico sigue pudiendo cargar `worker.js` y los artefactos internos.


### Cierre de dependencias de la ruta WASM de Bergamot (28-12-2026)

Se revisaron los CMakeLists del commit fijado y de los submódulos en sus revisiones exactas.

#### Dependencias confirmadas

- SentencePiece se construye desde su submódulo y trae sus componentes auxiliares en `third_party/` (Abseil, darts-clone, esaxx y protobuf-lite); no declara submódulos Git adicionales.
- intgemm compila su biblioteca estática desde su propio árbol; no declara submódulos adicionales. En esta configuración se desactivan sus tests con `INTGEMM_DONT_BUILD_TESTS=ON`.
- ONNXJS añade `src/wasm-ops`; su ruta SGEMM requiere Eigen, que sí es un submódulo anidado de ONNXJS. La revisión fijada de Eigen es `fff37f4ca0397af9ed7e04f3bd6b893a1ea2b08e`, procedente de `abhi-agg/eigen-git-mirror`.
- El código de Bergamot en `inference/3rd_party` omite ssplit-cpp para COMPILE_WASM.
- La configuración de Marian para WASM compatible activa SentencePiece, intgemm y ONNX SGEMM; desactiva FBGEMM, NCCL, Ruy, MKL y los hilos por defecto de esa ruta.
- SentencePiece activa TCMalloc de forma opcional por defecto. La receta de Kalsit debe pasar `SPM_ENABLE_TCMALLOC=OFF` para evitar una dependencia del sistema que no aporta nada necesario al runtime WASM.
- La ruta de build usa Emscripten 3.1.8 fijado por el submódulo. El código C++ se compila con el toolchain de Emscripten; no necesita instalar un compilador nativo separado para compilar los objetivos WASM.

#### Estrategia de build controlado

El build oficial hace dos actualizaciones de submódulos demasiado amplias para nuestro paquete:
1. `build-wasm.py` inicializa todos los submódulos recursivamente desde la raíz.
2. `inference/marian-fork/CMakeLists.txt` ejecuta otra actualización recursiva con `--no-fetch`, sin comprobar el resultado.

La receta de Kalsit no debe llamar al flujo `main()` de `build-wasm.py`. Debe hacer lo siguiente en un checkout temporal y separado del repositorio Kalsit:

1. Clonar `mozilla/translations` y fijar exactamente `eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d`.
2. Inicializar solo `inference/3rd_party/emsdk`, `inference/marian-fork/src/3rd_party/sentencepiece`, `inference/marian-fork/src/3rd_party/intgemm` y `inference/marian-fork/src/3rd_party/onnxjs`, con recursividad para que ONNXJS reciba Eigen.
3. Verificar los HEAD de cada submódulo contra los gitlinks del commit fijado.
4. Aplicar un parche temporal, exacto y comprobado al checkout de build que quite únicamente el bloque `execute_process(git submodule update ... --no-fetch)` de Marian. El parche debe fallar si el bloque esperado no aparece exactamente una vez.
5. Configurar con `COMPILE_WASM=ON`, `GIT_SUBMODULE=OFF` y `SPM_ENABLE_TCMALLOC=OFF`, usando el Emscripten activado del submódulo.
6. Compilar, ejecutar el parche GEMM y generar el wrapper `loadBergamot(Module)` siguiendo el proceso de Firefox.
7. Guardar los artefactos fuera de `assets/translation`, registrar SHA-256/tamaño y metadatos de todas las revisiones; no activarlos hasta verificar la salida.

El parche GEMM oficial modifica el JS generado mediante una sustitución de texto y añade `import-gemm-module.js`. La receta propia debe comprobar que el punto de inserción aparece exactamente una vez y evitar que una segunda ejecución duplique el código. No se debe editar el repositorio fuente ni mantener un fork de Bergamot para este ajuste.

#### Estado

- [x] Confirmar las dependencias transitivas de SentencePiece, intgemm y ONNXJS.
- [x] Confirmar que Eigen es el único submódulo anidado de la ruta WASM seleccionada.
- [x] Identificar el interruptor para desactivar TCMalloc opcional.
- [x] Definir el alcance exacto del checkout temporal y del parche a Marian.
- [x] Crear y revisar estáticamente el script de build reproducible; falta ejecutarlo.
- [ ] Probar el script en un entorno de mantenedor; no se ha compilado Bergamot.
- [ ] Verificar los artefactos y registrar sus hashes antes de incorporarlos a Kalsit.

Fuentes fijadas:
- https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d/inference/CMakeLists.txt
- https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d/inference/marian-fork/CMakeLists.txt
- https://github.com/mozilla/translations/blob/eea6e5a80aa4ddd86d/inference/marian-fork/src/3rd_party/CMakeLists.txt
- https://github.com/browsermt/sentencepiece/blob/ae41b7740d7006596bb9257e83340b2620db9d00/CMakeLists.txt
- https://github.com/kpu/intgemm/blob/f7401513da71758dacce52fed1c7855549abee59/CMakeLists.txt
- https://github.com/browsermt/onnxjs/blob/924924b08e9596b41aeebada4a172f026be95f5a/CMakeLists.txt
- https://github.com/abhi-agg/eigen-git-mirror/tree/fff37f4ca0397af9ed7e04f3bd6b893a1ea2b08e


### Receta reproducible inicial para generar Bergamot WASM (28-12-2026)

Se añadió `tools/build-bergamot-wasm.sh` en la rama de trabajo.

Qué hace:
- Clona/fija el código fuente en el commit `eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d`.
- Inicializa únicamente Emscripten, SentencePiece, intgemm y ONNXJS con su Eigen anidado; comprueba que cada HEAD coincide con el gitlink esperado.
- Modifica temporalmente el CMake de Marian dentro del checkout de build para omitir su segunda actualización recursiva de submódulos. La sustitución falla si el bloque no aparece exactamente una vez.
- Instala/activa Emscripten 3.1.8, configura explícitamente la ruta WASM y desactiva tests, TCMalloc opcional y dependencias no usadas.
- Compila, inserta el módulo GEMM con una comprobación de unicidad y crea el wrapper `loadBergamot(Module)` esperado por el Worker de Kalsit.
- Verifica la cabecera WASM, registra tamaño y SHA-256 de los artefactos y las revisiones de los submódulos en `MANIFEST.txt`.

Uso previsto, desde la raíz del repositorio:

```bash
bash tools/build-bergamot-wasm.sh
```

Por seguridad y para no llenar RAM, el script usa dos trabajos de compilación por defecto; se puede aumentar explícitamente con `JOBS=4` si el equipo lo permite.

Los archivos resultantes quedan en `${XDG_CACHE_HOME:-~/.cache}/kalsit/bergamot-build/output/`. El script no copia ni activa nada en `assets/translation`, no modifica el repositorio de Kalsit y no crea un fork de Bergamot.

**Estado:** revisión estática del script únicamente. No se ha ejecutado, no se ha instalado Emscripten, no se ha compilado Bergamot y no se ha verificado el formato final de los artefactos. Antes de usar el motor en el navegador aún deben probarse el host WebKit, Worker, carga de WASM, modelos y traducciones reales.

Commit:
- 50dc9798180fb215c821626890c981f0e9b6cc2a — añadir receta de build fijada.
- ef8742ee0877fd8dc3398558d7129525a22c5d7e — registrar las revisiones de submódulos y artefactos en el manifiesto.


### CSP del host y permiso mínimo para WebAssembly (28-12-2026)

La revisión del host detectó que la política CSP original permitía scripts propios, pero no declaraba `'wasm-unsafe-eval'`. Bergamot inicializa un módulo WebAssembly desde el Worker; una política con `script-src` explícito puede bloquear la compilación/instanciación de WASM si no autoriza esa capacidad.

Cambio aplicado en `assets/translation/host.html`:
- `script-src 'self' 'wasm-unsafe-eval'`
- Se mantiene `default-src 'none'`.
- Se mantiene `worker-src 'self'`.
- Se mantiene `connect-src 'self'`.
- No se habilita `'unsafe-eval'`, por lo que no se abre evaluación arbitraria de JavaScript.

La documentación de CSP distingue `'wasm-unsafe-eval'` de `'unsafe-eval'`: el primero permite compilar/instanciar WebAssembly sin habilitar `eval()` ni `Function()`. Referencia: https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Security-Policy/script-src

También se confirmó en el código actual que `src/translation_assets.rs` sirve como recursos embebidos los tres archivos `host.html`, `host.js` y `worker.js`, con MIME JavaScript/HTML correspondiente; por tanto, el Worker tiene una ruta registrada en el esquema personalizado y no necesita una carpeta física de recursos desplegada junto al ejecutable.

La API de esquemas personalizados de WebKit está diseñada para atender cargas de documentos y subrecursos; la documentación de WPE/WebKit también describe su uso con Fetch y XMLHttpRequest: https://wpewebkit.org/blog/06-integrating-wpe.html. Esto no sustituye la prueba real de `new Worker()`, `importScripts()` y `fetch()` en la versión WebKitGTK instalada por Kalsit.

- [x] Autorizar únicamente WebAssembly en la CSP del host.
- [x] Confirmar que los recursos del host y Worker están registrados en el esquema.
- [ ] Verificar en ejecución Worker clásico, `importScripts()`, Fetch y WASM con WebKitGTK 2.54.x.


### Revisión del ciclo de inicialización del Worker (28-12-2026)

Se añadió un estado `initializing` al Worker para impedir dos inicializaciones simultáneas. Antes, dos mensajes `initialize` recibidos mientras se descargaban los archivos podían superar las comprobaciones `initialized/engine` y crear dos instancias WASM en paralelo, elevando innecesariamente el consumo de memoria.

El flujo ahora:
- Marca la inicialización antes de comenzar operaciones asíncronas.
- Rechaza una segunda inicialización mientras la primera está activa.
- Restablece el indicador en `finally`, incluso si la validación, descarga o creación del motor falla.
- Comprueba `shuttingDown` después de la descarga de recursos y después de inicializar WASM, evitando continuar hacia la creación del modelo si el host solicitó cierre.

No se ha añadido una política de reintentos automática; los errores siguen llegando como `initialization-error` para que el controlador nativo decida el siguiente paso.

Commit:
- `d1ca78f` — proteger el ciclo de inicialización del Worker.

Verificación pendiente: prueba de dos comandos `initialize` consecutivos, cierre durante descarga, cierre durante inicialización WASM y recuperación tras un error.


### Recuperación del host ante fallos del Worker (28-12-2026)

Se endureció `assets/translation/host.js`:
- Si el Worker emite un error no controlado o un `messageerror`, el host elimina su referencia, termina esa instancia y notifica el error a Rust.
- Si la creación del Worker o el primer `postMessage` falla sincrónicamente, el host informa el fallo por el canal nativo y vuelve a propagar la excepción.
- En el siguiente comando de inicialización se podrá crear una instancia limpia, sin conservar una referencia a un Worker que ya falló.

El documento host permanece listo; el fallo del Worker no se confunde con la pérdida del WebView o del canal nativo. El controlador todavía debe decidir cuándo reintentar y cuándo mostrar el error.

Commit:
- `2e5be39` — recuperar el host tras fallos del Worker.

Verificación pendiente: forzar errores de creación, ejecución y transferencia de mensajes en WebKitGTK; confirmar que el siguiente intento crea un Worker nuevo.

## Eolie: funciones para evaluar en Kalsit

Estas ideas quedan en la hoja de ruta como investigación futura. No se implementan ni se investigan ahora; la prioridad de trabajo continúa siendo completar y validar el sistema de traducción.

- [?] **Bloqueador de anuncios:** estudiar cómo lo resuelve Eolie y compararlo con Brave, incluyendo listas de filtros, rastreadores, excepciones por sitio, actualización, consumo y compatibilidad con WebKitGTK. Evitar motores duplicados.
- [?] **Perfiles de navegación:** evaluar sesiones con almacenamiento y datos separados, aprovechando primero los mecanismos nativos de WebKitGTK.
- [?] **Navegación privada por página:** estudiar si puede ofrecerse aislamiento privado por pestaña/página de forma segura y comprensible, sin confundirlo con perfiles persistentes.
- [?] **Modo lector:** estudiar extracción del contenido principal, legibilidad, accesibilidad y límites en páginas dinámicas.
- [?] **Descarga de imágenes y vídeos:** evaluar detección, formatos, restricciones de origen, permisos y una experiencia de descarga segura.

**Decisiones de interfaz:** se mantienen las pestañas horizontales tradicionales. Las pestañas verticales quedan descartadas para Kalsit; no se adoptarán como parte de esta investigación.

**Regla:** observar Eolie y Brave como referencias, no copiar su arquitectura ni asumir que sus implementaciones son compatibles. Antes de adoptar una solución, aplicar la ficha de evaluación de licencia, dependencias, acoplamiento, seguridad y mantenimiento ya definida en este documento.

### Auditoría del límite de confianza de la caché de modelos (28-12-2026)

Se revisó el código actual de `src/translation_assets.rs`, `src/translation_host.rs`, `src/profile.rs`, `src/translation.rs` y los módulos de integridad/actualización de listas de amenazas.

#### Estado real encontrado

- `profile::translation_models_path()` prepara un directorio privado para modelos descomprimidos, con permisos restrictivos en Unix.
- `translation_assets` sirve archivos de ese directorio después de comprobar confinamiento de ruta, enlaces simbólicos y tamaño máximo por archivo.
- `TranslationEnginePayload::validate()` valida el formato de las rutas internas y la pareja de idiomas, pero no acredita la integridad de los bytes.
- El Worker vuelve a limitar rutas y tamaños durante Fetch, pero tampoco verifica SHA-256.
- `Cargo.toml` ya incluye `sha2 = 0.10`; no hace falta añadir otra dependencia para SHA-256.
- No existe todavía un gestor de descarga/instalación de modelos ni un manifiesto local de modelos. Por tanto, no hay una ruta completa que descargue, verifique y active los modelos. No debe describirse la caché actual como una caché ya verificada.

#### Reutilización correcta

`threat_store.rs` y `threat_update.rs` ofrecen patrones útiles: límites de descarga, SHA-256, archivos temporales creados con `create_new`, permisos privados, `sync_all`, reemplazo atómico y conservación del snapshot anterior ante errores. Se reutilizarán esos principios, pero no el formato ni el parser de listas de amenazas: los modelos tienen varios archivos, compresión y metadatos distintos.

#### Diseño requerido antes de activar modelos

1. Obtener un registro de modelos de una fuente de confianza y validar su firma/contrato, esquema cerrado, filtros y cadena de certificados antes de aceptar sus metadatos.
2. Descargar adjuntos solo desde la base de URL autorizada que anuncie el servicio; imponer límites separados de bytes comprimidos, bytes descomprimidos, relación de expansión, tiempo y memoria.
3. Verificar el tamaño y SHA-256 del adjunto descargado y, después de descomprimirlo, el tamaño y SHA-256 del contenido final.
4. Instalar todos los archivos de una pareja de idiomas en un directorio de staging privado. No exponerlo al esquema WebKit mientras la instalación esté incompleta.
5. Escribir un manifiesto local versionado que identifique pareja, variante, archivos, tamaños, hashes y versión del contrato. Sin firma/validación correcta o con un campo desconocido obligatorio, rechazar la actualización.
6. Sincronizar archivos y directorio; activar el conjunto completo mediante un puntero/manifiesto activo reemplazado atómicamente. Mantener intacta la versión anterior hasta completar la nueva activación.
7. Al iniciar o antes de servir un modelo, validar el manifiesto local y volver a comprobar tamaño/hash de cada archivo. Si la caché no coincide, no servirla ni inicializar Bergamot; conservar cualquier conjunto anterior que todavía pase verificación.

La verificación local protege contra corrupción y cambios accidentales; la autenticidad inicial depende además de validar la firma del catálogo y los hashes de adjuntos recibidos. No presentar un hash local autoescrito como sustituto de esa cadena de confianza.

#### Próximo trabajo

- [ ] Definir el contrato versionado del manifiesto y del conjunto de modelos.
- [ ] Implementar un almacén de modelos separado de `threat_store`, con staging, validación de hashes y activación atómica de conjuntos completos.
- [ ] Conectar el servidor de recursos internos al conjunto activo verificado; rechazar rutas a staging o archivos no incluidos en el manifiesto.
- [ ] Implementar después el cliente del catálogo/adjuntos con verificación de firma y límites de descompresión.
- [ ] Añadir pruebas de corrupción, archivo ausente, symlink, manifiesto inválido, fallo a mitad de instalación y conservación del conjunto anterior.

**Estado de esta revisión:** auditoría estática. No se añadieron módulos incompletos ni se modificó el código de ejecución. No se compiló, no se ejecutaron pruebas y no se usó GitHub Actions.



### Primer almacén atómico de modelos de traducción (28-12-2026)

Se implementó la primera capa del almacén local en `src/translation_store.rs` y se conectó al servidor del esquema `kalsit-translation://`.

- Cada pareja de idiomas conserva generaciones inmutables bajo `models/<pareja>/sets/<id>/`.
- Antes de escribir, el almacén valida nombres permitidos, conjunto mínimo de archivos, límites por archivo y total, y SHA-256 esperado de cada archivo.
- Los archivos y el manifiesto se escriben en un directorio staging privado, se sincronizan y se publican como una generación completa.
- Solo después se reemplaza atómicamente `active.json`; un fallo previo no cambia la generación activa anterior.
- El servidor WebKit ya no sirve cualquier archivo que aparezca bajo la caché: resuelve el puntero activo, valida el manifiesto, comprueba tamaño y vuelve a calcular SHA-256 antes de devolver el archivo.
- Se mantienen permisos privados en Unix y se rechazan directorios/archivos simbólicos en las rutas críticas.
- El formato del manifiesto es versionado y rechaza campos JSON desconocidos.

**Límite de confianza:** la función de instalación recibe los hashes esperados, pero todavía no existe el cliente de catálogo ni la verificación criptográfica de Remote Settings. Por tanto, esta capa garantiza integridad frente a corrupción después de una instalación aceptada; no autentica por sí sola el origen del modelo. No se deben instalar modelos de Internet hasta completar esa fase.

Pruebas unitarias añadidas para instalación/resolución de una generación y rechazo de un archivo alterado. No se ejecutaron ni se compiló el proyecto.

Pendiente:
- [ ] Conectar la instalación al cliente de catálogo autenticado.
- [ ] Añadir pruebas de fallo a mitad de escritura, manifiesto inválido, symlinks en puntero/manifiesto y conservación de la generación anterior.
- [ ] Resolver de forma inequívoca los identificadores de parejas con etiquetas BCP-47 regionales antes de ampliar el catálogo.
- [ ] Ejecutar compilación y pruebas locales en el equipo del usuario.


#### Corrección de claves regionales y validación del almacén (28-12-2026)

La revisión posterior encontró que separar directamente las etiquetas con un guion no era inequívoco: tanto `pt-BR` como `zh-Hans` contienen guiones válidos. Se cambió la clave de directorio a dos etiquetas codificadas en hexadecimal UTF-8 y separadas por un único guion (por ejemplo, `pt-BR → 70742d4252`). Las rutas internas de los modelos deben usar esta clave nueva; los fixtures de `translation.rs` se actualizaron para español → inglés.

También se reforzó la lectura del manifiesto de generación: ahora se rechaza si falta, es un enlace simbólico o supera el límite de tamaño antes de deserializarlo. La validación de etiquetas de idioma del almacén se alineó con el subconjunto BCP-47-like usado por el protocolo de traducción. Se corrigió además una terminación de sentencia en el reemplazo atómico que impedía analizar el código Rust.

Pruebas añadidas/ajustadas:
- Clave regional inequívoca para `pt-BR → zh-Hans`.
- Resolución solo mediante la clave codificada.
- Conservación del conjunto activo si una instalación nueva falla por hash incorrecto.
- Rechazo de archivos modificados después de instalar.

Estas pruebas están escritas, pero siguen sin ejecutarse. La revisión fue estática y no equivale a una compilación.


### HISTÓRICO SUPERSEDIDO — Contrato de confianza de Remote Settings: revisión de especificación oficial (28-12-2026)

Se contrastó el diseño del cliente de catálogo con la especificación oficial vigente de Mozilla Remote Settings.

#### Requisitos confirmados

- Mozilla desaconseja explícitamente crear clientes ad hoc y pide consultar al equipo de Remote Settings para validar una implementación nueva. Esta consulta debe formar parte del trabajo antes de distribuir el cliente.
- La API v1 sigue ampliamente utilizada; la v2 está en despliegue gradual desde finales de 2025. No se debe asumir que el nombre de una colección con sufijo `-v2` determina la versión de la ruta HTTP.
- Para recuperar colecciones, la especificación limita el cliente a los endpoints de changeset documentados y exige el parámetro `_expected`. No se deben crear peticiones arbitrarias a rutas Kinto.
- La verificación de firma requiere:
  1. Descargar la cadena X.509 anunciada por `x5u`.
  2. Validar vigencia y firmas de cada eslabón y fijar el hash del certificado raíz esperado.
  3. Verificar que el SAN del certificado hoja coincide con el `signer_id`.
  4. Ordenar registros por `id`, serializar el objeto `data` + `last_modified` con Canonical JSON y verificar el prefijo `Content-Signature:\\0` más ese contenido.
  5. Decodificar la firma Base64 URL-safe y verificar `ECDSA_P384_SHA384_FIXED`; probar otra firma publicada solo si la anterior no valida.
- La URL base de adjuntos debe descubrirse desde `capabilities.attachments.base_url` del servidor. Cada adjunto se verifica contra `attachment.size` y `attachment.hash`; nunca se debe formar una URL desde un host recibido en un registro sin validar su origen.
- La especificación también define límites de backoff y recomienda respetar `Backoff`, usar un User-Agent con aplicación/versión y mantener la sincronización local con timestamps y tombstones.

#### Decisión para Kalsit

No escribir todavía un verificador parcial ni aceptar registros únicamente porque vengan por HTTPS. La autenticidad de la colección, la integridad de los adjuntos y la activación local son etapas separadas; todas deben pasar antes de habilitar un modelo.

Antes de implementar el cliente de producción:
- [ ] Consultar al equipo de Remote Settings sobre el uso de sus colecciones de traducción y el contrato de cliente aceptado.
- [ ] Elegir explícitamente entre integrar el cliente Rust existente de Mozilla (evaluando el coste real de dependencias) o implementar un cliente mínimo validado por Mozilla.
- [ ] Fijar el bucket, colección, esquema y versión de API exactos que correspondan al runtime de traducción que Kalsit decida seguir.
- [ ] Obtener y fijar el root hash y el signer esperado desde una fuente oficial versionada; no descubrirlos dinámicamente desde el mismo servidor que se está verificando.
- [ ] Crear fixtures firmados de prueba y casos negativos para firma, cadena, SAN, canonicalización, timestamps, adjuntos y tombstones.
- [ ] Solo entonces conectar el cliente al almacén atómico ya implementado.

Fuentes:
- Especificación oficial de cliente: https://remote-settings.readthedocs.io/en/stable/client-specifications.html
- Ejemplo de verificación Rust con Ring enlazado por Mozilla: https://github.com/mozilla/remote-settings/blob/main/docs/client-specifications.rst
- Descripción del formato de firma Autograph: https://github.com/mozilla-services/autograph/blob/main/signer/contentsignature/README.md

**Estado:** investigación documental. No se ha implementado ni activado ningún cliente de Remote Settings. No se ha compilado Kalsit ni ejecutado pruebas.


### Endurecimiento del almacén local de modelos (28-12-2026)

Revisión posterior del almacén de modelos:

- La lectura del manifiesto activo ahora valida el conjunto completo, no solo el archivo solicitado: cantidad de archivos, nombres permitidos y únicos, orden canónico, archivos obligatorios, formatos de vocabulario, límites individuales y total, etiquetas de idioma y correspondencia entre pareja, identificador y contenido del manifiesto.
- Se añadió una prueba que modifica el manifiesto para duplicar una entrada y confirma que el conjunto deja de resolverse.
- La comprobación SHA-256 de los modelos ahora es incremental en bloques de 64 KiB. Antes se leía cada archivo completo en memoria para verificarlo; con modelos de hasta 128 MiB eso añadía una copia temporal innecesaria al consumo del navegador.
- Se rechaza una raíz de caché que sea enlace simbólico y se limpia el directorio staging si no se pueden aplicar sus permisos privados.

Commits:
- `e6684b6` — validar manifiestos completos antes de servir modelos.
- `8ea6346` — verificar hashes en streaming para limitar memoria temporal.
- `8b781d1` — rechazar raíz simbólica y limpiar staging fallido.

**Estado:** revisión estática y cambios de código. No se compiló ni se ejecutaron pruebas. La autenticidad de los modelos descargados sigue pendiente: estos controles no sustituyen la validación criptográfica del catálogo y sus adjuntos.

### Siguiente hito funcional: traducir contenido de una página

El motor y el almacén no constituyen todavía una función visible para el usuario. El protocolo Rust/Worker acepta texto y devuelve traducciones, pero `TranslationRequest` declara expresamente que la extracción y modificación del DOM están fuera del primer hito. El `TranslationHost` está aislado y puede enviar comandos, aunque aún falta conectar una acción de traducción de página con cada pestaña.

Orden propuesto para el siguiente hito:
1. Añadir un adaptador de contenido por WebView/pestaña, aislado del host privilegiado. No exponer el canal nativo del Worker a las páginas.
2. Extraer únicamente nodos de texto traducibles, con exclusiones iniciales para `script`, `style`, `code`, `pre`, `textarea`, `input`, `select`, contenido editable y regiones explícitamente protegidas.
3. Agrupar textos con límites de bytes y cantidad; traducir en lotes desde el Worker sin bloquear el hilo GTK/WebKit.
4. Guardar el texto original por nodo y restaurarlo sin reconstruir ni reemplazar el DOM completo.
5. Tratar cambios dinámicos con un observador acotado y agrupación de trabajo; evitar observar o reescribir continuamente el documento entero.
6. Incorporar detección/selección de idioma y controles de traducir/restaurar después de demostrar el flujo básico en una página estática y otra dinámica.

La integración debe respetar navegación, recarga, cambio de pestaña y cierre: una respuesta de una página anterior nunca puede modificar un documento nuevo. No implementar todavía un traductor paralelo ni cambiar de motor antes de medir el primer flujo completo de Bergamot.

**Prueba pendiente del usuario:** compilación y pruebas locales; después, probar una página de texto normal, una con bloques de código/formularios y una página dinámica. No se ha afirmado que la traducción de páginas ya funcione.


### Adaptador de contenido de páginas — primera base (28-12-2026)

Se añadió una primera capa para extraer y restaurar texto de una página sin entregar a esa página el canal nativo del traductor:

- `assets/translation/page-adapter.js`: API local por documento. Recorre nodos de texto del `body`, excluye código, formularios, contenido editable, medios, elementos ocultos y regiones marcadas `translate="no"`.
- Límites explícitos: 5.000 nodos, 512 KiB de texto por instantánea, 100 nodos y 48 KiB por lote. El límite por lote deja margen frente al máximo de 64 KiB del protocolo del Worker.
- Conserva espacios iniciales/finales y referencias a los nodos originales; no reconstruye el DOM.
- Antes de aplicar una traducción verifica que el nodo siga conectado y que su contenido no haya cambiado desde la captura. Restaurar solo modifica nodos cuyo texto todavía coincide con la traducción aplicada, para no pisar cambios posteriores del sitio.
- Cada instantánea tiene un token de documento. Las llamadas con un token anterior se rechazan; iniciar una instantánea nueva restaura primero la anterior cuando aún es seguro hacerlo.
- `src/translation_page.rs` expone el script y valida en Rust la sesión, el cursor, el orden de IDs, el tamaño y el contenido de cada lote. Las llamadas JavaScript serializan los argumentos como JSON para evitar interpolación insegura.
- El adaptador no tiene puente nativo, no descarga recursos y no ejecuta traducciones por sí mismo.

Archivos/commits:
- `3734e45` — añadir adaptador DOM acotado.
- `b716189` — exponer módulo Rust.
- `0ffcb50` — registrar módulo.
- `93bab99` — proteger reemplazo de sesión y token por documento.
- `1ab0bbf` — validar instantáneas y lotes en Rust.
- `c1f048e` — llamadas JSON seguras y validación estricta del orden de lotes.

**Límite actual:** esto todavía no está conectado al ciclo de vida de cada WebView ni al Worker. No hay botón visible ni traducción de página operativa. La siguiente tanda debe integrar la inyección al solicitar traducción, coordinar lotes con Bergamot y descartar respuestas al navegar/cerrar pestañas. Antes de habilitarlo habrá que revisar la interacción con CSP y páginas que mutan su DOM.

**Comprobación:** revisión estática de los archivos y del protocolo. No se compiló, no se ejecutaron pruebas y no se usó GitHub Actions.


### Traducción por lotes en Bergamot (28-12-2026)

Se amplió el protocolo del Worker para que el adaptador DOM no tenga que mandar una solicitud independiente por cada nodo:

- Rust ahora define `TranslationBatchItem`, `TranslatedBatchItem` y los mensajes `translation-batch-request`, `translation-batch-response` y `translation-batch-error`.
- La validación limita cada lote a 100 elementos y 48 KiB totales, rechaza IDs duplicados/cero, texto vacío y NUL.
- El Worker valida nuevamente el lote (la frontera JavaScript no confía en la validación nativa), construye un único `VectorString` y un `VectorResponseOptions`, y llama una sola vez a `BlockingService.translate()`.
- Las respuestas conservan el ID de cada nodo y devuelven el tiempo total de inferencia del lote. Se liberan los vectores y respuestas de Bergamot en `finally`.
- Se conserva el protocolo anterior `translation-request` para no romper el primer contrato existente.

Commits:
- `a226cd1` — protocolo Rust y pruebas de serialización/límites.
- `e5411b1` — inferencia por lotes en el Worker.

**Pendiente:** conectar la obtención de lotes del adaptador con este comando y aplicar las respuestas al mismo documento. Aún no hay coordinación por pestaña ni interfaz de traducción.

**Comprobación:** revisión estática. No se compiló ni se ejecutaron pruebas.


### Dependencias pendientes antes de habilitar la traducción (28-12-2026)

El adaptador DOM y la inferencia por lotes ya tienen contratos acotados, pero todavía no existe un camino completo de extremo a extremo. No añadir un botón de traducción hasta cerrar estas dependencias:

1. **Motor ejecutable:** producir y empaquetar `bergamot-translator.js` y `bergamot-translator.wasm` con la receta revisada; la receta no se ha ejecutado.
2. **Provisión confiable de modelos:** definir catálogo, descarga, verificación de adjuntos y activación atómica. La caché local verifica integridad, pero no autentica el origen. No implementar un verificador Remote Settings parcial ni confiar solo en `models.json`; seguir la decisión documentada de consultar el enfoque aceptado por Mozilla.
3. **Inicialización real:** construir el `TranslationEnginePayload` desde un conjunto activo verificado y enviar `Initialize` al host. Hoy el host no se inicializa automáticamente.
4. **Ciclo de eventos:** recoger eventos del Worker, asociarlos con el lote pendiente y entregarlos a la pestaña propietaria.
5. **Aislamiento por documento:** cancelar lotes al navegar, recargar o cerrar; aplicar resultados solo si coinciden tanto el token del documento como el lote actual.

Los commits `c09f8fc` y `5d4cef8` aclaran el límite de integración y añaden una prueba de orden de nodos. No cambian el estado funcional: la traducción de páginas sigue sin estar disponible.

Esta secuencia evita construir UI que prometa una función sin motor, modelos autenticados y ciclo de vida operativo.


### Coordinación de lotes y descarte de respuestas obsoletas (28-12-2026)

Se añadió a `src/translation_page.rs` `PageTranslationCoordinator`, una máquina de estados pequeña por pestaña/documento para preparar la integración con el Worker compartido:

- Cada documento nuevo recibe una generación distinta y un `PageSnapshot` validado.
- Solo permite un lote pendiente por documento; valida el cursor y el token antes de reservarlo.
- El llamador entrega un identificador de lote globalmente único, porque varias pestañas comparten el mismo Worker.
- La respuesta solo se acepta si coincide el ID del lote, la cantidad de elementos y el orden exacto de IDs del lote reservado.
- Un error puede liberar el lote sin avanzar el cursor para permitir un reintento controlado.
- Navegación, recarga, cierre o caída del WebProcess deben llamar a `cancel_document()`; cualquier respuesta tardía queda sin lote al que asociarse y se rechaza.
- La coordinación no ejecuta JavaScript ni envía mensajes por sí misma: mantiene separada la lógica de estado de la futura integración GTK/WebKit.

Se añadieron pruebas unitarias para orden de respuesta, exclusión de un segundo lote simultáneo, reintento y cancelación por navegación.

**Límite actual:** la máquina de estados todavía no está conectada a `TabRecord`, a los eventos `LoadEvent` ni al bombeo de eventos de `TranslationHost`. No se debe presentar como integración funcional.

**Comprobación:** revisión estática del código y de las pruebas añadidas. No se compiló ni se ejecutaron pruebas; no se usó GitHub Actions.


### Enrutamiento del Worker compartido por pestaña (28-12-2026)

Se añadió `src/translation_router.rs` y se exportó desde `src/lib.rs`.

- `TranslationEventRouter` asigna identificadores monotónicos globales para solicitudes de traducción y asocia cada ID con pestaña y generación de documento.
- Enruta tanto respuestas individuales como respuestas por lotes al propietario correcto; los eventos de inicialización siguen siendo globales.
- Permite cancelar todas las solicitudes de una pestaña o solo las de una generación.
- Descarta respuestas tardías o desconocidas y limita a 16 las solicitudes pendientes compartidas.
- Los IDs individuales y los IDs de lote comparten un único espacio, porque el Worker usa un conjunto común para detectar solicitudes pendientes.

Pruebas añadidas: enrutamiento entre dos pestañas, descarte tras navegación, límite global y uso del mismo espacio de IDs para solicitudes individuales y por lotes.

**Límite actual:** el router todavía no está conectado al drenaje de eventos de `TranslationHost` ni a `TabRecord`. La integración GTK/WebKit y la inicialización segura de modelos siguen pendientes. No hay una función de traducción de páginas disponible en la interfaz todavía.

**Comprobación:** revisión estática únicamente; no se compiló ni ejecutaron pruebas y no se utilizó GitHub Actions.


### POC de conversión segura OPUS-MT con CTranslate2 (28-12-2026)

Se continuó la prueba aislada del motor intercambiable. Esta entrada refleja el estado vigente y supersede las instrucciones históricas de integración Bergamot/Worker que permanecen en el registro antiguo:

- Se añadió `experiments/translation-ct2rs/convert_checkpoint.py` para convertir los pesos originales sin cargar `pytorch_model.bin`: Flax `flax_model.msgpack` para inglés→español y TensorFlow `tf_model.h5` para español→inglés.
- El conversor exige SHA-256 esperado para el archivo de pesos, registra hashes de pesos/tokenizador y versiones, guarda el intermedio en `safetensors`, comprueba que no aparezcan pesos PyTorch `.bin` y valida que el tokenizador copiado sea idéntico al snapshot.
- Se detectó y corrigió una diferencia real de Transformers 4.57.6: la ruta Flax devuelve `loading_info=None`; el helper captura las advertencias explícitas de pesos no utilizados o recién inicializados. La ruta TensorFlow utiliza su información estructurada y rechaza claves faltantes o inesperadas.
- La ruta TensorFlow exige `tf-keras` de la misma serie mayor/menor que TensorFlow y `TF_USE_LEGACY_KERAS=1` antes de importar TensorFlow.
- Se verificó en el código fijado de CTranslate2 4.9.2 que el conversor usa `MarianMTModel.from_pretrained()`; Transformers 4.57.6 prioriza `model.safetensors` en el directorio local cuando existe. CTranslate2 genera después su propio `model.bin` optimizado, que es el formato esperado por el runtime Rust; no es el checkpoint pickle de PyTorch.
- Se actualizaron `experiments/translation-ct2rs/README.md` y `docs/translation-engine-poc.md` con las rutas y las salvaguardas.

**Estado:** preparación estática del flujo, no validación de ejecución. No se ha ejecutado la conversión, no se ha compilado el crate POC, no se ha probado inferencia ni se han medido recursos. La dependencia `ct2rs` sigue aislada de `Cargo.toml` raíz. No se usó Codespaces, no se modificó `main`, no se creó PR ni se usó Actions.

Commit de esta revisión: `8224b5465a30bf449625f888c8bac93064e54e57`.


### Revisión estática de conversión y empaquetado (28-12-2026)

- Se comparó el diagnóstico de Flax del helper con el código real de Transformers 4.57.6. El mensaje de pesos no utilizados incluye literalmente `were not used when initializing the PyTorch model`; el de pesos recién inicializados incluye `were not initialized from the Flax model and are newly initialized`. El filtro anterior no coincidía con el texto real del segundo mensaje y podía dejar pasar un mapeo incompleto.
- Corregido el filtro y endurecido el criterio: además de rechazar ambos avisos de fallo, el conversor exige las dos confirmaciones positivas del loader: todos los pesos Flax fueron usados y todos los pesos del modelo PyTorch fueron inicializados desde Flax. Si cambia el diagnóstico de Transformers o no se captura, falla cerrado.
- Revisada la ruta TensorFlow contra `modeling_tf_pytorch_utils.py` de Transformers 4.57.6: crea `TFMarianMTModel`, carga H5 y devuelve `missing_keys`/`unexpected_keys` cuando se solicita `output_loading_info`; el helper rechaza ambas listas si no están vacías.
- Verificada la fuente oficial etiquetada CTranslate2 v4.9.2: `CMakeLists.txt` requiere CMake 3.24 o superior. Debian 13 publica CMake 3.31.6, por lo que la versión de la distribución satisface el mínimo. El build sigue necesitando compilador C++17 y herramientas nativas.
- Documentado el build con `CMAKE_PARALLEL=2` como punto inicial prudente para no saturar RAM durante la compilación C++ en un portátil; se puede subir después según memoria disponible.
- Añadido `time` a prerrequisitos y preflight explícito de `/usr/bin/time` en `run_benchmarks.sh`, para evitar que la matriz falle a mitad por falta de medición de recursos.
- Dependencias dinámicas siguen siendo una verificación obligatoria con `ldd` y `readelf`; no se afirma que el binario estático sea autosuficiente. Registrar y declarar en el empaquetado Debian las bibliotecas reales observadas, como `libgomp1` si corresponde.

**Estado:** revisión de código fuente y documentación. Sin conversión de modelos, sin build, sin ejecución de benchmarks. No se usó Codespaces, Actions, main ni PR.

Commit de esta revisión: `8d1ee93b0470ef9a7a83dd57418229b0a22fdfb6`.


### Protección de resultados y manifiestos de la POC (28-12-2026)

- La matriz de benchmarks ahora se niega a reutilizar un directorio de resultados existente. Evita que una ejecución posterior sobrescriba silenciosamente traducciones, logs o mediciones previas.
- `record_model_manifest.py` también se niega a sobrescribir un manifiesto de modelo existente. Para regenerarlo, primero se debe archivar o retirar deliberadamente el manifiesto anterior.
- README actualizado para explicar ambas protecciones.
- Revisión estática adicional de `main.rs`: valida límites de iteraciones y batch, comprueba los tres artefactos obligatorios, separa carga/primera inferencia/calentamiento/mediciones, valida que el motor devuelva una salida por entrada y calcula percentiles nearest-rank. No se ejecutó.

**Estado:** protecciones y revisión estática; sin conversión, compilación ni benchmarks. Commit de revisión: `0ec33342ec2926e6ccefef645646444100d27ec4`.

## 28-12-2026 — Aislamiento del entorno Python de la POC del traductor

- Se detectó que las instrucciones de la POC instalaban CTranslate2, Flax/JAX y TensorFlow en un solo entorno. Esto mezclaba dos frameworks alternativos de conversión y el conversor final, aumentando tamaño y superficie de dependencias sin necesidad.
- README reorganizado en tres entornos virtuales independientes: `.venv-flax` para en-es (Flax → PyTorch Safetensors), `.venv-tensorflow` para es-en (TensorFlow → PyTorch Safetensors) y `.venv-ct2` para Safetensors → formato optimizado CTranslate2.
- Los comandos del helper usan el intérprete correspondiente; CTranslate2 se ejecuta desde su propio entorno. Los snapshots se descargan antes de invocar el helper.
- Se evita declarar un lock reproducible antes de una instalación real. Tras una instalación y conversión correctas, se generan tres registros `pip freeze` separados; todavía no existen locks validados ni se fijan versiones transitivas por conjetura.
- Se añadieron exclusiones de Git para los entornos virtuales locales y los archivos de lock generados localmente.
- `docs/translation-engine-poc.md` también registra la separación de toolchains como requisito de Gate 1.
- Estado: cambios documentales y de higiene del repositorio únicamente. No se instalaron paquetes, no se ejecutó la conversión, no se compiló CTranslate2 ni se ejecutaron benchmarks.


## 28-12-2026 — Reducción de descargas y trazabilidad de recursos en la POC

- Las descargas de OPUS-MT ahora solicitan solo el checkpoint elegido (Flax para en-es; TensorFlow para es-en), configuración y archivos de tokenización/vocabulario de la revisión inmutable. Se excluyen checkpoints de frameworks alternativos que no se usan.
- Los comandos usan el ejecutable `hf` del entorno virtual correspondiente, evitando depender de un comando instalado globalmente.
- Las conversiones de checkpoint se envuelven con `/usr/bin/time -v` para registrar el pico real de RSS en el equipo de prueba. No se establecen requisitos mínimos de RAM o disco sin mediciones locales.
- Se documentó preservar `conversion-provenance.json` junto al modelo CTranslate2 final. Los snapshots y staging solo se pueden retirar después de verificar el manifiesto y copiar la procedencia; el manifiesto compara los tokenizadores con el snapshot original.
- Se actualizó Gate 1 para evitar contradicciones con la descarga filtrada y conservar el orden seguro de verificación y limpieza.
- La POC sigue aislada: no se cambió el `Cargo.toml` raíz ni la integración del navegador.

**Estado:** revisión estática y cambios documentales. No se descargaron modelos, no se instalaron paquetes, no se ejecutaron conversiones, no se compiló ni se midió RAM/disco. No se usó Actions, no se modificó `main` ni se creó PR.

Commits de esta revisión: `49881d62acc735bc7c37b1ad2be8ecbb6a0ede67`, `df37397cb595f28914a04bcd8bdb4ce02731458d`, `531b55304a123ab3645c84d5812810e7fee4f740`.


## 28-12-2026 — Validación del paquete completo CTranslate2

- La revisión de la estructura oficial del modelo confirmó que el directorio convertido contiene `config.json`, `model.bin` y los archivos de vocabulario/tokenizador. Se detectó que el preflight Rust solo comprobaba el binario y los dos SentencePiece; ahora también exige `config.json` antes de intentar cargar el modelo.
- `record_model_manifest.py` registra también el hash SHA-256 del `config.json` generado por CTranslate2, además del binario y los tokenizadores. Esto permite detectar modificaciones del archivo de configuración entre la conversión y el registro del artefacto.
- README corregido para ejecutar el conversor mediante `.venv-ct2/bin/ct2-transformers-converter`, sin depender de que el entorno esté activado ni de que el ejecutable esté en PATH.
- El modelo oficial documenta la estructura del paquete y el runtime busca `model.bin` y `config.json`; ver [estructura de modelo CTranslate2](https://github.com/OpenNMT/CTranslate2/blob/v4.9.2/docs/conversion.md) y [carga de modelo](https://github.com/OpenNMT/CTranslate2/blob/v4.9.2/src/models/model.cc).

**Estado:** revisión de fuentes y cambios estáticos. No se ejecutó el conversor, no se generaron modelos, no se compiló ni se probó la carga real.

Commits: `a72ba82ec642b843dba78d8f52084eb2a515b98e`, `47e62c697724185e78361866474082061db700b2`, `13ccbfe1f0b3f58c2284c54ca35fa77c32538d23`, `6aa098f4e00ae1e1b7431a843165aede91d44acc`.


## 28-12-2026 — Adaptador específico de tokenización Marian

- La revisión directa de `ct2rs 0.12.0` confirmó que su tokenizador SentencePiece codifica con `source.spm` y añade `</s>`, pero su decoder genérico entrega las piezas generadas directamente a `decode_pieces` sin filtrar tokens de control.
- Los ejemplos de inferencia Marian/CTranslate2 descartan `</s>`, `<pad>` y `<unk>` antes de reconstruir texto. No conviene asumir que el decoder genérico de la binding reproduce esa semántica.
- La POC ahora implementa `MarianTokenizer`: usa tokenizador fuente y destino por separado, agrega EOS a la entrada y filtra EOS/PAD/UNK al decodificar. Se conecta mediante `Translator::with_tokenizer`; se eliminó la dependencia del auto-tokenizer para este camino.
- Añadido test unitario puro para comprobar que los tokens de control se eliminan y las piezas de texto se conservan. Este test no sustituye la prueba real con los modelos SentencePiece.
- Referencias revisadas: implementación fijada de [ct2rs 0.12.0](https://github.com/jkawamoto/ctranslate2-rs/tree/v0.12.0/ct2rs/src/tokenizers) y ejemplo de [inferencia Marian con CTranslate2](https://huggingface.co/Zoowr/opus-mt-tc-big-zle-en-ct2-int8).

**Estado:** cambio estático y revisión de fuentes. No se compiló, no se ejecutó el test ni se cargaron modelos; compatibilidad real de SentencePiece y calidad de salida siguen pendientes de validación local.

Commits: `39cbe4e721e27813cd27dbd1639b3924947b005b`, `0906628d3f4e1257a848da3fa4c91c861916492a`, `235fedea5e0f525e84b4199d9cf5417b6b02dd92`, `ae4818f3d96e6fed7a65fe41675ad969b913106d`.


## 28-12-2026 — Parámetros de decodificación explícitos

- La inspección de `ct2rs 0.12.0` confirmó los valores por defecto: beam size 2, longitud máxima de entrada 1.024 tokens, longitud máxima de salida 256 y longitud mínima 1. La POC ya no depende silenciosamente de `Default::default()`: pasa explícitamente esos límites mediante `TranslationOptions`.
- La salida no incluye EOS. La línea de estadísticas registra beam size y límites para que cada benchmark conserve su configuración.
- Importante: estos valores son parámetros controlados de la POC, no una afirmación de que coincidan con el `generation_config.json` original de cada revisión OPUS-MT. CTranslate2 trunca entradas que exceden el límite; la futura traducción de páginas debe segmentar contenido largo y no reutilizar este ejecutor por frases para traducir páginas completas.

**Estado:** revisión de API y cambio estático. Sin compilación, tests, conversión ni inferencia ejecutada.

Commit: `e1594ac41493945ccbe77cbedfdc6e56f7e0f0af`.


## 28-12-2026 — Configuración de generación upstream y preflight de benchmarks

- Se inspeccionaron los `generation_config.json` de las revisiones OPUS-MT fijadas: inglés→español `5bc4493d463cf000c1f0b50f8d56886a392ed4ab` y español→inglés `c96e2c5399ebfae4fc43d9669556b9afa74bb69`.
- Ambas declaran `num_beams: 4`, `max_length: 512`, `forced_eos_token_id: 0` y una secuencia prohibida correspondiente al token de padding.
- La POC conserva por ahora beam 2 y salida máxima 256 como baseline controlado de recursos/calidad. No equivale a los valores upstream ni permite afirmar paridad con Transformers.
- Se documentó que `max_length` de Transformers no debe copiarse directamente a `max_decoding_length` de CTranslate2: hay que considerar el token inicial y la semántica de EOS. También queda pendiente verificar cómo mapear la secuencia prohibida y EOS forzado con la API exacta de CTranslate2.
- El script `run_benchmarks.sh` ahora comprueba también `config.json` en ambos paquetes antes de iniciar la matriz, alineándose con los requisitos del ejecutor Rust.
- Estado: inspección de configuración upstream y cambios estáticos. No se compilaron modelos ni ejecutaron benchmarks, conversión o pruebas locales. No se usó Actions, no se modificó `main` y no se creó PR.

Commits: `9c18db2e15795950b3730cae04ef08d6c77ab4d3`, `05e9abf824d94304db6a124fe2c270f1887768ae`, `0565501140a312ea545135931ca886e5ea631d56`.

- Ajuste posterior de trazabilidad: los comandos `hf download` ahora incluyen `generation_config.json`, y `record_model_manifest.py` exige ese archivo en el snapshot y registra su SHA-256. El README aclara que el manifiesto cubre ese parámetro upstream.
- Commits adicionales: `0e3915d34774640bae38d8facd47bd2b61ccc783`, `ce1f1123e8c12a9a087999e3e38c92e0bbd72745`, `dff08c0ff32ff9cfc61232491f9a78d019197bde`.


## 29-12-2026 — Auditoría concreta de menú y Configuración

### Menú: comprobaciones en el código actual

- `src/main.rs` crea el menú directamente en la ventana principal; `src/ui/menu.rs` solo aporta botones auxiliares. Evitar extraer el menú a otro módulo hasta separar claramente sus dependencias de pestañas, sesión, historial y estado de ventana.
- La búsqueda actual filtra las filas registradas en `searchable_menu_buttons`, los tres mosaicos y el botón del buscador. No filtra el zoom, pantalla completa, Acerca de ni Salir; tampoco indexa cada proveedor individual. El comentario del código que dice que filtra todas las acciones es incorrecto.
- Los separadores se añaden como widgets independientes, así que el filtrado puede dejar líneas y huecos sin contenido. La corrección debe agrupar filas por sección y controlar la visibilidad de cada sección/separador a partir de sus resultados.
- Recargar y Detener se crean como filas del menú y tienen callbacks, aunque ya están disponibles en la barra superior. Retirarlos del menú y mantener la barra superior como único acceso.
- El acceso **Extensiones** todavía no existe en la UI. Añadirlo como fila visible pero desactivada (`sensitive=false`), sin callback ni panel. No confundir visibilidad con disponibilidad.
- Los tres mosaicos superiores ya tienen callbacks y deben conservarse.

### Configuración: capacidades reales y límites

- `BrowserSettings` (`src/settings.rs`) actualmente persiste únicamente el proveedor de búsqueda y el fondo de la página de inicio. El archivo se valida, se guarda atómicamente y usa permisos privados en Linux.
- No existe todavía una ventana/página de Configuración ni un modelo general de preferencias.
- `src/profile.rs` ya separa directorios XDG de datos, caché y configuración; crea sesiones WebKit persistentes y efímeras, activa ITP y desactiva el almacenamiento persistente de credenciales HTTP.
- Los directorios actuales todavía usan el identificador histórico `rhovian-browser`. No cambiarlo como parte de una tarea de UI: cualquier cambio futuro necesita migración explícita para no perder acceso a perfiles, marcadores, historial, descargas y configuración existentes.

### Alcance funcional recomendado para la primera ventana de Configuración

1. **General:** buscador predeterminado (selector con proveedores disponibles) y página/fondo de inicio. Persistir cambios con la validación actual.
2. **Privacidad y seguridad:** mostrar el estado real de la protección contra rastreo de WebKit y explicar qué hace; accesos a borrar datos y gestionar permisos existentes. No presentar toggles si aún no controlan la sesión real.
3. **Apariencia:** tema del sistema/claro/oscuro solo si el soporte de GTK/libadwaita y el CSS permiten aplicarlo de forma coherente; conservar las opciones actuales de fondo.
4. **Descargas:** carpeta y comportamiento solo después de verificar el flujo de descargas y su persistencia.
5. **Acerca de:** versión del paquete, descripción propia, créditos y licencias reales, enlaces oficiales y símbolo de Kalsit; guiño visual sutil a Arknights sin usar recursos protegidos ni contenido de relleno.

No crear una pantalla con controles decorativos. Cada ajuste visible debe leer su valor actual, validarlo, persistirlo y aplicarse a la sesión/ventana correspondiente; si aún no puede hacerlo, se deja fuera o se presenta claramente como no disponible.

### Orden de implementación para evitar cambios inseguros

- [ ] Corregir el buscador global y los separadores de sección.
- [ ] Quitar Recargar/Detener del menú; mantener sus controles de toolbar.
- [ ] Añadir Extensiones visible y desactivado, sin acción.
- [ ] Verificar navegación por teclado, foco, accesibilidad y tamaño estrecho del popover.
- [ ] Crear Configuración General funcional reutilizando `BrowserSettings`; ampliar el modelo solo al añadir preferencias reales.
- [ ] Completar Acerca de con metadatos verificados.
- [ ] Añadir secciones de privacidad, apariencia y descargas únicamente cuando cada ajuste tenga backend completo.

**Restricción de entrega:** estos cambios afectan UI. Preparar y validar el cambio localmente antes de subirlo; no afirmar compilación ni pruebas si no se ejecutaron. No usar GitHub Actions.

## 29-12-2026 — Estado real del acceso Extensiones

- La inspección de `src/main.rs` en `ui/pestanas-propias` confirma que el menú actual todavía no contiene una fila **Extensiones**. No se debe confundir la decisión de diseño con una función ya implementada.
- Decisión solicitada: cuando se incorpore la fila durante el cierre del menú, debe quedar visible y desactivada; sin callback, gestor ficticio ni promesa de compatibilidad. Se habilitará únicamente después de implementar y validar el gestor/runtime.
- No se modificó código de interfaz en esta revisión. El cambio requiere validación local antes de subir UI.

## 29-12-2026 — Referencia de menú y evaluación inicial de extensiones

- Se incorporó al plan la captura real del menú de Chrome compartida por el usuario como referencia estructural aprobada: aviso contextual, tres accesos principales, bloque de perfil/servicios, herramientas y acciones, y pie con Salir/Configuración/Ayuda. La propuesta conserva esa amplitud sin copiar marca ni textos.
- Se definió identidad propia de Kalsit mediante su paleta azul/violeta, superficies sobrias y símbolo/dragón discreto. Las alertas de seguridad, perfiles, contraseñas y demás elementos solo se mostrarán cuando exista un backend real; no se inventarán contadores ni controles.
- Se especificó que la búsqueda debe indexar todas las acciones y destinos visibles y ocultar separadores vacíos; Configuración y Acerca de pasan a ser objetivos completos, no placeholders.
- Investigación de extensiones: WebKitWebExtension es una API de proceso web/DOM/IPC, no el estándar WebExtensions. Epiphany documenta una implementación parcial con APIs faltantes. Orion para Linux publicó un motor propio de compatibilidad Chrome/Firefox, pero está acoplado a un core C++20, puente WebKit, almacenamiento y WebKit modificado.
- Inspección adicional del tracker API y notas de implementación de Orion: se documentan numerosos métodos/eventos como stubs, APIs que aún no actúan sobre el tráfico real y soporte desigual por plataforma; el propio proyecto marca scripting/content scripts y webRequest como áreas incompletas. Esto refuerza la decisión de no importar el motor entero ni asumir que el manifiesto compatible equivale a extensiones funcionales.
- Decisión provisional: no importar el motor completo de Orion. Usarlo como referencia de arquitectura y comportamiento; evaluar una capa de compatibilidad acotada de Kalsit sobre las APIs nativas de WebKitGTK, con gestor propio, permisos granulares y pruebas por API. No prometer compatibilidad amplia hasta verificar extensiones reales.
- Fuentes de investigación: [WebKitWebExtension](https://webkitgtk.org/reference/webkit2gtk/2.24.1/WebKitWebExtension.html), [GNOME Web/Epiphany](https://wiki.gnome.org/Apps/Web/Docs/FrequentlyAskedQuestions), [implementación parcial de WebExtensions en Epiphany](https://blog.tingping.se/2022/06/29/WebExtensions-Epiphany.html), [repositorio archivado de Orion Linux](https://github.com/kagisearch/orion-linux) y [anuncio de archivo de Orion](https://blog.kagi.com/update-orion-linux-windows).
- **Estado:** solo documentación y revisión de fuentes. No se modificó la UI ni el runtime de extensiones; no se compiló ni se ejecutaron pruebas. Sin cambios en `main`, PR o Actions.



## Auditoría de ventanas y ámbito privado (02-01-2027)

- [x] Identificar la ruta de creación de ventanas normales secundarias: `SecondaryWindowContext` y `open_secondary_window` en `src/main.rs`.
- [x] Confirmar que una ventana normal secundaria crea su propio conjunto de pestañas, selección, controles y widgets, pero comparte la sesión persistente, WebContext, preferencias, permisos persistentes, historial y servicio de protección de la aplicación.
- [x] Confirmar que la acción actual «Incógnito» crea una pestaña privada dentro de la ventana actual; no crea una ventana privada dedicada. Cada activación crea una sesión efímera y un PermissionManager efímero, y omite el historial persistente para esa pestaña.
- [x] Determinar que la composición de la ventana secundaria duplica handlers de navegación, selección y cierre, además de la construcción de pestañas; no es todavía una frontera independiente de bajo acoplamiento.
- [ ] No extraer `open_secondary_window` en esta tanda. Primero diseñar un único constructor de ventana reutilizable que reciba un contexto explícito de perfil/sesión y los servicios compartidos, y comparar el ciclo de vida de ventana normal y privada.
- [ ] Evaluar por separado si Kalsit necesita una ventana privada dedicada; no confundirla con la pestaña privada actual ni cambiar el comportamiento sin decisión funcional.

**Decisión:** mantener por ahora la composición en `main.rs`. Una extracción mecánica trasladaría dependencias y duplicación sin reducir el acoplamiento. La próxima revisión debe delimitar el estado propiedad de cada ventana frente a los servicios propiedad de la aplicación y comprobar el cierre de una ventana sin afectar a las demás.


### Estado por ventana frente a estado global (02-01-2027)

- [x] Confirmar que `BrowserController` representa únicamente la ventana principal y retiene sus widgets, pestañas y servicios compartidos; las ventanas secundarias no se registran en un controlador equivalente.
- [x] Identificar estado global de UI mediante `thread_local!`: `CUSTOM_TAB_STRIP` guarda una sola referencia débil a la tira de pestañas; `HISTORY_FILTER` guarda un único texto de filtro.
- [x] Distinguir estado global intencional: cachés de texturas/favicons y el almacén de marcadores/accesos; el registro de botones del proveedor de búsqueda también parece diseñado para actualizar varias ventanas.
- [ ] Corregir el ámbito de `CUSTOM_TAB_STRIP` antes de ampliar la gestión de varias ventanas: la última ventana que registra la tira reemplaza la referencia anterior y los eventos de pestañas de otra ventana pueden refrescar la tira equivocada.
- [ ] Hacer que `HISTORY_FILTER` pertenezca al panel/ventana que lo muestra, si se confirma que los paneles de historial se pueden abrir en más de una ventana.
- [ ] Definir un registro/propietario de ventanas para abrir direcciones externas y cerrar/limpiar estado sin depender exclusivamente del controlador de la ventana inicial.

**Decisión:** no extraer todavía un constructor de ventanas. Primero corregir o encapsular el estado UI que hoy tiene alcance de hilo pero semántica de ventana. No convertir todos los `thread_local!` en estado por ventana: cada uno debe clasificarse según su propósito y ciclo de vida.


## Referencia de arquitectura GTK/WebKitGTK: propiedad por ventana (02-01-2027)

La inspección del código de GNOME Web/Epiphany confirma un patrón aplicable a Kalsit:

- `EphyWindow` posee sus propios campos `tab_view` y `tab_bar`; cada instancia representa una ventana.
- `setup_tab_view(window)` conecta los callbacks de selección y número de pestañas al objeto `window` mediante `g_signal_connect_object`. Los callbacks recuperan el estado de esa instancia, no un singleton de widget.
- `EphyTabView` también encapsula su `AdwTabView` y su `AdwTabBar`; la barra se vincula explícitamente a la vista correspondiente.
- `EphyShell` conserva el estado realmente global de la aplicación. La separación no consiste en eliminar todos los singletons, sino en asignar cada dato al propietario de su ciclo de vida.

**Aplicación a Kalsit:** mantener la tira personalizada de la ventana principal como estado de esa ventana y pasar su referencia débil de forma explícita al contexto de creación de pestañas. Las ventanas secundarias que usan `AdwTabBar` no deben registrar ni refrescar la tira personalizada principal. Los callbacks de título/favicon deben refrescar únicamente la tira recibida en su contexto.

El filtro del historial debe derivarse del `GtkEntry` del panel que lo presenta, o pasarse explícitamente a la función de refresco; no necesita un `thread_local!`. La auditoría actual solo encontró el panel de historial en la ventana principal, así que no se afirma que hoy exista mezcla visible entre ventanas.

No se copiará código de Epiphany. Se adopta únicamente el patrón de propiedad/callbacks; su código está bajo GPL-3.0-or-later y cualquier reutilización futura de código requeriría una revisión de licencia y atribución independiente.

**Fuentes:** [Epiphany HACKING.md](https://github.com/GNOME/epiphany/blob/main/HACKING.md), [ephy-window.c](https://github.com/GNOME/epiphany/blob/main/src/ephy-window.c), [ephy-tab-view.c](https://github.com/GNOME/epiphany/blob/main/src/ephy-tab-view.c).


### Implementación de propiedad de UI por ventana (02-01-2027)

- Se eliminó el singleton `CUSTOM_TAB_STRIP` y la referencia débil de la tira personalizada se transporta explícitamente en `TabCreationContext`. Cada callback de pestaña refresca únicamente la tira asociada a su ventana.
- La ventana principal y `BrowserController` conservan su propia referencia débil; las ventanas secundarias que usan `AdwTabBar` pasan `None`. La creación de popups propaga el mismo contexto propietario.
- Se eliminó `HISTORY_FILTER`; `refresh_history_list` recibe el texto del `GtkEntry` que contiene la búsqueda. El campo de búsqueda es ahora la única fuente de verdad.
- Esta es una corrección acotada de propiedad, no una extracción general de ventanas. El registro de ventanas permanece aplazado hasta que exista una necesidad concreta.


### Spike adblock/WebKit — discrepancia de código y documentación (02-01-2027)

La revisión del HEAD `3d2ac37` detectó que el commit anterior había actualizado la documentación, pero no las reglas reales de `experiments/adblock-webkit-spike/src/main.rs`: la fixture aún conservaba los patrones `^*`. Se corrigen tanto `FILTER_LIST` como la lista `required` para que el código y la validación estática usen exactamente `@@||127.0.0.1:*/*allowed.js` y `@@||127.0.0.1:*/*result*`. La ejecución `53335393139` corresponde al código anterior y no puede validar esta corrección. El motor sigue sin aprobarse.


Actualización CI (02-01-2027): la ejecución `53335393139` terminó en fallo durante la validación previa a WebKit porque el código aún comprobaba las líneas antiguas `^*`; no llegó a guardar/cargar el filtro. La corrección real de `FILTER_LIST` y `required` está en `c02a8b5`. La nueva ejecución `53335738774` prueba por primera vez ese código corregido.

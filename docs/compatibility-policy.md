# Política de reutilización y adaptación de tecnologías

Estado: criterio permanente de diseño para Caldris.

## Objetivo

Caldris no debe reinventar mecanismos que ya estén resueltos de forma madura en otros navegadores o proyectos abiertos. Se pueden estudiar y reutilizar ideas, algoritmos, componentes y código cuando aporten valor y sean compatibles con la arquitectura del proyecto.

Referencias principales:
- Firefox / Gecko: controles de privacidad, permisos, aislamiento, interfaz de seguridad y gestión de sitios.
- Brave / Chromium: Safe Browsing, aislamiento, controles antiabuso y mecanismos de protección del usuario.
- Chromium: arquitectura de procesos, sandbox, descargas y compatibilidad web.
- Otros proyectos abiertos: considerar cuando tengan una solución mejor documentada o más adecuada.

Estas referencias no implican adoptar sus motores. Caldris mantiene Rust + GTK4 + WebKitGTK 6.0 como base; no se introduce Chromium/Blink por copiar una función.

## Proceso obligatorio antes de adoptar algo

1. **Identificar el problema:** describir qué necesidad concreta de Caldris resuelve y cómo se comporta actualmente.
2. **Encontrar la fuente primaria:** preferir documentación oficial y repositorios upstream; identificar versión, mantenedores y estado de mantenimiento.
3. **Revisar licencia y procedencia:** comprobar la licencia del código y, por separado, la de datos, listas, modelos, recursos y marcas. Cumplir avisos, atribución y obligaciones de redistribución.
4. **Comprobar compatibilidad real:** revisar API, versión mínima de WebKitGTK disponible en Debian 13, bindings Rust, GTK y dependencias. No asumir que una API de Chromium/Firefox puede trasladarse directamente.
5. **Evaluar seguridad y privacidad:** revisar superficie de ataque, permisos, datos transmitidos, almacenamiento, telemetría, servicios externos, dependencias y comportamiento ante fallos.
6. **Adaptar de forma acotada:** reutilizar el mecanismo mínimo necesario; mantener límites claros entre GTK, WebKit, workers y lógica pura. Evitar arrastrar subsistemas enteros sin necesidad.
7. **Probar y documentar:** añadir pruebas para los casos normales, errores y regresiones; documentar diferencias con el upstream y limitaciones conocidas.
8. **Revisar mantenimiento:** registrar de dónde viene la idea o código y qué habría que revisar cuando upstream cambie.

## Decisión de adopción

Cada candidato termina en una de estas categorías:

- **Reutilizar:** código o mecanismo compatible, licencia clara y beneficio demostrado.
- **Adaptar:** buena solución conceptual o algorítmica, pero necesita una implementación propia para WebKitGTK/Rust.
- **Inspirarse:** tomar comportamiento o diseño sin copiar código.
- **Posponer:** puede ser útil, pero faltan APIs, pruebas, permisos o infraestructura.
- **Descartar:** licencia incompatible/ambigua, riesgo desproporcionado, mantenimiento deficiente o conflicto con los principios de Caldris.

No se adopta una función solo porque otro navegador la tenga.

## Límites no negociables

- No copiar código sin verificar licencia y obligaciones.
- No importar feeds o datasets usando la licencia del código como sustituto de la licencia de los datos.
- No incorporar telemetría, cuentas obligatorias, identificadores publicitarios o llamadas remotas ocultas.
- No degradar sandbox, política de mismo origen, aislamiento ni controles de WebKit para imitar otro navegador.
- No simular compatibilidad con APIs inexistentes en la versión mínima de Debian 13.
- No ocultar limitaciones ni afirmar que una protección está activa antes de integrarla y probarla.
- No añadir dependencias grandes si una adaptación pequeña y mantenible resuelve el problema.

## Aplicación al desarrollo

Antes de crear un subsistema propio —permisos, protección antiphishing, descargas, aislamiento, privacidad, extensiones o compatibilidad— se revisarán soluciones relevantes de proyectos abiertos. Las decisiones se documentarán con fuentes y versiones concretas. La implementación final deberá encajar en Caldris, no convertirse en una copia parcial de otro navegador.

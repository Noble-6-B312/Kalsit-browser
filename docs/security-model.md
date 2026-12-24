# Modelo de seguridad y revisión de navegadores

Estado: decisiones de arquitectura para el prototipo. No representa una certificación, auditoría externa ni protección antiphishing ya implementada.

## Objetivo

Caldris usa WebKitGTK 6.0 como motor y no pretende replicar Chromium/Blink. La aplicación debe conservar las defensas del motor, evitar privilegios innecesarios y añadir controles de navegador donde WebKit delega decisiones al integrador.

Referencias comparadas:
- Firefox: listas locales de sitios reportados que se actualizan periódicamente; cuando una dirección coincide, el navegador puede consultar una coincidencia parcial para comprobar que la entrada siga vigente. La protección de descargas puede enviar metadatos del archivo a un servicio de reputación.
- Brave: usa Safe Browsing para sitios y descargas. Su documentación explica que en escritorio usa un proxy para evitar compartir la IP directamente con Google y que su comprobación de reputación de descargas evita enviar nombre y URLs, a cambio de una detección de archivos maliciosos menos completa que Chrome/Firefox.
- Chromium: documenta el aislamiento de procesos y el sandbox como defensas en profundidad; Safe Browsing es una capa adicional, no sustituto del aislamiento.

## Decisiones para Caldris

### 1. Aislamiento y motor

- Mantener WebKitGTK 6.0 como motor actual; no introducir Chromium/Blink.
- No desactivar la política de mismo origen ni las protecciones web de WebKit.
- Conservar el sandbox obligatorio del proceso web y el aislamiento/cambio de proceso gestionado por WebKit.
- Tratar el proceso web como no confiable: no concederle acceso directo a directorios de perfil ni a capacidades del sistema fuera de las APIs controladas por WebKit.
- Una pestaña no equivale necesariamente a un proceso. La gestión de procesos queda en WebKit.

### 2. Descargas y archivos

- Descargar no significa ejecutar.
- Abrir requiere una acción explícita del usuario y confirmación.
- No usar una lista cerrada de extensiones como control de seguridad: una extensión no valida el contenido y puede impedir flujos legítimos.
- Entregar el archivo a GIO y al manejador elegido por el usuario; Caldris no invoca shell ni ejecuta comandos propios.
- Advertir que el contenido puede ser peligroso, sin afirmar que la confirmación lo vuelve seguro.
- No enviar archivos, nombres ni URLs de descarga a servicios externos en el prototipo.

### 3. Protección contra phishing y malware

**Estado actual: no implementada.** La validación de URLs y el bloqueo de esquemas no admitidos no son una protección antiphishing.

No integrar todavía una consulta en tiempo real a un proveedor. Las comprobaciones por URL pueden revelar al proveedor qué sitios visita el usuario, incluso cuando se envían hashes parciales o solicitudes a través de un proxy.

Diseño preferido para una primera versión:
1. Consumir una fuente de listas de amenazas cuya licencia, formato, frecuencia de actualización y procedencia se hayan revisado.
2. Descargar lotes de listas de forma periódica, no consultar al proveedor cada vez que se visita una página.
3. Verificar integridad y autenticidad del paquete antes de instalarlo; si la fuente no ofrece firma verificable, documentar esa limitación y no presentarla como fuente de confianza equivalente.
4. Guardar la lista localmente y actualizarla mediante escritura temporal y reemplazo atómico.
5. Hacer las comparaciones localmente, sin transmitir direcciones visitadas.
6. Mostrar una página de advertencia local con el dominio afectado y opciones claras para volver atrás. Cualquier excepción debe ser explícita, temporal y no convertirse silenciosamente en una autorización global.
7. Definir caducidad y comportamiento cuando la lista esté obsoleta o no pueda actualizarse. No bloquear toda la navegación por un fallo del servidor de listas.
8. No añadir telemetría, identificadores ni consultas remotas por cada navegación.

No se ha seleccionado aún una fuente de listas. Antes de elegirla hay que revisar términos de uso, redistribución, cobertura, falsos positivos, mantenimiento, formatos, firmas y riesgo de abandono. No declarar a Caldris protegido contra phishing hasta integrar y probar esta capa.

Una posible fase posterior podría evaluar consultas de hash-prefix o un proxy de privacidad, pero solo como opción informada y desactivable, con documentación precisa de los metadatos transmitidos. No es requisito para el primer prototipo.

### 4. Permisos web

La política actual permanece por solicitud: mostrar un diálogo para capacidades reconocidas, denegar tipos desconocidos y no guardar concesiones.

Hay dos señales distintas en WebKitGTK:
- `permission-request`: petición real de una capacidad. El objeto genérico permite `allow`/`deny`, pero no proporciona un origen universal del frame iniciador.
- `query-permission-state`: consulta de la Permissions API. En `webkit6 0.6.1`, `PermissionStateQuery::name()` y `security_origin()` identifican el permiso consultado y su origen de seguridad; `finish()` responde `Granted`, `Denied` o `Prompt`.

La segunda señal no revela automáticamente el origen de una solicitud recibida por la primera. No usar el origen de la página principal como sustituto del frame solicitante. No crear concesiones persistentes hasta poder asociar cada tipo de solicitud a un origen confiable.

Cuando se implemente persistencia:
- Clave de decisión: origen serializado exacto + capacidad concreta, no solo dominio registrable.
- Separar permitir, bloquear y preguntar; desconocido equivale a preguntar o denegar según la capacidad, nunca a permitir.
- Mostrar permisos actuales por sitio y permitir revocarlos.
- Las concesiones de cámara/micrófono/ubicación deben tener indicador visible mientras estén activas y un modo claro de detenerlas.
- El modo privado futuro debe usar almacenamiento efímero de permisos.
- No persistir permisos para capacidades cuyo origen iniciador no pueda identificarse de forma fiable.

### 5. Privacidad del perfil local

- El perfil persistente vive en rutas XDG y en Unix sus directorios se restringen a 0700.
- El historial de descargas guarda solo nombre y tamaño; no URL ni ruta absoluta. El JSON se restringe a 0600.
- El historial de navegación actual es temporal y elimina credenciales, query y fragmentos.
- No introducir sincronización, cuenta obligatoria ni telemetría propia.

## Límites conocidos

- Sin lista antiphishing integrada, Caldris no puede afirmar que detecta sitios de phishing o malware.
- Un archivo abierto con una aplicación externa puede ejecutar contenido activo según el tipo y el manejador elegido.
- El sandbox de WebKit no protege contra todos los fallos del sistema, del kernel, del motor ni de aplicaciones externas.
- La privacidad de listas locales depende también del proveedor, la forma de actualización y la autenticidad del paquete.
- La política de permisos no es aún una interfaz completa de gestión por sitio.

## Referencias

- Firefox, protección contra phishing y malware: https://support.mozilla.org/en-US/kb/how-does-phishing-and-malware-protection-work
- Firefox, datos enviados para protección: https://support.mozilla.org/en-US/kb/how-does-phishing-and-malware-protection-work
- Brave, Safe Browsing y descargas: https://support.brave.app/hc/en-us/articles/15222663599629-Safe-Browsing-in-Brave
- Brave, política de privacidad del navegador: https://brave.com/privacy/browser/
- Chromium, sandbox: https://chromium.googlesource.com/chromium/src/+/main/docs/design/sandbox.md
- WebKitGTK 6.0, `WebView::query-permission-state`: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- Rust `PermissionStateQuery`: https://docs.rs/webkit6/0.6.1/webkit6/struct.PermissionStateQuery.html
- Rust `PermissionState`: https://docs.rs/webkit6/0.6.1/webkit6/enum.PermissionState.html
- Rust `SecurityOrigin`: https://docs.rs/webkit6/0.6.1/webkit6/struct.SecurityOrigin.html

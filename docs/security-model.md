# Modelo de seguridad y revisión de navegadores

Estado: decisiones de arquitectura para el prototipo. No representa una certificación, auditoría externa ni protección antiphishing ya implementada.

## Objetivo

Caldris usa WebKitGTK 6.0 como motor y no pretende replicar Chromium/Blink. La aplicación debe conservar las defensas del motor, evitar privilegios innecesarios y añadir controles de navegador donde WebKit delega decisiones al integrador.

Referencias comparadas:
- Firefox: listas locales de sitios reportados que se actualizan periódicamente; cuando una dirección coincide, el navegador puede consultar una coincidencia parcial para comprobar que la entrada siga vigente. La protección de descargas puede enviar metadatos del archivo a un servicio de reputación.
- Brave: usa Safe Browsing para sitios y descargas. Su documentación explica que en escritorio usa un proxy para evitar compartir la IP directamente con Google y que su comprobación de reputación de descargas evita enviar nombre y URLs, a cambio de una detección de archivos maliciosos menos completa que Chrome/Firefox.
- Chromium: documenta el aislamiento de procesos y el sandbox como defensas en profundidad; Safe Browsing es una capa adicional, no sustituto del aislamiento.

## Privacidad y conexiones de red

El inventario de conexiones iniciadas por la aplicación, las consultas al buscador, la actualización de PhishDestroy y el compromiso de no incluir telemetría propia están documentados en [privacy-and-network.md](privacy-and-network.md). Este inventario distingue las conexiones necesarias para cargar sitios de las conexiones de mantenimiento del navegador y aclara los límites de lo que se ha auditado.

## Estado real de cookies y prevención de rastreo en WebKitGTK 2.54

La sesión persistente de Caldris se crea en `src/profile.rs` con `NetworkSession::new(data_directory, cache_directory)`. La aplicación no configura actualmente ITP, almacenamiento persistente de cookies ni almacenamiento persistente de credenciales HTTP. Es importante no deducir el comportamiento de una opción a partir de que el perfil WebKit tenga directorios persistentes: cada mecanismo tiene su propia política.

- **ITP (Intelligent Tracking Prevention): desactivado actualmente.** La implementación de WebKit usa un valor predeterminado condicionado por plataforma: en Cocoa puede seguir la configuración del navegador, pero en otras plataformas devuelve `false`. Caldris no llama a `set_itp_enabled`, por lo que no debe afirmar que bloquea cookies de terceros. La API pública sí está disponible en WebKitGTK 2.54 y en `webkit6 0.6.1`. Al activarla, WebKit recopila estadísticas locales de carga de recursos y las usa para decidir sobre cookies de terceros y prevención de rastreo; la política de aceptación de cookies `NoThirdParty` queda subordinada a ITP. El comportamiento completo incluye restricciones de almacenamiento y posibles efectos de compatibilidad descritos por WebKit.
- **Cookies no efímeras: no se persisten por defecto.** La documentación de `CookieManager::set_persistent_storage` dice que, si no se configura esa función, el gestor no guarda las cookies no efímeras entre sesiones. Caldris no la llama. Por tanto, la existencia de una sesión persistente no implica que los inicios de sesión basados en cookies sobrevivan al cierre del navegador.
- **Credenciales de autenticación HTTP: persistencia habilitada por defecto en sesiones no efímeras.** WebKit documenta ese valor predeterminado para `NetworkSession`; Caldris no lo desactiva ni presenta todavía una opción propia. Esto se refiere a credenciales de autenticación HTTP gestionadas por WebKit, no equivale a un gestor de contraseñas para formularios web.

**Decisiones pendientes antes de cambiar estos valores:**

1. Evaluar activar ITP como valor predeterminado de privacidad, explicando que puede afectar cookies de terceros, integraciones incrustadas y algunos flujos de inicio de sesión. No describirlo como un bloqueador general de rastreadores: no reemplaza Shields ni un filtro de solicitudes.
2. Decidir explícitamente si las cookies persistentes deben seguir desactivadas o guardarse en un archivo del perfil con controles de permisos y una futura función para borrar datos por sitio. No activar persistencia accidentalmente solo para que los inicios de sesión duren más.
3. Evaluar desactivar la persistencia de credenciales HTTP hasta que exista una decisión visible para el usuario. No confundirla con contraseñas de formularios.
4. Verificar los tres comportamientos en Debian 13/WebKitGTK 2.54.3 y probar sitios reales antes de declarar la política estable.

Referencias de API y comportamiento:
- WebKitGTK 2.54, `NetworkSession::set_itp_enabled`: https://fossies.org/linux/www/webkitgtk-2.54.3.tar.xz/webkitgtk-2.54.3/Documentation/webkitgtk-6.0/method.NetworkSession.set_itp_enabled.html
- WebKit, política de Intelligent Tracking Prevention: https://webkit.org/tracking-prevention/
- WebKitGTK 2.54, persistencia de cookies: https://fossies.org/linux/www/webkitgtk-2.54.3.tar.xz/webkitgtk-2.54.3/Documentation/webkitgtk-6.0/method.CookieManager.set_persistent_storage.html
- WebKitGTK 2.54, credenciales persistentes de NetworkSession: https://fossies.org/linux/www/webkitgtk-2.54.3.tar.xz/webkitgtk-2.54.3/Documentation/webkitgtk-6.0/method.NetworkSession.set_persistent_credential_storage_enabled.html
- WebKit, valor predeterminado de ITP condicionado por plataforma en `WebsiteDataStore::defaultTrackingPreventionEnabled()`: https://github.com/WebKit/WebKit/blob/main/Source/WebKit/UIProcess/WebsiteData/WebsiteDataStore.cpp
- Rust `webkit6 0.6.1`, métodos ITP de `NetworkSession`: https://docs.rs/webkit6/0.6.1/webkit6/struct.NetworkSession.html

## Almacenamiento local de la aplicación

- El directorio de configuración XDG de Caldris se prepara como directorio privado en sistemas Unix (permisos `0700`); se rechazan rutas que sean enlaces simbólicos o no sean directorios.
- `settings.ini` solo admite archivos regulares de hasta 16 KiB. Se rechazan enlaces simbólicos y archivos especiales, y al guardar se asignan permisos `0600` en Unix.
- La configuración actual contiene únicamente el proveedor de búsqueda elegido (identificador, nombre y plantilla HTTPS); no contiene historial de navegación ni credenciales.
- Estos controles reducen exposición local accidental, pero no sustituyen el aislamiento del sistema operativo ni protegen frente a procesos ejecutados con la misma cuenta.

## Decisiones para Caldris

### 1. Aislamiento y motor

- Mantener WebKitGTK 6.0 como motor actual; no introducir Chromium/Blink.
- No desactivar la política de mismo origen ni las protecciones web de WebKit.
- Conservar el sandbox obligatorio del proceso web y el aislamiento/cambio de proceso gestionado por WebKit.
- Tratar el proceso web como no confiable: no concederle acceso directo a directorios de perfil ni a capacidades del sistema fuera de las APIs controladas por WebKit.
- Una pestaña no equivale necesariamente a un proceso. La gestión de procesos queda en WebKit.
- En la base de Debian 13 usada como objetivo (WebKitGTK 2.54.x), el modelo de procesos ya no es una preferencia que la aplicación deba activar: desde WebKit 2.26 solo se permite `MULTIPLE_SECONDARY_PROCESSES`, y `set_process_model()` quedó obsoleto y sin efecto en 2.40. Los bindings Rust `webkit6 0.6.1` tampoco exponen ese setter. No añadir llamadas FFI ni código de configuración para forzar un modo que el motor ya impone.
- WebKit describe procesos WebContent separados del proceso de interfaz y del proceso de red; el contenido web está restringido por el sandbox y las solicitudes a archivos/dispositivos se median mediante la aplicación. Las vistas pueden compartir proceso cuando la arquitectura lo requiere (por ejemplo, vistas relacionadas), por lo que no prometer aislamiento estricto uno-a-uno entre pestañas.
- Caldris debe observar y gestionar `web-process-terminated` por pestaña, ofrecer recuperación/reload cuando sea seguro y no asumir que un fallo de una vista implica que toda la sesión terminó.

### Patrones de otros navegadores que sí encajan

- **Permisos de Firefox:** su Permission Manager combina decisiones persistentes por origen con permisos temporales ligados a una pestaña, que no se escriben en disco y se eliminan al cerrarla. Caldris ya sigue este patrón en su modelo; conviene conservar esa separación y añadir más adelante una vista de permisos del sitio que permita revisar y revocar decisiones persistentes.
- **Panel de permisos de Firefox:** muestra un indicador cuando un sitio tiene permisos especiales y permite limpiar cada decisión. Es un patrón de interfaz útil para evitar que los permisos queden ocultos en un menú general. La UI de Caldris aún no ofrece esa gestión completa.
- **Brave Shields:** sus controles por sitio separan bloqueo de anuncios/rastreadores, cookies de terceros, scripts, HTTPS y fingerprinting. La lección útil es exponer controles comprensibles y reversibles por sitio; no copiar todos los bloqueos por defecto ni introducirlos antes de contar con un punto de interceptación de recursos fiable en WebKitGTK.
- **adblock-rust de Brave:** es una biblioteca Rust reutilizable que implementa filtros de red y cosméticos, reemplazos de recursos y sintaxis de listas populares. Es candidata para una evaluación futura, no una dependencia aprobada: primero hay que demostrar cómo conectar sus decisiones con las solicitudes de recursos de WebKitGTK 6.0 sin bloquear incorrectamente documentos principales, iframes o recursos legítimos.

Referencias técnicas consultadas:
- [WebKit: arquitectura multiproceso](https://docs.webkit.org/Deep%20Dive/Architecture/WebKit2.html)
- [WebKitGTK 2.54: WebContext](https://fossies.org/linux/www/webkitgtk-2.54.3.tar.xz/webkitgtk-2.54.3/Documentation/webkitgtk-6.0/class.WebContext.html)
- [WebKitGTK: obsolescencia de set_process_model desde 2.40](https://webkitgtk.org/reference/webkit2gtk/stable/method.WebContext.set_process_model.html)
- [Firefox: Permission Manager](https://source.firefox.dev/docs/permissions/manager.html)
- [Firefox: panel de permisos del sitio](https://support.mozilla.org/en-US/kb/site-permissions-panel)
- [Brave: política y técnicas de bloqueo](https://github.com/brave/brave-browser/wiki/Blocking-goals-and-policy)
- [Brave: adblock-rust](https://github.com/brave/adblock-rust)

### 2. Descargas y archivos

- Descargar no significa ejecutar.
- Abrir requiere una acción explícita del usuario y confirmación.
- No usar una lista cerrada de extensiones como control de seguridad: una extensión no valida el contenido y puede impedir flujos legítimos.
- Entregar el archivo a GIO y al manejador elegido por el usuario; Caldris no invoca shell ni ejecuta comandos propios.
- Advertir que el contenido puede ser peligroso, sin afirmar que la confirmación lo vuelve seguro.
- No enviar archivos, nombres ni URLs de descarga a servicios externos en el prototipo.
- La protección de reputación de descargas está separada de la protección de navegación. Firefox en Linux (GTK) puede escribir el atributo GIO `metadata::download-uri` con la URL de origen; Firefox omite ese metadato para descargas iniciadas en ventanas privadas. Es útil para que el escritorio conozca la procedencia, pero también persiste una URL que puede revelar información sensible. Caldris no lo adopta: su historial conserva deliberadamente solo nombre y tamaño.
- Chromium/Chrome clasifica descargas mediante señales de tipo de archivo, contexto y veredictos de Safe Browsing; no equivale a bloquear por extensión ni es una garantía que WebKitGTK proporcione automáticamente. Caldris no tiene actualmente un motor de reputación o análisis de archivos: no debe mostrar estados como «analizado», «seguro» o «limpio».
- WebKitGTK 2.54 documenta que `allow-overwrite = false` hace fallar la descarga si el destino ya existe. La selección actual de nombres también comprueba entradas existentes, incluidos enlaces simbólicos rotos. Sin embargo, la documentación pública consultada no promete que esa comprobación previa y la creación posterior del archivo formen una reserva atómica ni describe garantías específicas frente a una sustitución por enlace simbólico entre ambas operaciones. Por tanto, no presentar la selección de nombre como protección completa frente a carreras TOCTOU; una futura mejora deberá estudiar un directorio temporal privado por descarga y una publicación final segura, sin activar sobrescrituras para sortear el problema.
- La ausencia de comprobación de reputación es una limitación explícita del prototipo, no una señal de que los archivos descargados sean confiables. La confirmación antes de abrir reduce aperturas accidentales, pero no analiza el contenido ni sustituye las protecciones del sistema operativo.

Referencias de implementación:
- Firefox, metadatos de origen de descargas por plataforma y atributo GIO en Linux: https://source.firefox.dev/docs/toolkit/components/downloads/index.html
- Firefox Help, protección de descargas y advertencias de archivos: https://support.mozilla.org/en-US/kb/where-find-and-manage-downloaded-files-firefox
- Chromium, criterios de clasificación y Safe Browsing para descargas: https://github.com/chromium/chromium/blob/main/docs/security/faq.md
- WebKitGTK 2.54, `Download:allow-overwrite`: https://fossies.org/linux/www/webkitgtk-2.54.3.tar.xz/webkitgtk-2.54.3/Documentation/webkitgtk-6.0/property.Download.allow-overwrite.html
- WebKitGTK 2.54, `Download::decide-destination` y `set_destination()`: https://fossies.org/linux/www/webkitgtk-2.54.3.tar.xz/webkitgtk-2.54.3/Documentation/webkitgtk-6.0/method.Download.set_destination.html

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

#### Revisión de fuentes consultadas (24 de diciembre de 2026)

| Fuente | Lo que ofrece | Condiciones y límites encontrados | Decisión |
|---|---|---|---|
| PhishTank | Base descargable de URLs de phishing verificadas por la comunidad; varios formatos y actualización horaria. Las descargas automatizadas requieren una clave de aplicación. | La página actual remite a los términos de Cisco; el texto antiguo de OpenDNS aparece expresamente como archivado. No asumir que su antigua licencia CC BY-SA o permiso de uso comercial siga siendo la autorización vigente para redistribuir datos dentro de Caldris. | Candidato para solicitar aclaración escrita sobre integración y redistribución; no integrar todavía. |
| OpenPhish Community | Feed de texto gratuito con actualización cada 12 horas. | Los términos oficiales limitan el servicio a uso personal/investigación y prohíben uso para desarrollo de productos, operaciones de seguridad y distribución a terceros sin consentimiento previo por escrito. | No apto para incluirlo en una versión distribuida de Caldris sin permiso escrito. |
| URLhaus / abuse.ch | Datos de URLs usadas para distribuir malware; API, exportaciones y feeds. No es una lista general de phishing. | Los términos vigentes exigen autenticación; el acceso gratuito se limita a fines no lucrativos y hay condiciones comerciales separadas para URLhaus. Los términos también restringen modificar o crear derivados de la plataforma/IP sin consentimiento. | No asumir permiso para empaquetar o redistribuir el dataset. Consultar a abuse.ch/Spamhaus antes de cualquier integración. |
| Google Safe Browsing v5 | Listas locales de prefijos SHA-256 y consultas de hash para confirmar coincidencias; modos Local List, Real-Time y No-Storage Real-Time. | El uso de Local List no es completamente offline: ante coincidencias locales, el cliente envía prefijos de hash al servicio. El modo OHTTP puede ocultar la IP de Google, pero implica un relay externo. La API está restringida a uso no comercial y exige avisos/atribución específicos. | Buena referencia técnica, pero no adoptar sin resolver primero el alcance de licencia, los avisos requeridos y la política de red. |

La documentación de PhishTank indica que sus bases descargables contienen entradas verificadas y activas, se actualizan cada hora y requieren una clave para descargas automáticas. Su página de términos actual remite al acuerdo de Cisco y etiqueta los términos antiguos como archivados; por tanto, el permiso de uso de los datos no se debe inferir del texto histórico.

OpenPhish no debe confundirse con otros sitios que usan nombres parecidos. La evaluación anterior se refiere a `openphish.com` y sus términos oficiales, que restringen expresamente el uso y la redistribución.

URLhaus se centra en URLs de distribución de malware, no cubre por sí solo todo el phishing. Sus términos actuales diferencian acceso no lucrativo y comercial; no se ha encontrado una autorización clara para empaquetar el conjunto de datos dentro de un navegador redistribuido.

Safe Browsing v5 mejora la privacidad respecto de enviar URLs completas: `hashes.search` transmite prefijos de hashes en lugar de las URLs originales. Aun así, una coincidencia local puede provocar una consulta remota, por lo que no cumple el requisito de comprobación exclusivamente local. El modo OHTTP añade un relay que debe evaluarse como dependencia externa, no como anonimato absoluto.

**Resultado de esta revisión: no hay todavía una fuente aprobada para distribuir con Caldris.** No se añadirá ningún feed, clave API ni consulta remota hasta confirmar por escrito los derechos de uso/redistribución y documentar exactamente los datos transmitidos. Es preferible mantener la protección antiphishing pendiente a introducir una fuente con licencia ambigua o condiciones incompatibles.

#### Nuevo candidato: PhishDestroy / Destroylist (pendiente de diligencia)

La inspección de las fuentes primarias del proyecto aporta más detalle, pero también revela una discrepancia de licencia que impide aprobarlo por ahora.

**Lo que se pudo verificar:**
- La página oficial del dataset declara CC0 1.0 para los datos y MIT para el código del repositorio.
- El repositorio GitHub `phishdestroy/destroylist` contiene un archivo raíz `LICENSE` MIT. La página web distingue esa licencia del dataset CC0, pero el repositorio no incluye, en la raíz examinada, una licencia CC0 independiente junto al `list.json`.
- La ficha de Hugging Face declara MIT para el dataset. Esto contradice o, como mínimo, no coincide con la declaración CC0 de la página oficial.
- `list.json` es un array JSON de hostnames, no un conjunto de objetos con fuente, evidencia, fecha de detección o confianza individual.
- La documentación del pipeline dice que la lista Primary se revisa y añade directamente por el equipo; Community se agrega de más de 13 fuentes externas. No son feeds equivalentes.
- La lista de exclusiones `allow/allowlist.json` se aplica durante la validación, y las apelaciones aprobadas pueden generar exclusiones. Es una señal útil de proceso de corrección, pero no sustituye una auditoría independiente.
- Los feeds DNS-active solo indican que un dominio resolvió durante la comprobación; no demuestran que el sitio siga mostrando phishing. Los feeds HTTP-content tienen mayor evidencia de actividad observada, pero el propio proyecto advierte sobre cloaking.
- El repositorio publica `meta.json` en la rama `dist` con hashes SHA-256 de archivos. Esto ayuda a comprobar integridad respecto de esos metadatos, pero si lista y metadatos proceden del mismo repositorio/cuenta, no constituye una firma independiente ni autentica por sí solo al editor.
- La documentación indica que los dominios se normalizan, deduplican y en ciertos procesos se convierten a dominios registrables; también excluye raíces de proveedores de hosting de determinadas listas de raíz. Caldris no debe asumir que todos los formatos tienen la misma semántica.

**Aclaración de licencia encontrada en la documentación oficial de la API:** la página `api.destroy.tools` separa expresamente los datos propios de PhishDestroy (listas `primary`, `primary_active` y `primary_content`) bajo CC0 1.0, con permiso declarado para filtrar, combinar y redistribuir incluso comercialmente; la lista `community` está sujeta a los términos de cada fuente upstream; el código de ejemplo y herramientas es MIT. Esto resuelve la ambigüedad para las listas propias concretas, pero no concede derechos sobre Community.

La página del dataset también declara CC0 para los datos, mientras que el repositorio GitHub contiene un `LICENSE` MIT y la copia de Hugging Face declara MIT. Estas señales siguen siendo confusas si se mira el repositorio o el mirror de forma aislada. Para evitar mezclar alcances, cualquier evaluación de Caldris debe fijar como fuente el endpoint oficial `/v1/feed/primary.json` y conservar copia de la declaración CC0 específica de la API. No usar el mirror Hugging Face ni inferir la licencia del dataset a partir del archivo MIT del código.

**Implementación inicial del almacenamiento verificado (prototipo):**
- `src/threat_store.rs` recibe bytes y un SHA-256 esperado suministrado por el llamador; no realiza conexiones de red ni interpreta por sí mismo el índice de metadatos del proveedor.
- Comprueba que el hash tenga 64 dígitos hexadecimales y compara el SHA-256 calculado antes de parsear o escribir.
- Reutiliza el parser estricto de Primary; solo después de validar el feed crea un archivo temporal exclusivo en el mismo directorio.
- En Unix restringe el archivo temporal a `0600`, sincroniza su contenido y usa `rename` para sustituir el snapshot; después intenta sincronizar el directorio.
- Rechaza destinos existentes que no sean archivos regulares y conserva el snapshot anterior ante errores de checksum, formato o escritura previos al reemplazo.
- El directorio padre debe existir y ser un directorio privado propiedad de Caldris; este módulo no cambia permisos de directorios arbitrarios.
- Se añadieron pruebas unitarias para instalación válida, checksum incorrecto, feed Community y checksum malformado. Están escritas, no ejecutadas.

Esto no descarga datos, no autentica criptográficamente al proveedor y no activa bloqueo de navegación. La integridad del hash sigue dependiendo de la confianza en los metadatos obtenidos por el futuro cliente HTTPS. Además, si la sincronización del directorio falla después del `rename`, el archivo nuevo ya puede estar instalado aunque la función reporte un error de durabilidad; el llamador deberá volver a inspeccionar el snapshot en ese caso.

**Decisión técnica provisional:** Primary queda aprobado como candidato de licencia para una prueba aislada, condicionado a fijar y archivar la versión exacta del feed y su metadato. Community queda excluido. No realizar consultas de reputación por cada visita: descargar el feed y comparar localmente. El endpoint de feeds documenta JSON con `list`, `count`, `updated_at`, `domains[]`, ETag/Last-Modified, gzip y SHA-256 publicados en `/v1/feeds`. El endpoint delta conserva eliminaciones durante 30 días; una sincronización más antigua devuelve HTTP 410 y requiere descarga completa. Para la primera prueba, preferir snapshot completo antes de implementar deltas.

**Observación de una respuesta real de metadatos (20 de diciembre de 2026):** Primary declaraba 245.875 entradas y el JSON ocupaba 5.616.237 bytes; el SHA-256 publicado era `02accc76ee370b2c5fae9e24fe6d1552b2f5688ee5fc7999504f8233861e56cd`. Esto es una muestra fechada, no un valor permanente ni una verificación independiente: el siguiente paso de implementación deberá descargar los bytes y recalcular el hash localmente. La consulta de `/v1/health` observada el 23 de diciembre informó estado `ok`, sincronización reciente y ninguna lista obsoleta; ese estado también es temporal.

El endpoint `/v1/feeds` es un índice de metadatos y checksums; el feed real es el recurso separado `/v1/feed/primary.json`. Caldris no debe considerar el checksum como firma digital: HTTPS protege el transporte y el hash detecta discrepancias respecto del índice recibido, pero ambos dependen de la confianza en el mismo proveedor.

Antes de cualquier bloqueo:
1. Validar cada hostname estrictamente (longitud, etiquetas DNS, puntos, caracteres, IDNA y rechazo de IPs/URLs malformadas).
2. Comparar límites de dominio por etiquetas, nunca por simple coincidencia de sufijos de texto: `notexample.com` no debe coincidir con `example.com`.
3. Definir expresamente si una entrada raíz cubre subdominios; mostrar el dominio que produjo la coincidencia y no tratar el feed como evidencia infalible.
4. Diseñar una página de advertencia reversible, con opción temporal de continuar y una forma de reportar falsos positivos.
5. Rechazar actualizaciones incompletas o corruptas: límite de tamaño, parseo completo, conteo/anomalías, hash, escritura temporal y reemplazo atómico; conservar la última copia válida.
6. No instalar un feed vacío si el proveedor devuelve error, HTML, JSON inválido o una caída inesperada del número de entradas.
7. Mostrar fecha de actualización y estado de antigüedad. La protección no debe presentarse como activa si la lista está vencida o nunca se descargó.

PhishDestroy Primary queda como fuente candidata autorizada para una prueba técnica aislada según la declaración CC0 específica de su API; todavía no es una protección aprobada para producción ni una garantía de detección. Antes de integrar se deben verificar un snapshot real, sus metadatos/checksum, el comportamiento de actualización y los falsos positivos. Community continúa excluido.

Phishing.Database también publica listas, pero la licencia del repositorio/código no demuestra por sí sola los derechos de todos los datos agregados. No se selecciona como fuente en esta etapa.

Una posible fase posterior podría evaluar un proveedor con licencia explícita para integración en navegadores redistribuidos, o una lista de dominio público/CC0 con procedencia y mantenimiento verificables. También puede evaluarse un importador de listas locales elegidas por el usuario, claramente etiquetadas como listas personales y sin afirmar que constituyen protección completa.

### 3.1. Referencias de diseño: Firefox, Brave y Chromium (24-12-2026)

La comparación de sus mecanismos públicos sirve para orientar el diseño, no para copiar implementaciones ni asumir que sus listas tienen la misma licencia o cobertura.

- **Firefox:** descarga listas locales de phishing, malware y software no deseado aproximadamente cada 30 minutos. La documentación de Mozilla indica que la actualización de listas no comunica qué sitios visita el usuario. Ante una coincidencia, puede realizar una comprobación adicional enviando información parcial derivada de la dirección, no la URL completa. La protección de descargas es un flujo distinto y puede enviar metadatos de ciertos ejecutables a Google Safe Browsing.
- **Brave escritorio:** utiliza la implementación Safe Browsing de Chromium. Su documentación describe comprobaciones locales con prefijos de SHA-256 y una consulta de hashes completos solo si hay coincidencia potencial. Brave afirma que no envía URLs completas a Google y que canaliza las consultas mediante un proxy propio para separar la IP del usuario del proveedor. Sus listas se actualizan aproximadamente cada 30 minutos y se consideran válidas durante 45 minutos.
- **Chromium/Chrome:** ofrece niveles de protección estándar y mejorada con diferentes compromisos de privacidad. La documentación de Chrome explica que incluso el modo estándar puede enviar datos adicionales ante señales de un incidente; el modo mejorado puede compartir URLs y fragmentos de contenido en más situaciones. No se adoptará ese comportamiento como valor predeterminado de Caldris.

**Decisiones para Caldris:**

1. Mantener el feed local y la comparación local como camino normal; no transmitir cada URL visitada.
2. Separar protección de navegación, descargas y extensiones. El prototipo actual solo contempla reputación de host para navegación web; no debe presentarse como protección de archivos o complementos.
3. No afirmar que el feed Primary equivale a Safe Browsing: la cobertura, granularidad y frecuencia de actualización son diferentes. Una lista de dominios no sustituye una reputación de URL completa ni análisis de contenido.
4. No copiar los intervalos de 30/45 minutos sin medir la cadencia real del feed elegido. La política actual de seis horas para intentar actualizar y 24 horas para marcar caché obsoleta es una política provisional del prototipo, no una equivalencia con Firefox o Brave.
5. Si más adelante se estudia una verificación remota opcional, debe especificar exactamente qué dato se envía, a qué proveedor, bajo qué condición y cómo se desactiva. No se habilitará por defecto ni se enviarán URLs completas.
6. Una coincidencia debe producir una advertencia explicativa y reversible, no una afirmación de certeza. Una ausencia de coincidencia o una lista vencida tampoco garantiza que el sitio sea seguro.

Fuentes de referencia:
- Mozilla Support, funcionamiento y privacidad de Phishing and Malware Protection: https://support.mozilla.org/en-US/kb/how-does-phishing-and-malware-protection-work
- Brave Help Center, Safe Browsing en Brave: https://support.brave.app/hc/en-us/articles/15222663599629-Safe-Browsing-in-Brave
- Brave, política de privacidad del navegador: https://brave.com/privacy/browser/
- Google Chrome Help, protección de datos en Safe Browsing: https://support.google.com/chrome/answer/13844634

### 4. Permisos web

La política actual permanece por solicitud: mostrar un diálogo para capacidades reconocidas, denegar tipos desconocidos y no guardar concesiones.

Hay dos señales distintas en WebKitGTK:
- `permission-request`: petición real de una capacidad. El objeto genérico permite `allow`/`deny`, pero no proporciona un origen universal del frame iniciador.
- Hay tipos especializados con información adicional. Por ejemplo, `XRPermissionRequest` expone `security_origin()`; en cambio, las APIs Rust consultadas de `GeolocationPermissionRequest` y `UserMediaPermissionRequest` no exponen ese dato. No extrapolar la capacidad de un subtipo a todos los demás.
- `query-permission-state`: consulta de la Permissions API. En `webkit6 0.6.1`, `PermissionStateQuery::name()` y `security_origin()` identifican el permiso consultado y su origen de seguridad; `finish()` responde `Granted`, `Denied` o `Prompt`.

La segunda señal no revela automáticamente el origen de una solicitud recibida por la primera. No presentar el origen de la página principal como si fuera el frame solicitante. No crear concesiones persistentes hasta poder asociar cada tipo de solicitud a un origen confiable.

**Comportamiento de las consultas de estado y notificaciones (revisión de API 24-12-2026):**

- En `webkit6 0.6.1`, `query-permission-state` puede responder mediante `PermissionStateQuery::finish()`. Si la aplicación no maneja una consulta, WebKit documenta que el resultado vuelve a `Prompt`; no se convierte silenciosamente en `Granted`. Por tanto, no hace falta añadir un manejador que conteste `Prompt` a todas las consultas solo para evitar concesiones accidentales. Cuando Caldris implemente decisiones guardadas, deberá contestar según la política real y el origen/capacidad consultados.
- `WebView::context()` permite recuperar el `WebContext` asociado a una vista. Esto ofrece un punto verificable para estudiar la configuración a nivel de contexto, pero no demuestra por sí solo que todas las vistas construidas con distintas rutas del builder compartan el mismo contexto. La relación entre vistas normales, pestañas relacionadas y sesiones de red debe comprobarse antes de conectar un único gestor global.
- `WebContext::initialize_notification_permissions(allowed_origins, disallowed_origins)` es una API de precarga de decisiones de notificaciones de escritorio para procesos web que aún no se han creado. Debe llamarse al atender `initialize-notification-permissions` cuando existan decisiones por origen que aplicar. Para los orígenes incluidos en esas listas, WebKit no genera después un `NotificationPermissionRequest`; por eso una concesión o denegación persistente no puede depender únicamente del diálogo genérico `permission-request`.
- Esta API solo afecta a procesos web futuros. No revoca por sí misma permisos ya aplicados en procesos existentes ni sustituye una interfaz de revocación. Tampoco se debe llamar con listas vacías como cambio cosmético: mientras no haya decisiones persistentes, no aporta una política nueva.

**Decisión de implementación:** mantener el flujo actual sin persistencia. Antes de añadir gestión por sitio, crear una arquitectura única y explícita de `WebContext` para las vistas normales, definir almacenamiento/revocación y conectar tanto las consultas `query-permission-state` como la precarga de notificaciones. Probar el ciclo con procesos web nuevos y ya existentes en Debian 13 antes de presentar la función como terminada.

La clasificación de solicitudes conocidas en el diálogo usa nombres GType completos y exactos (por ejemplo, `WebKitGeolocationPermissionRequest`), no coincidencias parciales de subcadenas. Los tipos futuros, clases con nombres parecidos y tipos no reconocidos no reciben un diálogo aprobable: se deniegan. Hay pruebas unitarias para nombres desconocidos y falsos parecidos; están escritas, no ejecutadas.

El diálogo actual muestra el origen de la pestaña como contexto, no como identidad probada del solicitante. Aclara que el frame iniciador podría ser contenido incrustado y usa **No** como respuesta predeterminada. Esto reduce la posibilidad de confundir el origen principal con el origen que pidió el permiso, pero no sustituye una atribución exacta por solicitud. Las concesiones siguen siendo temporales y no se guardan.

Cuando se implemente persistencia:
- Clave de decisión: origen serializado exacto + capacidad concreta, no solo dominio registrable.
- Separar permitir, bloquear y preguntar; desconocido equivale a preguntar o denegar según la capacidad, nunca a permitir.
- Mostrar permisos actuales por sitio y permitir revocarlos.
- Las concesiones de cámara/micrófono/ubicación deben tener indicador visible mientras estén activas y un modo claro de detenerlas.
- El modo privado futuro debe usar almacenamiento efímero de permisos.
- No persistir permisos para capacidades cuyo origen iniciador no pueda identificarse de forma fiable.

#### Indicadores y parada de capturas multimedia

**Primera integración en la interfaz (24-12-2026):**

- Cada pestaña observa las propiedades WebKit `camera-capture-state`, `microphone-capture-state` y `display-capture-state` mediante notificaciones GObject locales.
- Si una propiedad indica `Active` o `Muted`, la etiqueta de esa pestaña muestra qué dispositivo está siendo utilizado y aparece el control **Detener**.
- El control cambia a `None` únicamente los dispositivos que estaban en estado activo o silenciado. Esto solicita a WebKit que detenga esas capturas.
- El control afecta solo al `WebView` de esa pestaña; no detiene capturas de otras pestañas.
- La etiqueta diferencia estados activos y silenciados. No es un indicador del uso de audio reproducido por la página; eso es una propiedad distinta (`is-playing-audio`).

**Límites importantes:**

- WebKit documenta que una página puede volver a solicitar la captura después de que la aplicación establezca el estado `None`. Por eso, detener la captura no equivale a revocar permanentemente el permiso ni a bloquear futuras solicitudes.
- Las solicitudes posteriores siguen pasando por el diálogo de permisos actual. No se guardan concesiones permanentes.
- El estado se obtiene de las propiedades del propio `WebView`; no se intenta inferir actividad leyendo JavaScript de la página.
- La etiqueta muestra la actividad de la pestaña, pero no identifica con certeza el frame/origen incrustado que inició la captura. La limitación de atribución del diálogo de permisos sigue vigente.
- Esta primera integración no es todavía un panel global de privacidad ni una página de administración de permisos por sitio.

Se reutiliza la API pública de WebKitGTK, no código de Firefox/Brave/Chromium: los tres estados de captura y sus setters están expuestos por `webkit6 0.6.1`. El patrón de interfaz toma como referencia la convención de otros navegadores de hacer visible el uso de dispositivos, adaptada al modelo de pestañas de Caldris.

Las pruebas y la compilación no se han ejecutado. Se debe comprobar en Debian 13 que las notificaciones de las tres propiedades llegan correctamente, que el control detiene cada tipo de captura y que una nueva solicitud vuelve a mostrar el diálogo.

### 4.1 Diseño del gestor de permisos por sitio y pestaña

El diseño detallado, las fases y las limitaciones de atribución están en [permission-manager-design.md](permission-manager-design.md). La referencia principal es el modelo por origen/capacidad y permisos temporales por pestaña de Firefox, adaptado a las API de WebKitGTK. La persistencia no se activará hasta resolver la atribución fiable de las solicitudes y la precarga especial de notificaciones.

### 5. Privacidad del perfil local

- El perfil persistente vive en rutas XDG y en Unix sus directorios se restringen a 0700.
- Antes de ajustar permisos, la aplicación inspecciona el componente final de cada directorio de perfil con `symlink_metadata` y rechaza enlaces simbólicos o rutas que no sean directorios. Esto evita seguir un enlace simbólico final preexistente y cambiar accidentalmente los permisos de su destino. No elimina todas las carreras TOCTOU ni valida cada componente padre; el directorio XDG debe seguir siendo controlado por el usuario.
- El historial de descargas guarda solo nombre y tamaño; no URL ni ruta absoluta. Su lectura rechaza enlaces simbólicos, archivos no regulares y documentos mayores de 64 KiB. La escritura usa un temporal exclusivo, permisos Unix `0600`, sincronización y reemplazo atómico; un historial existente malformado no se sobrescribe automáticamente.
- El historial de navegación actual es temporal y elimina credenciales, query y fragmentos.
- No introducir sincronización, cuenta obligatoria ni telemetría propia.

## Límites conocidos

- Sin lista antiphishing integrada, Caldris no puede afirmar que detecta sitios de phishing o malware.
- Un archivo abierto con una aplicación externa puede ejecutar contenido activo según el tipo y el manejador elegido.
- El sandbox de WebKit no protege contra todos los fallos del sistema, del kernel, del motor ni de aplicaciones externas.
- La privacidad de listas locales depende también del proveedor, la forma de actualización y la autenticidad del paquete.
- La política de permisos no es aún una interfaz completa de gestión por sitio.

## Referencias

- Firefox, protección contra phishing y malware y datos transmitidos: https://support.mozilla.org/en-US/kb/how-does-phishing-and-malware-protection-work
- PhishTank, información para desarrolladores y descargas de bases: https://www.phishtank.org/developer_info.php
- PhishDestroy, documentación oficial de API, feeds, deltas y licencia diferenciada Primary/Community/código: https://api.destroy.tools/
- PhishDestroy, descripción y licencia declarada del dataset: https://phishdestroy.io/dataset
- PhishDestroy, repositorio Destroylist y feeds: https://github.com/phishdestroy/destroylist
- PhishDestroy, archivo LICENSE MIT del repositorio: https://github.com/phishdestroy/destroylist/blob/main/LICENSE
- PhishDestroy, pipeline y distinción Primary/Community: https://github.com/phishdestroy/destroylist/wiki/Data-Pipeline
- PhishDestroy, especificación de feeds, cadencia y metadatos: https://github.com/phishdestroy/destroylist
- PhishDestroy, ficha Hugging Face (licencia declarada MIT): https://huggingface.co/datasets/phishdestroy/destroylist
- Phishing.Database, repositorio y feeds: https://github.com/Phishing-Database/Phishing.Database
- PhishTank, términos actuales y archivo de términos anteriores: https://phishtank.net/terms.php
- Cisco, términos generales actualmente enlazados por PhishTank: https://www.cisco.com/c/en/us/about/legal/cloud-and-software/end_user_license_agreement.html
- OpenPhish, feed comunitario y frecuencia: https://www.openphish.com/phishing_feeds.html
- OpenPhish, términos de uso: https://www.openphish.com/terms.html
- URLhaus, descripción y términos para proveedores: https://urlhaus.abuse.ch/about
- abuse.ch, términos de uso vigentes: https://abuse.ch/terms-of-use/
- Google Safe Browsing v5, visión general, modos y privacidad: https://developers.google.com/safe-browsing/reference
- Google Safe Browsing v5, Local List Mode: https://developers.google.com/safe-browsing/reference/Local.List.Mode
- Brave, Safe Browsing y descargas: https://support.brave.app/hc/en-us/articles/15222663599629-Safe-Browsing-in-Brave
- Brave, política de privacidad del navegador: https://brave.com/privacy/browser/
- Chromium, sandbox: https://chromium.googlesource.com/chromium/src/+/main/docs/design/sandbox.md
- WebKitGTK 6.0, `WebView::query-permission-state`: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- Rust `PermissionStateQuery`: https://docs.rs/webkit6/0.6.1/webkit6/struct.PermissionStateQuery.html
- Rust `PermissionState`: https://docs.rs/webkit6/0.6.1/webkit6/enum.PermissionState.html
- Rust `SecurityOrigin`: https://docs.rs/webkit6/0.6.1/webkit6/struct.SecurityOrigin.html
- Rust `WebView` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/struct.WebView.html
- Rust `MediaCaptureState` en webkit6 0.6.1: https://docs.rs/webkit6/0.6.1/webkit6/enum.MediaCaptureState.html
- WebKitGTK, propiedad `camera-capture-state`: https://webkitgtk.org/reference/webkit2gtk/stable/property.WebView.camera-capture-state.html
- WebKitGTK, propiedad `display-capture-state`: https://webkitgtk.org/reference/webkit2gtk/stable/property.WebView.display-capture-state.html


#### Catálogo de metadatos del feed (prototipo)

- `src/threat_metadata.rs` interpreta el catálogo `/v1/feeds` y extrae exclusivamente `lists.primary.files.json`.
- La URL se fija exactamente a `https://api.destroy.tools/v1/feed/primary.json`; no se acepta que el catálogo redirija el cliente a otro host, esquema o lista.
- Se validan límites de tamaño y cantidad, fecha UTC con formato esperado y SHA-256 hexadecimal de 64 caracteres.
- El parser no realiza solicitudes HTTP ni instala datos. El tamaño y checksum anunciados deberán compararse con los bytes realmente descargados antes de llamar a `install_verified_snapshot`.
- El checksum del catálogo sigue dependiendo de HTTPS y del propio proveedor; no es una firma digital independiente.
- Se añadieron pruebas unitarias para metadatos válidos, URL no autorizada, límites y checksum malformado. Están escritas, no ejecutadas.

La documentación vigente publica `/v1/feeds` como catálogo con conteo, fecha de compilación, URL, tamaño y SHA-256 por formato. También documenta ETag/Last-Modified para feeds y deltas, HTTP 410 cuando el cursor incremental supera la retención de 30 días y HTTP 429 con `Retry-After`. La primera implementación seguirá usando snapshot completo; los deltas se posponen para evitar complejidad de reconciliación hasta que la ruta completa esté probada.


#### Cliente HTTPS de actualización (prototipo aislado)

- `src/threat_update.rs` consulta el catálogo oficial `https://api.destroy.tools/v1/feeds` y descarga únicamente `primary.json`.
- Usa `reqwest` con TLS Rustls, HTTPS obligatorio, redirecciones desactivadas, timeout de conexión de 10 s y timeout total de 45 s.
- Solicita `Accept-Encoding: identity`: el checksum y el tamaño publicados se comparan con los bytes sin compresión, sin ambigüedad por descompresión automática.
- Limita el catálogo a 1 MiB y el feed a 32 MiB; valida también `Content-Length` cuando el servidor lo envía.
- Rechaza estados HTTP no exitosos; para 429 informa `Retry-After`, sin reintentos automáticos ni bucles.
- Antes de instalar, compara tamaño, cantidad, fecha y estructura. El almacenamiento vuelve a verificar SHA-256 y reemplaza el snapshot atómicamente.
- La función es síncrona y está documentada para ejecutarse exclusivamente en un hilo de trabajo. Todavía no se conecta a la interfaz ni al flujo de navegación.
- No usa cookies, credenciales, URLs visitadas ni datos del usuario; las únicas solicitudes son al catálogo y al feed fijados en el código.
- Las pruebas unitarias de consistencia de snapshot están escritas, no ejecutadas. No se ha compilado el proyecto.

La API actual documenta `/v1/feeds` como un objeto `lists.primary.files.json` con `url`, `bytes` y `sha256`; el feed JSON contiene `list`, `count`, `updated_at` y `domains[]`. Los feeds admiten ETag/Last-Modified y gzip, pero la primera versión descarga un snapshot completo sin compresión. La sincronización incremental y las peticiones condicionales quedan pospuestas hasta validar el ciclo completo y la persistencia del cursor.

#### Estado persistente de la caché antiphishing (prototipo)

- `src/threat_state.rs` guarda un archivo lateral JSON junto al snapshot, en el mismo directorio privado de la aplicación.
- Registra versión del esquema, proveedor Primary, cantidad de dominios, fecha publicada por el proveedor, instante local de descarga, tamaño y SHA-256.
- Al guardar el estado vuelve a leer el snapshot y verifica checksum, tamaño, cantidad y fecha contra el informe del actualizador.
- Al cargarlo vuelve a verificar el estado, el tipo de archivo, tamaño, checksum y estructura completa del feed. Un estado ausente, alterado o incompatible hace que la caché no esté disponible; no se interpreta como una lista vacía ni como navegación segura.
- El JSON de estado se instala mediante archivo temporal exclusivo, permisos Unix `0600`, sincronización y reemplazo atómico. Los dos archivos deben estar en el mismo directorio privado.
- La caché se marca como reciente hasta 24 horas; después se marca obsoleta, pero sigue disponible para comprobación local. Si el reloj retrocede y la descarga aparece en el futuro, el estado queda como `ClockSkew`, no como reciente.
- Este estado no es una firma criptográfica independiente. Un atacante que pueda modificar ambos archivos en el perfil también puede falsificar sus metadatos; la protección depende de los permisos del perfil y de la descarga HTTPS verificada.
- La persistencia está implementada como funciones aisladas, pero todavía no está conectada al arranque del navegador ni al ciclo automático de actualización. Las pruebas están escritas, no ejecutadas.

#### Trabajadores de caché y actualización (prototipo)

- `src/threat_worker.rs` expone operaciones asíncronas mediante canales estándar de Rust: carga/verificación de caché y actualización HTTPS.
- El trabajo de disco, parsing y red se ejecuta en hilos dedicados; el módulo no recibe ni manipula objetos GTK.
- La interfaz podrá consultar los receptores desde el bucle principal sin bloquearlo. La integración del sondeo, indicadores visuales y política de inicio todavía no está hecha.
- Los fallos al crear un hilo se devuelven como errores; los resultados del trabajo se envían por canal y el receptor puede cerrarse sin provocar un panic. Si una actualización falla, el resultado conserva también la última caché verificada disponible para que la interfaz no tenga que descartarla.
- La actualización descarga primero a un archivo temporal y luego conserva snapshots inmutables con nombre derivado de SHA-256. El sidecar versionado apunta al snapshot activo y se sustituye atómicamente solo después de verificar y sincronizar el nuevo archivo.
- Un fallo antes de cambiar el sidecar deja la versión anterior referenciada y usable; puede quedar un snapshot huérfano, que no se usa. Un mutex de proceso y adquisición no bloqueante evita que esta instancia lance dos actualizaciones simultáneas; no coordina instancias separadas del navegador.
- El esquema de estado v2 guarda el nombre del snapshot; el cargador mantiene compatibilidad con estados v1 que usan el archivo fijo anterior.
- La limpieza de snapshots antiguos queda pospuesta: primero se prioriza conservar recuperación segura y evitar borrar una versión todavía referenciada.
- No hay temporizador, actualización automática en segundo plano ni bloqueo de navegación conectado todavía.


#### Servicio de política de caché (prototipo)

- `src/threat_service.rs` coordina en una sola operación de fondo la carga/verificación de la caché y la decisión de actualizar.
- Si no existe una caché válida, intenta obtener un snapshot completo. Si existe una caché reciente con menos de seis horas desde la descarga, no realiza una solicitud de red.
- A partir de seis horas vuelve a consultar el feed. La caché se etiqueta como obsoleta después de 24 horas, pero no se elimina: si la actualización falla, se conserva la última copia previamente verificada.
- Un reloj del sistema que sitúe la descarga en el futuro fuerza una actualización y no convierte la caché en reciente.
- El resultado distingue entre actualización no necesaria, actualización completada y fallo; también conserva el error de carga inicial cuando la caché anterior no era válida.
- La API es de una sola ejecución iniciada explícitamente por el llamador. No hay temporizador ni actualización periódica durante una sesión.
- `profile::threat_cache_paths()` prepara `$XDG_DATA_HOME/rhovian-browser/threats` con permisos privados Unix `0700` y devuelve las rutas del snapshot y del estado.
- Al crear la ventana principal, GTK inicia el servicio una sola vez. La interfaz consulta el canal mediante un temporizador local de 100 ms; la carga, el disco, el parseo y la red permanecen en el hilo de trabajo.
- Un indicador separado informa si la lista está disponible, obsoleta, tiene desfase de reloj o no pudo cargarse, además del resultado de la actualización. El texto deja explícito que el bloqueo todavía no está activado.
- Las pruebas de política cubren caché ausente, umbral de seis horas, caché obsoleta y desfase del reloj. Están escritas, no ejecutadas.

El servicio ya se inicia al arrancar la ventana y su resultado se refleja en la interfaz sin bloquear el bucle GTK. Esto solo prepara y muestra el estado de la lista local: todavía no se pasa el `ThreatList` a las pestañas ni se bloquea ninguna navegación. No se debe interpretar el indicador como protección antiphishing activa.


#### Clasificación local de navegación (motor de decisión)

- `src/threat_guard.rs` añade una capa pura que clasifica una URI frente a un `ThreatList` previamente verificado.
- Solo evalúa HTTP y HTTPS. Esquemas internos/externos, URLs malformadas y URLs con credenciales se marcan como omitidas, nunca como seguras.
- La coincidencia es por hostname exacto; no se extiende automáticamente a subdominios ni a dominios parecidos por sufijo.
- La función no realiza red, disco ni operaciones GTK y no decide por sí misma qué diálogo mostrar.
- Una ausencia de caché o una caché obsoleta debe ser tratada por el llamador como estado no concluyente; no equivale a una navegación limpia.
- Se añadieron pruebas para HTTP/HTTPS, puertos, subdominios, sufijos engañosos, IDN, esquemas no web, credenciales y URLs malformadas. Están escritas, no ejecutadas.

Esta capa todavía no está conectada a `decide-policy` de WebKit ni muestra advertencias. La integración visual debe identificar correctamente las navegaciones del documento principal, evitar bloquear subrecursos/iframes y ofrecer una excepción explícita de una sola navegación sin crear una lista de confianza permanente.

**Límite de compatibilidad comprobado (24-12-2026):** el paquete `libwebkitgtk-6.0-4` de Debian 13 Trixie está publicado en la rama amd64 como WebKitGTK 2.54.3. La información de frame de origen/destino en `WebKitNavigationAction` fue añadida en WebKit 2.56; por tanto, no está disponible en esa base de Debian. Además, `webkit6 0.6.1` no genera esos métodos: sus features llegan hasta WebKit 2.52. No se debe usar `frame_name()` como sustituto, porque describe el nombre del frame de destino y no demuestra que sea el documento principal.

La integración de bloqueo queda aplazada hasta que exista una estrategia compatible con la versión mínima soportada y con bindings seguros. No se añadirá FFI manual ni se bloquearán todas las decisiones de navegación como atajo.

**Evaluación de WebProcessExtension (24-12-2026):** WebKit 2.54 ofrece extensiones de proceso web. La extensión recibe `page-created`, y `WebKitFrame.is_main_frame()` permite identificar el frame principal. Sin embargo, la señal `WebPage::send-request` entrega una `WebKitURIRequest` asociada a la página, no un identificador del frame que originó cada solicitud; además, esa señal figura como inestable en la API 6.0. La extensión puede enviar mensajes al contexto/vista, pero un mensaje posterior no equivale a una decisión síncrona y cancelable de navegación en `decide-policy`. Existe un crate Rust separado (`webkit-web-process-extension6`), pero añadirlo implicaría un módulo dinámico independiente y no resuelve por sí solo la falta de asociación entre cada solicitud y su frame. La documentación de migración de WebKitGTK 6.0 también advierte que la API de procesos web podría eliminarse en el futuro; no conviene basar una función central de seguridad en ella sin una ruta de soporte clara. Por tanto, esta ruta no demuestra todavía una forma segura y mantenible de bloquear solo la navegación principal y ofrecer una excepción interactiva. No se integrará como bloqueo en esta etapa.

La vía preferida sigue siendo una API de navegación con información explícita del frame disponible en el proceso UI, cuando la versión mínima de WebKit y los bindings Rust puedan garantizarla. Hasta entonces, el clasificador local permanece aislado y no altera la navegación.

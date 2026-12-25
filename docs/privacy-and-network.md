# Privacidad y conexiones de red

Estado: inventario del código del prototipo; no es una captura de tráfico ni una auditoría del comportamiento interno de WebKitGTK o del sistema operativo.

## Compromiso de diseño

Caldris no debe incorporar telemetría propia. En el código de la aplicación no se deben añadir:

- Analítica de uso, eventos de navegación ni estadísticas de comportamiento.
- Historial, búsquedas, pestañas abiertas o identificadores enviados a servidores de Caldris.
- Informes automáticos de fallos o diagnósticos remotos.
- Cuentas obligatorias, sincronización remota, publicidad ni identificadores publicitarios.
- Consultas de reputación que transmitan cada URL visitada a un proveedor.

Este compromiso no significa que navegar sea offline ni que una página no pueda observar una visita. Las conexiones necesarias para cargar una web y las conexiones iniciadas deliberadamente por el usuario se describen por separado.

## Inventario de conexiones observadas en el código

### 1. Sitios web y sus recursos

Cuando el usuario abre una página, WebKitGTK realiza las solicitudes necesarias para cargar el documento y sus recursos: imágenes, scripts, hojas de estilo, fuentes, iframes, APIs y otros contenidos.

- El destino depende del sitio y de los recursos que este utilice.
- El servidor y los servicios de terceros de esa página pueden recibir la IP, la URL solicitada, cabeceras y otros datos normales de la conexión.
- Caldris no convierte esas solicitudes en telemetría propia ni las envía a un servidor central de Caldris.
- La privacidad frente al propio sitio depende también de sus prácticas, de las cookies y del contenido de terceros.

### 2. Política local de cookies y rastreo

La sesión WebKit normal activa ITP explícitamente y desactiva el almacenamiento persistente de credenciales de autenticación HTTP. ITP mantiene estadísticas locales del comportamiento de carga de recursos para aplicar la prevención de rastreo; no añade una conexión a un servicio de Caldris ni transmite por sí mismo un historial de navegación a un proveedor remoto. Las cookies no efímeras no se guardan entre sesiones porque Caldris no configura almacenamiento persistente de cookies.

ITP puede afectar integraciones incrustadas y servicios que dependen de cookies de terceros. La configuración está en el código, pero queda pendiente validarla con sitios reales en Debian 13 antes de declarar estable su compatibilidad.

### 2. Consultas del buscador

La barra de direcciones usa DuckDuckGo por defecto. El código también ofrece Google y Bing y permite guardar una plantilla HTTPS de búsqueda.

- Al buscar, el texto se incluye en la URL del proveedor seleccionado y se navega directamente a ese proveedor.
- Por tanto, el proveedor recibe la consulta y puede observar la conexión y la IP. No sería correcto prometer que el buscador no conoce lo que se busca.
- La consulta no se envía a un servidor de Caldris ni se comparte con todos los buscadores a la vez.
- Cambiar el proveedor cambia el destinatario de las consultas futuras. No convierte al proveedor elegido en un servicio anónimo.

### 3. Lista antiphishing (sin conexión automática)

El prototipo conserva código para descargar y verificar PhishDestroy Primary, pero **la aplicación no lo inicia al abrirse**. No hay una actualización automática ni una consulta por cada visita. La lista tampoco está conectada al bloqueo de navegación, por lo que no debe presentarse como protección antiphishing activa.

Los destinos que usa el módulo de actualización, si una futura acción explícita llega a habilitarlo, están fijados en el código:

- Catálogo: `https://api.destroy.tools/v1/feeds`
- Feed Primary: `https://api.destroy.tools/v1/feed/primary.json`

Actualmente esos destinos no reciben solicitudes de Caldris durante el arranque ni la navegación. Antes de habilitar una actualización manual o automática, la interfaz deberá explicar el proveedor, los datos de conexión que puede observar (incluidos IP pública, momento y User-Agent), y permitir al usuario decidir. La descarga seguirá sin equivaler a protección hasta que exista una integración de navegación revisada y probada.

### 4. Enlaces a aplicaciones externas

Para protocolos admitidos como correo, teléfono, mensajería, Discord y Steam, Caldris exige un gesto del usuario y una confirmación antes de entregar el URI al manejador del escritorio.

- El URI se entrega a la aplicación externa elegida por el sistema.
- Esa aplicación o servicio puede recibir los datos incluidos en el URI.
- Caldris no envía el URI a un servidor propio.

### 5. Actualizaciones, sincronización y diagnóstico remoto

En el código de aplicación revisado no se encontró un cliente para comprobar actualizaciones de Caldris, sincronizar perfiles, enviar informes de fallos ni transmitir analítica. Estas funciones no deben darse por existentes ni añadirse de forma silenciosa.

## Límites de este inventario

- Esta revisión cubre las conexiones iniciadas explícitamente por el código de la aplicación y las rutas de navegación visibles en el repositorio.
- No equivale a una captura de paquetes. No certifica todas las conexiones que podrían realizar WebKitGTK, GLib, el sistema de certificados, el resolvedor DNS, el escritorio o el propio sistema operativo.
- La página web puede iniciar conexiones a terceros desde su contenido. Esas conexiones pertenecen al sitio y a sus recursos, no a un servicio de telemetría de Caldris.
- No se debe describir Caldris como anónimo, imposible de rastrear o completamente offline.

## Regla para futuras funciones

Antes de añadir cualquier conexión de red iniciada por Caldris, la revisión debe registrar:

1. El dominio y el responsable del servicio.
2. Qué datos exactos se transmiten, incluidas cabeceras e identificadores.
3. Qué acción la inicia y con qué frecuencia.
4. Si la función puede operar localmente o desactivarse.
5. La política de retención y la licencia/condiciones del proveedor cuando corresponda.

Una conexión nueva no se justifica solo porque otros navegadores la tengan. Debe aportar una función concreta, minimizar los datos y ser visible para el usuario.

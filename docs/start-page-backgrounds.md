# Fondos fotográficos para la página de inicio

Estado: selección de referencias; los archivos todavía no están incorporados al repositorio.

El fondo **Castillo** actual se conserva como predeterminado. El archivo existente
`data/kalsit-night-landscape.jpg` muestra un castillo fantástico iluminado bajo
un cielo nocturno y una luna anillada. No se sustituye.

## Candidatos seleccionados

Las páginas de Unsplash indican que estas fotografías se pueden usar bajo la
Unsplash License. Se recomienda conservar atribución en Acerca de Kalsit aunque
la licencia no la exige.

| Opción | Fotografía | Autor | Referencia |
|---|---|---|---|
| Aurora | Aurora boreal verde sobre montañas oscuras de Islandia | Tomasz Kotarski | https://unsplash.com/photos/green-aurora-borealis-over-a-dark-mountainous-landscape-YDz3yWWMcQs |
| Atardecer | Lago alpino reflejando la luz dorada del ocaso | Marc Wieland | https://unsplash.com/photos/sunset-over-a-serene-mountain-lake-1Kcgpq1ap9E |
| Bosque | Bosque montañoso con niebla y árboles altos | SOHAM BANERJEE | https://unsplash.com/photos/misty-forest-landscape-with-tall-trees-and-mountains-y-kS36V97xY |
| Océano | Oleaje turquesa sobre una playa de Australia Occidental | Rod Long | https://unsplash.com/photos/turquoise-ocean-waves-gently-crash-on-a-sandy-beach-YLMnqzvXyhU |
| Noche | Cielo estrellado sobre paisaje montañoso nevado | Florian Schindler | https://unsplash.com/photos/starry-night-sky-over-a-snowy-mountain-landscape-I3VWe-dSHKY |

Licencia y condiciones: https://unsplash.com/license

## Requisitos de integración

- Descargar y almacenar los JPEG dentro de `data/backgrounds/`; no cargar
  imágenes desde Internet durante la navegación.
- Usar versiones optimizadas para pantalla panorámica, con un límite de tamaño
  razonable por archivo y sin resolución 4K innecesaria.
- Mantener el selector actual y el valor predeterminado `castle`.
- Mostrar cada fotografía mediante el mismo `Gtk.Picture` compartido por pestaña;
  evitar decodificar una copia por cada pestaña.
- Mantener una capa de contraste sobre la fotografía para que el buscador, el
  logotipo y los accesos sigan siendo legibles en temas claro y oscuro.
- Registrar autores y enlaces en los créditos de Acerca de Kalsit.
- No sustituir los fondos por URL remotas ni hacer peticiones de red en segundo plano.

## Bloqueo de esta fase

El entorno de trabajo remoto disponible no pudo descargar los binarios de
Unsplash (resolución de red externa no disponible). Por eso estas referencias
no se presentan como fondos ya instalados. Se integrarán cuando los archivos
puedan descargarse y verificarse localmente; no se añadieron imágenes falsas,
copias duplicadas ni enlaces remotos como sustituto.

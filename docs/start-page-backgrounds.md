# Fondos fotográficos para la página de inicio

El fondo **Castillo** actual se conserva y sigue siendo el predeterminado
(`castle`). Su imagen integrada es `data/kalsit-night-landscape.jpg`.

Se seleccionaron cinco fotografías de Wikimedia Commons con licencias abiertas
verificadas en sus páginas de archivo. Son candidatas para sustituir los
degradados CSS de las opciones actuales:

| Opción Kalsit | Imagen | Autor | Licencia | Página de origen |
|---|---|---|---|---|
| Aurora | Aurora verde reflejada en un lago de Glacier National Park | NPS / Jacob W. Frank | Dominio público (obra NPS) | https://commons.wikimedia.org/wiki/File:Aurora_Borealis_at_Glacier_National_Park_(26368504193).jpg |
| Atardecer | Puesta de sol en Colorado (la ficha no especifica lago) | 420 Photography | CC0 1.0 | https://commons.wikimedia.org/wiki/File:Mountain_Lake_Sunset.jpg |
| Bosque | Luz filtrándose entre árboles y vegetación | SpessiG | CC0 1.0 | https://commons.wikimedia.org/wiki/File:Landscape_of_a_wild_forest.jpg |
| Océano | Arena amarilla y agua azul en Cape Hatteras | National Park Service | Dominio público (obra NPS) | https://commons.wikimedia.org/wiki/File:Cape_Hatteras_Ocean_and_Beach_(5d06d311-1dd8-b71c-07c1-6b410d6900bf).jpg |
| Noche | Vía Láctea sobre Rocky Mountain National Park | NPS / Jeremy M. White | Dominio público (obra NPS) | https://commons.wikimedia.org/wiki/File:Milky_Way_Over_Rocky_Mountain_National_Park_(26367177284).jpg |

Las páginas de origen documentan las imágenes, autores y licencias. Se corrigieron las descripciones para ajustarlas a lo que realmente declara cada ficha: Atardecer no se describe como lago, y Bosque no se presenta como paisaje montañoso. Las obras
NPS se consideran de dominio público en Estados Unidos por ser trabajos de
empleados federales en el ejercicio de sus funciones; CC0 permite reutilización
y adaptación sin exigir atribución. Kalsit conservará los créditos como buena
práctica.

## Integración prevista

- Guardar las imágenes localmente en `data/backgrounds/`; no depender de URLs
  externas ni hacer descargas durante la navegación.
- Preparar variantes panorámicas optimizadas (objetivo 1920 px de ancho máximo,
  JPEG con calidad razonable) para limitar el tamaño del paquete.
- Mantener `castle` como valor predeterminado y no alterar preferencias ya guardadas.
- Reutilizar una textura GDK por imagen y compartirla entre pestañas.
- Mantener una capa de contraste común para legibilidad del buscador, marca y accesos.

## Estado

Las cinco referencias y sus licencias están verificadas. Los binarios no se han
incorporado todavía: el entorno remoto no logró descargarlos desde Wikimedia
Commons, así que no se modificó el código para apuntar a archivos inexistentes
ni se declaró terminada la integración. La hoja CSS todavía conserva colores
de reserva para esas opciones hasta que los JPEG estén dentro del repositorio.

## Resoluciones verificadas

- Aurora: original 2,400 × 1,600; 2.73 MB.
- Atardecer: original 6,720 × 4,480; 6.31 MB.
- Bosque: original 3,136 × 2,091; 4.75 MB.
- Océano: original 1,252 × 626; 369 KB.
- Noche: original 3,200 × 1,534; 2.52 MB.

Para integrar, conviene usar las miniaturas de 1,280 px cuando estén disponibles,
o generar variantes JPEG de 1,920 px como máximo; no incluir originales de varios
megabytes si no aportan una mejora visible en la pantalla de inicio.


## Fondos personalizados (implementación en curso)

La biblioteca de imágenes personalizadas ya dispone de almacenamiento privado
bajo el directorio de datos de Kalsit y controles de configuración para añadir
y eliminar fondos. Formatos admitidos: JPEG, PNG y WebP; límite de importación:
20 MiB por archivo. Los nombres originales no se usan como rutas de destino y
la eliminación solo acepta identificadores internos `custom-...`.

La selección personalizada se persiste en la configuración y las imágenes
importadas se cargan desde el disco local. La interfaz y el código se han subido
a la rama de trabajo, pero todavía no se han compilado ni probado. No considerar
la función validada hasta comprobar importación, reinicio, selección entre
pestañas, eliminación del fondo activo y rechazo de archivos inválidos.

Los fondos fotográficos integrados (Aurora, Atardecer, Bosque, Océano y Noche)
siguen pendientes de incorporar como recursos locales; Castillo sigue siendo
el predeterminado.

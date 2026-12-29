# Fondos fotográficos para la página de inicio

El fondo **Castillo** actual se conserva y sigue siendo el predeterminado
(`castle`). Su imagen integrada es `data/kalsit-night-landscape.jpg`.

Se seleccionaron cinco fotografías de Wikimedia Commons con licencias abiertas
verificadas en sus páginas de archivo. Son candidatas para sustituir los
degradados CSS de las opciones actuales:

| Opción Kalsit | Imagen | Autor | Licencia | Página de origen |
|---|---|---|---|---|
| Aurora | Aurora boreal sobre el lago McDonald, Glacier National Park | NPS / Jacob W. Frank | Dominio público (obra NPS) | https://commons.wikimedia.org/wiki/File:Aurora_Borealis_at_Glacier_National_Park_(26368504193).jpg |
| Atardecer | Lago de montaña al atardecer en Colorado | 420 Photography | CC0 1.0 | https://commons.wikimedia.org/wiki/File:Mountain_Lake_Sunset.jpg |
| Bosque | Luz filtrándose entre árboles y vegetación | SpessiG | CC0 1.0 | https://commons.wikimedia.org/wiki/File:Landscape_of_a_wild_forest.jpg |
| Océano | Playa y oleaje de Cape Hatteras | National Park Service | Dominio público (obra NPS) | https://commons.wikimedia.org/wiki/File:Cape_Hatteras_Ocean_and_Beach_(5d06d311-1dd8-b71c-07c1-6b410d6900bf).jpg |
| Noche | Vía Láctea sobre Rocky Mountain National Park | NPS / Jeremy M. White | Dominio público (obra NPS) | https://commons.wikimedia.org/wiki/File:Milky_Way_Over_Rocky_Mountain_National_Park_(26367177284).jpg |

Las páginas de origen documentan las imágenes, autores y licencias. Las obras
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

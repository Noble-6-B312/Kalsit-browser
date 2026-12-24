# Comparación de widgets de pestañas

Estado: dos prototipos aislados escritos; ninguno está aceptado para producción ni validado en ejecución.

## Candidatos

| Criterio | Libadwaita: AdwTabView + AdwTabBar | GTK 4: GtkNotebook |
|---|---|---|
| Dependencia Rust adicional | Sí: libadwaita | No: GTK ya es dependencia principal |
| Barra de pestañas | Widget dedicado | Integrada en GtkNotebook |
| Crear y seleccionar | API propia de páginas | API de páginas del notebook |
| Cerrar pestaña | Solicitud de cierre y confirmación explícita | Etiqueta personalizada con botón de cierre |
| Última pestaña | Política propia después de close_page_finish | Política propia después de remove_page |
| Reordenar | Soportado por el modelo de pestañas | Soportado con set_tab_reorderable |
| Muchas pestañas | Barra dedicada; comportamiento visual por validar | set_scrollable agrega desplazamiento |
| Accesibilidad | Por validar en ejecución | GTK documenta roles tab_list, tab y tab_panel |
| Estilo en KDE | Debe comprobarse | Usa el tema GTK del sistema |

## Prototipos

- experiments/tab-widget-spike/: AdwTabView + AdwTabBar, páginas GTK nativas.
- experiments/gtk-notebook-spike/: GtkNotebook, etiquetas personalizadas con botón de cierre y páginas GTK nativas.

Ambos experimentos están fuera del Cargo.toml principal. Ninguno integra WebKit, persistencia, sesiones ni navegación.

## Lectura técnica inicial

GtkNotebook es una alternativa viable para probar el ciclo básico sin añadir una biblioteca Rust adicional. Ya proporciona selección, reordenamiento, pestañas desplazables y roles de accesibilidad. Su principal coste visible es que el botón de cierre y el diseño de cada etiqueta deben construirse manualmente.

AdwTabView ofrece un modelo de pestañas más especializado y un flujo explícito de cierre, pero añade una dependencia de Libadwaita y requiere evaluar su integración visual con KDE Plasma.

No se elige ganador por inspección de API. La decisión requiere compilar ambos experimentos y comparar en Debian 13 / KDE Wayland: apariencia, accesibilidad, teclado, reordenamiento, cierre rápido y estabilidad del último tab.

## Decisión provisional

Mantener ambos experimentos aislados. No modificar dependencias de producción hasta que el usuario pueda probarlos y la comparación sea satisfactoria.

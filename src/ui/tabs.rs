//! Tipos compartidos que representan las pestañas abiertas del navegador.

use std::{cell::{Cell, RefCell}, collections::HashMap, rc::Rc};

use adw;
use webkit6;

use super::gtk;

/// Widgets y estado de carga asociados a una página de pestaña.
pub(crate) struct TabRecord {
    pub(crate) page: gtk::Box,
    pub(crate) tab_page: adw::TabPage,
    pub(crate) stack: gtk::Stack,
    pub(crate) web_view: webkit6::WebView,
    pub(crate) load_failure: Option<String>,
    pub(crate) process_failure: Option<String>,
    pub(crate) _session: webkit6::NetworkSession,
}

/// Colección compartida de pestañas, indexada por un identificador interno.
pub(crate) type Tabs = Rc<RefCell<HashMap<u32, TabRecord>>>;

/// Obtiene una referencia fuerte a la vista de la pestaña seleccionada.
pub(crate) fn active_view(tabs: &Tabs, active_id: &Cell<u32>) -> Option<webkit6::WebView> {
    tabs.borrow()
        .get(&active_id.get())
        .map(|tab| tab.web_view.clone())
}

/// Reserva un identificador de pestaña que no esté actualmente en uso.
pub(crate) fn allocate_tab_id(tabs: &Tabs, next_id: &Cell<u32>) -> u32 {
    let occupied = tabs.borrow();
    let mut candidate = next_id.get();
    while occupied.contains_key(&candidate) {
        candidate = candidate.wrapping_add(1);
    }
    next_id.set(candidate.wrapping_add(1));
    candidate
}

/// Cierra la página correspondiente a una pestaña del TabView.
pub(crate) fn close_tab(tab_view: &adw::TabView, page: &gtk::Box) {
    let tab_page = tab_view.page(page);
    tab_view.close_page(&tab_page);
}

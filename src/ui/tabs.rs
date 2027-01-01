//! Tipos compartidos que representan las pestañas abiertas del navegador.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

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

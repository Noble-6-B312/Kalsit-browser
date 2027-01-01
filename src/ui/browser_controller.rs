//! Controlador de la ventana principal para abrir direcciones externas.

use std::{cell::{Cell, RefCell}, rc::Rc};

use adw;
use url;
use webkit6;

use crate::{
    append_tab,
    history::VisitHistory,
    settings,
    threat_runtime::ThreatRuntime,
    rhovian_browser::permission_store::PermissionManager,
};
use super::{Controls, Tabs, gtk};

pub(crate) struct BrowserController {
    pub(crate) window: adw::ApplicationWindow,
    pub(crate) tab_view: adw::TabView,
    pub(crate) tabs: Tabs,
    pub(crate) session: webkit6::NetworkSession,
    pub(crate) web_context: webkit6::WebContext,
    pub(crate) permission_manager: Rc<RefCell<PermissionManager>>,
    pub(crate) threat_runtime: Rc<RefCell<ThreatRuntime>>,
    pub(crate) active_id: Rc<Cell<u32>>,
    pub(crate) next_id: Rc<Cell<u32>>,
    pub(crate) controls: Controls,
    pub(crate) history: Rc<RefCell<VisitHistory>>,
    pub(crate) history_list: gtk::Box,
    pub(crate) settings: Rc<RefCell<settings::BrowserSettings>>,
}

impl BrowserController {
    pub(crate) fn open_external_url(&self, uri: &url::Url, reuse_start_tab: bool) {
        let current = self.tabs.borrow().get(&self.active_id.get()).map(|tab| {
            let is_empty_start = tab.stack.visible_child_name().as_deref() == Some("start")
                && tab.web_view.uri().is_none();
            (tab.web_view.clone(), tab.stack.clone(), is_empty_start)
        });

        let reusable = if reuse_start_tab {
            current.filter(|(_, _, is_empty_start)| *is_empty_start)
        } else {
            None
        };

        let view = if let Some((view, stack, _)) = reusable {
            stack.set_visible_child_name("web");
            view
        } else {
            let (view, _) = append_tab(
                &self.tab_view,
                &self.tabs,
                &self.settings,
                &self.session,
                &self.web_context,
                &self.permission_manager,
                &self.threat_runtime,
                &self.active_id,
                &self.next_id,
                &self.controls,
                Some(&self.history),
                &self.history_list,
                None,
                false,
            );
            view
        };

        view.load_uri(uri.as_str());
        self.window.present();
    }
}

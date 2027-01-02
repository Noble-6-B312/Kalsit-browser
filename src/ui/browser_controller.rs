//! Controlador de la ventana principal para abrir direcciones externas.

use std::{cell::{Cell, RefCell}, rc::Rc};


use crate::{
    append_tab,
    history::VisitHistory,
    settings,
    threat_runtime::ThreatRuntime,
};
use rhovian_browser::permission_store::PermissionManager;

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
    pub(crate) tab_strip: gtk::glib::WeakRef<gtk::Box>,
    pub(crate) settings: Rc<RefCell<settings::BrowserSettings>>,
}

impl BrowserController {
    /// Connects desktop-open requests to the active browser window.
    /// Invalid external URIs are discarded before the application is activated.
    pub(crate) fn attach_open_handler(
        app: &gtk::Application,
        controller: Rc<RefCell<Option<Self>>>,
    ) {
        app.connect_open(move |app, files, _hint| {
            let urls: Vec<_> = files
                .iter()
                .filter_map(|file| {
                    let uri = file.uri();
                    crate::navigation::parse_external_uri(uri.as_str()).ok()
                })
                .collect();
            if urls.is_empty() {
                return;
            }

            if controller.borrow().is_none() {
                app.activate();
            }
            let browser_ref = controller.borrow();
            let Some(browser) = browser_ref.as_ref() else {
                return;
            };
            for (index, url) in urls.iter().enumerate() {
                browser.open_external_url(url, index == 0);
            }
        });
    }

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
                &crate::TabCreationContext {
                    tab_view: &self.tab_view,
                    tabs: &self.tabs,
                    settings: &self.settings,
                    session: &self.session,
                    web_context: &self.web_context,
                    permission_manager: &self.permission_manager,
                    threat_runtime: &self.threat_runtime,
                    active_id: &self.active_id,
                    next_id: &self.next_id,
                    controls: &self.controls,
                    history: Some(&self.history),
                    history_list: &self.history_list,
                    tab_strip: Some(&self.tab_strip),
                },
                crate::TabOpenOptions { related_source: None, defer_presentation: false },
            );
            view
        };

        view.load_uri(uri.as_str());
        self.window.present();
    }
}

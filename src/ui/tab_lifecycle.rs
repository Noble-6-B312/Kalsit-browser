//! Navegación y estado de carga de las pestañas WebKit.

use std::{cell::Cell, rc::Rc};

use crate::{history::VisitHistory, refresh_active, refresh_history_list};
use super::{Controls, Tabs, gtk};
use webkit6::{LoadEvent, prelude::*};

/// Conecta los eventos de navegación que actualizan carga, historial y errores.
pub(crate) fn attach_navigation_events(
    web_view: &webkit6::WebView,
    id: u32,
    tabs: &Tabs,
    active_id: &Rc<Cell<u32>>,
    controls: &Controls,
    stack: &gtk::Stack,
    history: Option<&Rc<std::cell::RefCell<VisitHistory>>>,
    history_list: &gtk::Box,
) {
    let weak_tabs = Rc::downgrade(tabs);
    let active = Rc::clone(active_id);
    let controls_for_load = controls.clone();
    let stack_for_load = stack.downgrade();
    let history_for_load = history.cloned();
    let history_list_ref = history_list.downgrade();
    let tabs_for_history = Rc::downgrade(tabs);
    let active_for_history = Rc::clone(active_id);
    web_view.connect_load_changed(move |view, event| {
        if event == LoadEvent::Started || event == LoadEvent::Finished {
            if let Some(tabs) = weak_tabs.upgrade() {
                if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                    tab.tab_page.set_loading(event == LoadEvent::Started);
                    if event == LoadEvent::Started {
                        tab.load_failure = None;
                        tab.process_failure = None;
                    }
                }
            }
        }
        if event == LoadEvent::Started {
            if let Some(stack) = stack_for_load.upgrade() {
                stack.set_visible_child_name("web");
            }
        }
        if event == LoadEvent::Committed {
            if let (Some(history), Some(uri)) = (&history_for_load, view.uri()) {
                history.borrow_mut().record(uri.as_str());
                // Refresh an open history menu, without rebuilding hidden widgets.
                if let Some(list) = history_list_ref.upgrade() {
                    if list.is_mapped() {
                        refresh_history_list(
                            &list,
                            history,
                            &tabs_for_history,
                            &active_for_history,
                        );
                    }
                }
            }
        }
        refresh_active(id, &weak_tabs, &active, &controls_for_load);
    });

    let weak_tabs_for_error = Rc::downgrade(tabs);
    let active_for_error = Rc::clone(active_id);
    let controls_for_error = controls.clone();
    web_view.connect_load_failed(move |_, _, _failing_uri, _error| {
        if let Some(tabs) = weak_tabs_for_error.upgrade() {
            if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                // Avoid exposing query strings that may contain session secrets.
                tab.load_failure = Some("No se pudo cargar la página.".to_string());
                tab.tab_page.set_loading(false);
            }
            refresh_active(
                id,
                &Rc::downgrade(&tabs),
                &active_for_error,
                &controls_for_error,
            );
        }
        false
    });

    let weak_tabs_for_process = Rc::downgrade(tabs);
    let active_for_process = Rc::clone(active_id);
    let controls_for_process = controls.clone();
    web_view.connect_web_process_terminated(move |_, _reason| {
        if let Some(tabs) = weak_tabs_for_process.upgrade() {
            if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                // Keep engine-specific termination details out of the UI.
                tab.process_failure = Some("interrumpido".to_string());
                tab.tab_page.set_loading(false);
            }
            refresh_active(
                id,
                &Rc::downgrade(&tabs),
                &active_for_process,
                &controls_for_process,
            );
        }
    });
}

/// Conecta las actualizaciones del título y del favicon de una pestaña.
pub(crate) fn attach_title_and_favicon_events(
    web_view: &webkit6::WebView,
    id: u32,
    is_private: bool,
    tab_page: &adw::TabPage,
    tabs: &Tabs,
    active_id: &Rc<Cell<u32>>,
    controls: &Controls,
    refresh_strip: Rc<dyn Fn()>,
) {
    let tab_page_ref = tab_page.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let active_for_title = Rc::clone(active_id);
    let controls_for_title = controls.clone();
    let refresh_for_title = Rc::clone(&refresh_strip);
    web_view.connect_title_notify(move |view| {
        let value = view
            .title()
            .map(|value| value.to_string())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Nueva pestaña".to_string());
        let display_title = if is_private {
            format!("Incógnito · {value}")
        } else {
            value
        };
        if let Some(tab_page) = tab_page_ref.upgrade() {
            tab_page.set_title(&display_title);
        }
        refresh_for_title();
        refresh_active(id, &weak_tabs, &active_for_title, &controls_for_title);
    });

    web_view.connect_favicon_notify(move |_| {
        refresh_strip();
    });
}

/// Conecta los cambios de captura de cámara, micrófono y pantalla.
pub(crate) fn attach_capture_state_events(
    web_view: &webkit6::WebView,
    refresh_capture: Rc<dyn Fn()>,
) {
    let refresh = Rc::clone(&refresh_capture);
    web_view.connect_notify_local(Some("camera-capture-state"), move |_, _| refresh());
    let refresh = Rc::clone(&refresh_capture);
    web_view.connect_notify_local(Some("microphone-capture-state"), move |_, _| refresh());
    let refresh = Rc::clone(&refresh_capture);
    web_view.connect_notify_local(Some("display-capture-state"), move |_, _| refresh());
    refresh_capture();
}

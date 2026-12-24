use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use gtk::prelude::*;
use webkit6::prelude::*;

const START_HTML: &str = r#"<!doctype html>
<html lang="es">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Nueva pestaña</title>
<style>
:root { color-scheme: light dark; font: 16px sans-serif; }
body { max-width: 46rem; margin: 12vh auto; padding: 0 2rem; }
h1 { font-size: 2rem; font-weight: 600; }
p { line-height: 1.6; opacity: .78; }
code { padding: .15rem .35rem; border-radius: .3rem; background: rgba(127,127,127,.16); }
</style></head>
<body><h1>Caldris</h1>
<p>Esta pestaña tiene su propia vista WebKit. Escribe una dirección HTTP o HTTPS en la barra superior.</p>
<p>Abre otra pestaña y navega en ambas para comprobar que sus estados permanecen separados.</p>
</body></html>"#;

struct TabRecord {
    page: gtk::Box,
    web_view: webkit6::WebView,
    process_failure: Option<String>,
    load_failure: Option<String>,
}

#[derive(Clone)]
struct WeakControls {
    address: gtk::glib::WeakRef<gtk::Entry>,
    status: gtk::glib::WeakRef<gtk::Label>,
    back: gtk::glib::WeakRef<gtk::Button>,
    forward: gtk::glib::WeakRef<gtk::Button>,
    reload: gtk::glib::WeakRef<gtk::Button>,
    stop: gtk::glib::WeakRef<gtk::Button>,
}

impl WeakControls {
    fn new(
        address: &gtk::Entry,
        status: &gtk::Label,
        back: &gtk::Button,
        forward: &gtk::Button,
        reload: &gtk::Button,
        stop: &gtk::Button,
    ) -> Self {
        let address_ref = gtk::glib::WeakRef::new();
        address_ref.set(Some(address));
        let status_ref = gtk::glib::WeakRef::new();
        status_ref.set(Some(status));
        let back_ref = gtk::glib::WeakRef::new();
        back_ref.set(Some(back));
        let forward_ref = gtk::glib::WeakRef::new();
        forward_ref.set(Some(forward));
        let reload_ref = gtk::glib::WeakRef::new();
        reload_ref.set(Some(reload));
        let stop_ref = gtk::glib::WeakRef::new();
        stop_ref.set(Some(stop));
        Self {
            address: address_ref,
            status: status_ref,
            back: back_ref,
            forward: forward_ref,
            reload: reload_ref,
            stop: stop_ref,
        }
    }
}

type Tabs = Rc<RefCell<HashMap<u32, TabRecord>>>;

fn active_view(tabs: &Tabs, active_id: &Cell<u32>) -> Option<webkit6::WebView> {
    tabs.borrow()
        .get(&active_id.get())
        .map(|tab| tab.web_view.clone())
}

fn refresh_active(
    id: u32,
    tabs: &Weak<RefCell<HashMap<u32, TabRecord>>>,
    active_id: &Cell<u32>,
    controls: &WeakControls,
) {
    if active_id.get() != id {
        return;
    }
    let Some(tabs) = tabs.upgrade() else { return };
    let tabs = tabs.borrow();
    let Some(tab) = tabs.get(&id) else { return };

    let (Some(address), Some(status), Some(back), Some(forward), Some(reload), Some(stop)) = (
        controls.address.upgrade(),
        controls.status.upgrade(),
        controls.back.upgrade(),
        controls.forward.upgrade(),
        controls.reload.upgrade(),
        controls.stop.upgrade(),
    ) else {
        return;
    };

    let uri = tab.web_view.uri().map(|value| value.to_string()).unwrap_or_default();
    if address.text().as_str() != uri {
        address.set_text(&uri);
    }
    back.set_sensitive(tab.web_view.can_go_back());
    forward.set_sensitive(tab.web_view.can_go_forward());
    reload.set_sensitive(!tab.web_view.is_loading() && !uri.is_empty());
    stop.set_sensitive(tab.web_view.is_loading());

    let title = tab.web_view.title()
        .map(|value| value.to_string())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "Nueva pestaña".to_string());

    let status_text = if let Some(reason) = &tab.process_failure {
        format!("El proceso web terminó ({reason}). Recarga para intentar recuperar esta pestaña.")
    } else if let Some(error) = &tab.load_failure {
        format!("Error de navegación: {error}")
    } else if tab.web_view.is_loading() {
        "Cargando…".to_string()
    } else {
        title
    };
    status.set_text(&status_text);
}

fn append_tab(
    notebook: &gtk::Notebook,
    tabs: &Tabs,
    session: &webkit6::NetworkSession,
    active_id: &Rc<Cell<u32>>,
    next_id: &Rc<Cell<u32>>,
    controls: &WeakControls,
) {
    let id = next_id.get();
    next_id.set(id.saturating_add(1));

    let web_view = webkit6::WebView::builder()
        .network_session(session)
        .build();

    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.set_hexpand(true);
    page.set_vexpand(true);
    page.append(&web_view);
    page.set_visible(true);

    let tab_label = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let title = gtk::Label::new(Some("Nueva pestaña"));
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_max_width_chars(22);
    let close_button = gtk::Button::with_label("×");
    close_button.set_tooltip_text(Some("Cerrar pestaña"));
    close_button.add_css_class("flat");
    tab_label.append(&title);
    tab_label.append(&close_button);

    tabs.borrow_mut().insert(id, TabRecord {
        page: page.clone(),
        web_view: web_view.clone(),
        process_failure: None,
        load_failure: None,
    });

    notebook.append_page(&page, Some(&tab_label));
    notebook.set_tab_reorderable(&page, true);
    if let Some(index) = notebook.page_num(&page) {
        notebook.set_current_page(Some(index));
    }
    active_id.set(id);

    let weak_tabs = Rc::downgrade(tabs);
    let active_for_load = Rc::clone(active_id);
    let controls_for_load = controls.clone();
    web_view.connect_load_changed(move |view, _| {
        // A user-initiated Back/Forward navigation also counts as recovery
        // from a previously terminated content process.
        if view.is_loading() {
            if let Some(tabs) = weak_tabs.upgrade() {
                if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                    tab.process_failure = None;
                    tab.load_failure = None;
                }
            }
        }
        refresh_active(id, &weak_tabs, &active_for_load, &controls_for_load);
    });

    // Keep WebKit's stock error page, but retain the failure in this tab's
    // state so the shared status label does not immediately lose the reason.
    let weak_tabs = Rc::downgrade(tabs);
    let active_for_error = Rc::clone(active_id);
    let controls_for_error = controls.clone();
    web_view.connect_load_failed(move |_, _, failing_uri, error| {
        if let Some(tabs) = weak_tabs.upgrade() {
            if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                tab.load_failure = Some(format!("{} ({failing_uri})", error.message()));
            }
        }
        refresh_active(id, &weak_tabs, &active_for_error, &controls_for_error);
        false
    });

    let title_for_notify = title.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let active_for_title = Rc::clone(active_id);
    let controls_for_title = controls.clone();
    web_view.connect_title_notify(move |view| {
        let page_title = view.title()
            .map(|value| value.to_string())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Nueva pestaña".to_string());
        if let Some(title) = title_for_notify.upgrade() {
            title.set_text(&page_title);
        }
        refresh_active(id, &weak_tabs, &active_for_title, &controls_for_title);
    });

    let weak_tabs = Rc::downgrade(tabs);
    let active_for_process = Rc::clone(active_id);
    let controls_for_process = controls.clone();
    web_view.connect_web_process_terminated(move |_, reason| {
        if let Some(tabs) = weak_tabs.upgrade() {
            if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                tab.process_failure = Some(format!("{reason:?}"));
            }
        }
        refresh_active(id, &weak_tabs, &active_for_process, &controls_for_process);
    });

    let weak_notebook = notebook.downgrade();
    let weak_page = page.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let session_for_close = session.clone();
    let active_for_close = Rc::clone(active_id);
    let next_for_close = Rc::clone(next_id);
    let controls_for_close = controls.clone();
    close_button.connect_clicked(move |_| {
        let (Some(notebook), Some(page), Some(tabs)) =
            (weak_notebook.upgrade(), weak_page.upgrade(), weak_tabs.upgrade())
        else { return };

        let removed_id = {
            let tabs_ref = tabs.borrow();
            tabs_ref.iter().find_map(|(tab_id, record)| {
                (record.page == page).then_some(*tab_id)
            })
        };

        if let Some(index) = notebook.page_num(&page) {
            notebook.remove_page(Some(index));
        }
        if let Some(removed_id) = removed_id {
            tabs.borrow_mut().remove(&removed_id);
        }

        if notebook.n_pages() == 0 {
            append_tab(
                &notebook,
                &tabs,
                &session_for_close,
                &active_for_close,
                &next_for_close,
                &controls_for_close,
            );
        } else if let Some(index) = notebook.current_page() {
            if let Some(page) = notebook.nth_page(Some(index)) {
                let selected_id = {
                    let tabs_ref = tabs.borrow();
                    tabs_ref.iter().find_map(|(tab_id, record)| {
                        (record.page == page).then_some(*tab_id)
                    })
                };
                if let Some(selected_id) = selected_id {
                    active_for_close.set(selected_id);
                    refresh_active(
                        selected_id,
                        &Rc::downgrade(&tabs),
                        &active_for_close,
                        &controls_for_close,
                    );
                }
            }
        }
    });

    web_view.load_html(START_HTML, Some("about:blank"));
    refresh_active(id, &Rc::downgrade(tabs), active_id, controls);
}

fn main() {
    let app = gtk::Application::builder()
        .application_id("dev.caldris.WebKitTabsSpike")
        .build();

    app.connect_activate(|app| {
        // One persistent profile session, shared by every ordinary tab in this experiment.
        // Passing None lets WebKit choose its default persistent data/cache locations.
        let session = webkit6::NetworkSession::new(None, None);
        let tabs: Tabs = Rc::new(RefCell::new(HashMap::new()));
        let active_id = Rc::new(Cell::new(0_u32));
        let next_id = Rc::new(Cell::new(1_u32));

        let back = gtk::Button::with_label("Atrás");
        let forward = gtk::Button::with_label("Adelante");
        let reload = gtk::Button::with_label("Recargar");
        let stop = gtk::Button::with_label("Detener");
        let new_tab = gtk::Button::with_label("Nueva pestaña");
        let address = gtk::Entry::new();
        address.set_hexpand(true);
        address.set_placeholder_text(Some("https://ejemplo.com"));
        let status = gtk::Label::new(Some("Preparado"));
        status.set_xalign(0.0);
        let controls = WeakControls::new(&address, &status, &back, &forward, &reload, &stop);

        let notebook = gtk::Notebook::new();
        notebook.set_scrollable(true);
        notebook.set_show_border(false);
        notebook.set_tab_pos(gtk::PositionType::Top);

        {
            let weak_tabs = Rc::downgrade(&tabs);
            let active = Rc::clone(&active_id);
            let controls = controls.clone();
            notebook.connect_switch_page(move |_notebook, page, _| {
                let Some(tabs) = weak_tabs.upgrade() else { return };
                let selected_id = {
                    let tabs_ref = tabs.borrow();
                    tabs_ref.iter().find_map(|(id, record)| {
                        (record.page == *page).then_some(*id)
                    })
                };
                if let Some(id) = selected_id {
                    active.set(id);
                    refresh_active(id, &Rc::downgrade(&tabs), &active, &controls);
                }
            });
        }

        {
            let notebook = notebook.clone();
            let tabs = Rc::clone(&tabs);
            let session = session.clone();
            let active = Rc::clone(&active_id);
            let next = Rc::clone(&next_id);
            let controls = controls.clone();
            new_tab.connect_clicked(move |_| {
                append_tab(&notebook, &tabs, &session, &active, &next, &controls)
            });
        }

        for (button, action) in [
            (back.clone(), 0_u8),
            (forward.clone(), 1_u8),
            (reload.clone(), 2_u8),
            (stop.clone(), 3_u8),
        ] {
            let weak_tabs = Rc::downgrade(&tabs);
            let active = Rc::clone(&active_id);
            button.connect_clicked(move |_| {
                let Some(tabs) = weak_tabs.upgrade() else { return };
                let Some(view) = active_view(&tabs, &active) else { return };
                match action {
                    0 if view.can_go_back() => view.go_back(),
                    1 if view.can_go_forward() => view.go_forward(),
                    2 => {
                        if let Some(tab) = tabs.borrow_mut().get_mut(&active.get()) {
                            tab.process_failure = None;
                            tab.load_failure = None;
                        }
                        view.reload();
                    }
                    3 => view.stop_loading(),
                    _ => {}
                }
            });
        }

        {
            let weak_tabs = Rc::downgrade(&tabs);
            let active = Rc::clone(&active_id);
            let status = status.downgrade();
            address.connect_activate(move |entry| {
                let raw = entry.text().trim().to_string();
                if raw.is_empty() {
                    return;
                }
                let uri = if raw.starts_with("http://") || raw.starts_with("https://") {
                    raw
                } else if raw.contains(' ') || raw.contains(':') {
                    if let Some(status) = status.upgrade() {
                        status.set_text("Solo se admiten direcciones HTTP o HTTPS en este experimento.");
                    }
                    return;
                } else {
                    format!("https://{raw}")
                };
                let Some(tabs) = weak_tabs.upgrade() else { return };
                if let Some(view) = active_view(&tabs, &active) {
                    if let Some(tab) = tabs.borrow_mut().get_mut(&active.get()) {
                        tab.process_failure = None;
                        tab.load_failure = None;
                    }
                    view.load_uri(&uri);
                }
            });
        }

        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        toolbar.set_margin_top(8);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(8);
        toolbar.set_margin_end(8);
        toolbar.append(&back);
        toolbar.append(&forward);
        toolbar.append(&reload);
        toolbar.append(&stop);
        toolbar.append(&address);
        toolbar.append(&new_tab);

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&notebook);
        root.append(&status);

        append_tab(&notebook, &tabs, &session, &active_id, &next_id, &controls);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Caldris — experimento de pestañas WebKit")
            .default_width(1100)
            .default_height(720)
            .child(&root)
            .build();
        window.present();
    });

    app.run();
}

use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use gtk::prelude::*;
use webkit6::prelude::*;

const START_HTML: &str = r#"<!doctype html>
<html lang="es">
<head><meta charset="utf-8"><title>Prueba de ventanas nuevas</title></head>
<body style="font:16px sans-serif;max-width:48rem;margin:12vh auto;padding:0 2rem">
<h1>Caldris — prueba de ventanas nuevas</h1>
<p>Los siguientes enlaces solicitan una nueva ventana/pestaña. Solo al pulsarlos se realiza una conexión externa.</p>
<p><a href="https://example.org/" target="_blank" rel="noopener">Abrir example.org con target=_blank</a></p>
<p><button onclick="window.open('https://example.org/', '_blank')">Abrir con window.open()</button></p>
</body></html>"#;

struct TabRecord {
    page: gtk::Box,
    web_view: webkit6::WebView,
}

type Tabs = Rc<RefCell<HashMap<u32, TabRecord>>>;

fn next_id(next: &Cell<u32>) -> u32 {
    let id = next.get();
    next.set(id.saturating_add(1));
    id
}

fn make_page(view: &webkit6::WebView, initial_title: &str) -> (gtk::Box, gtk::Box, gtk::Label) {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.set_hexpand(true);
    page.set_vexpand(true);
    page.append(view);

    let tab_label = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let title = gtk::Label::new(Some(initial_title));
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_max_width_chars(24);
    tab_label.append(&title);
    (page, tab_label, title)
}

fn install_title_tracking(view: &webkit6::WebView, title: &gtk::Label) {
    let weak_title = title.downgrade();
    view.connect_title_notify(move |view| {
        let value = view.title()
            .map(|title| title.to_string())
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| "Nueva pestaña".to_string());
        if let Some(title) = weak_title.upgrade() {
            title.set_text(&value);
        }
    });
}

fn install_create_handler(
    source: &webkit6::WebView,
    notebook: &gtk::Notebook,
    tabs: &Tabs,
    next: &Rc<Cell<u32>>,
) {
    let weak_notebook = notebook.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let next = Rc::clone(next);

    source.connect_create(move |source_view, _navigation_action| {
        let (Some(notebook), Some(tabs)) = (weak_notebook.upgrade(), weak_tabs.upgrade()) else {
            return None;
        };

        // related_view is construct-only and intentionally inherits the
        // source view's WebKit process/session relationship.
        let popup = webkit6::WebView::builder()
            .related_view(source_view)
            .build();
        let id = next_id(&next);
        let (page, tab_label, title) = make_page(&popup, "Nueva pestaña");
        install_title_tracking(&popup, &title);

        tabs.borrow_mut().insert(id, TabRecord {
            page: page.clone(),
            web_view: popup.clone(),
        });
        notebook.append_page(&page, Some(&tab_label));
        notebook.set_tab_reorderable(&page, true);

        // Keep the page owned by the notebook but hidden until WebKit says
        // the new browsing context is ready to be presented.
        page.set_visible(false);
        let weak_page = page.downgrade();
        let weak_notebook = notebook.downgrade();
        popup.connect_ready_to_show(move |_| {
            let (Some(page), Some(notebook)) =
                (weak_page.upgrade(), weak_notebook.upgrade())
            else {
                return;
            };
            page.set_visible(true);
            if let Some(index) = notebook.page_num(&page) {
                notebook.set_current_page(Some(index));
            }
        });

        install_create_handler(&popup, &notebook, &tabs, &next);
        Some(popup.clone().upcast())
    });
}

fn main() {
    let app = gtk::Application::builder()
        .application_id("dev.caldris.WebKitPopupSpike")
        .build();

    app.connect_activate(|app| {
        let session = webkit6::NetworkSession::new(None, None);
        let tabs: Tabs = Rc::new(RefCell::new(HashMap::new()));
        let next = Rc::new(Cell::new(1_u32));

        let notebook = gtk::Notebook::new();
        notebook.set_scrollable(true);
        notebook.set_show_border(false);

        let new_tab = gtk::Button::with_label("Nueva pestaña");
        {
            let notebook = notebook.clone();
            let tabs = Rc::clone(&tabs);
            let session = session.clone();
            let next = Rc::clone(&next);
            new_tab.connect_clicked(move |_| {
                let view = webkit6::WebView::builder()
                    .network_session(&session)
                    .build();
                let id = next_id(&next);
                let (page, tab_label, title) = make_page(&view, "Nueva pestaña");
                install_title_tracking(&view, &title);
                tabs.borrow_mut().insert(id, TabRecord {
                    page: page.clone(),
                    web_view: view.clone(),
                });
                notebook.append_page(&page, Some(&tab_label));
                notebook.set_tab_reorderable(&page, true);
                if let Some(index) = notebook.page_num(&page) {
                    notebook.set_current_page(Some(index));
                }
                install_create_handler(&view, &notebook, &tabs, &next);
                view.load_html(START_HTML, Some("about:blank"));
            });
        }

        let first = webkit6::WebView::builder()
            .network_session(&session)
            .build();
        let (page, tab_label, title) = make_page(&first, "Inicio");
        install_title_tracking(&first, &title);
        tabs.borrow_mut().insert(0, TabRecord {
            page: page.clone(),
            web_view: first.clone(),
        });
        notebook.append_page(&page, Some(&tab_label));
        install_create_handler(&first, &notebook, &tabs, &next);
        first.load_html(START_HTML, Some("about:blank"));

        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        toolbar.set_margin_top(8);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(8);
        toolbar.set_margin_end(8);
        toolbar.append(&new_tab);

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&notebook);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Caldris — spike de ventanas nuevas")
            .default_width(1000)
            .default_height(700)
            .child(&root)
            .build();
        window.present();
    });

    app.run();
}

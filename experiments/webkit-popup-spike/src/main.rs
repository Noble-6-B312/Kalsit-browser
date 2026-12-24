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
<p><button onclick="const popup = window.open('about:blank', '_blank'); setTimeout(() => popup?.close(), 1500)">Abrir y cerrar una ventana de prueba</button></p>
</body></html>"#;

fn make_page(view: &webkit6::WebView, initial_title: &str) -> (gtk::Box, gtk::Box, gtk::Label, gtk::Button) {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.set_hexpand(true);
    page.set_vexpand(true);
    page.append(view);

    let tab_label = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let title = gtk::Label::new(Some(initial_title));
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_max_width_chars(24);
    let close_button = gtk::Button::with_label("×");
    close_button.set_tooltip_text(Some("Cerrar pestaña"));
    close_button.add_css_class("flat");
    tab_label.append(&title);
    tab_label.append(&close_button);
    (page, tab_label, title, close_button)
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

fn close_page(notebook: &gtk::Notebook, page: &gtk::Box, session: &webkit6::NetworkSession) {
    if let Some(index) = notebook.page_num(page) {
        notebook.remove_page(Some(index));
    }

    // Keep the window usable after the final tab is closed.
    if notebook.n_pages() == 0 {
        append_regular_tab(notebook, session);
    }
}

fn install_close_handlers(
    view: &webkit6::WebView,
    notebook: &gtk::Notebook,
    page: &gtk::Box,
    close_button: &gtk::Button,
    session: &webkit6::NetworkSession,
) {
    let weak_notebook = notebook.downgrade();
    let weak_page = page.downgrade();
    let session_for_button = session.clone();
    close_button.connect_clicked(move |_| {
        if let (Some(notebook), Some(page)) =
            (weak_notebook.upgrade(), weak_page.upgrade())
        {
            close_page(&notebook, &page, &session_for_button);
        }
    });

    // Honor window.close() requests from the page using the same ownership path.
    let weak_notebook = notebook.downgrade();
    let weak_page = page.downgrade();
    let session_for_view = session.clone();
    view.connect_close(move |_| {
        if let (Some(notebook), Some(page)) =
            (weak_notebook.upgrade(), weak_page.upgrade())
        {
            close_page(&notebook, &page, &session_for_view);
        }
    });
}

fn append_regular_tab(notebook: &gtk::Notebook, session: &webkit6::NetworkSession) {
    let view = webkit6::WebView::builder()
        .network_session(session)
        .build();
    let (page, tab_label, title, close_button) = make_page(&view, "Nueva pestaña");
    install_title_tracking(&view, &title);
    notebook.append_page(&page, Some(&tab_label));
    notebook.set_tab_reorderable(&page, true);
    if let Some(index) = notebook.page_num(&page) {
        notebook.set_current_page(Some(index));
    }
    install_close_handlers(&view, notebook, &page, &close_button, session);
    install_create_handler(&view, notebook, session);
    view.load_html(START_HTML, Some("about:blank"));
}

fn install_create_handler(
    source: &webkit6::WebView,
    notebook: &gtk::Notebook,
    session: &webkit6::NetworkSession,
) {
    let weak_notebook = notebook.downgrade();
    let session = session.clone();

    source.connect_create(move |source_view, _navigation_action| {
        let notebook = weak_notebook.upgrade()?;

        // related_view is construct-only. WebKit uses it to preserve the
        // source view's web-process and NetworkSession relationship.
        let popup = webkit6::WebView::builder()
            .related_view(source_view)
            .build();
        let (page, tab_label, title, close_button) = make_page(&popup, "Nueva pestaña");
        install_title_tracking(&popup, &title);

        notebook.append_page(&page, Some(&tab_label));
        notebook.set_tab_reorderable(&page, true);

        install_close_handlers(&popup, &notebook, &page, &close_button, &session);

        // The page remains hidden until WebKit says the new browsing context
        // is ready to be presented to the user.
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

        install_create_handler(&popup, &notebook, &session);
        Some(popup.clone().upcast())
    });
}

fn main() {
    let app = gtk::Application::builder()
        .application_id("dev.caldris.WebKitPopupSpike")
        .build();

    app.connect_activate(|app| {
        let session = webkit6::NetworkSession::new(None, None);
        let notebook = gtk::Notebook::new();
        notebook.set_scrollable(true);
        notebook.set_show_border(false);

        let new_tab = gtk::Button::with_label("Nueva pestaña");
        {
            let notebook = notebook.clone();
            let session = session.clone();
            new_tab.connect_clicked(move |_| {
                append_regular_tab(&notebook, &session);
            });
        }

        let first = webkit6::WebView::builder()
            .network_session(&session)
            .build();
        let (page, tab_label, title, close_button) = make_page(&first, "Inicio");
        install_title_tracking(&first, &title);
        notebook.append_page(&page, Some(&tab_label));
        install_close_handlers(&first, &notebook, &page, &close_button, &session);
        install_create_handler(&first, &notebook, &session);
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

use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use gtk::prelude::*;

fn make_page(view: &adw::TabView, number: u32) -> adw::TabPage {
    let page_content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    page_content.set_margin_top(24);
    page_content.set_margin_bottom(24);
    page_content.set_margin_start(24);
    page_content.set_margin_end(24);

    let heading = gtk::Label::new(Some(&format!("Página de prueba {number}")));
    heading.add_css_class("title-2");

    let description = gtk::Label::new(Some(
        "Página GTK nativa. Este prototipo no crea ninguna vista WebKit ni realiza conexiones de red.",
    ));
    description.set_wrap(true);
    description.set_xalign(0.0);

    page_content.append(&heading);
    page_content.append(&description);

    let page = view.append(&page_content);
    page.set_title(&format!("Pestaña {number}"));
    page
}

fn main() {
    let app = gtk::Application::builder()
        .application_id("dev.caldris.TabWidgetSpike")
        .build();

    app.connect_startup(|_| {
        adw::init().expect("No se pudo inicializar Libadwaita");
    });

    app.connect_activate(|app| {
        let view = adw::TabView::new();
        let tab_bar = adw::TabBar::new();
        tab_bar.set_view(Some(&view));

        let title = gtk::Label::new(Some("Pestaña seleccionada: Inicio"));
        title.set_xalign(0.0);

        let new_button = gtk::Button::with_label("Nueva pestaña");
        let close_button = gtk::Button::with_label("Cerrar pestaña");

        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        toolbar.set_margin_top(8);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(8);
        toolbar.set_margin_end(8);
        toolbar.append(&new_button);
        toolbar.append(&close_button);
        toolbar.append(&title);

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&tab_bar);
        root.append(&view);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Caldris — prueba aislada de pestañas")
            .default_width(900)
            .default_height(600)
            .child(&root)
            .build();

        let next_number = Rc::new(Cell::new(1_u32));
        make_page(&view, 1);
        if let Some(page) = view.selected_page() {
            title.set_text(&format!("Pestaña seleccionada: {}", page.title()));
        }

        {
            let view = view.clone();
            let next_number = Rc::clone(&next_number);
            new_button.connect_clicked(move |_| {
                let number = next_number.get() + 1;
                next_number.set(number);
                let page = make_page(&view, number);
                view.set_selected_page(&page);
            });
        }

        {
            let view = view.clone();
            close_button.connect_clicked(move |_| {
                if let Some(page) = view.selected_page() {
                    view.close_page(&page);
                }
            });
        }

        {
            let view = view.clone();
            view.connect_close_page(move |view, page| {
                view.close_page_finish(page, true);
                adw::glib::Propagation::Stop
            });
        }

        {
            let title = title.clone();
            view.connect_selected_page_notify(move |view| {
                let text = view
                    .selected_page()
                    .map(|page| format!("Pestaña seleccionada: {}", page.title()))
                    .unwrap_or_else(|| "Pestaña seleccionada: ninguna".to_string());
                title.set_text(&text);
            });
        }

        // La pestaña de reemplazo se crea únicamente después de que el cierre
        // haya terminado y AdwTabView notifique que el contador llegó a cero.
        {
            let view = view.clone();
            let next_number = Rc::clone(&next_number);
            view.connect_n_pages_notify(move |view| {
                if view.n_pages() == 0 {
                    let number = next_number.get() + 1;
                    next_number.set(number);
                    let page = make_page(view, number);
                    view.set_selected_page(&page);
                }
            });
        }

        window.present();
    });

    app.run();
}

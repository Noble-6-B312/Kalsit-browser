use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;

fn append_tab(notebook: &gtk::Notebook, next_id: &Rc<Cell<u32>>) {
    let id = next_id.get();
    next_id.set(id + 1);

    let page = gtk::Box::new(gtk::Orientation::Vertical, 12);
    page.set_margin_top(24);
    page.set_margin_bottom(24);
    page.set_margin_start(24);
    page.set_margin_end(24);
    page.set_hexpand(true);
    page.set_vexpand(true);

    let heading = gtk::Label::new(Some(&format!("Página de prueba {id}")));
    heading.add_css_class("title-2");
    let description = gtk::Label::new(Some(
        "Página GTK nativa. Este prototipo no crea vistas WebKit ni realiza conexiones de red.",
    ));
    description.set_wrap(true);
    description.set_xalign(0.0);
    page.append(&heading);
    page.append(&description);
    page.set_visible(true);

    let tab_label = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let title = gtk::Label::new(Some(&format!("Pestaña {id}")));
    let close_button = gtk::Button::with_label("×");
    close_button.set_tooltip_text(Some("Cerrar pestaña"));
    close_button.add_css_class("flat");
    tab_label.append(&title);
    tab_label.append(&close_button);

    notebook.append_page(&page, Some(&tab_label));
    notebook.set_tab_reorderable(&page, true);
    notebook.set_current_page(Some(notebook.page_num(&page).unwrap_or(0)));

    let notebook_weak = notebook.downgrade();
    let page_weak = page.downgrade();
    let next_id_for_close = Rc::clone(next_id);
    close_button.connect_clicked(move |_| {
        let (Some(notebook), Some(page)) = (notebook_weak.upgrade(), page_weak.upgrade()) else {
            return;
        };

        if let Some(index) = notebook.page_num(&page) {
            notebook.remove_page(Some(index));
        }

        // GtkNotebook does not create a replacement page automatically.
        // Recreate the native start tab only after remove_page has completed.
        if notebook.n_pages() == 0 {
            append_tab(&notebook, &next_id_for_close);
        }
    });
}

fn close_current_tab(notebook: &gtk::Notebook, next_id: &Rc<Cell<u32>>) {
    let Some(index) = notebook.current_page() else {
        return;
    };
    let Some(page) = notebook.nth_page(Some(index)) else {
        return;
    };

    if let Some(page_index) = notebook.page_num(&page) {
        notebook.remove_page(Some(page_index));
    }

    if notebook.n_pages() == 0 {
        append_tab(notebook, next_id);
    }
}

fn main() {
    let app = gtk::Application::builder()
        .application_id("dev.caldris.GtkTabWidgetSpike")
        .build();

    app.connect_activate(|app| {
        let notebook = gtk::Notebook::new();
        notebook.set_scrollable(true);
        notebook.set_show_border(false);
        notebook.set_tab_pos(gtk::PositionType::Top);

        let next_id = Rc::new(Cell::new(1_u32));
        append_tab(&notebook, &next_id);

        let new_button = gtk::Button::with_label("Nueva pestaña");
        let close_button = gtk::Button::with_label("Cerrar pestaña");
        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        toolbar.set_margin_top(8);
        toolbar.set_margin_bottom(8);
        toolbar.set_margin_start(8);
        toolbar.set_margin_end(8);
        toolbar.append(&new_button);
        toolbar.append(&close_button);

        {
            let notebook = notebook.clone();
            let next_id = Rc::clone(&next_id);
            new_button.connect_clicked(move |_| append_tab(&notebook, &next_id));
        }

        {
            let notebook = notebook.clone();
            let next_id = Rc::clone(&next_id);
            close_button.connect_clicked(move |_| close_current_tab(&notebook, &next_id));
        }

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.append(&toolbar);
        root.append(&notebook);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Caldris — prueba GTK pura de pestañas")
            .default_width(900)
            .default_height(600)
            .child(&root)
            .build();

        window.present();
    });

    app.run();
}

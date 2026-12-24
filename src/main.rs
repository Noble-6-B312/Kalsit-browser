mod navigation;

use webkit6::{gtk, prelude::*};
use webkit6::gtk::prelude::*;

const APP_ID: &str = "dev.rhovian.Browser";
const START_PAGE: &str = "https://example.com";

fn main() -> gtk::glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(|app| {
        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Rhovian")
            .default_width(1100)
            .default_height(760)
            .build();

        let layout = gtk::Box::new(gtk::Orientation::Vertical, 6);
        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 6);

        let back_button = gtk::Button::with_label("←");
        let forward_button = gtk::Button::with_label("→");
        let reload_button = gtk::Button::with_label("↻");
        let address_bar = gtk::Entry::new();
        address_bar.set_placeholder_text(Some("Enter a website address"));
        address_bar.set_hexpand(true);

        toolbar.append(&back_button);
        toolbar.append(&forward_button);
        toolbar.append(&reload_button);
        toolbar.append(&address_bar);

        let web_view = webkit6::WebView::new();
        web_view.set_vexpand(true);

        let back_view = web_view.clone();
        back_button.connect_clicked(move |_| {
            if back_view.can_go_back() {
                back_view.go_back();
            }
        });

        let forward_view = web_view.clone();
        forward_button.connect_clicked(move |_| {
            if forward_view.can_go_forward() {
                forward_view.go_forward();
            }
        });

        let reload_view = web_view.clone();
        reload_button.connect_clicked(move |_| {
            reload_view.reload();
        });

        let address_view = web_view.clone();
        address_bar.connect_activate(move |entry| {
            match navigation::normalize_address(entry.text().as_str()) {
                Ok(uri) => {
                    entry.remove_css_class("error");
                    entry.set_tooltip_text(None);
                    address_view.load_uri(uri.as_str());
                }
                Err(error) => {
                    entry.add_css_class("error");
                    entry.set_tooltip_text(Some(&error.to_string()));
                }
            }
        });

        let address_entry = address_bar.clone();
        let back_control = back_button.clone();
        let forward_control = forward_button.clone();
        web_view.connect_load_changed(move |view, _| {
            if let Some(uri) = view.uri() {
                address_entry.set_text(uri.as_str());
            }

            back_control.set_sensitive(view.can_go_back());
            forward_control.set_sensitive(view.can_go_forward());
        });

        layout.append(&toolbar);
        layout.append(&web_view);
        window.set_child(Some(&layout));

        web_view.load_uri(START_PAGE);
        window.present();
    });

    app.run()
}

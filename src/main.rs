mod navigation;

use std::cell::Cell;
use std::rc::Rc;

use webkit6::{gtk, prelude::*};
use webkit6::gtk::prelude::*;
use webkit6::LoadEvent;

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
        let stop_button = gtk::Button::with_label("×");
        stop_button.set_sensitive(false);
        let address_bar = gtk::Entry::new();
        address_bar.set_placeholder_text(Some("Enter a website address"));
        address_bar.set_hexpand(true);

        toolbar.append(&back_button);
        toolbar.append(&forward_button);
        toolbar.append(&reload_button);
        toolbar.append(&stop_button);
        toolbar.append(&address_bar);

        let web_view = webkit6::WebView::new();
        web_view.set_vexpand(true);

        let status_label = gtk::Label::new(Some("Ready"));
        status_label.set_xalign(0.0);
        status_label.set_margin_start(8);
        status_label.set_margin_end(8);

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

        let stop_view = web_view.clone();
        let cancelled_by_user = Rc::new(Cell::new(false));
        let cancelled_for_button = cancelled_by_user.clone();
        stop_button.connect_clicked(move |_| {
            if stop_view.is_loading() {
                cancelled_for_button.set(true);
                stop_view.stop_loading();
            }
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
        let stop_control = stop_button.clone();
        let load_status = status_label.clone();
        let load_failed = Rc::new(Cell::new(false));
        let failed_for_signal = load_failed.clone();
        let cancelled_for_signal = cancelled_by_user.clone();

        web_view.connect_load_failed(move |_, _, failing_uri, error| {
            failed_for_signal.set(true);
            if cancelled_for_signal.replace(false) {
                load_status.set_text("Loading stopped");
            } else {
                load_status.set_text(&format!("Could not load {failing_uri}: {error}"));
            }
            false
        });

        web_view.connect_load_changed(move |view, event| {
            match event {
                LoadEvent::Started => {
                    load_failed.set(false);
                    stop_control.set_sensitive(true);
                    status_label.set_text("Loading…");
                }
                LoadEvent::Redirected => {
                    status_label.set_text("Redirected…");
                }
                LoadEvent::Committed => {
                    status_label.set_text("Receiving page…");
                }
                LoadEvent::Finished => {
                    stop_control.set_sensitive(false);
                    if !load_failed.get() {
                        status_label.set_text("Ready");
                    }
                }
                _ => {}
            }

            if matches!(event, LoadEvent::Redirected | LoadEvent::Committed | LoadEvent::Finished) {
                if let Some(uri) = view.uri() {
                    address_entry.set_text(uri.as_str());
                    address_entry.remove_css_class("error");
                    address_entry.set_tooltip_text(None);
                }
            }

            back_control.set_sensitive(view.can_go_back());
            forward_control.set_sensitive(view.can_go_forward());
            stop_control.set_sensitive(view.is_loading());
        });

        layout.append(&toolbar);
        layout.append(&web_view);
        layout.append(&status_label);
        window.set_child(Some(&layout));

        web_view.load_uri(START_PAGE);
        window.present();
    });

    app.run()
}

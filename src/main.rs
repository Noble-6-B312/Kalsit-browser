mod history;
mod navigation;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use history::VisitHistory;
use navigation::NavigationTarget;

use webkit6::{gtk, prelude::*};
use webkit6::gtk::prelude::*;
use webkit6::LoadEvent;

const APP_ID: &str = "dev.rhovian.Browser";
const START_PAGE: &str = "https://example.com";

fn refresh_history_list(
    container: &gtk::Box,
    history: &Rc<RefCell<VisitHistory>>,
    web_view: &webkit6::WebView,
) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }

    let entries = history.borrow().entries().to_vec();
    let clear_button = gtk::Button::with_label("Clear recent");
    clear_button.set_sensitive(!entries.is_empty());
    let history_to_clear = history.clone();
    let list_to_refresh = container.clone();
    let view_to_refresh = web_view.clone();
    clear_button.connect_clicked(move |_| {
        history_to_clear.borrow_mut().clear();
        refresh_history_list(&list_to_refresh, &history_to_clear, &view_to_refresh);
    });
    container.append(&clear_button);
    if entries.is_empty() {
        container.append(&gtk::Label::new(Some("No recent pages")));
        return;
    }

    for uri in entries {
        let item = gtk::Button::with_label(&uri);
        item.set_halign(gtk::Align::Fill);
        item.set_hexpand(true);
        let target_view = web_view.clone();
        item.connect_clicked(move |_| target_view.load_uri(&uri));
        container.append(&item);
    }
}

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
        let history_button = gtk::MenuButton::new();
        history_button.set_label("Recent");
        let history_popover = gtk::Popover::new();
        let history_list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        history_list.set_margin_top(8);
        history_list.set_margin_bottom(8);
        history_list.set_margin_start(8);
        history_list.set_margin_end(8);
        history_popover.set_child(Some(&history_list));
        history_button.set_popover(Some(&history_popover));
        let address_bar = gtk::Entry::new();
        address_bar.set_placeholder_text(Some("Search or enter a website address"));
        address_bar.set_hexpand(true);

        toolbar.append(&back_button);
        toolbar.append(&forward_button);
        toolbar.append(&reload_button);
        toolbar.append(&stop_button);
        toolbar.append(&history_button);
        toolbar.append(&address_bar);

        let web_view = webkit6::WebView::new();
        web_view.set_vexpand(true);
        let visit_history = Rc::new(RefCell::new(VisitHistory::new(30)));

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
            match navigation::resolve_input(entry.text().as_str()) {
                Ok(NavigationTarget::Url(uri)) | Ok(NavigationTarget::Search(uri)) => {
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
        let history_for_signal = visit_history.clone();
        let history_list_for_signal = history_list.clone();
        let web_view_for_history = web_view.clone();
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
                    if let Some(uri) = view.uri() {
                        history_for_signal.borrow_mut().record(uri.as_str());
                        refresh_history_list(
                            &history_list_for_signal,
                            &history_for_signal,
                            &web_view_for_history,
                        );
                    }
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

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

fn refresh_history_list(
    container: &gtk::Box,
    history: &Rc<RefCell<VisitHistory>>,
    web_view: &webkit6::WebView,
    content_stack: &gtk::Stack,
) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }

    let entries = history.borrow().entries().to_vec();
    let clear_button = gtk::Button::with_label("Borrar historial");
    clear_button.set_sensitive(!entries.is_empty());
    let history_to_clear = history.clone();
    // The clear button is owned by the list container. Keep weak widget
    // references here so the button's callback cannot retain its own parent.
    let list_to_refresh = container.downgrade();
    let view_to_refresh = web_view.downgrade();
    let stack_to_refresh = content_stack.downgrade();
    clear_button.connect_clicked(move |_| {
        let (Some(list), Some(view), Some(stack)) = (
            list_to_refresh.upgrade(),
            view_to_refresh.upgrade(),
            stack_to_refresh.upgrade(),
        ) else {
            return;
        };

        history_to_clear.borrow_mut().clear();
        refresh_history_list(&list, &history_to_clear, &view, &stack);
    });
    container.append(&clear_button);

    if entries.is_empty() {
        container.append(&gtk::Label::new(Some("No hay páginas recientes")));
        return;
    }

    for uri in entries {
        let item = gtk::Button::with_label(&uri);
        item.set_halign(gtk::Align::Fill);
        item.set_hexpand(true);
        let target_view = web_view.clone();
        let target_stack = content_stack.clone();
        item.connect_clicked(move |_| {
            target_stack.set_visible_child_name("web");
            target_view.load_uri(&uri);
        });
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

        let home_button = gtk::Button::with_label("⌂");
        home_button.set_tooltip_text(Some("Inicio"));
        let back_button = gtk::Button::with_label("←");
        back_button.set_tooltip_text(Some("Atrás"));
        back_button.set_sensitive(false);
        let forward_button = gtk::Button::with_label("→");
        forward_button.set_tooltip_text(Some("Adelante"));
        forward_button.set_sensitive(false);
        let reload_button = gtk::Button::with_label("↻");
        reload_button.set_tooltip_text(Some("Recargar"));
        reload_button.set_sensitive(false);
        let stop_button = gtk::Button::with_label("×");
        stop_button.set_tooltip_text(Some("Detener"));
        stop_button.set_sensitive(false);
        let history_button = gtk::MenuButton::new();
        history_button.set_label("Historial");
        let history_popover = gtk::Popover::new();
        let history_list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        history_list.set_margin_top(8);
        history_list.set_margin_bottom(8);
        history_list.set_margin_start(8);
        history_list.set_margin_end(8);
        history_popover.set_child(Some(&history_list));
        history_button.set_popover(Some(&history_popover));
        let address_bar = gtk::Entry::new();
        address_bar.set_placeholder_text(Some("Buscar o escribir una dirección"));
        address_bar.set_hexpand(true);

        toolbar.append(&home_button);
        toolbar.append(&back_button);
        toolbar.append(&forward_button);
        toolbar.append(&reload_button);
        toolbar.append(&stop_button);
        toolbar.append(&history_button);
        toolbar.append(&address_bar);

        // Ordinary tabs will share this profile-level session when tab support is integrated.
        let network_session = Rc::new(webkit6::NetworkSession::new(None, None));
        let web_view = webkit6::WebView::builder()
            .network_session(&network_session)
            .build();
        let visit_history = Rc::new(RefCell::new(VisitHistory::new(30)));

        let start_page = gtk::Box::new(gtk::Orientation::Vertical, 12);
        start_page.set_halign(gtk::Align::Center);
        start_page.set_valign(gtk::Align::Center);
        start_page.set_hexpand(true);
        start_page.set_vexpand(true);
        let start_title = gtk::Label::new(Some("Rhovian"));
        start_title.add_css_class("title-1");
        let start_message = gtk::Label::new(Some(
            "Tu espacio para explorar la web.\nBusca o escribe una dirección en la barra superior.",
        ));
        start_message.set_justify(gtk::Justification::Center);
        start_page.append(&start_title);
        start_page.append(&start_message);

        let content_stack = gtk::Stack::new();
        content_stack.set_vexpand(true);
        content_stack.add_named(&start_page, Some("start"));
        content_stack.add_named(&web_view, Some("web"));
        content_stack.set_visible_child_name("start");

        let status_label = gtk::Label::new(Some("Página de inicio"));
        status_label.set_xalign(0.0);
        status_label.set_margin_start(8);
        status_label.set_margin_end(8);

        let cancelled_by_user = Rc::new(Cell::new(false));
        let cancelled_for_home = cancelled_by_user.clone();
        let home_stack = content_stack.clone();
        let home_address = address_bar.clone();
        let home_status = status_label.clone();
        let home_view = web_view.clone();
        let back_button_for_home = back_button.clone();
        let forward_button_for_home = forward_button.clone();
        let reload_button_for_home = reload_button.clone();
        home_button.connect_clicked(move |_| {
            if home_view.is_loading() {
                cancelled_for_home.set(true);
                home_view.stop_loading();
            }
            home_stack.set_visible_child_name("start");
            home_address.set_text("");
            home_address.grab_focus();
            home_status.set_text("Página de inicio");
            back_button_for_home.set_sensitive(false);
            forward_button_for_home.set_sensitive(false);
            reload_button_for_home.set_sensitive(false);
        });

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
            if !reload_view.uri().is_none() {
                reload_view.reload();
            }
        });

        let stop_view = web_view.clone();
        let cancelled_for_button = cancelled_by_user.clone();
        stop_button.connect_clicked(move |_| {
            if stop_view.is_loading() {
                cancelled_for_button.set(true);
                stop_view.stop_loading();
            }
        });

        let address_view = web_view.clone();
        let navigation_stack = content_stack.clone();
        address_bar.connect_activate(move |entry| {
            match navigation::resolve_input(entry.text().as_str()) {
                Ok(NavigationTarget::Url(uri)) | Ok(NavigationTarget::Search(uri)) => {
                    entry.remove_css_class("error");
                    entry.set_tooltip_text(None);
                    navigation_stack.set_visible_child_name("web");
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
        let reload_control = reload_button.clone();
        let stop_control = stop_button.clone();
        let history_for_signal = visit_history.clone();
        let history_list_for_signal = history_list.clone();
        let web_view_for_history = web_view.clone();
        let stack_for_history = content_stack.clone();
        let load_status = status_label.clone();
        let load_failed = Rc::new(Cell::new(false));
        let failed_for_signal = load_failed.clone();
        let cancelled_for_signal = cancelled_by_user.clone();
        let stack_for_failure = content_stack.clone();
        let stack_for_load = content_stack.clone();
        let session_for_load = network_session.clone();

        web_view.connect_load_failed(move |_, _, failing_uri, error| {
            failed_for_signal.set(true);
            let was_cancelled = cancelled_for_signal.replace(false);
            if stack_for_failure.visible_child_name().as_deref() == Some("web") {
                if was_cancelled {
                    load_status.set_text("Carga detenida");
                } else {
                    load_status.set_text(&format!("No se pudo cargar {failing_uri}: {error}"));
                }
            }
            false
        });

        web_view.connect_load_changed(move |view, event| {
            // Keep the profile session owned for the lifetime of this WebView.
            let _session_lifetime = &session_for_load;
            match event {
                LoadEvent::Started => {
                    load_failed.set(false);
                    stack_for_load.set_visible_child_name("web");
                    stop_control.set_sensitive(true);
                    status_label.set_text("Cargando…");
                }
                LoadEvent::Redirected => {
                    if stack_for_load.visible_child_name().as_deref() == Some("web") {
                        status_label.set_text("Redirigiendo…");
                    }
                }
                LoadEvent::Committed => {
                    if stack_for_load.visible_child_name().as_deref() == Some("web") {
                        status_label.set_text("Recibiendo página…");
                        if let Some(uri) = view.uri() {
                            history_for_signal.borrow_mut().record(uri.as_str());
                            refresh_history_list(
                                &history_list_for_signal,
                                &history_for_signal,
                                &web_view_for_history,
                                &stack_for_history,
                            );
                        }
                    }
                }
                LoadEvent::Finished => {
                    stop_control.set_sensitive(false);
                    if stack_for_load.visible_child_name().as_deref() == Some("web")
                        && !load_failed.get()
                    {
                        status_label.set_text("Listo");
                    }
                }
                _ => {}
            }

            if stack_for_load.visible_child_name().as_deref() == Some("web")
                && matches!(event, LoadEvent::Redirected | LoadEvent::Committed | LoadEvent::Finished)
            {
                if let Some(uri) = view.uri() {
                    address_entry.set_text(uri.as_str());
                    address_entry.remove_css_class("error");
                    address_entry.set_tooltip_text(None);
                }
            }

            let showing_web = stack_for_load.visible_child_name().as_deref() == Some("web");
            back_control.set_sensitive(showing_web && view.can_go_back());
            forward_control.set_sensitive(showing_web && view.can_go_forward());
            reload_control.set_sensitive(showing_web && view.uri().is_some());
            stop_control.set_sensitive(showing_web && view.is_loading());
        });

        layout.append(&toolbar);
        layout.append(&content_stack);
        layout.append(&status_label);
        window.set_child(Some(&layout));
        window.present();
    });

    app.run()
}

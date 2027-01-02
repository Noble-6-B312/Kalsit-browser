//! Ventana de configuración y gestión de preferencias de Kalsit.

use std::{cell::RefCell, rc::Rc};

use rhovian_browser::{
    permission_store::PermissionManager,
    permissions::{Capability, Decision, OriginKey, PermissionKey},
};

use crate::{
    apply_color_scheme, apply_start_background_to_tabs, background_id, background_index,
    choose_alert, forget_custom_background_texture, navigation, refresh_search_provider_buttons,
    settings, show_alert,
};
use crate::ui::{gtk, tabs::Tabs};
use gtk::prelude::*;

fn permission_capability_label(capability: Capability) -> &'static str {
    match capability {
        Capability::Camera => "Cámara",
        Capability::Microphone => "Micrófono",
        Capability::Geolocation => "Ubicación",
        Capability::Notifications => "Notificaciones",
        Capability::Clipboard => "Lectura del portapapeles",
        Capability::PointerLock => "Bloqueo del puntero",
        Capability::Fullscreen => "Pantalla completa",
    }
}

fn refresh_permission_settings_rows(
    list: &gtk::Box,
    manager: &Rc<RefCell<PermissionManager>>,
    parent: &gtk::glib::WeakRef<gtk::Window>,
) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }

    let entries = manager.borrow().document().entries.clone();
    if entries.is_empty() {
        let empty = gtk::Label::new(Some(
            "No hay permisos permanentes guardados. Los sitios deberán volver a solicitar acceso cuando corresponda.",
        ));
        empty.set_xalign(0.0);
        empty.set_wrap(true);
        empty.add_css_class("dim-label");
        list.append(&empty);
        return;
    }

    for entry in entries {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.set_margin_top(5);
        row.set_margin_bottom(5);

        let details = gtk::Box::new(gtk::Orientation::Vertical, 3);
        details.set_hexpand(true);
        let origin = gtk::Label::new(Some(&entry.origin));
        origin.set_xalign(0.0);
        origin.set_selectable(true);
        origin.set_wrap(true);
        let decision = match entry.decision {
            Decision::Allow => "Permitido",
            Decision::Deny => "Bloqueado",
            Decision::Ask => "Preguntar",
        };
        let description = gtk::Label::new(Some(&format!(
            "{} · {}",
            permission_capability_label(entry.capability),
            decision,
        )));
        description.set_xalign(0.0);
        description.add_css_class("dim-label");
        details.append(&origin);
        details.append(&description);

        let revoke = gtk::Button::new();
        revoke.set_child(Some(&gtk::Image::from_icon_name("edit-delete-symbolic")));
        revoke.set_tooltip_text(Some("Revocar decisión guardada"));
        revoke.add_css_class("flat");

        let manager_for_revoke = Rc::clone(manager);
        let list_for_revoke = list.downgrade();
        let parent_for_revoke = parent.clone();
        let key = PermissionKey {
            origin: OriginKey::from_url(&entry.origin)
                .expect("El almacén valida los orígenes antes de exponerlos"),
            capability: entry.capability,
        };
        revoke.connect_clicked(move |_| {
            let result = manager_for_revoke
                .borrow_mut()
                .set_persistent(key.clone(), Decision::Ask);
            if let Err(error) = result {
                if let Some(parent) = parent_for_revoke.upgrade() {
                    show_alert(Some(&parent), "No se pudo revocar el permiso", &error);
                }
                return;
            }
            if let Some(list) = list_for_revoke.upgrade() {
                refresh_permission_settings_rows(&list, &manager_for_revoke, &parent_for_revoke);
            }
        });

        row.append(&details);
        row.append(&revoke);
        list.append(&row);
        list.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    }
}

pub(crate) fn open_settings_window(
    parent: &gtk::Window,
    settings: Rc<RefCell<settings::BrowserSettings>>,
    tabs: Tabs,
    permission_manager: Rc<RefCell<PermissionManager>>,
    clear_data_action: gtk::Button,
    display: gtk::gdk::Display,
    light_style: gtk::CssProvider,
) {
    let window = gtk::Window::new();
    window.set_title(Some("Configuración de Kalsit"));
    window.set_transient_for(Some(parent));
    window.set_modal(true);
    window.set_default_width(540);
    window.set_default_height(650);
    window.set_resizable(true);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 16);
    content.set_margin_top(20);
    content.set_margin_bottom(20);
    content.set_margin_start(20);
    content.set_margin_end(20);

    let general_heading = gtk::Label::new(Some("General"));
    general_heading.add_css_class("title-2");
    general_heading.set_xalign(0.0);
    content.append(&general_heading);

    let provider_label = gtk::Label::new(Some("Buscador predeterminado"));
    provider_label.set_xalign(0.0);
    content.append(&provider_label);
    let mut providers = navigation::SearchProvider::built_in_providers();
    let current_provider = settings.borrow().search_provider.clone();
    if !providers
        .iter()
        .any(|provider| provider.id == current_provider.id)
    {
        providers.push(current_provider.clone());
    }
    let provider_names: Vec<&str> = providers
        .iter()
        .map(|provider| provider.name.as_str())
        .collect();
    let provider_picker = gtk::DropDown::from_strings(&provider_names);
    let selected_provider = providers
        .iter()
        .position(|provider| provider.id == current_provider.id)
        .unwrap_or(0);
    provider_picker.set_selected(selected_provider as u32);
    provider_picker.set_hexpand(true);
    content.append(&provider_picker);

    let theme_label = gtk::Label::new(Some("Apariencia"));
    theme_label.set_xalign(0.0);
    content.append(&theme_label);
    let theme_picker = gtk::DropDown::from_strings(&["Automático (sistema)", "Claro", "Oscuro"]);
    let current_theme_index = match settings.borrow().color_scheme {
        settings::ColorScheme::System => 0,
        settings::ColorScheme::Light => 1,
        settings::ColorScheme::Dark => 2,
    };
    theme_picker.set_selected(current_theme_index);
    theme_picker.set_hexpand(true);
    content.append(&theme_picker);

    let background_label = gtk::Label::new(Some("Fondo de la página de inicio"));
    background_label.set_xalign(0.0);
    content.append(&background_label);
    let background_picker = gtk::DropDown::from_strings(&[
        "Castillo lunar",
        "Aurora",
        "Atardecer",
        "Bosque",
        "Océano",
        "Noche",
    ]);
    background_picker.set_selected(background_index(
        settings.borrow().start_background.as_str(),
    ));
    background_picker.set_hexpand(true);
    content.append(&background_picker);

    let custom_background_heading = gtk::Label::new(Some("Fondos personalizados"));
    custom_background_heading.set_xalign(0.0);
    custom_background_heading.add_css_class("heading");
    content.append(&custom_background_heading);
    let custom_background_items = Rc::new(RefCell::new(
        rhovian_browser::start_backgrounds::list().unwrap_or_default(),
    ));
    let custom_background_labels: Vec<String> = custom_background_items
        .borrow()
        .iter()
        .enumerate()
        .map(|(index, _)| format!("Fondo personalizado {}", index + 1))
        .collect();
    let custom_background_label_refs: Vec<&str> = custom_background_labels
        .iter()
        .map(String::as_str)
        .collect();
    let custom_background_model = gtk::StringList::new(&custom_background_label_refs);
    let custom_background_picker =
        gtk::DropDown::new(Some(custom_background_model), None::<gtk::Expression>);
    custom_background_picker.set_hexpand(true);
    custom_background_picker.set_sensitive(!custom_background_items.borrow().is_empty());
    if let Some(index) = custom_background_items
        .borrow()
        .iter()
        .position(|item| item.id == settings.borrow().start_background)
    {
        custom_background_picker.set_selected(index as u32);
    }
    content.append(&custom_background_picker);

    let custom_background_actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let add_custom_background = gtk::Button::with_label("Añadir imagen…");
    let remove_custom_background = gtk::Button::with_label("Eliminar seleccionado");
    remove_custom_background.set_sensitive(!custom_background_items.borrow().is_empty());
    custom_background_actions.append(&add_custom_background);
    custom_background_actions.append(&remove_custom_background);
    content.append(&custom_background_actions);

    content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let privacy_heading = gtk::Label::new(Some("Privacidad y seguridad"));
    privacy_heading.add_css_class("title-2");
    privacy_heading.set_xalign(0.0);
    content.append(&privacy_heading);

    let tracking_title = gtk::Label::new(Some("Protección contra el rastreo"));
    tracking_title.set_xalign(0.0);
    tracking_title.add_css_class("heading");
    content.append(&tracking_title);
    let tracking_status = gtk::Label::new(Some("Activada · sesiones normales y privadas"));
    tracking_status.set_xalign(0.0);
    tracking_status.add_css_class("dim-label");
    content.append(&tracking_status);

    let credentials_title = gtk::Label::new(Some("Almacenamiento de credenciales HTTP"));
    credentials_title.set_xalign(0.0);
    credentials_title.add_css_class("heading");
    content.append(&credentials_title);
    let credentials_status = gtk::Label::new(Some(
        "Desactivado · Kalsit no solicita a WebKit guardar estas credenciales",
    ));
    credentials_status.set_xalign(0.0);
    credentials_status.set_wrap(true);
    credentials_status.add_css_class("dim-label");
    content.append(&credentials_status);

    let permissions_title = gtk::Label::new(Some("Permisos guardados por sitio"));
    permissions_title.set_xalign(0.0);
    permissions_title.add_css_class("heading");
    content.append(&permissions_title);
    let permissions_description = gtk::Label::new(Some(
        "Aquí puedes revisar las decisiones permanentes de cámara, micrófono, ubicación y otros permisos compatibles. Revocar una decisión hará que el sitio vuelva a tener que solicitar acceso.",
    ));
    permissions_description.set_xalign(0.0);
    permissions_description.set_wrap(true);
    permissions_description.add_css_class("dim-label");
    content.append(&permissions_description);

    let clear_data = gtk::Button::with_label("Eliminar datos de navegación…");
    clear_data.set_halign(gtk::Align::Start);
    clear_data.set_tooltip_text(Some(
        "Eliminar cookies, caché, datos de sitios e historial.",
    ));
    let settings_window_for_clear = window.downgrade();
    clear_data.connect_clicked(move |_| {
        if let Some(window) = settings_window_for_clear.upgrade() {
            window.close();
        }
        clear_data_action.emit_clicked();
    });
    content.append(&clear_data);

    let permission_rows = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let parent_weak = window.downgrade();
    refresh_permission_settings_rows(&permission_rows, &permission_manager, &parent_weak);
    content.append(&permission_rows);

    let scroll = gtk::ScrolledWindow::new();
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_child(Some(&content));
    scroll.set_vexpand(true);
    window.set_child(Some(&scroll));

    let settings_for_provider = Rc::clone(&settings);
    let providers_for_picker = providers.clone();
    let parent_for_provider = window.downgrade();
    provider_picker.connect_selected_notify(move |picker| {
        let Some(provider) = providers_for_picker
            .get(picker.selected() as usize)
            .cloned()
        else {
            return;
        };
        let previous = settings_for_provider.borrow().search_provider.clone();
        if previous.id == provider.id {
            return;
        }
        let previous_index = providers_for_picker
            .iter()
            .position(|candidate| candidate.id == previous.id)
            .unwrap_or(selected_provider);
        settings_for_provider.borrow_mut().search_provider = provider.clone();
        let save_result = { settings_for_provider.borrow_mut().save() };
        if let Err(error) = save_result {
            settings_for_provider.borrow_mut().search_provider = previous;
            if let Some(parent) = parent_for_provider.upgrade() {
                show_alert(
                    Some(&parent),
                    "No se pudo guardar la configuración",
                    &error.to_string(),
                );
            }
            picker.set_selected(previous_index as u32);
            return;
        }
        refresh_search_provider_buttons(&provider);
    });

    let settings_for_theme = Rc::clone(&settings);
    let display_for_theme = display.clone();
    let light_style_for_theme = light_style.clone();
    let parent_for_theme = window.downgrade();
    theme_picker.connect_selected_notify(move |picker| {
        let scheme = match picker.selected() {
            0 => settings::ColorScheme::System,
            1 => settings::ColorScheme::Light,
            2 => settings::ColorScheme::Dark,
            _ => return,
        };
        let previous = settings_for_theme.borrow().color_scheme;
        if previous == scheme {
            return;
        }
        settings_for_theme.borrow_mut().color_scheme = scheme;
        let save_result = { settings_for_theme.borrow_mut().save() };
        if let Err(error) = save_result {
            settings_for_theme.borrow_mut().color_scheme = previous;
            if let Some(parent) = parent_for_theme.upgrade() {
                show_alert(Some(&parent), "No se pudo guardar la apariencia", &error);
            }
            picker.set_selected(match previous {
                settings::ColorScheme::System => 0,
                settings::ColorScheme::Light => 1,
                settings::ColorScheme::Dark => 2,
            });
            return;
        }
        apply_color_scheme(&display_for_theme, scheme, &light_style_for_theme);
    });

    let settings_for_background = Rc::clone(&settings);
    let tabs_for_background = Rc::clone(&tabs);
    let parent_for_background = window.downgrade();
    background_picker.connect_selected_notify(move |picker| {
        let Some(background) = background_id(picker.selected()) else {
            return;
        };
        let previous = settings_for_background.borrow().start_background.clone();
        if previous == background {
            return;
        }
        settings_for_background.borrow_mut().start_background = background.to_string();
        let save_result = { settings_for_background.borrow_mut().save() };
        if let Err(error) = save_result {
            settings_for_background.borrow_mut().start_background = previous.clone();
            if let Some(parent) = parent_for_background.upgrade() {
                show_alert(
                    Some(&parent),
                    "No se pudo guardar la configuración",
                    &error.to_string(),
                );
            }
            picker.set_selected(background_index(previous.as_str()));
            return;
        }
        apply_start_background_to_tabs(&tabs_for_background, background);
    });

    let settings_for_custom_picker = Rc::clone(&settings);
    let tabs_for_custom_picker = Rc::clone(&tabs);
    let items_for_custom_picker = Rc::clone(&custom_background_items);
    let parent_for_custom_picker = window.downgrade();
    custom_background_picker.connect_selected_notify(move |picker| {
        let selected = picker.selected() as usize;
        let Some(item) = items_for_custom_picker.borrow().get(selected).cloned() else {
            return;
        };
        let previous = settings_for_custom_picker.borrow().start_background.clone();
        if previous == item.id {
            return;
        }
        settings_for_custom_picker.borrow_mut().start_background = item.id.clone();
        if let Err(error) = settings_for_custom_picker.borrow_mut().save() {
            settings_for_custom_picker.borrow_mut().start_background = previous.clone();
            if let Some(parent) = parent_for_custom_picker.upgrade() {
                show_alert(Some(&parent), "No se pudo guardar el fondo", &error);
            }
            return;
        }
        apply_start_background_to_tabs(&tabs_for_custom_picker, &item.id);
    });

    let settings_for_import = Rc::clone(&settings);
    let tabs_for_import = Rc::clone(&tabs);
    let items_for_import = Rc::clone(&custom_background_items);
    let picker_for_import = custom_background_picker.clone();
    let remove_for_import = remove_custom_background.clone();
    let parent_for_import = window.downgrade();
    add_custom_background.connect_clicked(move |button| {
        let Some(parent) = button
            .root()
            .and_then(|root| root.downcast::<gtk::Window>().ok())
        else {
            return;
        };
        let dialog = gtk::FileDialog::new();
        dialog.set_title("Añadir fondo a Kalsit");
        dialog.set_accept_label(Some("Añadir"));
        dialog.set_modal(true);
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("Imágenes JPEG, PNG y WebP"));
        filter.add_mime_type("image/jpeg");
        filter.add_mime_type("image/png");
        filter.add_mime_type("image/webp");
        let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
        filters.append(&filter);
        dialog.set_filters(Some(&filters));
        let settings_for_response = Rc::clone(&settings_for_import);
        let tabs_for_response = Rc::clone(&tabs_for_import);
        let items_for_response = Rc::clone(&items_for_import);
        let picker_for_response = picker_for_import.clone();
        let remove_for_response = remove_for_import.clone();
        let parent_for_response = parent_for_import.clone();
        dialog.open(
            Some(&parent),
            None::<&gtk::gio::Cancellable>,
            move |result| {
                let file = match result {
                    Ok(file) => file,
                    Err(error) if error.matches(gtk::gio::IOErrorEnum::Cancelled) => return,
                    Err(error) => {
                        if let Some(parent) = parent_for_response.upgrade() {
                            show_alert(
                                Some(&parent),
                                "No se pudo abrir el selector de imágenes",
                                &error.to_string(),
                            );
                        }
                        return;
                    }
                };
                let Some(path) = file.path() else {
                    if let Some(parent) = parent_for_response.upgrade() {
                        show_alert(
                            Some(&parent),
                            "No se pudo importar la imagen",
                            "No se pudo obtener la ruta del archivo.",
                        );
                    }
                    return;
                };
                let imported = match rhovian_browser::start_backgrounds::import_image(&path) {
                    Ok(item) => item,
                    Err(error) => {
                        if let Some(parent) = parent_for_response.upgrade() {
                            show_alert(Some(&parent), "No se pudo importar la imagen", &error);
                        }
                        return;
                    }
                };
                let previous = settings_for_response.borrow().start_background.clone();
                settings_for_response.borrow_mut().start_background = imported.id.clone();
                if let Err(error) = settings_for_response.borrow_mut().save() {
                    settings_for_response.borrow_mut().start_background = previous;
                    let _ = rhovian_browser::start_backgrounds::remove(&imported.id);
                    if let Some(parent) = parent_for_response.upgrade() {
                        show_alert(Some(&parent), "No se pudo guardar el fondo", &error);
                    }
                    return;
                }
                items_for_response.borrow_mut().push(imported.clone());
                items_for_response
                    .borrow_mut()
                    .sort_by(|a, b| a.id.cmp(&b.id));
                let labels: Vec<String> = items_for_response
                    .borrow()
                    .iter()
                    .enumerate()
                    .map(|(index, _)| format!("Fondo personalizado {}", index + 1))
                    .collect();
                let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
                picker_for_response.set_model(Some(&gtk::StringList::new(&refs)));
                picker_for_response.set_sensitive(true);
                remove_for_response.set_sensitive(true);
                let selected = items_for_response
                    .borrow()
                    .iter()
                    .position(|item| item.id == imported.id)
                    .unwrap_or(0);
                picker_for_response.set_selected(selected as u32);
                apply_start_background_to_tabs(&tabs_for_response, &imported.id);
            },
        );
    });

    let settings_for_remove = Rc::clone(&settings);
    let tabs_for_remove = Rc::clone(&tabs);
    let items_for_remove = Rc::clone(&custom_background_items);
    let picker_for_remove = custom_background_picker.clone();
    let remove_parent = window.downgrade();
    remove_custom_background.clone().connect_clicked(move |_| {
        let selected = custom_background_picker.selected() as usize;
        let Some(item) = items_for_remove.borrow().get(selected).cloned() else { return };
        let Some(parent) = remove_parent.upgrade() else { return };
        let settings_for_confirm = Rc::clone(&settings_for_remove);
        let tabs_for_confirm = Rc::clone(&tabs_for_remove);
        let items_for_confirm = Rc::clone(&items_for_remove);
        let picker_for_confirm = picker_for_remove.clone();
        let remove_button_for_confirm = remove_custom_background.clone();
        choose_alert(
            Some(&parent),
            "¿Eliminar este fondo personalizado?",
            "La imagen se eliminará del almacenamiento de Kalsit. Esta acción no se puede deshacer.",
            &["Eliminar", "Cancelar"],
            1,
            move |response| {
                if !matches!(response, Ok(0)) { return; }
                let was_active = settings_for_confirm.borrow().start_background == item.id;
                if was_active {
                    settings_for_confirm.borrow_mut().start_background = "castle".to_string();
                    if let Err(error) = settings_for_confirm.borrow_mut().save() {
                        settings_for_confirm.borrow_mut().start_background = item.id.clone();
                        show_alert(None, "No se pudo guardar el fondo", &error);
                        return;
                    }
                    apply_start_background_to_tabs(&tabs_for_confirm, "castle");
                }
                forget_custom_background_texture(&item.id);
                if let Err(error) = rhovian_browser::start_backgrounds::remove(&item.id) {
                    show_alert(None, "No se pudo eliminar el fondo", &error);
                    return;
                }
                items_for_confirm.borrow_mut().retain(|candidate| candidate.id != item.id);
                let labels: Vec<String> = items_for_confirm.borrow().iter()
                    .enumerate().map(|(index, _)| format!("Fondo personalizado {}", index + 1)).collect();
                let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
                picker_for_confirm.set_model(Some(&gtk::StringList::new(&refs)));
                picker_for_confirm.set_sensitive(!items_for_confirm.borrow().is_empty());
                remove_button_for_confirm.set_sensitive(!items_for_confirm.borrow().is_empty());
                let active_id = settings_for_confirm.borrow().start_background.clone();
                let active_index = items_for_confirm.borrow().iter()
                    .position(|candidate| candidate.id == active_id);
                picker_for_confirm.set_selected(active_index.map(|index| index as u32).unwrap_or(u32::MAX));
            },
        );
    });

    window.present();
}


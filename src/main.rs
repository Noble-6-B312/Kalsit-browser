mod bookmarks;
mod downloads;
mod history;
mod navigation;
mod settings;
pub mod threat_guard;
pub mod threat_list;
pub mod threat_metadata;
pub mod threat_runtime;
pub mod threat_service;
pub mod threat_state;
pub mod threat_store;
pub mod threat_update;
pub mod threat_worker;
mod ui;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use adw::prelude::*;
use history::VisitHistory;
use navigation::NavigationTarget;
use rhovian_browser::permission_store::PermissionManager;
use rhovian_browser::permissions::{Capability, Decision, OriginKey, PermissionKey};
use rhovian_browser::profile;
use threat_guard::ThreatDecision;
use threat_runtime::{ThreatRuntime, ThreatRuntimeStatus};
use threat_service::{ThreatServiceResult, ThreatUpdateStatus, start_threat_service_async};
use webkit6::LoadEvent;
use webkit6::{gtk, prelude::*};
use ui::browser_controller::BrowserController;
use ui::controls::Controls;
use ui::tabs::{active_view, allocate_tab_id, TabRecord, Tabs};

const APP_ID: &str = "dev.rhovian.Browser";
const START_TITLE: &str = "Nueva pestaña";

fn apply_color_scheme(
    display: &gtk::gdk::Display,
    scheme: settings::ColorScheme,
    light_style: &gtk::CssProvider,
) {
    let manager = adw::StyleManager::default();
    let color_scheme = match scheme {
        settings::ColorScheme::System => adw::ColorScheme::Default,
        settings::ColorScheme::Light => adw::ColorScheme::ForceLight,
        settings::ColorScheme::Dark => adw::ColorScheme::ForceDark,
    };
    manager.set_color_scheme(color_scheme);
    gtk::style_context_remove_provider_for_display(display, light_style);
    if scheme == settings::ColorScheme::Light
        || (scheme == settings::ColorScheme::System && !manager.is_dark())
    {
        gtk::style_context_add_provider_for_display(
            display,
            light_style,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2,
        );
    }
}

fn icon_button(icon_name: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::new();
    button.set_child(Some(&gtk::Image::from_icon_name(icon_name)));
    button.set_tooltip_text(Some(tooltip));
    button.add_css_class("kalsit-nav-button");
    button
}

fn show_alert(parent: Option<&gtk::Window>, message: &str, detail: &str) {
    gtk::AlertDialog::builder()
        .message(message)
        .detail(detail)
        .modal(true)
        .build()
        .show(parent);
}

/// Start one threat-feed worker for the application and apply its result on
/// the GTK main context without blocking navigation or the UI.
fn start_threat_runtime() -> Rc<RefCell<ThreatRuntime>> {
    let runtime = Rc::new(RefCell::new(ThreatRuntime::loading()));
    let (snapshot_path, state_path) = match profile::threat_cache_paths() {
        Ok(paths) => paths,
        Err(error) => {
            runtime
                .borrow_mut()
                .apply_service_result(ThreatServiceResult {
                    cache: None,
                    update: ThreatUpdateStatus::Failed(error.clone()),
                    cache_error: Some(error),
                });
            return runtime;
        }
    };

    let receiver = match start_threat_service_async(snapshot_path, state_path) {
        Ok(receiver) => receiver,
        Err(error) => {
            runtime
                .borrow_mut()
                .apply_service_result(ThreatServiceResult {
                    cache: None,
                    update: ThreatUpdateStatus::Failed(error.clone()),
                    cache_error: Some(error),
                });
            return runtime;
        }
    };

    let runtime_for_poll = Rc::clone(&runtime);
    gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
        match receiver.try_recv() {
            Ok(result) => {
                runtime_for_poll.borrow_mut().apply_service_result(result);
                gtk::glib::ControlFlow::Break
            }
            Err(TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
            Err(TryRecvError::Disconnected) => {
                runtime_for_poll
                    .borrow_mut()
                    .apply_service_result(ThreatServiceResult {
                        cache: None,
                        update: ThreatUpdateStatus::Failed(
                            "El servicio de protección terminó sin entregar un resultado"
                                .to_string(),
                        ),
                        cache_error: None,
                    });
                gtk::glib::ControlFlow::Break
            }
        }
    });

    runtime
}

/// Refresh the site-protection panel from the active tab and shared runtime.
fn refresh_threat_panel(
    site_label: &gtk::Label,
    status_label: &gtk::Label,
    updated_label: &gtk::Label,
    runtime: &Rc<RefCell<ThreatRuntime>>,
    tabs: &Tabs,
    active_id: &Rc<Cell<u32>>,
) {
    let site = active_view(tabs, active_id)
        .and_then(|view| view.uri())
        .and_then(|uri| url::Url::parse(uri.as_str()).ok())
        .filter(|uri| matches!(uri.scheme(), "http" | "https"))
        .and_then(|uri| uri.host_str().map(str::to_string))
        .unwrap_or_else(|| "Sin sitio web activo".to_string());
    site_label.set_text(&site);

    let runtime = runtime.borrow();
    let status = match runtime.status() {
        ThreatRuntimeStatus::Loading => "Comprobando la lista local…",
        ThreatRuntimeStatus::ActiveFresh => "Protección activa · lista actualizada",
        ThreatRuntimeStatus::ActiveStale => "Protección limitada · lista desactualizada",
        ThreatRuntimeStatus::Unavailable { .. } => "No disponible · sin lista verificada",
        ThreatRuntimeStatus::UpdateFailed {
            cache_freshness, ..
        } => match cache_freshness {
            crate::threat_state::CacheFreshness::Fresh => {
                "Protección activa · actualización fallida"
            }
            crate::threat_state::CacheFreshness::Stale
            | crate::threat_state::CacheFreshness::ClockSkew => {
                "Protección limitada · actualización fallida"
            }
        },
    };
    status_label.set_text(status);
    let updated = runtime
        .cache()
        .map(|cache| format!("Última lista: {}", cache.updated_at))
        .unwrap_or_else(|| "Última lista: no disponible".to_string());
    updated_label.set_text(&updated);
}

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

fn open_settings_window(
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

fn choose_alert(
    parent: Option<&gtk::Window>,
    message: &str,
    detail: &str,
    buttons: &[&str],
    default_button: i32,
    callback: impl FnOnce(Result<i32, gtk::glib::Error>) + 'static,
) {
    gtk::AlertDialog::builder()
        .message(message)
        .detail(detail)
        .buttons(buttons.to_vec())
        .default_button(default_button)
        .cancel_button(default_button)
        .modal(true)
        .build()
        .choose(parent, None::<&gtk::gio::Cancellable>, callback);
}

/// Shared resources used to create a secondary window.
struct SecondaryWindowContext<'a> {
    app: &'a gtk::Application,
    settings: Rc<RefCell<settings::BrowserSettings>>,
    session: &'a webkit6::NetworkSession,
    web_context: &'a webkit6::WebContext,
    permission_manager: Rc<RefCell<PermissionManager>>,
    history: Rc<RefCell<VisitHistory>>,
    history_list: &'a gtk::Box,
    threat_runtime: Rc<RefCell<ThreatRuntime>>,
}

/// Open an additional browser window sharing the current normal profile.
fn open_secondary_window(context: SecondaryWindowContext<'_>) {
    let SecondaryWindowContext {
        app,
        settings,
        session,
        web_context,
        permission_manager,
        history,
        history_list,
        threat_runtime,
    } = context;
    let tabs: Tabs = Rc::new(RefCell::new(HashMap::new()));
    let active_id = Rc::new(Cell::new(0_u32));
    let next_id = Rc::new(Cell::new(1_u32));

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let tab_view = adw::TabView::new();
    tab_view.set_hexpand(true);
    tab_view.set_vexpand(true);
    let tab_bar = adw::TabBar::new();
    tab_bar.set_view(Some(&tab_view));
    let new_tab_button = icon_button("list-add-symbolic", "Nueva pestaña");
    tab_bar.set_end_action_widget(Some(&new_tab_button));
    root.append(&tab_bar);

    let back = icon_button("go-previous-symbolic", "Atrás");
    let forward = icon_button("go-next-symbolic", "Adelante");
    let reload = icon_button("view-refresh-symbolic", "Recargar");
    let stop = icon_button("process-stop-symbolic", "Detener");
    let home = icon_button("go-home-symbolic", "Inicio");
    let address = gtk::Entry::new();
    address.set_hexpand(true);
    address.set_placeholder_text(Some("Buscar o escribir una dirección"));
    address.set_input_purpose(gtk::InputPurpose::Url);
    let toolbar = ui::toolbar::build(&back, &forward, &reload, &home, &address);
    toolbar.append(&stop);
    root.append(&toolbar);

    let status = gtk::Label::new(Some("Nueva ventana"));
    status.set_xalign(0.0);
    status.set_margin_start(8);
    status.set_margin_end(8);
    status.set_margin_top(3);
    status.set_margin_bottom(3);
    root.append(&tab_view);
    root.append(&status);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Kalsit — Nueva ventana")
        .default_width(1100)
        .default_height(760)
        .content(&root)
        .build();

    let controls = Controls::new(&address, &status, &back, &forward, &reload, &stop, &home);
    let tabs_for_address = Rc::clone(&tabs);
    let active_for_address = Rc::clone(&active_id);
    let settings_for_address = Rc::clone(&settings);
    let status_for_address = status.downgrade();
    address.connect_activate(move |entry| {
        let input = entry.text().to_string();
        let provider = settings_for_address.borrow().search_provider.clone();
        match navigation::resolve_input_with_provider(&input, &provider) {
            Ok(target) => {
                let url = match target {
                    NavigationTarget::Url(url) | NavigationTarget::Search(url) => url,
                };
                if let Some(tab) = tabs_for_address.borrow().get(&active_for_address.get()) {
                    tab.stack.set_visible_child_name("web");
                    tab.web_view.load_uri(url.as_str());
                }
            }
            Err(error) => {
                if let Some(status) = status_for_address.upgrade() {
                    status.set_text(&error.to_string());
                }
            }
        }
    });

    let tabs_for_back = Rc::clone(&tabs);
    let active_for_back = Rc::clone(&active_id);
    back.connect_clicked(move |_| {
        if let Some(view) = active_view(&tabs_for_back, &active_for_back) {
            if view.can_go_back() {
                view.go_back();
            }
        }
    });
    let tabs_for_forward = Rc::clone(&tabs);
    let active_for_forward = Rc::clone(&active_id);
    forward.connect_clicked(move |_| {
        if let Some(view) = active_view(&tabs_for_forward, &active_for_forward) {
            if view.can_go_forward() {
                view.go_forward();
            }
        }
    });
    let tabs_for_reload = Rc::clone(&tabs);
    let active_for_reload = Rc::clone(&active_id);
    reload.connect_clicked(move |_| {
        if let Some(view) = active_view(&tabs_for_reload, &active_for_reload) {
            view.reload();
        }
    });
    let tabs_for_stop = Rc::clone(&tabs);
    let active_for_stop = Rc::clone(&active_id);
    stop.connect_clicked(move |_| {
        if let Some(view) = active_view(&tabs_for_stop, &active_for_stop) {
            view.stop_loading();
        }
    });
    let tabs_for_home = Rc::clone(&tabs);
    let active_for_home = Rc::clone(&active_id);
    let controls_for_home = controls.clone();
    home.connect_clicked(move |_| {
        if let Some(tab) = tabs_for_home.borrow().get(&active_for_home.get()) {
            tab.web_view.stop_loading();
            tab.stack.set_visible_child_name("start");
            refresh_active(
                active_for_home.get(),
                &Rc::downgrade(&tabs_for_home),
                &active_for_home,
                &controls_for_home,
            );
        }
    });

    let tabs_for_selection = Rc::clone(&tabs);
    let active_for_selection = Rc::clone(&active_id);
    let controls_for_selection = controls.clone();
    tab_view.connect_selected_page_notify(move |view| {
        let Some(page) = view.selected_page() else {
            return;
        };
        let Ok(container) = page.child().downcast::<gtk::Box>() else {
            return;
        };
        let selected = tabs_for_selection
            .borrow()
            .iter()
            .find_map(|(id, tab)| (tab.page == container).then_some(*id));
        if let Some(id) = selected {
            active_for_selection.set(id);
            refresh_active(
                id,
                &Rc::downgrade(&tabs_for_selection),
                &active_for_selection,
                &controls_for_selection,
            );
        }
    });

    let tabs_for_close = Rc::clone(&tabs);
    let permissions_for_close = Rc::clone(&permission_manager);
    let active_for_close = Rc::clone(&active_id);
    let controls_for_close = controls.clone();
    let window_for_close = window.clone();
    tab_view.connect_close_page(move |view, tab_page| {
        let page = tab_page.child().downcast::<gtk::Box>().ok();
        view.close_page_finish(tab_page, true);
        if let Some(page) = page {
            let removed_id = tabs_for_close
                .borrow()
                .iter()
                .find_map(|(id, tab)| (tab.page == page).then_some(*id));
            if let Some(id) = removed_id {
                permissions_for_close.borrow_mut().clear_tab(u64::from(id));
                if let Some(tab) = tabs_for_close.borrow().get(&id) {
                    stop_media_capture(&tab.web_view);
                }
                tabs_for_close.borrow_mut().remove(&id);
            }
        }
        if view.n_pages() == 0 {
            window_for_close.close();
        } else if let Some(page) = view.selected_page() {
            if let Ok(container) = page.child().downcast::<gtk::Box>() {
                let selected = tabs_for_close
                    .borrow()
                    .iter()
                    .find_map(|(id, tab)| (tab.page == container).then_some(*id));
                if let Some(id) = selected {
                    active_for_close.set(id);
                    refresh_active(
                        id,
                        &Rc::downgrade(&tabs_for_close),
                        &active_for_close,
                        &controls_for_close,
                    );
                }
            }
        }
        gtk::glib::Propagation::Stop
    });

    let tab_view_for_new_tab = tab_view.clone();
    let tabs_for_new_tab = Rc::clone(&tabs);
    let settings_for_new_tab = Rc::clone(&settings);
    let session_for_new_tab = session.clone();
    let context_for_new_tab = web_context.clone();
    let permissions_for_new_tab = Rc::clone(&permission_manager);
    let active_for_new_tab = Rc::clone(&active_id);
    let next_for_new_tab = Rc::clone(&next_id);
    let controls_for_new_tab = controls.clone();
    let history_for_new_tab = Rc::clone(&history);
    let history_list_for_new_tab = history_list.clone();
    let threat_runtime_for_new_tab = Rc::clone(&threat_runtime);
    new_tab_button.connect_clicked(move |_| {
        append_tab(
            &TabCreationContext {
                tab_view: &tab_view_for_new_tab,
                tabs: &tabs_for_new_tab,
                settings: &settings_for_new_tab,
                session: &session_for_new_tab,
                web_context: &context_for_new_tab,
                permission_manager: &permissions_for_new_tab,
                threat_runtime: &threat_runtime_for_new_tab,
                active_id: &active_for_new_tab,
                next_id: &next_for_new_tab,
                controls: &controls_for_new_tab,
                history: Some(&history_for_new_tab),
                history_list: &history_list_for_new_tab,
            },
            TabOpenOptions {
                related_source: None,
                defer_presentation: false,
            },
        );
    });

    append_tab(
            &TabCreationContext {
                tab_view: &tab_view,
                tabs: &tabs,
                settings: &settings,
                session: session,
                web_context: web_context,
                permission_manager: &permission_manager,
                threat_runtime: &threat_runtime,
                active_id: &active_id,
                next_id: &next_id,
                controls: &controls,
                history: Some(&history),
                history_list: history_list,
            },
            TabOpenOptions {
                related_source: None,
                defer_presentation: false,
            },
        );
    window.present();
}


fn create_private_permission_manager() -> Result<PermissionManager, String> {
    Ok(PermissionManager::ephemeral())
}

fn permission_label(type_name: &str) -> Option<&'static str> {
    match type_name {
        "WebKitGeolocationPermissionRequest" => Some("tu ubicación"),
        "WebKitUserMediaPermissionRequest" => Some("tu cámara o micrófono"),
        "WebKitNotificationPermissionRequest" => Some("mostrar notificaciones"),
        "WebKitFullscreenPermissionRequest" => Some("usar pantalla completa"),
        "WebKitPointerLockPermissionRequest" => Some("bloquear el puntero"),
        "WebKitClipboardPermissionRequest" => Some("acceder al portapapeles"),
        // These requests need dedicated, capability-specific UX and review.
        // Do not expose them through the generic Yes/No permission prompt.
        _ => None,
    }
}

fn permission_origin(uri: Option<&str>) -> String {
    uri.and_then(|value| url::Url::parse(value).ok())
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .map(|url| url.origin().ascii_serialization())
        .unwrap_or_else(|| "origen desconocido".to_string())
}

fn confirm_external_uri(
    view: &webkit6::WebView,
    uri: String,
    protocol: navigation::ExternalProtocol,
) {
    let parent = view
        .root()
        .and_then(|root| root.downcast::<gtk::Window>().ok());
    let detail = format!(
        "Este enlace solicita abrir la aplicación asociada con {}. ¿Quieres continuar?",
        protocol.label()
    );
    let parent_for_error = parent.clone();
    choose_alert(
        parent.as_ref(),
        "Abrir una aplicación externa",
        &detail,
        &["No", "Sí"],
        0,
        move |response| {
            if response != Ok(1) {
                return;
            }
            gtk::gio::AppInfo::launch_default_for_uri_async(
                &uri,
                None::<&gtk::gio::AppLaunchContext>,
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    if let Err(error) = result {
                        show_alert(
                            parent_for_error.as_ref(),
                            "No se pudo abrir la aplicación externa",
                            &error.to_string(),
                        );
                    }
                },
            );
        },
    );
}

fn attach_navigation_policy(
    web_view: &webkit6::WebView,
    threat_runtime: &Rc<RefCell<ThreatRuntime>>,
) {
    let threat_runtime = Rc::clone(threat_runtime);
    web_view.connect_decide_policy(move |view, decision, decision_type| {
        if !matches!(
            decision_type,
            webkit6::PolicyDecisionType::NavigationAction
                | webkit6::PolicyDecisionType::NewWindowAction
        ) {
            return false;
        }

        let Some(navigation_decision) =
            decision.downcast_ref::<webkit6::NavigationPolicyDecision>()
        else {
            return false;
        };
        let Some(action) = navigation_decision.navigation_action() else {
            navigation_decision.ignore();
            return true;
        };
        let Some(uri) = action.request().and_then(|request| request.uri()) else {
            navigation_decision.ignore();
            return true;
        };
        let Ok(parsed) = url::Url::parse(uri.as_str()) else {
            navigation_decision.ignore();
            return true;
        };

        match parsed.scheme() {
            "http" | "https" if !parsed.username().is_empty() || parsed.password().is_some() => {
                navigation_decision.ignore();
                true
            }
            "http" | "https" => {
                let (classification, status) = {
                    let runtime = threat_runtime.borrow();
                    (runtime.classify(uri.as_str()), runtime.status().clone())
                };
                if let Some(ThreatDecision::Match { hostname }) = classification {
                    let pending_decision = navigation_decision.clone();
                    let parent = view
                        .root()
                        .and_then(|root| root.downcast::<gtk::Window>().ok());
                    let freshness = match status {
                        ThreatRuntimeStatus::ActiveFresh => "La lista local está actualizada.",
                        ThreatRuntimeStatus::ActiveStale => {
                            "La lista local está desactualizada; se utiliza como protección de último recurso."
                        }
                        ThreatRuntimeStatus::UpdateFailed { .. } => {
                            "Falló la actualización; se conserva la última lista verificada."
                        }
                        ThreatRuntimeStatus::Loading
                        | ThreatRuntimeStatus::Unavailable { .. } => {
                            "El estado de la protección no está disponible."
                        }
                    };
                    let detail = format!(
                        "Kalsit encontró el dominio {hostname} en su lista local de sitios peligrosos.\n\n{freshness}\n\nPuedes volver o continuar una sola vez."
                    );
                    choose_alert(
                        parent.as_ref(),
                        "Sitio potencialmente peligroso",
                        &detail,
                        &["Volver", "Continuar una vez"],
                        0,
                        move |response| {
                            if response == Ok(1) {
                                pending_decision.use_();
                            } else {
                                pending_decision.ignore();
                            }
                        },
                    );
                    true
                } else {
                    false
                }
            }
            "about" if parsed.as_str() == "about:blank" => false,
            // These are web-content schemes, not desktop application handlers.
            "data" | "blob" | "javascript" => false,
            _ => {
                navigation_decision.ignore();
                if action.is_user_gesture() {
                    if let Some(protocol) = navigation::external_protocol(uri.as_str()) {
                        confirm_external_uri(view, uri.to_string(), protocol);
                    }
                }
                true
            }
        }
    });
}

fn attach_permission_policy(web_view: &webkit6::WebView) {
    // A permission prompt is asynchronous. Invalidate it whenever this view
    // starts another navigation so an old page cannot receive approval later.
    let navigation_generation = Rc::new(Cell::new(0_u64));
    let generation_for_load = Rc::clone(&navigation_generation);
    web_view.connect_load_changed(move |_view, event| {
        if event == LoadEvent::Started {
            generation_for_load.set(generation_for_load.get().wrapping_add(1));
        }
    });

    web_view.connect_permission_request(move |view, request| {
        let request_generation = navigation_generation.get();
        let generation_for_response = Rc::clone(&navigation_generation);
        let weak_view = view.downgrade();
        let permission = if let Some(media) =
            request.downcast_ref::<webkit6::UserMediaPermissionRequest>()
        {
            Some(match (media.is_for_audio_device(), media.is_for_video_device()) {
                (true, true) => "tu cámara y micrófono",
                (true, false) => "tu micrófono",
                (false, true) => "tu cámara",
                (false, false) => "tus dispositivos multimedia",
            })
        } else {
            permission_label(request.type_().name())
        };

        // New WebKit permission types must not become user-approvable by accident.
        let Some(permission) = permission else {
            request.deny();
            return true;
        };

        let tab_origin = permission_origin(view.uri().as_deref());

        let parent = view.root().and_then(|root| root.downcast::<gtk::Window>().ok());
        let pending_request = request.clone();
        choose_alert(
            parent.as_ref(),
            "Solicitud de permiso",
            &format!(
                "Pestaña: {tab_origin}. Permiso solicitado: {permission}. Esta respuesta solo resuelve la solicitud actual; todavía no se guarda como preferencia permanente ni temporal. WebKit no proporciona a esta solicitud un origen fiable del frame que la inició; si la página contiene contenido incrustado, la petición podría proceder de ese contenido. Permite solo si confías en la página y esperabas esta función."
            ),
            &["No permitir", "Permitir"],
            0,
            move |response| {
                let request_is_current = weak_view.upgrade().is_some_and(|_view| {
                    generation_for_response.get() == request_generation
                });
                if response == Ok(1) && request_is_current {
                    pending_request.allow();
                } else {
                    pending_request.deny();
                }
            },
        );
        true
    });
}

fn capture_state_text(
    state: webkit6::MediaCaptureState,
    active: &'static str,
    muted: &'static str,
) -> Option<&'static str> {
    match state {
        webkit6::MediaCaptureState::None => None,
        webkit6::MediaCaptureState::Active => Some(active),
        webkit6::MediaCaptureState::Muted => Some(muted),
        _ => Some(active),
    }
}

fn stop_media_capture(view: &webkit6::WebView) {
    if view.camera_capture_state() != webkit6::MediaCaptureState::None {
        view.set_camera_capture_state(webkit6::MediaCaptureState::None);
    }
    if view.microphone_capture_state() != webkit6::MediaCaptureState::None {
        view.set_microphone_capture_state(webkit6::MediaCaptureState::None);
    }
    if view.display_capture_state() != webkit6::MediaCaptureState::None {
        view.set_display_capture_state(webkit6::MediaCaptureState::None);
    }
}

fn refresh_capture_indicator(view: &webkit6::WebView, tab_page: &adw::TabPage) {
    let mut active = Vec::new();

    if let Some(value) =
        capture_state_text(view.camera_capture_state(), "Cámara", "Cámara silenciada")
    {
        active.push(value);
    }
    if let Some(value) = capture_state_text(
        view.microphone_capture_state(),
        "Micrófono",
        "Micrófono silenciado",
    ) {
        active.push(value);
    }
    if let Some(value) = capture_state_text(
        view.display_capture_state(),
        "Pantalla compartida",
        "Pantalla compartida silenciada",
    ) {
        active.push(value);
    }

    if active.is_empty() {
        tab_page.set_indicator_icon(None::<&gtk::gio::ThemedIcon>);
        tab_page.set_indicator_tooltip("");
        tab_page.set_indicator_activatable(false);
    } else {
        let icon = gtk::gio::ThemedIcon::new("camera-video-symbolic");
        tab_page.set_indicator_icon(Some(&icon));
        tab_page.set_indicator_tooltip(&format!("Captura activa: {}", active.join(" · ")));
        tab_page.set_indicator_activatable(true);
    }
}


fn refresh_active(
    id: u32,
    tabs: &Weak<RefCell<HashMap<u32, TabRecord>>>,
    active_id: &Cell<u32>,
    controls: &Controls,
) {
    if active_id.get() != id {
        return;
    }
    let Some(tabs) = tabs.upgrade() else { return };
    let tabs = tabs.borrow();
    let Some(tab) = tabs.get(&id) else { return };
    let (
        Some(address),
        Some(status),
        Some(back),
        Some(forward),
        Some(reload),
        Some(stop),
        Some(home),
    ) = (
        controls.address.upgrade(),
        controls.status.upgrade(),
        controls.back.upgrade(),
        controls.forward.upgrade(),
        controls.reload.upgrade(),
        controls.stop.upgrade(),
        controls.home.upgrade(),
    )
    else {
        return;
    };

    let showing_web = tab.stack.visible_child_name().as_deref() == Some("web");
    let uri = tab
        .web_view
        .uri()
        .map(|value| value.to_string())
        .unwrap_or_default();
    if !address.has_focus() && showing_web && address.text().as_str() != uri {
        address.set_text(&uri);
        address.set_position(0);
    }
    if !address.has_focus() && !showing_web && !address.text().is_empty() {
        address.set_text("");
        address.set_position(0);
    }
    back.set_sensitive(showing_web && tab.web_view.can_go_back());
    forward.set_sensitive(showing_web && tab.web_view.can_go_forward());
    let loading = showing_web && tab.web_view.is_loading();
    reload.set_sensitive(showing_web && !uri.is_empty() && !loading);
    reload.set_visible(!loading);
    stop.set_sensitive(loading);
    stop.set_visible(loading);
    home.set_sensitive(showing_web);
    let status_text = if !showing_web {
        "Página de inicio".to_string()
    } else if tab.process_failure.is_some() {
        "El contenido de esta pestaña se interrumpió. Pulsa Recargar para volver a cargarla."
            .to_string()
    } else if let Some(error) = &tab.load_failure {
        format!("Error de navegación: {error}")
    } else if tab.web_view.is_loading() {
        "Cargando…".to_string()
    } else {
        tab.web_view
            .title()
            .map(|value| value.to_string())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Listo".to_string())
    };
    status.set_text(&status_text);
    let is_error = tab.process_failure.is_some() || tab.load_failure.is_some();
    address.set_placeholder_text(Some(if is_error {
        &status_text
    } else {
        "Buscar o escribir una dirección"
    }));
    address.set_tooltip_text(is_error.then_some(status_text.as_str()));
}

thread_local! {
    static FAVICONS: RefCell<Option<webkit6::FaviconDatabase>> = const { RefCell::new(None) };
}

/// Icono del sitio si ya se visitó; mientras tanto, un icono genérico.
fn bookmark_icon(url: &str) -> gtk::Image {
    let icon = kalsit_asset_image("web", 16);
    let database = FAVICONS.with(|stored| stored.borrow().clone());
    if let Some(database) = database {
        load_favicon(&database, url, &icon);
        // El icono puede llegar después (al reabrir o al visitar la página).
        let target = icon.downgrade();
        let wanted = url.to_string();
        database.connect_favicon_changed(move |database, page_uri, _| {
            if page_uri == wanted {
                if let Some(icon) = target.upgrade() {
                    load_favicon(database, &wanted, &icon);
                }
            }
        });
    }
    icon
}

fn load_favicon(database: &webkit6::FaviconDatabase, url: &str, icon: &gtk::Image) {
    let target = icon.downgrade();
    database.favicon(url, None::<&gtk::gio::Cancellable>, move |result| {
        if let (Some(icon), Ok(texture)) = (target.upgrade(), result) {
            icon.set_paintable(Some(&texture));
        }
    });
}

fn bookmarks_hidden_marker() -> Option<std::path::PathBuf> {
    profile::settings_path()
        .ok()
        .map(|path| path.with_file_name("hide-bookmarks"))
}

/// Muestra u oculta la barra y recuerda la elección.
fn toggle_bookmark_bar(bar: &gtk::ScrolledWindow) {
    let show = !bar.is_visible();
    bar.set_visible(show);
    if let Some(marker) = bookmarks_hidden_marker() {
        let result = if show {
            std::fs::remove_file(marker)
        } else {
            std::fs::write(marker, b"")
        };
        if let Err(error) = result {
            eprintln!("No se pudo recordar la barra de marcadores: {error}");
        }
    }
}

thread_local! {
    static HISTORY_FILTER: RefCell<String> = const { RefCell::new(String::new()) };
}

fn icon_action_button(icon_name: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::new();
    let image = gtk::Image::from_icon_name(icon_name);
    image.set_pixel_size(17);
    button.set_child(Some(&image));
    button.set_tooltip_text(Some(tooltip));
    button.add_css_class("flat");
    button.add_css_class("kalsit-panel-action");
    button
}

fn panel_shell(title: &str) -> (gtk::Box, gtk::Entry, gtk::Box, gtk::Button) {
    let panel = gtk::Box::new(gtk::Orientation::Vertical, 9);
    panel.set_width_request(356);
    panel.set_margin_top(12);
    panel.set_margin_bottom(12);
    panel.set_margin_start(12);
    panel.set_margin_end(12);
    panel.add_css_class("kalsit-data-panel");

    let heading = gtk::Label::new(Some(title));
    heading.set_xalign(0.0);
    heading.add_css_class("title-4");
    panel.append(&heading);

    let search = gtk::Entry::new();
    search.set_placeholder_text(Some("Buscar"));
    search.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );
    search.add_css_class("kalsit-panel-search");
    panel.append(&search);

    let rows = gtk::Box::new(gtk::Orientation::Vertical, 5);
    rows.set_hexpand(true);
    let scroller = gtk::ScrolledWindow::new();
    scroller.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroller.set_min_content_height(72);
    scroller.set_max_content_height(420);
    scroller.set_propagate_natural_height(true);
    scroller.set_child(Some(&rows));
    scroller.add_css_class("kalsit-panel-scroll");
    panel.append(&scroller);

    let clear = gtk::Button::with_label("Borrar todo");
    clear.set_halign(gtk::Align::End);
    clear.add_css_class("flat");
    clear.add_css_class("kalsit-panel-clear");
    panel.append(&clear);
    (panel, search, rows, clear)
}

fn append_empty_panel_state(container: &gtk::Box, icon_name: &str, message: &str) {
    let state = gtk::Box::new(gtk::Orientation::Vertical, 8);
    state.set_halign(gtk::Align::Center);
    state.set_valign(gtk::Align::Center);
    state.set_margin_top(28);
    state.set_margin_bottom(28);
    let icon = gtk::Image::from_icon_name(icon_name);
    icon.set_pixel_size(30);
    icon.add_css_class("dim-label");
    let label = gtk::Label::new(Some(message));
    label.set_wrap(true);
    label.set_justify(gtk::Justification::Center);
    label.add_css_class("dim-label");
    state.append(&icon);
    state.append(&label);
    container.append(&state);
}

fn refresh_history_list(
    container: &gtk::Box,
    history: &Rc<RefCell<VisitHistory>>,
    tabs: &Weak<RefCell<HashMap<u32, TabRecord>>>,
    active_id: &Rc<Cell<u32>>,
) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    let query = HISTORY_FILTER.with(|filter| filter.borrow().to_lowercase());
    let entries: Vec<String> = history
        .borrow()
        .entries()
        .iter()
        .filter(|uri| uri.to_lowercase().contains(&query))
        .cloned()
        .collect();
    if entries.is_empty() {
        let message = if history.borrow().entries().is_empty() {
            "Las páginas que visites aparecerán aquí."
        } else {
            "No hay resultados para esta búsqueda."
        };
        append_empty_panel_state(container, "document-open-recent-symbolic", message);
        return;
    }
    for uri in entries {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.add_css_class("kalsit-panel-row");
        let icon = gtk::Image::from_icon_name("document-open-recent-symbolic");
        icon.set_pixel_size(19);
        let details = gtk::Box::new(gtk::Orientation::Vertical, 2);
        details.set_hexpand(true);
        details.set_valign(gtk::Align::Center);
        let primary = url::Url::parse(&uri)
            .ok()
            .and_then(|url| url.host_str().map(str::to_string))
            .unwrap_or_else(|| uri.clone());
        let name = gtk::Label::new(Some(&primary));
        name.set_xalign(0.0);
        name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        name.set_max_width_chars(34);
        name.add_css_class("kalsit-panel-primary");
        let secondary = gtk::Label::new(Some(&uri));
        secondary.set_xalign(0.0);
        secondary.set_ellipsize(gtk::pango::EllipsizeMode::End);
        secondary.set_max_width_chars(42);
        secondary.add_css_class("kalsit-panel-secondary");
        details.append(&name);
        details.append(&secondary);
        let open = icon_action_button("go-jump-symbolic", "Abrir página");
        let tabs_for_item = tabs.clone();
        let active_for_item = Rc::clone(active_id);
        let uri_for_open = uri.clone();
        open.connect_clicked(move |_| {
            if let Some(tabs) = tabs_for_item.upgrade() {
                if let Some(tab) = tabs.borrow().get(&active_for_item.get()) {
                    tab.stack.set_visible_child_name("web");
                    tab.web_view.load_uri(&uri_for_open);
                }
            }
        });
        row.append(&icon);
        row.append(&details);
        row.append(&open);
        container.append(&row);
    }
}

fn refresh_bookmark_bar(
    container: &gtk::Box,
    store: &Rc<RefCell<Option<bookmarks::BookmarkStore>>>,
    tabs: &Tabs,
    active_id: &Rc<Cell<u32>>,
) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    let entries = store
        .borrow()
        .as_ref()
        .map(|store| store.entries().to_vec())
        .unwrap_or_default();
    if entries.is_empty() {
        container.set_visible(false);
        return;
    }
    container.set_visible(true);
    for bookmark in entries {
        let button = gtk::Button::new();
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        content.append(&bookmark_icon(&bookmark.url));
        let name = gtk::Label::new(Some(&bookmark.title));
        name.set_ellipsize(gtk::pango::EllipsizeMode::End);
        name.set_max_width_chars(18);
        content.append(&name);
        button.set_child(Some(&content));
        button.add_css_class("flat");
        button.set_tooltip_text(Some(&bookmark.url));
        button.add_css_class("kalsit-bookmark-item");
        let tabs_for_click = tabs.clone();
        let active_for_click = Rc::clone(active_id);
        let url = bookmark.url.clone();
        button.connect_clicked(move |_| {
            if let Some(tab) = tabs_for_click.borrow().get(&active_for_click.get()) {
                tab.stack.set_visible_child_name("web");
                tab.web_view.load_uri(&url);
            }
        });
        container.append(&button);
    }
}

#[allow(clippy::too_many_arguments)] // Mantiene explícitas las dependencias GTK del diálogo.
fn show_rename_bookmark_dialog(
    parent: Option<&gtk::Window>,
    current_title: &str,
    url: String,
    store: &Rc<RefCell<Option<bookmarks::BookmarkStore>>>,
    container: &gtk::Box,
    tabs: &Tabs,
    active_id: &Rc<Cell<u32>>,
    bookmark_bar: &gtk::Box,
    search: &gtk::Entry,
) {
    let dialog = gtk::Window::builder()
        .title("Renombrar marcador")
        .modal(true)
        .default_width(380)
        .resizable(false)
        .build();
    if let Some(parent) = parent {
        dialog.set_transient_for(Some(parent));
    }

    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(18);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);

    let description = gtk::Label::new(Some("Escribe el nuevo nombre para este marcador."));
    description.set_xalign(0.0);
    description.set_wrap(true);
    let entry = gtk::Entry::new();
    entry.set_text(current_title);
    entry.set_activates_default(true);
    entry.set_placeholder_text(Some("Nombre del marcador"));

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    actions.set_halign(gtk::Align::End);
    let cancel = gtk::Button::with_label("Cancelar");
    let save = gtk::Button::with_label("Guardar");
    save.add_css_class("suggested-action");
    actions.append(&cancel);
    actions.append(&save);

    content.append(&description);
    content.append(&entry);
    content.append(&actions);
    dialog.set_child(Some(&content));

    let dialog_weak = dialog.downgrade();
    cancel.connect_clicked(move |_| {
        if let Some(dialog) = dialog_weak.upgrade() {
            dialog.close();
        }
    });

    let dialog_weak = dialog.downgrade();
    let entry_for_save = entry.clone();
    let store_for_save = Rc::clone(store);
    let list_for_save = container.downgrade();
    let tabs_for_save = tabs.clone();
    let active_for_save = Rc::clone(active_id);
    let bar_for_save = bookmark_bar.clone();
    let search_for_save = search.clone();
    let parent_for_error = parent.cloned();
    save.connect_clicked(move |_| {
        let new_title = entry_for_save.text().to_string();
        let result = match store_for_save.borrow_mut().as_mut() {
            Some(store) => store.rename(&url, &new_title),
            None => Err("No se pudo cargar el almacén de marcadores.".to_string()),
        };

        match result {
            Ok(true) => {
                if let Some(list) = list_for_save.upgrade() {
                    refresh_bookmark_manager(
                        &list, &store_for_save, &tabs_for_save, &active_for_save,
                        &bar_for_save, &search_for_save,
                    );
                }
                refresh_bookmark_bar(
                    &bar_for_save, &store_for_save, &tabs_for_save, &active_for_save,
                );
                if let Some(dialog) = dialog_weak.upgrade() {
                    dialog.close();
                }
            }
            Ok(false) => show_alert(
                parent_for_error.as_ref(),
                "No se encontró el marcador",
                "La lista cambió antes de guardar. Cierra este diálogo y vuelve a abrir el administrador de marcadores.",
            ),
            Err(error) => show_alert(
                parent_for_error.as_ref(),
                "No se pudo renombrar el marcador",
                &error,
            ),
        }
    });

    dialog.present();
    entry.grab_focus();
    entry.select_region(0, -1);
}

fn refresh_bookmark_manager(
    container: &gtk::Box,
    store: &Rc<RefCell<Option<bookmarks::BookmarkStore>>>,
    tabs: &Tabs,
    active_id: &Rc<Cell<u32>>,
    bookmark_bar: &gtk::Box,
    search: &gtk::Entry,
) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    let query = search.text().to_string().to_lowercase();
    let entries = store
        .borrow()
        .as_ref()
        .map(|store| {
            store
                .entries()
                .iter()
                .filter(|entry| {
                    entry.title.to_lowercase().contains(&query)
                        || entry.url.to_lowercase().contains(&query)
                })
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if entries.is_empty() {
        let has_entries = store
            .borrow()
            .as_ref()
            .is_some_and(|store| !store.entries().is_empty());
        append_empty_panel_state(
            container,
            "starred-symbolic",
            if has_entries {
                "No hay marcadores que coincidan."
            } else {
                "Todavía no tienes marcadores guardados."
            },
        );
        return;
    }
    for bookmark in entries {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.add_css_class("kalsit-panel-row");
        row.append(&bookmark_icon(&bookmark.url));

        let details = gtk::Box::new(gtk::Orientation::Vertical, 2);
        details.set_hexpand(true);
        details.set_valign(gtk::Align::Center);
        let title = gtk::Label::new(Some(&bookmark.title));
        title.set_xalign(0.0);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        title.set_max_width_chars(26);
        title.add_css_class("kalsit-panel-primary");
        let address = gtk::Label::new(Some(&bookmark.url));
        address.set_xalign(0.0);
        address.set_ellipsize(gtk::pango::EllipsizeMode::End);
        address.set_max_width_chars(40);
        address.add_css_class("kalsit-panel-secondary");
        details.append(&title);
        details.append(&address);

        let open = icon_action_button("go-jump-symbolic", "Abrir marcador");
        let tabs_for_open = tabs.clone();
        let active_for_open = Rc::clone(active_id);
        let url_for_open = bookmark.url.clone();
        open.connect_clicked(move |_| {
            if let Some(tab) = tabs_for_open.borrow().get(&active_for_open.get()) {
                tab.stack.set_visible_child_name("web");
                tab.web_view.load_uri(&url_for_open);
            }
        });

        let rename = icon_action_button("document-edit-symbolic", "Renombrar marcador");
        let store_for_rename = Rc::clone(store);
        let list_for_rename = container.downgrade();
        let tabs_for_rename = tabs.clone();
        let active_for_rename = Rc::clone(active_id);
        let bar_for_rename = bookmark_bar.clone();
        let search_for_rename = search.clone();
        let title_for_rename = bookmark.title.clone();
        let url_for_rename = bookmark.url.clone();
        let parent_for_rename = container
            .root()
            .and_then(|root| root.downcast::<gtk::Window>().ok());
        rename.connect_clicked(move |_| {
            if let Some(list) = list_for_rename.upgrade() {
                show_rename_bookmark_dialog(
                    parent_for_rename.as_ref(),
                    &title_for_rename,
                    url_for_rename.clone(),
                    &store_for_rename,
                    &list,
                    &tabs_for_rename,
                    &active_for_rename,
                    &bar_for_rename,
                    &search_for_rename,
                );
            }
        });

        let remove = icon_action_button("user-trash-symbolic", "Quitar marcador");
        let store_for_remove = Rc::clone(store);
        let url_for_remove = bookmark.url.clone();
        let list_for_remove = container.downgrade();
        let bar_for_remove = bookmark_bar.clone();
        let tabs_for_remove = tabs.clone();
        let active_for_remove = Rc::clone(active_id);
        let search_for_remove = search.clone();
        remove.connect_clicked(move |_| {
            let result = match store_for_remove.borrow_mut().as_mut() {
                Some(store) => store.remove(&url_for_remove),
                None => Err("No se pudo cargar el almacén de marcadores.".to_string()),
            };
            if let Err(error) = result {
                show_alert(None, "No se pudo quitar el marcador", &error);
                return;
            }
            if let Some(list) = list_for_remove.upgrade() {
                refresh_bookmark_manager(
                    &list,
                    &store_for_remove,
                    &tabs_for_remove,
                    &active_for_remove,
                    &bar_for_remove,
                    &search_for_remove,
                );
            }
            refresh_bookmark_bar(
                &bar_for_remove,
                &store_for_remove,
                &tabs_for_remove,
                &active_for_remove,
            );
        });

        row.append(&details);
        row.append(&open);
        row.append(&rename);
        row.append(&remove);
        container.append(&row);
    }
}

thread_local! {
    static CUSTOM_TAB_STRIP: RefCell<Option<gtk::glib::WeakRef<gtk::Box>>> =
        const { RefCell::new(None) };
}

pub(crate) fn kalsit_asset_image(name: &str, size: i32) -> gtk::Image {
    let svg: &'static [u8] = match name {
        "dragon" => include_bytes!("../kalsit-dragon.svg"),
        "youtube" => include_bytes!("../assets/icons/youtube.svg"),
        "discord" => include_bytes!("../assets/icons/discord.svg"),
        "github" => include_bytes!("../assets/icons/github.svg"),
        "steam" => include_bytes!("../assets/icons/steam.svg"),
        "duckduckgo" => include_bytes!("../assets/icons/duckduckgo.svg"),
        "customize" => include_bytes!("../assets/icons/customize.svg"),
        "zap" => include_bytes!("../assets/icons/zap.svg"),
        "puzzle" => include_bytes!("../assets/icons/puzzle.svg"),
        "web" => include_bytes!("../assets/icons/web.svg"),
        _ => include_bytes!("../assets/icons/web.svg"),
    };
    let image = match gtk::gdk_pixbuf::Pixbuf::from_read(std::io::Cursor::new(svg)) {
        Ok(pixbuf) => gtk::Image::from_pixbuf(Some(&pixbuf)),
        Err(error) => {
            eprintln!("No se pudo cargar el icono SVG integrado ({name}): {error}");
            gtk::Image::new()
        }
    };
    image.set_pixel_size(size);
    image
}

pub(crate) fn search_provider_icon(provider_id: &str) -> gtk::Image {
    if provider_id == "duckduckgo" {
        kalsit_asset_image("duckduckgo", 18)
    } else {
        gtk::Image::from_icon_name("system-search-symbolic")
    }
}

fn refresh_custom_tab_strip(tab_view: &adw::TabView, strip: &gtk::Box) {
    while let Some(child) = strip.first_child() {
        strip.remove(&child);
    }
    if tab_view.n_pages() > 4 {
        strip.add_css_class("kalsit-tabs-compact");
    } else {
        strip.remove_css_class("kalsit-tabs-compact");
    }
    for index in 0..tab_view.n_pages() {
        let page = tab_view.nth_page(index);
        let item = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        item.add_css_class("kalsit-tab-item");
        if tab_view
            .selected_page()
            .as_ref()
            .is_some_and(|selected| selected == &page)
        {
            item.add_css_class("selected");
        }
        let select = gtk::Button::new();
        select.add_css_class("flat");
        select.add_css_class("kalsit-tab-select");
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 7);
        let page_child = page.child();
        let is_start_page = page_child
            .clone()
            .downcast::<gtk::Box>()
            .ok()
            .and_then(|container| container.first_child())
            .and_then(|child| child.downcast::<gtk::Stack>().ok())
            .is_some_and(|stack| stack.visible_child_name().as_deref() == Some("start"));
        let favicon = page_child
            .downcast::<gtk::Box>()
            .ok()
            .and_then(|container| container.first_child())
            .and_then(|child| child.downcast::<gtk::Stack>().ok())
            .and_then(|stack| stack.child_by_name("web"))
            .and_then(|view| view.downcast::<webkit6::WebView>().ok())
            .and_then(|view| view.favicon());
        let icon = if is_start_page {
            kalsit_asset_image("dragon", 16)
        } else if let Some(favicon) = favicon {
            let image = gtk::Image::new();
            image.set_paintable(Some(&favicon));
            image.set_pixel_size(16);
            image
        } else if let Some(page_icon) = page.icon() {
            let image = gtk::Image::new();
            image.set_from_gicon(&page_icon);
            image.set_pixel_size(16);
            image
        } else {
            kalsit_asset_image("web", 16)
        };
        let title = gtk::Label::new(None);
        page.bind_property("title", &title, "label")
            .sync_create()
            .build();
        title.set_xalign(0.0);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        title.set_hexpand(true);
        title.set_max_width_chars(24);
        content.append(&icon);
        content.append(&title);
        select.set_child(Some(&content));
        select.set_hexpand(true);
        let view_for_select = tab_view.clone();
        let page_for_select = page.clone();
        select.connect_clicked(move |_| view_for_select.set_selected_page(&page_for_select));
        let close = gtk::Button::new();
        close.set_child(Some(&gtk::Image::from_icon_name("window-close-symbolic")));
        close.set_tooltip_text(Some("Cerrar pestaña"));
        close.add_css_class("flat");
        close.add_css_class("kalsit-tab-close");
        let view_for_close = tab_view.clone();
        let page_for_close = page.clone();
        close.connect_clicked(move |_| {
            view_for_close.close_page(&page_for_close);
        });
        // Clic central: cerrar la pestaña.
        let middle = gtk::GestureClick::new();
        middle.set_button(gtk::gdk::BUTTON_MIDDLE);
        let view_for_middle = tab_view.clone();
        let page_for_middle = page.clone();
        middle.connect_released(move |_, _, _, _| view_for_middle.close_page(&page_for_middle));
        item.add_controller(middle);

        // Arrastrar una pestaña sobre otra para cambiar su posición.
        let drag = gtk::DragSource::new();
        drag.set_actions(gtk::gdk::DragAction::MOVE);
        drag.set_propagation_phase(gtk::PropagationPhase::Capture);
        drag.set_content(Some(&gtk::gdk::ContentProvider::for_value(
            &index.to_value(),
        )));
        select.add_controller(drag);
        let drop = gtk::DropTarget::new(i32::static_type(), gtk::gdk::DragAction::MOVE);
        let view_for_drop = tab_view.clone();
        let strip_for_drop = strip.downgrade();
        drop.connect_drop(move |_, value, _, _| {
            let Ok(from) = value.get::<i32>() else {
                return false;
            };
            if from == index || from < 0 || from >= view_for_drop.n_pages() {
                return false;
            }
            let moved = view_for_drop.nth_page(from);
            view_for_drop.reorder_page(&moved, index);
            // Redibujar después de que termine el arrastre.
            let view = view_for_drop.clone();
            let strip = strip_for_drop.clone();
            gtk::glib::idle_add_local_once(move || {
                if let Some(strip) = strip.upgrade() {
                    refresh_custom_tab_strip(&view, &strip);
                }
            });
            true
        });
        item.add_controller(drop);

        // Con muchas pestañas solo la activa conserva la X (las demás: clic central o Ctrl+W).
        let selected = item.has_css_class("selected");
        close.set_visible(selected || tab_view.n_pages() <= 8);
        item.append(&select);
        item.append(&close);
        if selected {
            // Si hay desplazamiento, dejar la pestaña activa a la vista.
            let item = item.downgrade();
            let strip = strip.downgrade();
            gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || {
                let (Some(item), Some(strip)) = (item.upgrade(), strip.upgrade()) else {
                    return;
                };
                let Some(scroll) = strip
                    .ancestor(gtk::ScrolledWindow::static_type())
                    .and_then(|widget| widget.downcast::<gtk::ScrolledWindow>().ok())
                else {
                    return;
                };
                if let Some(bounds) = item.compute_bounds(&strip) {
                    let start = f64::from(bounds.x());
                    scroll
                        .hadjustment()
                        .clamp_page(start, start + f64::from(bounds.width()));
                }
            });
        }
        strip.append(&item);
    }
}

fn close_tab(tab_view: &adw::TabView, page: &gtk::Box) {
    let tab_page = tab_view.page(page);
    tab_view.close_page(&tab_page);
}

thread_local! {
    // Decode the bundled start-page artwork once per UI thread. Every tab can
    // share the immutable GDK texture instead of decoding a fresh copy.
    static START_BACKGROUND_TEXTURE: RefCell<Option<gtk::gdk::Texture>> =
        const { RefCell::new(None) };
}

pub(crate) fn shared_start_background_texture() -> gtk::gdk::Texture {
    START_BACKGROUND_TEXTURE.with(|cached| {
        if let Some(texture) = cached.borrow().as_ref() {
            return texture.clone();
        }

        let bytes =
            gtk::glib::Bytes::from_static(include_bytes!("../data/kalsit-night-landscape.jpg"));
        let texture = gtk::gdk::Texture::from_bytes(&bytes)
            .expect("El fondo integrado de Kalsit debe ser una imagen válida");
        *cached.borrow_mut() = Some(texture.clone());
        texture
    })
}

pub(crate) fn background_id(index: u32) -> Option<&'static str> {
    match index {
        0 => Some("castle"),
        1 => Some("aurora"),
        2 => Some("dusk"),
        3 => Some("forest"),
        4 => Some("ocean"),
        5 => Some("night"),
        _ => None,
    }
}

pub(crate) fn background_index(background: &str) -> u32 {
    match background {
        "aurora" => 1,
        "dusk" => 2,
        "forest" => 3,
        "ocean" => 4,
        "night" => 5,
        _ => 0,
    }
}

thread_local! {
    static CUSTOM_BACKGROUND_TEXTURES: RefCell<HashMap<String, gtk::gdk::Texture>> =
        RefCell::new(HashMap::new());
}

fn custom_background_texture(id: &str) -> Option<gtk::gdk::Texture> {
    CUSTOM_BACKGROUND_TEXTURES.with(|cache| {
        if let Some(texture) = cache.borrow().get(id) {
            return Some(texture.clone());
        }
        let item = rhovian_browser::start_backgrounds::list()
            .ok()?
            .into_iter()
            .find(|item| item.id == id)?;
        let file = gtk::gio::File::for_path(&item.path);
        let texture = gtk::gdk::Texture::from_file(&file).ok()?;
        cache.borrow_mut().insert(id.to_string(), texture.clone());
        Some(texture)
    })
}

fn apply_start_background_to_tabs(tabs: &Tabs, background: &str) {
    for tab in tabs.borrow().values() {
        let Some(start) = tab
            .stack
            .child_by_name("start")
            .and_then(|child| child.downcast::<gtk::Overlay>().ok())
        else {
            continue;
        };
        let Some(picture) = start
            .child()
            .and_then(|child| child.downcast::<gtk::Picture>().ok())
        else {
            continue;
        };
        set_start_background(&start, &picture, background);
    }
}

fn forget_custom_background_texture(id: &str) {
    CUSTOM_BACKGROUND_TEXTURES.with(|cache| {
        cache.borrow_mut().remove(id);
    });
}

pub(crate) fn set_start_background(start: &gtk::Overlay, picture: &gtk::Picture, background: &str) {
    for class in [
        "kalsit-bg-castle",
        "kalsit-bg-aurora",
        "kalsit-bg-dusk",
        "kalsit-bg-forest",
        "kalsit-bg-ocean",
        "kalsit-bg-night",
        "kalsit-bg-custom",
    ] {
        start.remove_css_class(class);
    }

    if let Some(texture) = custom_background_texture(background) {
        picture.set_paintable(Some(&texture));
        picture.set_visible(true);
        start.add_css_class("kalsit-bg-custom");
        return;
    }

    let texture = shared_start_background_texture();
    picture.set_paintable(Some(&texture));
    let class = match background {
        "aurora" => "kalsit-bg-aurora",
        "dusk" => "kalsit-bg-dusk",
        "forest" => "kalsit-bg-forest",
        "ocean" => "kalsit-bg-ocean",
        "night" => "kalsit-bg-night",
        _ => "kalsit-bg-castle",
    };
    picture.set_visible(background == "castle");
    start.add_css_class(class);
}

thread_local! {
    pub(crate) static START_SHORTCUTS: std::cell::OnceCell<Option<Rc<RefCell<bookmarks::BookmarkStore>>>> = const { std::cell::OnceCell::new() };
}
thread_local! {
    static SEARCH_PROVIDER_BUTTONS: RefCell<Vec<gtk::glib::WeakRef<gtk::MenuButton>>> = const { RefCell::new(Vec::new()) };
}
pub(crate) fn register_search_provider_button(button: &gtk::MenuButton) {
    SEARCH_PROVIDER_BUTTONS.with(|stored| {
        let mut buttons = stored.borrow_mut();
        buttons.retain(|weak| weak.upgrade().is_some());
        buttons.push(button.downgrade());
    });
}
fn refresh_search_provider_buttons(provider: &navigation::SearchProvider) {
    SEARCH_PROVIDER_BUTTONS.with(|stored| {
        let mut buttons = stored.borrow_mut();
        buttons.retain(|weak| {
            let Some(button) = weak.upgrade() else {
                return false;
            };
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            content.append(&search_provider_icon(&provider.id));
            let label = if button.has_css_class("kalsit-menu-provider") {
                format!("Buscador: {}", provider.name)
            } else {
                provider.name.clone()
            };
            content.append(&gtk::Label::new(Some(&label)));
            content.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
            button.set_child(Some(&content));
            true
        });
    });
}
pub(crate) fn append_start_shortcut(
    shortcuts: &gtk::FlowBox,
    tabs: &Tabs,
    tab_id: u32,
    label: &str,
    icon_name: &str,
    uri: &str,
) -> gtk::Button {
    let shortcut = gtk::Button::new();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 5);
    content.set_halign(gtk::Align::Center);
    content.set_valign(gtk::Align::Center);

    let tile = gtk::Box::new(gtk::Orientation::Vertical, 0);
    tile.set_size_request(88, 64);
    tile.set_halign(gtk::Align::Fill);
    tile.set_valign(gtk::Align::Fill);
    tile.set_homogeneous(true);
    tile.add_css_class("kalsit-shortcut-icon-tile");

    let icon = match icon_name {
        "youtube" | "discord" | "github" | "steam" | "web-browser-symbolic" => kalsit_asset_image(
            if icon_name == "web-browser-symbolic" {
                "web"
            } else {
                icon_name
            },
            36,
        ),
        _ => {
            let image = gtk::Image::from_icon_name(icon_name);
            image.set_pixel_size(36);
            image
        }
    };
    icon.set_halign(gtk::Align::Center);
    icon.set_valign(gtk::Align::Center);
    icon.set_margin_start(4);
    tile.append(&icon);
    let title = gtk::Label::new(Some(label));
    title.add_css_class("kalsit-shortcut-label");
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_max_width_chars(16);
    content.append(&tile);
    content.append(&title);
    shortcut.set_child(Some(&content));
    shortcut.add_css_class("kalsit-shortcut");

    let tabs_ref = Rc::downgrade(tabs);
    let uri = uri.to_string();
    shortcut.connect_clicked(move |_| {
        if let Some(tabs) = tabs_ref.upgrade() {
            if let Some(tab) = tabs.borrow().get(&tab_id) {
                tab.stack.set_visible_child_name("web");
                tab.web_view.load_uri(&uri);
            }
        }
    });
    shortcuts.append(&shortcut);
    shortcut
}

pub(crate) fn append_removable_start_shortcut(
    shortcuts: &gtk::FlowBox,
    tabs: &Tabs,
    tab_id: u32,
    title: &str,
    uri: &str,
    store: &Rc<RefCell<bookmarks::BookmarkStore>>,
    status: &gtk::glib::WeakRef<gtk::Label>,
) {
    let button = append_start_shortcut(shortcuts, tabs, tab_id, title, "web-browser-symbolic", uri);
    let gesture = gtk::GestureClick::new();
    gesture.set_button(gtk::gdk::BUTTON_SECONDARY);
    let button_ref = button.downgrade();
    let flow_ref = shortcuts.downgrade();
    let store_for_remove = Rc::clone(store);
    let status_for_remove = status.clone();
    let url = uri.to_string();
    gesture.connect_pressed(move |gesture, _, _, _| {
        gesture.set_state(gtk::EventSequenceState::Claimed);
        let parent = button_ref
            .upgrade()
            .and_then(|button| button.root())
            .and_then(|root| root.downcast::<gtk::Window>().ok());
        let store_for_confirm = Rc::clone(&store_for_remove);
        let button_for_confirm = button_ref.clone();
        let flow_for_confirm = flow_ref.clone();
        let status_for_confirm = status_for_remove.clone();
        let url_for_confirm = url.clone();
        choose_alert(
            parent.as_ref(),
            "¿Quitar este acceso?",
            "El acceso se quitará de la página de inicio. No se borrarán datos del sitio.",
            &["Cancelar", "Quitar"],
            0,
            move |response| {
                if response != Ok(1) {
                    return;
                }
                let result = store_for_confirm.borrow_mut().remove(&url_for_confirm);
                match result {
                    Ok(true) => {
                        if let (Some(button), Some(flow)) =
                            (button_for_confirm.upgrade(), flow_for_confirm.upgrade())
                        {
                            if let Some(child) = button.parent().and_downcast::<gtk::FlowBoxChild>()
                            {
                                flow.remove(&child);
                            }
                        }
                    }
                    Ok(false) => {
                        if let Some(status) = status_for_confirm.upgrade() {
                            status.set_text("El acceso ya no existe.");
                        }
                    }
                    Err(error) => {
                        if let Some(status) = status_for_confirm.upgrade() {
                            status.set_text(&format!("No se pudo quitar el acceso: {error}"));
                        }
                    }
                }
            },
        );
    });
    button.add_controller(gesture);
}

/// Dependencies shared by all tab openings in one browser window.
pub(crate) struct TabCreationContext<'a> {
    pub(crate) tab_view: &'a adw::TabView,
    pub(crate) tabs: &'a Tabs,
    pub(crate) settings: &'a Rc<RefCell<settings::BrowserSettings>>,
    pub(crate) session: &'a webkit6::NetworkSession,
    pub(crate) web_context: &'a webkit6::WebContext,
    pub(crate) permission_manager: &'a Rc<RefCell<PermissionManager>>,
    pub(crate) threat_runtime: &'a Rc<RefCell<ThreatRuntime>>,
    pub(crate) active_id: &'a Rc<Cell<u32>>,
    pub(crate) next_id: &'a Rc<Cell<u32>>,
    pub(crate) controls: &'a Controls,
    pub(crate) history: Option<&'a Rc<RefCell<VisitHistory>>>,
    pub(crate) history_list: &'a gtk::Box,
}

/// Per-opening behavior that must remain specific to each new tab.
pub(crate) struct TabOpenOptions<'a> {
    pub(crate) related_source: Option<&'a webkit6::WebView>,
    pub(crate) defer_presentation: bool,
}

pub(crate) fn append_tab(
    context: &TabCreationContext<'_>,
    options: TabOpenOptions<'_>,
) -> (webkit6::WebView, gtk::glib::WeakRef<gtk::Box>) {
    let TabCreationContext {
        tab_view, tabs, settings, session, web_context, permission_manager,
        threat_runtime, active_id, next_id, controls, history, history_list,
    } = context;
    let TabOpenOptions { related_source, defer_presentation } = options;
    let id = allocate_tab_id(tabs, next_id);
    let is_private = session.is_ephemeral();

    let web_view = if let Some(source) = related_source {
        webkit6::WebView::builder().related_view(source).build()
    } else {
        webkit6::WebView::builder()
            .web_context(web_context)
            .network_session(session)
            .build()
    };
    attach_permission_policy(&web_view);
    let manager_for_query = Rc::clone(permission_manager);
    web_view.connect_query_permission_state(move |_view, query| {
        let Some(name) = query.name() else {
            return false;
        };
        let Some(capability) = Capability::from_webkit_name(name.as_str()) else {
            return false;
        };
        let Some(security_origin) = query.security_origin() else {
            return false;
        };
        let origin_text = security_origin.to_str();
        let Ok(origin) = OriginKey::from_url(origin_text.as_str()) else {
            return false;
        };
        let key = PermissionKey { origin, capability };
        let decision = manager_for_query.borrow().decide(u64::from(id), &key);
        let state = match decision {
            Decision::Ask => webkit6::PermissionState::Prompt,
            Decision::Allow => webkit6::PermissionState::Granted,
            Decision::Deny => webkit6::PermissionState::Denied,
        };
        query.finish(state);
        true
    });
    attach_navigation_policy(&web_view, threat_runtime);

    // Add the missing browser-level "open in new tab" action while preserving
    // WebKit's native context menu and its editing/media actions.
    let context_target_uri = Rc::new(RefCell::new(None::<String>));
    let open_context_target = gtk::gio::SimpleAction::new("open-context-target-in-new-tab", None);
    let action_group = gtk::gio::SimpleActionGroup::new();
    action_group.add_action(&open_context_target);
    web_view.insert_action_group("kalsit", Some(&action_group));

    let weak_tab_view_for_context = tab_view.downgrade();
    let weak_tabs_for_context = Rc::downgrade(tabs);
    let source_view_for_context = web_view.downgrade();
    let settings_for_context = Rc::clone(settings);
    let session_for_context = session.clone();
    let web_context_for_context = web_context.clone();
    let permission_manager_for_context = Rc::clone(permission_manager);
    let threat_runtime_for_context = Rc::clone(threat_runtime);
    let active_for_context = Rc::clone(active_id);
    let next_for_context = Rc::clone(next_id);
    let controls_for_context = controls.clone();
    let history_for_context = history.cloned();
    let history_list_for_context = history_list.downgrade();
    let target_for_action = Rc::clone(&context_target_uri);

    open_context_target.connect_activate(move |_, _| {
        let Some(uri) = target_for_action.borrow_mut().take() else {
            return;
        };
        let (Some(tab_view), Some(tabs), Some(source_view), Some(history_list)) = (
            weak_tab_view_for_context.upgrade(),
            weak_tabs_for_context.upgrade(),
            source_view_for_context.upgrade(),
            history_list_for_context.upgrade(),
        ) else {
            return;
        };

        let (new_view, _) = append_tab(
            &TabCreationContext {
                tab_view: &tab_view,
                tabs: &tabs,
                settings: &settings_for_context,
                session: &session_for_context,
                web_context: &web_context_for_context,
                permission_manager: &permission_manager_for_context,
                threat_runtime: &threat_runtime_for_context,
                active_id: &active_for_context,
                next_id: &next_for_context,
                controls: &controls_for_context,
                history: history_for_context.as_ref(),
                history_list: &history_list,
            },
            TabOpenOptions {
                related_source: Some(&source_view),
                defer_presentation: false,
            },
        );
        new_view.load_uri(&uri);
    });

    let target_for_menu = Rc::clone(&context_target_uri);
    let action_for_menu = open_context_target.clone();
    web_view.connect_context_menu(move |_view, menu, hit_test| {
        let is_link = hit_test.context_is_link();
        let raw_target = if is_link {
            hit_test.link_uri()
        } else if hit_test.context_is_image() {
            hit_test.image_uri()
        } else {
            None
        };
        let Some(raw_target) = raw_target else {
            *target_for_menu.borrow_mut() = None;
            return false;
        };
        let Ok(parsed) = url::Url::parse(raw_target.as_str()) else {
            *target_for_menu.borrow_mut() = None;
            return false;
        };
        if !matches!(parsed.scheme(), "http" | "https")
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            *target_for_menu.borrow_mut() = None;
            return false;
        }

        *target_for_menu.borrow_mut() = Some(parsed.to_string());
        let label = if is_link {
            "Abrir enlace en una pestaña nueva"
        } else {
            "Abrir imagen en una pestaña nueva"
        };
        let item = webkit6::ContextMenuItem::from_gaction(&action_for_menu, label, None);
        menu.prepend(&item);
        false
    });

    let target_for_dismiss = Rc::clone(&context_target_uri);
    web_view.connect_context_menu_dismissed(move |_| {
        *target_for_dismiss.borrow_mut() = None;
    });

    let stack = gtk::Stack::new();
    stack.set_vexpand(true);
    ui::new_tab::build(&stack, tabs, id, settings, controls, &web_view);

    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.set_hexpand(true);
    page.set_vexpand(true);
    page.append(&stack);
    let tab_page = tab_view.append(&page);
    tab_page.set_title(if is_private {
        "Incógnito"
    } else {
        START_TITLE
    });
    tabs.borrow_mut().insert(
        id,
        TabRecord {
            page: page.clone(),
            tab_page: tab_page.clone(),
            stack: stack.clone(),
            web_view: web_view.clone(),
            load_failure: None,
            process_failure: None,
            _session: session.clone(),
        },
    );
    if defer_presentation {
        page.set_visible(false);
    } else {
        tab_view.set_selected_page(&tab_page);
        active_id.set(id);
    }

    let tab_page_ref = tab_page.downgrade();
    let capture_view_ref = web_view.downgrade();
    let refresh_capture: Rc<dyn Fn()> = Rc::new(move || {
        if let (Some(view), Some(tab_page)) = (capture_view_ref.upgrade(), tab_page_ref.upgrade()) {
            refresh_capture_indicator(&view, &tab_page);
        }
    });
    let refresh = Rc::clone(&refresh_capture);
    web_view.connect_notify_local(Some("camera-capture-state"), move |_, _| refresh());
    let refresh = Rc::clone(&refresh_capture);
    web_view.connect_notify_local(Some("microphone-capture-state"), move |_, _| refresh());
    let refresh = Rc::clone(&refresh_capture);
    web_view.connect_notify_local(Some("display-capture-state"), move |_, _| refresh());
    refresh_capture();

    let weak_tabs = Rc::downgrade(tabs);
    let active = Rc::clone(active_id);
    let controls_for_load = controls.clone();
    let stack_for_load = stack.downgrade();
    let history_for_load = if is_private { None } else { history.cloned() };
    let history_list_ref = history_list.downgrade();
    let tabs_for_history = Rc::downgrade(tabs);
    let active_for_history = Rc::clone(active_id);
    web_view.connect_load_changed(move |view, event| {
        if event == LoadEvent::Started || event == LoadEvent::Finished {
            if let Some(tabs) = weak_tabs.upgrade() {
                if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                    tab.tab_page.set_loading(event == LoadEvent::Started);
                    if event == LoadEvent::Started {
                        tab.load_failure = None;
                        tab.process_failure = None;
                    }
                }
            }
        }
        if event == LoadEvent::Started {
            if let Some(stack) = stack_for_load.upgrade() {
                stack.set_visible_child_name("web");
            }
        }
        if event == LoadEvent::Committed {
            if let (Some(history), Some(uri)) = (&history_for_load, view.uri()) {
                history.borrow_mut().record(uri.as_str());
                // Keep an already-open history menu current, but avoid rebuilding
                // its GTK widget tree while the menu is hidden.
                if let (Some(list), Some(history)) = (history_list_ref.upgrade(), &history_for_load)
                {
                    if list.is_mapped() {
                        refresh_history_list(
                            &list,
                            history,
                            &tabs_for_history,
                            &active_for_history,
                        );
                    }
                }
            }
        }
        refresh_active(id, &weak_tabs, &active, &controls_for_load);
    });

    let weak_tabs_for_error = Rc::downgrade(tabs);
    let active_for_error = Rc::clone(active_id);
    let controls_for_error = controls.clone();
    web_view.connect_load_failed(move |_, _, _failing_uri, _error| {
        if let Some(tabs) = weak_tabs_for_error.upgrade() {
            if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                // Do not echo the failing URI: query strings may contain
                // one-time codes, session tokens, or other sensitive values.
                tab.load_failure = Some("No se pudo cargar la página.".to_string());
                tab.tab_page.set_loading(false);
            }
            refresh_active(
                id,
                &Rc::downgrade(&tabs),
                &active_for_error,
                &controls_for_error,
            );
        }
        false
    });

    let weak_tabs_for_process = Rc::downgrade(tabs);
    let active_for_process = Rc::clone(active_id);
    let controls_for_process = controls.clone();
    web_view.connect_web_process_terminated(move |_, _reason| {
        if let Some(tabs) = weak_tabs_for_process.upgrade() {
            if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                // Keep engine-specific termination details out of the UI.
                tab.process_failure = Some("interrumpido".to_string());
                tab.tab_page.set_loading(false);
            }
            refresh_active(
                id,
                &Rc::downgrade(&tabs),
                &active_for_process,
                &controls_for_process,
            );
        }
    });

    let tab_page_ref = tab_page.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let active_for_title = Rc::clone(active_id);
    let controls_for_title = controls.clone();
    let weak_tab_view_for_title = tab_view.downgrade();
    web_view.connect_title_notify(move |view| {
        let value = view
            .title()
            .map(|value| value.to_string())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| START_TITLE.to_string());
        let display_title = if is_private {
            format!("Incógnito · {value}")
        } else {
            value
        };
        if let Some(tab_page) = tab_page_ref.upgrade() {
            tab_page.set_title(&display_title);
        }
        if let Some(tab_view) = weak_tab_view_for_title.upgrade() {
            CUSTOM_TAB_STRIP.with(|stored| {
                if let Some(strip) = stored.borrow().as_ref().and_then(|weak| weak.upgrade()) {
                    refresh_custom_tab_strip(&tab_view, &strip);
                }
            });
        }
        refresh_active(id, &weak_tabs, &active_for_title, &controls_for_title);
    });

    let weak_tab_view_for_favicon = tab_view.downgrade();
    web_view.connect_favicon_notify(move |_| {
        if let Some(tab_view) = weak_tab_view_for_favicon.upgrade() {
            CUSTOM_TAB_STRIP.with(|stored| {
                if let Some(strip) = stored.borrow().as_ref().and_then(|weak| weak.upgrade()) {
                    refresh_custom_tab_strip(&tab_view, &strip);
                }
            });
        }
    });

    // Pages may request their own closure through window.close().
    let weak_tab_view_for_close = tab_view.downgrade();
    let weak_page_for_close = page.downgrade();
    web_view.connect_close(move |_| {
        if let (Some(tab_view), Some(page)) = (
            weak_tab_view_for_close.upgrade(),
            weak_page_for_close.upgrade(),
        ) {
            close_tab(&tab_view, &page);
        }
    });

    // A page may request a related browsing context via target=_blank/window.open().
    let weak_tab_view_for_create = tab_view.downgrade();
    let weak_tabs_for_create = Rc::downgrade(tabs);
    let session_for_create = session.clone();
    let settings_for_create = Rc::clone(settings);
    let web_context_for_create = web_context.clone();
    let permission_manager_for_create = Rc::clone(permission_manager);
    let threat_runtime_for_create = Rc::clone(threat_runtime);
    let active_for_create = Rc::clone(active_id);
    let next_for_create = Rc::clone(next_id);
    let controls_for_create = controls.clone();
    let history_for_create = history.cloned();
    let history_list_for_create = history_list.downgrade();
    web_view.connect_create(move |source_view, navigation_action| {
        if !navigation_action.is_user_gesture() {
            return None;
        }

        let (Some(tab_view), Some(tabs), Some(history_list)) = (
            weak_tab_view_for_create.upgrade(),
            weak_tabs_for_create.upgrade(),
            history_list_for_create.upgrade(),
        ) else {
            return None;
        };

        let popup = append_tab(
            &TabCreationContext {
                tab_view: &tab_view,
                tabs: &tabs,
                settings: &settings_for_create,
                session: &session_for_create,
                web_context: &web_context_for_create,
                permission_manager: &permission_manager_for_create,
                threat_runtime: &threat_runtime_for_create,
                active_id: &active_for_create,
                next_id: &next_for_create,
                controls: &controls_for_create,
                history: history_for_create.as_ref(),
                history_list: &history_list,
            },
            TabOpenOptions {
                related_source: Some(source_view),
                defer_presentation: true,
            },
        );

        let weak_page = popup.1;
        let popup_view = popup.0;
        let weak_tab_view = tab_view.downgrade();
        popup_view.connect_ready_to_show(move |_| {
            let (Some(page), Some(tab_view)) = (weak_page.upgrade(), weak_tab_view.upgrade())
            else {
                return;
            };
            page.set_visible(true);
            let tab_page = tab_view.page(&page);
            tab_view.set_selected_page(&tab_page);
        });
        Some(popup_view.upcast())
    });

    refresh_active(id, &Rc::downgrade(tabs), active_id, controls);
    (web_view, page.downgrade())
}

pub(crate) fn add_search_provider_option(
    provider: navigation::SearchProvider,
    menu: &gtk::Box,
    settings: &Rc<RefCell<settings::BrowserSettings>>,
    status: &gtk::Label,
) -> gtk::Button {
    let option = gtk::Button::with_label(&provider.name);
    option.set_halign(gtk::Align::Fill);
    option.set_hexpand(true);

    let settings_for_click = Rc::clone(settings);
    let status_for_click = status.downgrade();
    let provider_for_click = provider.clone();
    option.connect_clicked(move |_| {
        let Some(status) = status_for_click.upgrade() else {
            return;
        };
        let previous = settings_for_click.borrow().clone();
        if previous.search_provider.id == provider_for_click.id {
            return;
        }

        settings_for_click.borrow_mut().search_provider = provider_for_click.clone();
        let save_result = { settings_for_click.borrow().save() };
        if let Err(error) = save_result {
            *settings_for_click.borrow_mut() = previous;
            status.set_text(&format!("No se pudo guardar el buscador: {error}"));
            return;
        }

        refresh_search_provider_buttons(&provider_for_click);
        status.set_text(&format!("Buscador cambiado a {}", provider_for_click.name));
    });
    menu.append(&option);
    option
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)] // El binario conserva main al final; los tests verifican funciones auxiliares anteriores.
mod permission_tests {
    use super::{permission_label, permission_origin};

    #[test]
    fn known_permission_types_have_specific_prompts() {
        assert_eq!(
            permission_label("WebKitGeolocationPermissionRequest"),
            Some("tu ubicación")
        );
        assert_eq!(
            permission_label("WebKitUserMediaPermissionRequest"),
            Some("tu cámara o micrófono")
        );
        assert_eq!(
            permission_label("WebKitNotificationPermissionRequest"),
            Some("mostrar notificaciones")
        );
        assert_eq!(
            permission_label("WebKitFullscreenPermissionRequest"),
            Some("usar pantalla completa")
        );
    }

    #[test]
    fn unsupported_permission_types_are_not_approvable_by_default() {
        assert_eq!(permission_label("WebKitFuturePermissionRequest"), None);
        assert_eq!(permission_label("FutureGeolocationPermissionRequest"), None);
        assert_eq!(
            permission_label("WebKitGeolocationPermissionRequestV2"),
            None
        );
        assert_eq!(
            permission_label("NotWebKitNotificationPermissionRequest"),
            None
        );
        assert_eq!(permission_label("WebKitDeviceInfoPermissionRequest"), None);
        assert_eq!(
            permission_label("WebKitWebsiteDataAccessPermissionRequest"),
            None
        );
        assert_eq!(
            permission_label("WebKitMediaKeySystemPermissionRequest"),
            None
        );
        assert_eq!(permission_label("WebKitXRPermissionRequest"), None);
    }

    #[test]
    fn permission_prompt_shows_scheme_and_non_default_port() {
        assert_eq!(
            permission_origin(Some("http://example.com:8080/path")),
            "http://example.com:8080"
        );
        assert_eq!(
            permission_origin(Some("https://example.com/path")),
            "https://example.com"
        );
    }

    #[test]
    fn invalid_and_non_web_permission_origins_are_not_displayed_as_trusted() {
        assert_eq!(
            permission_origin(Some("file:///tmp/example")),
            "origen desconocido"
        );
        assert_eq!(permission_origin(Some("not a url")), "origen desconocido");
        assert_eq!(permission_origin(None), "origen desconocido");
    }
}

fn main() -> gtk::glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::HANDLES_OPEN)
        .build();
    let controller: Rc<RefCell<Option<BrowserController>>> = Rc::new(RefCell::new(None));

    app.connect_startup(|_| {
        if let Err(error) = adw::init() {
            eprintln!("No se pudo inicializar libadwaita: {error}");
        } else {
            // Use libadwaita's supported API instead of the deprecated
            // GtkSettings:gtk-application-prefer-dark-theme setting.
            // The persisted preference is applied after loading BrowserSettings.
        }
        if let Some(display) = gtk::gdk::Display::default() {
            let icon_theme = gtk::IconTheme::for_display(&display);
            icon_theme.add_search_path(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/data/icons/hicolor/scalable/apps"
            ));
        }
    });

    {
        let controller = Rc::clone(&controller);
        app.connect_open(move |app, files, _hint| {
            // Validate every incoming URI before activating the application. An
            // unsupported or malformed request must not open an empty window.
            let urls: Vec<_> = files
                .iter()
                .filter_map(|file| {
                    let uri = file.uri();
                    navigation::parse_external_uri(uri.as_str()).ok()
                })
                .collect();
            if urls.is_empty() {
                return;
            }

            if controller.borrow().is_none() {
                app.activate();
            }
            let browser_ref = controller.borrow();
            let Some(browser) = browser_ref.as_ref() else {
                return;
            };
            for (index, url) in urls.iter().enumerate() {
                browser.open_external_url(url, index == 0);
            }
        });
    }

    {
        let controller = Rc::clone(&controller);
        app.connect_activate(move |app| {
            if let Some(browser) = controller.borrow().as_ref() {
                browser.window.present();
                return;
            }
        let session = match profile::create_persistent_session() {
            Ok(session) => session,
            Err(error) => {
                show_alert(
                    None,
                    "No se pudo preparar el perfil del navegador",
                    &error,
                );
                return;
            }
        };
        // Antes de crear la barra de marcadores, que consulta estos iconos.
        if let Some(data) = session.website_data_manager() {
            data.set_favicons_enabled(true);
            FAVICONS.with(|stored| *stored.borrow_mut() = data.favicon_database());
        }
        let web_context = match webkit6::WebContext::default() {
            Some(context) => context,
            None => {
                show_alert(
                    None,
                    "No se pudo obtener el contexto web de WebKit",
                    "WebKit no proporcionó su contexto predeterminado. No se crearán pestañas con contextos distintos.",
                );
                return;
            }
        };
        let permission_manager = match profile::permission_store_path()
            .and_then(PermissionManager::open)
        {
            Ok(manager) => Rc::new(RefCell::new(manager)),
            Err(error) => {
                show_alert(
                    None,
                    "No se pudo cargar la política de permisos",
                    &format!("{error}. El archivo se conserva sin sobrescribirlo; no se iniciará el navegador con una política vacía."),
                );
                return;
            }
        };
        let threat_runtime = start_threat_runtime();

        // WebKit needs notification decisions before each new web process starts.
        // The manager has already validated the persisted document; temporary tab
        // overrides are intentionally excluded because this API is process-scoped.
        let manager_for_notifications = Rc::clone(&permission_manager);
        web_context.connect_initialize_notification_permissions(move |context| {
            let (allowed_uris, disallowed_uris) = {
                let manager = manager_for_notifications.borrow();
                manager.document().notification_origins()
            };
            let allowed: Vec<_> = allowed_uris.iter()
                .map(|uri| webkit6::SecurityOrigin::for_uri(uri))
                .collect();
            let disallowed: Vec<_> = disallowed_uris.iter()
                .map(|uri| webkit6::SecurityOrigin::for_uri(uri))
                .collect();

            let allowed_refs: Vec<&webkit6::SecurityOrigin> = allowed.iter().collect();
            let disallowed_refs: Vec<&webkit6::SecurityOrigin> = disallowed.iter().collect();
            context.initialize_notification_permissions(&allowed_refs, &disallowed_refs);
        });

        let settings_result = settings::BrowserSettings::load();
        let settings_error = settings_result.as_ref().err().cloned();
        let settings = Rc::new(RefCell::new(settings_result.unwrap_or_default()));
        let light_style_for_settings = gtk::CssProvider::new();
        light_style_for_settings.load_from_data(include_str!("../assets/kalsit-light.css"));
        adw::StyleManager::default().set_color_scheme(match settings.borrow().color_scheme {
            settings::ColorScheme::System => adw::ColorScheme::Default,
            settings::ColorScheme::Light => adw::ColorScheme::ForceLight,
            settings::ColorScheme::Dark => adw::ColorScheme::ForceDark,
        });
        let tabs: Tabs = Rc::new(RefCell::new(HashMap::new()));
        let active_id = Rc::new(Cell::new(0_u32));
        let next_id = Rc::new(Cell::new(1_u32));
        let history_store = VisitHistory::load(30).unwrap_or_else(|error| {
            eprintln!("No se pudo cargar el historial guardado; se conserva el archivo existente: {error}");
            VisitHistory::new(30)
        });
        let history = Rc::new(RefCell::new(history_store));
        let bookmarks = Rc::new(RefCell::new(bookmarks::BookmarkStore::load().ok()));

        let home = icon_button("go-home-symbolic", "Inicio");
        let back = icon_button("go-previous-symbolic", "Atrás");
        let forward = icon_button("go-next-symbolic", "Adelante");
        let reload = icon_button("view-refresh-symbolic", "Recargar");
        let stop = icon_button("process-stop-symbolic", "Detener");
        let history_button = gtk::Button::new();
        let history_content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        history_content.set_margin_top(5);
        history_content.set_margin_bottom(5);
        history_content.set_margin_start(8);
        history_content.set_margin_end(8);
        let history_icon = gtk::Image::from_icon_name("document-open-recent-symbolic");
        history_icon.set_pixel_size(18);
        let history_label = gtk::Label::new(Some("Historial"));
        history_label.set_xalign(0.0);
        history_label.set_hexpand(true);
        let history_shortcut = gtk::Label::new(Some("Ctrl+H"));
        history_shortcut.add_css_class("dim-label");
        history_content.append(&history_icon);
        history_content.append(&history_label);
        history_content.append(&history_shortcut);
        history_button.set_child(Some(&history_content));
        history_button.add_css_class("flat");
        history_button.add_css_class("kalsit-menu-item");
        let downloads_button = gtk::Button::new();
        let downloads_indicator = gtk::Spinner::new();
        downloads_indicator.stop();
        let downloads_label = gtk::Label::new(Some("Descargas"));
        downloads_label.set_xalign(0.0);
        downloads_label.set_hexpand(true);
        let downloads_content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        downloads_content.set_margin_top(5);
        downloads_content.set_margin_bottom(5);
        downloads_content.set_margin_start(8);
        downloads_content.set_margin_end(8);
        let downloads_icon = gtk::Image::from_icon_name("folder-download-symbolic");
        downloads_icon.set_pixel_size(18);
        let downloads_icon_slot = gtk::Overlay::new();
        downloads_icon_slot.set_child(Some(&downloads_icon));
        downloads_indicator.set_size_request(18, 18);
        downloads_icon_slot.add_overlay(&downloads_indicator);
        let downloads_shortcut = gtk::Label::new(Some("Ctrl+J"));
        downloads_shortcut.add_css_class("dim-label");
        downloads_content.append(&downloads_icon_slot);
        downloads_content.append(&downloads_label);
        downloads_content.append(&downloads_shortcut);
        downloads_button.set_child(Some(&downloads_content));
        downloads_button.add_css_class("flat");
        downloads_button.add_css_class("kalsit-menu-item");

        let downloads_status_button = gtk::Button::new();
        downloads_status_button.add_css_class("flat");
        downloads_status_button.add_css_class("kalsit-download-status");
        let downloads_status_content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        downloads_status_content.set_margin_start(8);
        downloads_status_content.set_margin_end(8);
        let downloads_status_spinner = gtk::Spinner::new();
        downloads_status_spinner.set_size_request(16, 16);
        downloads_status_spinner.stop();
        let downloads_status_label = gtk::Label::new(Some("Descargando"));
        downloads_status_content.append(&downloads_status_spinner);
        downloads_status_content.append(&downloads_status_label);
        downloads_status_button.set_child(Some(&downloads_status_content));
        downloads_status_button.set_tooltip_text(Some("Ver descargas"));
        downloads_status_button.set_visible(false);

        let downloads_toast = gtk::Popover::new();
        downloads_toast.add_css_class("kalsit-download-toast");
        let downloads_toast_content = gtk::Box::new(gtk::Orientation::Vertical, 4);
        downloads_toast_content.set_margin_top(10);
        downloads_toast_content.set_margin_bottom(10);
        downloads_toast_content.set_margin_start(12);
        downloads_toast_content.set_margin_end(12);
        let downloads_toast_title = gtk::Label::new(Some("Descarga lista"));
        downloads_toast_title.set_xalign(0.0);
        downloads_toast_title.add_css_class("heading");
        let downloads_toast_detail = gtk::Label::new(Some(""));
        downloads_toast_detail.set_xalign(0.0);
        downloads_toast_detail.set_wrap(true);
        downloads_toast_detail.set_max_width_chars(42);
        downloads_toast_content.append(&downloads_toast_title);
        downloads_toast_content.append(&downloads_toast_detail);
        downloads_toast.set_child(Some(&downloads_toast_content));
        downloads_toast.set_parent(&downloads_status_button);

        let downloads_popover = gtk::Popover::new();
        downloads_popover.add_css_class("kalsit-panel-popover");
        let downloads_list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        downloads_list.set_margin_top(8);
        downloads_list.set_margin_bottom(8);
        downloads_list.set_margin_start(8);
        downloads_list.set_margin_end(8);
        downloads_popover.set_child(Some(&downloads_list));
        downloads::attach(
            &session, &downloads_list, &downloads_indicator, &downloads_label,
            &downloads_status_button, &downloads_status_spinner, &downloads_status_label,
            &downloads_toast, &downloads_toast_title, &downloads_toast_detail,
        );
        let downloads_popover_for_status = downloads_popover.clone();
        downloads_status_button.connect_clicked(move |_| downloads_popover_for_status.popup());
        let history_popover = gtk::Popover::new();
        history_popover.add_css_class("kalsit-panel-popover");
        let (history_panel, history_search, history_list, history_clear) =
            panel_shell("Historial");
        history_popover.set_child(Some(&history_panel));

        let history_for_popover = Rc::clone(&history);
        let tabs_for_popover = Rc::downgrade(&tabs);
        let active_for_popover = Rc::clone(&active_id);
        let history_list_for_popover = history_list.downgrade();
        history_popover.connect_show(move |_| {
            if let (Some(list), Some(tabs)) =
                (history_list_for_popover.upgrade(), tabs_for_popover.upgrade())
            {
                refresh_history_list(
                    &list, &history_for_popover, &Rc::downgrade(&tabs), &active_for_popover,
                );
            }
        });
        let history_list_for_search = history_list.downgrade();
        let history_for_search = Rc::clone(&history);
        let tabs_for_search = Rc::downgrade(&tabs);
        let active_for_search = Rc::clone(&active_id);
        history_search.connect_changed(move |entry| {
            HISTORY_FILTER.with(|filter| *filter.borrow_mut() = entry.text().to_string());
            if let (Some(list), Some(tabs)) =
                (history_list_for_search.upgrade(), tabs_for_search.upgrade()) {
                refresh_history_list(
                    &list, &history_for_search, &Rc::downgrade(&tabs), &active_for_search,
                );
            }
        });
        let history_for_clear = Rc::clone(&history);
        let history_list_for_clear = history_list.downgrade();
        let tabs_for_clear = Rc::downgrade(&tabs);
        let active_for_clear = Rc::clone(&active_id);
        let history_parent = history_panel.downgrade();
        let history_search_for_clear = history_search.downgrade();
        history_clear.connect_clicked(move |_| {
            let parent = history_parent.upgrade()
                .and_then(|panel| panel.root())
                .and_then(|root| root.downcast::<gtk::Window>().ok());
            let history_for_confirm = Rc::clone(&history_for_clear);
            let list_for_confirm = history_list_for_clear.clone();
            let tabs_for_confirm = tabs_for_clear.clone();
            let active_for_confirm = Rc::clone(&active_for_clear);
            let search_for_confirm = history_search_for_clear.clone();
            let parent_for_error = parent.clone();
            choose_alert(
                parent.as_ref(),
                "¿Borrar todo el historial?",
                "Solo se vaciará la lista reciente de Kalsit. No se borrarán cookies, caché ni datos de sitios.",
                &["Cancelar", "Borrar"],
                0,
                move |response| {
                    if response != Ok(1) { return; }
                    if let Err(error) = history_for_confirm.borrow_mut().clear() {
                        if let Some(parent) = parent_for_error.as_ref() {
                            show_alert(Some(parent), "No se pudo borrar el historial guardado", &error);
                        }
                    }
                    HISTORY_FILTER.with(|filter| filter.borrow_mut().clear());
                    if let Some(search) = search_for_confirm.upgrade() {
                        search.set_text("");
                    }
                    if let (Some(list), Some(tabs)) =
                        (list_for_confirm.upgrade(), tabs_for_confirm.upgrade()) {
                        refresh_history_list(
                            &list, &history_for_confirm, &Rc::downgrade(&tabs), &active_for_confirm,
                        );
                    }
                },
            );
        });
        let bookmark_button = icon_button("star-new-symbolic", "Guardar esta página en marcadores");
        let address = gtk::Entry::new();
        gtk::prelude::EntryExt::set_alignment(&address, 0.0);
        address.add_css_class("kalsit-address");
        address.set_placeholder_text(Some("Buscar o escribir una dirección"));
        // Keep the omnibox close to the familiar proportions used by desktop browsers.
        // It should not consume every remaining pixel in the toolbar.
        address.set_width_chars(42);
        address.set_max_width_chars(52);
        address.set_hexpand(true);
        address.set_height_request(34);
        address.set_icon_from_icon_name(gtk::EntryIconPosition::Primary, Some("system-search-symbolic"));
        address.set_icon_from_icon_name(gtk::EntryIconPosition::Secondary, Some("star-new-symbolic"));
        let new_tab = gtk::Button::new();
        new_tab.set_child(Some(&gtk::Image::from_icon_name("list-add-symbolic")));
        new_tab.set_tooltip_text(Some("Nueva pestaña"));
        let status = gtk::Label::new(Some("Página de inicio"));
        status.add_css_class("kalsit-status");
        status.set_xalign(0.0);
        status.set_margin_start(8);
        status.set_margin_end(8);

        let tab_view = adw::TabView::new();
        tab_view.set_hexpand(true);
        tab_view.set_vexpand(true);
        let tab_strip = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        tab_strip.add_css_class("kalsit-tab-strip");
        tab_strip.set_homogeneous(true);
        let tab_strip_scroll = gtk::ScrolledWindow::new();
        tab_strip_scroll.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
        tab_strip_scroll.set_hexpand(false);
        tab_strip_scroll.set_propagate_natural_width(true);
        tab_strip_scroll.set_vexpand(false);
        tab_strip_scroll.add_css_class("kalsit-tab-strip-scroll");
        tab_strip_scroll.set_child(Some(&tab_strip));
        CUSTOM_TAB_STRIP.with(|stored| {
            let weak = gtk::glib::WeakRef::new();
            weak.set(Some(&tab_strip));
            *stored.borrow_mut() = Some(weak);
        });
        let strip_for_pages = tab_strip.downgrade();
        tab_view.connect_n_pages_notify(move |view| {
            if let Some(strip) = strip_for_pages.upgrade() {
                refresh_custom_tab_strip(view, &strip);
            }
        });
        let strip_for_selection = tab_strip.downgrade();
        tab_view.connect_selected_page_notify(move |view| {
            if let Some(strip) = strip_for_selection.upgrade() {
                refresh_custom_tab_strip(view, &strip);
            }
        });
        let controls = Controls::new(&address, &status, &back, &forward, &reload, &stop, &home);

        let toolbar = ui::toolbar::build(&back, &forward, &reload, &home, &address);
        // Window-width adaptation is attached to libadwaita breakpoints below.
        // History and downloads live in the main application menu, not the always-visible toolbar.

        let search_menu_button = gtk::MenuButton::new();
        let search_provider_content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        search_provider_content.append(&search_provider_icon(&settings.borrow().search_provider.id));
        search_provider_content.append(&gtk::Label::new(Some(&format!(
            "Buscador: {}", settings.borrow().search_provider.name
        ))));
        search_provider_content.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
        search_menu_button.set_child(Some(&search_provider_content));
        register_search_provider_button(&search_menu_button);
        search_menu_button.add_css_class("kalsit-menu-item");
        search_menu_button.add_css_class("kalsit-menu-provider");
        search_menu_button.set_tooltip_text(Some("Cambiar buscador"));
        let search_popover = gtk::Popover::new();
        let search_options = gtk::Box::new(gtk::Orientation::Vertical, 4);
        search_options.set_margin_top(8);
        search_options.set_margin_bottom(8);
        search_options.set_margin_start(8);
        search_options.set_margin_end(8);
        search_popover.set_child(Some(&search_options));
        search_menu_button.set_popover(Some(&search_popover));
        let providers = navigation::SearchProvider::built_in_providers();
        let mut search_provider_options: Vec<(gtk::Button, String)> = Vec::new();
        for provider in providers.iter().cloned() {
            let option = add_search_provider_option(
                provider.clone(), &search_options, &settings, &status,
            );
            search_provider_options.push((option, provider.name.to_lowercase()));
        }
        if !providers.iter().any(|provider| {
            provider.id == settings.borrow().search_provider.id
        }) {
            let provider = settings.borrow().search_provider.clone();
            let option = add_search_provider_option(
                provider.clone(), &search_options, &settings, &status,
            );
            search_provider_options.push((option, provider.name.to_lowercase()));
        }

        let bookmarks_button = gtk::Button::new();
        let bookmarks_content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        bookmarks_content.set_margin_top(1);
        bookmarks_content.set_margin_bottom(1);
        bookmarks_content.set_margin_start(8);
        bookmarks_content.set_margin_end(8);
        let bookmarks_icon = gtk::Image::from_icon_name("starred-symbolic");
        bookmarks_icon.set_pixel_size(18);
        bookmarks_content.append(&bookmarks_icon);
        let bookmarks_label = gtk::Label::new(Some("Marcadores"));
        bookmarks_label.set_xalign(0.0);
        bookmarks_label.set_hexpand(true);
        bookmarks_content.append(&bookmarks_label);
        let bookmarks_shortcut = gtk::Label::new(Some("Ctrl+Shift+O"));
        bookmarks_shortcut.add_css_class("dim-label");
        bookmarks_content.append(&bookmarks_shortcut);
        bookmarks_button.set_child(Some(&bookmarks_content));
        bookmarks_button.set_tooltip_text(Some("Administrar marcadores"));
        bookmarks_button.add_css_class("flat");
        bookmarks_button.add_css_class("kalsit-menu-item");
        let bookmarks_popover = gtk::Popover::new();
        bookmarks_popover.add_css_class("kalsit-panel-popover");
        let (bookmarks_panel, bookmarks_search, bookmarks_list, bookmarks_clear) =
            panel_shell("Marcadores");
        bookmarks_popover.set_child(Some(&bookmarks_panel));


        // Centro de protección por sitio. Solo la protección ya conectada
        // aparece como disponible; los motores futuros se muestran pendientes.
        let threat_button = gtk::MenuButton::new();
        threat_button.set_child(Some(&gtk::Image::from_icon_name("security-high-symbolic")));
        threat_button.set_tooltip_text(Some("Protección de Kalsit para este sitio"));
        threat_button.add_css_class("kalsit-menu-trigger");

        let threat_popover = gtk::Popover::new();
        threat_popover.add_css_class("kalsit-panel-popover");
        threat_popover.set_has_arrow(false);
        let threat_panel = gtk::Box::new(gtk::Orientation::Vertical, 8);
        threat_panel.set_margin_top(12);
        threat_panel.set_margin_bottom(12);
        threat_panel.set_margin_start(14);
        threat_panel.set_margin_end(14);
        threat_panel.set_width_request(310);

        let threat_heading = gtk::Label::new(Some("Protección de Kalsit"));
        threat_heading.set_xalign(0.0);
        threat_heading.add_css_class("heading");
        let threat_site = gtk::Label::new(Some("Sin sitio web activo"));
        threat_site.set_xalign(0.0);
        threat_site.set_ellipsize(gtk::pango::EllipsizeMode::End);
        threat_site.add_css_class("dim-label");
        let threat_status = gtk::Label::new(Some("Comprobando la lista local…"));
        threat_status.set_xalign(0.0);
        threat_status.set_wrap(true);
        threat_status.add_css_class("heading");
        let threat_updated = gtk::Label::new(Some("Última lista: no disponible"));
        threat_updated.set_xalign(0.0);
        threat_updated.add_css_class("dim-label");
        threat_panel.append(&threat_heading);
        threat_panel.append(&threat_site);
        threat_panel.append(&threat_status);
        threat_panel.append(&threat_updated);
        threat_panel.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

        let threat_protections_heading = gtk::Label::new(Some("Otras protecciones"));
        threat_protections_heading.set_xalign(0.0);
        threat_protections_heading.add_css_class("heading");
        threat_panel.append(&threat_protections_heading);

        let append_pending_protection = |label: &str, description: &str| {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let details = gtk::Box::new(gtk::Orientation::Vertical, 2);
            details.set_hexpand(true);
            let title = gtk::Label::new(Some(label));
            title.set_xalign(0.0);
            let subtitle = gtk::Label::new(Some(description));
            subtitle.set_xalign(0.0);
            subtitle.add_css_class("dim-label");
            subtitle.set_wrap(true);
            details.append(&title);
            details.append(&subtitle);
            let pending = gtk::Label::new(Some("Pendiente"));
            pending.add_css_class("dim-label");
            row.append(&details);
            row.append(&pending);
            threat_panel.append(&row);
        };
        append_pending_protection("Rastreadores", "Filtro aún no implementado");
        append_pending_protection("Anuncios", "Filtro aún no implementado");
        append_pending_protection("Cookies de terceros", "Política por sitio pendiente");
        append_pending_protection("Huella digital", "Mitigación pendiente de auditoría");
        append_pending_protection("Scripts", "Control granular pendiente");
        append_pending_protection("Conexiones HTTPS", "Política independiente pendiente");

        threat_popover.set_child(Some(&threat_panel));
        threat_button.set_popover(Some(&threat_popover));
        let runtime_for_threat_panel = Rc::clone(&threat_runtime);
        let tabs_for_threat_panel = Rc::clone(&tabs);
        let active_for_threat_panel = Rc::clone(&active_id);
        let site_for_threat_panel = threat_site.clone();
        let status_for_threat_panel = threat_status.clone();
        let updated_for_threat_panel = threat_updated.clone();
        threat_popover.connect_show(move |_| {
            refresh_threat_panel(
                &site_for_threat_panel,
                &status_for_threat_panel,
                &updated_for_threat_panel,
                &runtime_for_threat_panel,
                &tabs_for_threat_panel,
                &active_for_threat_panel,
            );
        });

        let menu_button = gtk::MenuButton::new();
        menu_button.set_child(Some(&gtk::Image::from_icon_name("open-menu-symbolic")));
        menu_button.set_tooltip_text(Some("Menú de Kalsit"));
        menu_button.add_css_class("kalsit-menu-trigger");

        // These popovers share the always-visible menu trigger as their anchor.
        history_popover.set_parent(&menu_button);
        downloads_popover.set_parent(&menu_button);
        bookmarks_popover.set_parent(&menu_button);

        // Menú principal de Kalsit inspirado en Chrome: una sola vista, acciones directas.
        let main_menu = gtk::Popover::new();
        main_menu.set_has_arrow(false);
        main_menu.add_css_class("kalsit-main-menu");

        let menu_content = gtk::Box::new(gtk::Orientation::Vertical, 5);
        menu_content.set_margin_top(10);
        menu_content.set_margin_bottom(10);
        menu_content.set_margin_start(10);
        menu_content.set_margin_end(10);
        menu_content.set_width_request(320);
        menu_content.add_css_class("kalsit-menu-content");

        let menu_search = gtk::Entry::new();
        menu_search.set_placeholder_text(Some("Buscar funciones y acciones"));
        menu_search.set_icon_from_icon_name(
            gtk::EntryIconPosition::Primary, Some("system-search-symbolic"),
        );
        menu_search.add_css_class("kalsit-menu-search");
        menu_content.append(&menu_search);

        let menu_tiles = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        menu_tiles.add_css_class("kalsit-menu-tiles");
        let make_menu_tile = |icon_name: &str, label: &str| {
            let button = gtk::Button::new();
            let content = gtk::Box::new(gtk::Orientation::Vertical, 5);
            content.set_halign(gtk::Align::Center);
            content.set_valign(gtk::Align::Center);
            let icon = gtk::Image::from_icon_name(icon_name);
            icon.set_pixel_size(22);
            let text = gtk::Label::new(Some(label));
            text.set_wrap(true);
            text.set_justify(gtk::Justification::Center);
            text.set_max_width_chars(12);
            text.add_css_class("kalsit-menu-tile-label");
            content.append(&icon);
            content.append(&text);
            button.set_child(Some(&content));
            button.set_hexpand(true);
            button.set_size_request(0, 88);
            button.add_css_class("kalsit-menu-tile");
            button
        };
        let menu_new_tab = make_menu_tile("tab-new-symbolic", "Nueva pestaña");
        let menu_new_window = make_menu_tile("window-new-symbolic", "Nueva ventana");
        let menu_incognito = make_menu_tile("security-high-symbolic", "Pestaña incógnito");
        menu_incognito.set_tooltip_text(Some("Abrir una pestaña con almacenamiento temporal aislado."));
        menu_tiles.append(&menu_new_tab);
        menu_tiles.append(&menu_new_window);
        menu_tiles.append(&menu_incognito);
        menu_content.append(&menu_tiles);

        let menu_rows = gtk::Box::new(gtk::Orientation::Vertical, 1);
        menu_rows.add_css_class("kalsit-menu-rows");
        let mut searchable_menu_buttons: Vec<(gtk::Button, String)> = Vec::new();
        let add_menu_row = |button: &gtk::Button, label: &str, rows: &gtk::Box,
                            searchable: &mut Vec<(gtk::Button, String)>| {
            button.set_hexpand(true);
            button.add_css_class("kalsit-menu-item");
            rows.append(button);
            searchable.push((button.clone(), label.to_lowercase()));
        };

        // Biblioteca
        let flat_row = |button: &gtk::Button, icon_name: &str, label: &str, shortcut: &str| {
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            content.set_margin_start(8);
            content.set_margin_end(8);
            let icon = gtk::Image::from_icon_name(icon_name);
            icon.set_pixel_size(16);
            let text = gtk::Label::new(Some(label));
            text.set_xalign(0.0);
            text.set_hexpand(true);
            content.append(&icon);
            content.append(&text);
            if !shortcut.is_empty() {
                let key = gtk::Label::new(Some(shortcut));
                key.add_css_class("dim-label");
                content.append(&key);
            }
            button.set_child(Some(&content));
            button.add_css_class("flat");
            button.add_css_class("kalsit-menu-item");
            button.set_hexpand(true);
        };
        flat_row(&history_button, "document-open-recent-symbolic", "Historial", "Ctrl+H");
        flat_row(&downloads_button, "folder-download-symbolic", "Descargas", "Ctrl+J");
        add_menu_row(&history_button, "Historial", &menu_rows, &mut searchable_menu_buttons);
        add_menu_row(&downloads_button, "Descargas", &menu_rows, &mut searchable_menu_buttons);
        add_menu_row(&bookmarks_button, "Marcadores y listas", &menu_rows, &mut searchable_menu_buttons);

        let menu_extensions = ui::menu::action_button("application-x-addon-symbolic", "Extensiones", "");
        menu_extensions.set_sensitive(false);
        menu_extensions.set_tooltip_text(Some("Las extensiones todavía no están disponibles."));
        add_menu_row(&menu_extensions, "Extensiones", &menu_rows, &mut searchable_menu_buttons);

        let menu_clear_data = ui::menu::action_button("edit-clear-symbolic", "Eliminar datos de navegación", "");
        add_menu_row(&menu_clear_data, "Eliminar datos de navegación", &menu_rows, &mut searchable_menu_buttons);

        menu_content.append(&menu_rows);
        let menu_rows_tools_separator = gtk::Separator::new(gtk::Orientation::Horizontal);
        menu_content.append(&menu_rows_tools_separator);

        // Herramientas y acciones de la página activa.
        let menu_tools = gtk::Box::new(gtk::Orientation::Vertical, 1);
        menu_tools.add_css_class("kalsit-menu-rows");
        let menu_zoom_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        menu_zoom_row.add_css_class("kalsit-zoom-row");
        let zoom_caption = gtk::Label::new(Some("Zoom"));
        zoom_caption.set_xalign(0.0);
        zoom_caption.set_hexpand(true);
        zoom_caption.add_css_class("kalsit-menu-row-caption");
        let menu_zoom_out = gtk::Button::with_label("−");
        menu_zoom_out.set_tooltip_text(Some("Reducir zoom"));
        let menu_zoom_label = gtk::Button::with_label("100%");
        menu_zoom_label.set_tooltip_text(Some("Restablecer zoom"));
        let menu_zoom_in = gtk::Button::with_label("+");
        menu_zoom_in.set_tooltip_text(Some("Aumentar zoom"));
        for button in [&menu_zoom_out, &menu_zoom_label, &menu_zoom_in] {
            button.add_css_class("kalsit-menu-zoom-button");
        }
        let menu_fullscreen = gtk::Button::new();
        menu_fullscreen.set_child(Some(&gtk::Image::from_icon_name("view-fullscreen-symbolic")));
        menu_fullscreen.set_tooltip_text(Some("Pantalla completa (F11)"));
        menu_fullscreen.add_css_class("flat");
        menu_fullscreen.add_css_class("kalsit-menu-zoom-button");
        menu_zoom_row.append(&zoom_caption);
        menu_zoom_row.append(&menu_zoom_out);
        menu_zoom_row.append(&menu_zoom_label);
        menu_zoom_row.append(&menu_zoom_in);
        menu_zoom_row.append(&menu_fullscreen);
        menu_tools.append(&menu_zoom_row);

        let menu_find = ui::menu::action_button("edit-find-symbolic", "Buscar en la página", "Ctrl+F");
        let menu_print = ui::menu::action_button("document-print-symbolic", "Imprimir", "Ctrl+P");
        let menu_save_page = ui::menu::action_button("document-save-as-symbolic", "Guardar página como…", "");
        let menu_copy_link = ui::menu::action_button("edit-copy-symbolic", "Copiar enlace", "");
        let menu_toggle_bookmarks =
            ui::menu::action_button("user-bookmarks-symbolic", "Mostrar/ocultar barra de marcadores", "Ctrl+Shift+B");
        add_menu_row(&menu_find, "Buscar en la página", &menu_tools, &mut searchable_menu_buttons);
        add_menu_row(&menu_print, "Imprimir", &menu_tools, &mut searchable_menu_buttons);
        add_menu_row(&menu_save_page, "Guardar página como", &menu_tools, &mut searchable_menu_buttons);
        add_menu_row(&menu_copy_link, "Copiar enlace", &menu_tools, &mut searchable_menu_buttons);
        add_menu_row(&menu_toggle_bookmarks, "Mostrar u ocultar barra de marcadores", &menu_tools, &mut searchable_menu_buttons);

        search_menu_button.set_hexpand(true);
        menu_tools.append(&search_menu_button);
        menu_content.append(&menu_tools);
        let menu_tools_footer_separator = gtk::Separator::new(gtk::Orientation::Horizontal);
        menu_content.append(&menu_tools_footer_separator);

        let menu_footer = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        menu_footer.add_css_class("kalsit-menu-footer");
        let menu_settings = ui::menu::action_button("emblem-system-symbolic", "Configuración", "");
        let menu_about = ui::menu::action_button("help-about-symbolic", "Acerca de Kalsit", "");
        let menu_quit = ui::menu::action_button("application-exit-symbolic", "Salir", "Ctrl+Q");
        for button in [&menu_settings, &menu_about, &menu_quit] {
            button.set_hexpand(true);
            menu_footer.append(button);
        }
        menu_content.append(&menu_footer);

        // El filtro contempla las acciones, secciones y accesos del menú.
        let searchable_for_filter = searchable_menu_buttons.clone();
        let menu_new_tab_for_filter = menu_new_tab.clone();
        let menu_new_window_for_filter = menu_new_window.clone();
        let menu_incognito_for_filter = menu_incognito.clone();
        let menu_tiles_for_filter = menu_tiles.clone();
        let menu_rows_for_filter = menu_rows.clone();
        let menu_tools_for_filter = menu_tools.clone();
        let menu_zoom_row_for_filter = menu_zoom_row.clone();
        let menu_footer_for_filter = menu_footer.clone();
        let menu_settings_for_filter = menu_settings.clone();
        let menu_about_for_filter = menu_about.clone();
        let menu_quit_for_filter = menu_quit.clone();
        let rows_tools_separator_for_filter = menu_rows_tools_separator.clone();
        let tools_footer_separator_for_filter = menu_tools_footer_separator.clone();
        let search_provider_for_filter = search_menu_button.clone();
        let provider_options_for_filter = search_provider_options.clone();
        menu_search.connect_changed(move |entry| {
            let query = entry.text().trim().to_lowercase();
            for (button, label) in &searchable_for_filter {
                button.set_visible(query.is_empty() || label.contains(&query));
            }

            let show_new_tab = query.is_empty() || "nueva pestaña".contains(&query);
            let show_new_window = query.is_empty() || "nueva ventana".contains(&query);
            let show_incognito = query.is_empty() || "incógnito pestaña privada".contains(&query);
            menu_new_tab_for_filter.set_visible(show_new_tab);
            menu_new_window_for_filter.set_visible(show_new_window);
            menu_incognito_for_filter.set_visible(show_incognito);
            menu_tiles_for_filter.set_visible(show_new_tab || show_new_window || show_incognito);

            let show_library = query.is_empty()
                || ["historial", "descargas", "marcadores y listas", "extensiones",
                    "eliminar datos de navegación"]
                    .iter().any(|label| label.contains(&query));
            let show_zoom = query.is_empty()
                || ["zoom", "pantalla completa", "aumentar zoom", "reducir zoom",
                    "restablecer zoom", "100%"]
                    .iter().any(|label| label.contains(&query));
            let show_provider = query.is_empty()
                || "buscador motor de búsqueda".contains(&query);
            let show_tools = query.is_empty()
                || show_zoom
                || show_provider
                || ["buscar en la página", "imprimir", "guardar página como",
                    "copiar enlace", "mostrar u ocultar barra de marcadores"]
                    .iter().any(|label| label.contains(&query));
            let show_settings = query.is_empty()
                || ["configuración", "ajustes", "preferencias"].iter().any(|label| label.contains(&query));
            let show_about = query.is_empty()
                || ["acerca de kalsit", "ayuda", "información"].iter().any(|label| label.contains(&query));
            let show_quit = query.is_empty()
                || ["salir", "cerrar navegador"].iter().any(|label| label.contains(&query));

            menu_rows_for_filter.set_visible(show_library);
            menu_zoom_row_for_filter.set_visible(show_zoom);
            menu_tools_for_filter.set_visible(show_tools);
            search_provider_for_filter.set_visible(show_provider);
            for (button, name) in &provider_options_for_filter {
                button.set_visible(query.is_empty() || name.contains(&query));
            }
            menu_settings_for_filter.set_visible(show_settings);
            menu_about_for_filter.set_visible(show_about);
            menu_quit_for_filter.set_visible(show_quit);
            menu_footer_for_filter.set_visible(show_settings || show_about || show_quit);

            rows_tools_separator_for_filter.set_visible(show_library && show_tools);
            tools_footer_separator_for_filter.set_visible(show_tools && (show_settings || show_about || show_quit));
        });

        main_menu.set_child(Some(&menu_content));
        menu_button.set_popover(Some(&main_menu));
        toolbar.append(&downloads_status_button);
        toolbar.append(&threat_button);
        toolbar.append(&menu_button);

        let find_popover = gtk::Popover::new();
        find_popover.add_css_class("kalsit-find-popover");
        let find_content = gtk::Box::new(gtk::Orientation::Horizontal, 5);
        find_content.set_margin_top(8);
        find_content.set_margin_bottom(8);
        find_content.set_margin_start(8);
        find_content.set_margin_end(8);
        let find_entry = gtk::Entry::new();
        find_entry.set_placeholder_text(Some("Buscar en la página"));
        find_entry.set_hexpand(true);
        let find_previous = gtk::Button::new();
        find_previous.set_child(Some(&gtk::Image::from_icon_name("go-up-symbolic")));
        find_previous.set_tooltip_text(Some("Resultado anterior"));
        let find_next = gtk::Button::new();
        find_next.set_child(Some(&gtk::Image::from_icon_name("go-down-symbolic")));
        find_next.set_tooltip_text(Some("Resultado siguiente"));
        let find_close = gtk::Button::new();
        find_close.set_child(Some(&gtk::Image::from_icon_name("window-close-symbolic")));
        find_close.set_tooltip_text(Some("Cerrar búsqueda"));
        for button in [&find_previous, &find_next, &find_close] {
            button.add_css_class("flat");
        }
        find_content.append(&find_entry);
        find_content.append(&find_previous);
        find_content.append(&find_next);
        find_content.append(&find_close);
        find_popover.set_child(Some(&find_content));
        find_popover.set_parent(&menu_button);
        let tabs_for_find_closed = Rc::clone(&tabs);
        let active_for_find_closed = Rc::clone(&active_id);
        find_popover.connect_closed(move |_| {
            if let Some(view) = active_view(&tabs_for_find_closed, &active_for_find_closed) {
                if let Some(controller) = view.find_controller() { controller.search_finish(); }
            }
        });

        let menu_for_history_row = main_menu.downgrade();
        let history_popover_for_row = history_popover.clone();
        history_button.connect_clicked(move |_| {
            if let Some(menu) = menu_for_history_row.upgrade() {
                menu.popdown();
            }
            history_popover_for_row.popup();
        });
        let menu_for_downloads_row = main_menu.downgrade();
        let downloads_popover_for_row = downloads_popover.clone();
        downloads_button.connect_clicked(move |_| {
            if let Some(menu) = menu_for_downloads_row.upgrade() {
                menu.popdown();
            }
            downloads_popover_for_row.popup();
        });
        let menu_for_bookmarks_row = main_menu.downgrade();
        let bookmarks_popover_for_row = bookmarks_popover.clone();
        bookmarks_button.connect_clicked(move |_| {
            if let Some(menu) = menu_for_bookmarks_row.upgrade() {
                menu.popdown();
            }
            bookmarks_popover_for_row.popup();
        });

        let bookmark_bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        bookmark_bar.add_css_class("kalsit-bookmark-bar");
        refresh_bookmark_bar(&bookmark_bar, &bookmarks, &tabs, &active_id);
        refresh_bookmark_manager(
            &bookmarks_list, &bookmarks, &tabs, &active_id, &bookmark_bar, &bookmarks_search,
        );

        let bookmarks_list_for_popover = bookmarks_list.downgrade();
        let bookmarks_for_panel = Rc::clone(&bookmarks);
        let tabs_for_panel = tabs.clone();
        let active_for_panel = Rc::clone(&active_id);
        let bar_for_panel = bookmark_bar.clone();
        let search_for_panel = bookmarks_search.clone();
        bookmarks_popover.connect_show(move |_| {
            if let Some(list) = bookmarks_list_for_popover.upgrade() {
                refresh_bookmark_manager(
                    &list, &bookmarks_for_panel, &tabs_for_panel,
                    &active_for_panel, &bar_for_panel, &search_for_panel,
                );
            }
        });
        let list_for_search = bookmarks_list.downgrade();
        let store_for_search = Rc::clone(&bookmarks);
        let tabs_for_search = tabs.clone();
        let active_for_search = Rc::clone(&active_id);
        let bar_for_search = bookmark_bar.clone();
        let search_for_search = bookmarks_search.clone();
        bookmarks_search.connect_changed(move |_| {
            if let Some(list) = list_for_search.upgrade() {
                refresh_bookmark_manager(
                    &list, &store_for_search, &tabs_for_search, &active_for_search,
                    &bar_for_search, &search_for_search,
                );
            }
        });
        let store_for_clear = Rc::clone(&bookmarks);
        let list_for_clear = bookmarks_list.downgrade();
        let tabs_for_clear = tabs.clone();
        let active_for_clear = Rc::clone(&active_id);
        let bar_for_clear = bookmark_bar.clone();
        let search_for_clear = bookmarks_search.clone();
        let panel_for_clear = bookmarks_panel.downgrade();
        bookmarks_clear.connect_clicked(move |_| {
            let parent = panel_for_clear.upgrade()
                .and_then(|panel| panel.root())
                .and_then(|root| root.downcast::<gtk::Window>().ok());
            let store_for_confirm = Rc::clone(&store_for_clear);
            let list_for_confirm = list_for_clear.clone();
            let tabs_for_confirm = tabs_for_clear.clone();
            let active_for_confirm = Rc::clone(&active_for_clear);
            let bar_for_confirm = bar_for_clear.clone();
            let search_for_confirm = search_for_clear.clone();
            choose_alert(
                parent.as_ref(),
                "¿Borrar todos los marcadores?",
                "Se quitarán los marcadores guardados. Los archivos y datos de los sitios no se modificarán.",
                &["Cancelar", "Borrar"],
                0,
                move |response| {
                    if response != Ok(1) { return; }
                    let clear_result = match store_for_confirm.borrow_mut().as_mut() {
                        Some(store) => store.clear(),
                        None => Err("No se pudo cargar el almacén de marcadores.".to_string()),
                    };
                    if let Err(error) = clear_result {
                        show_alert(None, "No se pudieron borrar los marcadores", &error);
                        return;
                    }
                    if let Some(list) = list_for_confirm.upgrade() {
                        refresh_bookmark_manager(
                            &list, &store_for_confirm, &tabs_for_confirm,
                            &active_for_confirm, &bar_for_confirm, &search_for_confirm,
                        );
                    }
                    refresh_bookmark_bar(
                        &bar_for_confirm, &store_for_confirm, &tabs_for_confirm, &active_for_confirm,
                    );
                },
            );
        });

        let bookmark_button_for_icon = bookmark_button.clone();
        address.connect_icon_press(move |_entry, position| {
            if position == gtk::EntryIconPosition::Secondary {
                bookmark_button_for_icon.emit_clicked();
            }
        });

        let bookmarks_for_button = Rc::clone(&bookmarks);
        let tabs_for_bookmark_button = Rc::clone(&tabs);
        let active_for_bookmark_button = Rc::clone(&active_id);
        let bookmark_bar_for_button = bookmark_bar.clone();
        let bookmarks_list_for_button = bookmarks_list.clone();
        let bookmarks_search_for_button = bookmarks_search.clone();
        let status_for_bookmark_button = status.downgrade();
        bookmark_button.connect_clicked(move |_| {
            let current = tabs_for_bookmark_button.borrow().get(&active_for_bookmark_button.get())
                .map(|tab| (tab.web_view.clone(), tab.stack.clone()));
            let Some((view, _stack)) = current else { return };
            let Some(uri) = view.uri().map(|uri| uri.to_string()) else {
                if let Some(status) = status_for_bookmark_button.upgrade() { status.set_text("No hay una página web que guardar."); }
                return;
            };
            let title = view.title().map(|title| title.to_string())
                .filter(|title| !title.trim().is_empty()).unwrap_or_else(|| uri.clone());
            let result = bookmarks_for_button.borrow_mut().as_mut()
                .ok_or_else(|| "No se pudo cargar el almacén de marcadores.".to_string())
                .and_then(|store| store.add(&title, &uri));
            if let Some(status) = status_for_bookmark_button.upgrade() {
                match result {
                    Ok(()) => status.set_text("Página guardada en marcadores."),
                    Err(error) => status.set_text(&format!("No se pudo guardar el marcador: {error}")),
                }
            }
            refresh_bookmark_bar(&bookmark_bar_for_button, &bookmarks_for_button,
                &tabs_for_bookmark_button, &active_for_bookmark_button);
            refresh_bookmark_manager(&bookmarks_list_for_button, &bookmarks_for_button,
                &tabs_for_bookmark_button, &active_for_bookmark_button, &bookmark_bar_for_button,
                &bookmarks_search_for_button);
        });

        let tabs_for_address = Rc::clone(&tabs);
        let active_for_address = Rc::clone(&active_id);
        let settings_for_address = Rc::clone(&settings);
        let status_for_address = status.downgrade();
        address.connect_activate(move |entry| {
            let input = entry.text().to_string();
            let provider = settings_for_address.borrow().search_provider.clone();
            match navigation::resolve_input_with_provider(&input, &provider) {
                Ok(target) => {
                    let url = match target {
                        NavigationTarget::Url(url) | NavigationTarget::Search(url) => url,
                    };
                    if let Some(tabs) = tabs_for_address.borrow().get(&active_for_address.get()) {
                        tabs.stack.set_visible_child_name("web");
                        tabs.web_view.load_uri(url.as_str());
                    }
                }
                Err(error) => {
                    if let Some(status) = status_for_address.upgrade() {
                        status.set_text(&error.to_string());
                    }
                }
            }
        });

        let tabs_for_back = Rc::clone(&tabs);
        let active_for_back = Rc::clone(&active_id);
        back.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_back, &active_for_back) {
                if view.can_go_back() { view.go_back(); }
            }
        });
        let tabs_for_forward = Rc::clone(&tabs);
        let active_for_forward = Rc::clone(&active_id);
        forward.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_forward, &active_for_forward) {
                if view.can_go_forward() { view.go_forward(); }
            }
        });
        let tabs_for_reload = Rc::clone(&tabs);
        let active_for_reload = Rc::clone(&active_id);
        reload.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_reload, &active_for_reload) {
                view.reload();
            }
        });
        let tabs_for_stop = Rc::clone(&tabs);
        let active_for_stop = Rc::clone(&active_id);
        stop.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_stop, &active_for_stop) {
                view.stop_loading();
            }
        });
        let tabs_for_home = Rc::clone(&tabs);
        let active_for_home = Rc::clone(&active_id);
        let controls_for_home = controls.clone();
        home.connect_clicked(move |_| {
            let current = tabs_for_home.borrow().get(&active_for_home.get()).map(|tab| {
                (tab.web_view.clone(), tab.stack.clone())
            });
            if let Some((view, stack)) = current {
                view.stop_loading();
                stack.set_visible_child_name("start");
                refresh_active(
                    active_for_home.get(),
                    &Rc::downgrade(&tabs_for_home),
                    &active_for_home,
                    &controls_for_home,
                );
            }
        });

        let tab_view_for_new_tab = tab_view.clone();
        let tabs_for_new_tab = Rc::clone(&tabs);
        let session_for_new_tab = session.clone();
        let settings_for_new_tab = Rc::clone(&settings);
        let context_for_new_tab = web_context.clone();
        let permissions_for_new_tab = Rc::clone(&permission_manager);
        let threat_runtime_for_new_tab = Rc::clone(&threat_runtime);
        let active_for_new_tab = Rc::clone(&active_id);
        let next_for_new_tab = Rc::clone(&next_id);
        let controls_for_new_tab = controls.clone();
        let history_for_new_tab = Rc::clone(&history);
        let history_list_for_new_tab = history_list.clone();
        new_tab.connect_clicked(move |_| {
            append_tab(
            &TabCreationContext {
                tab_view: &tab_view_for_new_tab,
                tabs: &tabs_for_new_tab,
                settings: &settings_for_new_tab,
                session: &session_for_new_tab,
                web_context: &context_for_new_tab,
                permission_manager: &permissions_for_new_tab,
                threat_runtime: &threat_runtime_for_new_tab,
                active_id: &active_for_new_tab,
                next_id: &next_for_new_tab,
                controls: &controls_for_new_tab,
                history: Some(&history_for_new_tab),
                history_list: &history_list_for_new_tab,
            },
            TabOpenOptions {
                related_source: None,
                defer_presentation: false,
            },
        );
        });

        let tab_view_for_menu = tab_view.clone();
        let tabs_for_menu = Rc::clone(&tabs);
        let session_for_menu = session.clone();
        let settings_for_menu = Rc::clone(&settings);
        let context_for_menu = web_context.clone();
        let permissions_for_menu = Rc::clone(&permission_manager);
        let threat_runtime_for_menu = Rc::clone(&threat_runtime);
        let active_for_menu = Rc::clone(&active_id);
        let next_for_menu = Rc::clone(&next_id);
        let controls_for_menu = controls.clone();
        let history_for_menu = Rc::clone(&history);
        let history_list_for_menu = history_list.clone();
        let menu_popover_for_new_tab = main_menu.clone();
        menu_new_tab.connect_clicked(move |_| {
            append_tab(
            &TabCreationContext {
                tab_view: &tab_view_for_menu,
                tabs: &tabs_for_menu,
                settings: &settings_for_menu,
                session: &session_for_menu,
                web_context: &context_for_menu,
                permission_manager: &permissions_for_menu,
                threat_runtime: &threat_runtime_for_menu,
                active_id: &active_for_menu,
                next_id: &next_for_menu,
                controls: &controls_for_menu,
                history: Some(&history_for_menu),
                history_list: &history_list_for_menu,
            },
            TabOpenOptions {
                related_source: None,
                defer_presentation: false,
            },
        );
            menu_popover_for_new_tab.popdown();
        });

        let app_for_new_window = app.clone();
        let settings_for_new_window = Rc::clone(&settings);
        let session_for_new_window = session.clone();
        let context_for_new_window = web_context.clone();
        let permissions_for_new_window = Rc::clone(&permission_manager);
        let history_for_new_window = Rc::clone(&history);
        let history_list_for_new_window = history_list.clone();
        let threat_runtime_for_new_window = Rc::clone(&threat_runtime);
        let menu_for_new_window = main_menu.clone();
        menu_new_window.connect_clicked(move |_| {
            open_secondary_window(SecondaryWindowContext {
                app: &app_for_new_window,
                settings: Rc::clone(&settings_for_new_window),
                session: &session_for_new_window,
                web_context: &context_for_new_window,
                permission_manager: Rc::clone(&permissions_for_new_window),
                history: Rc::clone(&history_for_new_window),
                history_list: &history_list_for_new_window,
                threat_runtime: Rc::clone(&threat_runtime_for_new_window),
            });
            menu_for_new_window.popdown();
        });

        let tab_view_for_private = tab_view.clone();
        let tabs_for_private = Rc::clone(&tabs);
        let settings_for_private = Rc::clone(&settings);
        let context_for_private = web_context.clone();
        let threat_runtime_for_private = Rc::clone(&threat_runtime);
        let active_for_private = Rc::clone(&active_id);
        let next_for_private = Rc::clone(&next_id);
        let controls_for_private = controls.clone();
        let history_list_for_private = history_list.clone();
        let menu_for_private = main_menu.clone();
        menu_incognito.connect_clicked(move |_| {
            let session = profile::create_ephemeral_session();
            let private_permissions = match create_private_permission_manager() {
                Ok(manager) => Rc::new(RefCell::new(manager)),
                Err(error) => {
                    show_alert(
                        None,
                        "No se pudo iniciar la navegación privada",
                        &error,
                    );
                    return;
                }
            };
            append_tab(
            &TabCreationContext {
                tab_view: &tab_view_for_private,
                tabs: &tabs_for_private,
                settings: &settings_for_private,
                session: &session,
                web_context: &context_for_private,
                permission_manager: &private_permissions,
                threat_runtime: &threat_runtime_for_private,
                active_id: &active_for_private,
                next_id: &next_for_private,
                controls: &controls_for_private,
                history: None,
                history_list: &history_list_for_private,
            },
            TabOpenOptions {
                related_source: None,
                defer_presentation: false,
            },
        );
            menu_for_private.popdown();
        });

        let tabs_for_zoom = Rc::clone(&tabs);
        let active_for_zoom = Rc::clone(&active_id);
        let zoom_label_for_out = menu_zoom_label.clone();
        menu_zoom_out.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_zoom, &active_for_zoom) {
                let zoom = (view.zoom_level() - 0.1).clamp(0.25, 5.0);
                view.set_zoom_level(zoom);
                zoom_label_for_out.set_label(&format!("{:.0}%", zoom * 100.0));
            }
        });
        let tabs_for_zoom = Rc::clone(&tabs);
        let active_for_zoom = Rc::clone(&active_id);
        let zoom_label_for_in = menu_zoom_label.clone();
        menu_zoom_in.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_zoom, &active_for_zoom) {
                let zoom = (view.zoom_level() + 0.1).clamp(0.25, 5.0);
                view.set_zoom_level(zoom);
                zoom_label_for_in.set_label(&format!("{:.0}%", zoom * 100.0));
            }
        });
        let tabs_for_zoom = Rc::clone(&tabs);
        let active_for_zoom = Rc::clone(&active_id);
        let zoom_label_for_reset = menu_zoom_label.clone();
        menu_zoom_label.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_zoom, &active_for_zoom) {
                view.set_zoom_level(1.0);
            }
            zoom_label_for_reset.set_label("100%");
        });
        let menu_for_fullscreen = main_menu.clone();
        menu_fullscreen.connect_clicked(move |_| {
            if let Some(window) = menu_for_fullscreen.root()
                .and_then(|root| root.downcast::<gtk::Window>().ok())
            {
                if window.is_fullscreen() { window.unfullscreen(); } else { window.fullscreen(); }
            }
            menu_for_fullscreen.popdown();
        });
        let zoom_label_for_show = menu_zoom_label.clone();
        let tabs_for_menu_show = Rc::clone(&tabs);
        let active_for_menu_show = Rc::clone(&active_id);
        main_menu.connect_show(move |_| {
            if let Some(view) = active_view(&tabs_for_menu_show, &active_for_menu_show) {
                zoom_label_for_show.set_label(&format!("{:.0}%", view.zoom_level() * 100.0));
            } else {
                zoom_label_for_show.set_label("100%");
            }
        });

        let tabs_for_find = Rc::clone(&tabs);
        let active_for_find = Rc::clone(&active_id);
        find_entry.connect_changed(move |entry| {
            let query = entry.text();
            if let Some(view) = active_view(&tabs_for_find, &active_for_find) {
                if let Some(controller) = view.find_controller() {
                    if query.trim().is_empty() {
                        controller.search_finish();
                    } else {
                        let options = webkit6::FindOptions::CASE_INSENSITIVE
                            | webkit6::FindOptions::WRAP_AROUND;
                        controller.search(query.as_str(), options.bits(), 1000);
                    }
                }
            }
        });
        let tabs_for_find_next = Rc::clone(&tabs);
        let active_for_find_next = Rc::clone(&active_id);
        find_next.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_find_next, &active_for_find_next) {
                if let Some(controller) = view.find_controller() {
                    if !controller.search_text().as_deref().unwrap_or_default().is_empty() {
                        controller.search_next();
                    }
                }
            }
        });
        let tabs_for_find_previous = Rc::clone(&tabs);
        let active_for_find_previous = Rc::clone(&active_id);
        find_previous.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_find_previous, &active_for_find_previous) {
                if let Some(controller) = view.find_controller() {
                    if !controller.search_text().as_deref().unwrap_or_default().is_empty() {
                        controller.search_previous();
                    }
                }
            }
        });
        let tabs_for_find_close = Rc::clone(&tabs);
        let active_for_find_close = Rc::clone(&active_id);
        let find_popover_for_close = find_popover.clone();
        find_close.connect_clicked(move |_| {
            if let Some(view) = active_view(&tabs_for_find_close, &active_for_find_close) {
                if let Some(controller) = view.find_controller() { controller.search_finish(); }
            }
            find_popover_for_close.popdown();
        });
        find_entry.connect_activate({
            let tabs = Rc::clone(&tabs);
            let active = Rc::clone(&active_id);
            move |_| {
                if let Some(view) = active_view(&tabs, &active) {
                    if let Some(controller) = view.find_controller() {
                        if !controller.search_text().as_deref().unwrap_or_default().is_empty() {
                            controller.search_next();
                        }
                    }
                }
            }
        });
        let find_popover_for_menu = find_popover.clone();
        let main_menu_for_find = main_menu.clone();
        let find_entry_for_menu = find_entry.clone();
        menu_find.connect_clicked(move |_| {
            main_menu_for_find.popdown();
            find_popover_for_menu.popup();
            find_entry_for_menu.grab_focus();
        });

        let tabs_for_print = Rc::clone(&tabs);
        let active_for_print = Rc::clone(&active_id);
        let menu_for_print = main_menu.clone();
        menu_print.connect_clicked(move |_| {
            let parent = menu_for_print.root()
                .and_then(|root| root.downcast::<gtk::Window>().ok());
            menu_for_print.popdown();
            if let Some(view) = active_view(&tabs_for_print, &active_for_print) {
                let operation = webkit6::PrintOperation::new(&view);
                operation.connect_failed({
                    let parent = parent.clone();
                    move |_operation, error| {
                        show_alert(parent.as_ref(), "No se pudo imprimir", &error.to_string());
                    }
                });
                operation.run_dialog(parent.as_ref());
            }
        });

        let tabs_for_save_page = Rc::clone(&tabs);
        let active_for_save_page = Rc::clone(&active_id);
        let menu_for_save_page = main_menu.clone();
        menu_save_page.connect_clicked(move |button| {
            let Some(view) = active_view(&tabs_for_save_page, &active_for_save_page) else {
                return;
            };
            let parent = button.root()
                .and_then(|root| root.downcast::<gtk::Window>().ok());
            let dialog = gtk::FileDialog::new();
            dialog.set_title("Guardar página");
            dialog.set_accept_label(Some("Guardar"));
            dialog.set_initial_name(Some("pagina.mhtml"));
            dialog.set_modal(true);
            let view_for_save = view.clone();
            let parent_for_save = parent.clone();
            menu_for_save_page.popdown();
            dialog.save(
                parent.as_ref(),
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    let file = match result {
                        Ok(file) => file,
                        Err(error) if error.matches(gtk::gio::IOErrorEnum::Cancelled) => return,
                        Err(error) => {
                            show_alert(
                                parent_for_save.as_ref(),
                                "No se pudo abrir el selector para guardar",
                                &error.to_string(),
                            );
                            return;
                        }
                    };
                    view_for_save.save_to_file(
                        &file,
                        webkit6::SaveMode::Mhtml,
                        None::<&gtk::gio::Cancellable>,
                        move |result| {
                            if let Err(error) = result {
                                show_alert(
                                    parent_for_save.as_ref(),
                                    "No se pudo guardar la página",
                                    &error.to_string(),
                                );
                            }
                        },
                    );
                },
            );
        });

        let tabs_for_copy_link = Rc::clone(&tabs);
        let active_for_copy_link = Rc::clone(&active_id);
        let menu_for_copy_link = main_menu.clone();
        menu_copy_link.connect_clicked(move |button| {
            if let Some(view) = active_view(&tabs_for_copy_link, &active_for_copy_link) {
                if let Some(uri) = view.uri() {
                    button.clipboard().set_text(uri.as_str());
                }
            }
            menu_for_copy_link.popdown();
        });

        let data_manager_for_clear = session.website_data_manager();
        let history_for_clear = Rc::clone(&history);
        let history_list_for_clear = history_list.downgrade();
        let menu_for_clear = main_menu.clone();
        menu_clear_data.connect_clicked(move |button| {
            let parent = button.root()
                .and_then(|root| root.downcast::<gtk::Window>().ok());
            let data_manager = data_manager_for_clear.clone();
            let history = Rc::clone(&history_for_clear);
            let history_list = history_list_for_clear.clone();
            let menu = menu_for_clear.clone();
            choose_alert(
                parent.as_ref(),
                "Eliminar datos de navegación",
                "Se eliminarán cookies, caché y datos almacenados por los sitios web, además del historial de navegación de Kalsit. Esta acción puede cerrar tus sesiones en páginas web.",
                &["Cancelar", "Eliminar datos"],
                0,
                move |response| {
                    if !matches!(response, Ok(1)) {
                        return;
                    }
                    if let Some(manager) = data_manager {
                        manager.clear(
                            webkit6::WebsiteDataTypes::ALL,
                            webkit6::glib::TimeSpan(0),
                            None::<&webkit6::gio::Cancellable>,
                            move |result| {
                                match result {
                                    Ok(()) => eprintln!("Kalsit: datos de sitios web eliminados."),
                                    Err(error) => eprintln!("Kalsit: no se pudieron eliminar los datos de sitios web: {error}"),
                                }
                            },
                        );
                    }
                    if let Err(error) = history.borrow_mut().clear() {
                        eprintln!("Kalsit: no se pudo limpiar el historial: {error}");
                    }
                    if let Some(list) = history_list.upgrade() {
                        while let Some(child) = list.first_child() {
                            list.remove(&child);
                        }
                    }
                    menu.popdown();
                },
            );
        });

        let tabs_for_settings = Rc::clone(&tabs);
        let settings_for_dialog = Rc::clone(&settings);
        let permissions_for_settings = Rc::clone(&permission_manager);
        let clear_data_for_settings = menu_clear_data.clone();
        let menu_for_settings = main_menu.clone();
        let light_style_for_menu = light_style_for_settings.clone();
        menu_settings.connect_clicked(move |button| {
            let Some(parent) = button.root()
                .and_then(|root| root.downcast::<gtk::Window>().ok()) else {
                return;
            };
            menu_for_settings.popdown();
            open_settings_window(
                &parent,
                Rc::clone(&settings_for_dialog),
                Rc::clone(&tabs_for_settings),
                Rc::clone(&permissions_for_settings),
                clear_data_for_settings.clone(),
                gtk::prelude::WidgetExt::display(&parent),
                light_style_for_menu.clone(),
            );
        });

        let app_for_quit = app.clone();
        menu_quit.connect_clicked(move |_| app_for_quit.quit());

        let tabs_for_switch = Rc::clone(&tabs);
        let active_for_switch = Rc::clone(&active_id);
        let controls_for_switch = controls.clone();
        tab_view.connect_selected_page_notify(move |view| {
            let Some(selected_page) = view.selected_page() else { return };
            let child = selected_page.child();
            let Ok(page) = child.downcast::<gtk::Box>() else { return };
            let selected = tabs_for_switch.borrow().iter()
                .find_map(|(id, tab)| (tab.page == page).then_some(*id));
            if let Some(id) = selected {
                active_for_switch.set(id);
                refresh_active(
                    id,
                    &Rc::downgrade(&tabs_for_switch),
                    &active_for_switch,
                    &controls_for_switch,
                );
            }
        });

        let tabs_for_close = Rc::clone(&tabs);
        let permissions_for_close = Rc::clone(&permission_manager);
        let active_for_close = Rc::clone(&active_id);
        let controls_for_close = controls.clone();
        let app_for_close = app.clone();
        tab_view.connect_close_page(move |view, tab_page| {
            let child = tab_page.child();
            let closing_page = child.downcast::<gtk::Box>().ok();
            view.close_page_finish(tab_page, true);

            if let Some(page) = closing_page {
                let removed_id = tabs_for_close.borrow().iter()
                    .find_map(|(id, tab)| (tab.page == page).then_some(*id));
                if let Some(id) = removed_id {
                    permissions_for_close.borrow_mut().clear_tab(u64::from(id));
                    // Closing a tab must not leave its camera, microphone, or
                    // display capture active while WebKit tears the view down.
                    if let Some(tab) = tabs_for_close.borrow().get(&id) {
                        stop_media_capture(&tab.web_view);
                    }
                    tabs_for_close.borrow_mut().remove(&id);
                }
            }

            // Closing the final tab closes the browser instead of silently
            // creating a replacement start tab.
            if view.n_pages() == 0 {
                app_for_close.quit();
            } else if let Some(selected_page) = view.selected_page() {
                let child = selected_page.child();
                if let Ok(page) = child.downcast::<gtk::Box>() {
                    let selected = tabs_for_close.borrow().iter()
                        .find_map(|(id, tab)| (tab.page == page).then_some(*id));
                    if let Some(id) = selected {
                        active_for_close.set(id);
                        refresh_active(
                            id, &Rc::downgrade(&tabs_for_close),
                            &active_for_close, &controls_for_close,
                        );
                    }
                }
            }
            gtk::glib::Propagation::Stop
        });

        let tabs_for_indicator = Rc::clone(&tabs);
        tab_view.connect_indicator_activated(move |_view, tab_page| {
            let child = tab_page.child();
            let Ok(page) = child.downcast::<gtk::Box>() else { return };
            let web_view = tabs_for_indicator.borrow().values()
                .find(|tab| tab.page == page)
                .map(|tab| tab.web_view.clone());
            if let Some(web_view) = web_view {
                stop_media_capture(&web_view);
                refresh_capture_indicator(&web_view, tab_page);
            }
        });

        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let window_root = gtk::Overlay::new();
        window_root.set_child(Some(&root));
        // Custom client-side chrome. TabView remains the source of truth for tabs.
        let chrome_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        chrome_row.add_css_class("kalsit-titlebar");
        let brand = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        brand.add_css_class("kalsit-brand");
        let brand_logo = gtk::Image::from_icon_name("dev.rhovian.Browser");
        brand_logo.set_pixel_size(27);
        let brand_name = gtk::Label::new(Some("Kalsit"));
        brand_name.add_css_class("kalsit-brand-label");
        brand.append(&brand_logo);
        brand.append(&brand_name);
        brand.set_tooltip_text(Some("Kalsit"));
        let brand_handle = gtk::WindowHandle::new();
        brand_handle.set_child(Some(&brand));
        chrome_row.append(&brand_handle);
        chrome_row.append(&tab_strip_scroll);
        new_tab.add_css_class("kalsit-new-tab");
        chrome_row.append(&new_tab);
        let flexible_space = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        flexible_space.set_hexpand(true);
        let space_handle = gtk::WindowHandle::new();
        space_handle.set_hexpand(true);
        space_handle.set_child(Some(&flexible_space));
        chrome_row.append(&space_handle);
        let window_controls = gtk::WindowControls::new(gtk::PackType::End);
        window_controls.add_css_class("kalsit-window-controls");
        chrome_row.append(&window_controls);
        root.append(&chrome_row);
        // Controls solo guarda referencias débiles: los widgets ocultos deben seguir en la
        // ventana, o la barra de direcciones y los botones dejan de actualizarse.
        for widget in [status.upcast_ref::<gtk::Widget>(), stop.upcast_ref::<gtk::Widget>()] {
            if widget.parent().is_none() {
                widget.set_visible(false);
                root.append(widget);
            }
        }
        root.append(&toolbar);
        let bookmark_scroller = gtk::ScrolledWindow::new();
        bookmark_scroller.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
        bookmark_scroller.add_css_class("kalsit-bookmark-scroller");
        bookmark_scroller.set_child(Some(&bookmark_bar));
        bookmark_scroller.set_visible(!bookmarks_hidden_marker().is_some_and(|path| path.exists()));
        let scroller_for_menu = bookmark_scroller.clone();
        let menu_for_toggle = main_menu.downgrade();
        menu_toggle_bookmarks.connect_clicked(move |_| {
            toggle_bookmark_bar(&scroller_for_menu);
            if let Some(menu) = menu_for_toggle.upgrade() {
                menu.popdown();
            }
        });
        bookmark_scroller.set_min_content_height(38);
        root.append(&bookmark_scroller);
        root.append(&tab_view);
        // Navigation feedback is shown in the address field, not a clipped footer.

        let window = adw::ApplicationWindow::builder()
            .application(app).title("Kalsit").default_width(1100)
            .default_height(760).content(&window_root).build();


        // AdwBreakpoint reacts to the real window allocation and restores
        // original widget properties automatically when a breakpoint ends.
        let narrow = adw::Breakpoint::new(
            adw::BreakpointCondition::parse("max-width: 619px")
                .expect("valid narrow-window breakpoint"),
        );
        narrow.add_setter(&home, "visible", Some(&false.to_value()));
        narrow.add_setter(&stop, "visible", Some(&false.to_value()));
        narrow.add_setter(&address, "width-chars", Some(&16_i32.to_value()));
        narrow.add_setter(&address, "max-width-chars", Some(&28_i32.to_value()));
        narrow.add_setter(&toolbar, "spacing", Some(&4_i32.to_value()));
        window.add_breakpoint(narrow);

        let medium = adw::Breakpoint::new(
            adw::BreakpointCondition::parse("min-width: 620px and max-width: 849px")
                .expect("valid medium-window breakpoint"),
        );
        medium.add_setter(&home, "visible", Some(&true.to_value()));
        medium.add_setter(&stop, "visible", Some(&false.to_value()));
        medium.add_setter(&address, "width-chars", Some(&26_i32.to_value()));
        medium.add_setter(&address, "max-width-chars", Some(&38_i32.to_value()));
        medium.add_setter(&toolbar, "spacing", Some(&6_i32.to_value()));
        window.add_breakpoint(medium);

        let window_for_about = window.clone();
        let popover_for_about = main_menu.clone();
        menu_about.connect_clicked(move |_| {
            let about = gtk::AboutDialog::builder()
                .program_name("Kalsit")
                .comments("Navegador web de escritorio basado en GTK y WebKit.")
                .modal(true)
                .transient_for(&window_for_about)
                .build();
            about.present();
            popover_for_about.popdown();
        });

        let style = gtk::CssProvider::new();
        style.load_from_data(
            "tabbar.inline { padding: 0 8px; border-bottom: none; min-height: 42px; }\
              .kalsit-titlebar { min-height: 48px; padding: 0 8px; background: #101a30; border-bottom: none; }\
             .kalsit-brand { padding: 0 12px 0 4px; }\
             .kalsit-brand image { -gtk-icon-size: 27px; }\
             .kalsit-brand-label { color: #e8e7ff; font-weight: 700; letter-spacing: 0.5px; }\
             .kalsit-tab-strip-scroll { min-width: 0; background: #101a30; }\
             .kalsit-tab-strip { min-height: 42px; background: #101a30; }\
             .kalsit-tab-item { min-width: 180px; margin: 4px 2px 0; padding: 0 4px; border-radius: 9px 9px 0 0; }\
             .kalsit-tab-strip.kalsit-tabs-compact .kalsit-tab-item { min-width: 44px; margin-left: 0; margin-right: 0; padding: 0 2px; }\
             .kalsit-tab-item.selected { background: #17243d; color: #f0efff; }\
             .kalsit-tab-select { min-width: 0; min-height: 34px; padding: 0 5px; }\
             .kalsit-tab-select > box { min-width: 0; }\
             .kalsit-tab-close { min-width: 25px; min-height: 25px; padding: 0; }\
             .kalsit-new-tab { min-width: 34px; min-height: 34px; padding: 0; border-radius: 9px; }\
             .kalsit-window-controls { margin-left: 4px; }\
             .kalsit-toolbar { min-height: 46px; padding: 5px 10px; border: 0; background: #17243d; }\
             .kalsit-toolbar-compact { padding-left: 5px; padding-right: 5px; }\
             .kalsit-toolbar-medium { padding-left: 8px; padding-right: 8px; }\
             .kalsit-toolbar button, .kalsit-toolbar menubutton { min-height: 32px; min-width: 32px; border-radius: 16px; padding: 0; }\
             .kalsit-nav-button { min-height: 32px; min-width: 32px; padding: 0; background: transparent; box-shadow: none; }\
             .kalsit-nav-button:hover { background: alpha(#b7a6ff, 0.16); }\
             button.kalsit-nav-button:disabled { opacity: 1; color: #a0b2d6; }\
             button.kalsit-nav-button:disabled image { opacity: 1; color: #a0b2d6; -gtk-icon-filter: none; }\
             .kalsit-nav-button image { -gtk-icon-size: 17px; }\
             .kalsit-bookmark-scroller { background: #17243d; }\
             .kalsit-bookmark-scroller undershoot, .kalsit-bookmark-scroller overshoot { background: #17243d; }\
             .kalsit-bookmark-bar { min-height: 38px; padding: 3px 10px; border-bottom: 1px solid #273653; background: #17243d; }\
             .kalsit-bookmark-item { min-height: 29px; border-radius: 8px; padding: 2px 10px; }\
             .kalsit-bookmark-item:hover { background: alpha(@accent_bg_color, 0.18); }\
             .kalsit-bookmark-empty { opacity: 0.48; padding: 4px 8px; font-size: 0.86em; }\
             .kalsit-toolbar button:hover, .kalsit-toolbar menubutton:hover { background: alpha(@theme_fg_color, 0.09); }\
             .kalsit-menu-trigger { min-width: 42px; min-height: 40px; border-radius: 12px; }\
             .kalsit-menu-trigger image { -gtk-icon-size: 20px; }\
             .kalsit-menu-content { min-width: 320px; background: #101a30; border-radius: 12px; }\
             .kalsit-main-menu, .kalsit-main-menu contents { background: #101a30; border-radius: 12px; }\
             popover.kalsit-main-menu, popover.kalsit-main-menu > contents { border: 0; box-shadow: none; padding: 0; border-radius: 12px; }\
             .kalsit-menu-search { min-height: 36px; border-radius: 9px; background: #17243d; border: 1px solid #344568; color: #edf1ff; }\
             .kalsit-menu-tiles { margin: 2px 0 5px; }\
             .kalsit-menu-tile { min-width: 88px; min-height: 84px; padding: 8px 4px; border-radius: 10px; background: #17243d; color: #edf1ff; }\
             .kalsit-menu-tile:hover { background: alpha(#a78bfa, 0.22); }\
             .kalsit-menu-tile image { color: #b7a6ff; }\
             .kalsit-menu-tile label { font-size: 0.82em; }\
             .kalsit-menu-list { background: transparent; }\
             .kalsit-menu-list > button, .kalsit-menu-list > menubutton { min-height: 32px; border-radius: 8px; }\
             .kalsit-menu-list > menubutton { padding: 0; }\
             .kalsit-menu-list > menubutton > button { min-height: 32px; border-radius: 8px; padding: 0 8px; background: transparent; box-shadow: none; }\
             .kalsit-menu-list > menubutton > button:hover { background: alpha(@accent_bg_color, 0.20); }\
             .kalsit-menu-item { min-height: 32px; border-radius: 8px; }\
             .kalsit-menu-item:hover { background: alpha(@accent_bg_color, 0.20); }\
             .kalsit-zoom-row { min-height: 36px; padding: 2px 0; }\
             .kalsit-menu-zoom-button { min-width: 36px; min-height: 32px; border-radius: 8px; background: #17243d; }\
             .kalsit-menu-footer { background: #101a30; }\
             .kalsit-menu-footer button { min-height: 32px; border-radius: 8px; }\
             .kalsit-find-popover, .kalsit-find-popover contents { background: #101a30; border-radius: 12px; }\
             .kalsit-find-popover > contents { border: 0; box-shadow: none; padding: 0; }\
             .kalsit-address { min-height: 34px; border-radius: 17px; padding-left: 12px; padding-right: 12px; border: 1px solid #344568; background: #101a30; color: #ecebff; }\
             .kalsit-address:focus { border-color: #a78bfa; background: #111d35; }\
             .kalsit-address image { color: #b7a6ff; }\
             .kalsit-start { background-color: #101a2b; }\
             .kalsit-start-shade { background: alpha(#071027, 0.20); }\
             .kalsit-start-logo { -gtk-icon-size: 48px; }\
             .kalsit-bg-castle { background-color: #091329; }\
             .kalsit-bg-aurora { background: radial-gradient(ellipse at 72% 18%, alpha(#8ad8d1, 0.38), transparent 25%), radial-gradient(ellipse at 26% 30%, alpha(#6576c9, 0.42), transparent 34%), linear-gradient(155deg, transparent 53%, #263d55 53.2%, #263d55 100%), linear-gradient(25deg, transparent 61%, #3c5870 61.2%, #3c5870 100%), linear-gradient(180deg, #101b36 0%, #263b59 62%, #111d2b 100%); }
             .kalsit-bg-dusk { background: radial-gradient(ellipse at 50% 34%, alpha(#ffc68b, 0.72), transparent 17%), linear-gradient(155deg, transparent 55%, #49344a 55.2%, #49344a 100%), linear-gradient(25deg, transparent 63%, #70495a 63.2%, #70495a 100%), linear-gradient(180deg, #292b50 0%, #a45e68 58%, #28263d 100%); }
             .kalsit-bg-forest { background: radial-gradient(ellipse at 78% 22%, alpha(#d2e8a0, 0.26), transparent 22%), linear-gradient(155deg, transparent 53%, #1d3c36 53.2%, #1d3c36 100%), linear-gradient(25deg, transparent 62%, #31594a 62.2%, #31594a 100%), linear-gradient(180deg, #102b31 0%, #31574b 58%, #142b2b 100%); }
             .kalsit-bg-ocean { background: radial-gradient(ellipse at 68% 28%, alpha(#b8e8f0, 0.42), transparent 20%), linear-gradient(170deg, transparent 58%, #17485a 58.2%, #17485a 100%), linear-gradient(12deg, transparent 66%, #287184 66.2%, #287184 100%), linear-gradient(180deg, #142b4a 0%, #28627a 58%, #102d42 100%); }
             .kalsit-bg-night { background: radial-gradient(ellipse at 76% 18%, alpha(#c9c8f5, 0.34), transparent 18%), radial-gradient(ellipse at 18% 22%, alpha(#8495d9, 0.20), transparent 30%), linear-gradient(155deg, transparent 56%, #202c4b 56.2%, #202c4b 100%), linear-gradient(25deg, transparent 64%, #303d61 64.2%, #303d61 100%), linear-gradient(180deg, #080f25 0%, #1c2948 65%, #090f1d 100%); }
             .kalsit-background-label { opacity: 0.78; font-size: 0.9em; }
             .kalsit-background-picker { min-height: 34px; border-radius: 10px; }\
.kalsit-search-pill { background: rgba(20,28,60,0.85); border: 1px solid rgba(150,160,255,0.55); border-radius: 28px; padding: 2px 8px; }\
.kalsit-search-pill entry { background: transparent; border: none; box-shadow: none; }\
.kalsit-search-pill menubutton > button { background: transparent; }\
.kalsit-start-eyebrow { font-size: 1.08em; letter-spacing: 1.2px; opacity: 1; font-weight: 700; color: #ffffff; }\
                                       .kalsit-start-title { font-size: 38px; font-weight: 700; letter-spacing: 1.4px; }\
             .kalsit-start-search { min-height: 54px; min-width: 280px; border-radius: 16px; padding: 0 18px; margin-top: 0; margin-bottom: 0; background: alpha(@theme_base_color, 0.92); border: 1px solid alpha(@theme_fg_color, 0.16); }\
             .kalsit-start-search:focus { border-color: @accent_color; }\
             .kalsit-search-pill menubutton > button { min-height: 54px; padding-top: 0; padding-bottom: 0; }\
             .kalsit-shortcut { min-height: 96px; min-width: 104px; border-radius: 13px; padding: 8px; background: alpha(@theme_base_color, 0.62); border: 1px solid alpha(@theme_fg_color, 0.10); }\
             .kalsit-shortcut image { -gtk-icon-size: 18px; }\
             .kalsit-shortcut:hover { background: alpha(@accent_bg_color, 0.20); border-color: alpha(@accent_color, 0.36); }\
.kalsit-start-title { font-size: 4.2em; letter-spacing: 0; }\
.kalsit-start-eyebrow { font-size: 1.35em; letter-spacing: 0; font-weight: 500; }\
button.kalsit-shortcut { background: rgba(30,42,90,0.72); border: 1px solid rgba(140,155,255,0.5); border-radius: 18px; }\
.kalsit-features { background: rgba(20,28,60,0.82); border: 1px solid rgba(140,155,255,0.3); border-radius: 18px; padding: 12px; margin-top: 18px; color: #ffffff; }\
.kalsit-features image { color: #7aa2ff; }\
.kalsit-start-subtitle { color: #f0efff; font-size: 1.05em; font-weight: 500; opacity: 1; margin-top: 8px; text-shadow: 0 1px 6px rgba(0,0,0,0.92); }\
             .kalsit-status { padding: 7px 12px; opacity: 0.72; font-size: 0.88em; border-top: 1px solid alpha(@theme_fg_color, 0.08); }\
             .kalsit-panel-popover, .kalsit-panel-popover contents { background: #101a30; padding: 0; border-radius: 12px; }\
             popover.kalsit-panel-popover, popover.kalsit-panel-popover > contents { border: 0; box-shadow: none; border-radius: 12px; }\
             .kalsit-data-panel { background: #101a30; color: #edf1ff; border-radius: 12px; }\
             .kalsit-panel-search { min-height: 34px; border-radius: 10px; background: #17243d; border: 1px solid #2c3c5c; color: #edf1ff; }\
             .kalsit-panel-scroll { background: transparent; }\
             .kalsit-panel-row { min-height: 48px; padding: 5px 4px; border-radius: 9px; }\
             .kalsit-panel-row:hover { background: alpha(#a78bfa, 0.12); }\
             .kalsit-panel-primary { color: #f0efff; font-size: 0.94em; }\
             .kalsit-panel-secondary { color: #a8b4cb; font-size: 0.78em; }\
             .kalsit-panel-action { min-width: 30px; min-height: 30px; padding: 0; border-radius: 8px; }\
             .kalsit-panel-action:hover { background: alpha(#b7a6ff, 0.20); }\
             .kalsit-panel-clear { color: #aab6cc; font-size: 0.86em; padding: 4px 8px; }\
             .kalsit-panel-clear:hover { color: #e5e9f5; background: alpha(#a78bfa, 0.12); }\
             .kalsit-start-search { min-width: 0; }\
             .kalsit-shortcut { transition: background-color 180ms ease, border-color 180ms ease, box-shadow 180ms ease; }\
             .kalsit-shortcut:hover { box-shadow: 0 4px 16px alpha(#8c9bff, 0.18); }\
             .kalsit-background-picker { min-height: 28px; padding: 0 5px; font-size: 0.82em; }\
             .kalsit-background-label { font-size: 0.78em; }\
             .kalsit-download-status { min-height: 32px; padding: 0 4px; border-radius: 10px; color: #e5e9f5; background: alpha(#8b9cff, 0.12); }\
             .kalsit-download-status:hover { background: alpha(#a78bfa, 0.22); }\
             .kalsit-download-toast { background: #17243c; border: 1px solid alpha(#a78bfa, 0.48); border-radius: 12px; }"
        );
        gtk::style_context_add_provider_for_display(
            &gtk::prelude::WidgetExt::display(&window),
            &style,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let start_page_style = gtk::CssProvider::new();
        start_page_style.load_from_data(include_str!("../assets/kalsit-ui.css"));
        gtk::style_context_add_provider_for_display(
            &gtk::prelude::WidgetExt::display(&window),
            &start_page_style,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
        let display_for_theme = gtk::prelude::WidgetExt::display(&window);
        let scheme_for_theme = Rc::clone(&settings);
        apply_color_scheme(&display_for_theme, scheme_for_theme.borrow().color_scheme, &light_style_for_settings);
        let manager_for_theme = adw::StyleManager::default();
        let display_for_system_theme = display_for_theme.clone();
        let light_style_for_system_theme = light_style_for_settings.clone();
        let settings_for_system_theme = Rc::clone(&settings);
        manager_for_theme.connect_dark_notify(move |manager| {
            if settings_for_system_theme.borrow().color_scheme == settings::ColorScheme::System {
                gtk::style_context_remove_provider_for_display(&display_for_system_theme, &light_style_for_system_theme);
                if !manager.is_dark() {
                    gtk::style_context_add_provider_for_display(
                        &display_for_system_theme,
                        &light_style_for_system_theme,
                        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2,
                    );
                }
            }
        });

        // Browser-standard shortcuts: keep them on the window so they work
        // whether focus is in the page or in the toolbar.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let address_for_keys = address.clone();
        let tab_view_for_keys = tab_view.clone();
        let tabs_for_keys = Rc::clone(&tabs);
        let session_for_keys = session.clone();
        let settings_for_keys = Rc::clone(&settings);
        let context_for_keys = web_context.clone();
        let permissions_for_keys = Rc::clone(&permission_manager);
        let threat_runtime_for_keys = Rc::clone(&threat_runtime);
        let active_for_keys = Rc::clone(&active_id);
        let next_for_keys = Rc::clone(&next_id);
        let controls_for_keys = controls.clone();
        let history_for_keys = Rc::clone(&history);
        let history_list_for_keys = history_list.clone();
        let history_popover_for_keys = history_popover.clone();
        let downloads_popover_for_keys = downloads_popover.clone();
        let bookmarks_popover_for_keys = bookmarks_popover.clone();
        let main_menu_for_keys = main_menu.clone();
        let find_popover_for_keys = find_popover.clone();
        let find_entry_for_keys = find_entry.clone();
        let scroller_for_keys = bookmark_scroller.clone();
        let window_for_keys = window.downgrade();
        let app_for_keys = app.clone();
        keys.connect_key_pressed(move |_controller, key, _keycode, state| {
            let alt = state.contains(gtk::gdk::ModifierType::ALT_MASK);
            let control = state.contains(gtk::gdk::ModifierType::CONTROL_MASK);

            if key == gtk::gdk::Key::F11 {
                if let Some(window) = window_for_keys.upgrade() {
                    if window.is_fullscreen() {
                        window.unfullscreen();
                    } else {
                        window.fullscreen();
                    }
                }
                return gtk::glib::Propagation::Stop;
            }
            if key == gtk::gdk::Key::Escape {
                if let Some(view) = active_view(&tabs_for_keys, &active_for_keys) {
                    view.stop_loading();
                }
                return gtk::glib::Propagation::Stop;
            }

            if alt {
                let view = active_view(&tabs_for_keys, &active_for_keys);
                match key {
                    gtk::gdk::Key::Left if view.as_ref().is_some_and(|view| view.can_go_back()) => {
                        if let Some(view) = view { view.go_back(); }
                        return gtk::glib::Propagation::Stop;
                    }
                    gtk::gdk::Key::Right if view.as_ref().is_some_and(|view| view.can_go_forward()) => {
                        if let Some(view) = view { view.go_forward(); }
                        return gtk::glib::Propagation::Stop;
                    }
                    _ => {}
                }
            }
            if !control {
                return gtk::glib::Propagation::Proceed;
            }

            if key == gtk::gdk::Key::h {
                main_menu_for_keys.popdown();
                history_popover_for_keys.popup();
                return gtk::glib::Propagation::Stop;
            }
            if key == gtk::gdk::Key::j {
                main_menu_for_keys.popdown();
                downloads_popover_for_keys.popup();
                return gtk::glib::Propagation::Stop;
            }
            if state.contains(gtk::gdk::ModifierType::SHIFT_MASK)
                && (key == gtk::gdk::Key::o || key == gtk::gdk::Key::O)
            {
                main_menu_for_keys.popdown();
                bookmarks_popover_for_keys.popup();
                return gtk::glib::Propagation::Stop;
            }

            if key == gtk::gdk::Key::f {
                main_menu_for_keys.popdown();
                find_popover_for_keys.popup();
                find_entry_for_keys.grab_focus();
                return gtk::glib::Propagation::Stop;
            }
            if key == gtk::gdk::Key::p {
                main_menu_for_keys.popdown();
                if let Some(view) = active_view(&tabs_for_keys, &active_for_keys) {
                    let operation = webkit6::PrintOperation::new(&view);
                    if let Some(window) = window_for_keys.upgrade() {
                        operation.run_dialog(Some(&window));
                    }
                }
                return gtk::glib::Propagation::Stop;
            }
            if key == gtk::gdk::Key::plus || key == gtk::gdk::Key::equal
                || key == gtk::gdk::Key::KP_Add
            {
                if let Some(view) = active_view(&tabs_for_keys, &active_for_keys) {
                    view.set_zoom_level((view.zoom_level() + 0.1).clamp(0.25, 5.0));
                }
                return gtk::glib::Propagation::Stop;
            }
            if key == gtk::gdk::Key::minus || key == gtk::gdk::Key::KP_Subtract {
                if let Some(view) = active_view(&tabs_for_keys, &active_for_keys) {
                    view.set_zoom_level((view.zoom_level() - 0.1).clamp(0.25, 5.0));
                }
                return gtk::glib::Propagation::Stop;
            }
            if key == gtk::gdk::Key::_0 || key == gtk::gdk::Key::KP_0 {
                if let Some(view) = active_view(&tabs_for_keys, &active_for_keys) {
                    view.set_zoom_level(1.0);
                }
                return gtk::glib::Propagation::Stop;
            }

            match key {
                gtk::gdk::Key::B if state.contains(gtk::gdk::ModifierType::SHIFT_MASK) => {
                    toggle_bookmark_bar(&scroller_for_keys);
                }
                gtk::gdk::Key::q => {
                    app_for_keys.quit();
                }
                gtk::gdk::Key::l => {
                    address_for_keys.grab_focus();
                    address_for_keys.select_region(0, -1);
                }
                gtk::gdk::Key::t => {
                    append_tab(
            &TabCreationContext {
                tab_view: &tab_view_for_keys,
                tabs: &tabs_for_keys,
                settings: &settings_for_keys,
                session: &session_for_keys,
                web_context: &context_for_keys,
                permission_manager: &permissions_for_keys,
                threat_runtime: &threat_runtime_for_keys,
                active_id: &active_for_keys,
                next_id: &next_for_keys,
                controls: &controls_for_keys,
                history: Some(&history_for_keys),
                history_list: &history_list_for_keys,
            },
            TabOpenOptions {
                related_source: None,
                defer_presentation: false,
            },
        );
                }
                gtk::gdk::Key::r => {
                    if let Some(view) = active_view(&tabs_for_keys, &active_for_keys) {
                        view.reload();
                    }
                }
                gtk::gdk::Key::w => {
                    if let Some(tab_page) = tab_view_for_keys.selected_page() {
                        let child = tab_page.child();
                        if let Ok(page) = child.downcast::<gtk::Box>() {
                            close_tab(&tab_view_for_keys, &page);
                        }
                    }
                }
                _ => return gtk::glib::Propagation::Proceed,
            }

            gtk::glib::Propagation::Stop
        });
        window.add_controller(keys);

        // Mouse back/forward buttons (commonly buttons 8 and 9) share the
        // active tab's WebKit history with the toolbar controls.
        let pointer = gtk::EventControllerLegacy::new();
        pointer.set_propagation_phase(gtk::PropagationPhase::Capture);
        let tabs_for_pointer = Rc::clone(&tabs);
        let active_for_pointer = Rc::clone(&active_id);
        pointer.connect_event(move |_controller, event| {
            if event.event_type() != gtk::gdk::EventType::ButtonPress {
                return gtk::glib::Propagation::Proceed;
            }
            let Ok(button_event) = event.clone().downcast::<gtk::gdk::ButtonEvent>() else {
                return gtk::glib::Propagation::Proceed;
            };
            let view = match button_event.button() {
                8 => active_view(&tabs_for_pointer, &active_for_pointer)
                    .filter(|view| view.can_go_back())
                    .map(|view| { view.go_back(); }),
                9 => active_view(&tabs_for_pointer, &active_for_pointer)
                    .filter(|view| view.can_go_forward())
                    .map(|view| { view.go_forward(); }),
                _ => return gtk::glib::Propagation::Proceed,
            };
            if view.is_some() {
                gtk::glib::Propagation::Stop
            } else {
                gtk::glib::Propagation::Proceed
            }
        });
        window.add_controller(pointer);

        append_tab(
            &TabCreationContext {
                tab_view: &tab_view,
                tabs: &tabs,
                settings: &settings,
                session: &session,
                web_context: &web_context,
                permission_manager: &permission_manager,
                threat_runtime: &threat_runtime,
                active_id: &active_id,
                next_id: &next_id,
                controls: &controls,
                history: Some(&history),
                history_list: &history_list,
            },
            TabOpenOptions {
                related_source: None,
                defer_presentation: false,
            },
        );

        if let Some(error) = settings_error {
            status.set_text(&format!(
                "No se pudo cargar la configuración; se usarán los valores predeterminados: {error}"
            ));
        }

        window.present();
        *controller.borrow_mut() = Some(BrowserController {
            window, tab_view, tabs, session, web_context,
            permission_manager, threat_runtime, active_id, next_id, controls, history, history_list, settings,
        });
        });
    }
    app.run()
}

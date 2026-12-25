pub mod threat_list;
pub mod threat_metadata;
pub mod threat_store;
pub mod threat_state;
pub mod threat_service;
pub mod threat_guard;
pub mod threat_update;
pub mod threat_worker;
mod downloads;
mod history;
mod navigation;
mod permissions;
mod permission_store;
mod profile;
mod settings;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use history::VisitHistory;
use navigation::NavigationTarget;
use permissions::{Capability, Decision, OriginKey, PermissionKey};
use permission_store::PermissionManager;
use webkit6::{gtk, prelude::*};
use webkit6::gtk::prelude::*;
use webkit6::LoadEvent;

const APP_ID: &str = "dev.rhovian.Browser";
const START_TITLE: &str = "Nueva pestaña";

struct TabRecord {
    page: gtk::Box,
    stack: gtk::Stack,
    web_view: webkit6::WebView,
    load_failure: Option<String>,
    process_failure: Option<String>,
    _session: webkit6::NetworkSession,
}

type Tabs = Rc<RefCell<HashMap<u32, TabRecord>>>;

struct BrowserController {
    window: gtk::ApplicationWindow,
    notebook: gtk::Notebook,
    tabs: Tabs,
    session: webkit6::NetworkSession,
    web_context: webkit6::WebContext,
    permission_manager: Rc<RefCell<PermissionManager>>,
    active_id: Rc<Cell<u32>>,
    next_id: Rc<Cell<u32>>,
    controls: Controls,
    history: Rc<RefCell<VisitHistory>>,
    history_list: gtk::Box,
}

impl BrowserController {
    fn open_external_url(&self, uri: &url::Url, reuse_start_tab: bool) {
        let current = self.tabs.borrow().get(&self.active_id.get()).map(|tab| {
            let is_empty_start = tab.stack.visible_child_name().as_deref() == Some("start")
                && tab.web_view.uri().is_none();
            (tab.web_view.clone(), tab.stack.clone(), is_empty_start)
        });

        let reusable = if reuse_start_tab {
            current.filter(|(_, _, is_empty_start)| *is_empty_start)
        } else {
            None
        };

        let view = if let Some((view, stack, _)) = reusable {
            stack.set_visible_child_name("web");
            view
        } else {
            let (view, _) = append_tab(
                &self.notebook, &self.tabs, &self.session, &self.web_context, &self.permission_manager,
                &self.active_id, &self.next_id, &self.controls,
                Some(&self.history), &self.history_list, None, false,
            );
            view
        };

        view.load_uri(uri.as_str());
        self.window.present();
    }
}

#[derive(Clone)]
struct Controls {
    address: gtk::glib::WeakRef<gtk::Entry>,
    status: gtk::glib::WeakRef<gtk::Label>,
    back: gtk::glib::WeakRef<gtk::Button>,
    forward: gtk::glib::WeakRef<gtk::Button>,
    reload: gtk::glib::WeakRef<gtk::Button>,
    stop: gtk::glib::WeakRef<gtk::Button>,
    home: gtk::glib::WeakRef<gtk::Button>,
}

impl Controls {
    fn new(
        address: &gtk::Entry, status: &gtk::Label, back: &gtk::Button,
        forward: &gtk::Button, reload: &gtk::Button, stop: &gtk::Button,
        home: &gtk::Button,
    ) -> Self {
        fn weak<T: gtk::glib::object::ObjectType>(object: &T) -> gtk::glib::WeakRef<T> {
            let reference = gtk::glib::WeakRef::new();
            reference.set(Some(object));
            reference
        }
        Self {
            address: weak(address), status: weak(status), back: weak(back),
            forward: weak(forward), reload: weak(reload), stop: weak(stop),
            home: weak(home),
        }
    }
}

fn permission_label(type_name: &str) -> Option<&'static str> {
    match type_name {
        "WebKitGeolocationPermissionRequest" => Some("tu ubicación"),
        "WebKitUserMediaPermissionRequest" => Some("tu cámara o micrófono"),
        "WebKitNotificationPermissionRequest" => Some("mostrar notificaciones"),
        "WebKitFullscreenPermissionRequest" => Some("usar pantalla completa"),
        "WebKitPointerLockPermissionRequest" => Some("bloquear el puntero"),
        "WebKitClipboardPermissionRequest" => Some("acceder al portapapeles"),
        "WebKitDeviceInfoPermissionRequest" => Some("información de tus dispositivos"),
        "WebKitWebsiteDataAccessPermissionRequest" => Some("acceder a datos de otro sitio"),
        "WebKitMediaKeySystemPermissionRequest" => Some("usar contenido multimedia protegido"),
        "WebKitXRPermissionRequest" => Some("iniciar una sesión de realidad virtual o aumentada"),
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
    let parent = view.root().and_then(|root| root.downcast::<gtk::Window>().ok());
    let dialog = gtk::MessageDialog::builder()
        .message_type(gtk::MessageType::Question)
        .buttons(gtk::ButtonsType::YesNo)
        .text("Abrir una aplicación externa")
        .secondary_text(format!(
            "Este enlace solicita abrir la aplicación asociada con {}. ¿Quieres continuar?",
            protocol.label()
        ))
        .modal(true)
        .build();
    if let Some(parent) = parent.as_ref() {
        dialog.set_transient_for(Some(parent));
    }

    dialog.connect_response(move |dialog, response| {
        if response == gtk::ResponseType::Yes {
            let parent_for_error = parent.clone();
            gtk::gio::AppInfo::launch_default_for_uri_async(
                &uri,
                None::<&gtk::gio::AppLaunchContext>,
                None::<&gtk::gio::Cancellable>,
                move |result| {
                    if let Err(error) = result {
                        let error_dialog = gtk::MessageDialog::builder()
                            .message_type(gtk::MessageType::Error)
                            .buttons(gtk::ButtonsType::Close)
                            .text("No se pudo abrir la aplicación externa")
                            .secondary_text(error.to_string())
                            .modal(true)
                            .build();
                        if let Some(parent) = parent_for_error.as_ref() {
                            error_dialog.set_transient_for(Some(parent));
                        }
                        error_dialog.connect_response(|dialog, _| dialog.close());
                        error_dialog.present();
                    }
                },
            );
        }
        dialog.close();
    });
    dialog.present();
}

fn attach_navigation_policy(web_view: &webkit6::WebView) {
    web_view.connect_decide_policy(|view, decision, decision_type| {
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
            "http" | "https" => false,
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
    web_view.connect_permission_request(|view, request| {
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

        let dialog = gtk::MessageDialog::builder()
            .message_type(gtk::MessageType::Question)
            .buttons(gtk::ButtonsType::YesNo)
            .text("Solicitud de permiso")
            .secondary_text(format!(
                "Pestaña: {tab_origin}. Permiso solicitado: {permission}. WebKit no proporciona a esta solicitud un origen fiable del frame que la inició; si la página contiene contenido incrustado, la petición podría proceder de ese contenido. Permite solo si confías en la página y esperabas esta función."
            ))
            .modal(true)
            .build();
        dialog.set_default_response(gtk::ResponseType::No);

        if let Some(parent) = view.root().and_then(|root| root.downcast::<gtk::Window>().ok()) {
            dialog.set_transient_for(Some(&parent));
        }

        let pending_request = request.clone();
        dialog.connect_response(move |dialog, response| {
            if response == gtk::ResponseType::Yes {
                pending_request.allow();
            } else {
                pending_request.deny();
            }
            dialog.close();
        });
        dialog.present();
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

fn refresh_capture_indicator(
    view: &webkit6::WebView,
    indicator: &gtk::Label,
    stop: &gtk::Button,
) {
    let mut active = Vec::new();

    if let Some(value) = capture_state_text(
        view.camera_capture_state(), "Cámara", "Cámara silenciada",
    ) {
        active.push(value);
    }
    if let Some(value) = capture_state_text(
        view.microphone_capture_state(), "Micrófono", "Micrófono silenciado",
    ) {
        active.push(value);
    }
    if let Some(value) = capture_state_text(
        view.display_capture_state(), "Pantalla compartida", "Pantalla compartida silenciada",
    ) {
        active.push(value);
    }

    indicator.set_text(&active.join(" · "));
    indicator.set_visible(!active.is_empty());
    stop.set_visible(!active.is_empty());
}

fn active_view(tabs: &Tabs, active_id: &Cell<u32>) -> Option<webkit6::WebView> {
    tabs.borrow().get(&active_id.get()).map(|tab| tab.web_view.clone())
}

fn refresh_active(id: u32, tabs: &Weak<RefCell<HashMap<u32, TabRecord>>>,
                  active_id: &Cell<u32>, controls: &Controls) {
    if active_id.get() != id { return; }
    let Some(tabs) = tabs.upgrade() else { return };
    let tabs = tabs.borrow();
    let Some(tab) = tabs.get(&id) else { return };
    let (Some(address), Some(status), Some(back), Some(forward), Some(reload),
         Some(stop), Some(home)) = (
        controls.address.upgrade(), controls.status.upgrade(),
        controls.back.upgrade(), controls.forward.upgrade(),
        controls.reload.upgrade(), controls.stop.upgrade(),
        controls.home.upgrade(),
    ) else { return };

    let showing_web = tab.stack.visible_child_name().as_deref() == Some("web");
    let uri = tab.web_view.uri().map(|value| value.to_string()).unwrap_or_default();
    if showing_web && address.text().as_str() != uri { address.set_text(&uri); }
    if !showing_web && !address.text().is_empty() { address.set_text(""); }
    back.set_sensitive(showing_web && tab.web_view.can_go_back());
    forward.set_sensitive(showing_web && tab.web_view.can_go_forward());
    reload.set_sensitive(showing_web && !tab.web_view.is_loading() && !uri.is_empty());
    stop.set_sensitive(showing_web && tab.web_view.is_loading());
    home.set_sensitive(showing_web);
    let status_text = if !showing_web {
        "Página de inicio".to_string()
    } else if let Some(reason) = &tab.process_failure {
        format!("El proceso web terminó ({reason}). Recarga para intentar recuperar esta pestaña.")
    } else if let Some(error) = &tab.load_failure {
        format!("Error de navegación: {error}")
    } else if tab.web_view.is_loading() {
        "Cargando…".to_string()
    } else {
        tab.web_view.title().map(|value| value.to_string())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Listo".to_string())
    };
    status.set_text(&status_text);
}

fn refresh_history_list(container: &gtk::Box, history: &Rc<RefCell<VisitHistory>>,
                        tabs: &Weak<RefCell<HashMap<u32, TabRecord>>>,
                        active_id: &Rc<Cell<u32>>) {
    while let Some(child) = container.first_child() { container.remove(&child); }
    let entries = history.borrow().entries().to_vec();
    let clear = gtk::Button::with_label("Borrar historial reciente");
    clear.set_tooltip_text(Some(
        "Elimina solo esta lista temporal. No borra cookies, caché ni datos de sitios.",
    ));
    clear.set_sensitive(!entries.is_empty());
    let history_for_clear = history.clone();
    let tabs_for_clear = tabs.clone();
    let active_for_clear = Rc::clone(active_id);
    let list_ref = container.downgrade();
    clear.connect_clicked(move |_| {
        history_for_clear.borrow_mut().clear();
        if let Some(list) = list_ref.upgrade() {
            refresh_history_list(&list, &history_for_clear, &tabs_for_clear, &active_for_clear);
        }
    });
    container.append(&clear);
    if entries.is_empty() {
        container.append(&gtk::Label::new(Some("No hay páginas recientes")));
        return;
    }
    for uri in entries {
        let item = gtk::Button::with_label(&uri);
        item.set_halign(gtk::Align::Fill);
        item.set_hexpand(true);
        let tabs_for_item = tabs.clone();
        let active_for_item = Rc::clone(active_id);
        item.connect_clicked(move |_| {
            if let Some(tabs) = tabs_for_item.upgrade() {
                if let Some(tab) = tabs.borrow().get(&active_for_item.get()) {
                    tab.stack.set_visible_child_name("web");
                    tab.web_view.load_uri(&uri);
                }
            }
        });
        container.append(&item);
    }
}

fn close_tab(notebook: &gtk::Notebook, page: &gtk::Box, tabs: &Tabs,
             session: &webkit6::NetworkSession, web_context: &webkit6::WebContext,
             permission_manager: &Rc<RefCell<PermissionManager>>,
             active_id: &Rc<Cell<u32>>, next_id: &Rc<Cell<u32>>, controls: &Controls,
             history: &Rc<RefCell<VisitHistory>>, history_list: &gtk::Box) {
    let removed_id = tabs.borrow().iter()
        .find_map(|(id, tab)| (tab.page == *page).then_some(*id));
    if let Some(index) = notebook.page_num(page) { notebook.remove_page(Some(index)); }
    if let Some(id) = removed_id {
        permission_manager.borrow_mut().clear_tab(u64::from(id));
        tabs.borrow_mut().remove(&id);
    }

    if notebook.n_pages() == 0 {
        append_tab(notebook, tabs, session, web_context, permission_manager, active_id, next_id, controls, Some(history), history_list, None, false);
    } else if let Some(index) = notebook.current_page() {
        if let Some(current) = notebook.nth_page(Some(index)) {
            let selected = tabs.borrow().iter()
                .find_map(|(id, tab)| (tab.page == current).then_some(*id));
            if let Some(id) = selected {
                active_id.set(id);
                refresh_active(id, &Rc::downgrade(tabs), active_id, controls);
            }
        }
    }
}

fn append_tab(notebook: &gtk::Notebook, tabs: &Tabs, session: &webkit6::NetworkSession,
              web_context: &webkit6::WebContext,
              permission_manager: &Rc<RefCell<PermissionManager>>, active_id: &Rc<Cell<u32>>, next_id: &Rc<Cell<u32>>, controls: &Controls,
              history: Option<&Rc<RefCell<VisitHistory>>>, history_list: &gtk::Box,
              related_source: Option<&webkit6::WebView>, defer_presentation: bool)
              -> (webkit6::WebView, gtk::glib::WeakRef<gtk::Box>) {
    let id = next_id.get();
    next_id.set(id.saturating_add(1));

    let web_view = if let Some(source) = related_source {
        webkit6::WebView::builder().related_view(source).build()
    } else {
        webkit6::WebView::builder().web_context(web_context).network_session(session).build()
    };
    attach_permission_policy(&web_view);
    let manager_for_query = Rc::clone(permission_manager);
    web_view.connect_query_permission_state(move |_view, query| {
        let Some(name) = query.name() else { return false };
        let Some(capability) = Capability::from_webkit_name(name.as_str()) else {
            return false;
        };
        let Some(security_origin) = query.security_origin() else { return false };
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
    attach_navigation_policy(&web_view);

    let stack = gtk::Stack::new();
    stack.set_vexpand(true);
    let start = gtk::Box::new(gtk::Orientation::Vertical, 12);
    start.set_halign(gtk::Align::Center);
    start.set_valign(gtk::Align::Center);
    let heading = gtk::Label::new(Some("Caldris"));
    heading.add_css_class("title-1");
    let message = gtk::Label::new(Some(
        "Tu espacio para explorar la web.\nBusca o escribe una dirección en la barra superior.",
    ));
    message.set_justify(gtk::Justification::Center);
    start.append(&heading);
    start.append(&message);
    stack.add_named(&start, Some("start"));
    stack.add_named(&web_view, Some("web"));
    stack.set_visible_child_name("start");

    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.set_hexpand(true);
    page.set_vexpand(true);
    page.append(&stack);
    let tab_label = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let title = gtk::Label::new(Some(START_TITLE));
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    title.set_max_width_chars(22);
    let capture_indicator = gtk::Label::new(None);
    capture_indicator.add_css_class("dim-label");
    capture_indicator.set_tooltip_text(Some(
        "Esta pestaña está usando uno o más dispositivos multimedia.",
    ));
    capture_indicator.set_visible(false);
    let stop_capture = gtk::Button::with_label("Detener");
    stop_capture.set_tooltip_text(Some(
        "Detiene las capturas activas de esta pestaña. La página puede volver a solicitarlas.",
    ));
    stop_capture.add_css_class("flat");
    stop_capture.set_visible(false);
    let close = gtk::Button::with_label("×");
    close.set_tooltip_text(Some("Cerrar pestaña"));
    close.add_css_class("flat");
    tab_label.append(&title);
    tab_label.append(&capture_indicator);
    tab_label.append(&stop_capture);
    tab_label.append(&close);

    tabs.borrow_mut().insert(id, TabRecord {
        page: page.clone(), stack: stack.clone(), web_view: web_view.clone(),
        load_failure: None, process_failure: None, _session: session.clone(),
    });
    notebook.append_page(&page, Some(&tab_label));
    notebook.set_tab_reorderable(&page, true);
    if defer_presentation {
        page.set_visible(false);
    } else {
        if let Some(index) = notebook.page_num(&page) { notebook.set_current_page(Some(index)); }
        active_id.set(id);
    }

    let capture_indicator_ref = capture_indicator.downgrade();
    let stop_capture_ref = stop_capture.downgrade();
    let capture_view = web_view.clone();
    let refresh_capture = move || {
        if let (Some(indicator), Some(stop)) =
            (capture_indicator_ref.upgrade(), stop_capture_ref.upgrade()) {
            refresh_capture_indicator(&capture_view, &indicator, &stop);
        }
    };
    web_view.connect_notify_local(Some("camera-capture-state"), move |_, _| {
        refresh_capture();
    });

    let capture_indicator_ref = capture_indicator.downgrade();
    let stop_capture_ref = stop_capture.downgrade();
    let capture_view = web_view.clone();
    web_view.connect_notify_local(Some("microphone-capture-state"), move |_, _| {
        if let (Some(indicator), Some(stop)) =
            (capture_indicator_ref.upgrade(), stop_capture_ref.upgrade()) {
            refresh_capture_indicator(&capture_view, &indicator, &stop);
        }
    });

    let capture_indicator_ref = capture_indicator.downgrade();
    let stop_capture_ref = stop_capture.downgrade();
    let capture_view = web_view.clone();
    web_view.connect_notify_local(Some("display-capture-state"), move |_, _| {
        if let (Some(indicator), Some(stop)) =
            (capture_indicator_ref.upgrade(), stop_capture_ref.upgrade()) {
            refresh_capture_indicator(&capture_view, &indicator, &stop);
        }
    });

    let capture_view_for_stop = web_view.clone();
    let capture_indicator_ref = capture_indicator.downgrade();
    let stop_capture_ref = stop_capture.downgrade();
    stop_capture.connect_clicked(move |_| {
        if capture_view_for_stop.camera_capture_state() != webkit6::MediaCaptureState::None {
            capture_view_for_stop.set_camera_capture_state(webkit6::MediaCaptureState::None);
        }
        if capture_view_for_stop.microphone_capture_state() != webkit6::MediaCaptureState::None {
            capture_view_for_stop.set_microphone_capture_state(webkit6::MediaCaptureState::None);
        }
        if capture_view_for_stop.display_capture_state() != webkit6::MediaCaptureState::None {
            capture_view_for_stop.set_display_capture_state(webkit6::MediaCaptureState::None);
        }
        if let (Some(indicator), Some(stop)) =
            (capture_indicator_ref.upgrade(), stop_capture_ref.upgrade()) {
            refresh_capture_indicator(&capture_view_for_stop, &indicator, &stop);
        }
    });
    refresh_capture_indicator(&web_view, &capture_indicator, &stop_capture);

    let weak_tabs = Rc::downgrade(tabs);
    let active = Rc::clone(active_id);
    let controls_for_load = controls.clone();
    let stack_for_load = stack.downgrade();
    let history_for_load = history.cloned();
    let history_list_ref = history_list.downgrade();
    let tabs_for_history = Rc::downgrade(tabs);
    let active_for_history = Rc::clone(active_id);
    web_view.connect_load_changed(move |view, event| {
        if event == LoadEvent::Started {
            if let Some(tabs) = weak_tabs.upgrade() {
                if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                    tab.load_failure = None;
                    tab.process_failure = None;
                }
            }
            if let Some(stack) = stack_for_load.upgrade() { stack.set_visible_child_name("web"); }
        }
        if event == LoadEvent::Committed {
            if let (Some(history), Some(uri)) = (&history_for_load, view.uri()) {
                history.borrow_mut().record(uri.as_str());
                if let (Some(list), Some(history)) = (history_list_ref.upgrade(), &history_for_load) {
                    refresh_history_list(&list, history, &tabs_for_history, &active_for_history);
                }
            }
        }
        refresh_active(id, &weak_tabs, &active, &controls_for_load);
        let _ = (&tabs_for_history, &active_for_history);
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
            }
            refresh_active(id, &Rc::downgrade(&tabs), &active_for_error, &controls_for_error);
        }
        false
    });

    let weak_tabs_for_process = Rc::downgrade(tabs);
    let active_for_process = Rc::clone(active_id);
    let controls_for_process = controls.clone();
    web_view.connect_web_process_terminated(move |_, reason| {
        if let Some(tabs) = weak_tabs_for_process.upgrade() {
            if let Some(tab) = tabs.borrow_mut().get_mut(&id) {
                tab.process_failure = Some(format!("{reason:?}"));
            }
            refresh_active(id, &Rc::downgrade(&tabs), &active_for_process, &controls_for_process);
        }
    });

    let title_ref = title.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let active_for_title = Rc::clone(active_id);
    let controls_for_title = controls.clone();
    web_view.connect_title_notify(move |view| {
        let value = view.title().map(|value| value.to_string())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| START_TITLE.to_string());
        if let Some(label) = title_ref.upgrade() { label.set_text(&value); }
        refresh_active(id, &weak_tabs, &active_for_title, &controls_for_title);
    });

    let weak_notebook = notebook.downgrade();
    let weak_page = page.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let session_for_close = session.clone();
    let web_context_for_close = web_context.clone();
    let permission_manager_for_close = Rc::clone(permission_manager);
    let active_for_close = Rc::clone(active_id);
    let next_for_close = Rc::clone(next_id);
    let controls_for_close = controls.clone();
    let history_list_for_close = history_list.downgrade();
    let history_for_close = history.cloned();
    close.connect_clicked(move |_| {
        if let (Some(notebook), Some(page), Some(tabs)) =
            (weak_notebook.upgrade(), weak_page.upgrade(), weak_tabs.upgrade()) {
            if let (Some(history_list), Some(history)) =
                (history_list_for_close.upgrade(), history_for_close.as_ref()) {
                close_tab(&notebook, &page, &tabs, &session_for_close, &web_context_for_close, &permission_manager_for_close,
                          &active_for_close, &next_for_close, &controls_for_close,
                          history, &history_list);
            }
        }
    });

    // Pages may request their own closure through window.close().
    let weak_notebook = notebook.downgrade();
    let weak_page = page.downgrade();
    let weak_tabs = Rc::downgrade(tabs);
    let session_for_web_close = session.clone();
    let web_context_for_web_close = web_context.clone();
    let permission_manager_for_web_close = Rc::clone(permission_manager);
    let active_for_web_close = Rc::clone(active_id);
    let next_for_web_close = Rc::clone(next_id);
    let controls_for_web_close = controls.clone();
    let history_list_for_web_close = history_list.downgrade();
    let history_for_web_close = history.cloned();
    web_view.connect_close(move |_| {
        if let (Some(notebook), Some(page), Some(tabs)) =
            (weak_notebook.upgrade(), weak_page.upgrade(), weak_tabs.upgrade()) {
            if let (Some(history_list), Some(history)) =
                (history_list_for_web_close.upgrade(), history_for_web_close.as_ref()) {
                close_tab(&notebook, &page, &tabs, &session_for_web_close, &web_context_for_web_close, &permission_manager_for_web_close,
                          &active_for_web_close, &next_for_web_close,
                          &controls_for_web_close, history, &history_list);
            }
        }
    });

    // A page may request a related browsing context via target=_blank/window.open().
    let weak_notebook_for_create = notebook.downgrade();
    let weak_tabs_for_create = Rc::downgrade(tabs);
    let session_for_create = session.clone();
    let web_context_for_create = web_context.clone();
    let permission_manager_for_create = Rc::clone(permission_manager);
    let active_for_create = Rc::clone(active_id);
    let next_for_create = Rc::clone(next_id);
    let controls_for_create = controls.clone();
    let history_for_create = history.cloned();
    let history_list_for_create = history_list.downgrade();
    web_view.connect_create(move |source_view, navigation_action| {
        // Reject unsolicited popups; keep new contexts requested by a user gesture.
        if !navigation_action.is_user_gesture() {
            return None;
        }

        let (Some(notebook), Some(tabs), Some(history), Some(history_list)) = (
            weak_notebook_for_create.upgrade(),
            weak_tabs_for_create.upgrade(),
            history_for_create.as_ref(),
            history_list_for_create.upgrade(),
        ) else {
            return None;
        };

        let popup = append_tab(
            &notebook, &tabs, &session_for_create, &web_context_for_create, &permission_manager_for_create,
            &active_for_create, &next_for_create, &controls_for_create,
            Some(history), &history_list, Some(source_view), true,
        );

        let weak_page = popup.1;
        let popup_view = popup.0;
        let weak_notebook = notebook.downgrade();
        popup_view.connect_ready_to_show(move |_| {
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
        Some(popup_view.upcast())
    });

    refresh_active(id, &Rc::downgrade(tabs), active_id, controls);
    (web_view, page.downgrade())
}

fn add_search_provider_option(
    provider: navigation::SearchProvider,
    menu: &gtk::Box,
    settings: &Rc<RefCell<settings::BrowserSettings>>,
    status: &gtk::Label,
    menu_button: &gtk::MenuButton,
) {
    let option = gtk::Button::with_label(&provider.name);
    option.set_halign(gtk::Align::Fill);
    option.set_hexpand(true);

    let settings_for_click = Rc::clone(settings);
    let status_for_click = status.downgrade();
    let menu_button_for_click = menu_button.downgrade();
    let provider_for_click = provider.clone();
    option.connect_clicked(move |_| {
        let Some(status) = status_for_click.upgrade() else { return };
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

        if let Some(button) = menu_button_for_click.upgrade() {
            button.set_label(&provider_for_click.name);
        }
        status.set_text(&format!("Buscador cambiado a {}", provider_for_click.name));
    });
    menu.append(&option);
}

#[cfg(test)]
mod permission_tests {
    use super::{permission_label, permission_origin};

    #[test]
    fn known_permission_types_have_specific_prompts() {
        assert_eq!(permission_label("WebKitGeolocationPermissionRequest"), Some("tu ubicación"));
        assert_eq!(permission_label("WebKitUserMediaPermissionRequest"), Some("tu cámara o micrófono"));
        assert_eq!(permission_label("WebKitNotificationPermissionRequest"), Some("mostrar notificaciones"));
        assert_eq!(permission_label("WebKitFullscreenPermissionRequest"), Some("usar pantalla completa"));
    }

    #[test]
    fn unknown_permission_types_are_not_approvable_by_default() {
        assert_eq!(permission_label("WebKitFuturePermissionRequest"), None);
        assert_eq!(permission_label("FutureGeolocationPermissionRequest"), None);
        assert_eq!(permission_label("WebKitGeolocationPermissionRequestV2"), None);
        assert_eq!(permission_label("NotWebKitNotificationPermissionRequest"), None);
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
        assert_eq!(permission_origin(Some("file:///tmp/example")), "origen desconocido");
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
                let dialog = gtk::MessageDialog::builder()
                    .message_type(gtk::MessageType::Error)
                    .buttons(gtk::ButtonsType::Close)
                    .text("No se pudo preparar el perfil del navegador")
                    .secondary_text(error)
                    .modal(true)
                    .build();
                dialog.connect_response(|dialog, _| dialog.close());
                dialog.present();
                return;
            }
        };
        let web_context = match webkit6::WebContext::default() {
            Some(context) => context,
            None => {
                let dialog = gtk::MessageDialog::builder()
                    .message_type(gtk::MessageType::Error)
                    .buttons(gtk::ButtonsType::Close)
                    .text("No se pudo obtener el contexto web de WebKit")
                    .secondary_text("WebKit no proporcionó su contexto predeterminado. No se crearán pestañas con contextos distintos.")
                    .modal(true)
                    .build();
                dialog.connect_response(|dialog, _| dialog.close());
                dialog.present();
                return;
            }
        };
        let permission_manager = match profile::permission_store_path()
            .and_then(PermissionManager::open)
        {
            Ok(manager) => Rc::new(RefCell::new(manager)),
            Err(error) => {
                let dialog = gtk::MessageDialog::builder()
                    .message_type(gtk::MessageType::Error)
                    .buttons(gtk::ButtonsType::Close)
                    .text("No se pudo cargar la política de permisos")
                    .secondary_text(format!("{error}. El archivo se conserva sin sobrescribirlo; no se iniciará el navegador con una política vacía."))
                    .modal(true)
                    .build();
                dialog.connect_response(|dialog, _| dialog.close());
                dialog.present();
                return;
            }
        };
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
        let tabs: Tabs = Rc::new(RefCell::new(HashMap::new()));
        let active_id = Rc::new(Cell::new(0_u32));
        let next_id = Rc::new(Cell::new(1_u32));
        let history = Rc::new(RefCell::new(VisitHistory::new(30)));

        let home = gtk::Button::with_label("⌂");
        home.set_tooltip_text(Some("Inicio"));
        let back = gtk::Button::with_label("←");
        back.set_tooltip_text(Some("Atrás"));
        let forward = gtk::Button::with_label("→");
        forward.set_tooltip_text(Some("Adelante"));
        let reload = gtk::Button::with_label("↻");
        reload.set_tooltip_text(Some("Recargar"));
        let stop = gtk::Button::with_label("×");
        stop.set_tooltip_text(Some("Detener"));
        let history_button = gtk::MenuButton::new();
        history_button.set_label("Historial");
        let downloads_button = gtk::MenuButton::new();
        downloads_button.set_label("Descargas");
        let downloads_popover = gtk::Popover::new();
        let downloads_list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        downloads_list.set_margin_top(8);
        downloads_list.set_margin_bottom(8);
        downloads_list.set_margin_start(8);
        downloads_list.set_margin_end(8);
        downloads_popover.set_child(Some(&downloads_list));
        downloads_button.set_popover(Some(&downloads_popover));
        downloads::attach(&session, &downloads_list);
        let history_popover = gtk::Popover::new();
        let history_list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        history_list.set_margin_top(8);
        history_list.set_margin_bottom(8);
        history_list.set_margin_start(8);
        history_list.set_margin_end(8);
        history_popover.set_child(Some(&history_list));
        history_button.set_popover(Some(&history_popover));
        let address = gtk::Entry::new();
        address.set_placeholder_text(Some("Buscar o escribir una dirección"));
        address.set_hexpand(true);
        let new_tab = gtk::Button::with_label("+");
        new_tab.set_tooltip_text(Some("Nueva pestaña"));
        let status = gtk::Label::new(Some("Página de inicio"));
        status.set_xalign(0.0);
        status.set_margin_start(8);
        status.set_margin_end(8);
        let threat_status = gtk::Label::new(Some("Lista local: preparando servicio…"));
        threat_status.set_xalign(0.0);
        threat_status.set_margin_start(8);
        threat_status.set_margin_end(8);
        threat_status.set_tooltip_text(Some(
            "El feed local todavía no está conectado a la política de navegación.",
        ));
        let threat_paths = profile::threat_cache_paths();
        let controls = Controls::new(&address, &status, &back, &forward, &reload, &stop, &home);

        let notebook = gtk::Notebook::new();
        notebook.set_scrollable(true);
        notebook.set_show_border(false);
        notebook.set_tab_pos(gtk::PositionType::Top);

        {
            let weak_tabs = Rc::downgrade(&tabs);
            let active = Rc::clone(&active_id);
            let controls = controls.clone();
            notebook.connect_switch_page(move |_notebook, page, _| {
                if let Some(tabs) = weak_tabs.upgrade() {
                    let selected = tabs.borrow().iter()
                        .find_map(|(id, tab)| (tab.page == *page).then_some(*id));
                    if let Some(id) = selected {
                        active.set(id);
                        refresh_active(id, &Rc::downgrade(&tabs), &active, &controls);
                    }
                }
            });
        }

        {
            let notebook = notebook.clone();
            let tabs = Rc::clone(&tabs);
            let session = session.clone();
            let web_context = web_context.clone();
            let permission_manager = Rc::clone(&permission_manager);
            let active = Rc::clone(&active_id);
            let next = Rc::clone(&next_id);
            let controls = controls.clone();
            let history = Rc::clone(&history);
            let history_list = history_list.downgrade();
            new_tab.connect_clicked(move |_| {
                if let Some(history_list) = history_list.upgrade() {
                    append_tab(&notebook, &tabs, &session, &web_context, &permission_manager, &active, &next, &controls,
                               Some(&history), &history_list, None, false);
                }
            });
        }

        for (button, action) in [(back.clone(), 0_u8), (forward.clone(), 1_u8),
                                 (reload.clone(), 2_u8), (stop.clone(), 3_u8)] {
            let weak_tabs = Rc::downgrade(&tabs);
            let active = Rc::clone(&active_id);
            button.connect_clicked(move |_| {
                let Some(tabs) = weak_tabs.upgrade() else { return };
                let Some(view) = active_view(&tabs, &active) else { return };
                match action {
                    0 if view.can_go_back() => view.go_back(),
                    1 if view.can_go_forward() => view.go_forward(),
                    2 => view.reload(),
                    3 => view.stop_loading(),
                    _ => {}
                }
            });
        }

        {
            let weak_tabs = Rc::downgrade(&tabs);
            let active = Rc::clone(&active_id);
            let settings_for_address = Rc::clone(&settings);
            address.connect_activate(move |entry| {
                let search_provider = settings_for_address.borrow().search_provider.clone();
                match navigation::resolve_input_with_provider(entry.text().as_str(), &search_provider) {
                    Ok(NavigationTarget::Url(uri)) | Ok(NavigationTarget::Search(uri)) => {
                        entry.remove_css_class("error");
                        entry.set_tooltip_text(None);
                        if let Some(tabs) = weak_tabs.upgrade() {
                            if let Some(tab) = tabs.borrow().get(&active.get()) {
                                tab.stack.set_visible_child_name("web");
                                tab.web_view.load_uri(uri.as_str());
                            }
                        }
                    }
                    Err(error) => {
                        entry.add_css_class("error");
                        entry.set_tooltip_text(Some(&error.to_string()));
                    }
                }
            });
        }

        {
            let weak_tabs = Rc::downgrade(&tabs);
            let active = Rc::clone(&active_id);
            let controls_for_home = controls.clone();
            home.connect_clicked(move |_| {
                if let Some(tabs) = weak_tabs.upgrade() {
                    let selected = tabs.borrow().get(&active.get())
                        .map(|tab| (tab.web_view.clone(), tab.stack.clone()));
                    if let Some((view, stack)) = selected {
                        if view.is_loading() { view.stop_loading(); }
                        stack.set_visible_child_name("start");
                        refresh_active(active.get(), &Rc::downgrade(&tabs), &active, &controls_for_home);
                    }
                }
            });
        }

        let search_button = gtk::MenuButton::new();
        search_button.set_label(&settings.borrow().search_provider.name);
        search_button.set_tooltip_text(Some("Elegir buscador"));
        let search_popover = gtk::Popover::new();
        let search_options = gtk::Box::new(gtk::Orientation::Vertical, 4);
        search_options.set_margin_top(8);
        search_options.set_margin_bottom(8);
        search_options.set_margin_start(8);
        search_options.set_margin_end(8);
        let search_heading = gtk::Label::new(Some("Buscar con"));
        search_heading.set_xalign(0.0);
        search_options.append(&search_heading);
        for provider in navigation::SearchProvider::built_in_providers() {
            add_search_provider_option(
                provider, &search_options, &settings, &status, &search_button,
            );
        }
        search_popover.set_child(Some(&search_options));
        search_button.set_popover(Some(&search_popover));

        let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        toolbar.append(&home);
        toolbar.append(&back);
        toolbar.append(&forward);
        toolbar.append(&reload);
        toolbar.append(&stop);
        toolbar.append(&history_button);
        toolbar.append(&downloads_button);
        toolbar.append(&search_button);
        toolbar.append(&address);
        toolbar.append(&new_tab);

        refresh_history_list(&history_list, &history, &Rc::downgrade(&tabs), &active_id);
        append_tab(&notebook, &tabs, &session, &web_context, &permission_manager, &active_id, &next_id, &controls,
                   Some(&history), &history_list, None, false);
        if let Some(error) = settings_error {
            status.set_text(&format!("No se pudo leer la configuración; se usan valores iniciales: {error}"));
        }

        let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
        root.append(&toolbar);
        root.append(&notebook);
        root.append(&status);
        root.append(&threat_status);

        match threat_paths {
            Ok((snapshot_path, state_path)) => {
                match threat_service::start_threat_service_async(snapshot_path, state_path) {
                    Ok(receiver) => {
                        let threat_status = threat_status.clone();
                        gtk::glib::timeout_add_local(
                            std::time::Duration::from_millis(100),
                            move || match receiver.try_recv() {
                                Ok(result) => {
                                    let freshness_text = match result.cache.as_ref() {
                                        Some(cache) => match cache.freshness {
                                            threat_state::CacheFreshness::Fresh => {
                                                format!("disponible · {} dominios · feed {}", cache.count, cache.updated_at)
                                            }
                                            threat_state::CacheFreshness::Stale => {
                                                format!("obsoleta · {} dominios · feed {}", cache.count, cache.updated_at)
                                            }
                                            threat_state::CacheFreshness::ClockSkew => {
                                                format!("reloj no confiable · {} dominios", cache.count)
                                            }
                                        },
                                        None => "no disponible; no se puede evaluar".to_string(),
                                    };
                                    let (update_text, update_error) = match &result.update {
                                        threat_service::ThreatUpdateStatus::NotNeeded => {
                                            ("sin actualización necesaria", None)
                                        }
                                        threat_service::ThreatUpdateStatus::Updated(_) => {
                                            ("actualizada", None)
                                        }
                                        threat_service::ThreatUpdateStatus::Failed(error) => {
                                            ("falló la actualización", Some(error.as_str()))
                                        }
                                    };
                                    threat_status.set_text(&format!(
                                        "Lista local: {freshness_text} · {update_text} · bloqueo aún no activado"
                                    ));
                                    let diagnostic = match (result.cache_error.as_deref(), update_error) {
                                        (Some(cache_error), Some(update_error)) => Some(format!(
                                            "Error al cargar la caché anterior: {cache_error}\nError de actualización/verificación: {update_error}"
                                        )),
                                        (Some(cache_error), None) => Some(format!(
                                            "Error al cargar la caché: {cache_error}"
                                        )),
                                        (None, Some(update_error)) => Some(format!(
                                            "Error de actualización/verificación: {update_error}"
                                        )),
                                        (None, None) => None,
                                    };
                                    threat_status.set_tooltip_text(diagnostic.as_deref());
                                    gtk::glib::ControlFlow::Break
                                }
                                Err(std::sync::mpsc::TryRecvError::Empty) => {
                                    gtk::glib::ControlFlow::Continue
                                }
                                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                    threat_status.set_text(
                                        "Lista local: el servicio terminó sin entregar un resultado",
                                    );
                                    gtk::glib::ControlFlow::Break
                                }
                            },
                        );
                    }
                    Err(error) => threat_status.set_text(&format!(
                        "Lista local: no se pudo iniciar el servicio · {error}"
                    )),
                }
            }
            Err(error) => threat_status.set_text(&format!(
                "Lista local: no se pudo preparar el almacenamiento · {error}"
            )),
        }

        let window = gtk::ApplicationWindow::builder()
            .application(app).title("Caldris").default_width(1100)
            .default_height(760).child(&root).build();

        // Browser-standard shortcuts: keep them on the window so they work
        // whether focus is in the page or in the toolbar.
        let keys = gtk::EventControllerKey::new();
        let address_for_keys = address.clone();
        let notebook_for_keys = notebook.clone();
        let tabs_for_keys = Rc::clone(&tabs);
        let session_for_keys = session.clone();
        let context_for_keys = web_context.clone();
        let permissions_for_keys = Rc::clone(&permission_manager);
        let active_for_keys = Rc::clone(&active_id);
        let next_for_keys = Rc::clone(&next_id);
        let controls_for_keys = controls.clone();
        let history_for_keys = Rc::clone(&history);
        let history_list_for_keys = history_list.clone();
        let status_for_keys = status.clone();
        keys.connect_key_pressed(move |_controller, key, _keycode, state| {
            if !state.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                return gtk::glib::Propagation::Proceed;
            }

            match key {
                gtk::gdk::Key::l => {
                    address_for_keys.grab_focus();
                    address_for_keys.select_region(0, -1);
                }
                gtk::gdk::Key::t => {
                    append_tab(
                        &notebook_for_keys, &tabs_for_keys, &session_for_keys,
                        &context_for_keys, &permissions_for_keys, &active_for_keys,
                        &next_for_keys, &controls_for_keys, Some(&history_for_keys),
                        &history_list_for_keys, None, false,
                    );
                }
                gtk::gdk::Key::r => {
                    if let Some(view) = active_view(&tabs_for_keys, &active_for_keys) {
                        view.reload();
                    }
                }
                gtk::gdk::Key::w => {
                    if let Some(index) = notebook_for_keys.current_page() {
                        if let Some(page) = notebook_for_keys.nth_page(Some(index)) {
                            close_tab(
                                &notebook_for_keys, &page, &tabs_for_keys,
                                &session_for_keys, &context_for_keys,
                                &permissions_for_keys, &active_for_keys,
                                &next_for_keys, &controls_for_keys,
                                &history_for_keys, &history_list_for_keys,
                            );
                        }
                    }
                }
                _ => return gtk::glib::Propagation::Proceed,
            }

            status_for_keys.set_tooltip_text(Some(
                "Atajos: Ctrl+L dirección · Ctrl+T nueva pestaña · Ctrl+W cerrar pestaña · Ctrl+R recargar",
            ));
            gtk::glib::Propagation::Stop
        });
        window.add_controller(keys);

        window.present();
        *controller.borrow_mut() = Some(BrowserController {
            window, notebook, tabs, session, web_context, permission_manager, active_id, next_id, controls, history, history_list,
        });
        });
    }
    app.run()
}

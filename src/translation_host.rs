//! Dedicated, non-tab WebView that bridges Rust commands to the isolated worker.
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use webkit6::{
    NavigationPolicyDecision, PolicyDecisionType, WebContext, UserContentManager, WebView,
    glib::prelude::Cast,
    prelude::*,
};

use crate::translation::{WorkerCommand, WorkerEvent};

const CHANNEL: &str = "kalsitTranslation";
const HOST_URI: &str = "kalsit-translation://assets/translation/host.html";
const MAX_BRIDGE_MESSAGE_BYTES: usize = 128 * 1024;
const MAX_QUEUED_EVENTS: usize = 32;

#[derive(Debug, Default)]
struct HostState {
    ready: Cell<bool>,
    error: RefCell<Option<String>>,
    events: RefCell<VecDeque<WorkerEvent>>,
    event_handler: RefCell<Option<Box<dyn Fn(WorkerEvent)>>>,
}

/// Owns the private WebView and its bounded native event queue.
///
/// The view is deliberately not inserted into the browser's tab model. It loads
/// only the packaged internal host document; page content never receives this
/// message channel.
pub struct TranslationHost {
    view: WebView,
    attached: Cell<bool>,
    started: Cell<bool>,
    // Keep the manager alive for exactly as long as its WebView/channel.
    manager: UserContentManager,
    state: Rc<HostState>,
}

impl TranslationHost {
    pub fn new(context: &WebContext) -> Result<Self, String> {
        let manager = UserContentManager::new();
        let state = Rc::new(HostState::default());
        let state_for_messages = Rc::clone(&state);

        // Connect before registering the handler to avoid losing an early message.
        manager.connect_script_message_received(Some(CHANNEL), move |_manager, value| {
            let serialized = value.to_string();
            if serialized.len() > MAX_BRIDGE_MESSAGE_BYTES {
                *state_for_messages.error.borrow_mut() =
                    Some("El mensaje del host supera el límite permitido".to_string());
                return;
            }
            let message: serde_json::Value = match serde_json::from_str(&serialized) {
                Ok(message) => message,
                Err(error) => {
                    *state_for_messages.error.borrow_mut() =
                        Some(format!("Mensaje inválido del host de traducción: {error}"));
                    return;
                }
            };

            match message.get("kind").and_then(serde_json::Value::as_str) {
                Some("host-ready") => state_for_messages.ready.set(true),
                Some("host-error") | Some("worker-fatal") => {
                    let detail = message.get("message")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("Error desconocido en el host de traducción");
                    *state_for_messages.error.borrow_mut() = Some(detail.to_string());
                }
                Some("worker-event") => {
                    let Some(payload) = message.get("payload") else { return };
                    match serde_json::from_value::<WorkerEvent>(payload.clone()) {
                        Ok(event) => {
                            let handler = state_for_messages.event_handler.borrow();
                            if let Some(handler) = handler.as_ref() {
                                // WebKit delivers this signal on the GTK main context.
                                // Dispatch directly so responses are not stranded in a queue.
                                handler(event);
                            } else {
                                let mut events = state_for_messages.events.borrow_mut();
                                if events.len() >= MAX_QUEUED_EVENTS {
                                    *state_for_messages.error.borrow_mut() =
                                        Some("La cola de eventos del traductor está llena".to_string());
                                } else {
                                    events.push_back(event);
                                }
                            }
                        },
                        Err(error) => {
                            *state_for_messages.error.borrow_mut() =
                                Some(format!("Evento del Worker no válido: {error}"));
                        }
                    }
                }
                _ => {
                    *state_for_messages.error.borrow_mut() =
                        Some("El host envió un tipo de mensaje desconocido".to_string());
                }
            }
        });

        if !manager.register_script_message_handler(CHANNEL, None) {
            return Err("WebKit no pudo registrar el canal nativo del traductor".into());
        }

        let view = WebView::builder()
            .web_context(context)
            .user_content_manager(&manager)
            .build();

        // This WebView is a privileged bridge, not a general browser surface.
        // Only the packaged host document may be a navigation target.
        view.connect_decide_policy(|_view, decision, decision_type| match decision_type {
            PolicyDecisionType::NavigationAction => {
                let allowed = decision
                    .dynamic_cast_ref::<NavigationPolicyDecision>()
                    .and_then(|navigation| navigation.navigation_action())
                    .and_then(|action| action.request())
                    .and_then(|request| request.uri())
                    .is_some_and(|uri| is_authorized_host_navigation(uri.as_str()));

                if allowed {
                    decision.use_();
                } else {
                    decision.ignore();
                }
                true
            }
            PolicyDecisionType::NewWindowAction => {
                decision.ignore();
                true
            }
            _ => false,
        });

        let state_for_load = Rc::clone(&state);
        view.connect_load_failed(move |_view, _event, failing_uri, error| {
            state_for_load.ready.set(false);
            *state_for_load.error.borrow_mut() = Some(if failing_uri == HOST_URI {
                format!("No se pudo cargar el host interno de traducción: {error}")
            } else {
                "El WebView interno intentó cargar un recurso distinto del host autorizado".to_string()
            });
            true
        });

        let state_for_process = Rc::clone(&state);
        view.connect_web_process_terminated(move |_view, reason| {
            state_for_process.ready.set(false);
            *state_for_process.error.borrow_mut() = Some(format!(
                "El proceso WebKit del traductor terminó inesperadamente: {reason:?}"
            ));
        });

        Ok(Self {
            view,
            attached: Cell::new(false),
            started: Cell::new(false),
            manager,
            state,
        })
    }

    /// Attach the worker host to the browser window without taking visible space.
    pub fn attach_to_overlay(&self, overlay: &webkit6::gtk::Overlay) {
        if self.attached.replace(true) {
            return;
        }
        self.view.set_size_request(1, 1);
        self.view.set_halign(webkit6::gtk::Align::Start);
        self.view.set_valign(webkit6::gtk::Align::Start);
        self.view.set_opacity(0.0);
        self.view.set_can_target(false);
        self.view.set_focusable(false);
        overlay.add_overlay(&self.view);
    }

    /// Start loading only after the overlay is attached and its widget is mapped.
    pub fn start(&self) {
        if !self.attached.get() || self.started.replace(true) {
            return;
        }
        if self.view.is_mapped() {
            self.view.load_uri(HOST_URI);
        } else {
            self.view.connect_map(|view| view.load_uri(HOST_URI));
        }
    }

    pub fn is_ready(&self) -> bool {
        self.state.ready.get()
    }

    pub fn take_error(&self) -> Option<String> {
        self.state.error.borrow_mut().take()
    }

    pub fn take_events(&self) -> Vec<WorkerEvent> {
        self.state.events.borrow_mut().drain(..).collect()
    }

    /// Deliver future Worker events directly on the GTK main context.
    /// Events received before a handler is installed remain available through take_events().
    pub fn set_event_handler(&self, handler: impl Fn(WorkerEvent) + 'static) {
        let mut state_handler = self.state.event_handler.borrow_mut();
        *state_handler = Some(Box::new(handler));
        let queued = self.take_events();
        if let Some(callback) = state_handler.as_ref() {
            for event in queued {
                callback(event);
            }
        }
    }

    /// Send one typed command after the internal host has announced readiness.
    pub fn send(&self, command: &WorkerCommand) -> Result<(), String> {
        if !self.is_ready() {
            return Err("El host interno del traductor todavía no está listo".into());
        }
        let json = serde_json::to_string(command)
            .map_err(|error| format!("No se pudo serializar el comando: {error}"))?;
        let script = format!("window.KalsitTranslation.send({json});");
        self.view.evaluate_javascript(
            &script,
            None,
            Some(HOST_URI),
            None::<&webkit6::gio::Cancellable>,
            |result| {
                if let Err(error) = result {
                    eprintln!("No se pudo enviar un comando al Worker de traducción: {error}");
                }
            },
        );
        Ok(())
    }

    pub fn shutdown(&self) {
        if !self.is_ready() {
            return;
        }
        let _ = self.send(&WorkerCommand::Shutdown);
        self.state.ready.set(false);
    }
}

impl Drop for TranslationHost {
    fn drop(&mut self) {
        self.state.ready.set(false);
        self.manager.unregister_script_message_handler(CHANNEL, None);
        self.view.stop_loading();
    }
}


fn is_authorized_host_navigation(uri: &str) -> bool {
    uri == HOST_URI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_exact_host_document_is_navigable() {
        assert!(is_authorized_host_navigation(HOST_URI));
        assert!(!is_authorized_host_navigation("https://example.com/"));
        assert!(!is_authorized_host_navigation("kalsit-translation://assets/translation/worker.js"));
        assert!(!is_authorized_host_navigation("kalsit-translation://assets/translation/host.html#external"));
        assert!(!is_authorized_host_navigation("kalsit-translation://other/translation/host.html"));
    }
}

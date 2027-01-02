//! Inicialización de servicios compartidos del navegador.

use std::{
    cell::RefCell,
    rc::Rc,
    sync::mpsc::TryRecvError,
    time::Duration,
};

use rhovian_browser::{
    permission_store::PermissionManager,
    profile,
};
use webkit6::{gtk, prelude::*};

use crate::{
    history::VisitHistory,
    settings,
    threat_runtime::ThreatRuntime,
    threat_service::{ThreatServiceResult, ThreatUpdateStatus, start_threat_service_async},
};

pub(crate) struct BrowserRuntime {
    pub(crate) session: webkit6::NetworkSession,
    pub(crate) web_context: webkit6::WebContext,
    pub(crate) permission_manager: Rc<RefCell<PermissionManager>>,
    pub(crate) threat_runtime: Rc<RefCell<ThreatRuntime>>,
    pub(crate) settings: Rc<RefCell<settings::BrowserSettings>>,
    pub(crate) settings_error: Option<String>,
    pub(crate) history: Rc<RefCell<VisitHistory>>,
}

pub(crate) struct BrowserRuntimeError {
    pub(crate) title: &'static str,
    pub(crate) detail: String,
}

impl BrowserRuntime {
    /// Prepares the persistent browser services before composing the GTK window.
    pub(crate) fn initialize() -> Result<Self, BrowserRuntimeError> {
        let session = profile::create_persistent_session().map_err(|error| {
            BrowserRuntimeError {
                title: "No se pudo preparar el perfil del navegador",
                detail: error,
            }
        })?;

        let web_context = webkit6::WebContext::default().ok_or_else(|| {
            BrowserRuntimeError {
                title: "No se pudo obtener el contexto web de WebKit",
                detail: "WebKit no proporcionó su contexto predeterminado. No se crearán pestañas con contextos distintos.".to_string(),
            }
        })?;

        let permission_manager = profile::permission_store_path()
            .and_then(PermissionManager::open)
            .map(|manager| Rc::new(RefCell::new(manager)))
            .map_err(|error| BrowserRuntimeError {
                title: "No se pudo cargar la política de permisos",
                detail: format!("{error}. El archivo se conserva sin sobrescribirlo; no se iniciará el navegador con una política vacía."),
            })?;

        // WebKit needs notification decisions before each new web process starts.
        // Temporary tab overrides are excluded because this API is process-scoped.
        let manager_for_notifications = Rc::clone(&permission_manager);
        web_context.connect_initialize_notification_permissions(move |context| {
            let (allowed_uris, disallowed_uris) = {
                let manager = manager_for_notifications.borrow();
                manager.document().notification_origins()
            };
            let allowed: Vec<_> = allowed_uris
                .iter()
                .map(|uri| webkit6::SecurityOrigin::for_uri(uri))
                .collect();
            let disallowed: Vec<_> = disallowed_uris
                .iter()
                .map(|uri| webkit6::SecurityOrigin::for_uri(uri))
                .collect();

            let allowed_refs: Vec<&webkit6::SecurityOrigin> = allowed.iter().collect();
            let disallowed_refs: Vec<&webkit6::SecurityOrigin> = disallowed.iter().collect();
            context.initialize_notification_permissions(&allowed_refs, &disallowed_refs);
        });

        let threat_runtime = start_threat_runtime();
        let settings_result = settings::BrowserSettings::load();
        let settings_error = settings_result.as_ref().err().cloned();
        let settings = Rc::new(RefCell::new(settings_result.unwrap_or_default()));
        let history = Rc::new(RefCell::new(VisitHistory::load(30).unwrap_or_else(|error| {
            eprintln!("No se pudo cargar el historial guardado; se conserva el archivo existente: {error}");
            VisitHistory::new(30)
        })));

        Ok(Self {
            session,
            web_context,
            permission_manager,
            threat_runtime,
            settings,
            settings_error,
            history,
        })
    }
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


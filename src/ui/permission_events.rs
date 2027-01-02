//! Integración de las decisiones de permisos persistentes con WebKitGTK.

use std::{cell::RefCell, rc::Rc};

use rhovian_browser::permission_store::PermissionManager;
use rhovian_browser::permissions::{Capability, Decision, OriginKey, PermissionKey};
use webkit6::prelude::*;

/// Responde a las consultas de estado de permisos usando la política por pestaña.
pub(crate) fn attach_query_state_event(
    web_view: &webkit6::WebView,
    tab_id: u32,
    manager: &Rc<RefCell<PermissionManager>>,
) {
    let manager = Rc::clone(manager);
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
        let decision = manager.borrow().decide(u64::from(tab_id), &key);
        let state = match decision {
            Decision::Ask => webkit6::PermissionState::Prompt,
            Decision::Allow => webkit6::PermissionState::Granted,
            Decision::Deny => webkit6::PermissionState::Denied,
        };
        query.finish(state);
        true
    });
}

//! Creación segura de pestañas relacionadas solicitadas por una página.

use crate::{append_tab, TabCreationContext, TabOpenOptions};
use webkit6::prelude::*;

/// Permite popups únicamente cuando WebKit informa de un gesto del usuario.
/// La página permanece oculta hasta que la nueva vista esté lista para mostrarse.
pub(crate) fn attach_create_event(
    web_view: &webkit6::WebView,
    context: &TabCreationContext<'_>,
) {
    let weak_tab_view = context.tab_view.downgrade();
    let weak_tabs = std::rc::Rc::downgrade(context.tabs);
    let session = context.session.clone();
    let settings = std::rc::Rc::clone(context.settings);
    let web_context = context.web_context.clone();
    let permission_manager = std::rc::Rc::clone(context.permission_manager);
    let threat_runtime = std::rc::Rc::clone(context.threat_runtime);
    let active_id = std::rc::Rc::clone(context.active_id);
    let next_id = std::rc::Rc::clone(context.next_id);
    let controls = context.controls.clone();
    let history = context.history.cloned();
    let weak_history_list = context.history_list.downgrade();
    let tab_strip = context.tab_strip.cloned();

    web_view.connect_create(move |source_view, navigation_action| {
        if !navigation_action.is_user_gesture() {
            return None;
        }

        let (Some(tab_view), Some(tabs), Some(history_list)) = (
            weak_tab_view.upgrade(),
            weak_tabs.upgrade(),
            weak_history_list.upgrade(),
        ) else {
            return None;
        };

        let popup = append_tab(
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
                history: history.as_ref(),
                history_list: &history_list,
                tab_strip: tab_strip.as_ref(),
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
}

//! Browser-level context-menu actions for WebKit views.

use std::{cell::RefCell, rc::Rc};

use webkit6::prelude::*;

use crate::{append_tab, TabCreationContext, TabOpenOptions};
use super::gtk;

/// Adds a safe browser action for opening links and images in a related tab.
pub(crate) fn attach(web_view: &webkit6::WebView, context: &TabCreationContext<'_>) {
    let context_target_uri = Rc::new(RefCell::new(None::<String>));
    let open_context_target = gtk::gio::SimpleAction::new("open-context-target-in-new-tab", None);
    let action_group = gtk::gio::SimpleActionGroup::new();
    action_group.add_action(&open_context_target);
    web_view.insert_action_group("kalsit", Some(&action_group));

    let weak_tab_view = context.tab_view.downgrade();
    let weak_tabs = Rc::downgrade(context.tabs);
    let source_view = web_view.downgrade();
    let settings = Rc::clone(context.settings);
    let session = context.session.clone();
    let web_context = context.web_context.clone();
    let permission_manager = Rc::clone(context.permission_manager);
    let threat_runtime = Rc::clone(context.threat_runtime);
    let active_id = Rc::clone(context.active_id);
    let next_id = Rc::clone(context.next_id);
    let controls = context.controls.clone();
    let history = context.history.cloned();
    let history_list = context.history_list.downgrade();
    let target_for_action = Rc::clone(&context_target_uri);

    open_context_target.connect_activate(move |_, _| {
        let Some(uri) = target_for_action.borrow_mut().take() else { return; };
        let (Some(tab_view), Some(tabs), Some(source_view), Some(history_list)) = (
            weak_tab_view.upgrade(), weak_tabs.upgrade(), source_view.upgrade(), history_list.upgrade(),
        ) else { return; };
        let (new_view, _) = append_tab(
            &TabCreationContext {
                tab_view: &tab_view, tabs: &tabs, settings: &settings, session: &session,
                web_context: &web_context, permission_manager: &permission_manager,
                threat_runtime: &threat_runtime, active_id: &active_id, next_id: &next_id,
                controls: &controls, history: history.as_ref(), history_list: &history_list,
            },
            TabOpenOptions { related_source: Some(&source_view), defer_presentation: false },
        );
        new_view.load_uri(&uri);
    });

    let target_for_menu = Rc::clone(&context_target_uri);
    let action_for_menu = open_context_target.clone();
    web_view.connect_context_menu(move |_view, menu, hit_test| {
        let is_link = hit_test.context_is_link();
        let raw_target = if is_link { hit_test.link_uri() }
            else if hit_test.context_is_image() { hit_test.image_uri() }
            else { None };
        let Some(raw_target) = raw_target else {
            *target_for_menu.borrow_mut() = None;
            return false;
        };
        let Ok(parsed) = url::Url::parse(raw_target.as_str()) else {
            *target_for_menu.borrow_mut() = None;
            return false;
        };
        if !matches!(parsed.scheme(), "http" | "https")
            || !parsed.username().is_empty() || parsed.password().is_some()
        {
            *target_for_menu.borrow_mut() = None;
            return false;
        }
        *target_for_menu.borrow_mut() = Some(parsed.to_string());
        let label = if is_link { "Abrir enlace en una pestaña nueva" }
            else { "Abrir imagen en una pestaña nueva" };
        let item = webkit6::ContextMenuItem::from_gaction(&action_for_menu, label, None);
        menu.prepend(&item);
        false
    });

    let target_for_dismiss = Rc::clone(&context_target_uri);
    web_view.connect_context_menu_dismissed(move |_| {
        *target_for_dismiss.borrow_mut() = None;
    });
}

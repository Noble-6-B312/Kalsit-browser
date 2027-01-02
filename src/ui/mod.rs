//! Componentes y tipos de interfaz GTK de Kalsit.
//! La composición principal sigue en main.rs; los componentes reutilizables
//! y los tipos compartidos se organizan en módulos especializados.

pub(crate) mod browser_controller;
pub(crate) mod controls;
pub(crate) mod context_menu;
pub(crate) mod tab_lifecycle;
pub(crate) mod menu;
pub(crate) mod popup;
pub(crate) mod permission_events;
pub(crate) mod settings_window;
pub(crate) mod new_tab;
pub(crate) mod toolbar;
pub(crate) mod tabs;

// Mantener el mismo GTK que utiliza WebKitGTK en main.rs.
pub(crate) use webkit6::{gtk, prelude::*};
pub(crate) use controls::Controls;
pub(crate) use tabs::Tabs;

// Contexto compartido definido en el crate root.
pub(crate) use crate::{
    START_SHORTCUTS, add_search_provider_option, append_removable_start_shortcut,
    append_start_shortcut, background_id, background_index, bookmarks, kalsit_asset_image,
    navigation, register_search_provider_button, search_provider_icon, set_start_background,
    settings, shared_start_background_texture,
};
pub(crate) use rhovian_browser::profile;

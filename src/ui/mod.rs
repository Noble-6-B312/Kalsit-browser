//! Vistas GTK de Kalsit. El estado del navegador permanece en main.rs.

pub(crate) mod new_tab;
pub(crate) mod toolbar;
pub(crate) mod menu;

// Mantener el mismo GTK que utiliza WebKitGTK en main.rs.
pub(crate) use webkit6::{gtk, prelude::*};

// Contexto compartido definido en el crate root.
pub(crate) use crate::{
    Tabs, Controls, START_SHORTCUTS,
    bookmarks, navigation, settings,
    shared_start_background_texture, set_start_background,
    kalsit_asset_image, search_provider_icon,
    register_search_provider_button, add_search_provider_option,
    append_start_shortcut, append_removable_start_shortcut,
    background_index, background_id,
};
pub(crate) use rhovian_browser::profile;

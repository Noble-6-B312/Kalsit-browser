use std::{cell::RefCell, rc::Rc};

use super::*;

/// Construye la página de nueva pestaña. El estado del navegador y sus callbacks
/// se reciben desde main.rs; el módulo no crea un segundo estado global.
pub(crate) fn build(
    stack: &gtk::Stack,
    tabs: &Tabs,
    id: u32,
    settings: &Rc<RefCell<settings::BrowserSettings>>,
    controls: &Controls,
    web_view: &webkit6::WebView,
) {
    let start = gtk::Overlay::new();
    start.add_css_class("kalsit-start");
    start.set_halign(gtk::Align::Fill);
    start.set_valign(gtk::Align::Fill);
    start.set_hexpand(true);
    start.set_vexpand(true);
    let background_picture = gtk::Picture::new();
    let background_texture = shared_start_background_texture();
    background_picture.set_paintable(Some(&background_texture));
    background_picture.set_content_fit(gtk::ContentFit::Cover);
    background_picture.set_can_shrink(true);
    background_picture.set_hexpand(true);
    background_picture.set_vexpand(true);
    start.set_child(Some(&background_picture));
    let shade = gtk::Box::new(gtk::Orientation::Vertical, 0);
    shade.add_css_class("kalsit-start-shade");
    shade.set_hexpand(true);
    shade.set_vexpand(true);
    shade.set_can_target(false);
    start.add_overlay(&shade);
    set_start_background(
        &start,
        &background_picture,
        settings.borrow().start_background.as_str(),
    );
    let start_content = gtk::Box::new(gtk::Orientation::Vertical, 24);
    start_content.set_halign(gtk::Align::Fill);
    start_content.set_valign(gtk::Align::Center);
    start_content.set_margin_top(8);
    start_content.set_margin_bottom(8);
    start_content.set_hexpand(true);
    start_content.set_margin_start(12);
    start_content.set_margin_end(12);
    let heading_row = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    heading_row.set_halign(gtk::Align::Center);
    heading_row.set_valign(gtk::Align::Center);
    let logo = kalsit_asset_image("dragon", 100);
    logo.add_css_class("kalsit-start-logo");
    heading_row.append(&logo);
    let brand_column = gtk::Box::new(gtk::Orientation::Vertical, 2);
    brand_column.set_valign(gtk::Align::Center);
    let brand_title = gtk::Label::new(Some("Kalsit"));
    brand_title.add_css_class("kalsit-start-brand");
    brand_title.set_xalign(0.0);
    let brand_subtitle = gtk::Label::new(Some("Navega. Descubre. Explora."));
    brand_subtitle.add_css_class("kalsit-start-subtitle");
    brand_subtitle.set_xalign(0.0);
    brand_column.append(&brand_title);
    brand_column.append(&brand_subtitle);
    heading_row.append(&brand_column);
    let search = gtk::Entry::new();
    search.add_css_class("kalsit-start-search");
    search.set_placeholder_text(Some("Buscar en la web..."));
    search.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );
    search.set_width_chars(12);
    search.set_max_width_chars(52);
    search.set_halign(gtk::Align::Fill);
    search.set_valign(gtk::Align::Center);
    search.set_hexpand(true);
    if let Some(address) = controls.address.upgrade() {
        let address_ref = address.downgrade();
        search.connect_activate(move |entry| {
            if let Some(address) = address_ref.upgrade() {
                address.set_text(entry.text().as_str());
                address.emit_by_name::<()>("activate", &[]);
            }
        });
    }
    let search_row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    search_row.add_css_class("kalsit-search-pill");
    search_row.set_halign(gtk::Align::Fill);
    search_row.set_hexpand(true);
    search_row.set_height_request(44);
    let start_search_button = gtk::MenuButton::new();
    start_search_button.set_valign(gtk::Align::Center);
    let provider_content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    provider_content.set_valign(gtk::Align::Center);
    provider_content.append(&search_provider_icon(&settings.borrow().search_provider.id));
    let provider_name = gtk::Label::new(Some(&settings.borrow().search_provider.name));
    provider_name.add_css_class("kalsit-search-provider-name");
    provider_content.append(&provider_name);
    provider_content.append(&gtk::Image::from_icon_name("pan-down-symbolic"));
    start_search_button.set_child(Some(&provider_content));
    register_search_provider_button(&start_search_button);
    start_search_button.set_tooltip_text(Some("Cambiar buscador"));
    start_search_button.add_css_class("kalsit-toolbar-menu");
    let start_search_popover = gtk::Popover::new();
    let start_search_options = gtk::Box::new(gtk::Orientation::Vertical, 4);
    start_search_options.set_margin_top(8);
    start_search_options.set_margin_bottom(8);
    start_search_options.set_margin_start(8);
    start_search_options.set_margin_end(8);
    start_search_popover.set_child(Some(&start_search_options));
    start_search_button.set_popover(Some(&start_search_popover));
    if let Some(status) = controls.status.upgrade() {
        let providers = navigation::SearchProvider::built_in_providers();
        for provider in providers.iter().cloned() {
            add_search_provider_option(provider, &start_search_options, settings, &status);
        }
        if !providers
            .iter()
            .any(|provider| provider.id == settings.borrow().search_provider.id)
        {
            add_search_provider_option(
                settings.borrow().search_provider.clone(),
                &start_search_options,
                settings,
                &status,
            );
        }
    }
    search_row.append(&search);
    start_search_button.set_halign(gtk::Align::End);
    start_search_button.set_valign(gtk::Align::Center);
    search_row.append(&start_search_button);
    let shortcuts = gtk::FlowBox::new();
    shortcuts.set_halign(gtk::Align::Fill);
    shortcuts.set_hexpand(true);
    shortcuts.set_selection_mode(gtk::SelectionMode::None);
    shortcuts.add_css_class("kalsit-shortcuts-grid");
    shortcuts.set_max_children_per_line(6);
    shortcuts.set_min_children_per_line(1);
    shortcuts.set_homogeneous(true);
    shortcuts.set_margin_bottom(56);
    shortcuts.set_row_spacing(14);
    shortcuts.set_column_spacing(14);
    for (label, icon_name, uri) in [
        ("YouTube", "youtube", "https://www.youtube.com/"),
        ("Discord", "discord", "https://discord.com/app"),
        ("GitHub", "github", "https://github.com/"),
        ("Steam", "steam", "https://store.steampowered.com/"),
    ] {
        append_start_shortcut(&shortcuts, tabs, id, label, icon_name, uri);
    }
    let start_shortcuts_store = START_SHORTCUTS.with(|cell| {
        cell.get_or_init(|| {
            match profile::start_shortcuts_path().and_then(bookmarks::BookmarkStore::load_from_path)
            {
                Ok(store) => Some(Rc::new(RefCell::new(store))),
                Err(error) => {
                    eprintln!("No se pudieron cargar los accesos personalizados: {error}");
                    None
                }
            }
        })
        .clone()
    });
    if let Some(store) = &start_shortcuts_store {
        for entry in store.borrow().entries().to_vec() {
            append_removable_start_shortcut(
                &shortcuts,
                tabs,
                id,
                &entry.title,
                &entry.url,
                store,
                &controls.status,
            );
        }
    }
    let add_shortcut = gtk::Button::new();
    let add_content = gtk::Box::new(gtk::Orientation::Vertical, 5);
    add_content.set_halign(gtk::Align::Center);
    add_content.set_valign(gtk::Align::Center);
    let add_tile = gtk::Box::new(gtk::Orientation::Vertical, 0);
    add_tile.set_size_request(88, 64);
    add_tile.set_halign(gtk::Align::Fill);
    add_tile.set_valign(gtk::Align::Fill);
    add_tile.set_homogeneous(true);
    add_tile.add_css_class("kalsit-shortcut-icon-tile");
    let add_icon = gtk::Image::from_icon_name("list-add-symbolic");
    add_icon.set_pixel_size(32);
    add_icon.set_halign(gtk::Align::Center);
    add_icon.set_valign(gtk::Align::Center);
    add_icon.set_margin_start(4);
    add_tile.append(&add_icon);
    add_content.append(&add_tile);
    let add_label = gtk::Label::new(Some("Agregar"));
    add_label.add_css_class("kalsit-shortcut-label");
    add_content.append(&add_label);
    add_shortcut.set_child(Some(&add_content));
    add_shortcut.add_css_class("kalsit-shortcut");
    let shortcuts_weak = shortcuts.downgrade();
    let store_for_add = start_shortcuts_store.clone();
    let status_for_add = controls.status.clone();
    let tabs_weak = Rc::downgrade(tabs);
    add_shortcut.connect_clicked(move |add_button| {
        let add_button = add_button.clone();
        let Some(shortcuts) = shortcuts_weak.upgrade() else {
            return;
        };
        let Some(parent) = shortcuts
            .root()
            .and_then(|root| root.downcast::<gtk::Window>().ok())
        else {
            return;
        };
        let dialog = gtk::Window::new();
        dialog.set_title(Some("Agregar acceso"));
        dialog.set_transient_for(Some(&parent));
        dialog.set_modal(true);
        dialog.set_default_width(360);
        dialog.set_resizable(false);
        let form = gtk::Box::new(gtk::Orientation::Vertical, 10);
        form.set_margin_top(18);
        form.set_margin_bottom(18);
        form.set_margin_start(18);
        form.set_margin_end(18);
        let name_entry = gtk::Entry::new();
        name_entry.set_placeholder_text(Some("Nombre del acceso"));
        let url_entry = gtk::Entry::new();
        url_entry.set_placeholder_text(Some("https://ejemplo.com"));
        url_entry.set_input_purpose(gtk::InputPurpose::Url);
        form.append(&name_entry);
        form.append(&url_entry);
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        actions.set_halign(gtk::Align::End);
        let cancel = gtk::Button::with_label("Cancelar");
        let save = gtk::Button::with_label("Guardar");
        save.add_css_class("suggested-action");
        actions.append(&cancel);
        actions.append(&save);
        form.append(&actions);
        dialog.set_child(Some(&form));
        let dialog_cancel = dialog.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(d) = dialog_cancel.upgrade() {
                d.close();
            }
        });
        let dialog_save = dialog.downgrade();
        let store_save = store_for_add.clone();
        let status_save = status_for_add.clone();
        let shortcuts_save = shortcuts.downgrade();
        let tabs_save = tabs_weak.clone();
        let name_save = name_entry.clone();
        let url_save = url_entry.clone();
        let add_save = add_button.clone();
        save.connect_clicked(move |_| {
            let Some(store) = &store_save else {
                if let Some(status) = status_save.upgrade() {
                    status
                        .set_text("No se pudo abrir el almacenamiento de accesos personalizados.");
                }
                return;
            };
            let title = name_save.text().to_string();
            let url = url_save.text().to_string();
            if let Err(error) = store.borrow_mut().add(&title, &url) {
                if let Some(status) = status_save.upgrade() {
                    status.set_text(&format!("No se pudo guardar el acceso: {error}"));
                }
                return;
            }
            if let (Some(flow), Some(tabs)) = (shortcuts_save.upgrade(), tabs_save.upgrade()) {
                append_removable_start_shortcut(
                    &flow,
                    &tabs,
                    id,
                    title.trim(),
                    &url,
                    store,
                    &status_save,
                );
                if let Some(child) = add_save.parent().and_downcast::<gtk::FlowBoxChild>() {
                    child.set_child(None::<&gtk::Widget>);
                    flow.remove(&child);
                    flow.append(&add_save);
                }
            }
            if let Some(d) = dialog_save.upgrade() {
                d.close();
            }
        });
        dialog.present();
    });
    shortcuts.append(&add_shortcut);

    let heading_clamp = adw::Clamp::new();
    heading_clamp.set_maximum_size(600);
    heading_clamp.set_tightening_threshold(440);
    heading_clamp.set_hexpand(true);
    heading_clamp.set_child(Some(&heading_row));
    start_content.append(&heading_clamp);
    let search_clamp = adw::Clamp::new();
    search_clamp.set_maximum_size(600);
    search_clamp.set_tightening_threshold(600);
    search_clamp.set_hexpand(true);
    search_clamp.set_child(Some(&search_row));
    start_content.append(&search_clamp);
    let shortcuts_clamp = adw::Clamp::new();
    shortcuts_clamp.set_maximum_size(900);
    shortcuts_clamp.set_tightening_threshold(900);
    shortcuts_clamp.set_hexpand(true);
    shortcuts_clamp.set_child(Some(&shortcuts));
    start_content.append(&shortcuts_clamp);

    let background_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    background_row.set_halign(gtk::Align::End);
    background_row.set_valign(gtk::Align::End);
    background_row.set_margin_end(16);
    background_row.set_margin_bottom(14);
    let background_label = gtk::Label::new(Some("Paisaje"));
    background_label.add_css_class("kalsit-background-label");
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
    background_picker.set_tooltip_text(Some("Cambiar el paisaje de la página de inicio"));
    background_picker.add_css_class("kalsit-background-picker");
    let start_for_background = start.downgrade();
    let picture_for_background = background_picture.downgrade();
    let settings_for_background = Rc::clone(settings);
    let status_for_background = controls.status.clone();
    background_picker.connect_selected_notify(move |picker| {
        let Some(background) = background_id(picker.selected()) else {
            return;
        };
        let previous = settings_for_background.borrow().start_background.clone();
        if previous == background {
            return;
        }
        settings_for_background.borrow_mut().start_background = background.to_string();
        let save_result = { settings_for_background.borrow().save() };
        if let Err(error) = save_result {
            settings_for_background.borrow_mut().start_background = previous.clone();
            picker.set_selected(background_index(previous.as_str()));
            if let Some(status) = status_for_background.upgrade() {
                status.set_text(&format!("No se pudo guardar el fondo: {error}"));
            }
            return;
        }
        if let (Some(start), Some(picture)) = (
            start_for_background.upgrade(),
            picture_for_background.upgrade(),
        ) {
            set_start_background(&start, &picture, background);
        }
    });
    background_row.append(&background_label);
    background_row.append(&background_picker);
    let start_scroll = gtk::ScrolledWindow::new();
    start_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    start_scroll.set_vexpand(true);
    start_scroll.set_child(Some(&start_content));
    start.add_overlay(&start_scroll);
    start.add_overlay(&background_row);
    stack.add_named(&start, Some("start"));
    stack.add_named(web_view, Some("web"));
    stack.set_visible_child_name("start");
}

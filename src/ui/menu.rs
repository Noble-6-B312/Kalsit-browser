use super::*;

/// Crea una acción de menú consistente con el estilo compacto de Kalsit.
pub(crate) fn action_button(icon_name: &str, label: &str, shortcut: &str) -> gtk::Button {
    let button = gtk::Button::new();
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    content.set_margin_top(1);
    content.set_margin_bottom(1);
    content.set_margin_start(8);
    content.set_margin_end(8);
    let image = gtk::Image::from_icon_name(icon_name);
    image.set_pixel_size(16);
    let text = gtk::Label::new(Some(label));
    text.set_xalign(0.0);
    text.set_hexpand(true);
    content.append(&image);
    content.append(&text);
    if !shortcut.is_empty() {
        let shortcut_label = gtk::Label::new(Some(shortcut));
        shortcut_label.add_css_class("dim-label");
        content.append(&shortcut_label);
    }
    button.set_child(Some(&content));
    button.add_css_class("flat");
    button.add_css_class("kalsit-menu-item");
    button
}

/// Grupo visual para separar las cuatro secciones funcionales del menú.
pub(crate) fn group() -> gtk::Box {
    let group = gtk::Box::new(gtk::Orientation::Vertical, 2);
    group.add_css_class("kalsit-menu-group");
    group
}

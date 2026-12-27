use super::*;

/// Construye la fila de navegación con controles ya conectados por main.rs.
pub(crate) fn build(
    back: &gtk::Button,
    forward: &gtk::Button,
    reload: &gtk::Button,
    home: &gtk::Button,
    address: &gtk::Entry,
) -> gtk::Box {
    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    toolbar.add_css_class("kalsit-toolbar");
    toolbar.append(back);
    toolbar.append(forward);
    toolbar.append(reload);
    toolbar.append(home);
    toolbar.append(address);
    toolbar
}

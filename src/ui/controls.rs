//! Referencias débiles a los controles compartidos de la ventana principal.
//!
//! Este módulo contiene únicamente los enlaces a widgets; no posee estado del
//! navegador ni crea la interfaz. Así los controladores pueden actualizar la
//! barra sin mantener referencias fuertes que prolonguen la vida de los widgets.

use super::gtk;
use gtk::prelude::*;

#[derive(Clone)]
pub(crate) struct Controls {
    pub(crate) address: gtk::glib::WeakRef<gtk::Entry>,
    pub(crate) status: gtk::glib::WeakRef<gtk::Label>,
    pub(crate) back: gtk::glib::WeakRef<gtk::Button>,
    pub(crate) forward: gtk::glib::WeakRef<gtk::Button>,
    pub(crate) reload: gtk::glib::WeakRef<gtk::Button>,
    pub(crate) stop: gtk::glib::WeakRef<gtk::Button>,
    pub(crate) home: gtk::glib::WeakRef<gtk::Button>,
}

impl Controls {
    pub(crate) fn new(
        address: &gtk::Entry,
        status: &gtk::Label,
        back: &gtk::Button,
        forward: &gtk::Button,
        reload: &gtk::Button,
        stop: &gtk::Button,
        home: &gtk::Button,
    ) -> Self {
        fn weak<T: gtk::glib::object::ObjectType>(object: &T) -> gtk::glib::WeakRef<T> {
            let reference = gtk::glib::WeakRef::new();
            reference.set(Some(object));
            reference
        }

        Self {
            address: weak(address),
            status: weak(status),
            back: weak(back),
            forward: weak(forward),
            reload: weak(reload),
            stop: weak(stop),
            home: weak(home),
        }
    }
}

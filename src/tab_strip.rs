use std::collections::HashMap;
use std::rc::Rc;

use webkit6::gtk;
use webkit6::prelude::*;

struct TabWidgets {
    item: gtk::Box,
    tab_button: gtk::Button,
    title: gtk::Label,
}

/// A visual tab strip kept separate from GtkNotebook's page container.
/// The notebook remains the source of truth for page order and selection.
pub struct TabStrip {
    container: gtk::Box,
    tabs: HashMap<u32, TabWidgets>,
}

impl TabStrip {
    pub fn new(
        on_select: Rc<dyn Fn(u32)>,
        on_close: Rc<dyn Fn(u32)>,
    ) -> Self {
        let container = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        container.add_css_class("kalsit-tab-strip");
        container.set_hexpand(true);

        let _ = (on_select, on_close);
        Self {
            container,
            tabs: HashMap::new(),
        }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.container
    }

    pub fn add_tab(
        &mut self,
        id: u32,
        title: &str,
        on_select: Rc<dyn Fn(u32)>,
        on_close: Rc<dyn Fn(u32)>,
    ) {
        if self.tabs.contains_key(&id) {
            return;
        }

        let item = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        item.add_css_class("kalsit-tab");

        let tab_button = gtk::Button::new();
        tab_button.add_css_class("kalsit-tab-select");
        tab_button.set_hexpand(true);

        let label = gtk::Label::new(Some(title));
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_max_width_chars(24);
        label.set_xalign(0.0);
        tab_button.set_child(Some(&label));

        let select = Rc::clone(&on_select);
        tab_button.connect_clicked(move |_| select(id));

        let close_button = gtk::Button::with_label("×");
        close_button.add_css_class("flat");
        close_button.add_css_class("kalsit-tab-close");
        close_button.set_tooltip_text(Some("Cerrar pestaña"));
        close_button.connect_clicked(move |_| on_close(id));

        item.append(&tab_button);
        item.append(&close_button);
        self.container.append(&item);

        self.tabs.insert(id, TabWidgets {
            item,
            tab_button,
            title: label,
        });
    }

    pub fn set_title(&self, id: u32, title: &str) {
        if let Some(tab) = self.tabs.get(&id) {
            tab.title.set_text(title);
        }
    }

    pub fn set_active(&self, active_id: u32) {
        for (id, tab) in &self.tabs {
            if *id == active_id {
                tab.item.add_css_class("selected");
                tab.tab_button.add_css_class("suggested-action");
            } else {
                tab.item.remove_css_class("selected");
                tab.tab_button.remove_css_class("suggested-action");
            }
        }
    }

    pub fn remove_tab(&mut self, id: u32) {
        if let Some(tab) = self.tabs.remove(&id) {
            self.container.remove(&tab.item);
        }
    }
}

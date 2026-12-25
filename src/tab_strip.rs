use std::collections::HashMap;

use webkit6::gtk;
use webkit6::prelude::*;

struct TabWidgets {
    item: gtk::Box,
    tab_button: gtk::Button,
    title: gtk::Label,
}

/// Visual tab strip. GtkNotebook remains responsible for page ownership,
/// ordering and selection; this widget only represents each tab.
pub struct TabStrip {
    container: gtk::Box,
    tabs_container: gtk::Box,
    action_area: gtk::Box,
    scroller: gtk::ScrolledWindow,
    tabs: HashMap<u32, TabWidgets>,
}

impl TabStrip {
    pub fn new() -> Self {
        let container = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        container.add_css_class("kalsit-tab-strip");
        container.set_hexpand(true);
        let tabs_container = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        tabs_container.set_hexpand(true);
        container.append(&tabs_container);
        let action_area = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        container.append(&action_area);
        let scroller = gtk::ScrolledWindow::new();
        scroller.set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
        scroller.set_hexpand(true);
        scroller.set_child(Some(&container));
        Self { container, tabs_container, action_area, scroller, tabs: HashMap::new() }
    }

    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.scroller
    }

    pub fn set_new_tab_button(&self, button: &gtk::Button) {
        button.add_css_class("kalsit-new-tab");
        self.action_area.append(button);
    }

    pub fn add_tab(
        &mut self,
        id: u32,
        title: &str,
        capture_indicator: &gtk::Label,
        stop_capture: &gtk::Button,
        close_button: &gtk::Button,
        on_select: impl Fn() + 'static,
    ) {
        if self.tabs.contains_key(&id) {
            return;
        }

        let item = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        item.add_css_class("kalsit-tab");

        let tab_button = gtk::Button::new();
        tab_button.add_css_class("kalsit-tab-select");
        tab_button.set_hexpand(true);

        let label = gtk::Label::new(Some(title));
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_max_width_chars(24);
        label.set_xalign(0.0);
        tab_button.set_child(Some(&label));
        tab_button.connect_clicked(move |_| on_select());

        item.append(&tab_button);
        item.append(capture_indicator);
        item.append(stop_capture);
        item.append(close_button);
        self.tabs_container.append(&item);

        self.tabs.insert(id, TabWidgets { item, tab_button, title: label });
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
                tab.tab_button.add_css_class("selected");
            } else {
                tab.item.remove_css_class("selected");
                tab.tab_button.remove_css_class("selected");
            }
        }
    }

    pub fn remove_tab(&mut self, id: u32) {
        if let Some(tab) = self.tabs.remove(&id) {
            self.tabs_container.remove(&tab.item);
        }
    }
}

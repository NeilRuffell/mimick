//! Library empty and error states composed from standard GTK widgets.
use gtk::prelude::*;

pub(super) struct StatusPanel {
    pub root: gtk::Box,
    pub title: gtk::Label,
    description: gtk::Label,
}

impl StatusPanel {
    pub fn new(icon: &str) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
        root.set_halign(gtk::Align::Fill);
        root.set_valign(gtk::Align::Center);
        root.set_margin_top(24);
        root.set_margin_bottom(24);
        root.set_margin_start(24);
        root.set_margin_end(24);

        let image = gtk::Image::from_icon_name(icon);
        image.set_pixel_size(64);
        image.set_halign(gtk::Align::Center);
        let title = gtk::Label::new(None);
        title.set_wrap(true);
        title.set_justify(gtk::Justification::Center);
        title.add_css_class("title-2");
        let description = gtk::Label::new(None);
        description.set_wrap(true);
        description.set_justify(gtk::Justification::Center);
        description.set_max_width_chars(55);
        description.set_visible(false);
        root.append(&image);
        root.append(&title);
        root.append(&description);
        Self { root, title, description }
    }

    pub fn set_description(&self, text: Option<&str>) {
        let text = text.unwrap_or_default();
        self.description.set_label(text);
        self.description.set_visible(!text.is_empty());
    }
}

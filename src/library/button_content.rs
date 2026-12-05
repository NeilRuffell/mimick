//! Native GTK icon-and-label button children.
use gtk::prelude::*;

/// Build a centered button child and return its image and label for callers
/// that need to update the action or hide its label at a narrow width.
pub(super) fn icon_label(
    icon: &str,
    text: &str,
    shrink: bool,
) -> (gtk::Box, gtk::Image, gtk::Label) {
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    content.set_halign(gtk::Align::Center);
    content.set_valign(gtk::Align::Center);
    let image = gtk::Image::new();
    if !icon.is_empty() {
        image.set_icon_name(Some(icon));
    }
    let label = gtk::Label::new(Some(text));
    if shrink {
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    }
    content.append(&image);
    content.append(&label);
    (content, image, label)
}

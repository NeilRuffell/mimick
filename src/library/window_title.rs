//! Native GTK header title and subtitle labels.
use gtk::prelude::*;

pub(super) fn title_labels(title: &str, subtitle: &str) -> (gtk::Box, gtk::Label) {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.set_valign(gtk::Align::Center);
    let heading = gtk::Label::new(Some(title));
    heading.set_ellipsize(gtk::pango::EllipsizeMode::End);
    heading.add_css_class("heading");
    let detail = gtk::Label::new(Some(subtitle));
    detail.set_ellipsize(gtk::pango::EllipsizeMode::End);
    detail.add_css_class("dim-label");
    detail.add_css_class("caption");
    detail.set_visible(!subtitle.is_empty());
    content.append(&heading);
    content.append(&detail);
    (content, detail)
}

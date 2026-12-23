use gtk4::prelude::*;

pub fn build_placeholder() -> gtk4::Box {
    let panel = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    panel.set_width_request(320);
    panel.set_visible(false);
    let label = gtk4::Label::new(Some("Read Text is available in Slice 6"));
    label.set_margin_top(12);
    label.set_margin_bottom(12);
    label.set_margin_start(12);
    label.set_margin_end(12);
    panel.append(&label);
    panel
}

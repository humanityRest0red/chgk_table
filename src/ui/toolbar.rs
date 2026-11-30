use eframe::egui;
use super::theme::palette;

pub(super) fn toolbar_button(
    ui: &mut egui::Ui,
    icon: &str,
    tooltip: &str,
    width: f32,
) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(icon).size(18.0))
        .min_size(egui::vec2(width, 30.0));
    ui.add(btn).on_hover_text(tooltip)
}

pub(super) fn toolbar_button_colored(
    ui: &mut egui::Ui,
    icon: &str,
    tooltip: &str,
    width: f32,
    fill: egui::Color32,
) -> egui::Response {
    let p = palette(ui.visuals().dark_mode);
    let resp = styled_button(ui, icon, [width, 32.0], fill, p.header_text);
    resp.on_hover_text(tooltip)
}

fn styled_button(
    ui: &mut egui::Ui,
    label: &str,
    size: [f32; 2],
    fill: egui::Color32,
    text_color: egui::Color32,
) -> egui::Response {
    ui.add_sized(
        size,
        egui::Button::new(
            egui::RichText::new(label)
                .strong()
                .color(text_color),
        )
        .fill(fill)
        .corner_radius(egui::CornerRadius::same(10)),
    )
}

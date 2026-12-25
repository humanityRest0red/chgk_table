use eframe::egui;

use crate::models::answer::Answer;
use super::theme::{CELL_HEIGHT, QUESTION_WIDTH, palette};

fn locked_colors(dark: bool) -> (egui::Color32, egui::Color32) {
    if dark {
        (
            egui::Color32::from_rgb(84, 86, 92),
            egui::Color32::from_rgb(185, 188, 195),
        )
    } else {
        (
            egui::Color32::from_rgb(176, 172, 164),
            egui::Color32::from_rgb(245, 244, 240),
        )
    }
}

pub(crate) fn question_header_cell(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    locked: bool,
    highlighted: bool,
) -> egui::Response {
    let p = palette(ui.visuals().dark_mode);
    let (locked_fill, locked_text) = locked_colors(ui.visuals().dark_mode);

    let (fill, text_color, stroke_w) = if locked {
        (locked_fill, locked_text, if highlighted { 2.0 } else { 1.0 })
    } else if highlighted {
        (p.accent, p.accent_text, 2.0)
    } else {
        (p.header, p.header_text, 1.0)
    };

    let /*mut*/ text = egui::RichText::new(label).strong().color(text_color);
    // if locked {
    //     text = text.strikethrough();
    // }

    let size = [width, CELL_HEIGHT];
    let response = bordered_cell(ui, |ui| {
        ui.add_sized(
            size,
            egui::Button::new(text)
                .fill(fill)
                .stroke(egui::Stroke::new(stroke_w, p.border))
                .corner_radius(egui::CornerRadius::same(4)),
        )
    });

    if locked {
        response.on_hover_text("Вопрос заблокирован — клик, чтобы разблокировать")
    } else {
        response.on_hover_text("Клик — заблокировать ввод по вопросу")
    }
}

pub(crate) fn header_cell(ui: &mut egui::Ui, text: &str, width: f32) -> egui::Response {
    let p = palette(ui.visuals().dark_mode);
    let size = [width, CELL_HEIGHT];
    cell(ui, text, size, p.header, p.header_text)
}

pub(crate) fn colored_cell(
    ui: &mut egui::Ui,
    text: &str,
    width: f32,
    fill_color: egui::Color32,
) {
    let size = [width, CELL_HEIGHT];
    bordered_cell(ui, |ui| {
        ui.add_sized(
            size,
            egui::Button::new(
                egui::RichText::new(text).strong().color(egui::Color32::WHITE),
            )
            .fill(fill_color),
        );
    });
}

pub(crate) fn answer_cell(
    ui: &mut egui::Ui,
    answer: &mut Answer,
    locked: bool,
) -> egui::Response {
    let p = palette(ui.visuals().dark_mode);

    let (label, background, foreground) = match answer {
        Answer::Plus => ("+", p.success, egui::Color32::WHITE),
        Answer::Minus => ("−", p.danger, egui::Color32::WHITE),
        Answer::Question => ("?", p.question, egui::Color32::from_rgb(40, 40, 40)),
        Answer::Empty => ("", p.card, p.text),
    };

    let response = bordered_cell(ui, |ui| {
        ui.add_sized(
            [QUESTION_WIDTH, CELL_HEIGHT],
            egui::Button::new(
                egui::RichText::new(label)
                    .strong()
                    .color(foreground)
                    .size(25.0),
            )
            .fill(background)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(egui::CornerRadius::same(4)),
        )
    });

    if locked {
        response
            .clone()
            .on_hover_cursor(egui::CursorIcon::NotAllowed)
            .on_hover_text("Ввод результатов заблокирован");
        return response;
    }

    response
        .clone()
        .on_hover_text("ЛКМ — плюс, ПКМ — минус, колесо (СКМ) — вопрос");

    if response.secondary_clicked() {
        *answer = match answer {
            Answer::Minus => Answer::Empty,
            _ => Answer::Minus,
        };
    } else if response.clicked_by(egui::PointerButton::Middle) {
        *answer = match answer {
            Answer::Question => Answer::Empty,
            _ => Answer::Question,
        };
    } else if response.clicked() {
        *answer = match answer {
            Answer::Plus => Answer::Empty,
            _ => Answer::Plus,
        };
    }

    response
}

pub(crate) fn round_header_cell(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    all_locked: bool,
) -> egui::Response {
    let p = palette(ui.visuals().dark_mode);
    let (locked_fill, locked_text) = locked_colors(ui.visuals().dark_mode);

    let (fill, text_color) = if all_locked {
        (locked_fill, locked_text)
    } else {
        (p.header, p.header_text)
    };

    let text = egui::RichText::new(label).strong().color(text_color);

    let size = [width, CELL_HEIGHT];
    let response = bordered_cell(ui, |ui| {
        ui.add_sized(
            size,
            egui::Button::new(text)
                .fill(fill)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(egui::CornerRadius::same(4)),
        )
    });

    if all_locked {
        response.on_hover_text("Клик — разблокировать все вопросы тура")
    } else {
        response.on_hover_text("Клик — заблокировать все вопросы тура")
    }
}

fn cell(
    ui: &mut egui::Ui,
    text: &str,
    size: [f32; 2],
    fill_color: egui::Color32,
    text_color: egui::Color32,
) -> egui::Response {
    bordered_cell(ui, |ui| {
        ui.add_sized(
            size,
            egui::Button::new(egui::RichText::new(text).strong().color(text_color))
                .fill(fill_color),
        )
    })
}

fn bordered_cell<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = palette(ui.visuals().dark_mode);
    egui::Frame::new()
        .fill(p.card)
        .stroke(egui::Stroke::new(1.0, p.border))
        .corner_radius(egui::CornerRadius::same(4))
        .show(ui, add_contents)
        .inner
}

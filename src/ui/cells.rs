use eframe::egui;
use crate::models::chgk_game::Answer;
use super::theme::{CELL_HEIGHT, QUESTION_WIDTH, palette};


/// Шапка колонки вопроса. Клик переключает блокировку ввода по вопросу.
/// Заблокированная шапка выделяется цветом опасности и зачёркиванием.
pub(super) fn question_header_cell(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    locked: bool,
) -> egui::Response {
    let p = palette(ui.visuals().dark_mode);

    let (fill, text_color) = if locked {
        (p.success, egui::Color32::WHITE)
    } else {
        (p.header, p.header_text)
    };

    let mut text = egui::RichText::new(label).strong().color(text_color);
    // if locked {
    //     text = text.strikethrough();
    // }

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

    if locked {
        response.on_hover_text("Вопрос заблокирован — клик, чтобы разблокировать")
    } else {
        response.on_hover_text("Клик — заблокировать ввод по вопросу")
    }
}

pub(super) fn header_cell(ui: &mut egui::Ui, text: &str, width: f32) {
    let p = palette(ui.visuals().dark_mode);
    let size = [width, CELL_HEIGHT];
    cell(ui, text, size, p.header, p.header_text);
}

pub(super) fn colored_cell(ui: &mut egui::Ui, text: &str, width: f32, fill_color: egui::Color32) {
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

pub(super) fn answer_cell(ui: &mut egui::Ui, answer: &mut Answer, locked: bool) {
    let p = palette(ui.visuals().dark_mode);

    let (label, background, foreground) = match answer {
        Answer::Plus => ("+", p.success, egui::Color32::WHITE),
        Answer::Minus => ("−", p.danger, egui::Color32::WHITE),
        Answer::Question => ("?", p.question, egui::Color32::from_rgb(40, 40, 40)),
        Answer::Empty => ("", p.card, p.text),
    };

    // Для пустой ячейки делаем легкую обводку, чтобы видеть сетку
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
            .on_hover_cursor(egui::CursorIcon::NotAllowed)
            .on_hover_text("Ввод результатов заблокирован");
        return;
    }

    response.clone().on_hover_text("ЛКМ — плюс, ПКМ — минус, колесо (СКМ) — вопрос");

    if response.secondary_clicked() {
        // ПКМ: минус, повторный ПКМ — сброс в пусто
        *answer = match answer {
            Answer::Minus => Answer::Empty,
            _ => Answer::Minus,
        };
    } else if response.clicked_by(egui::PointerButton::Middle) {
        // СКМ (колесо): вопрос, повторный — сброс
        *answer = match answer {
            Answer::Question => Answer::Empty,
            _ => Answer::Question,
        };
    } else if response.clicked() {
        // ЛКМ: плюс, повторный ЛКМ — сброс в пусто
        *answer = match answer {
            Answer::Plus => Answer::Empty,
            _ => Answer::Plus,
        };
    }
}

fn cell(
    ui: &mut egui::Ui,
    text: &str,
    size: [f32; 2],
    fill_color: egui::Color32,
    text_color: egui::Color32,
) {
    bordered_cell(ui, |ui| {
        ui.add_sized(
            size,
            egui::Button::new(egui::RichText::new(text).strong().color(text_color))
                .fill(fill_color),
        );
    });
}

fn bordered_cell<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = palette(ui.visuals().dark_mode);
    egui::Frame::new()
        .fill(p.card) // Фон ячейки всегда цвет карточки
        .stroke(egui::Stroke::new(1.0, p.border)) // Тонкая граница
        .corner_radius(egui::CornerRadius::same(4))
        .show(ui, add_contents)
        .inner
}

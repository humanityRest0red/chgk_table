use eframe::egui;

use crate::models::si_game::SiGame;
use crate::ui::cells::{colored_cell, answer_cell};
use crate::ui::theme::{
    palette, CELL_HEIGHT, DELETE_BTN_WIDTH, ROUND_TOTAL_WIDTH, TEAM_WIDTH, TOTAL_WIDTH,
};

pub(super) fn draw_player_base_info(
    ui: &mut egui::Ui,
    player_index: usize,
    game: &mut SiGame,
    grid_id: &str,
    pending_delete: &mut Option<usize>,
    highlighted: bool,
) {
    draw_player_name_row(ui, player_index, game, grid_id, pending_delete, highlighted);
    draw_player_score_row(ui, player_index, game);
}

fn draw_player_name_row(
    ui: &mut egui::Ui,
    player_index: usize,
    game: &mut SiGame,
    grid_id: &str,
    pending_delete: &mut Option<usize>,
    highlighted: bool,
) {
    let p = palette(ui.visuals().dark_mode);
    let edit_id = egui::Id::new(("si_player_name_edit", grid_id, player_index));
    let editing_id = edit_id.with("editing");
    let mut editing = ui.memory(|m| m.data.get_temp::<bool>(editing_id).unwrap_or(false));
    let confirm_id = egui::Id::new(("si_delete_confirm", grid_id, player_index));

    ui.allocate_ui_with_layout(
        egui::vec2(TEAM_WIDTH, CELL_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 0.0);

            let name_w = TEAM_WIDTH - DELETE_BTN_WIDTH;

            if editing {
                let edit = ui.add_sized(
                    [name_w, CELL_HEIGHT],
                    egui::TextEdit::singleline(&mut game.players[player_index].name),
                );
                if !edit.has_focus() && !edit.lost_focus() {
                    edit.request_focus();
                }
                if edit.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    editing = false;
                }
            } else {
                let name = game.players[player_index].name.clone();

                let frame_stroke = if highlighted {
                    egui::Stroke::new(2.0, p.accent)
                } else {
                    egui::Stroke::NONE
                };

                let name_resp = egui::Frame::new()
                    .fill(p.card)
                    .stroke(frame_stroke)
                    .corner_radius(egui::CornerRadius::same(4))
                    .show(ui, |ui| {
                        ui.add_sized(
                            [name_w, CELL_HEIGHT],
                            egui::Label::new(
                                egui::RichText::new(name.clone())
                                    .strong()
                                    .color(p.text),
                            )
                            .truncate()
                            .sense(egui::Sense::click()),
                        )
                    })
                    .inner;

                name_resp
                    .clone()
                    .on_hover_text(format!("{name}\nДвойной клик — переименовать"));

                if name_resp.double_clicked() {
                    editing = true;
                }
            }

            let del_size = egui::vec2(DELETE_BTN_WIDTH - 4.0, CELL_HEIGHT);

            if game.player_has_answers(player_index) {
                let btn = ui.add_enabled(
                    false,
                    egui::Button::new(egui::RichText::new("−").color(egui::Color32::GRAY))
                        .min_size(del_size),
                );
                btn.on_hover_text("У игрока есть заполненные ответы — удалять нельзя");
            } else {
                let mut confirming =
                    ui.memory(|m| m.data.get_temp::<bool>(confirm_id).unwrap_or(false));

                let label = if confirming { "Удалить?" } else { "−" };
                let del = ui.add(
                    egui::Button::new(
                        egui::RichText::new(label)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .min_size(del_size),
                );

                if del.clicked() {
                    if confirming {
                        *pending_delete = Some(player_index);
                        confirming = false;
                    } else {
                        confirming = true;
                    }
                } else if ui.input(|i| i.pointer.any_click()) && !del.hovered() {
                    confirming = false;
                }

                ui.memory_mut(|m| m.data.insert_temp(confirm_id, confirming));
            }
        },
    );

    ui.memory_mut(|m| m.data.insert_temp(editing_id, editing));
}

fn draw_player_score_row(ui: &mut egui::Ui, player_index: usize, game: &SiGame) {
    let p = palette(ui.visuals().dark_mode);
    let score = game.player_score(player_index);
    colored_cell(ui, &score.to_string(), TOTAL_WIDTH, p.total);
}

pub(super) fn draw_round_answers_for_player(
    ui: &mut egui::Ui,
    game: &mut SiGame,
    round_index: usize,
    player_index: usize,
    locked: bool,
    locked_questions: &std::collections::BTreeSet<usize>,
    hovered_out: &mut Option<(usize, usize, usize)>,
) {
    let q_per_round = game.questions_per_round();
    for q_idx in 0..q_per_round {
        let global_q = round_index * q_per_round + q_idx + 1;
        let q_locked = locked || locked_questions.contains(&global_q);

        let answer = game.answer_mut(round_index, q_idx, player_index);
        let resp = answer_cell(ui, answer, q_locked);

        if resp.hovered() {
            *hovered_out = Some((round_index, q_idx, player_index));
        }
    }
}

pub(super) fn draw_round_total_for_player(
    ui: &mut egui::Ui,
    game: &SiGame,
    round_index: usize,
    player_index: usize,
) {
    let score = game.round_player_score(player_index, round_index);
    let p = palette(ui.visuals().dark_mode);
    colored_cell(ui, &score.to_string(), ROUND_TOTAL_WIDTH, p.total);
}
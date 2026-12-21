use eframe::egui;

use crate::models::chgk_db::ChgkDatabase;
use crate::models::chgk_game::Game;
use crate::ui::cells::{answer_cell, colored_cell};
use crate::ui::theme::{
    palette, CELL_HEIGHT, DELETE_BTN_WIDTH, RATING_WIDTH, ROUND_TOTAL_WIDTH,
    SUGGESTION_POPUP_OFFSET, TEAM_WIDTH, TOTAL_WIDTH,
};

pub(super) fn draw_team_base_info(
    ui: &mut egui::Ui,
    team_index: usize,
    game: &mut Game,
    db: Option<&ChgkDatabase>,
    grid_id: &str,
    pending_delete: &mut Option<usize>,
    show_ratings: bool,
    highlighted: bool,
) {
    draw_team_name_row(
        ui, team_index, game, db, grid_id, pending_delete, highlighted,
    );
    draw_team_score_row(ui, team_index, game, show_ratings);
}

fn draw_team_name_row(
    ui: &mut egui::Ui,
    team_index: usize,
    game: &mut Game,
    db: Option<&ChgkDatabase>,
    grid_id: &str,
    pending_delete: &mut Option<usize>,
    highlighted: bool,
) {
    let p = palette(ui.visuals().dark_mode);
    let edit_id = egui::Id::new(("team_name_edit", grid_id, team_index));
    let editing_id = edit_id.with("editing");
    let mut editing = ui.memory(|m| m.data.get_temp::<bool>(editing_id).unwrap_or(false));
    let confirm_id = egui::Id::new(("delete_confirm", grid_id, team_index));

    ui.allocate_ui_with_layout(
        egui::vec2(TEAM_WIDTH, CELL_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(2.0, 0.0);

            let name_w = TEAM_WIDTH - DELETE_BTN_WIDTH;

            if editing {
                let edit = ui.add_sized(
                    [name_w, CELL_HEIGHT],
                    egui::TextEdit::singleline(&mut game.teams[team_index].name),
                );
                if !edit.has_focus() && !edit.lost_focus() {
                    edit.request_focus();
                }
                if let Some(db) = db {
                    if draw_name_suggestions(ui, team_index, game, db, edit.clone(), edit_id) {
                        editing = false;
                    }
                }
                if edit.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    editing = false;
                }
            } else {
                let name = game.teams[team_index].name.clone();
                let original = game.teams[team_index].original_name.clone();

                // При наведении на ячейку ответа — только рамка, без заливки.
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

                let tip = if original != name && !original.is_empty() {
                    format!("{name}\nОригинал: {original}\nДвойной клик — переименовать")
                } else {
                    format!("{name}\nДвойной клик — переименовать")
                };
                name_resp.clone().on_hover_text(tip);

                if name_resp.double_clicked() {
                    editing = true;
                }
            }

            let del_size = egui::vec2(DELETE_BTN_WIDTH - 4.0, CELL_HEIGHT);

            if game.team_has_answers(team_index) {
                let btn = ui.add_enabled(
                    false,
                    egui::Button::new(egui::RichText::new("−").color(egui::Color32::GRAY))
                        .min_size(del_size),
                );
                btn.on_hover_text("У команды есть заполненные ответы — удалять нельзя");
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
                        *pending_delete = Some(team_index);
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

fn draw_team_score_row(
    ui: &mut egui::Ui,
    team_index: usize,
    game: &mut Game,
    show_ratings: bool,
) {
    let p = palette(ui.visuals().dark_mode);
    colored_cell(ui, &game.team_score_text(team_index), TOTAL_WIDTH, p.total);
    if show_ratings {
        colored_cell(
            ui,
            &game.team_rating(team_index).to_string(),
            RATING_WIDTH,
            p.total,
        );
    }
}

pub(super) fn draw_round_answers_for_team(
    ui: &mut egui::Ui,
    game: &mut Game,
    round_index: usize,
    team_index: usize,
    locked: bool,
    locked_questions: &std::collections::BTreeSet<usize>,
    hovered_out: &mut Option<(usize, usize, usize)>,
) {
    let q_per_round = game.questions_per_round();
    for q_idx in 0..q_per_round {
        let global_q = round_index * q_per_round + q_idx + 1;
        let q_locked = locked || locked_questions.contains(&global_q);

        let answer = game.answer_mut(round_index, q_idx, team_index);
        let resp = answer_cell(ui, answer, q_locked);

        if resp.hovered() {
            *hovered_out = Some((round_index, q_idx, team_index));
        }
    }
}

pub(super) fn draw_round_total_for_team(
    ui: &mut egui::Ui,
    game: &mut Game,
    round_index: usize,
    team_index: usize,
) {
    let score_text = game.round_score_text(team_index, round_index);
    let p = palette(ui.visuals().dark_mode);
    colored_cell(ui, &score_text, ROUND_TOTAL_WIDTH, p.total);
}

fn draw_name_suggestions(
    ui: &mut egui::Ui,
    team_index: usize,
    game: &mut Game,
    db: &ChgkDatabase,
    response: egui::Response,
    edit_id: egui::Id,
) -> bool {
    let sugg_id = edit_id.with("suggestions");
    let popup_id = edit_id.with("popup");
    let open_id = edit_id.with("popup_open");
    let mut chosen_applied = false;

    if response.changed() {
        let suggestions = db.search_team(&game.teams[team_index].name, 5);
        ui.memory_mut(|m| {
            m.data.insert_temp(sugg_id, suggestions.clone());
            m.data.insert_temp(open_id, !suggestions.is_empty());
        });
    }

    let mut open = ui.memory(|m| m.data.get_temp::<bool>(open_id).unwrap_or(false));
    let has_focus = response.has_focus();

    if has_focus || open {
        let suggestions: Vec<(String, String)> =
            ui.memory(|m| m.data.get_temp(sugg_id).unwrap_or_default());

        if !suggestions.is_empty() {
            let pos = response.rect.left_bottom() + SUGGESTION_POPUP_OFFSET;
            let mut chosen: Option<(String, String)> = None;
            let mut popup_hovered = false;

            let area_response = egui::Area::new(popup_id)
                .order(egui::Order::Foreground)
                .fixed_pos(pos)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_min_width(response.rect.width());

                        for (code, name) in &suggestions {
                            let item = ui.selectable_label(false, format!("{code} — {name}"));
                            popup_hovered |= item.hovered();
                            if item.clicked() {
                                chosen = Some((code.clone(), name.clone()));
                            }
                        }
                    });
                })
                .response;

            let clicked_outside = ui.input(|i| i.pointer.any_click())
                && !response.hovered()
                && !popup_hovered
                && !area_response.contains_pointer();

            if let Some((code, name)) = chosen {
                game.teams[team_index].name = name.clone();
                game.teams[team_index].original_name = name;
                game.teams[team_index].id = code;
                open = false;
                chosen_applied = true;
            } else if clicked_outside {
                open = false;
            } else if has_focus {
                open = true;
            }

            ui.memory_mut(|m| m.data.insert_temp(open_id, open));
        }
    }

    chosen_applied
}
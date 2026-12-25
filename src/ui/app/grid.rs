use eframe::egui;

use crate::ui::app::ChgkApp;
use crate::ui::cells::{
    colored_cell, header_cell, question_header_cell, round_header_cell,
};
use crate::ui::theme::{
    palette, CELL_HEIGHT, QUESTION_WIDTH, RATING_WIDTH, ROUND_TOTAL_WIDTH,
    ROUND_BLOCK_GAP, TEAM_WIDTH, TOTAL_WIDTH,
};

use super::team_cells::{
    draw_round_answers_for_team, draw_round_total_for_team, draw_team_base_info,
};

impl ChgkApp {
    fn draw_score_grid(
        &mut self,
        ui: &mut egui::Ui,
        grid_id: &str,
        rounds_to_show: &[usize],
        start_q_num: usize,
    ) {
        egui::ScrollArea::vertical()
            .id_salt((grid_id, "v"))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.draw_tables(ui, grid_id, rounds_to_show, start_q_num);
            });
    }

    fn draw_tables(
        &mut self,
        ui: &mut egui::Ui,
        grid_id: &str,
        rounds_to_show: &[usize],
        start_q_num: usize,
    ) {
        let prev_hover = self.hovered_cell;
        let mut new_hover: Option<(usize, usize, usize)> = None;

        let mut delete_team: Option<usize> = None;
        let mut toggles: Vec<usize> = Vec::new();
        let mut round_actions: Vec<(usize, usize, bool)> = Vec::new();

        let hovered_team = prev_hover.map(|(_, _, t)| t);

        ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
            self.draw_fixed_columns(ui, grid_id, &mut delete_team, hovered_team);
            ui.separator();
            egui::ScrollArea::horizontal()
                .id_salt((grid_id, "h"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.draw_scrolling_columns(
                        ui,
                        grid_id,
                        rounds_to_show,
                        start_q_num,
                        &mut toggles,
                        &mut round_actions,
                        prev_hover,
                        &mut new_hover,
                    );
                });
        });

        self.hovered_cell = new_hover;
        self.flush_pending(delete_team, toggles, round_actions);
    }

    fn draw_fixed_columns(
        &mut self,
        ui: &mut egui::Ui,
        grid_id: &str,
        delete_team: &mut Option<usize>,
        hovered_team: Option<usize>,
    ) {
        let Some(game) = self.game.as_mut() else { return; };
        let db = self.chgk_db.as_ref();
        let show_ratings = self.show_ratings;
        let team_count = game.teams.len();

        egui::Grid::new(format!("{grid_id}_left"))
            .striped(true)
            .spacing([1.0, 1.0])
            .show(ui, |ui| {
                header_cell(ui, "Команда", TEAM_WIDTH);
                header_cell(ui, "Итог", TOTAL_WIDTH);
                if show_ratings {
                    header_cell(ui, "R", RATING_WIDTH);
                }
                ui.end_row();

                for t_idx in 0..team_count {
                    draw_team_base_info(
                        ui,
                        t_idx,
                        game,
                        db,
                        grid_id,
                        delete_team,
                        show_ratings,
                        hovered_team == Some(t_idx),
                    );
                    ui.end_row();
                }

                if show_ratings {
                    header_cell(ui, "R вопроса", TEAM_WIDTH);
                    ui.add_sized([TOTAL_WIDTH, CELL_HEIGHT], egui::Label::new(""));
                    ui.add_sized([RATING_WIDTH, CELL_HEIGHT], egui::Label::new(""));
                    ui.end_row();
                }
            });
    }

    fn draw_scrolling_columns(
        &mut self,
        ui: &mut egui::Ui,
        grid_id: &str,
        rounds_to_show: &[usize],
        start_q_num: usize,
        toggles: &mut Vec<usize>,
        round_actions: &mut Vec<(usize, usize, bool)>,
        prev_hover: Option<(usize, usize, usize)>,
        hovered_out: &mut Option<(usize, usize, usize)>,
    ) {
        let Some(game) = self.game.as_mut() else { return; };
        let locked = self.results_locked;
        let show_ratings = self.show_ratings;
        let locked_questions = &self.locked_questions;
        let team_count = game.teams.len();

        egui::Grid::new(format!("{grid_id}_right"))
            .striped(true)
            .spacing([1.0, 1.0])
            .show(ui, |ui| {
                let mut current_q = start_q_num;
                for &r_idx in rounds_to_show {
                    let round_len = game.rounds[r_idx].questions.len();
                    let start_q_for_round = current_q;

                    for q_idx in 0..round_len {
                        let highlighted =
                            prev_hover.map(|(r, q, _)| (r, q)) == Some((r_idx, q_idx));
                        if question_header_cell(
                            ui,
                            &current_q.to_string(),
                            QUESTION_WIDTH,
                            locked_questions.contains(&current_q),
                            highlighted,
                        )
                        .clicked()
                        {
                            toggles.push(current_q);
                        }
                        current_q += 1;
                    }

                    let all_locked = (start_q_for_round..current_q)
                        .all(|q| locked_questions.contains(&q));

                    if round_header_cell(
                        ui,
                        &format!("Тур {}", r_idx + 1),
                        ROUND_TOTAL_WIDTH,
                        all_locked,
                    )
                    .clicked()
                    {
                        round_actions.push((start_q_for_round, round_len, !all_locked));
                    }
                }
                ui.end_row();

                for t_idx in 0..team_count {
                    for &r_idx in rounds_to_show {
                        draw_round_answers_for_team(
                            ui,
                            game,
                            r_idx,
                            t_idx,
                            locked,
                            locked_questions,
                            hovered_out,
                        );
                        draw_round_total_for_team(ui, game, r_idx, t_idx);
                    }
                    ui.end_row();
                }

                if show_ratings {
                    let p = palette(ui.visuals().dark_mode);
                    let question_ratings = game.question_ratings();
                    for &r_idx in rounds_to_show {
                        for rating in &question_ratings[r_idx] {
                            colored_cell(ui, &rating.to_string(), QUESTION_WIDTH, p.total);
                        }
                    }
                    for _ in rounds_to_show {
                        ui.add_sized(
                            [ROUND_TOTAL_WIDTH, CELL_HEIGHT],
                            egui::Label::new(""),
                        );
                    }
                    ui.end_row();
                }
            });
    }

    pub(super) fn draw_all_rounds_horizontal(&mut self, ui: &mut egui::Ui) {
        let Some(game) = self.game.as_ref() else { return; };
        let all_rounds: Vec<usize> = (0..game.rounds.len()).collect();
        self.draw_score_grid(ui, "h_all", &all_rounds, 1);
    }

    pub(super) fn draw_rounds_vertical(&mut self, ui: &mut egui::Ui) {
        let Some(game) = self.game.as_ref() else { return; };
        let round_lens: Vec<usize> = game.rounds.iter().map(|r| r.questions.len()).collect();
        let rounds_len = round_lens.len();
        let _ = game;

        let prev_hover = self.hovered_cell;
        let mut new_hover: Option<(usize, usize, usize)> = None;

        let mut delete_team: Option<usize> = None;
        let mut toggles: Vec<usize> = Vec::new();
        let mut round_actions: Vec<(usize, usize, bool)> = Vec::new();

        egui::ScrollArea::vertical()
            .id_salt("rounds_vertical")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                    ui.vertical(|ui| {
                        for r_idx in 0..rounds_len {
                            ui.heading(format!("Тур {}", r_idx + 1));

                            let hovered_team = prev_hover
                                .filter(|(r, _, _)| *r == r_idx)
                                .map(|(_, _, t)| t);

                            self.draw_fixed_columns(
                                ui,
                                &format!("v{r_idx}"),
                                &mut delete_team,
                                hovered_team,
                            );
                            ui.add_space(ROUND_BLOCK_GAP);
                        }
                    });

                    ui.separator();

                    egui::ScrollArea::horizontal()
                        .id_salt("rounds_vertical_h")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                let mut q_num = 1;
                                for r_idx in 0..rounds_len {
                                    ui.heading("");
                                    self.draw_scrolling_columns(
                                        ui,
                                        &format!("v{r_idx}"),
                                        &[r_idx],
                                        q_num,
                                        &mut toggles,
                                        &mut round_actions,
                                        prev_hover,
                                        &mut new_hover,
                                    );
                                    q_num += round_lens[r_idx];
                                    ui.add_space(ROUND_BLOCK_GAP);
                                }
                            });
                        });
                });
            });

        self.hovered_cell = new_hover;
        self.flush_pending(delete_team, toggles, round_actions);
    }

    fn flush_pending(
        &mut self,
        delete_team: Option<usize>,
        toggles: Vec<usize>,
        round_actions: Vec<(usize, usize, bool)>,
    ) {
        if let Some(idx) = delete_team {
            if let Some(game) = self.game.as_mut() {
                game.remove_team(idx);
            }
        }

        for (start, len, lock) in round_actions {
            for q in start..start + len {
                if lock {
                    self.locked_questions.insert(q);
                } else {
                    self.locked_questions.remove(&q);
                }
            }
        }

        for q_num in toggles {
            if !self.locked_questions.remove(&q_num) {
                self.locked_questions.insert(q_num);
            }
        }
    }
}
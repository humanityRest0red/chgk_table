use eframe::egui;

use crate::ui::cells::{header_cell, question_header_cell, round_header_cell};
use crate::ui::si_app::SiApp;
use crate::ui::theme::{
    QUESTION_WIDTH, ROUND_BLOCK_GAP, ROUND_TOTAL_WIDTH, TEAM_WIDTH, TOTAL_WIDTH,
};

use super::player_cells::{
    draw_player_base_info, draw_round_answers_for_player, draw_round_total_for_player,
};

impl SiApp {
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

        let mut delete_player: Option<usize> = None;
        let mut toggles: Vec<usize> = Vec::new();
        let mut round_actions: Vec<(usize, usize, bool)> = Vec::new();

        let hovered_player = prev_hover.map(|(_, _, p)| p);

        ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
            self.draw_fixed_columns(ui, grid_id, &mut delete_player, hovered_player);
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
        self.flush_pending(delete_player, toggles, round_actions);
    }

    fn draw_fixed_columns(
        &mut self,
        ui: &mut egui::Ui,
        grid_id: &str,
        delete_player: &mut Option<usize>,
        hovered_player: Option<usize>,
    ) {
        let Some(game) = self.game.as_mut() else { return; };
        let player_count = game.players.len();

        egui::Grid::new(format!("{grid_id}_left"))
            .striped(true)
            .spacing([1.0, 1.0])
            .show(ui, |ui| {
                header_cell(ui, "Игрок", TEAM_WIDTH);
                header_cell(ui, "Итог", TOTAL_WIDTH);
                ui.end_row();

                for p_idx in 0..player_count {
                    draw_player_base_info(
                        ui,
                        p_idx,
                        game,
                        grid_id,
                        delete_player,
                        hovered_player == Some(p_idx),
                    );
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
        let locked_questions = &self.locked_questions;
        let player_count = game.players.len();

        egui::Grid::new(format!("{grid_id}_right"))
            .striped(true)
            .spacing([1.0, 1.0])
            .show(ui, |ui| {
                let mut current_q = start_q_num;
                for &r_idx in rounds_to_show {
                    let round_len = game.rounds[r_idx].questions.len();
                    let start_q_for_round = current_q;

                    for q_idx in 0..round_len {
                        let price = game.rounds[r_idx].questions[q_idx].price;
                        let highlighted =
                            prev_hover.map(|(r, q, _)| (r, q)) == Some((r_idx, q_idx));
                        if question_header_cell(
                            ui,
                            &price.to_string(),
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

                for p_idx in 0..player_count {
                    for &r_idx in rounds_to_show {
                        draw_round_answers_for_player(
                            ui,
                            game,
                            r_idx,
                            p_idx,
                            locked,
                            locked_questions,
                            hovered_out,
                        );
                        draw_round_total_for_player(ui, game, r_idx, p_idx);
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
        let (round_lens, rounds_len) = {
            let Some(game) = self.game.as_ref() else { return; };
            let lens: Vec<usize> = game.rounds.iter().map(|r| r.questions.len()).collect();
            let len = lens.len();
            (lens, len)
        };

        let prev_hover = self.hovered_cell;
        let mut new_hover: Option<(usize, usize, usize)> = None;

        let mut delete_player: Option<usize> = None;
        let mut toggles: Vec<usize> = Vec::new();
        let mut round_actions: Vec<(usize, usize, bool)> = Vec::new();

        egui::ScrollArea::vertical()
            .id_salt("si_rounds_vertical")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                    ui.vertical(|ui| {
                        for r_idx in 0..rounds_len {
                            ui.heading(format!("Тур {}", r_idx + 1));
                            let hovered_player = prev_hover
                                .filter(|(r, _, _)| *r == r_idx)
                                .map(|(_, _, p)| p);
                            self.draw_fixed_columns(
                                ui,
                                &format!("v{r_idx}"),
                                &mut delete_player,
                                hovered_player,
                            );
                            ui.add_space(ROUND_BLOCK_GAP);
                        }
                    });

                    ui.separator();

                    egui::ScrollArea::horizontal()
                        .id_salt("si_rounds_vertical_h")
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
        self.flush_pending(delete_player, toggles, round_actions);
    }

    fn flush_pending(
        &mut self,
        delete_player: Option<usize>,
        toggles: Vec<usize>,
        round_actions: Vec<(usize, usize, bool)>,
    ) {
        if let Some(idx) = delete_player {
            if let Some(game) = self.game.as_mut() {
                game.remove_player(idx);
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
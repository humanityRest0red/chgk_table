use eframe::egui;

use crate::models::si_game::SiGame;
use crate::ui::si_app::SiApp;
use crate::ui::theme::{palette, SETUP_WINDOW_SIZE};

impl SiApp {
    pub(crate) fn show_setup(&mut self, ui: &mut egui::Ui) {
        let p = palette(self.dark_mode);
        let has_game = self.game.is_some();

        ui.vertical_centered(|ui| {
            egui::Frame::new()
                .fill(p.card)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(egui::CornerRadius::same(18))
                .inner_margin(egui::Margin::same(24))
                .show(ui, |ui| {
                    if has_game {
                        ui.label(
                            egui::RichText::new("Игра идёт — таблица сохранится")
                                .size(16.0)
                                .color(p.text),
                        );
                        ui.add_space(8.0);
                    }

                    egui::Grid::new("si_setup_grid")
                        .num_columns(2)
                        .spacing([20.0, 16.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Количество туров").color(p.text));
                            ui.add(
                                egui::DragValue::new(&mut self.round_count).range(1..=10),
                            );
                            ui.end_row();

                            ui.label(egui::RichText::new("Количество игроков").color(p.text));
                            ui.add(
                                egui::DragValue::new(&mut self.player_count).range(1..=20),
                            );
                            ui.end_row();

                            ui.label(egui::RichText::new("Вопросов в туре").color(p.text));
                            ui.add(
                                egui::DragValue::new(&mut self.questions_per_round).range(1..=5),
                            );
                            ui.end_row();
                        });

                    ui.add_space(20.0);

                    let label = if has_game {
                        "Применить изменения"
                    } else {
                        "Создать таблицу"
                    };

                    if ui
                        .add_sized(
                            [240.0, 44.0],
                            egui::Button::new(
                                egui::RichText::new(label)
                                    .size(18.0)
                                    .strong()
                                    .color(p.accent_text),
                            )
                            .fill(p.accent)
                            .corner_radius(egui::CornerRadius::same(10)),
                        )
                        .clicked()
                    {
                        if has_game {
                            self.apply_setup();
                            self.in_setup = false;
                        } else {
                            self.game = Some(SiGame::new(
                                self.round_count,
                                self.questions_per_round,
                                self.player_count,
                            ));
                            self.results_locked = false;
                            self.rounds_vertical = true;
                        }
                    }

                    if has_game {
                        ui.add_space(10.0);
                        if ui.button("←  Вернуться к игре").clicked() {
                            self.in_setup = false;
                        }
                        if ui.button("Начать новую игру").clicked() {
                            self.game = None;
                            self.results_locked = false;
                            self.rounds_vertical = true;
                        }
                    }

                    ui.add_space(10.0);
                    if ui.button("←  Выбор игры").clicked() {
                        self.request_menu = true;
                    }

                    ui.add_space(10.0);
                    ui.vertical_centered(|ui| {
                        let theme_label = if self.dark_mode {
                            "☀  Светлая тема"
                        } else {
                            "☾  Тёмная тема"
                        };
                        if ui.button(theme_label).clicked() {
                            self.dark_mode = !self.dark_mode;
                            ui.ctx().set_theme(if self.dark_mode {
                                egui::Theme::Dark
                            } else {
                                egui::Theme::Light
                            });
                        }
                    });
                });
        });

        let _ = SETUP_WINDOW_SIZE;
    }

    pub(crate) fn apply_setup(&mut self) {
        let old = self.game.take();
        let mut new_game =
            SiGame::new(self.round_count, self.questions_per_round, self.player_count);

        if let Some(old) = old {
            let players = self.player_count.min(old.players.len());
            for p in 0..players {
                new_game.players[p].name = old.players[p].name.clone();
                new_game.players[p].id = old.players[p].id.clone();
            }

            let rounds = self.round_count.min(old.rounds.len());
            for r in 0..rounds {
                let questions = self.questions_per_round.min(old.rounds[r].questions.len());
                for q in 0..questions {
                    for p in 0..players {
                        let val = old.answer(r, q, p);
                        *new_game.answer_mut(r, q, p) = val;
                    }
                }
            }
        }

        self.game = Some(new_game);
    }
}
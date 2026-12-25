use eframe::egui;

use crate::models::chgk_db::ChgkDatabase;
use crate::models::chgk_game::Game;
use crate::models::timer::GameTimer;
use crate::ui::chgk_app::ChgkApp;
use crate::ui::players::DATABASE_PATH;
use crate::ui::theme::{palette, SETUP_BUTTON_SIZE, SETUP_DRAG_SIZE};

impl ChgkApp {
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

                    egui::Grid::new("game_setup_grid")
                        .num_columns(2)
                        .spacing([20.0, 16.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Количество туров").color(p.text));
                            ui.add_sized(
                                SETUP_DRAG_SIZE,
                                egui::DragValue::new(&mut self.round_count).range(1..=30),
                            );
                            ui.end_row();

                            ui.label(egui::RichText::new("Вопросов в туре").color(p.text));
                            ui.add_sized(
                                SETUP_DRAG_SIZE,
                                egui::DragValue::new(&mut self.questions_per_round).range(1..=100),
                            );
                            ui.end_row();

                            ui.label(egui::RichText::new("Количество команд").color(p.text));
                            ui.add_sized(
                                SETUP_DRAG_SIZE,
                                egui::DragValue::new(&mut self.team_count).range(1..=50),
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
                            SETUP_BUTTON_SIZE,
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
                            let game = Game::new(
                                self.round_count,
                                self.questions_per_round,
                                self.team_count,
                            );
                            self.results_locked = false;
                            self.rounds_vertical = true;
                            self.timer = GameTimer::default();
                            self.game = Some(game);
                        }

                        if self.chgk_db.is_none() {
                            match ChgkDatabase::load(std::path::Path::new(DATABASE_PATH)) {
                                Ok(db) => self.chgk_db = Some(db),
                                Err(e) => {
                                    eprintln!("Не удалось загрузить базу игроков: {e}")
                                }
                            }
                        }
                        // Ресайз произойдёт в sync_window_size() в конце кадра.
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
                            self.timer = GameTimer::default();
                        }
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
                        
                        let label = if self.timer_open {
                            "⏱ Скрыть таймер"
                        } else {
                            "⏱ Таймер"
                        };
                        if ui.button(label).clicked() {
                            self.toggle_timer();
                        }
                        
                        if ui.button("←  Выбор игры").clicked() {
                            self.request_menu = true;
                        }
                    });
                });
        });
    }

    pub(crate) fn apply_setup(&mut self) {
        let old = self.game.take();
        let mut new_game = Game::new(self.round_count, self.questions_per_round, self.team_count);

        if let Some(mut old) = old {
            let teams = self.team_count.min(old.teams.len());

            for t in 0..teams {
                new_game.teams[t].name = old.teams[t].name.clone();
                new_game.teams[t].id = old.teams[t].id.clone();
                // BUGFIX: раньше original_name терялся при «Применить изменения»
                new_game.teams[t].original_name = old.teams[t].original_name.clone();
            }

            let rounds = self.round_count.min(old.rounds.len());
            for r in 0..rounds {
                let questions = self.questions_per_round.min(old.rounds[r].questions.len());
                for q in 0..questions {
                    for t in 0..teams {
                        let value = old.answer_mut(r, q, t).clone();
                        *new_game.answer_mut(r, q, t) = value;
                    }
                }
            }
        }

        self.game = Some(new_game);

        let team_total = self.game.as_ref().map_or(0, |g| g.teams.len());
        self.roster_states.truncate(team_total);
        while self.roster_states.len() < team_total {
            self.roster_states.push(Default::default());
        }
    }
}
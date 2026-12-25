use eframe::egui;

use crate::ui::si_app::SiApp;
use crate::ui::theme::{
    palette, ADD_TEAM_BUTTON_SIZE, CELL_HEIGHT, QUESTION_WIDTH, ROUND_TOTAL_WIDTH,
    ROW_SPACING, TEAM_WIDTH, TOTAL_WIDTH, WINDOW_WIDTH_PADDING,
};
use crate::ui::toolbar::{toolbar_button, toolbar_button_colored};

impl SiApp {
    pub(crate) fn show_game(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        let mut go_to_settings = false;
        let mut add_player = false;
        let mut clear_requested = false;
        

        ui.horizontal_wrapped(|ui| {
            let p = palette(self.dark_mode);

            let (lock_icon, lock_tooltip, lock_fill) = if self.results_locked {
                ("🔓", "Разблокировать", p.success)
            } else {
                ("🔒", "Заблокировать", p.danger)
            };
            if toolbar_button_colored(ui, lock_icon, lock_tooltip, 44.0, lock_fill).clicked() {
                self.results_locked = !self.results_locked;
            }

            let (mode_icon, mode_label, mode_tooltip) = if self.rounds_vertical {
                ("➡", "В линию", "Показать все туры одной строкой")
            } else {
                ("☰", "Блоками", "Показать туры отдельными блоками")
            };
            let mode_button = format!("{} {}", mode_icon, mode_label);
            if toolbar_button(ui, &mode_button, &mode_tooltip, 144.0).clicked() {
                self.rounds_vertical = !self.rounds_vertical;
            }

            if toolbar_button(ui, "⚙", "Настройки", 44.0).clicked() {
                go_to_settings = true;
            }
            
            if toolbar_button(ui, "🧹", "Очистить результаты", 44.0).clicked() {
                clear_requested = true;
            }

            if toolbar_button(ui, "←", "Выбор игры", 44.0).clicked() {
                self.request_menu = true;
            }
        });
        
        if clear_requested {
            if let Some(game) = self.game.as_mut() {
                game.clear_answers();
            }
            self.locked_questions.clear();
            self.hovered_cell = None;
        }

        if go_to_settings {
            self.in_setup = true;
            if let Some(game) = &self.game {
                self.round_count = game.round_count().max(1);
                self.player_count = game.player_count().max(1);
                self.questions_per_round = game.questions_per_round().max(1);
            }
            return;
        }

        ui.add_space(8.0);
        ui.separator();

        if self.rounds_vertical {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.draw_rounds_vertical(ui);
                });
        } else {
            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.draw_all_rounds_horizontal(ui);
                });
        }

        let p = palette(self.dark_mode);
        let add_button = egui::Button::new(
            egui::RichText::new("➕ Добавить игрока")
                .size(18.0)
                .color(p.header_text),
        )
        .fill(p.header)
        .corner_radius(egui::CornerRadius::same(8));

        if ui.add_sized(ADD_TEAM_BUTTON_SIZE, add_button).clicked() {
            add_player = true;
        }

        if let Some(game) = self.game.as_mut() {
            if add_player {
                game.add_player();
            }
        }
    }

    pub(crate) fn si_game_window_size(&self) -> egui::Vec2 {
        let Some(game) = &self.game else {
            return crate::ui::theme::SETUP_WINDOW_SIZE;
        };

        let lines_count = if self.rounds_vertical {
            1 + ((1 + 1 + game.players.len()) * game.rounds.len())
        } else {
            1 + 1 + game.players.len()
        };
        let height =
            lines_count as f32 * CELL_HEIGHT + (lines_count + 1) as f32 * ROW_SPACING;

        let questions_width = game.questions_per_round() as f32 * QUESTION_WIDTH;
        let round_block_w = questions_width + ROUND_TOTAL_WIDTH;

        let width = if self.rounds_vertical {
            TEAM_WIDTH + TOTAL_WIDTH + round_block_w + WINDOW_WIDTH_PADDING
        } else {
            TEAM_WIDTH
                + TOTAL_WIDTH
                + round_block_w * (game.rounds.len().min(4) as f32)
                + WINDOW_WIDTH_PADDING
        };

        egui::vec2(width, height)
    }
}
use eframe::egui;

use crate::ui::chgk_app::ChgkApp;
use crate::ui::theme::{
    palette, CELL_HEIGHT, QUESTION_WIDTH, RATING_WIDTH, ROUND_TOTAL_WIDTH,
    ROW_SPACING, SETUP_WINDOW_SIZE, TEAM_WIDTH, TIMER_WINDOW_POS_OFFSET,
    TIMER_WINDOW_WIDTH, TOTAL_WIDTH, WINDOW_WIDTH_PADDING,
};
use crate::ui::timer_panel::show_timer;
use crate::ui::toolbar::{toolbar_button, toolbar_button_colored};
use crate::utils::excel_saver::{export_to_excel, save_region_screenshot};

impl ChgkApp {
    pub(crate) fn show_game(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut go_to_settings = false;
        let mut sort_teams = false;
        let mut save_requested = false;
        let mut load_requested = false;
        let mut export_requested = false;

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

            if toolbar_button(ui, "R", "Рейтинги", 44.0).clicked() {
                self.show_ratings = !self.show_ratings;
            }

            if toolbar_button(ui, "🔀", "Сортировать команды", 44.0).clicked() {
                sort_teams = true;
            }

            if toolbar_button(ui, "💾", "Сохранить", 44.0).clicked() {
                save_requested = true;
            }

            if toolbar_button(ui, "📂", "Загрузить", 44.0).clicked() {
                load_requested = true;
            }

            if toolbar_button(ui, "👥", "Составы команд", 44.0).clicked() {
                self.rosters_open = !self.rosters_open;
            }

            if toolbar_button(ui, "📋", "Обзор составов", 44.0).clicked() {
                self.rosters_overview_open = !self.rosters_overview_open;
            }

            if toolbar_button(ui, "📤", "Сохранить эксель, скрин", 44.0).clicked() {
                export_requested = true;
            }

            if toolbar_button(ui, "⚙", "Настройки", 44.0).clicked() {
                go_to_settings = true;
            }
            
            if toolbar_button(ui, "🎨", "Палитра", 44.0).clicked() {
                self.palette_window_open = !self.palette_window_open;
            }
        });

        if save_requested {
            self.save_game();
        }
        if load_requested {
            self.load_game(ctx);
        }
        self.toasts.show(ui);

        if go_to_settings {
            self.in_setup = true;

            if let Some(game) = &self.game {
                self.round_count = game.rounds.len().max(1);
                self.questions_per_round = game.questions_per_round().max(1);
                self.team_count = game.teams.len().max(1);
            }

            return;
        }

        ui.add_space(8.0);
        ui.separator();

        let vertical = self.rounds_vertical;
        let mut add_team_clicked = false;

        let table_rect;

        if vertical {
            let response = egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.draw_rounds_vertical(ui);
                });
            table_rect = response.inner_rect;
        } else {
            let response = egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.draw_all_rounds_horizontal(ui);
                });
            table_rect = response.inner_rect;
        }

        let p = palette(self.dark_mode);

        let add_button = egui::Button::new(
            egui::RichText::new("➕ Добавить команду")
                .size(18.0)
                .color(p.header_text),
        )
        .fill(p.header)
        .corner_radius(egui::CornerRadius::same(8));

        if ui
            .add_sized(crate::ui::theme::ADD_TEAM_BUTTON_SIZE, add_button)
            .clicked()
        {
            add_team_clicked = true;
        }

        if let Some(game) = self.game.as_mut() {
            if add_team_clicked {
                game.add_team();
            }
            if sort_teams {
                game.sort_game_teams();
            }
        }

        if export_requested {
            export_to_excel(self.game.clone());

            if self.rosters_overview_open {
                if let Err(e) = crate::utils::excel_saver::screenshot_window_by_title(
                    crate::utils::excel_saver::OVERVIEW_WINDOW_TITLE,
                ) {
                    eprintln!("Скриншот обзора не удался: {e}");
                }
            }

            if let Err(e) = crate::utils::excel_saver::with_window_hidden(
                crate::utils::excel_saver::OVERVIEW_WINDOW_TITLE,
                || {
                    if let Err(e) = save_region_screenshot(table_rect, ctx) {
                        eprintln!("Ошибка при сохранении скриншота: {e}");
                    }
                },
            ) {
                eprintln!("Не удалось спрятать окно обзора: {e}");
            }
        }
    }

    pub(crate) fn game_window_size(&self) -> egui::Vec2 {
        let Some(game) = &self.game else {
            return SETUP_WINDOW_SIZE;
        };

        let rating_line = if self.show_ratings { 1 } else { 0 };
        let lines_count = if self.rounds_vertical {
            1 + ((1 + 1 + game.teams.len() + rating_line) * game.rounds.len())
        } else {
            1 + 1 + game.teams.len() + rating_line
        };
        let height =
            lines_count as f32 * CELL_HEIGHT + (lines_count + 1) as f32 * ROW_SPACING;

        let rating_w = if self.show_ratings { RATING_WIDTH } else { 0.0 };
        let questions_width = game.questions_per_round() as f32 * QUESTION_WIDTH;
        let width = TEAM_WIDTH
            + TOTAL_WIDTH
            + rating_w
            + questions_width
            + ROUND_TOTAL_WIDTH
            + WINDOW_WIDTH_PADDING;

        egui::vec2(width, height)
    }

    pub(crate) fn toggle_timer(&mut self) {
        self.timer_open = !self.timer_open;
    }

    #[allow(dead_code)]
    // TODO: включить вызов в eframe::App::ui, когда решишь судьбу таймера
    pub(crate) fn show_timer_window(&mut self, ctx: &egui::Context) {
        let _ticked = self.timer.tick();

        let screen = ctx.input(|i| i.raw.screen_rect.unwrap_or(egui::Rect::NOTHING));

        let mut open = self.timer_open;
        egui::Window::new("⏱  Таймер")
            .open(&mut open)
            .default_pos(screen.right_top() - TIMER_WINDOW_POS_OFFSET)
            .default_width(TIMER_WINDOW_WIDTH)
            .resizable(false)
            .collapsible(true)
            .show(ctx, |ui| {
                if self.timer.is_running() || self.timer.is_writing() {
                    ui.ctx().request_repaint();
                }
                ui.vertical_centered(|ui| {
                    show_timer(ui, &mut self.timer);
                });
            });

        self.timer_open = open;
    }
}
use eframe::egui;

use super::chgk_app::ChgkApp;
use super::save_game::my_toasts;
use super::theme::{apply_theme, palette, set_custom_palette, SETUP_WINDOW_SIZE};
use crate::models::timer::GameTimer;

mod game_view;
mod grid;
mod setup;
mod team_cells;

impl Default for ChgkApp {
    fn default() -> Self {
        Self {
            request_menu: false,
            round_count: 3,
            questions_per_round: 12,
            team_count: 3,
            game: None,
            in_setup: false,
            results_locked: false,
            show_ratings: false,
            rounds_vertical: true,
            dark_mode: false,
            timer: GameTimer::default(),
            timer_open: true,
            toasts: my_toasts(),
            chgk_db: None,
            roster_states: Vec::new(),
            rosters_open: false,
            rosters_overview_open: false,
            selected_team: 0,
            locked_questions: std::collections::BTreeSet::new(),
            hovered_cell: None,
            palette_window_open: false,
        }
    }
}

impl eframe::App for ChgkApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        let p = palette(self.dark_mode);
        ui.painter().rect_filled(ui.max_rect(), 0.0, p.background);

        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            let mut style = (*ctx.style_of(theme)).clone();
            style.text_styles = [
                (egui::TextStyle::Heading, egui::FontId::proportional(32.0)),
                (egui::TextStyle::Body, egui::FontId::proportional(24.0)),
                (egui::TextStyle::Button, egui::FontId::proportional(24.0)),
                (egui::TextStyle::Small, egui::FontId::proportional(22.0)),
                (egui::TextStyle::Monospace, egui::FontId::monospace(20.0)),
            ]
            .into();
            ctx.set_style_of(theme, style);
        }

        ctx.set_theme(if self.dark_mode {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });

        apply_theme(&ctx);

        if self.in_setup {
            self.show_setup(ui);
        } else if self.game.is_some() {
            self.show_game(ui, &ctx);
        } else {
            self.show_setup(ui);
        }

        // TODO: включить, когда решишь судьбу таймера
        // self.show_timer_window(&ctx);

        self.sync_window_size(&ctx);

        self.show_rosters_window(&ctx);
        self.show_rosters_overview(&ctx);
        self.show_palette_window(&ctx);
    }
}

impl ChgkApp {
    pub(crate) fn sync_window_size(&self, ctx: &egui::Context) {
        let target = if self.in_setup || self.game.is_none() {
            SETUP_WINDOW_SIZE
        } else {
            self.game_window_size()
        };

        let current = ctx.input(|i| i.content_rect().size());
        if (target.x - current.x).abs() > 0.5 || (target.y - current.y).abs() > 0.5 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target));
        }
    }
}

impl ChgkApp {
    fn color_row(ui: &mut egui::Ui, label: &str, color: &mut egui::Color32) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(label);
            let resp = egui::color_picker::color_edit_button_srgba(
                ui,
                color,
                egui::color_picker::Alpha::Opaque,
            );
            changed |= resp.changed();
        });
        changed
    }

    pub(crate) fn show_palette_window(&mut self, ctx: &egui::Context) {
        if !self.palette_window_open {
            return;
        }

        let mut open = self.palette_window_open;
        let mut p = palette(self.dark_mode);
        let mut changed = false;
        let mut reset = false;

        egui::Window::new("🎨 Палитра")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Тема: {}",
                    if self.dark_mode { "тёмная" } else { "светлая" }
                ));
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .max_height(520.0)
                    .show(ui, |ui| {
                        changed |= Self::color_row(ui, "Фон окна", &mut p.background);
                        changed |= Self::color_row(ui, "Панели", &mut p.surface);
                        changed |= Self::color_row(ui, "Карточки/поля", &mut p.card);
                        changed |= Self::color_row(ui, "Границы", &mut p.border);
                        changed |= Self::color_row(ui, "Текст", &mut p.text);
                        changed |= Self::color_row(ui, "Вторичный текст", &mut p.text_muted);
                        changed |= Self::color_row(ui, "Акцент (кнопки)", &mut p.accent);
                        changed |= Self::color_row(ui, "Текст на акценте", &mut p.accent_text);
                        changed |= Self::color_row(ui, "Шапки таблиц", &mut p.header);
                        changed |= Self::color_row(ui, "Текст на шапках", &mut p.header_text);
                        changed |= Self::color_row(ui, "Итоги / R", &mut p.total);
                        changed |= Self::color_row(ui, "Плюс", &mut p.success);
                        changed |= Self::color_row(ui, "Минус", &mut p.danger);
                        changed |= Self::color_row(ui, "Вопрос", &mut p.question);
                    });

                ui.add_space(8.0);
                if ui.button("Сбросить к стандартной").clicked() {
                    reset = true;
                }
            });

        self.palette_window_open = open;

        if reset {
            set_custom_palette(self.dark_mode, None);
            apply_theme(ctx);
            ctx.request_repaint();
        } else if changed {
            set_custom_palette(self.dark_mode, Some(p));
            apply_theme(ctx);
            ctx.request_repaint();
        }
    }
}
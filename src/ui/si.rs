use eframe::egui;

use crate::models::si_game::QUESTION_PRICES;
use crate::ui::save_game::my_toasts;
use crate::ui::si_app::SiApp;
use crate::ui::theme::{apply_theme, palette, SETUP_WINDOW_SIZE};

mod game_view;
mod grid;
mod player_cells;
mod setup;

impl Default for SiApp {
    fn default() -> Self {
        Self {
            round_count: 3,
            player_count: 4,
            questions_per_round: QUESTION_PRICES.len(),
            game: None,
            in_setup: true,
            results_locked: false,
            rounds_vertical: true,
            dark_mode: false,
            toasts: my_toasts(),
            hovered_cell: None,
            locked_questions: Default::default(),
            last_sent_size: None,
            request_menu: false,
        }
    }
}

impl eframe::App for SiApp {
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

        if self.in_setup || self.game.is_none() {
            self.show_setup(ui);
        } else {
            self.show_game(ui, &ctx);
        }

        self.sync_window_size(&ctx);
    }
}

impl SiApp {
    pub(crate) fn sync_window_size(&self, ctx: &egui::Context) {
        let target = if self.in_setup || self.game.is_none() {
            SETUP_WINDOW_SIZE
        } else {
            self.si_game_window_size()
        };
        let current = ctx.input(|i| i.content_rect().size());
        if (target.x - current.x).abs() > 0.5 || (target.y - current.y).abs() > 0.5 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target));
        }
    }
}
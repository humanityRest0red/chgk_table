use eframe::egui;

use crate::models::si_game::SiGame;
use crate::ui::chgk_app::ChgkApp;
use crate::ui::si_app::SiApp;
use crate::ui::theme::{apply_theme, palette, SETUP_WINDOW_SIZE};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GameKind {
    Chgk,
    Si,
}

enum Screen {
    Menu,
    Chgk,
    Si,
}

pub struct MainApp {
    kind: GameKind,
    screen: Screen,
    chgk: Option<ChgkApp>,
    si: Option<SiApp>,
    dark_mode: bool,
    last_menu_size: Option<egui::Vec2>,
}

impl Default for MainApp {
    fn default() -> Self {
        Self {
            kind: GameKind::Chgk,
            screen: Screen::Menu,
            chgk: None,
            si: None,
            dark_mode: false,
            last_menu_size: None,
        }
    }
}

impl eframe::App for MainApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        let p = palette(self.dark_mode);
        ui.painter().rect_filled(ui.max_rect(), 0.0, p.background);
        apply_styles(&ctx);
        ctx.set_theme(if self.dark_mode { egui::Theme::Dark } else { egui::Theme::Light });
        apply_theme(&ctx);

        match self.screen {
            Screen::Menu => {
                if self.last_menu_size != Some(SETUP_WINDOW_SIZE) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(SETUP_WINDOW_SIZE));
                    self.last_menu_size = Some(SETUP_WINDOW_SIZE);
                }
                self.show_menu(ui);
            }
            Screen::Chgk => {
                self.last_menu_size = None;
                if let Some(chgk) = self.chgk.as_mut() {
                    chgk.dark_mode = self.dark_mode;
                    eframe::App::ui(chgk, ui, frame);
                    self.dark_mode = chgk.dark_mode;
                    if chgk.request_menu {
                        chgk.request_menu = false;
                        self.screen = Screen::Menu;
                    }
                }
            }
            Screen::Si => {
                self.last_menu_size = None;
                if let Some(si) = self.si.as_mut() {
                    si.dark_mode = self.dark_mode;
                    eframe::App::ui(si, ui, frame);
                    self.dark_mode = si.dark_mode;
                    if si.request_menu {
                        si.request_menu = false;
                        self.screen = Screen::Menu;
                    }
                }
            }
        }
    }
}

fn apply_styles(ctx: &egui::Context) {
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
}

impl MainApp {
    fn show_menu(&mut self, ui: &mut egui::Ui) {
        let p = palette(self.dark_mode);

        ui.vertical_centered(|ui| {
            egui::Frame::new()
                .fill(p.card)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(egui::CornerRadius::same(18))
                .inner_margin(egui::Margin::same(24))
                .show(ui, |ui| {
                    ui.heading("Выбор игры");
                    ui.add_space(12.0);

                    egui::ComboBox::from_label("Игра")
                        .selected_text(match self.kind {
                            GameKind::Chgk => "Что Где Когда",
                            GameKind::Si => "Своя игра",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.kind, GameKind::Chgk, "Что Где Когда");
                            ui.selectable_value(&mut self.kind, GameKind::Si, "Своя игра");
                        });

                    ui.add_space(16.0);

                    if self.kind == GameKind::Si {
                        let si = self.si.get_or_insert_with(SiApp::default);
                        egui::Grid::new("si_start_grid")
                            .num_columns(2)
                            .spacing([20.0, 12.0])
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new("Количество игроков").color(p.text));
                                ui.add(egui::DragValue::new(&mut si.player_count).range(1..=20));
                                ui.end_row();

                                ui.label(egui::RichText::new("Количество туров").color(p.text));
                                ui.add(egui::DragValue::new(&mut si.round_count).range(1..=10));
                                ui.end_row();

                                ui.label(egui::RichText::new("Вопросов в туре").color(p.text));
                                ui.label(egui::RichText::new("5 (цены 10–50)").color(p.text));
                                ui.end_row();
                            });
                    } else {
                        ui.label(
                            egui::RichText::new(
                                "Настройки туров, вопросов и команд — в следующем окне.",
                            )
                            .color(p.text),
                        );
                    }

                    ui.add_space(20.0);

                    if ui
                        .add_sized(
                            [240.0, 44.0],
                            egui::Button::new(
                                egui::RichText::new("Начать")
                                    .size(18.0)
                                    .strong()
                                    .color(p.accent_text),
                            )
                            .fill(p.accent)
                            .corner_radius(egui::CornerRadius::same(10)),
                        )
                        .clicked()
                    {
                        match self.kind {
                            GameKind::Chgk => {
                                let app = self.chgk.get_or_insert_with(ChgkApp::default);
                                app.dark_mode = self.dark_mode;
                                self.screen = Screen::Chgk;
                            }
                            GameKind::Si => {
                                let app = self.si.get_or_insert_with(SiApp::default);
                                app.dark_mode = self.dark_mode;
                                app.game = Some(SiGame::new(
                                    app.round_count,
                                    app.questions_per_round,
                                    app.player_count,
                                ));
                                app.in_setup = false;
                                self.screen = Screen::Si;
                            }
                        }
                    }
                });
        });
    }
}
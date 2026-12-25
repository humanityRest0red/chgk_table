use eframe::egui;
use egui_toast::Toasts;

use crate::models::si_game::SiGame;

pub struct SiApp {
    pub(crate) round_count: usize,
    pub(crate) player_count: usize,
    pub(crate) questions_per_round: usize,
    pub(crate) game: Option<SiGame>,
    pub(crate) in_setup: bool,
    pub(crate) results_locked: bool,
    pub(crate) rounds_vertical: bool,
    pub(crate) dark_mode: bool,
    pub(crate) toasts: Toasts,
    pub(crate) hovered_cell: Option<(usize, usize, usize)>,
    pub(crate) locked_questions: std::collections::BTreeSet<usize>,
    pub(crate) last_sent_size: Option<egui::Vec2>,
    pub(crate) request_menu: bool,
}
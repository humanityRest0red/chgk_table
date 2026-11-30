#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod models;
mod ui;
mod utils;

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/klio.png"))
        .expect("не удалось загрузить иконку");
    
    const WIN_SIZE: [f32; 2] = [1200.0, 800.0];

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_position([100.0, 100.0])
            .with_icon(std::sync::Arc::new(icon))
            // Обход бага winit: окна с resizable(false) на Windows
            // не перетаскиваются за заголовок. Оставляем resizable,
            // но фиксируем размер равными min и max.
            .with_resizable(true),
            // .with_min_inner_size(WIN_SIZE)
            // .with_max_inner_size(WIN_SIZE),
        ..Default::default()
    };

    eframe::run_native(
        "Таблица «Что? Где? Когда?»",
        options,
        Box::new(|cc| {
            // Фиксируем масштаб 1.0
            cc.egui_ctx.set_pixels_per_point(1.0);
            Ok(Box::new(ui::chgk_app::ChgkApp::default()))
        }),
    )
}

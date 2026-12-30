mod artwork;
mod package;
mod platform;
mod theme;
mod ui;

fn main() -> eframe::Result {
    let icon = artwork::app_icon();
    let icon_data = eframe::egui::IconData {
        width: icon.width(),
        height: icon.height(),
        rgba: icon.into_raw(),
    };
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([900.0, 680.0])
            .with_min_inner_size([720.0, 520.0])
            .with_title("Mouse Anima")
            .with_icon(std::sync::Arc::new(icon_data)),
        ..Default::default()
    };

    eframe::run_native(
        "Mouse Anima",
        options,
        Box::new(|cc| Ok(Box::new(ui::ThemeEditor::new(cc)))),
    )
}

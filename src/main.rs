mod package;
mod platform;
mod theme;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([900.0, 680.0])
            .with_min_inner_size([720.0, 520.0])
            .with_title("Mouse Anima"),
        ..Default::default()
    };

    eframe::run_native(
        "Mouse Anima",
        options,
        Box::new(|cc| Ok(Box::new(ui::ThemeEditor::new(cc)))),
    )
}

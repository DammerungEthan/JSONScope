// Sin consola adicional en Windows para builds de release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use jsonscope::app;

fn main() -> anyhow::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("JSONScope")
            .with_app_id("jsonscope")
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([640.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "JSONScope",
        options,
        Box::new(|cc| Ok(Box::new(app::JsonScopeApp::new(cc)))),
    )
    .map_err(|err| anyhow::anyhow!("could not start the graphical interface: {err}"))
}

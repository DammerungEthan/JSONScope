/// Tema inicial de la aplicación.
pub fn apply_default(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
}

/// Botón para alternar entre el tema oscuro y el claro.
pub fn toggle(ui: &mut egui::Ui) {
    let (label, next) = if ui.visuals().dark_mode {
        ("Light theme", egui::Theme::Light)
    } else {
        ("Dark theme", egui::Theme::Dark)
    };
    if ui.button(label).clicked() {
        ui.ctx().set_theme(next);
    }
}

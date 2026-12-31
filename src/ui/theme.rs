/// Tema inicial de la aplicación y esquinas rectas en ambos temas.
pub fn apply_default(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| square_corners(&mut style.visuals));
}

fn square_corners(visuals: &mut egui::Visuals) {
    let widgets = &mut visuals.widgets;
    for widget in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::ZERO;
    }
    visuals.window_corner_radius = egui::CornerRadius::ZERO;
    visuals.menu_corner_radius = egui::CornerRadius::ZERO;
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

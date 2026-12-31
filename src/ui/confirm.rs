//! Aviso de cambios sin guardar.

use crate::app::Choice;

pub fn show(ctx: &egui::Context) -> Option<Choice> {
    // Evita que las teclas sigan llegando al editor que hay detrás.
    ctx.memory_mut(|memory| {
        if let Some(focused) = memory.focused() {
            memory.surrender_focus(focused);
        }
    });

    let mut choice = None;
    let modal = egui::Modal::new(egui::Id::unique("unsaved_changes")).show(ctx, |ui| {
        ui.heading("Unsaved changes");
        ui.label("Do you want to save the changes to this document?");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for (label, value) in [
                ("Save", Choice::Save),
                ("Discard", Choice::Discard),
                ("Cancel", Choice::Cancel),
            ] {
                if ui.button(label).clicked() {
                    choice = Some(value);
                }
            }
        });
    });
    if modal.should_close() {
        choice = Some(Choice::Cancel);
    }
    choice
}

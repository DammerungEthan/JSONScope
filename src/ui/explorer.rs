//! Panel lateral con el árbol; al elegir un nodo se localiza en el editor.

use crate::app::{OpenDocument, Session};
use crate::core::locate;
use crate::viewer;

pub fn show(root: &mut egui::Ui, session: &mut Session) {
    egui::Panel::left("explorer")
        .resizable(true)
        .default_size(300.0)
        .size_range(180.0..=600.0)
        .show(root, |ui| {
            ui.heading("Explorer");
            ui.separator();
            match &mut session.open {
                Some(open) => tree(ui, open),
                None => {
                    ui.weak("Open a JSON file to explore it.");
                }
            }
            ui.take_available_space();
        });
}

fn tree(ui: &mut egui::Ui, open: &mut OpenDocument) {
    let Some(value) = open.document.value() else {
        ui.weak("No valid JSON to display.");
        return;
    };
    let stale = open.document.error().is_some();
    if stale {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "Showing the last valid version.",
        );
    }
    // Con el texto inválido las posiciones ya no corresponden al árbol.
    if viewer::show(ui, value, &mut open.tree)
        && !stale
        && let Some(path) = open.tree.selected()
        && let Some(range) = locate(open.document.text(), path)
    {
        open.editor.reveal(open.document.text(), range);
    }
}

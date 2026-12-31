//! Barra de estado.

use crate::app::{OpenDocument, Session};
use crate::viewer::{self, Kind};

pub fn show(root: &mut egui::Ui, session: &Session) {
    egui::Panel::bottom("status_bar").show(root, |ui| {
        if let Some(notice) = &session.notice {
            if notice.is_error {
                ui.colored_label(ui.visuals().error_fg_color, &notice.text);
            } else {
                ui.label(&notice.text);
            }
        }
        ui.horizontal_wrapped(|ui| match &session.open {
            None => {
                ui.label("No document");
            }
            Some(open) => document_status(ui, open),
        });
    });
}

fn document_status(ui: &mut egui::Ui, open: &OpenDocument) {
    match open.document.error() {
        None => {
            ui.label("Valid JSON");
        }
        Some(error) => {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
        }
    }
    ui.separator();
    ui.label(if open.document.is_modified() {
        "Modified"
    } else {
        "Saved"
    });
    ui.separator();
    ui.label(format!("Lines: {}", open.document.line_count()));
    ui.separator();
    ui.label(size(open.document.text().len()));
    if let Some((line, column)) = open.editor.cursor() {
        ui.separator();
        ui.label(format!("Ln {line}, Col {column}"));
    }
    selection(ui, open);
}

/// Ruta y tipo del nodo seleccionado.
fn selection(ui: &mut egui::Ui, open: &OpenDocument) {
    let (Some(root), Some(path)) = (open.document.value(), open.tree.selected()) else {
        return;
    };
    let Some(value) = viewer::lookup(root, path) else {
        return;
    };
    let text = viewer::path_string(path);
    ui.separator();
    if ui.button("Copy path").clicked() {
        ui.ctx().copy_text(text.clone());
    }
    ui.monospace(text);
    ui.weak(Kind::of(value).name());
}

/// Tamaño del texto en memoria, sin BOM ni retornos de carro.
fn size(bytes: usize) -> String {
    match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => format!("{:.1} KB", bytes as f64 / 1024.0),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

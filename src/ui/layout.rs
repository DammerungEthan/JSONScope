//! Disposición principal: barra superior, explorador, editor y barra de estado.

use std::path::Path;

use crate::core::Document;
use crate::editor::Editor;
use crate::viewer::{self, Kind, TreeState};

pub struct FileView<'a> {
    pub path: &'a Path,
    pub document: &'a mut Document,
    pub tree: &'a mut TreeState,
    pub editor: &'a mut Editor,
}

/// Datos que la interfaz muestra; no posee estado propio.
pub struct ViewModel<'a> {
    pub file: Option<FileView<'a>>,
    pub error: Option<&'a str>,
    pub dialog_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Open,
}

/// El orden importa: los paneles laterales reservan espacio antes que el central.
pub fn show(root: &mut egui::Ui, view: &mut ViewModel<'_>) -> Option<Action> {
    let mut action = None;
    let shortcut = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::O);

    egui::Panel::top("toolbar").show(root, |ui| {
        ui.horizontal(|ui| {
            let clicked = ui
                .add_enabled(!view.dialog_open, egui::Button::new("Open…"))
                .clicked();
            if clicked || ui.input_mut(|input| input.consume_shortcut(&shortcut)) {
                action = Some(Action::Open);
            }
            if let Some(file) = &view.file {
                ui.label(file.path.display().to_string());
            }
        });
    });

    egui::Panel::bottom("status_bar").show(root, |ui| {
        if let Some(error) = view.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        ui.horizontal(|ui| match &view.file {
            None => {
                ui.label("No document");
            }
            Some(file) => {
                match file.document.error() {
                    None => {
                        ui.label("Valid JSON");
                    }
                    Some(error) => {
                        ui.colored_label(ui.visuals().error_fg_color, error.to_string());
                    }
                }
                show_selection(ui, file);
            }
        });
    });

    egui::Panel::left("explorer")
        .resizable(true)
        .default_size(300.0)
        .size_range(180.0..=600.0)
        .show(root, |ui| {
            ui.heading("Explorer");
            ui.separator();
            match &mut view.file {
                Some(file) => show_explorer(ui, file),
                None => {
                    ui.weak("Open a JSON file to explore it.");
                }
            }
            ui.take_available_space();
        });

    egui::CentralPanel::default().show(root, |ui| match &mut view.file {
        Some(file) => {
            if file.editor.show(ui, file.document) {
                file.tree.invalidate();
                ui.ctx().request_repaint();
            }
        }
        None => {
            ui.centered_and_justified(|ui| ui.weak("Open a JSON file (Ctrl+O)."));
        }
    });

    action
}

fn show_explorer(ui: &mut egui::Ui, file: &mut FileView<'_>) {
    let Some(value) = file.document.value() else {
        ui.weak("No valid JSON to display.");
        return;
    };
    if file.document.error().is_some() {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "Showing the last valid version.",
        );
    }
    viewer::show(ui, value, file.tree);
}

/// Ruta y tipo del nodo seleccionado.
fn show_selection(ui: &mut egui::Ui, file: &FileView<'_>) {
    let (Some(root), Some(path)) = (file.document.value(), file.tree.selected()) else {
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

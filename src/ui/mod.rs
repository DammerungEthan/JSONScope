//! Componentes gráficos, disposición y temas.

mod confirm;
mod explorer;
mod status;
pub mod theme;
mod toolbar;

use crate::app::{Choice, Session};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Open,
    Save,
    SaveAs,
    Format,
    Minify,
    Validate,
    Resolve(Choice),
}

/// El orden importa: los paneles laterales reservan espacio antes que el central.
pub fn show(root: &mut egui::Ui, session: &mut Session, dialog_open: bool) -> Option<Action> {
    let mut action = toolbar::show(root, session, dialog_open);
    status::show(root, session);
    explorer::show(root, session);

    egui::CentralPanel::default().show(root, |ui| match &mut session.open {
        Some(open) => {
            if open.editor.show(ui, &mut open.document) {
                open.tree.invalidate();
                session.notice = None;
                ui.ctx().request_repaint();
            }
        }
        None => {
            ui.centered_and_justified(|ui| ui.weak("Open a JSON file (Ctrl+O)."));
        }
    });

    if session.pending.is_some() {
        action = confirm::show(root.ctx()).map(Action::Resolve);
    }
    action
}

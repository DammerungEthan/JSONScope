//! Barra superior y atajos de teclado.

use egui::{Key, KeyboardShortcut, Modifiers};

use super::{Action, theme};
use crate::app::Session;

const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const SAVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
const SAVE_AS: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S);

pub fn show(root: &mut egui::Ui, session: &Session, dialog_open: bool) -> Option<Action> {
    let mut action = None;
    // Con una confirmación en pantalla solo valen sus botones.
    let idle = session.pending.is_none();
    let has_file = session.open.is_some() && idle;
    let valid = has_file
        && session
            .open
            .as_ref()
            .is_some_and(|open| open.document.error().is_none());

    egui::Panel::top("toolbar").show(root, |ui| {
        ui.horizontal_wrapped(|ui| {
            let mut button = |ui: &mut egui::Ui, enabled, label, hint: &str, value| {
                let response = ui.add_enabled(enabled, egui::Button::new(label));
                if response.on_hover_text(hint).clicked() {
                    action = Some(value);
                }
            };
            let free = !dialog_open && idle;
            button(ui, free, "Open…", "Ctrl+O", Action::Open);
            button(ui, has_file, "Save", "Ctrl+S", Action::Save);
            button(
                ui,
                has_file && free,
                "Save as…",
                "Ctrl+Shift+S",
                Action::SaveAs,
            );
            ui.separator();
            button(ui, valid, "Format", "Indent with 2 spaces", Action::Format);
            button(ui, valid, "Minify", "Remove whitespace", Action::Minify);
            button(
                ui,
                has_file,
                "Validate",
                "Go to the first error",
                Action::Validate,
            );
            ui.separator();
            theme::toggle(ui);
            if let Some(open) = &session.open {
                ui.separator();
                ui.label(open.path.display().to_string());
            }
        });

        // Ctrl+Shift+S va primero: Ctrl+S también lo aceptaría.
        for (shortcut, enabled, value) in [
            (SAVE_AS, has_file && !dialog_open, Action::SaveAs),
            (SAVE, has_file, Action::Save),
            (OPEN, idle && !dialog_open, Action::Open),
        ] {
            if ui.input_mut(|input| input.consume_shortcut(&shortcut)) && enabled {
                action = Some(value);
            }
        }
    });
    action
}

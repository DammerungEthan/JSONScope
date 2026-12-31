//! Diálogos de archivo en otro hilo, para no bloquear la ventana.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui;

#[derive(Debug, Clone, Copy)]
pub enum DialogKind {
    Open,
    SaveAs,
}

pub struct Dialog {
    pub kind: DialogKind,
    receiver: Receiver<Option<PathBuf>>,
}

impl Dialog {
    pub fn show(ctx: &egui::Context, kind: DialogKind, current: Option<PathBuf>) -> Self {
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .add_filter("All files", &["*"]);
            if let Some(folder) = current.as_ref().and_then(|path| path.parent()) {
                dialog = dialog.set_directory(folder);
            }
            let path = match kind {
                DialogKind::Open => dialog.pick_file(),
                DialogKind::SaveAs => {
                    if let Some(name) = current.as_ref().and_then(|path| path.file_name()) {
                        dialog = dialog.set_file_name(name.to_string_lossy());
                    }
                    dialog.save_file()
                }
            };
            // Falla solo si la aplicación ya se cerró.
            let _ = sender.send(path);
            ctx.request_repaint();
        });
        Self { kind, receiver }
    }

    /// `None` mientras el diálogo siga abierto.
    pub fn poll(&self) -> Option<Result<Option<PathBuf>, String>> {
        match self.receiver.try_recv() {
            Ok(path) => Some(Ok(path)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(Err("The file dialog could not be opened".to_owned()))
            }
        }
    }
}

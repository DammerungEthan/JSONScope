//! Coordinación general y gestión de estados.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::core::Document;
use crate::editor::Editor;
use crate::services::files;
use crate::ui::{self, layout::Action};
use crate::viewer::TreeState;

struct OpenDocument {
    path: PathBuf,
    document: Document,
    tree: TreeState,
    editor: Editor,
}

#[derive(Default)]
pub struct JsonScopeApp {
    open: Option<OpenDocument>,
    /// Último error de una operación, visible hasta la siguiente apertura.
    error: Option<String>,
    /// Diálogo de apertura en curso, en otro hilo para no bloquear la ventana.
    dialog: Option<Receiver<Option<PathBuf>>>,
    /// Documentos abiertos hasta ahora; separa sus historiales de deshacer.
    generation: u64,
}

impl JsonScopeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply_default(&cc.egui_ctx);
        Self::default()
    }

    fn show_open_dialog(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let path = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .add_filter("All files", &["*"])
                .pick_file();
            // Falla solo si la aplicación ya se cerró.
            let _ = sender.send(path);
            ctx.request_repaint();
        });
        self.dialog = Some(receiver);
    }

    fn poll_dialog(&mut self) {
        let Some(receiver) = &self.dialog else { return };
        match receiver.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(Some(path)) => self.load(&path),
            Ok(None) => {} // Cancelado.
            Err(TryRecvError::Disconnected) => {
                self.error = Some("The file dialog could not be opened".to_owned());
            }
        }
        self.dialog = None;
    }

    /// Si la lectura falla se conserva el documento anterior.
    fn load(&mut self, path: &Path) {
        match files::read(path) {
            Ok(file) => {
                self.generation += 1;
                self.open = Some(OpenDocument {
                    path: path.to_path_buf(),
                    document: Document::new(file.text),
                    tree: TreeState::default(),
                    editor: Editor::new(self.generation),
                });
                self.error = None;
            }
            Err(err) => self.error = Some(format!("{err:#}")),
        }
    }
}

impl eframe::App for JsonScopeApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_dialog();

        let mut view = ui::layout::ViewModel {
            file: self.open.as_mut().map(|open| ui::layout::FileView {
                path: &open.path,
                document: &mut open.document,
                tree: &mut open.tree,
                editor: &mut open.editor,
            }),
            error: self.error.as_deref(),
            dialog_open: self.dialog.is_some(),
        };
        let action = ui::layout::show(root, &mut view);

        if action == Some(Action::Open) {
            self.show_open_dialog(root.ctx());
        }
    }
}

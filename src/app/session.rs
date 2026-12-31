//! Estado del documento abierto y operaciones sobre él, sin ventanas.

use std::path::PathBuf;

use eframe::egui;

use crate::core::{Document, JsonError};
use crate::editor::Editor;
use crate::services::files::{self, Encoding};
use crate::viewer::TreeState;

pub struct OpenDocument {
    pub path: PathBuf,
    pub document: Document,
    pub encoding: Encoding,
    pub tree: TreeState,
    pub editor: Editor,
}

/// Mensaje sobre la última operación.
pub struct Notice {
    pub text: String,
    pub is_error: bool,
}

impl Notice {
    pub fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: false,
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: true,
        }
    }
}

/// Acción que descartaría cambios sin guardar y espera confirmación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pending {
    Load(PathBuf),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Save,
    Discard,
    Cancel,
}

#[derive(Default)]
pub struct Session {
    pub open: Option<OpenDocument>,
    pub notice: Option<Notice>,
    pub pending: Option<Pending>,
    /// El usuario ya ha confirmado que la ventana puede cerrarse.
    pub closing: bool,
    /// Documentos abiertos hasta ahora; separa sus historiales de deshacer.
    generation: u64,
}

impl Session {
    pub fn is_modified(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.document.is_modified())
    }

    pub fn title(&self) -> String {
        match &self.open {
            None => "JSONScope".to_owned(),
            Some(open) => {
                let name = open.path.file_name().unwrap_or(open.path.as_os_str());
                let mark = if open.document.is_modified() {
                    "• "
                } else {
                    ""
                };
                format!("{mark}{} — JSONScope", name.to_string_lossy())
            }
        }
    }

    /// Carga un archivo, pidiendo confirmación si hay cambios sin guardar.
    pub fn request_load(&mut self, path: PathBuf) {
        if self.is_modified() {
            self.pending = Some(Pending::Load(path));
        } else {
            self.load(path);
        }
    }

    /// Devuelve `false` si el cierre debe esperar a una confirmación.
    pub fn may_close(&mut self) -> bool {
        if self.closing || !self.is_modified() {
            return true;
        }
        self.pending = Some(Pending::Close);
        false
    }

    pub fn resolve(&mut self, choice: Choice) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        match choice {
            Choice::Cancel => return,
            // Si no se puede guardar, no se descarta nada.
            Choice::Save if !self.save() => return,
            Choice::Save | Choice::Discard => {}
        }
        match pending {
            Pending::Load(path) => self.load(path),
            Pending::Close => self.closing = true,
        }
    }

    /// Si la lectura falla se conserva el documento anterior.
    fn load(&mut self, path: PathBuf) {
        match files::read(&path) {
            Ok(file) => {
                self.generation += 1;
                self.open = Some(OpenDocument {
                    path,
                    document: Document::new(file.text),
                    encoding: file.encoding,
                    tree: TreeState::default(),
                    editor: Editor::new(self.generation),
                });
                self.notice = None;
            }
            Err(err) => self.notice = Some(Notice::error(format!("{err:#}"))),
        }
    }

    pub fn save(&mut self) -> bool {
        match &self.open {
            Some(open) => self.save_as(open.path.clone()),
            None => false,
        }
    }

    /// La ruta del documento solo cambia si la escritura tiene éxito.
    pub fn save_as(&mut self, path: PathBuf) -> bool {
        let Some(open) = &mut self.open else {
            return false;
        };
        match files::write(&path, open.document.text(), open.encoding) {
            Ok(()) => {
                open.path = path;
                open.document.mark_saved();
                self.notice = Some(Notice::info(if open.document.error().is_some() {
                    "Saved. Note: the document is not valid JSON."
                } else {
                    "Saved."
                }));
                true
            }
            Err(err) => {
                self.notice = Some(Notice::error(format!("{err:#}")));
                false
            }
        }
    }

    pub fn format(&mut self, ctx: &egui::Context) {
        self.rewrite(ctx, Document::format);
    }

    pub fn minify(&mut self, ctx: &egui::Context) {
        self.rewrite(ctx, Document::minify);
    }

    fn rewrite(
        &mut self,
        ctx: &egui::Context,
        transform: fn(&mut Document) -> Result<(), JsonError>,
    ) {
        let Some(open) = &mut self.open else { return };
        open.editor.checkpoint(ctx, open.document.text());
        self.notice = transform(&mut open.document)
            .err()
            .map(|error| Notice::error(error.to_string()));
        open.tree.invalidate();
    }

    /// Informa del resultado y, si hay un error, lleva el cursor hasta él.
    pub fn validate(&mut self) {
        let Some(open) = &mut self.open else { return };
        self.notice = Some(match open.document.error() {
            None => Notice::info("The document is valid JSON."),
            Some(error) => {
                let text = open.document.text();
                let offset = error_offset(text, error);
                open.editor.reveal(text, offset..offset);
                Notice::error("The cursor is at the first error.")
            }
        });
    }
}

/// Posición en bytes de un error; su columna también se cuenta en bytes.
fn error_offset(text: &str, error: &JsonError) -> usize {
    let line_start: usize = text
        .split_inclusive('\n')
        .take(error.line.saturating_sub(1))
        .map(str::len)
        .sum();
    let mut offset = (line_start + error.column.saturating_sub(1)).min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

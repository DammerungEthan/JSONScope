//! Editor de texto con numeración de líneas.

use std::hash::{DefaultHasher, Hash, Hasher};

use egui::text::{CCursor, CCursorRange, LayoutJob};
use egui::text_edit::TextEditState;
use egui::util::undoer::{Settings, Undoer};
use egui::{Align2, TextStyle};

use super::highlight::Highlighter;
use crate::core::Document;

const GUTTER_PADDING: f32 = 8.0;
/// A partir de este tamaño se guardan menos pasos de deshacer, porque cada uno
/// es una copia completa del texto.
const LARGE_DOCUMENT: usize = 1024 * 1024;
const LARGE_DOCUMENT_UNDOS: usize = 10;

/// Estado visual del editor de un documento. El texto vive en `Document`.
pub struct Editor {
    /// Identifica el historial de deshacer: uno distinto por documento abierto.
    id: egui::Id,
    /// Último resaltado, junto con la huella del texto y tema que lo produjeron.
    cache: Option<(u64, LayoutJob)>,
    highlighter: Highlighter,
    /// Ancho del texto en el fotograma anterior, para el desplazamiento horizontal.
    text_width: f32,
    /// Rango de caracteres que hay que seleccionar y mostrar.
    reveal: Option<(usize, usize)>,
    /// Línea y columna del cursor, desde 1.
    cursor: Option<(usize, usize)>,
    prepared: bool,
}

impl Editor {
    pub fn new(generation: u64) -> Self {
        Self {
            id: egui::Id::unique(("editor", generation)),
            cache: None,
            highlighter: Highlighter::default(),
            text_width: 0.0,
            reveal: None,
            cursor: None,
            prepared: false,
        }
    }

    pub fn id(&self) -> egui::Id {
        self.id
    }

    pub fn cursor(&self) -> Option<(usize, usize)> {
        self.cursor
    }

    /// Selecciona y desplaza hasta un rango en bytes en el siguiente fotograma.
    pub fn reveal(&mut self, text: &str, range: std::ops::Range<usize>) {
        let chars = |end: usize| {
            text.char_indices()
                .take_while(|(index, _)| *index < end)
                .count()
        };
        self.reveal = Some((chars(range.start), chars(range.end)));
    }

    /// Crea un punto de deshacer antes de un cambio hecho desde fuera del editor.
    pub fn checkpoint(&self, ctx: &egui::Context, text: &str) {
        let Some(state) = TextEditState::load(ctx, self.id) else {
            return;
        };
        let cursor = state.cursor.char_range().unwrap_or_default();
        let mut undoer = state.undoer();
        undoer.add_undo(&(cursor, text.to_owned()));
        let mut state = state;
        state.set_undoer(undoer);
        state.store(ctx, self.id);
    }

    fn prepare(&mut self, ctx: &egui::Context, length: usize) {
        if !self.prepared && length > LARGE_DOCUMENT {
            let mut state = TextEditState::default();
            state.set_undoer(Undoer::with_settings(Settings {
                max_undos: LARGE_DOCUMENT_UNDOS,
                ..Default::default()
            }));
            state.store(ctx, self.id);
        }
        self.prepared = true;
    }

    /// Devuelve `true` si el usuario ha cambiado el texto.
    pub fn show(&mut self, ui: &mut egui::Ui, document: &mut Document) -> bool {
        let font = TextStyle::Monospace.resolve(ui.style());
        let digit_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
        let lines = document.line_count();
        self.prepare(ui.ctx(), document.text().len());
        let gutter_width = digit_width * lines.to_string().len().max(2) as f32 + GUTTER_PADDING;

        let area = ui.available_rect_before_wrap();
        let gutter = area.with_max_x(area.left() + gutter_width);
        let text_area = area.with_min_x(gutter.right() + GUTTER_PADDING);

        let reveal = self.reveal.take();
        if let Some((start, end)) = reveal {
            let mut state = TextEditState::load(ui.ctx(), self.id).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::two(
                CCursor::new(end),
                CCursor::new(start),
            )));
            state.store(ui.ctx(), self.id);
            ui.memory_mut(|memory| memory.request_focus(self.id));
        }

        let mut changed = false;
        let mut cursor = None;
        let mut layout = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(text_area), |ui| {
            egui::ScrollArea::both()
                .id_salt(self.id)
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.set_min_width(self.text_width);
                    let rows = (ui.available_height() / ui.fonts_mut(|f| f.row_height(&font)))
                        .floor() as usize;

                    let cache = &mut self.cache;
                    let highlighter = &mut self.highlighter;
                    let mut layouter =
                        |ui: &egui::Ui, text: &dyn egui::TextBuffer, _wrap_width: f32| {
                            let dark = ui.visuals().dark_mode;
                            let mut hasher = DefaultHasher::new();
                            (text.as_str(), dark).hash(&mut hasher);
                            let key = hasher.finish();

                            let job = match cache {
                                Some((cached, job)) if *cached == key => job.clone(),
                                _ => {
                                    let job = highlighter.highlight(
                                        text.as_str(),
                                        TextStyle::Monospace.resolve(ui.style()),
                                        dark,
                                        ui.visuals().text_color(),
                                    );
                                    *cache = Some((key, job.clone()));
                                    job
                                }
                            };
                            ui.fonts_mut(|fonts| fonts.layout_job(job))
                        };

                    document.edit(|text| {
                        let output = egui::TextEdit::multiline(text)
                            .id(self.id)
                            .code_editor()
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .desired_rows(rows)
                            .layouter(&mut layouter)
                            .show(ui);
                        changed = output.response.changed();
                        cursor = output.cursor_range.map(|range| {
                            let position = output.galley.layout_from_cursor(range.primary);
                            (position.row + 1, position.column.0 + 1)
                        });
                        if let Some((start, _)) = reveal {
                            let rect = output
                                .galley
                                .pos_from_cursor(CCursor::new(start))
                                .translate(output.galley_pos.to_vec2());
                            ui.scroll_to_rect(rect, Some(egui::Align::Center));
                        }
                        layout = Some((output.galley, output.galley_pos, ui.clip_rect()));
                        changed
                    });
                });
        });
        ui.advance_cursor_after_rect(area);
        if cursor != self.cursor {
            self.cursor = cursor;
            ui.ctx().request_repaint();
        }

        if let Some((galley, position, clip)) = layout {
            if (galley.size().x - self.text_width).abs() > 0.5 {
                self.text_width = galley.size().x;
                ui.ctx().request_repaint();
            }

            let painter = ui
                .painter()
                .with_clip_rect(gutter.with_min_y(clip.top()).with_max_y(clip.bottom()));
            let color = ui.visuals().weak_text_color();
            // Sin ajuste de línea, cada fila del texto es una línea.
            let first = galley
                .rows
                .partition_point(|row| position.y + row.max_y() < clip.top());
            for (index, row) in galley.rows.iter().enumerate().skip(first) {
                let y = position.y + row.min_y();
                if y > clip.bottom() {
                    break;
                }
                painter.text(
                    egui::pos2(gutter.right(), y),
                    Align2::RIGHT_TOP,
                    index + 1,
                    font.clone(),
                    color,
                );
            }
        }
        changed
    }
}

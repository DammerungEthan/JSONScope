//! Editor de texto con numeración de líneas.

use std::hash::{DefaultHasher, Hash, Hasher};

use egui::text::LayoutJob;
use egui::{Align2, TextStyle};

use super::highlight::highlight;
use crate::core::Document;

const GUTTER_PADDING: f32 = 8.0;

/// Estado visual del editor de un documento. El texto vive en `Document`.
pub struct Editor {
    /// Identifica el historial de deshacer: uno distinto por documento abierto.
    id: egui::Id,
    /// Último resaltado, junto con la huella del texto y tema que lo produjeron.
    cache: Option<(u64, LayoutJob)>,
    /// Ancho del texto en el fotograma anterior, para el desplazamiento horizontal.
    text_width: f32,
}

impl Editor {
    pub fn new(generation: u64) -> Self {
        Self {
            id: egui::Id::unique(("editor", generation)),
            cache: None,
            text_width: 0.0,
        }
    }

    pub fn id(&self) -> egui::Id {
        self.id
    }

    /// Devuelve `true` si el usuario ha cambiado el texto.
    pub fn show(&mut self, ui: &mut egui::Ui, document: &mut Document) -> bool {
        let font = TextStyle::Monospace.resolve(ui.style());
        let digit_width = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
        let lines = document.text().split('\n').count();
        let gutter_width = digit_width * lines.to_string().len().max(2) as f32 + GUTTER_PADDING;

        let area = ui.available_rect_before_wrap();
        let gutter = area.with_max_x(area.left() + gutter_width);
        let text_area = area.with_min_x(gutter.right() + GUTTER_PADDING);

        let mut changed = false;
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
                    let mut layouter =
                        |ui: &egui::Ui, text: &dyn egui::TextBuffer, _wrap_width: f32| {
                            let dark = ui.visuals().dark_mode;
                            let mut hasher = DefaultHasher::new();
                            (text.as_str(), dark).hash(&mut hasher);
                            let key = hasher.finish();

                            let job = match cache {
                                Some((cached, job)) if *cached == key => job.clone(),
                                _ => {
                                    let job = highlight(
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
                        layout = Some((output.galley, output.galley_pos, ui.clip_rect()));
                        changed
                    });
                });
        });
        ui.advance_cursor_after_rect(area);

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

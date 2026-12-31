//! Representación visual del árbol.

use egui::text::LayoutJob;
use egui::{Color32, FontId, TextFormat};
use serde_json::Value;

use super::model::{Kind, TreeState, lookup, path_string};
use crate::core::Segment;

const INDENT: f32 = 14.0;
const MAX_PREVIEW_CHARS: usize = 80;

/// Dibuja solo las filas que caben en pantalla. Devuelve `true` si el usuario
/// ha seleccionado un nodo.
pub fn show(ui: &mut egui::Ui, root: &Value, state: &mut TreeState) -> bool {
    let row_height = ui.spacing().interact_size.y;
    let total = state.rows(root).len();
    let mut toggled = None;
    let mut selected = None;

    egui::ScrollArea::both()
        .auto_shrink(false)
        .show_rows(ui, row_height, total, |ui, range| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            let visible = state.rows(root)[range].to_vec();
            for path in visible {
                let Some(value) = lookup(root, &path) else {
                    continue;
                };
                ui.horizontal(|ui| {
                    ui.set_height(row_height);
                    ui.add_space(INDENT * path.len() as f32);

                    let (rect, toggle) = ui
                        .allocate_exact_size(egui::vec2(INDENT, row_height), egui::Sense::click());
                    if is_expandable(value) {
                        let openness = if state.is_expanded(&path) { 1.0 } else { 0.0 };
                        let icon = toggle.clone().with_new_rect(rect.shrink(2.0));
                        egui::collapsing_header::paint_default_icon(ui, openness, &icon);
                    }

                    let label = row_text(ui, path.last(), value);
                    let is_selected = state.selected() == Some(path.as_slice());
                    let response = ui
                        .selectable_label(is_selected, label)
                        .on_hover_text(Kind::of(value).name());

                    if is_expandable(value) && (toggle.clicked() || response.double_clicked()) {
                        toggled = Some(path.clone());
                    }
                    if response.clicked() || response.secondary_clicked() {
                        selected = Some(path.clone());
                    }
                    response.context_menu(|ui| {
                        if ui.button("Copy path").clicked() {
                            ui.ctx().copy_text(path_string(&path));
                            ui.close();
                        }
                    });
                });
            }
        });

    let clicked = selected.is_some();
    if let Some(path) = selected {
        state.select(path);
        ui.ctx().request_repaint();
    }
    if let Some(path) = toggled {
        state.toggle(&path);
        ui.ctx().request_repaint();
    }
    clicked
}

fn is_expandable(value: &Value) -> bool {
    match value {
        Value::Object(map) => !map.is_empty(),
        Value::Array(items) => !items.is_empty(),
        _ => false,
    }
}

fn row_text(ui: &egui::Ui, segment: Option<&Segment>, value: &Value) -> LayoutJob {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let visuals = ui.visuals();
    let mut job = LayoutJob::default();
    let mut add = |text: &str, color: Color32, font: &FontId| {
        job.append(text, 0.0, TextFormat::simple(font.clone(), color));
    };

    let (key, key_color) = match segment {
        None => ("$".to_owned(), visuals.strong_text_color()),
        Some(Segment::Key(key)) => (truncate(key), visuals.strong_text_color()),
        Some(Segment::Index(index)) => (index.to_string(), visuals.weak_text_color()),
    };
    add(&key, key_color, &font);
    add(": ", visuals.weak_text_color(), &font);
    add(&preview(value), color(Kind::of(value), visuals), &font);
    job
}

fn preview(value: &Value) -> String {
    let count = |n: usize, noun: &str| format!("{n} {noun}{}", if n == 1 { "" } else { "s" });
    match value {
        Value::Object(map) => format!("{{ {} }}", count(map.len(), "key")),
        Value::Array(items) => format!("[ {} ]", count(items.len(), "item")),
        Value::String(text) => Value::from(truncate(text)).to_string(),
        other => other.to_string(),
    }
}

fn truncate(text: &str) -> String {
    match text.char_indices().nth(MAX_PREVIEW_CHARS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        // Los saltos de línea en una clave romperían la altura de la fila.
        None => text.replace(['\n', '\r'], "⏎"),
    }
}

fn color(kind: Kind, visuals: &egui::Visuals) -> Color32 {
    let (dark, light) = match kind {
        Kind::Object | Kind::Array => return visuals.weak_text_color(),
        Kind::String => ((206, 145, 120), (163, 21, 21)),
        Kind::Number => ((181, 206, 168), (9, 134, 88)),
        Kind::Boolean => ((86, 156, 214), (0, 0, 255)),
        Kind::Null => ((197, 134, 192), (128, 0, 128)),
    };
    let (r, g, b) = if visuals.dark_mode { dark } else { light };
    Color32::from_rgb(r, g, b)
}

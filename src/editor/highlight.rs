//! Resaltado de sintaxis JSON con syntect.

use std::sync::OnceLock;

use egui::text::LayoutJob;
use egui::{Color32, FontId, TextFormat};
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

/// Por encima de este tamaño se muestra texto plano: resaltar en cada edición
/// haría que la escritura se sintiera lenta.
pub const HIGHLIGHT_LIMIT: usize = 200 * 1024;

fn assets() -> &'static (SyntaxSet, ThemeSet) {
    static ASSETS: OnceLock<(SyntaxSet, ThemeSet)> = OnceLock::new();
    ASSETS.get_or_init(|| {
        (
            SyntaxSet::load_defaults_newlines(),
            ThemeSet::load_defaults(),
        )
    })
}

/// Las secciones del resultado cubren exactamente `text`, sin ajuste de línea.
pub fn highlight(text: &str, font: FontId, dark: bool, fallback: Color32) -> LayoutJob {
    let mut job = colored(text, &font, dark)
        .unwrap_or_else(|| LayoutJob::simple(text.to_owned(), font, fallback, f32::INFINITY));
    job.wrap.max_width = f32::INFINITY;
    job
}

fn colored(text: &str, font: &FontId, dark: bool) -> Option<LayoutJob> {
    if text.len() > HIGHLIGHT_LIMIT {
        return None;
    }
    let (syntaxes, themes) = assets();
    let syntax = syntaxes.find_syntax_by_extension("json")?;
    let theme = themes.themes.get(if dark {
        "base16-ocean.dark"
    } else {
        "base16-ocean.light"
    })?;

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut job = LayoutJob::default();
    for line in LinesWithEndings::from(text) {
        for (style, part) in highlighter.highlight_line(line, syntaxes).ok()? {
            let color = style.foreground;
            let format =
                TextFormat::simple(font.clone(), Color32::from_rgb(color.r, color.g, color.b));
            job.append(part, 0.0, format);
        }
    }
    Some(job)
}

//! Resaltado de sintaxis JSON con syntect, reutilizando las líneas sin cambios.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

use egui::text::LayoutJob;
use egui::{Color32, FontId, TextFormat};
use syntect::highlighting::{HighlightIterator, HighlightState, ThemeSet};
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};
use syntect::util::LinesWithEndings;

/// Por encima de este tamaño se muestra texto plano: el primer resaltado y los
/// cambios en una sola línea muy larga serían demasiado lentos.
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

/// Estado de syntect entre dos líneas.
#[derive(Clone, PartialEq)]
struct State {
    parse: ParseState,
    highlight: HighlightState,
}

struct Line {
    hash: u64,
    before: State,
    after: State,
    /// Longitud en bytes y color de cada fragmento; `None` es el color normal.
    spans: Vec<(usize, Option<Color32>)>,
}

#[derive(Default)]
pub struct Highlighter {
    lines: Vec<Line>,
    dark: bool,
}

impl Highlighter {
    /// Las secciones del resultado cubren exactamente `text`, sin ajuste de línea.
    pub fn highlight(
        &mut self,
        text: &str,
        font: FontId,
        dark: bool,
        fallback: Color32,
    ) -> LayoutJob {
        let mut job = self
            .colored(text, &font, dark, fallback)
            .unwrap_or_else(|| LayoutJob::simple(text.to_owned(), font, fallback, f32::INFINITY));
        job.wrap.max_width = f32::INFINITY;
        job
    }

    fn colored(
        &mut self,
        text: &str,
        font: &FontId,
        dark: bool,
        fallback: Color32,
    ) -> Option<LayoutJob> {
        let mut previous = std::mem::take(&mut self.lines);
        if self.dark != dark {
            previous.clear();
            self.dark = dark;
        }
        if text.len() > HIGHLIGHT_LIMIT {
            return None;
        }

        let (syntaxes, themes) = assets();
        let syntax = syntaxes.find_syntax_by_extension("json")?;
        let theme = themes.themes.get(if dark {
            "base16-ocean.dark"
        } else {
            "InspiredGitHub"
        })?;
        let styles = syntect::highlighting::Highlighter::new(theme);

        let count = LinesWithEndings::from(text).count();
        let shift = count as isize - previous.len() as isize;
        let mut previous: Vec<Option<Line>> = previous.into_iter().map(Some).collect();
        let mut state = State {
            parse: ParseState::new(syntax),
            highlight: HighlightState::new(&styles, ScopeStack::new()),
        };
        let mut job = LayoutJob::default();

        for (index, line) in LinesWithEndings::from(text).enumerate() {
            let mut hasher = DefaultHasher::new();
            line.hash(&mut hasher);
            let hash = hasher.finish();

            // La misma línea puede estar en su sitio o desplazada por las
            // líneas insertadas o borradas antes de ella.
            let reused = [index as isize, index as isize - shift]
                .into_iter()
                .filter_map(|old| usize::try_from(old).ok())
                .find(|&old| {
                    matches!(previous.get(old), Some(Some(cached))
                        if cached.hash == hash && cached.before == state)
                })
                .and_then(|old| previous[old].take());

            let cached = match reused {
                Some(cached) => cached,
                None => {
                    let before = state.clone();
                    let ops = state.parse.parse_line(line, syntaxes).ok()?;
                    let spans = HighlightIterator::new(&mut state.highlight, &ops, line, &styles)
                        .map(|(style, part)| {
                            let color = style.foreground;
                            // Lo marcado como inválido usa el color del fondo,
                            // pensado para pintarse sobre rojo: sería invisible.
                            let visible = Some(color) != theme.settings.background;
                            let color =
                                visible.then(|| Color32::from_rgb(color.r, color.g, color.b));
                            (part.len(), color)
                        })
                        .collect();
                    Line {
                        hash,
                        before,
                        after: state.clone(),
                        spans,
                    }
                }
            };
            state = cached.after.clone();

            let mut start = 0;
            for &(length, color) in &cached.spans {
                let format = TextFormat::simple(font.clone(), color.unwrap_or(fallback));
                job.append(&line[start..start + length], 0.0, format);
                start += length;
            }
            self.lines.push(cached);
        }
        Some(job)
    }
}

//! Edición de texto y resaltado de sintaxis.

mod highlight;
mod view;

pub use highlight::{HIGHLIGHT_LIMIT, highlight};
pub use view::Editor;

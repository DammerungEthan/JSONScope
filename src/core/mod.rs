//! Procesamiento y gestión de documentos JSON.

mod document;
mod format;
mod locate;

pub use document::{Document, JsonError, parse};
pub use format::{minify, pretty};
pub use locate::{Segment, locate};

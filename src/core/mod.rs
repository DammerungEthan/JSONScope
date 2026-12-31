//! Procesamiento y gestión de documentos JSON.

mod document;
mod format;

pub use document::{Document, JsonError, parse};
pub use format::{minify, pretty};

use std::hash::{DefaultHasher, Hash, Hasher};

use serde_json::Value;

use super::{minify, pretty};

/// Error de validación con su posición en el texto (línea y columna desde 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for JsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Line {}, column {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for JsonError {}

pub fn parse(text: &str) -> Result<Value, JsonError> {
    if text.trim().is_empty() {
        return Err(JsonError {
            message: "the document is empty".to_owned(),
            line: 1,
            column: 1,
        });
    }

    serde_json::from_str(text).map_err(|err| {
        // La posición se guarda aparte, así que se retira del mensaje.
        let full = err.to_string();
        let message = full.split(" at line ").next().unwrap_or(&full).to_owned();
        let (mut line, mut column) = (err.line(), err.column());
        // Columna 0: el carácter inesperado es el salto de la línea anterior.
        if column == 0 && line > 1 {
            line -= 1;
            column = text.split('\n').nth(line - 1).map_or(0, str::len) + 1;
        }
        JsonError {
            message,
            line,
            column: column.max(1),
        }
    })
}

/// Documento abierto. El texto es la fuente de verdad; `value` deriva de él.
#[derive(Debug)]
pub struct Document {
    text: String,
    /// Último árbol válido: se conserva mientras el texto sea inválido.
    value: Option<Value>,
    error: Option<JsonError>,
    modified: bool,
    /// Huella del texto guardado: deshacer hasta él deja de contar como cambio.
    saved: u64,
    lines: usize,
}

impl Document {
    pub fn new(text: String) -> Self {
        let mut document = Self {
            text,
            value: None,
            error: None,
            modified: false,
            saved: 0,
            lines: 0,
        };
        document.saved = fingerprint(&document.text);
        document.analyze();
        document
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn value(&self) -> Option<&Value> {
        self.value.as_ref()
    }

    /// `None` cuando el texto actual es JSON válido.
    pub fn error(&self) -> Option<&JsonError> {
        self.error.as_ref()
    }

    pub fn is_modified(&self) -> bool {
        self.modified
    }

    pub fn mark_saved(&mut self) {
        self.saved = fingerprint(&self.text);
        self.modified = false;
    }

    pub fn line_count(&self) -> usize {
        self.lines
    }

    /// Sustituye el texto y lo analiza una sola vez.
    pub fn set_text(&mut self, text: String) {
        if text != self.text {
            self.text = text;
            self.changed();
        }
    }

    /// Edita el texto en el sitio. `change` devuelve `true` si lo ha modificado.
    pub fn edit(&mut self, change: impl FnOnce(&mut String) -> bool) {
        if change(&mut self.text) {
            self.changed();
        }
    }

    pub fn format(&mut self) -> Result<(), JsonError> {
        self.rewrite(pretty)
    }

    pub fn minify(&mut self) -> Result<(), JsonError> {
        self.rewrite(minify)
    }

    fn rewrite(
        &mut self,
        transform: fn(&str) -> Result<String, JsonError>,
    ) -> Result<(), JsonError> {
        let text = transform(&self.text)?;
        self.set_text(text);
        Ok(())
    }

    fn changed(&mut self) {
        self.modified = fingerprint(&self.text) != self.saved;
        self.analyze();
    }

    fn analyze(&mut self) {
        self.lines = self.text.split('\n').count();
        match parse(&self.text) {
            Ok(value) => {
                self.value = Some(value);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }
}

fn fingerprint(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

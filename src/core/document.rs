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
        JsonError {
            message,
            line: err.line(),
            column: err.column(),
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
}

impl Document {
    pub fn new(text: String) -> Self {
        let mut document = Self {
            text,
            value: None,
            error: None,
            modified: false,
        };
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
        self.modified = false;
    }

    /// Sustituye el texto y lo analiza una sola vez.
    pub fn set_text(&mut self, text: String) {
        if text != self.text {
            self.text = text;
            self.modified = true;
            self.analyze();
        }
    }

    /// Edita el texto en el sitio. `change` devuelve `true` si lo ha modificado.
    pub fn edit(&mut self, change: impl FnOnce(&mut String) -> bool) {
        if change(&mut self.text) {
            self.modified = true;
            self.analyze();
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

    fn analyze(&mut self) {
        match parse(&self.text) {
            Ok(value) => {
                self.value = Some(value);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }
}

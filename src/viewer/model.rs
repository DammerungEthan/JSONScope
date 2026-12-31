//! Estado y lógica del árbol, sin dependencias de la interfaz.

use std::collections::HashSet;

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Segment {
    Key(String),
    Index(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Object,
    Array,
    String,
    Number,
    Boolean,
    Null,
}

impl Kind {
    pub fn of(value: &Value) -> Self {
        match value {
            Value::Object(_) => Self::Object,
            Value::Array(_) => Self::Array,
            Value::String(_) => Self::String,
            Value::Number(_) => Self::Number,
            Value::Bool(_) => Self::Boolean,
            Value::Null => Self::Null,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Array => "array",
            Self::String => "string",
            Self::Number => "number",
            Self::Boolean => "boolean",
            Self::Null => "null",
        }
    }
}

pub fn lookup<'a>(root: &'a Value, path: &[Segment]) -> Option<&'a Value> {
    path.iter().try_fold(root, |value, segment| match segment {
        Segment::Key(key) => value.as_object()?.get(key),
        Segment::Index(index) => value.as_array()?.get(*index),
    })
}

/// Ruta en notación JSONPath, por ejemplo `$.items[0]["first name"]`.
pub fn path_string(path: &[Segment]) -> String {
    let mut out = String::from("$");
    for segment in path {
        match segment {
            Segment::Key(key) if is_identifier(key) => {
                out.push('.');
                out.push_str(key);
            }
            // `Value` produce la cadena entrecomillada y escapada.
            Segment::Key(key) => out.push_str(&format!("[{}]", Value::from(key.as_str()))),
            Segment::Index(index) => out.push_str(&format!("[{index}]")),
        }
    }
    out
}

fn is_identifier(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Expansión, selección y filas visibles (cacheadas entre fotogramas).
#[derive(Debug)]
pub struct TreeState {
    expanded: HashSet<Vec<Segment>>,
    selected: Option<Vec<Segment>>,
    rows: Vec<Vec<Segment>>,
    dirty: bool,
}

impl Default for TreeState {
    /// Solo la raíz aparece expandida.
    fn default() -> Self {
        Self {
            expanded: HashSet::from([Vec::new()]),
            selected: None,
            rows: Vec::new(),
            dirty: true,
        }
    }
}

impl TreeState {
    pub fn selected(&self) -> Option<&[Segment]> {
        self.selected.as_deref()
    }

    pub fn select(&mut self, path: Vec<Segment>) {
        self.selected = Some(path);
    }

    pub fn is_expanded(&self, path: &[Segment]) -> bool {
        self.expanded.contains(path)
    }

    pub fn toggle(&mut self, path: &[Segment]) {
        if !self.expanded.remove(path) {
            self.expanded.insert(path.to_vec());
        }
        self.dirty = true;
    }

    /// Debe llamarse cuando cambie el árbol del documento.
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// Rutas de las filas visibles, recalculadas solo si algo ha cambiado.
    pub fn rows(&mut self, root: &Value) -> &[Vec<Segment>] {
        if self.dirty {
            self.rows.clear();
            collect(root, &mut Vec::new(), &self.expanded, &mut self.rows);
            if self
                .selected
                .as_ref()
                .is_some_and(|path| lookup(root, path).is_none())
            {
                self.selected = None;
            }
            self.dirty = false;
        }
        &self.rows
    }
}

fn collect(
    value: &Value,
    path: &mut Vec<Segment>,
    expanded: &HashSet<Vec<Segment>>,
    rows: &mut Vec<Vec<Segment>>,
) {
    rows.push(path.clone());
    if !expanded.contains(path) {
        return;
    }
    let mut visit = |segment, child| {
        path.push(segment);
        collect(child, path, expanded, rows);
        path.pop();
    };
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                visit(Segment::Key(key.clone()), child);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                visit(Segment::Index(index), child);
            }
        }
        _ => {}
    }
}

//! Localización de un nodo dentro del texto JSON.

use std::ops::Range;

/// Un paso en la ruta hacia un nodo.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Segment {
    Key(String),
    Index(usize),
}

/// Rango en bytes del nodo (con su clave, si la tiene) dentro de `text`,
/// que debe ser JSON válido. Con claves repetidas gana la última, como en el árbol.
pub fn locate(text: &str, path: &[Segment]) -> Option<Range<usize>> {
    let bytes = text.as_bytes();
    let mut value = skip_space(bytes, 0);
    let mut range = value..skip_value(bytes, value);

    for segment in path {
        let close = match (segment, bytes.get(value)?) {
            (Segment::Key(_), b'{') => b'}',
            (Segment::Index(_), b'[') => b']',
            _ => return None,
        };
        let mut position = skip_space(bytes, value + 1);
        let mut index = 0;
        let mut found = None;

        while position < bytes.len() && bytes[position] != close {
            let start = position;
            let matches = match segment {
                Segment::Key(wanted) => {
                    let end = skip_string(bytes, position);
                    let key: String = serde_json::from_str(text.get(position..end)?).ok()?;
                    // Tras la clave vienen los dos puntos.
                    position = skip_space(bytes, skip_space(bytes, end) + 1);
                    key == *wanted
                }
                Segment::Index(wanted) => index == *wanted,
            };
            let end = skip_value(bytes, position);
            if matches {
                found = Some((start, position, end));
            }
            position = skip_space(bytes, end);
            if bytes.get(position) == Some(&b',') {
                position = skip_space(bytes, position + 1);
            }
            index += 1;
        }

        let (start, child, end) = found?;
        value = child;
        range = start..end;
    }
    Some(range)
}

fn skip_space(bytes: &[u8], mut position: usize) -> usize {
    while matches!(bytes.get(position), Some(b' ' | b'\t' | b'\n' | b'\r')) {
        position += 1;
    }
    position
}

/// `position` apunta a la comilla inicial; devuelve el byte siguiente a la final.
fn skip_string(bytes: &[u8], mut position: usize) -> usize {
    position += 1;
    while position < bytes.len() {
        match bytes[position] {
            b'\\' => position += 2,
            b'"' => return position + 1,
            _ => position += 1,
        }
    }
    bytes.len()
}

fn skip_value(bytes: &[u8], mut position: usize) -> usize {
    let mut depth = 0usize;
    while position < bytes.len() {
        match bytes[position] {
            b'"' => {
                position = skip_string(bytes, position);
                if depth == 0 {
                    return position;
                }
                continue;
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                if depth == 0 {
                    return position;
                }
                depth -= 1;
                if depth == 0 {
                    return position + 1;
                }
            }
            b',' | b' ' | b'\t' | b'\n' | b'\r' if depth == 0 => return position,
            _ => {}
        }
        position += 1;
    }
    position
}

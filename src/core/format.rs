//! Formateo y minificación que solo cambian espacios en blanco.
//!
//! No se reserializa desde `Value` porque eso descartaría claves duplicadas y
//! podría reescribir números o secuencias de escape.

use super::{JsonError, parse};

const INDENT: &str = "  ";

pub fn pretty(text: &str) -> Result<String, JsonError> {
    rewrite(text, true)
}

pub fn minify(text: &str) -> Result<String, JsonError> {
    rewrite(text, false)
}

fn rewrite(text: &str, pretty: bool) -> Result<String, JsonError> {
    // Validar primero permite asumir una estructura correcta al recorrerla.
    parse(text)?;

    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().filter_outside_strings().peekable();
    let mut depth = 0usize;

    let newline = |out: &mut String, depth: usize| {
        if pretty {
            out.push('\n');
            for _ in 0..depth {
                out.push_str(INDENT);
            }
        }
    };

    while let Some(c) = chars.next() {
        match c {
            '{' | '[' => {
                out.push(c);
                let close = if c == '{' { '}' } else { ']' };
                if chars.next_if_eq(&close).is_some() {
                    out.push(close);
                } else {
                    depth += 1;
                    newline(&mut out, depth);
                }
            }
            '}' | ']' => {
                depth = depth.saturating_sub(1);
                newline(&mut out, depth);
                out.push(c);
            }
            ',' => {
                out.push(c);
                newline(&mut out, depth);
            }
            ':' if pretty => out.push_str(": "),
            _ => out.push(c),
        }
    }

    if pretty && text.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

/// Descarta los espacios en blanco que no forman parte de una cadena.
trait FilterOutsideStrings: Iterator<Item = char> + Sized {
    fn filter_outside_strings(self) -> impl Iterator<Item = char> {
        let mut in_string = false;
        let mut escaped = false;
        self.filter(move |&c| {
            if in_string {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    in_string = false;
                }
                true
            } else {
                in_string = c == '"';
                !matches!(c, ' ' | '\t' | '\n' | '\r')
            }
        })
    }
}

impl<I: Iterator<Item = char>> FilterOutsideStrings for I {}

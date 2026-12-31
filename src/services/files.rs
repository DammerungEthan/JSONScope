//! Lectura y escritura de documentos en disco.

use std::borrow::Cow;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use anyhow::{Context, Result, anyhow};

const BOM: &str = "\u{feff}";

#[derive(Debug)]
pub struct LoadedFile {
    /// Contenido sin la marca BOM y con saltos de línea `\n`.
    pub text: String,
    pub encoding: Encoding,
}

/// Detalles del archivo original que se restauran al guardar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Encoding {
    pub bom: bool,
    pub crlf: bool,
}

pub fn read(path: &Path) -> Result<LoadedFile> {
    let bytes = fs::read(path).map_err(|err| describe(err, "open", path))?;
    let mut text = String::from_utf8(bytes)
        .map_err(|_| anyhow!("{} is not a UTF-8 text file", path.display()))?;

    let bom = text.starts_with(BOM);
    if bom {
        text.drain(..BOM.len());
    }
    let crlf = text.contains("\r\n");
    if crlf {
        text = text.replace("\r\n", "\n");
    }
    Ok(LoadedFile {
        text,
        encoding: Encoding { bom, crlf },
    })
}

/// Guarda mediante un archivo temporal y un renombrado, de modo que un fallo
/// a mitad de la escritura no destruya el archivo original.
pub fn write(path: &Path, text: &str, encoding: Encoding) -> Result<()> {
    let text = if encoding.crlf {
        Cow::Owned(text.replace('\n', "\r\n"))
    } else {
        Cow::Borrowed(text)
    };

    // Si la ruta es un enlace simbólico, se reemplaza su destino y no el enlace.
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let permissions = fs::metadata(&target).ok().map(|meta| meta.permissions());

    // El renombrado ignoraría el atributo de solo lectura.
    if permissions.as_ref().is_some_and(|p| p.readonly()) {
        return Err(anyhow!("cannot save {}: it is read-only", path.display()));
    }

    let name = target
        .file_name()
        .with_context(|| format!("{} is not a file path", path.display()))?;
    let temporary = target.with_file_name(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|err| describe(err, "save", path))?;

    let result = (|| -> io::Result<()> {
        if encoding.bom {
            file.write_all(BOM.as_bytes())?;
        }
        file.write_all(text.as_bytes())?;
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, &target)
    })();

    result.map_err(|err| {
        // Limpieza de cortesía: el error relevante es el de escritura.
        let _ = fs::remove_file(&temporary);
        describe(err, "save", path)
    })
}

fn describe(err: io::Error, action: &str, path: &Path) -> anyhow::Error {
    let reason = match err.kind() {
        io::ErrorKind::NotFound => "the file or folder does not exist".to_owned(),
        io::ErrorKind::PermissionDenied => "permission denied".to_owned(),
        io::ErrorKind::IsADirectory => "it is a folder".to_owned(),
        _ => err.to_string(),
    };
    anyhow!("cannot {action} {}: {reason}", path.display())
}

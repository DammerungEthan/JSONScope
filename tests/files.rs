use std::fs;
use std::path::PathBuf;

use jsonscope::services::files::{self, Encoding};

/// Carpeta temporal propia de cada prueba, eliminada al terminar.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("jsonscope-{name}-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn saves_and_reads_back_without_leftovers() {
    let dir = TempDir::new("roundtrip");
    let path = dir.0.join("data.json");
    files::write(&path, "[1]", Encoding::default()).unwrap();
    files::write(&path, "{\"é\":2}", Encoding::default()).unwrap();
    assert_eq!(files::read(&path).unwrap().text, "{\"é\":2}");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
}

#[test]
fn preserves_bom() {
    let dir = TempDir::new("bom");
    let path = dir.0.join("data.json");
    fs::write(&path, b"\xef\xbb\xbf{}").unwrap();

    let file = files::read(&path).unwrap();
    assert!(file.encoding.bom);
    assert_eq!(file.text, "{}");

    files::write(&path, &file.text, file.encoding).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xef\xbb\xbf{}");
}

#[test]
fn reads_empty_file() {
    let dir = TempDir::new("empty");
    let path = dir.0.join("empty.json");
    fs::write(&path, "").unwrap();
    assert_eq!(files::read(&path).unwrap().text, "");
}

#[test]
fn reports_read_errors() {
    let dir = TempDir::new("read-errors");
    let missing = files::read(&dir.0.join("missing.json")).unwrap_err();
    assert!(missing.to_string().contains("does not exist"));

    assert!(files::read(&dir.0).is_err());

    let binary = dir.0.join("binary.json");
    fs::write(&binary, [0xff, 0x00]).unwrap();
    let error = files::read(&binary).unwrap_err();
    assert!(error.to_string().contains("UTF-8"));
}

#[test]
fn reports_write_errors() {
    let dir = TempDir::new("write-errors");
    assert!(files::write(&dir.0.join("no/such/file.json"), "{}", Encoding::default()).is_err());
    assert!(files::write(&dir.0, "{}", Encoding::default()).is_err());
}

#[test]
fn refuses_to_overwrite_read_only_file() {
    let dir = TempDir::new("read-only");
    let path = dir.0.join("data.json");
    fs::write(&path, "[1]").unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();

    assert!(files::write(&path, "[2]", Encoding::default()).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "[1]");
}

#[cfg(unix)]
#[test]
fn saving_through_symlink_keeps_link_and_mode() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let dir = TempDir::new("symlink");
    let target = dir.0.join("target.json");
    let link = dir.0.join("link.json");
    fs::write(&target, "[1]").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    symlink(&target, &link).unwrap();

    files::write(&link, "[2]", Encoding::default()).unwrap();

    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::read_to_string(&target).unwrap(), "[2]");
    assert_eq!(
        fs::metadata(&target).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn preserves_windows_line_endings() {
    let dir = TempDir::new("crlf");
    let path = dir.0.join("data.json");
    fs::write(&path, "[\r\n1\r\n]\r\n").unwrap();

    let file = files::read(&path).unwrap();
    assert_eq!(file.text, "[\n1\n]\n");

    files::write(&path, &file.text, file.encoding).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"[\r\n1\r\n]\r\n");
}

use std::fs;
use std::path::PathBuf;

use jsonscope::app::{Choice, JsonScopeApp, Pending, Session};

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("jsonscope-s-{name}-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn edit(session: &mut Session, text: &str) {
    let open = session.open.as_mut().unwrap();
    open.document.set_text(text.to_owned());
    open.tree.invalidate();
}

fn text(session: &Session) -> &str {
    session.open.as_ref().unwrap().document.text()
}

#[test]
fn asks_before_discarding_changes() {
    let dir = TempDir::new("confirm");
    let first = dir.file("first.json", "[1]");
    let second = dir.file("second.json", "[2]");
    let mut session = Session::default();
    session.request_load(first.clone());
    assert!(session.may_close());

    edit(&mut session, "[10]");
    session.request_load(second.clone());
    assert_eq!(session.pending, Some(Pending::Load(second.clone())));
    session.resolve(Choice::Cancel);
    assert_eq!(text(&session), "[10]");
    assert!(!session.may_close());

    session.resolve(Choice::Save);
    assert!(session.closing);
    assert_eq!(fs::read_to_string(&first).unwrap(), "[10]");

    let mut session = Session::default();
    session.request_load(first.clone());
    edit(&mut session, "[11]");
    session.request_load(second);
    session.resolve(Choice::Discard);
    assert_eq!(text(&session), "[2]");
    assert_eq!(fs::read_to_string(&first).unwrap(), "[10]");
}

#[test]
fn failed_save_keeps_document_and_path() {
    let dir = TempDir::new("failed");
    let path = dir.file("data.json", "[1]");
    let mut session = Session::default();
    session.request_load(path.clone());
    edit(&mut session, "[2]");

    assert!(!session.save_as(dir.0.join("missing/data.json")));
    assert!(session.notice.as_ref().unwrap().is_error);
    assert!(session.is_modified());
    assert_eq!(session.open.as_ref().unwrap().path, path);
}

#[test]
fn failed_load_keeps_previous_document() {
    let dir = TempDir::new("load");
    let mut session = Session::default();
    session.request_load(dir.file("data.json", "[1]"));
    session.request_load(dir.0.join("missing.json"));
    assert_eq!(text(&session), "[1]");
    assert!(session.notice.as_ref().unwrap().is_error);
}

#[test]
fn save_as_adopts_the_new_path_and_undoing_to_it_is_not_a_change() {
    let dir = TempDir::new("save-as");
    let mut session = Session::default();
    session.request_load(dir.file("data.json", "[1]"));
    edit(&mut session, "[2]");
    assert!(session.title().starts_with("• data.json"));

    assert!(session.save_as(dir.0.join("copy.json")));
    assert_eq!(session.title(), "copy.json — JSONScope");
    edit(&mut session, "[3]");
    edit(&mut session, "[2]");
    assert!(!session.is_modified());
}

#[test]
fn renders_in_every_state() {
    let dir = TempDir::new("render");
    let ctx = egui::Context::default();
    let mut app = JsonScopeApp::default();
    let render = |app: &mut JsonScopeApp| {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.render(ui));
        output.textures_delta.clear();
    };
    render(&mut app);

    app.session_mut()
        .request_load(dir.file("data.json", "{\"a\":[1]}"));
    render(&mut app);
    app.session_mut().format(&ctx);
    render(&mut app);
    assert_eq!(text(app.session_mut()), "{\n  \"a\": [\n    1\n  ]\n}");

    edit(app.session_mut(), "{\"é\": ");
    app.session_mut().validate();
    render(&mut app);
    assert!(!app.session_mut().may_close());
    render(&mut app);
}

#[test]
fn both_themes_have_square_corners() {
    let ctx = egui::Context::default();
    jsonscope::ui::theme::apply_default(&ctx);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let visuals = ctx.style_of(theme).visuals.clone();
        let zero = egui::CornerRadius::ZERO;
        assert_eq!(visuals.widgets.inactive.corner_radius, zero);
        assert_eq!(visuals.widgets.hovered.corner_radius, zero);
        assert_eq!(visuals.window_corner_radius, zero);
        assert_eq!(visuals.menu_corner_radius, zero);
    }
}

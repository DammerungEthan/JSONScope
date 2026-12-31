use jsonscope::core::parse;
use jsonscope::viewer::{Segment, TreeState, lookup, path_string, show};

fn key(name: &str) -> Segment {
    Segment::Key(name.to_owned())
}

#[test]
fn builds_paths() {
    assert_eq!(path_string(&[]), "$");
    let path = [
        key("items"),
        Segment::Index(0),
        key("first name"),
        key("a\"b"),
        key("1x"),
        key(""),
    ];
    assert_eq!(
        path_string(&path),
        r#"$.items[0]["first name"]["a\"b"]["1x"][""]"#
    );
}

#[test]
fn looks_up_nested_values() {
    let root = parse(r#"{"a":[{"b":true}]}"#).unwrap();
    let path = [key("a"), Segment::Index(0), key("b")];
    assert_eq!(lookup(&root, &path).unwrap(), true);
    assert!(lookup(&root, &[Segment::Index(0)]).is_none());
}

#[test]
fn expands_and_collapses_keeping_document_order() {
    let root = parse(r#"{"z":[1,2],"a":{"b":null}}"#).unwrap();
    let mut state = TreeState::default();
    let paths = |state: &mut TreeState| -> Vec<String> {
        state.rows(&root).iter().map(|p| path_string(p)).collect()
    };
    assert_eq!(paths(&mut state), ["$", "$.z", "$.a"]);

    state.toggle(&[key("z")]);
    assert_eq!(paths(&mut state), ["$", "$.z", "$.z[0]", "$.z[1]", "$.a"]);

    state.toggle(&[]);
    assert_eq!(paths(&mut state), ["$"]);
}

#[test]
fn drops_selection_that_no_longer_exists() {
    let mut state = TreeState::default();
    state.select(vec![key("a")]);
    state.rows(&parse(r#"{"a":1}"#).unwrap());
    assert!(state.selected().is_some());

    state.invalidate();
    state.rows(&parse("{}").unwrap());
    assert!(state.selected().is_none());
}

#[test]
fn renders_every_type_without_panicking() {
    let root = parse(r#"{"s":"é\n","n":1,"b":true,"z":null,"o":{},"a":[1]}"#).unwrap();
    let mut state = TreeState::default();
    state.toggle(&[key("a")]);
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        show(ui, &root, &mut state);
    });
    assert!(!output.shapes.is_empty());
    // No hay GPU que consuma las texturas.
    output.textures_delta.clear();
}

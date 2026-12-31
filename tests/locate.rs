use jsonscope::core::{Segment, locate};

fn key(name: &str) -> Segment {
    Segment::Key(name.to_owned())
}

fn found<'a>(text: &'a str, path: &[Segment]) -> Option<&'a str> {
    locate(text, path).map(|range| &text[range])
}

#[test]
fn locates_members_and_items() {
    let text = "  {\"a\": {\"x}\": \"],\\\"\"}, \"b\" : [1, [2, 3] , {\"é\":null}]}\n";
    assert_eq!(found(text, &[]), Some(text.trim()));
    assert_eq!(
        found(text, &[key("a"), key("x}")]),
        Some("\"x}\": \"],\\\"\"")
    );
    let item = [key("b"), Segment::Index(1), Segment::Index(1)];
    assert_eq!(found(text, &item), Some("3"));
    let nested = [key("b"), Segment::Index(2), key("é")];
    assert_eq!(found(text, &nested), Some("\"é\":null"));
}

#[test]
fn matches_escaped_keys_and_the_last_duplicate() {
    let text = r#"{"\u0061":1,"a":2}"#;
    assert_eq!(found(text, &[key("a")]), Some(r#""a":2"#));
}

#[test]
fn returns_nothing_for_missing_paths() {
    assert_eq!(found("[1]", &[Segment::Index(1)]), None);
    assert_eq!(found("[1]", &[key("a")]), None);
    assert_eq!(found("{}", &[key("a")]), None);
}

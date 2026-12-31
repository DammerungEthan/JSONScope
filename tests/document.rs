use jsonscope::core::{Document, minify, parse, pretty};
use serde_json::Value;

#[test]
fn parses_nested_objects_and_arrays() {
    let value = parse(r#"{"a":[1,{"b":null},[true,"x"]]}"#).unwrap();
    assert_eq!(value["a"][1]["b"], Value::Null);
    assert_eq!(value["a"][2][1], "x");
}

#[test]
fn rejects_empty_text() {
    for text in ["", "  \n\t"] {
        assert_eq!(parse(text).unwrap_err().message, "the document is empty");
    }
}

#[test]
fn reports_position_of_invalid_json() {
    let error = parse("{\n  \"a\": 1,\n}").unwrap_err();
    assert_eq!((error.line, error.column), (3, 1));
    assert!(!error.message.contains("at line"));
}

#[test]
fn rejects_unexpected_characters() {
    for text in ["{a:1}", "[1] x", "NaN", "// c\n{}", "'a'"] {
        assert!(parse(text).is_err(), "{text}");
    }
}

#[test]
fn rejects_excessive_nesting_without_crashing() {
    let text = "[".repeat(100_000);
    assert!(parse(&text).is_err());
}

#[test]
fn formats_with_two_spaces_and_keeps_empty_containers() {
    let text = r#"{"b":[1,2],"a":{},"c":[ ]}"#;
    let expected = "{\n  \"b\": [\n    1,\n    2\n  ],\n  \"a\": {},\n  \"c\": []\n}";
    assert_eq!(pretty(text).unwrap(), expected);
}

#[test]
fn minifies_without_touching_strings() {
    let text = "{ \"a b\" : \" {[,: ]} \\\" \\\\\" ,\n \"c\" : [ ] }\n";
    assert_eq!(
        minify(text).unwrap(),
        "{\"a b\":\" {[,: ]} \\\" \\\\\",\"c\":[]}"
    );
}

#[test]
fn rewriting_preserves_duplicates_numbers_and_escapes() {
    let text = r#"{"k":1.50,"k":1E+400,"n":12345678901234567890123,"s":"\u00e9"}"#;
    assert_eq!(minify(&pretty(text).unwrap()).unwrap(), text);
}

#[test]
fn formatting_invalid_json_leaves_document_untouched() {
    let mut document = Document::new("{".to_owned());
    assert!(document.format().is_err());
    assert_eq!(document.text(), "{");
    assert!(!document.is_modified());
}

#[test]
fn invalid_edit_keeps_last_valid_tree() {
    let mut document = Document::new(r#"{"a":1}"#.to_owned());
    document.set_text(r#"{"a":"#.to_owned());
    assert!(document.error().is_some());
    assert_eq!(document.value().unwrap()["a"], 1);
    assert!(document.is_modified());

    document.set_text("[2]".to_owned());
    assert!(document.error().is_none());
    assert_eq!(document.value().unwrap()[0], 2);
}

#[test]
fn tracks_modification() {
    let mut document = Document::new("[1]".to_owned());
    document.set_text("[1]".to_owned());
    assert!(!document.is_modified());
    document.format().unwrap();
    assert!(document.is_modified());
    document.mark_saved();
    assert!(!document.is_modified());
}

#[test]
fn error_at_a_line_break_points_to_the_end_of_that_line() {
    let error = parse("{\n  \"a\": tru\n}\n").unwrap_err();
    assert_eq!((error.line, error.column), (2, 11));
}

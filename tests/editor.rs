use egui::{Event, Key, Modifiers, RawInput};
use jsonscope::core::Document;
use jsonscope::editor::{Editor, HIGHLIGHT_LIMIT, Highlighter};

/// Ejecuta un fotograma del editor con los eventos dados.
fn frame(
    ctx: &egui::Context,
    editor: &mut Editor,
    document: &mut Document,
    time: f64,
    events: Vec<Event>,
) -> bool {
    let input = RawInput {
        time: Some(time),
        events,
        ..Default::default()
    };
    let mut changed = false;
    let mut output = ctx.run_ui(input, |ui| changed |= editor.show(ui, document));
    // No hay GPU que consuma las texturas.
    output.textures_delta.clear();
    changed
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn typing_updates_document_and_can_be_undone_and_redone() {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(1);
    let mut document = Document::new("[1]".to_owned());
    ctx.memory_mut(|memory| memory.request_focus(editor.id()));
    let mut step =
        |document: &mut Document, time, events| frame(&ctx, &mut editor, document, time, events);

    step(&mut document, 0.0, vec![]);
    step(&mut document, 2.0, vec![]);
    assert!(step(&mut document, 2.1, vec![Event::Text("x".to_owned())]));
    let typed = document.text().to_owned();
    assert!(typed.contains('x'));
    assert!(document.error().is_some());
    assert!(document.is_modified());

    step(&mut document, 4.0, vec![]);
    step(&mut document, 4.1, vec![key(Key::Z, Modifiers::COMMAND)]);
    assert_eq!(document.text(), "[1]");
    assert!(document.error().is_none());

    step(&mut document, 4.2, vec![key(Key::Y, Modifiers::COMMAND)]);
    assert_eq!(document.text(), typed);
}

#[test]
fn showing_the_editor_does_not_modify_the_document() {
    let ctx = egui::Context::default();
    let mut document = Document::new("{\n  \"a\": 1\n}\n".to_owned());
    assert!(!frame(
        &ctx,
        &mut Editor::new(1),
        &mut document,
        0.0,
        vec![]
    ));
    assert!(!document.is_modified());
}

#[test]
fn highlighting_covers_the_whole_text() {
    let small = "{\"é\": [true, null, 1.5]}\n\nnot json \"".to_owned();
    let large = format!("[{}1]", "1,".repeat(HIGHLIGHT_LIMIT));
    for text in ["", &small, &large] {
        let job =
            Highlighter::default().highlight(text, Default::default(), true, egui::Color32::WHITE);
        assert_eq!(job.text, text);
        let covered: usize = job
            .sections
            .iter()
            .map(|s| s.byte_range.end.0 - s.byte_range.start.0)
            .sum();
        assert_eq!(covered, text.len());
    }
}

#[test]
fn external_changes_can_be_undone() {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(1);
    let mut document = Document::new("[1]".to_owned());
    ctx.memory_mut(|memory| memory.request_focus(editor.id()));
    frame(&ctx, &mut editor, &mut document, 0.0, vec![]);

    editor.checkpoint(&ctx, document.text());
    document.format().unwrap();
    frame(&ctx, &mut editor, &mut document, 0.1, vec![]);
    let undo = vec![key(Key::Z, Modifiers::COMMAND)];
    frame(&ctx, &mut editor, &mut document, 0.2, undo);
    assert_eq!(document.text(), "[1]");
}

#[test]
fn reveal_moves_the_cursor() {
    let ctx = egui::Context::default();
    let mut editor = Editor::new(1);
    let text = "{\n  \"é\": 1\n}";
    let mut document = Document::new(text.to_owned());
    frame(&ctx, &mut editor, &mut document, 0.0, vec![]);

    editor.reveal(text, text.find('1').unwrap()..text.len() - 2);
    frame(&ctx, &mut editor, &mut document, 0.1, vec![]);
    assert_eq!(editor.cursor(), Some((2, 8)));
}

#[test]
fn invalid_text_stays_readable() {
    let cases = [
        (true, egui::Color32::from_rgb(43, 48, 59)),
        (false, egui::Color32::WHITE),
    ];
    for (dark, background) in cases {
        let job = Highlighter::default().highlight(
            "{\"a\": tru}",
            Default::default(),
            dark,
            egui::Color32::GRAY,
        );
        for section in &job.sections {
            assert_ne!(section.format.color, background);
        }
    }
}

#[test]
fn cached_highlighting_matches_a_fresh_one() {
    let versions = [
        "{\n  \"a\": 1,\n  \"b\": [true]\n}\n",
        "{\n  \"new\": null,\n  \"a\": 1,\n  \"b\": [true]\n}\n",
        "[\n  \"a\": 1,\n  \"b\": [true]\n}\n",
        "{\n  \"b\": [true]\n}",
        "",
        "{\"a\": tru}",
    ];
    let mut cached = Highlighter::default();
    for (index, text) in versions.iter().enumerate() {
        let dark = index % 4 != 3;
        let run = |highlighter: &mut Highlighter| {
            highlighter.highlight(text, Default::default(), dark, egui::Color32::GRAY)
        };
        assert_eq!(run(&mut cached), run(&mut Highlighter::default()), "{text}");
    }
}

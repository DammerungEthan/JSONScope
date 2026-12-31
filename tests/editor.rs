use egui::{Event, Key, Modifiers, RawInput};
use jsonscope::core::Document;
use jsonscope::editor::{Editor, HIGHLIGHT_LIMIT, highlight};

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
        let job = highlight(text, Default::default(), true, egui::Color32::WHITE);
        assert_eq!(job.text, text);
        let covered: usize = job
            .sections
            .iter()
            .map(|s| s.byte_range.end.0 - s.byte_range.start.0)
            .sum();
        assert_eq!(covered, text.len());
    }
}

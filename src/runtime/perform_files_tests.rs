//! The open of a large document on a real file, through the commands of the runtime.
use super::super::Driver;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// The screen of `a`, 100 by 30, as one string.
fn screen(a: &Driver) -> String {
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    term.draw(|f| drop(crate::core::app::fit::draw(a, f, crate::runtime::clock::now(), &a.decor().lock().unwrap()))).unwrap();
    term.backend().buffer().content().iter().map(ratatui::buffer::Cell::symbol).collect()
}

fn key(a: &mut Driver, code: KeyCode) {
    a.send(crate::core::app::Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)));
}

// A6b draft (stage 3a): a file longer than the budget of its windows (lowered to 1 MiB) opens
// from them: no note holds its text, the scan and the reads of the runtime fill the view, End
// shows its last line and Home its first, and write mode is refused.
#[test]
fn a_large_file_opens_from_its_windows() {
    let root = crate::test_folder::temp("zendo-large-open");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    let path = root.join("big.log");
    let text: String = (0..300_000).map(|n| format!("log line {n:06}\n")).collect();
    std::fs::write(&path, &text).unwrap();
    let config = crate::core::app::Config { root: root.clone(), notes_dir: root.join("docs/notes"), agent: "true".into(), agent_env: Default::default(), offline: true, notes_repo: None, notes_off: None, user_config: root.join("zendo-config.toml"), programs: Default::default() };
    let mut a = Driver::new(config).unwrap();
    a.context.large = 1 << 20;
    a.send(crate::core::app::Msg::Resize { width: 100, height: 30 });
    a.open_file(path.clone());
    a.arrange(|app| app.focus = crate::core::app::Focus::Note);
    assert!(crate::core::app::info::note(&a).is_none() && a.docs.files().body_of(&path).is_none(), "no note holds the text");
    assert!(screen(&a).contains("log line 000000"), "the head shows");
    key(&mut a, KeyCode::End);
    let end = screen(&a);
    assert!(end.contains("log line 299999") && !end.contains("loading"), "the tail shows");
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().mode(), crate::core::app::Mode::Read, "write mode is refused");
    let flash = a.status.flash().as_ref().map(|(text, _)| text.clone()).unwrap_or_default();
    assert!(flash.contains("larger than 1 MB") && flash.contains("does not edit it yet"), "the line says why: {flash}");
    assert!(std::fs::read_to_string(&path).unwrap() == text, "the file stays as it is");
}

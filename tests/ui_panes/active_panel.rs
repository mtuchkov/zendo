//! The active panel and its mode (docs/zendo/internals/active-panel-and-overlays.md).

use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use zendo::core::app::{Focus, Mode};

const A: &str = "docs/notes/2026-11-30-a.md";

// ACTIVE-1, ACTIVE-2: the mode is a part of the editor: the file tree gets the keys while it is
// the active panel, and the editor is in write mode with its text when it is active again. The
// float is an editor in write mode of its own.
#[tokio::test]
async fn the_mode_belongs_to_its_panel() {
    let root = repo(
        "active-panel-mode",
        &[
            (A, "# A\n\nfirst line\n"),
            ("docs/notes/2026-11-30-b.md", "# B\n"),
        ],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, false));
    typ(&mut a, "new ");
    let text = a.docs.writer().editor().text();
    a.on_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::ALT));
    a.focus_on(Focus::Tree);
    draw(&mut a, 160, 30);
    let row = a.docs.tree_view().sel;
    key(&mut a, KeyCode::Down);
    assert_ne!(a.docs.tree_view().sel, row, "the tree handled the key");
    assert_eq!(
        (a.docs.writer().mode(), a.docs.writer().editor().text()),
        (Mode::Write, text.clone()),
        "the editor did not"
    );
    a.focus_on(Focus::Note);
    assert_eq!(
        (
            a.focus,
            a.docs.writer().mode(),
            a.docs.writer().editor().text()
        ),
        (Focus::Note, Mode::Write, text)
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(a.docs.writer().mode(), Mode::Read, "done: the editor reads");
    a.on_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT));
    assert_eq!(
        a.docs.writer().mode(),
        Mode::Write,
        "the float is an editor in write mode"
    );
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        (a.docs.writer().float().is_none(), a.docs.writer().mode()),
        (true, Mode::Read),
        "the note pane still reads"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// What a key with no action must not change.
fn state(a: &zendo::runtime::Driver) -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        a.focus,
        a.docs.writer().mode(),
        a.docs.writer().editor().text(),
        a.docs.writer().view().cursor(),
        a.docs.tree_view().sel,
        a.docs.library_view().current
    )
}

// KEYMAP-2: a key goes to the active panel, for its mode, else to the global keymap: `y` confirms
// the delete question of the tree, and types a letter in the editor in write mode; a key with no
// action changes no model and gives no command.
#[tokio::test]
async fn a_key_goes_to_the_active_panel_or_to_the_global_keymap() {
    let b = "docs/notes/2026-11-30-b.md";
    let root = repo(
        "active-panel-keys",
        &[(A, "# A\n\nfirst line\n"), (b, "# B\n")],
    );
    let mut a = app(&root);
    a.files(zendo::core::library::Msg::FileAct {
        rel: Some(b.into()),
        what: 'd',
        works: false,
        at: String::new(),
    });
    key(&mut a, KeyCode::Char('y'));
    assert!(!root.join(b).exists(), "the tree confirmed the delete");
    a.open_file(root.join(A));
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, false));
    key(&mut a, KeyCode::Char('y'));
    assert!(
        a.docs.writer().editor().text().contains('y'),
        "the editor added the letter"
    );
    key(&mut a, KeyCode::Esc);
    let before = state(&a);
    let cmds = a.commands_of(
        zendo::core::app::Msg::Key(KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE)),
        zendo::runtime::clock::now(),
    );
    assert!(cmds.is_empty(), "no command: {cmds:?}");
    assert_eq!(state(&a), before, "no change of the model");
    let _ = std::fs::remove_dir_all(&root);
}

// OVERLAY-2, FLOAT-10: a paste goes to the active panel only: the help over the find panel takes
// no text, and the note under both gets none.
#[tokio::test]
async fn a_paste_goes_only_to_the_active_panel() {
    let root = repo("active-panel-paste", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, false));
    a.open_find();
    a.step(|app, _| zendo::core::app::input::open_help(app, zendo::keys::Pane::Global));
    a.on_paste("PASTED".to_string());
    assert!(
        !a.docs.writer().editor().text().contains("PASTED")
            && a.docs.find_view().query.text().is_empty(),
        "nothing took the paste"
    );
    key(&mut a, KeyCode::Esc);
    a.on_paste("QUERY".to_string());
    assert_eq!(
        a.docs.find_view().query.text(),
        "QUERY",
        "the find panel took it"
    );
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

/// Each panel and overlay of the test, as a name and a way to make it the active panel.
type Place = (
    &'static str,
    fn(&mut zendo::runtime::Driver, &std::path::Path),
);

/// The panels and their modes, and the overlays, one after the other as the active panel.
fn places() -> Vec<Place> {
    vec![
        ("read mode", |a, root| a.open_file(root.join(A))),
        ("write mode", |a, root| {
            a.open_file(root.join(A));
            a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, false));
        }),
        ("the chat input", |a, _| {
            a.step(zendo::core::app::chat::toggle_chat);
            a.focus_on(Focus::Claude);
        }),
        ("the file tree", |a, _| {
            if !a.state.tree {
                a.toggle_tree();
            }
            a.focus_on(Focus::Tree);
        }),
        ("the tips", |a, _| {
            a.tips_msg(zendo::core::tips::Msg::Loaded(true));
            a.tips_msg(zendo::core::tips::Msg::MusicWaits(false));
        }),
        ("the music question", |a, _| {
            a.music_msg(zendo::core::music::Msg::Start(
                zendo::core::music::Output::Test,
            ))
        }),
        ("the help", |a, _| {
            a.step(|app, _| zendo::core::app::input::open_help(app, zendo::keys::Pane::Read))
        }),
        ("the find panel", |a, _| a.open_find()),
        ("a file question", |a, _| {
            a.files(zendo::core::library::Msg::FileAct {
                rel: Some(A.into()),
                what: 'r',
                works: false,
                at: String::new(),
            })
        }),
        ("the theme picker", |a, root| {
            a.open_file(root.join(A));
            a.step(|app, cmds| {
                zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
            });
        }),
    ]
}

// KEYMAP-3: a global action whose key has `ctrl` or `alt` works in each panel, mode and overlay:
// `alt-=` makes the text column wider and `alt-b` shows the file tree, also where the panel takes
// text or an overlay waits for an answer.
#[tokio::test]
async fn a_global_action_works_everywhere() {
    let root = repo("active-panel-global", &[(A, "# A\n\nfirst line\n")]);
    for (name, enter) in places() {
        let mut a = app(&root);
        enter(&mut a, &root);
        if a.state.tree {
            a.toggle_tree();
        }
        let width = zendo::core::app::info::column_width(&a);
        a.on_key(KeyEvent::new(KeyCode::Char('='), KeyModifiers::ALT));
        assert_eq!(
            zendo::core::app::info::column_width(&a),
            width + 4,
            "alt-= in {name}"
        );
        a.on_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::ALT));
        assert!(a.state.tree, "alt-b in {name}");
        a.on_key(KeyEvent::new(KeyCode::Char('-'), KeyModifiers::ALT));
        a.stop_all();
    }
    let _ = std::fs::remove_dir_all(&root);
}

fn press(a: &mut zendo::runtime::Driver, code: KeyCode, mods: KeyModifiers) {
    a.on_key(KeyEvent::new(code, mods));
}

// TEXT-1: a key with a modifier and no action of its own does what its plain key does, in write
// mode and in the chat input, as before the keys were actions: the kitty keyboard protocol sends
// `shift-backspace` while shift is held for a capital.
#[tokio::test]
async fn a_key_with_a_modifier_and_no_action_does_what_the_plain_key_does() {
    let root = repo("active-panel-modified", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.step(|app, cmds| zendo::core::app::files::start_write(app, cmds, false));
    typ(&mut a, "Xy");
    press(&mut a, KeyCode::Backspace, KeyModifiers::SHIFT);
    assert!(
        a.docs.writer().editor().text().contains('X')
            && !a.docs.writer().editor().text().contains("Xy"),
        "shift-backspace deletes"
    );
    let rows = a.docs.writer().editor().text().lines().count();
    press(&mut a, KeyCode::Enter, KeyModifiers::SHIFT);
    assert_eq!(
        a.docs.writer().editor().text().lines().count(),
        rows + 1,
        "shift-enter breaks the line"
    );
    let row = a.docs.writer().editor().row;
    press(&mut a, KeyCode::Up, KeyModifiers::CONTROL);
    assert_eq!(a.docs.writer().editor().row, row - 1, "ctrl-up moves up");
    key(&mut a, KeyCode::Esc);
    a.step(zendo::core::app::chat::toggle_chat);
    a.focus_on(Focus::Claude);
    typ(&mut a, "ab");
    press(&mut a, KeyCode::Backspace, KeyModifiers::SHIFT);
    assert_eq!(
        zendo::core::app::info::composer(&a).input().text(),
        "a",
        "shift-backspace in the chat input"
    );
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// PANES-47, KEYMAP-3: any key closes the help, also the key of the help itself.
#[tokio::test]
async fn the_key_of_the_help_closes_the_help() {
    let root = repo("active-panel-help-key", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    press(&mut a, KeyCode::Char('?'), KeyModifiers::ALT);
    assert!(a.overlays.has(zendo::core::app::overlays::Overlay::Help));
    press(&mut a, KeyCode::Char('?'), KeyModifiers::ALT);
    assert!(
        !a.overlays.has(zendo::core::app::overlays::Overlay::Help),
        "the second alt-? closes it"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// KEYMAP-3, FLOAT-10: in the float, a global key that opens no pane and moves no focus works:
// `alt-m` turns the music on or off.
#[tokio::test]
async fn the_music_key_works_in_the_float() {
    let root = repo("active-panel-float-music", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    press(&mut a, KeyCode::Char('n'), KeyModifiers::ALT);
    assert!(a.docs.writer().float().is_some());
    let on = a.music.on;
    press(&mut a, KeyCode::Char('m'), KeyModifiers::ALT);
    let said = a
        .status
        .view()
        .said
        .is_some_and(|text| text.contains("music"));
    assert!(a.music.on != on || said, "alt-m in the float");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// HISTORY-5, TEXT-1: `ctrl-up` with no action of its own moves the cursor of the chat input as
// `up` does, but does not take the message before from the history: only `up` does that.
#[tokio::test]
async fn a_modified_arrow_moves_in_the_chat_input_without_the_history() {
    let root = repo("active-panel-chat-history", &[(A, "# A\n\nfirst line\n")]);
    common::saved(&root, |s| {
        s.history
            .push(s.session, "old message", Vec::new(), chrono::Local::now())
    });
    let mut a = app(&root);
    a.step(zendo::core::app::chat::toggle_chat);
    a.focus_on(Focus::Claude);
    typ(&mut a, "draft");
    press(&mut a, KeyCode::Up, KeyModifiers::CONTROL);
    assert_eq!(
        zendo::core::app::info::composer(&a).input().text(),
        "draft",
        "ctrl-up keeps the draft"
    );
    press(&mut a, KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(
        zendo::core::app::info::composer(&a).input().text(),
        "old message",
        "up takes the message before"
    );
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// CLAUDE-28, TEXT-1: an arrow with a modifier and no action of its own moves the choice of the
// suggestions of `/`, as the plain arrow does.
#[tokio::test]
async fn a_modified_arrow_moves_the_choice_of_the_suggestions() {
    let root = repo("active-panel-slash-arrow", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.step(zendo::core::app::chat::toggle_chat);
    a.focus_on(Focus::Claude);
    let command = |name: &str| zendo::agent::Command {
        name: name.into(),
        description: String::new(),
        hint: None,
    };
    a.agent_msg(zendo::core::agent::Msg::Commands(vec![
        command("review"),
        command("recap"),
    ]));
    typ(&mut a, "/");
    assert!(
        zendo::core::app::info::composer(&a).slash().open
            && zendo::core::app::info::composer(&a).slash().hits.len() > 1,
        "the suggestions of /"
    );
    press(&mut a, KeyCode::Down, KeyModifiers::CONTROL);
    assert_eq!(
        zendo::core::app::info::composer(&a).slash().sel,
        1,
        "ctrl-down chooses the next one"
    );
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// PANES-15, ATTN-11: a key that brings the chat closes the theme picker, as it closed the theme
// mode: the chat of the new session is on the screen, and the previewed theme stays unsaved.
#[tokio::test]
async fn the_chat_closes_the_theme_picker() {
    let root = repo("active-panel-picker-chat", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
    });
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Next)
    });
    let shown = zendo::core::app::info::theme(&a).name;
    press(&mut a, KeyCode::F(7), KeyModifiers::ALT);
    assert!(!a.picker.open(), "the chat closed the picker");
    assert_eq!(
        zendo::core::app::info::theme(&a).name,
        shown,
        "the preview stays on the screen"
    );
    // From the float the chat opens behind it, and the picker behind the float stays.
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
    });
    press(&mut a, KeyCode::Char('n'), KeyModifiers::ALT);
    a.open_panel();
    assert!(a.picker.open(), "the picker behind the float stays");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// PANES-15: a file that opens over the theme picker closes it; the previewed theme stays.
#[tokio::test]
async fn a_file_closes_the_theme_picker_and_keeps_the_preview() {
    let b = "docs/notes/2026-11-30-b.md";
    let root = repo(
        "active-panel-picker-file",
        &[(A, "# A\n\nfirst line\n"), (b, "# B\n")],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
    });
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Next)
    });
    let shown = zendo::core::app::info::theme(&a).name;
    a.open_file(root.join(b));
    assert_eq!(
        (a.picker.open(), zendo::core::app::info::theme(&a).name),
        (false, shown)
    );
    let _ = std::fs::remove_dir_all(&root);
}

// ACTIVE-2, PANES-15: the note behind the theme picker does not take the keys: a click in it does
// not move its read cursor.
#[tokio::test]
async fn the_note_behind_the_theme_picker_takes_no_click() {
    let root = repo(
        "active-panel-picker-click",
        &[(A, "# A\n\nfirst line\n\nsecond line\n")],
    );
    let mut a = app(&root);
    a.open_file(root.join(A));
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
    });
    draw(&mut a, 140, 30);
    let before = a.docs.writer().view().cursor();
    for kind in [
        ratatui::crossterm::event::MouseEventKind::Down(
            ratatui::crossterm::event::MouseButton::Left,
        ),
        ratatui::crossterm::event::MouseEventKind::Up(ratatui::crossterm::event::MouseButton::Left),
    ] {
        a.on_mouse(ratatui::crossterm::event::MouseEvent {
            kind,
            column: 12,
            row: 6,
            modifiers: KeyModifiers::NONE,
        });
    }
    assert_eq!(
        a.docs.writer().view().cursor(),
        before,
        "the read cursor stays"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// DOC-14: a file that opens closes the theme picker first, so its open asks for the wrap of the
// screen without the picker, and no second wrap follows.
#[tokio::test]
async fn an_open_with_the_theme_picker_asks_for_one_wrap() {
    let root = repo(
        "active-panel-picker-open",
        &[
            (A, "# A\n\nfirst line\n"),
            ("other/b.md", "# B\n\nsecond\n"),
        ],
    );
    let mut a = app(&root);
    a.send(zendo::core::app::Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(root.join(A));
    a.step(|app, cmds| {
        zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open)
    });
    a.alone(|app, cmds| zendo::core::app::files::open_file(app, cmds, root.join("other/b.md")));
    let start = a.now;
    let later = zendo::runtime::clock::at(start.instant + std::time::Duration::from_millis(400));
    let mut asked = a.commands_of(zendo::core::app::Msg::Tick, start);
    asked.extend(a.commands_of(zendo::core::app::Msg::Tick, later));
    assert!(
        !asked.iter().any(|c| matches!(
            c,
            zendo::core::app::Cmd::Docs(zendo::core::docs::Cmd::Library(
                zendo::core::library::Cmd::OpenDocument { .. }
            ))
        )),
        "one wrap: {asked:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

//! The plain answers of the docs group about the editor of one pass, with no root (COMP-4).
use super::Docs;
use crate::core::docs::Msg;
use crate::core::editor::{self, Pass};
use crate::testing::now;
use std::path::PathBuf;

fn edit(d: &mut Docs, msg: editor::Msg) {
    d.update(Msg::Editor(msg), now());
}

// COMP-2, COMP-4, FLOAT-8, PROFILE-16: while a float is open, the group answers for the note pane
// on the screen pass and for the float in front, as the messages of the editor leave them.
#[test]
fn the_group_answers_for_the_editor_of_each_pass() {
    let mut d = Docs::default();
    let hold = editor::Msg::Hold {
        path: "/r/a.md".into(),
        text: "# A\n\ntext".into(),
    };
    edit(&mut d, hold);
    let error = Some("no notes".to_string());
    edit(&mut d, editor::Msg::OpenFloat { error });
    let (screen, front) = (Pass::Screen, Pass::Front);
    assert!(!d.writes_in(screen) && d.writes_in(front));
    assert!(!d.float_in(screen) && d.float_in(front));
    assert_eq!(d.path_in(screen), Some(&PathBuf::from("/r/a.md")));
    assert_eq!(d.path_in(front), None);
    assert_eq!(d.float_error_in(front).as_deref(), Some("no notes"));
    assert_eq!(d.float_opened_in(screen), None);
    assert!(d.float_opened_in(front).is_some() && d.float_rect_in(front).is_some());
    assert_eq!(d.text_in(screen), "# A\n\ntext");
    assert!(d.cursor_line_in(screen).is_some());
    assert_eq!(d.lines_in(screen), ["# A", "", "text"]);
    assert_eq!((d.cursor_in(front), d.selection_in(front)), ((2, 0), None));
    assert_eq!(d.say_line_in(screen), None);
    assert_eq!(d.save_in(screen), (false, None, true));
    assert!(!d.save_in(front).2, "a new note has no file");
    assert!(!d.text_selected_in(front) && !d.read_selects_in(screen));
    assert_eq!((d.read_scroll_in(screen), d.last_edit_in(front)), (0, None));
    assert_ne!(d.text_in(front), d.text_in(screen));
}

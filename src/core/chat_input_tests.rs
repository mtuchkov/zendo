//! The chat input alone (COMP-4).
use super::{ChatAct, Composer, DateFormat, EditMsg, EditOut, Sent};

// COMP-4, TEXT-1, HISTORY-5: the chat input alone: it types, deletes, and on its first row `up`
// takes the message before; the clipboard goes to the parent.
#[test]
fn the_chat_input_runs_alone() {
    let mut c = Composer::default();
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    for ch in "hi".chars() {
        c.edit(EditMsg::Type {
            c: ch,
            today,
            dates: DateFormat::default(),
        });
    }
    c.edit(EditMsg::Act {
        act: ChatAct::Backspace,
        width: 40,
        history: Vec::new(),
    });
    assert_eq!(c.input().text(), "h");
    let before = Sent {
        text: "old".into(),
        at: chrono::Local::now(),
        chips: Vec::new(),
        merged: None,
    };
    c.edit(EditMsg::Act {
        act: ChatAct::Up,
        width: 40,
        history: vec![before],
    });
    assert_eq!(c.input().text(), "old", "the message before");
    assert_eq!(
        c.edit(EditMsg::Act {
            act: ChatAct::Paste,
            width: 40,
            history: Vec::new()
        }),
        [EditOut::Paste]
    );
}

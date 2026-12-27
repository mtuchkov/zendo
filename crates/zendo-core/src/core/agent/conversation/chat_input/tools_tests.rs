use super::{Msg, Tools};

fn doc(id: &str) -> String {
    id.to_string()
}

// TOOLS-2, TOOLS-4, TOOLS-5: the open document is off until the user turns it on; the choice
// stays for the same document and goes for another one.
#[test]
fn the_open_document_is_off_until_it_is_selected() {
    let mut t = Tools::default();
    assert!(!t.doc_selected("a"));
    t.update(Msg::SyncDoc { id: Some(doc("a")) });
    assert!(!t.doc_selected("a"));
    t.update(Msg::ToggleDoc { id: doc("a") });
    assert!(t.doc_selected("a"));
    t.update(Msg::SyncDoc { id: Some(doc("a")) });
    assert!(t.doc_selected("a"), "the same document keeps the choice");
    t.update(Msg::SyncDoc { id: Some(doc("b")) });
    assert!(
        !t.doc_selected("b") && !t.doc_selected("a"),
        "another document starts off"
    );
    t.update(Msg::ToggleDoc { id: doc("b") });
    t.update(Msg::ToggleDoc { id: doc("b") });
    assert!(!t.doc_selected("b"), "a second toggle turns it off");
}

// TOOLS-6 to TOOLS-8: the cursor goes to the first tool, stays among the tools, and goes back to
// the input above the top tool only for `up`.
#[test]
fn the_cursor_moves_among_the_tools() {
    let mut t = Tools::default();
    t.update(Msg::Step {
        by: 1,
        count: 3,
        out: true,
    });
    assert_eq!(t.cursor(), None, "no move while the cursor is in the input");
    t.update(Msg::Enters { count: 3 });
    assert_eq!(t.cursor(), Some(0));
    t.update(Msg::Step {
        by: 5,
        count: 3,
        out: false,
    });
    assert_eq!(t.cursor(), Some(2), "kept among the tools");
    t.update(Msg::Step {
        by: -5,
        count: 3,
        out: false,
    });
    assert_eq!(t.cursor(), Some(0), "left on the first tool stays");
    t.update(Msg::Step {
        by: -1,
        count: 3,
        out: true,
    });
    assert_eq!(t.cursor(), None, "up on the top tool: back to the input");
    t.update(Msg::Enters { count: 3 });
    t.update(Msg::Leave);
    assert_eq!(t.cursor(), None);
}

// TOOLS-2: while no document is open the choice goes, so that the document that opens next starts
// off, also when it is the same one, or another new note.
#[test]
fn no_open_document_ends_the_choice() {
    let mut t = Tools::default();
    t.update(Msg::ToggleDoc { id: doc("a") });
    t.update(Msg::SyncDoc { id: None });
    t.update(Msg::SyncDoc { id: Some(doc("a")) });
    assert!(
        !t.doc_selected("a"),
        "the same document, opened again, starts off"
    );
}

// TOOLS-5: a rename or a move of the selected document keeps its choice under the new name.
#[test]
fn a_moved_document_keeps_its_choice() {
    let mut t = Tools::default();
    t.update(Msg::ToggleDoc { id: doc("a") });
    t.update(Msg::Moved {
        old: doc("b"),
        new: doc("c"),
    });
    assert!(t.doc_selected("a"), "another file moved: no change");
    t.update(Msg::Moved {
        old: doc("a"),
        new: doc("z"),
    });
    assert!(t.doc_selected("z") && !t.doc_selected("a"));
}

// TOOLS-5: the choice of a document follows a rename of its folder, and only of its own folder.
#[test]
fn a_moved_folder_takes_the_choice_with_it() {
    let mut t = Tools::default();
    t.update(Msg::ToggleDoc {
        id: doc("docs/f/x.md"),
    });
    t.update(Msg::Moved {
        old: doc("docs/fo"),
        new: doc("docs/g"),
    });
    assert!(
        t.doc_selected("docs/f/x.md"),
        "a folder with the same start is another folder"
    );
    t.update(Msg::Moved {
        old: doc("docs/f"),
        new: doc("docs/g"),
    });
    assert!(t.doc_selected("docs/g/x.md"));
}

// TOOLS-4, TOOLS-6 to TOOLS-9, TOOLS-11, COMP-3 (step S6): the tools decide their keys, a click
// elsewhere, the way in from the input and the sync with the open document, with the count of the
// tools and the document that the root tells; the root decides nothing.
#[test]
fn the_tools_decide_their_keys_with_the_facts_of_the_root() {
    use crate::keys::ToolsAct;
    let mut t = Tools::default();
    t.update(Msg::Enters { count: 0 });
    assert_eq!(t.cursor(), None, "no tool shows");
    t.update(Msg::Enters { count: 1 });
    assert_eq!(t.cursor(), Some(0));
    let key = |act| Msg::Key {
        act: Some(act),
        count: 1,
        doc: Some(doc("a")),
    };
    t.update(key(ToolsAct::Down));
    t.update(key(ToolsAct::Left));
    assert_eq!(t.cursor(), Some(0), "one tool, and no tool beside it");
    t.update(key(ToolsAct::Toggle));
    assert!(t.doc_selected("a"));
    t.update(key(ToolsAct::Confirm));
    assert!(!t.doc_selected("a"), "the checkbox needs no confirmation");
    let none = Msg::Key {
        act: Some(ToolsAct::Toggle),
        count: 0,
        doc: None,
    };
    t.update(none);
    assert!(!t.doc_selected("a"), "no document shows");
    t.update(key(ToolsAct::Up));
    assert_eq!(
        t.cursor(),
        None,
        "up above the top tool goes back into the input"
    );
    t.update(Msg::Enters { count: 1 });
    t.update(key(ToolsAct::Back));
    assert_eq!(t.cursor(), None);
    t.update(Msg::Enters { count: 1 });
    t.update(Msg::Clicked { on_tool: true });
    assert_eq!(t.cursor(), Some(0), "a click on the tool keeps the cursor");
    t.update(Msg::Clicked { on_tool: false });
    assert_eq!(t.cursor(), None, "a click elsewhere");
    t.update(key(ToolsAct::Toggle));
    t.update(Msg::Enters { count: 1 });
    t.update(Msg::Synced {
        id: Some(doc("a")),
        count: 1,
    });
    assert!(t.doc_selected("a") && t.cursor() == Some(0));
    t.update(Msg::Synced { id: None, count: 0 });
    assert!(
        !t.doc_selected("a") && t.cursor().is_none(),
        "no document: the choice goes, and the cursor leaves the tools that do not show"
    );
}

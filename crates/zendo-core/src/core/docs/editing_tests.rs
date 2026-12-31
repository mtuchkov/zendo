//! The editing group alone (COMP-4): a message of a child goes to it, and what the child tells
//! comes back as an out of the group, as plain data of base; the group decides on the large
//! documents and on a shown tab with the document that its parent gives as open.
use super::{Editing, Msg, Out};
use crate::core::shared::{editor_io, tabs_io, work_io};
use crate::core::times;
use std::path::Path;

// COMP-3, COMP-5: a message of the editor goes to the writer, and what the editor tells comes back
// as an out of the group.
#[test]
fn what_the_editor_tells_comes_back_as_an_out_of_the_group() {
    let mut e = Editing::default();
    let outs = e.update(Msg::editor_write_new(), None, times::now());
    assert!(
        matches!(&outs[..], [Out::Editor(editor_io::Out::WriteNew)]),
        "the editor asks for write mode on a new note: {outs:?}"
    );
}

// WORK-1, COMP-3: the delta pane opens through the group, and the work tells it.
#[test]
fn the_delta_pane_opens_through_the_group() {
    let mut e = Editing::default();
    let outs = e.update(Msg::work_toggle(), None, times::now());
    assert!(
        matches!(&outs[..], [Out::Work(work_io::Out::Open(true))]),
        "the work tells that the pane is open: {outs:?}"
    );
    assert!(e.work_view().open, "the view of the work is open");
}

// TABS-1, TABS-3: a tab that opens tells the change with its agent session.
#[test]
fn a_tab_that_opens_tells_its_session() {
    let mut e = Editing::default();
    let outs = e.update(
        Msg::tab_open(3, "docs/a.md".into(), Default::default()),
        None,
        times::now(),
    );
    assert!(
        matches!(
            &outs[..],
            [Out::Tabs {
                session: 3,
                out: tabs_io::Out::Changed
            }]
        ),
        "the tabs of session 3 changed: {outs:?}"
    );
    assert_eq!(
        e.active_tab(3).map(|doc| doc.path.as_str()),
        Some("docs/a.md"),
        "the tab is active"
    );
}

// TABS-1, TABS-25: with no tab, the document that shows is the first tab, with the place of the
// read view of the open document that the parent gives.
#[test]
fn a_shown_document_with_no_tab_is_the_first_tab() {
    let mut e = Editing::default();
    let open = Path::new("/r/docs/a.md");
    let outs = e.update(
        Msg::tab_shown(2, "docs/a.md".into()),
        Some(open),
        times::now(),
    );
    assert!(
        outs.iter().any(|out| matches!(
            out,
            Out::Tabs {
                session: 2,
                out: tabs_io::Out::Changed
            }
        )),
        "the tabs of session 2 changed: {outs:?}"
    );
    assert_eq!(
        e.active_tab(2).map(|doc| doc.path.as_str()),
        Some("docs/a.md"),
        "the shown document is the active tab"
    );
}

// A6W-31: a change on the disk scans again only the large document that shows; with none, the
// group tells nothing.
#[test]
fn a_change_on_the_disk_with_no_large_document_tells_nothing() {
    let mut e = Editing::default();
    let open = Path::new("/r/docs/a.md");
    let outs = e.update(Msg::large_touched(), Some(open), times::now());
    assert!(outs.is_empty(), "no large document shows: {outs:?}");
    assert!(!e.large_shows(Some(open)), "no large document shows");
}

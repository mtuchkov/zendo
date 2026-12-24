//! The undo history of the documents alone (COMP-4; docs/zendo/panes/text-input/undo-documents.md).
use super::{Kept, Logs, MAX_DOCS, Msg, Out};
use crate::text::loglet::Loglet;
use crate::text::ot::Op;
use zendo_test_support::testing;

fn loglet(a: &str, b: &str) -> Loglet {
    let mut log = Loglet::default();
    log.record(Op::diff(a, b));
    log
}

fn put(rel: &str) -> Msg {
    Msg::Put {
        rel: rel.into(),
        kept: Kept {
            log: loglet("a", "ab"),
            text: "ab".into(),
        },
    }
}

/// The history with the loglet of `rel`.
fn with(rel: &str) -> Logs {
    let mut logs = Logs::default();
    assert_eq!(logs.update(put(rel), testing::clock().1), [Out::Changed]);
    logs
}

// MSG-3, COMP-4 (#302): the history takes the time of the save as a parameter of its update, and
// keeps it as the time of the loglet; its message holds no time.
#[test]
fn the_history_takes_the_time_of_its_update() {
    let mut logs = Logs::default();
    let at = testing::clock().1 - chrono::Duration::days(3);
    assert_eq!(logs.update(put("docs/a.md"), at), [Out::Changed]);
    assert_eq!(logs.get("docs/a.md").map(|doc| doc.at), Some(at));
}

// UNDO-4, COMP-4: a save keeps the loglet of the document and its text, and the history file is
// written again.
#[test]
fn a_save_keeps_the_loglet_and_the_file_is_written() {
    let logs = with("docs/a.md");
    let doc = logs.get("docs/a.md").expect("the loglet");
    assert_eq!((doc.text.as_str(), doc.log.len()), ("ab", 1));
    assert_eq!(logs.view().len(), 1, "the file shows the loglet");
}

// UNDO-4: the history of a deleted document goes, so that a later document with its name gets no
// history of it; a document with no history changes nothing.
#[test]
fn the_history_of_a_deleted_document_goes() {
    let mut logs = with("docs/a.md");
    assert_eq!(
        logs.update(Msg::Remove("docs/b.md".into()), testing::clock().1),
        []
    );
    assert_eq!(
        logs.update(Msg::Remove("docs/a.md".into()), testing::clock().1),
        [Out::Changed]
    );
    assert!(logs.get("docs/a.md").is_none());
}

// UNDO-4: the history of a renamed document follows its new name; a document with no history
// changes nothing.
#[test]
fn the_history_follows_a_new_name() {
    let mut logs = with("docs/a.md");
    let rename = |old: &str, new: &str| Msg::Rename {
        old: old.into(),
        new: new.into(),
    };
    assert_eq!(
        logs.update(rename("docs/b.md", "docs/c.md"), testing::clock().1),
        []
    );
    assert_eq!(
        logs.update(rename("docs/a.md", "docs/d.md"), testing::clock().1),
        [Out::Changed]
    );
    assert!(logs.get("docs/a.md").is_none() && logs.get("docs/d.md").is_some());
}

// UNDO-4: the histories of the saved state replace the history at the start; the file has them
// already, so it is not written.
#[test]
fn the_saved_histories_come_at_the_start() {
    let mut logs = with("docs/a.md");
    let saved = with("docs/b.md").view();
    assert_eq!(
        logs.update(Msg::Loaded(Box::new(saved)), testing::clock().1),
        []
    );
    assert!(logs.get("docs/a.md").is_none() && logs.get("docs/b.md").is_some());
}

// UNDO-4: the history keeps a limited number of documents; the oldest go first.
#[test]
fn the_oldest_documents_go() {
    let mut logs = Logs::default();
    let start = testing::clock().1;
    for i in 0..MAX_DOCS + 3 {
        let at = start + chrono::Duration::seconds(i as i64);
        let msg = Msg::Put {
            rel: format!("docs/{i}.md"),
            kept: Kept {
                log: loglet("", "x"),
                text: "x".into(),
            },
        };
        assert_eq!(logs.update(msg, at), [Out::Changed]);
    }
    assert_eq!(logs.view().len(), MAX_DOCS);
    assert!(
        logs.get("docs/0.md").is_none() && logs.get(&format!("docs/{}.md", MAX_DOCS + 2)).is_some()
    );
}

// UNDO-4: an empty loglet takes the document out of the history, and the file is written again.
#[test]
fn an_empty_loglet_goes() {
    let mut logs = with("docs/a.md");
    let empty = Msg::Put {
        rel: "docs/a.md".into(),
        kept: Kept {
            log: Loglet::default(),
            text: "ab".into(),
        },
    };
    assert_eq!(logs.update(empty, testing::clock().1), [Out::Changed]);
    assert!(logs.get("docs/a.md").is_none());
}

// COMP-4, UNDO-4: the history gives back the loglet and the text of a document that it keeps, and
// says nothing of a document that it does not keep.
#[test]
fn the_history_gives_back_the_loglet_of_a_document() {
    let mut logs = with("docs/a.md");
    let now = testing::clock().1;
    let kept = Kept {
        log: loglet("a", "ab"),
        text: "ab".into(),
    };
    assert_eq!(
        logs.update(Msg::Resume("docs/a.md".into()), now),
        [Out::Resume(kept)]
    );
    assert!(logs.update(Msg::Resume("docs/b.md".into()), now).is_empty());
}

// UNDO-4, NOTE-35, COMP-4: the history tells whether it keeps the loglet of a document, so a new
// note takes no name that has a history.
#[test]
fn the_history_tells_whether_it_keeps_a_document() {
    let logs = with("docs/a.md");
    assert!(logs.has("docs/a.md"), "the document with a loglet");
    assert!(!logs.has("docs/b.md"), "a document with no loglet");
}

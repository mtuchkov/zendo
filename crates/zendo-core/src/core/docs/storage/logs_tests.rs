//! The undo history of the documents alone (COMP-4; docs/zendo/panes/text-input/undo-documents.md).
use super::{Kept, Logs, MAX_DOCS, Msg, Out};
use crate::core::shared::own_text::OwnText;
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

/// True for the one out of a change of the history.
fn changed(outs: Vec<Out>) -> bool {
    matches!(&outs[..], [Out::Changed(_)])
}

/// The history with the loglet of `rel`.
fn with(rel: &str) -> Logs {
    let mut logs = Logs::default();
    assert!(changed(logs.update(put(rel), testing::clock().1)));
    logs
}

// MSG-3, COMP-4 (#302): the history takes the time of the save as a parameter of its update, and
// keeps it as the time of the loglet; its message holds no time.
#[test]
fn the_history_takes_the_time_of_its_update() {
    let mut logs = Logs::default();
    let at = testing::clock().1 - chrono::Duration::days(3);
    assert!(changed(logs.update(put("docs/a.md"), at)));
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
    assert!(
        logs.update(Msg::Remove("docs/b.md".into()), testing::clock().1)
            .is_empty()
    );
    assert!(changed(
        logs.update(Msg::Remove("docs/a.md".into()), testing::clock().1)
    ));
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
    assert!(
        logs.update(rename("docs/b.md", "docs/c.md"), testing::clock().1)
            .is_empty()
    );
    assert!(changed(
        logs.update(rename("docs/a.md", "docs/d.md"), testing::clock().1)
    ));
    assert!(logs.get("docs/a.md").is_none() && logs.get("docs/d.md").is_some());
}

// UNDO-4: the histories of the saved state replace the history at the start; the file has them
// already, so it is not written.
#[test]
fn the_saved_histories_come_at_the_start() {
    let mut logs = with("docs/a.md");
    let saved = with("docs/b.md").view();
    assert!(
        logs.update(Msg::Loaded(Box::new(saved), 0), testing::clock().1)
            .is_empty()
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
        assert!(changed(logs.update(msg, at)));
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
    assert!(changed(logs.update(empty, testing::clock().1)));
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
    assert!(matches!(
        &logs.update(Msg::Resume("docs/a.md".into()), now)[..],
        [Out::Resume(k)] if *k == kept
    ));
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

// UNDO-4, COMP-3: a change of the history tells the history of its file with it, which the parent
// gives the root to write with no read of the history; a resume changes nothing.
#[test]
fn a_change_of_the_history_tells_its_file() {
    let mut logs = with("docs/a.md");
    let outs = logs.update(put("docs/b.md"), testing::clock().1);
    let [Out::Changed(OwnText::Logs(file))] = &outs[..] else {
        panic!("{outs:?}")
    };
    assert!(file.get("docs/a.md").is_some() && file.get("docs/b.md").is_some());
    let resumed = logs.update(Msg::Resume("docs/a.md".into()), testing::clock().1);
    assert!(matches!(&resumed[..], [Out::Resume(_)]), "{resumed:?}");
}

/// An action of the file tree for the list.
fn made(path: &str) -> crate::core::shared::TreeEntry {
    crate::core::shared::TreeEntry {
        undo: crate::core::shared::Undo::MadeFolder { path: path.into() },
        id: None,
        dropped: false,
    }
}

// UNDO-4, FILES-136, COMP-4: each workspace has its own loglets and its own list of the file tree;
// a switch keeps both; each change writes the file again with a new number of the write
// (FILES-146), and the file holds the lists of each workspace.
#[test]
fn each_workspace_keeps_its_own_lists() {
    use crate::core::shared::TreeChange;
    let at = testing::clock().1;
    let mut logs = with("docs/a.md");
    assert!(changed(
        logs.update(Msg::Tree(TreeChange::Did(made("/r/one"))), at)
    ));
    assert!(logs.update(Msg::Workspace(2), at).is_empty());
    assert!(
        logs.get("docs/a.md").is_none(),
        "workspace 2 has no loglet of a.md"
    );
    assert_eq!(logs.newest_tree(), None);
    assert!(changed(
        logs.update(Msg::Tree(TreeChange::Did(made("/r/two"))), at)
    ));
    let file = logs.view();
    assert_eq!(file.generation, 3);
    let (_, ws) = file.into_workspaces(0);
    assert_eq!(ws.keys().copied().collect::<Vec<_>>(), [0, 2]);
    logs.update(Msg::Workspace(0), at);
    assert!(logs.get("docs/a.md").is_some());
    assert_eq!(logs.newest_tree(), Some(&made("/r/one")));
}

// FILES-138, FILES-144, UNDO-20: an action leaves the list; the deletes whose folder the trash
// dropped are marked; a workspace closed for good takes its lists along.
#[test]
fn the_list_follows_the_undo_the_trash_and_the_close() {
    use crate::core::shared::{TreeChange, TreeEntry, Undo};
    let at = testing::clock().1;
    let mut logs = Logs::default();
    let delete = TreeEntry {
        undo: Undo::Deleted {
            path: "/r/a.md".into(),
            trashed: "/r/.zendo/trash/1-1-1/a.md".into(),
        },
        id: None,
        dropped: false,
    };
    logs.update(Msg::Tree(TreeChange::Did(delete.clone())), at);
    logs.update(Msg::Tree(TreeChange::Did(made("/r/new"))), at);
    assert!(changed(
        logs.update(Msg::Tree(TreeChange::Remove(made("/r/new"))), at)
    ));
    let dropped = TreeChange::Dropped(vec!["/r/.zendo/trash/1-1-1".into()]);
    assert!(changed(logs.update(Msg::Tree(dropped), at)));
    assert!(logs.newest_tree().is_some_and(|e| e.dropped));
    assert!(changed(logs.update(Msg::Close(0), at)));
    assert_eq!(logs.newest_tree(), None);
}

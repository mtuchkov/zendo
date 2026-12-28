//! The undo history of the documents alone (COMP-4; docs/zendo/panes/text-input/undo-documents.md).
use super::{Kept, Logs, MAX_DOCS, Msg, Out};
use crate::core::shared::own_text::OwnText;
use crate::core::shared::{TreeChange, TreeEntry, Undo};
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
        ws: 0,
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

// UNDO-4, FILES-127: the delete of a folder takes the histories of the files in it along, at any
// depth, so that a new file with one of their names gets no old history; a file whose name only
// starts with the name of the folder keeps its history. The undo of a delete brings no history
// back, so none is kept for it.
#[test]
fn the_histories_of_a_deleted_folder_go() {
    let mut logs = with("docs/x/a.md");
    let at = testing::clock().1;
    logs.update(put("docs/x/sub/b.md"), at);
    logs.update(put("docs/xy.md"), at);
    assert!(changed(logs.update(Msg::Remove("docs/x".into()), at)));
    assert!(!logs.has("docs/x/a.md") && !logs.has("docs/x/sub/b.md"));
    assert!(logs.has("docs/xy.md"), "a name that only starts so stays");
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
            ws: 0,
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
        ws: 0,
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
fn made(path: &str) -> TreeEntry {
    TreeEntry {
        undo: Undo::MadeFolder { path: path.into() },
        id: None,
        dropped: false,
    }
}

// UNDO-4, FILES-136, COMP-4: each workspace has its own loglets and its own list of the file tree;
// a switch keeps both; each change writes the file again with a new number of the write
// (FILES-146), and the file holds the lists of each workspace.
#[test]
fn each_workspace_keeps_its_own_lists() {
    let at = testing::clock().1;
    let mut logs = with("docs/a.md");
    assert!(changed(logs.update(
        Msg::Tree(TreeChange::Did {
            ws: 0,
            entry: made("/r/one")
        }),
        at
    )));
    assert!(logs.update(Msg::Workspace(2), at).is_empty());
    assert!(
        logs.get("docs/a.md").is_none(),
        "workspace 2 has no loglet of a.md"
    );
    assert_eq!(logs.newest_tree(2), None);
    assert!(changed(logs.update(
        Msg::Tree(TreeChange::Did {
            ws: 2,
            entry: made("/r/two")
        }),
        at
    )));
    let file = logs.view();
    assert_eq!(
        (file.generation, file.base),
        (3, 0),
        "the base is the write read at the start"
    );
    let (_, ws) = file.into_workspaces(0);
    assert_eq!(ws.keys().copied().collect::<Vec<_>>(), [0, 2]);
    logs.update(Msg::Workspace(0), at);
    assert!(logs.get("docs/a.md").is_some());
    assert_eq!(logs.newest_tree(0), Some(&made("/r/one")));
}

// FILES-138, FILES-144, UNDO-20: an action leaves the list; the deletes whose folder the trash
// dropped are marked; a workspace closed for good takes its lists along.
#[test]
fn the_list_follows_the_undo_the_trash_and_the_close() {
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
    logs.update(
        Msg::Tree(TreeChange::Did {
            ws: 0,
            entry: delete.clone(),
        }),
        at,
    );
    logs.update(
        Msg::Tree(TreeChange::Did {
            ws: 0,
            entry: made("/r/new"),
        }),
        at,
    );
    assert!(changed(
        logs.update(Msg::Tree(TreeChange::Remove(made("/r/new"))), at)
    ));
    let dropped = TreeChange::Dropped(vec!["/r/.zendo/trash/1-1-1".into()]);
    assert!(changed(logs.update(Msg::Tree(dropped), at)));
    assert!(logs.newest_tree(0).is_some_and(|e| e.dropped));
    assert!(changed(logs.update(Msg::Close(0), at)));
    assert_eq!(logs.newest_tree(0), None);
}

// UNDO-4, COMP-4: the edits of write mode belong to the workspace where it started: a save after a
// switch to another workspace keeps them in the list of the first, and write mode on the document
// in the other workspace does not get them back.
#[test]
fn a_save_after_a_switch_stays_with_the_workspace_of_the_edits() {
    let at = testing::clock().1;
    let mut logs = Logs::default();
    logs.update(Msg::Workspace(1), at);
    assert!(logs.update(Msg::Resume("docs/a.md".into()), at).is_empty());
    logs.update(Msg::Workspace(2), at);
    let mut save = put("docs/a.md");
    if let Msg::Put { ws, .. } = &mut save {
        *ws = 2;
    }
    assert!(changed(logs.update(save, at)));
    assert!(
        logs.get("docs/a.md").is_none(),
        "not in the list of workspace 2"
    );
    assert!(logs.update(Msg::Resume("docs/a.md".into()), at).is_empty());
    logs.update(Msg::Workspace(1), at);
    assert!(
        logs.get("docs/a.md").is_some(),
        "in the list of workspace 1"
    );
}

// FILES-146, COMP-4: after another run of zendo wrote the file, this run writes it no more: two
// later changes give no write.
#[test]
fn no_write_goes_after_another_run_wrote() {
    let at = testing::clock().1;
    let mut logs = with("docs/a.md");
    assert!(logs.update(Msg::Stop, at).is_empty());
    assert!(logs.update(put("docs/b.md"), at).is_empty());
    assert!(logs.update(put("docs/c.md"), at).is_empty());
}

// FILES-150: the list of the file tree of a workspace keeps the newest 100 actions; the oldest
// goes first.
#[test]
fn the_tree_list_keeps_the_newest_100_actions() {
    let at = testing::clock().1;
    let mut logs = Logs::default();
    for n in 0..=100 {
        let entry = made(&format!("/r/{n}"));
        logs.update(Msg::Tree(TreeChange::Did { ws: 0, entry }), at);
    }
    let (_, ws) = logs.view().into_workspaces(0);
    let tree = &ws[&0].tree;
    assert_eq!(tree.len(), 100);
    assert_eq!(tree.first(), Some(&made("/r/1")), "the oldest went");
}

// NOTE-35, UNDO-4: a loglet in any workspace keeps its name from a new note.
#[test]
fn a_loglet_of_another_workspace_keeps_its_name() {
    let at = testing::clock().1;
    let mut logs = with("docs/a.md");
    logs.update(Msg::Workspace(2), at);
    assert!(logs.has("docs/a.md"));
}

// UNDO-4: the document of write mode follows a rename, goes with a delete, and a new start of
// write mode, as on a new note, forgets it: a save then stays in the workspace of the save.
#[test]
fn the_document_of_write_mode_follows_a_rename_and_a_delete() {
    let at = testing::clock().1;
    let saved_in = |logs: &mut Logs, rel: &str, ws: usize| {
        let mut save = put(rel);
        if let Msg::Put { ws: n, .. } = &mut save {
            *n = ws;
        }
        logs.update(save, at);
    };
    let has_in = |logs: &mut Logs, rel: &str, ws: usize| {
        logs.update(Msg::Workspace(ws), at);
        logs.get(rel).is_some()
    };
    let mut logs = Logs::default();
    logs.update(Msg::WriteStarts(1), at);
    logs.update(Msg::Resume("docs/a.md".into()), at);
    let rename = Msg::Rename {
        old: "docs/a.md".into(),
        new: "docs/b.md".into(),
    };
    logs.update(rename, at);
    saved_in(&mut logs, "docs/b.md", 2);
    assert!(
        has_in(&mut logs, "docs/b.md", 1),
        "the rename keeps its workspace"
    );
    logs.update(Msg::Remove("docs/b.md".into()), at);
    saved_in(&mut logs, "docs/b.md", 2);
    assert!(has_in(&mut logs, "docs/b.md", 2), "a delete forgets it");
    logs.update(Msg::WriteStarts(1), at);
    logs.update(Msg::Resume("docs/c.md".into()), at);
    logs.update(Msg::WriteStarts(3), at);
    saved_in(&mut logs, "docs/c.md", 3);
    assert!(has_in(&mut logs, "docs/c.md", 3), "a new start forgets it");
}

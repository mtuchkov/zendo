//! What the names and the titles tell the root, without a runtime.
use super::{App, ask_head_of, mark_tree, names_said};
use crate::core::app::SafeCmd;
use crate::core::app::new::tests;
use crate::core::app::{Commands, Mode, Own, Task, files_apply, step, tree as app_tree};
use crate::core::shared::agent::NamesOut;
use crate::core::shared::library_io;
use crate::core::shared::work_io;
use crate::core::times;
use crate::core::{app, docs};
use std::mem;
use std::path::PathBuf;

// NAMES-3, COMP-3: a name that comes is kept in the state of the repository.
#[test]
fn a_name_that_comes_is_kept() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    names_said(
        &mut app,
        &mut cmds,
        NamesOut::Named {
            id: "s".into(),
            name: "parser".into(),
        },
    );
    assert_eq!(app.state.names.get("s").map(String::as_str), Some("parser"));
}

// COMP-3, ADR 0008, UNDO-4, WRITE-3: what the docs group tells the root lands: the delta that
// opens takes the focus and asks for the text in git HEAD; the history that is kept is written;
// a write that fails leaves the text marked as not saved.
#[test]
fn the_root_does_what_the_docs_group_tells() {
    use crate::core::app::{Cmd, Focus};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::work_toggle());
    assert_eq!(app.focus, Focus::Delta);
    ask_head_of(&mut app, &mut cmds, "a.md".into());
    let asked = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        asked
            .iter()
            .any(|c| matches!(c, Cmd::Docs(docs::Cmd::Work(work_io::Cmd::Read { .. })))),
        "the text in git HEAD is asked"
    );
    // A history to keep: write mode on `a.md` with one save (UNDO-16). An empty history of a
    // document that the history does not keep is no change (UNDO-4).
    let start = docs::Msg::editor_start_on("x".into(), PathBuf::from("/r/a.md"));
    files_apply::docs_msg(&mut app, &mut cmds, start);
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::editor_flush("y".into(), false),
    );
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::KeepLog { rel: "a.md".into() },
    );
    assert!(
        step::finish(&mut app, mem::take(&mut cmds))
            .iter()
            .any(|c| matches!(
                c,
                Cmd::Write {
                    file: Own::Logs,
                    ..
                }
            )),
        "the history is written"
    );
    let path = PathBuf::from("/r/a.md");
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::editor_start_on("x".into(), path.clone()),
    );
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::editor_mode(Mode::Write));
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::editor_saved(path.clone()));
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::editor_not_written(path));
    assert!(app.docs.edit_dirty(), "the text is not saved");
}

// TICKET-1, TICKET-2 (S81-103): two asks for the marks of the tree run on threads of their own
// and answer in the other order: the older answer does not take the place of the newer marks.
#[test]
fn an_older_answer_of_the_marks_does_not_replace_a_newer_one() {
    use crate::core::app::{Cmd, Msg};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    mark_tree(&mut app, &mut cmds);
    mark_tree(&mut app, &mut cmds);
    let asked = step::finish(&mut app, cmds);
    let tickets: Vec<_> = asked
        .iter()
        .filter_map(|c| {
            if let Cmd::Docs(docs::Cmd::Library(library_io::Cmd::HashFiles { ticket, .. })) = c {
                Some(*ticket)
            } else {
                None
            }
        })
        .collect();
    let [older, newer] = tickets[..] else {
        panic!("two asks: {asked:?}")
    };
    // TICKET-6 (B4A-2): the newer ask cancels the task of the older one.
    assert!(
        asked
            .iter()
            .any(|c| matches!(c, Cmd::Safe(SafeCmd::Cancel(Task::Marks, t)) if *t == older)),
        "{asked:?}"
    );
    let at = times::now();
    step::update(
        &mut app,
        Msg::docs(library_io::News::Marked {
            ticket: newer,
            marks: [PathBuf::from("new.md")].into(),
        }),
        at,
    );
    step::update(
        &mut app,
        Msg::docs(library_io::News::Marked {
            ticket: older,
            marks: [PathBuf::from("old.md")].into(),
        }),
        at,
    );
    assert_eq!(
        app.docs.library_view().marked,
        &[PathBuf::from("new.md")].into(),
        "the marks of the newer ask stay"
    );
}

// WORK-6, WORK-14: the delta asks for the open file at the merge base of the base of its worktree
// first, then, with the base `main`, in the last commit of `main`; a file of a worktree is read in
// its worktree, whose branches are those of the repository, at the base chosen for that worktree.
#[test]
fn the_delta_reads_main_for_the_main_base() {
    use crate::core::app::Cmd;
    use crate::core::shared::tree::base::Rev;
    use crate::core::shared::work_io::Cmd as WorkCmd;
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let work = |app: &mut App, cmds: &mut Commands, msg| files_apply::docs_msg(app, cmds, msg);
    app_tree::tree(
        &mut app,
        &mut cmds,
        docs::Msg::tree_set_base(".worktrees/1".into(), "topic".into()),
    );
    work(&mut app, &mut cmds, docs::Msg::work_toggle());
    let asks = |app: &mut App, cmds: &mut Commands| {
        let mut sources = Vec::new();
        for rel in ["a.md", ".worktrees/1/b.md"] {
            ask_head_of(app, cmds, rel.into());
            let asked = step::finish(app, mem::take(cmds));
            sources.extend(asked.into_iter().filter_map(|c| {
                if let Cmd::Docs(docs::Cmd::Work(WorkCmd::Read { rel, root, rev, .. })) = c {
                    Some((root, rel, rev))
                } else {
                    None
                }
            }));
        }
        sources
    };
    let root = app.cfg.root.clone();
    let at = |rel: &str, rev: Rev| (root.clone(), rel.to_string(), Some(rev));
    assert_eq!(
        asks(&mut app, &mut cmds),
        [
            at("a.md", Rev::MergeBase(None)),
            at(".worktrees/1/b.md", Rev::MergeBase(Some("topic".into())))
        ]
    );
    for _ in 0..3 {
        work(&mut app, &mut cmds, docs::Msg::work_switch_base());
    }
    let main = || Rev::Branch("main".into());
    assert_eq!(
        asks(&mut app, &mut cmds),
        [at("a.md", main()), at(".worktrees/1/b.md", main())]
    );
}

// WORK-8, COMP-6: the text of the changes comes through the docs group: no change flashes that
// there is nothing to ask about, and changes open the chat with them.
#[test]
fn the_changes_of_the_note_reach_the_chat_through_the_docs_group() {
    use crate::core::shared::work_io::News;
    let mut app = tests::app();
    let told = |diff: &str| {
        app::Msg::docs(News::Told {
            label: "vs git HEAD".into(),
            diff: diff.into(),
        })
    };
    let at = app.now;
    step::update(&mut app, told(" \n"), at);
    assert_eq!(
        app.status.view().said.as_deref(),
        Some("no changes to ask about")
    );
    assert!(!app.agent.chat_shown(), "no chat for no change");
    step::update(&mut app, told("-a\n+b\n"), at);
    assert!(app.agent.chat_shown(), "the chat opens with the changes");
}

// COMP-3, WORK-14: the Back key of the read pane closes the delta pane that is open; with the pane
// closed it changes nothing and asks the runtime for nothing.
#[test]
fn back_with_the_delta_closed_changes_nothing() {
    use crate::core::app::{Focus, read};
    use crate::keys::ReadAct;
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let focus = app.focus;
    read::key_read(&mut app, &mut cmds, Some(ReadAct::Back));
    assert!(!app.docs.delta_open());
    assert_eq!(app.focus, focus, "the focus stays");
    assert!(cmds.into_vec().is_empty(), "no command");
    let mut cmds = Commands::default();
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::work_toggle());
    assert_eq!(app.focus, Focus::Delta);
    read::key_read(&mut app, &mut cmds, Some(ReadAct::Back));
    assert!(!app.docs.delta_open(), "the pane that is open closes");
}

// UNDO-4, FAIL-1, COMP-3: the root tells the history how the write of its file ended; while that
// write failed, the same history kept again is written again, and after a write that passed it is
// not.
#[test]
fn a_history_whose_write_failed_is_written_at_the_next_keep() {
    use crate::core::app::{Cmd, Msg};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let start = docs::Msg::editor_start_on("x".into(), PathBuf::from("/r/a.md"));
    files_apply::docs_msg(&mut app, &mut cmds, start);
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::editor_flush("y".into(), false),
    );
    let keep = |app: &mut App| {
        let mut cmds = Commands::default();
        files_apply::docs_msg(app, &mut cmds, docs::Msg::KeepLog { rel: "a.md".into() });
        step::finish(app, cmds).iter().any(|c| {
            matches!(
                c,
                Cmd::Write {
                    file: Own::Logs,
                    ..
                }
            )
        })
    };
    assert!(keep(&mut app), "the first keep writes the history");
    let failed = Msg::Wrote {
        file: Own::Logs,
        failure: Some("no room".into()),
    };
    step::update(&mut app, failed, times::now());
    assert!(
        keep(&mut app),
        "the write failed: the same history is written again"
    );
    let passed = Msg::Wrote {
        file: Own::Logs,
        failure: None,
    };
    step::update(&mut app, passed, times::now());
    assert!(
        !keep(&mut app),
        "the write passed: the same history is no change"
    );
}

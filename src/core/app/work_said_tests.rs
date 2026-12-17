//! What the names and the titles tell the root, without a runtime.
use super::{App, ask_head_of, mark_tree, meta_said, names_said, reviews_said, titles_said};
use crate::core::app::SafeCmd;
use crate::core::app::new::tests;
use crate::core::app::{Commands, Mode, Own, Task, events, files_apply, step, tree as app_tree};
use crate::core::{app, docs, editor, library, tree as core_tree, work};
use crate::testing;
use std::mem;
use std::path::PathBuf;

// NAMES-10, FLOAT-18, FLOAT-23: a question for a name or a title that goes counts as asked, so
// the tick asks one at a time; a name that comes, or a question that only waits, does not.
#[test]
fn a_question_that_goes_counts_as_asked() {
    use crate::core::{names, titles};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    assert!(names_said(
        &mut app,
        &mut cmds,
        names::Out::Ask {
            n: 0,
            id: "s".into()
        }
    ));
    assert!(!names_said(
        &mut app,
        &mut cmds,
        names::Out::Named {
            id: "s".into(),
            name: "parser".into()
        }
    ));
    assert_eq!(app.state.names.get("s").map(String::as_str), Some("parser"));
    assert!(
        titles_said(&mut app, &mut cmds, titles::Out::Gone),
        "the question of a gone float is taken"
    );
    assert!(!titles_said(
        &mut app,
        &mut cmds,
        titles::Out::Flash("x".into())
    ));
}

// NOTE-22, WORK-9: a review that starts, and a file that takes its question for its metadata,
// count as the job of the tick; a hint or a flash does not.
#[test]
fn a_job_that_starts_counts_as_asked() {
    use crate::core::{meta, reviews};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    assert!(!reviews_said(
        &mut app,
        &mut cmds,
        reviews::Out::Flash("x".into())
    ));
    assert!(
        meta_said(&mut app, &mut cmds, meta::Out::Ask("a.md".into())),
        "the file took its question"
    );
    assert!(!meta_said(
        &mut app,
        &mut cmds,
        meta::Out::Flash("x".into())
    ));
    assert!(
        reviews_said(
            &mut app,
            &mut cmds,
            reviews::Out::Start("missing.md".into())
        ),
        "the review of a file that is gone is taken"
    );
}

// WORK-9, COMP-3: a review that waits starts on the tick of the jobs, and the tick counts it.
#[test]
fn a_review_that_waits_starts_on_the_tick() {
    use crate::core::agent::Msg as Group;
    use crate::core::{jobs, reviews};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    events::agent_msg(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Ask("a.md".into()))),
    );
    assert!(app::agent_step(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Next))
    ));
    assert!(
        !app::agent_step(
            &mut app,
            &mut cmds,
            Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Next))
        ),
        "none waits"
    );
}

// NOTE-22, COMP-3: a file that waits for its title takes its question on the tick of the jobs, and
// the tick counts it.
#[test]
fn a_file_that_waits_for_its_metadata_takes_the_tick() {
    use crate::core::agent::Msg as Group;
    use crate::core::{jobs, meta};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    events::agent_msg(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Meta(meta::Msg::Ask("a.md".into()))),
    );
    assert!(app::agent_step(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Meta(meta::Msg::Next))
    ));
    assert!(
        !app::agent_step(
            &mut app,
            &mut cmds,
            Group::Jobs(jobs::Msg::Meta(meta::Msg::Next))
        ),
        "none waits"
    );
}

// COMP-3, ADR 0008, UNDO-4, WRITE-3: what the docs group tells the root lands: the delta that
// opens takes the focus and asks for the text in git HEAD; the history that is kept is written;
// a write that fails leaves the text marked as not saved.
#[test]
fn the_root_does_what_the_docs_group_tells() {
    use crate::core::app::{Cmd, Focus};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::Work(work::Msg::Toggle));
    assert_eq!(app.focus, Focus::Delta);
    ask_head_of(&mut app, &mut cmds, "a.md".into());
    let asked = step::finish(&mut app, mem::take(&mut cmds));
    assert!(
        asked
            .iter()
            .any(|c| matches!(c, Cmd::Docs(docs::Cmd::Work(work::Cmd::Read { .. })))),
        "the text in git HEAD is asked"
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
        docs::Msg::Editor(editor::Msg::StartOn {
            text: "x".into(),
            path: path.clone(),
        }),
    );
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::Editor(editor::Msg::Mode(Mode::Write)),
    );
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::Editor(editor::Msg::Saved { path: path.clone() }),
    );
    files_apply::docs_msg(
        &mut app,
        &mut cmds,
        docs::Msg::Editor(editor::Msg::NotWritten(path)),
    );
    assert!(app.docs.writer().editor().dirty, "the text is not saved");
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
            if let Cmd::Docs(docs::Cmd::Library(library::Cmd::HashFiles { ticket, .. })) = c {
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
    let at = testing::now();
    step::update(
        &mut app,
        Msg::docs(library::News::Marked {
            ticket: newer,
            marks: [PathBuf::from("new.md")].into(),
        }),
        at,
    );
    step::update(
        &mut app,
        Msg::docs(library::News::Marked {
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
    use crate::core::work::{Cmd as WorkCmd, Msg as WorkMsg};
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let work = |app: &mut App, cmds: &mut Commands, msg| {
        files_apply::docs_msg(app, cmds, docs::Msg::Work(msg))
    };
    app_tree::tree(
        &mut app,
        &mut cmds,
        core_tree::Msg::SetBase {
            dir: ".worktrees/1".into(),
            name: "topic".into(),
        },
    );
    work(&mut app, &mut cmds, WorkMsg::Toggle);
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
        work(&mut app, &mut cmds, WorkMsg::SwitchBase);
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
    use crate::core::work::News;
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
    assert!(!app.agent.view().shown(), "no chat for no change");
    step::update(&mut app, told("-a\n+b\n"), at);
    assert!(app.agent.view().shown(), "the chat opens with the changes");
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
    files_apply::docs_msg(&mut app, &mut cmds, docs::Msg::Work(work::Msg::Toggle));
    assert_eq!(app.focus, Focus::Delta);
    read::key_read(&mut app, &mut cmds, Some(ReadAct::Back));
    assert!(!app.docs.delta_open(), "the pane that is open closes");
}

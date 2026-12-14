//! What the names and the titles tell the root, without a runtime.
use super::{App, ask_head_of, mark_tree, meta_said, names_said, reviews_said, titles_said};

// NAMES-10, FLOAT-18, FLOAT-23: a question for a name or a title that goes counts as asked, so
// the tick asks one at a time; a name that comes, or a question that only waits, does not.
#[test]
fn a_question_that_goes_counts_as_asked() {
    use crate::core::{names, titles};
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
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
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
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
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    crate::core::app::events::agent_msg(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Ask("a.md".into()))),
    );
    assert!(crate::core::app::agent_step(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Next))
    ));
    assert!(
        !crate::core::app::agent_step(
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
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    crate::core::app::events::agent_msg(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Meta(meta::Msg::Ask("a.md".into()))),
    );
    assert!(crate::core::app::agent_step(
        &mut app,
        &mut cmds,
        Group::Jobs(jobs::Msg::Meta(meta::Msg::Next))
    ));
    assert!(
        !crate::core::app::agent_step(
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
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::Work(crate::core::work::Msg::Toggle),
    );
    assert_eq!(app.focus, Focus::Delta);
    ask_head_of(&mut app, &mut cmds, "a.md".into());
    let asked = crate::core::app::step::finish(&mut app, std::mem::take(&mut cmds));
    assert!(
        asked.iter().any(|c| matches!(
            c,
            Cmd::Docs(crate::core::docs::Cmd::Work(
                crate::core::work::Cmd::Read { .. }
            ))
        )),
        "the text in git HEAD is asked"
    );
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::KeepLog { rel: "a.md".into() },
    );
    assert!(
        crate::core::app::step::finish(&mut app, std::mem::take(&mut cmds))
            .iter()
            .any(|c| matches!(
                c,
                Cmd::Write {
                    file: crate::core::app::Own::Logs,
                    ..
                }
            )),
        "the history is written"
    );
    let path = std::path::PathBuf::from("/r/a.md");
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::StartOn {
            text: "x".into(),
            path: path.clone(),
        }),
    );
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(
            crate::core::app::Mode::Write,
        )),
    );
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::Saved {
            path: path.clone(),
            at: chrono::Local::now(),
        }),
    );
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::Editor(crate::core::editor::Msg::NotWritten(path)),
    );
    assert!(app.docs.writer().editor().dirty, "the text is not saved");
}

// TICKET-1, TICKET-2 (S81-103): two asks for the marks of the tree run on threads of their own
// and answer in the other order: the older answer does not take the place of the newer marks.
#[test]
fn an_older_answer_of_the_marks_does_not_replace_a_newer_one() {
    use crate::core::app::{Cmd, Msg};
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    mark_tree(&mut app, &mut cmds);
    mark_tree(&mut app, &mut cmds);
    let asked = crate::core::app::step::finish(&mut app, cmds);
    let tickets: Vec<_> = asked
        .iter()
        .filter_map(|c| {
            if let Cmd::Docs(crate::core::docs::Cmd::Library(
                crate::core::library::Cmd::HashFiles { ticket, .. },
            )) = c
            {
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
            .any(|c| matches!(c, Cmd::Cancel(crate::core::app::Task::Marks, t) if *t == older)),
        "{asked:?}"
    );
    let at = crate::testing::now();
    crate::core::app::step::update(
        &mut app,
        Msg::Docs(crate::core::docs::News::Library(
            crate::core::library::News::Marked {
                ticket: newer,
                marks: [std::path::PathBuf::from("new.md")].into(),
            },
        )),
        at,
    );
    crate::core::app::step::update(
        &mut app,
        Msg::Docs(crate::core::docs::News::Library(
            crate::core::library::News::Marked {
                ticket: older,
                marks: [std::path::PathBuf::from("old.md")].into(),
            },
        )),
        at,
    );
    assert_eq!(
        app.docs.library_view().marked,
        &[std::path::PathBuf::from("new.md")].into(),
        "the marks of the newer ask stay"
    );
}

// WORK-6, WORK-14: the delta asks for the open file at the merge base of the base of its worktree
// first, then, with the base `main`, in the last commit of `main`; a file of a worktree is read in
// its worktree, whose branches are those of the repository, at the base chosen for that worktree.
#[test]
fn the_delta_reads_main_for_the_main_base() {
    use crate::core::app::Cmd;
    use crate::core::work::{Cmd as WorkCmd, Msg as WorkMsg};
    use crate::docs::tree::base::Rev;
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    let work = |app: &mut App, cmds: &mut crate::core::app::Commands, msg| {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(msg))
    };
    crate::core::app::tree::tree(
        &mut app,
        &mut cmds,
        crate::core::tree::Msg::SetBase {
            dir: ".worktrees/1".into(),
            name: "topic".into(),
        },
    );
    work(&mut app, &mut cmds, WorkMsg::Toggle);
    let asks = |app: &mut App, cmds: &mut crate::core::app::Commands| {
        let mut sources = Vec::new();
        for rel in ["a.md", ".worktrees/1/b.md"] {
            ask_head_of(app, cmds, rel.into());
            let asked = crate::core::app::step::finish(app, std::mem::take(cmds));
            sources.extend(asked.into_iter().filter_map(|c| {
                if let Cmd::Docs(crate::core::docs::Cmd::Work(WorkCmd::Read {
                    rel,
                    root,
                    rev,
                    ..
                })) = c
                {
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
    let mut app = crate::core::app::new::tests::app();
    let told = |diff: &str| {
        crate::core::app::Msg::Docs(crate::core::docs::News::Work(News::Told {
            label: "vs git HEAD".into(),
            diff: diff.into(),
        }))
    };
    let at = app.now;
    crate::core::app::step::update(&mut app, told(" \n"), at);
    assert_eq!(
        app.status.view().said.as_deref(),
        Some("no changes to ask about")
    );
    assert!(!app.agent.view().shown(), "no chat for no change");
    crate::core::app::step::update(&mut app, told("-a\n+b\n"), at);
    assert!(app.agent.view().shown(), "the chat opens with the changes");
}

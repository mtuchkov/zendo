//! What the names and the titles tell the root, without a runtime.
use super::*;

// NAMES-10, FLOAT-18, FLOAT-23: a question for a name or a title that goes counts as asked, so
// the tick asks one at a time; a name that comes, or a question that only waits, does not.
#[test]
fn a_question_that_goes_counts_as_asked() {
    use crate::core::{names, titles};
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    assert!(names_said(&mut app, &mut cmds, names::Out::Ask { n: 0, id: "s".into() }));
    assert!(!names_said(&mut app, &mut cmds, names::Out::Named { id: "s".into(), name: "parser".into() }));
    assert_eq!(app.state.names.get("s").map(String::as_str), Some("parser"));
    assert!(titles_said(&mut app, &mut cmds, titles::Out::Gone), "the question of a gone float is taken");
    assert!(!titles_said(&mut app, &mut cmds, titles::Out::Flash("x".into())));
}

// NOTE-22, WORK-9: a review that starts, and a file that takes its question for its metadata,
// count as the job of the tick; a hint or a flash does not.
#[test]
fn a_job_that_starts_counts_as_asked() {
    use crate::core::{meta, reviews};
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    assert!(!reviews_said(&mut app, &mut cmds, reviews::Out::Flash("x".into())));
    assert!(meta_said(&mut app, &mut cmds, meta::Out::Ask("a.md".into())), "the file took its question");
    assert!(!meta_said(&mut app, &mut cmds, meta::Out::Flash("x".into())));
    assert!(reviews_said(&mut app, &mut cmds, reviews::Out::Start("missing.md".into())), "the review of a file that is gone is taken");
}

// WORK-9, COMP-3: a review that waits starts on the tick of the jobs, and the tick counts it.
#[test]
fn a_review_that_waits_starts_on_the_tick() {
    use crate::core::agent::Msg as Group;
    use crate::core::{jobs, reviews};
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    crate::core::app::events::agent_msg(&mut app, &mut cmds, Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Ask("a.md".into()))));
    assert!(crate::core::app::agent_step(&mut app, &mut cmds, Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Next))));
    assert!(!crate::core::app::agent_step(&mut app, &mut cmds, Group::Jobs(jobs::Msg::Reviews(reviews::Msg::Next))), "none waits");
}

// NOTE-22, COMP-3: a file that waits for its title takes its question on the tick of the jobs, and
// the tick counts it.
#[test]
fn a_file_that_waits_for_its_metadata_takes_the_tick() {
    use crate::core::agent::Msg as Group;
    use crate::core::{jobs, meta};
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    crate::core::app::events::agent_msg(&mut app, &mut cmds, Group::Jobs(jobs::Msg::Meta(meta::Msg::Ask("a.md".into()))));
    assert!(crate::core::app::agent_step(&mut app, &mut cmds, Group::Jobs(jobs::Msg::Meta(meta::Msg::Next))));
    assert!(!crate::core::app::agent_step(&mut app, &mut cmds, Group::Jobs(jobs::Msg::Meta(meta::Msg::Next))), "none waits");
}

// COMP-3, ADR 0008, UNDO-4, WRITE-3: what the docs group tells the root lands: the delta that
// opens takes the focus and asks for the text in git HEAD; the history that is kept is written;
// a write that fails leaves the text marked as not saved.
#[test]
fn the_root_does_what_the_docs_group_tells() {
    use crate::core::app::{Cmd, Focus};
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Toggle));
    assert_eq!(app.focus, Focus::Delta);
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::AskHead("a.md".into())));
    assert!(crate::core::app::step::finish(&mut app, std::mem::take(&mut cmds)).iter().any(|c| matches!(c, Cmd::Read { .. })), "the text in git HEAD is asked");
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::KeepLog { rel: "a.md".into(), at: chrono::Local::now() });
    assert!(crate::core::app::step::finish(&mut app, std::mem::take(&mut cmds)).iter().any(|c| matches!(c, Cmd::Write { file: crate::core::app::Own::Logs, .. })), "the history is written");
    let path = std::path::PathBuf::from("/r/a.md");
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::StartOn { text: "x".into(), path: path.clone() }));
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Mode(crate::core::app::Mode::Write)));
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Saved { path: path.clone(), at: chrono::Local::now() }));
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::NotWritten(path)));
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
    let tickets: Vec<_> = asked.iter().filter_map(|c| if let Cmd::HashFiles { ticket, .. } = c { Some(*ticket) } else { None }).collect();
    let [older, newer] = tickets[..] else { panic!("two asks: {asked:?}") };
    // TICKET-6 (B4A-2): the newer ask cancels the task of the older one.
    assert!(asked.iter().any(|c| matches!(c, Cmd::Cancel(crate::core::app::Task::Marks, t) if *t == older)), "{asked:?}");
    let at = crate::testing::now();
    crate::core::app::step::update(&mut app, Msg::FilesMarked { ticket: newer, marks: [std::path::PathBuf::from("new.md")].into() }, at);
    crate::core::app::step::update(&mut app, Msg::FilesMarked { ticket: older, marks: [std::path::PathBuf::from("old.md")].into() }, at);
    assert_eq!(app.docs.files().marked(), &[std::path::PathBuf::from("new.md")].into(), "the marks of the newer ask stay");
}

// WORK-6: with the base `main`, the delta asks for the open file in the last commit of `main`,
// also for a file of a worktree, whose branches are those of the repository.
#[test]
fn the_delta_reads_main_for_the_main_base() {
    use crate::core::app::{Cmd, WorkMsg};
    use crate::docs::disk::Source;
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = crate::core::app::Commands::default();
    let work = |app: &mut App, cmds: &mut crate::core::app::Commands, msg| crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(msg));
    work(&mut app, &mut cmds, WorkMsg::Toggle);
    work(&mut app, &mut cmds, WorkMsg::SwitchBase);
    work(&mut app, &mut cmds, WorkMsg::SwitchBase);
    let mut sources = Vec::new();
    for rel in ["a.md", ".worktrees/1/b.md"] {
        work(&mut app, &mut cmds, WorkMsg::AskHead(rel.into()));
        let asked = crate::core::app::step::finish(&mut app, std::mem::take(&mut cmds));
        sources.extend(asked.into_iter().filter_map(|c| if let Cmd::Read { source, .. } = c { Some(source) } else { None }));
    }
    let root = app.cfg.root.clone();
    assert_eq!(sources, [Source::Main { root: root.clone(), doc: "a.md".into() }, Source::Main { root, doc: "b.md".into() }]);
}

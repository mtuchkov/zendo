//! The recap of a worktree (FILES-28, FILES-100).
use super::{App, Commands, Instant, recap_prompt, worktree_diff};
use crate::core::app::new::tests;
use crate::core::app::{files_apply, tree as app_tree};
use crate::core::docs;
use crate::core::docs::{library, tree as core_tree};

// FILES-100, FILES-97: the prompt of the recap names the base that the changes count from.
#[test]
fn the_recap_prompt_names_the_base() {
    let text = recap_prompt(".worktrees/1", "topic", "+a line\n");
    assert!(text.contains("Worktree: .worktrees/1\n--- the changes against the merge base with topic ---\n+a line\n"), "{text}");
}

fn recap_check(app: &App) -> Option<Instant> {
    app.docs.recap_next()
}

fn checked(app: &mut App, cmds: &mut Commands) {
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Library(library::Msg::Recap {
            wt: ".worktrees/1".into(),
            base: None,
            name: "main".into(),
        }),
    );
}

// FILES-100: the changes against an old base start no recap: the check of the new base comes; an
// answer that comes while the agent is busy asks for the check again.
#[test]
fn an_old_or_busy_recap_diff_starts_no_recap() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let root = app.cfg.root.clone();
    app_tree::tree(
        &mut app,
        &mut cmds,
        core_tree::Msg::Scan {
            root,
            notes: None,
            worktree: Some(".worktrees/1".into()),
            main: false,
        },
    );
    app_tree::tree(
        &mut app,
        &mut cmds,
        core_tree::Msg::SetBase {
            dir: ".worktrees/1".into(),
            name: "refs/heads/topic".into(),
        },
    );
    checked(&mut app, &mut cmds);
    worktree_diff(
        &mut app,
        &mut cmds,
        ".worktrees/1".into(),
        ("+a\n".into(), "main".into(), None),
    );
    assert!(
        recap_check(&app).is_some(),
        "an answer for the old base: the check waits as it is"
    );
    assert!(!app.agent.writes_recap_of(".worktrees/1"), "no recap");
    assert!(
        !app.agent.agent_ready(),
        "the agent of the test app is not ready"
    );
    worktree_diff(
        &mut app,
        &mut cmds,
        ".worktrees/1".into(),
        (
            "+a\n".into(),
            "topic".into(),
            Some("refs/tags/topic".into()),
        ),
    );
    assert!(
        recap_check(&app).is_some(),
        "the tag topic is not the branch topic: an old answer"
    );
    worktree_diff(
        &mut app,
        &mut cmds,
        ".worktrees/1".into(),
        (
            "+a\n".into(),
            "topic".into(),
            Some("refs/heads/topic".into()),
        ),
    );
    assert_eq!(recap_check(&app), None, "busy: the check comes again");
}

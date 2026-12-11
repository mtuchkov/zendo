//! A new base for the tree, the delta and the recap (FILES-100, WORK-16).
use super::*;

fn work_moves(app: &App) -> u64 {
    app.docs.work().base_moves()
}

fn recap_check(app: &App) -> Option<Instant> {
    app.docs.files().worktree().recap_check
}

// FILES-100: a new base of the worktree of the session makes the recap of the worktree again at the
// next check. WORK-16: the delta reads its base again only when the base changed.
#[test]
fn a_new_base_refreshes_the_recap_and_the_delta_once() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    let root = app.cfg.root.clone();
    super::super::tree::tree(&mut app, &mut cmds, TreeMsg::Scan { root, notes: None, worktree: Some(".worktrees/1".into()), main: false });
    let now = app.now.instant;
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Files(FilesMsg::RecapChecked(now)));
    assert!(recap_check(&app).is_some());
    let moves = work_moves(&app);
    set_base(&mut app, &mut cmds, ".worktrees/1".into(), "refs/heads/topic".into());
    assert_eq!(recap_check(&app), None, "the recap is made again");
    assert_eq!(work_moves(&app), moves + 1);
    let now = app.now.instant;
    crate::core::app::files_apply::docs_msg(&mut app, &mut cmds, crate::core::docs::Msg::Files(FilesMsg::RecapChecked(now)));
    set_base(&mut app, &mut cmds, ".worktrees/1".into(), "refs/heads/topic".into());
    assert_eq!(work_moves(&app), moves + 1, "the same base: no new read");
    assert!(recap_check(&app).is_some(), "the same base: no new recap");
    set_base(&mut app, &mut cmds, ".worktrees/2".into(), "refs/heads/topic".into());
    assert_eq!(work_moves(&app), moves + 2, "another checkout: its files in the delta read again");
    assert!(recap_check(&app).is_some(), "another checkout: the recap of this worktree stays");
}

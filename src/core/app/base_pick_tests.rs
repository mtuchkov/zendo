//! A new base for the tree, the delta and the recap (FILES-100, WORK-16).
use super::*;

fn work_moves(app: &App) -> u64 {
    app.docs.work().base_moves()
}

fn recap_check(app: &App) -> Option<Instant> {
    app.docs.recap_next()
}

// FILES-100: a new base of the worktree of the session makes the recap of the worktree again at the
// next check. WORK-16: the delta reads its base again only when the base changed.
#[test]
fn a_new_base_refreshes_the_recap_and_the_delta_once() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    let root = app.cfg.root.clone();
    super::super::tree::tree(
        &mut app,
        &mut cmds,
        crate::core::tree::Msg::Scan {
            root,
            notes: None,
            worktree: Some(".worktrees/1".into()),
            main: false,
        },
    );
    let now = app.now.instant;
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::Library(crate::core::library::Msg::Recap {
            wt: ".worktrees/1".into(),
            base: None,
            name: "main".into(),
            at: now,
        }),
    );
    assert!(recap_check(&app).is_some());
    let moves = work_moves(&app);
    set_base(
        &mut app,
        &mut cmds,
        ".worktrees/1".into(),
        "refs/heads/topic".into(),
    );
    assert_eq!(recap_check(&app), None, "the recap is made again");
    assert_eq!(work_moves(&app), moves + 1);
    let now = app.now.instant;
    crate::core::app::files_apply::docs_msg(
        &mut app,
        &mut cmds,
        crate::core::docs::Msg::Library(crate::core::library::Msg::Recap {
            wt: ".worktrees/1".into(),
            base: None,
            name: "main".into(),
            at: now,
        }),
    );
    set_base(
        &mut app,
        &mut cmds,
        ".worktrees/1".into(),
        "refs/heads/topic".into(),
    );
    assert_eq!(work_moves(&app), moves + 1, "the same base: no new read");
    assert!(recap_check(&app).is_some(), "the same base: no new recap");
    set_base(
        &mut app,
        &mut cmds,
        ".worktrees/2".into(),
        "refs/heads/topic".into(),
    );
    assert_eq!(
        work_moves(&app),
        moves + 2,
        "another checkout: its files in the delta read again"
    );
    assert!(
        recap_check(&app).is_some(),
        "another checkout: the recap of this worktree stays"
    );
}

// COMP-5, COMP-6, FILES-91, FILES-92: the root passes a command of the base window to the runtime
// as `Cmd::Base`, and gives the answer in `Msg::Base` to the window: two clicks on the name ask
// for the branches, and the window lists those that git told.
#[test]
fn the_root_gives_the_answer_of_git_to_the_window() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    let (root, dir) = (app.cfg.root.clone(), PathBuf::from(".worktrees/1"));
    let label = Label {
        root: root.clone(),
        dir: dir.clone(),
    };
    base_msg(&mut app, &mut cmds, Msg::Click(Some(label.clone())));
    base_msg(&mut app, &mut cmds, Msg::Click(Some(label)));
    let ticket = cmds.root.iter().find_map(|c| match c {
        Cmd::Base(crate::core::base_pick::Cmd::Branches {
            root: r,
            dir: d,
            ticket,
        }) if *r == root && *d == dir => Some(*ticket),
        _ => None,
    });
    let ticket =
        ticket.unwrap_or_else(|| panic!("the window asks for the branches: {:?}", cmds.root));
    let list = Ok(vec!["main".to_string()]);
    let answer = Msg::Answer(crate::core::base_pick::Answer::Branches { ticket, list });
    let at = app.now;
    crate::core::app::step::update(&mut app, crate::core::app::Msg::Base(answer), at);
    assert_eq!(app.base_pick.window().map(|w| w.rows()), Some(vec!["main"]));
}

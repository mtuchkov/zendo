//! The base window through the root: its commands for git and the answers (FILES-91, FILES-92).
use super::{Cmd, Commands, base_msg};
use crate::core::app::new::tests;
use crate::core::app::{Msg, step};
use crate::core::docs;
use crate::core::shared::base_git;
use std::path::PathBuf;

// COMP-5, COMP-6, FILES-91, FILES-92, D-S6-1: the root passes a command of the base window to the
// runtime as a command of the docs group, and gives the answer in the news of the group to the
// window: two clicks on the name ask for the branches, and the window lists those that git told.
#[test]
fn the_root_gives_the_answer_of_git_to_the_window() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let (root, dir) = (app.cfg.root.clone(), PathBuf::from(".worktrees/1"));
    let label = || Some((root.clone(), dir.clone()));
    base_msg(&mut app, &mut cmds, docs::Msg::base_click(label()));
    base_msg(&mut app, &mut cmds, docs::Msg::base_click(label()));
    let ticket = cmds.root.iter().find_map(|c| match c {
        Cmd::Docs(docs::Cmd::Base(base_git::Cmd::Branches {
            root: r,
            dir: d,
            ticket,
        })) if *r == root && *d == dir => Some(*ticket),
        _ => None,
    });
    let ticket =
        ticket.unwrap_or_else(|| panic!("the window asks for the branches: {:?}", cmds.root));
    let list = Ok(vec!["main".to_string()]);
    let answer = base_git::Answer::Branches { ticket, list };
    let at = app.now;
    step::update(&mut app, Msg::docs(answer), at);
    assert_eq!(
        app.docs.base_view().map(|v| v.rows),
        Some(vec!["main".to_string()])
    );
}

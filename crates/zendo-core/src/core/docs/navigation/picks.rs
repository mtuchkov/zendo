//! The base window of the worktree changed view and the search of a link, whose models the
//! navigation group holds (D-S6-1, ADR 0048: a decision lives with its data). A base that the user
//! takes in the window goes to the tree and the library of the group, and to the work through the
//! docs group; what the root does with the rest goes up as out-messages (COMP-3).
use super::{Cmd, Navigation, Out};
use super::{base_pick, library, link_open, tree};
use crate::core::shared as core_shared;
use crate::text::git_ref;
use std::path::PathBuf;

impl Navigation {
    /// A message of the base window: a base that the user takes goes to the tree, the work and
    /// the library (FILES-93, FILES-100, WORK-16); the rest goes up.
    pub(super) fn base_pick_msg(&mut self, msg: base_pick::Msg, at: core_shared::At) -> Vec<Out> {
        let outs = self.base_pick.update(msg);
        outs.into_iter()
            .flat_map(|out| match out {
                base_pick::Out::Ask(ask) => vec![Out::Do(Cmd::Base(ask))],
                base_pick::Out::Copy(text) => vec![Out::BaseCopy(text)],
                base_pick::Out::Paste => vec![Out::BasePaste],
                base_pick::Out::Flash(text) => vec![Out::Flash(text)],
                base_pick::Out::SetBase { dir, name } => self.set_base(dir, name, at),
            })
            .collect()
    }

    /// The base of the checkout `dir` is `name`: the flash line says so, the tree lists its
    /// changes again; when the base changed, the delta reads its base again (WORK-16), and the
    /// recap of the worktree of the session is made again at the next check (FILES-100).
    fn set_base(&mut self, dir: PathBuf, name: String, at: core_shared::At) -> Vec<Out> {
        let mut outs = vec![Out::Flash(format!(
            "worktree Δ vs {}",
            git_ref::short(&name)
        ))];
        let mut worktree = None;
        for out in self.tree_update(tree::Msg::SetBase { dir, name }, at) {
            match out {
                Out::Tree(tree::Out::BaseSet { worktree: w }) => worktree = Some(w),
                out => outs.push(out),
            }
        }
        let Some(worktree) = worktree else {
            return outs;
        };
        outs.push(Out::BaseMoved);
        if worktree {
            outs.extend(self.library_update(library::Msg::RecapAgain, at));
        }
        outs
    }

    /// A message of the search of a link, while the user is `here`, in an agent session with a
    /// document on the screen (LINK-8, TICKET-1).
    pub(super) fn link_msg(&mut self, msg: link_open::Msg, here: link_open::Here) -> Vec<Out> {
        let outs = self.link_open.update(msg, here);
        outs.into_iter()
            .map(|out| match out {
                link_open::Out::Cancel(ticket) => Out::LinkCancel(ticket),
                link_open::Out::Asked => Out::LinkAsked,
                link_open::Out::Do(ask) => Out::Do(Cmd::Link(ask)),
                link_open::Out::File(path, line) => Out::LinkFile(path, line),
                link_open::Out::Flash(text) => Out::Flash(text),
                link_open::Out::NoLink(or) => Out::NoLink(or),
            })
            .collect()
    }
}

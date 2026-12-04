//! The forks of the app: child zendo sessions of a thread, each in its own worktree, that the
//! parent knows and talks to (FORK, ADR 0033).
use super::sides::{fork_id, fork_key};
use super::*;
use crate::agent::DiffView;
use crate::board::ids;

/// The requests of the questions that ask the user for an edit of a fork outside its worktree:
/// the request of the permission of the agent, from here up (FORK-10).
pub(crate) const FORK_ASK: u64 = 1 << 61;

impl App {
    /// `/fork <q>` or the action `chat.fork`: a fork of the active agent session, which shows; `q`
    /// as the user sent it (FORK-6, FORK-9, ASIDE-22).
    pub(crate) fn open_fork(&mut self, q: Question, scope: String) {
        self.ensure_agent();
        let s = self.state.session.min(SESSIONS - 1);
        let why = match () {
            _ if self.sides.shown(s).and_then(fork_id).is_some() => Some("a fork has no forks of its own"),
            _ if self.cli.running(s) => Some("this thread runs in its terminal: make the fork when it is back in zendo"),
            _ if self.link.can_fork() == Some(false) => Some("this agent cannot copy a session, so it has no forks"),
            _ if self.sides.of(s).iter().filter(|x| x.fork.is_some()).count() >= super::sides::MOST => Some("this agent session has 5 forks: close one first"),
            _ => None,
        };
        if let Some(why) = why {
            self.keep_typed(&q.shown);
            return self.flash(why);
        }
        let Some(n) = self.next_fork(s) else {
            self.keep_typed(&q.shown);
            return self.flash(format!("this agent session made {} forks: no number is left", ids::FORKS));
        };
        let attach = self.composer_mut().take_attach();
        let id = ids::fork(s, n);
        self.sides.open_fork(s, id, true);
        self.composer_mut().give_attach(attach);
        self.threads.show();
        self.focus = Focus::Claude;
        let strip = |t: &str| super::sides::strip_fork(t).unwrap_or_default().to_string();
        let (shown, text) = (strip(&q.shown), strip(&q.text));
        if !text.is_empty() {
            self.ask_question(Question { shown, text, doc: q.doc }, scope);
        }
    }

    /// `/side <q>`, `/btw <q>` or `/fork <q>`: a side chat or a fork (ASIDE-7, FORK-6).
    pub(crate) fn open_tab(&mut self, q: Question, scope: String) {
        if super::sides::strip_fork(&q.text).is_some() { self.open_fork(q, scope) } else { self.open_side(q, scope) }
    }

    /// The number of the next fork of session `s`: never one that an earlier fork had, nor one
    /// whose worktree is there (FORK-7).
    fn next_fork(&mut self, s: usize) -> Option<usize> {
        let key = format!("{}/{s}", self.cfg.threads_key());
        let start = self.state.fork_numbers.get(&key).copied().unwrap_or(0);
        let n = (start..ids::FORKS).find(|n| !self.cfg.root.join(".worktrees").join(ids::show(ids::fork(s, *n))).exists())?;
        self.state.fork_numbers.insert(key, n + 1);
        self.state.save(&self.cfg.root);
        Some(n)
    }

    /// The forks that were open come back as tabs, without showing (FORK-5).
    pub(crate) fn restore_forks(&mut self) {
        let keys: Vec<usize> = self.state.threads.get(&self.cfg.threads_key()).into_iter().flat_map(|m| m.keys()).filter_map(|k| fork_id(k)).collect();
        for id in keys {
            let parent = ids::fork_of(id).map_or(0, |(p, _)| p);
            self.sides.open_fork(parent, id, false);
        }
    }

    /// The fork that shows opens its session the first time, so that its tab shows its messages
    /// (FORK-5).
    pub(crate) fn open_fork_session(&mut self) {
        let key = self.key();
        let known = self.state.session(&self.cfg.threads_key(), &key);
        let t = self.thread(&key);
        if fork_id(&key).is_none() || known.is_none() || t.opened || t.session.is_some() {
            return;
        }
        t.opened = true;
        self.link.send(Cmd::Open { key, known });
    }

    /// A tell for the thread of the parent of fork `id`; it goes with the next question of the user
    /// there, and starts no turn (FORK-2, FORK-16).
    pub(crate) fn tell_parent(&mut self, id: usize, what: &str) {
        let Some((parent, _)) = ids::fork_of(id) else { return };
        let shown = ids::show(id);
        self.sides.tell(parent, format!("from zendo · fork {shown}: {what} Its worktree is `.worktrees/{shown}`, its inbox `session:{shown}`."));
    }

    /// The tells that wait for the thread `key` go with its question: in the text for the agent, and
    /// as lines in the chat before the question (FORK-2).
    pub(crate) fn with_tells(&mut self, key: &str, text: String) -> String {
        let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) else { return text };
        let tells = self.sides.take_tells(s);
        if tells.is_empty() {
            return text;
        }
        let t = self.thread(key);
        let at = t.items.len().saturating_sub(1);
        tells.iter().rev().for_each(|l| t.items.insert(at, Item::Info(l.clone())));
        format!("{}\n\n{text}", tells.join("\n"))
    }

    /// The edits of fork `id` stay in its worktree; true when one of `diffs` is outside it (FORK-10).
    pub(crate) fn outside_worktree(&self, id: usize, diffs: &[DiffView]) -> bool {
        let Some(tree) = resolved(&self.cfg.root.join(".worktrees").join(ids::show(id))) else { return true };
        diffs.iter().any(|d| resolved(&self.cfg.root.join(&d.path)).is_none_or(|p| !p.starts_with(&tree)))
    }

    /// Ask the user for an edit of a fork outside its worktree, with the choices of the agent
    /// (FORK-10, ASK-2).
    pub(crate) fn ask_fork_edit(&mut self, key: String, request: u64, title: String, choices: Vec<crate::agent::Choice>) {
        let q = crate::agent::Question {
            field: "permission".into(),
            text: format!("The fork asks for an edit outside its worktree: {title}"),
            choices: choices.into_iter().map(|c| (c.id, c.name)).collect(),
            many: false,
            other: None,
        };
        self.on_question(key, FORK_ASK + request, vec![q]);
    }

    /// The answer of the user to an edit of a fork outside its worktree goes to the permission of
    /// the agent; false for any other question.
    pub(crate) fn fork_reply(&mut self, request: u64, picks: Option<&[crate::agent::Pick]>) -> bool {
        if !(FORK_ASK..super::board::BOARD_REQUEST).contains(&request) {
            return false;
        }
        let option = picks.and_then(|p| p.first()).and_then(|p| p.values.first()).cloned();
        self.link.send(Cmd::Answer { request: request - FORK_ASK, option });
        true
    }

    /// A fork closes: its parent hears of it, its tab goes, and its worktree and branch stay
    /// (FORK-8, FORK-16).
    pub(crate) fn close_fork(&mut self, key: &str) {
        let Some(id) = fork_id(key) else { return };
        if self.cli.running_fork(id).is_some() {
            return self.flash("this fork runs in its terminal: end it there first");
        }
        if !self.confirm_dirty(&format!("close {key}"), &self.checkout_of(id)) {
            return;
        }
        self.state.take_session(&self.cfg.threads_key(), key);
        self.state.save(&self.cfg.root);
        self.tell_parent(id, "closed; its worktree and its branch stay.");
        self.close_side_key(key);
    }

    /// The forks of the parent `key` whose first question waited for the end of its turn go now
    /// (FORK-13).
    pub(crate) fn forks_after_turn(&mut self, key: &str) {
        let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) else { return };
        let waiting: Vec<String> = self.sides.of(s).iter().filter(|x| x.waits).map(|x| x.key.clone()).collect();
        for k in waiting {
            if let Some(side) = self.sides.get_mut(&k) {
                side.waits = false;
            }
            self.send_fork(&k);
        }
    }

    /// The slot of the terminal that runs zendo session `id` now: an agent session or a fork.
    pub(crate) fn board_slot(&self, id: usize) -> Option<usize> {
        let n = if id < SESSIONS { Some(id) } else { self.cli.running_fork(id) };
        n.filter(|n| self.cli.running(*n))
    }

    /// The key of the thread of slot `n` of the terminals: an agent session or a fork (FORK-20).
    pub(crate) fn key_of_slot(&self, n: usize) -> String {
        if n < SESSIONS { session_key(n) } else { fork_key(self.cli.zendo_id(n)) }
    }

    /// Claude Code of a fork started or changed its session: the fork keeps the new one (FORK-5).
    pub(crate) fn fork_cli_started(&mut self, n: usize, id: String) {
        let key = self.key_of_slot(n);
        self.state.set_session(&self.cfg.threads_key(), &key, id.clone());
        self.state.save(&self.cfg.root);
        self.thread(&key).session = Some(id);
    }

    /// The key of the thread of zendo session `id`: an agent session or a fork.
    pub(crate) fn key_of_id(&self, id: usize) -> String {
        if id < SESSIONS { session_key(id) } else { fork_key(id) }
    }

    /// The zendo sessions of this zendo: the agent sessions and their open forks (FORK-3, FORK-18).
    pub(crate) fn zendo_ids(&self) -> Vec<usize> {
        (0..SESSIONS).chain(self.sides.forks().filter_map(|(_, x)| x.fork)).collect()
    }
}

/// `path` as the file system resolves it: the deepest part that is there as the file system follows
/// it, links and `..` in their order, and then `.` and `..` of the rest, which is not there yet, so
/// that a path cannot leave a worktree through them. None when a link on the way leads nowhere: a
/// write through it could make a file anywhere (FORK-10).
pub fn resolved(path: &Path) -> Option<PathBuf> {
    use std::path::Component;
    // A link that leads nowhere is there for `symlink_metadata`, and canonicalize fails on it.
    let base = path.ancestors().find(|a| a.symlink_metadata().is_ok())?;
    let rest = path.strip_prefix(base).map(Path::to_path_buf).unwrap_or_default();
    Some(rest.components().fold(base.canonicalize().ok()?, |mut p, c| {
        match c {
            Component::ParentDir => drop(p.pop()),
            Component::CurDir => {}
            c => p.push(c),
        }
        p
    }))
}

#[cfg(test)]
#[path = "forks_tests.rs"]
mod tests;

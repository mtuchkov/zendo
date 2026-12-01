//! The waiting view in the app (docs/zendo/handoff.md): the parent maps its keys, stops the turn
//! with the agent, marks a turn that did not stop, and starts Claude Code (COMP-3, COMP-7).
use super::*;
use crate::core::hold::{Msg as HoldMsg, Out as HoldOut};
use crate::keys::Pane;

impl App {
    /// A message of the waiting view.
    pub fn hold_msg(&mut self, msg: HoldMsg) {
        let mut late = false;
        for out in crate::core::hold::update(&mut self.hold, msg) {
            match out {
                HoldOut::Cancel(n) => self.link.send(agent::Cmd::Cancel { key: session_key(n) }),
                HoldOut::Late(n) => {
                    let now = self.now.instant;
                    let t = self.threads.entry(&session_key(n));
                    (t.busy, t.thinking, t.dropped) = (None, false, true);
                    t.push(Item::Info("stopped".into()), now);
                    late = true;
                }
                // The queued questions go to the chat input first (HANDOFF-11).
                HoldOut::Start { n, stopped } => {
                    self.queue_to_input(&session_key(n));
                    self.start_cli(n, stopped.then_some(CONTINUE));
                }
            }
        }
        // After the start of Claude Code: this message stays (HANDOFF-6).
        if late {
            self.flash("the turn did not stop within 5 s: Claude Code started anyway");
        }
    }

    /// The waiting view is on the thread `key`.
    pub(crate) fn holds(&self, key: &str) -> bool {
        self.hold.is_some_and(|h| session_key(h.n) == key)
    }

    /// The text of the bottom line of the waiting view (HANDOFF-7, HANDOFF-8).
    pub fn hold_line(&self) -> String {
        if self.hold.is_some_and(|h| h.stopped.is_some()) {
            return "stopping the turn… Claude Code starts when it ends".into();
        }
        let again = self.keys.key(Pane::Chat, "handoff").map(|k| format!(" · {k} again: stop the turn and continue in Claude Code"));
        format!("Claude Code starts when the turn ends{}", again.unwrap_or_default())
    }
}

/// A key in the waiting view: `ctrl-o`, the leave key, the keys of the sessions and the terminal;
/// no other key goes anywhere (HANDOFF-4, HANDOFF-9, HANDOFF-10).
pub(crate) fn key_hold(app: &mut App, k: KeyEvent) {
    if app.keys.get::<crate::keys::ChatAct>(&k) == Some(crate::keys::ChatAct::Handoff) {
        app.did(Pane::Chat, "handoff");
        return app.hold_msg(HoldMsg::Again(app.now.instant));
    }
    if app.keys.get::<crate::keys::SessionAct>(&k) == Some(crate::keys::SessionAct::Leave) {
        app.did(Pane::Session, "leave");
        return app.hold_msg(HoldMsg::Leave);
    }
    let global = app.keys.get::<crate::keys::GlobalAct>(&k);
    if global.is_some_and(|a| a != crate::keys::GlobalAct::TerminalRun && count::session_action(a)) {
        app.hold_msg(HoldMsg::Leave);
        app.on_key(k);
    }
}



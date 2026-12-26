//! After a message, the agent group does what follows from the time and from the state of its
//! children: the light model asks for a due name or title at once; the agent, while it is free,
//! takes the next job in its order (a review, the metadata of a file, a title, a name, a recap);
//! and the board ticks with the sessions as the group knows them (ADR 0008, ADR 0010, WORK-2,
//! WORK-9, NAMES-1, FLOAT-18, BOARD-1). The root gives only what it knows (COMP-3, COMP-7).
use super::{Agent, Msg, Out, board, conversation, said};
use crate::core::agent::background_work as work;
use crate::core::agent::sessions;
use crate::core::shared::At;
use crate::core::shared::agent::{NameOut, NamesOut};
use chrono::{DateTime, Local};

/// What the root knows that the group needs after a message.
#[derive(Debug, Default)]
pub struct Settle {
    /// The float that is open: the time it opened and its text (FLOAT-18).
    pub float: Option<(DateTime<Local>, String)>,
    /// Each agent session with no name yet, and the Claude session that it has (NAMES-1).
    pub unnamed: Vec<(usize, String)>,
    /// No agent runs in this zendo (BOARD-1).
    pub offline: bool,
}

/// The group settles after a message: the light model first, then the job of the agent, then the
/// board. A question through the light model waits neither for the agent nor for the recaps
/// (ADR 0010).
pub(super) fn settle(g: &mut Agent, s: Settle, at: At, out: &mut Vec<Out>) {
    if g.api_ready && !g.title_tick(&s, at, out) {
        g.name_tick(&s, at, out);
    }
    g.job_tick(&s, at, out);
    board::tick(g, s.offline, at, out);
}

/// A question for a name went.
fn name_asked(o: &Out) -> bool {
    matches!(o, Out::Names(NamesOut::Ask { .. }))
}

impl Agent {
    /// The message goes to its child; true when one of its outs is `asked`.
    fn step(&mut self, msg: Msg, at: At, out: &mut Vec<Out>, asked: fn(&Out) -> bool) -> bool {
        let mut outs = Vec::new();
        self.route(msg, at, &mut outs);
        let went = outs.iter().any(asked);
        out.extend(outs);
        went
    }

    /// Ask for the title of the open float, or of a closed float. True when it asked.
    fn title_tick(&mut self, s: &Settle, at: At, out: &mut Vec<Out>) -> bool {
        self.work_turn(work::Msg::TitleTurn(s.float.clone()), at, out)
    }

    /// Ask for the name of the first agent session that is due: it has none, its conversation has
    /// a question and an agent message, as its thread tells, and the names find the question due
    /// (NAMES-1, NAMES-10, NAMES-17). True when it asked.
    fn name_tick(&mut self, s: &Settle, at: At, out: &mut Vec<Out>) -> bool {
        let mut due = Vec::new();
        let ask = conversation::Msg::names_due(s.unnamed.clone());
        for o in self.conversation.update(ask, at) {
            match o {
                conversation::Out::Names(NameOut::Due(sessions)) => due.extend(sessions),
                o => said::conversation_said(self, o, at, out),
            }
        }
        due.into_iter().any(|(n, id, size, busy)| {
            let check = sessions::Msg::name_check(n, id, size, busy, at.instant);
            self.step(Msg::Sessions(check), at, out, name_asked)
        })
    }

    /// While the agent can take a job: when it is idle, a review or the metadata of a file first;
    /// then a title or a name, which does not wait for the turns of the chat; then, when it is
    /// idle, a recap (WORK-2, WORK-9, NAMES-1).
    fn job_tick(&mut self, s: &Settle, at: At, out: &mut Vec<Out>) {
        if !self.takes_job() {
            return;
        }
        let idle = !self.answers();
        if idle && self.work_turn(work::Msg::JobTurn, at, out) {
            return;
        }
        if self.title_tick(s, at, out) || self.name_tick(s, at, out) || !idle {
            return;
        }
        self.route(Msg::Work(work::Msg::next_recap()), at, out);
    }
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;

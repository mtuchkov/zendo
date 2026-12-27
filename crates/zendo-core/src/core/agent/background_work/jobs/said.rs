//! What the jobs tell their parent (COMP-3): the start and the end of a job and the command of the
//! recaps stay in the agent pillar; the rest goes up to the root as base data. What the children of
//! the jobs tell goes up as outs of the jobs (COMP-7), and a command of the recaps as a command of
//! the jobs (COMP-6).
use crate::core::agent::background_work::{meta, recaps, reviews};
use crate::core::shared::agent::JobsOut as Up;

/// A command of a child of the jobs for the runtime, as plain data (COMP-6).
#[derive(Debug)]
pub enum Cmd {
    /// Read the input of the recap of the first file of `candidates` that needs one (WORK-12):
    /// the command of the recaps.
    ReadRecap {
        candidates: Vec<(String, Option<String>)>,
        auto: bool,
    },
}

/// What the jobs tell their parent.
#[derive(Debug)]
pub enum Out {
    /// The turn of the job in the throwaway session `key` ended, and the jobs gave the job back:
    /// the group tells the agent to forget the session.
    Ended { key: String },
    /// The job of the throwaway session `key` started: its prompt `text` goes to the agent, which
    /// the group sends.
    Prompt { key: String, text: String },
    /// A command of the jobs for the runtime, which the parent passes up (COMP-6).
    Do(Cmd),
    /// What goes on to the root.
    Up(Up),
}

/// What the reviews tell goes up as an out of the jobs.
pub(super) fn review_said(o: reviews::Out) -> Out {
    Out::Up(match o {
        reviews::Out::Now => Up::ReviewNow,
        reviews::Out::Hint => Up::ReviewHint,
        reviews::Out::Asked => Up::Waits,
        reviews::Out::Start(rel) => Up::ReviewStart(rel),
        reviews::Out::Flash(text) => Up::Flash(text),
    })
}

/// What the metadata tell goes up as an out of the jobs.
pub(super) fn meta_said(o: meta::Out) -> Out {
    Out::Up(match o {
        meta::Out::Waits => Up::Waits,
        meta::Out::Ask(rel) => Up::MetaAsk(rel),
        meta::Out::Write { rel, text, what } => Up::MetaWrite { rel, text, what },
        meta::Out::Flash(text) => Up::Flash(text),
        meta::Out::Text(rel) => Up::MetaAnswered { rel },
    })
}

/// What the recaps tell goes up, and their command goes up as a command of the jobs.
pub(super) fn recap_said(o: recaps::Out) -> Out {
    Out::Up(match o {
        recaps::Out::Asked => Up::RecapAsked,
        recaps::Out::Auto => Up::RecapAuto,
        recaps::Out::Do(recaps::Cmd::Input { candidates, auto }) => {
            return Out::Do(Cmd::ReadRecap { candidates, auto });
        }
        recaps::Out::Start { input, auto } => Up::RecapStart { input, auto },
        recaps::Out::Keep {
            rel,
            text,
            of_hash,
            of_text,
            auto,
        } => Up::RecapKeep {
            rel,
            text,
            of_hash,
            of_text,
            auto,
        },
        recaps::Out::Flash(text) => Up::RecapFlash(text),
    })
}

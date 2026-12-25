//! What the children of the jobs tell goes up as outs of the jobs (COMP-7), and a command of the
//! recaps as a command of the jobs (COMP-6).
use super::{Cmd, Out};
use crate::core::agent::background_work::{meta, recaps, reviews};

/// What the reviews tell goes up as an out of the jobs.
pub(super) fn review_said(o: reviews::Out) -> Out {
    match o {
        reviews::Out::Now => Out::ReviewNow,
        reviews::Out::Hint => Out::ReviewHint,
        reviews::Out::Asked => Out::Waits,
        reviews::Out::Start(rel) => Out::ReviewStart(rel),
        reviews::Out::Flash(text) => Out::Flash(text),
    }
}

/// What the metadata tell goes up as an out of the jobs.
pub(super) fn meta_said(o: meta::Out) -> Out {
    match o {
        meta::Out::Waits => Out::Waits,
        meta::Out::Ask(rel) => Out::MetaAsk(rel),
        meta::Out::Write { rel, text, what } => Out::MetaWrite { rel, text, what },
        meta::Out::Flash(text) => Out::Flash(text),
        meta::Out::Text(rel) => Out::MetaAnswered { rel },
    }
}

/// What the recaps tell goes up, and their command goes up as a command of the jobs.
pub(super) fn recap_said(o: recaps::Out) -> Out {
    match o {
        recaps::Out::Asked => Out::RecapAsked,
        recaps::Out::Auto => Out::RecapAuto,
        recaps::Out::Do(recaps::Cmd::Input { candidates, auto }) => {
            Out::Do(Cmd::ReadRecap { candidates, auto })
        }
        recaps::Out::Start { input, auto } => Out::RecapStart { input, auto },
        recaps::Out::Keep {
            rel,
            text,
            of_hash,
            of_text,
            auto,
        } => Out::RecapKeep {
            rel,
            text,
            of_hash,
            of_text,
            auto,
        },
        recaps::Out::Flash(text) => Out::RecapFlash(text),
    }
}

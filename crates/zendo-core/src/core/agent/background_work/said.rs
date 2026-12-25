//! What the jobs, the titles and the background processes tell, as the outs of the background work
//! (COMP-3): plain data, but the outs of the jobs and of the titles, which go on to the root.
use super::Out;
use super::background::{self, Out as BgOut};
use super::{jobs, titles};

/// What the jobs tell: the prompt of a job and the read of the input of a recap go to the agent
/// group; a job that went also tells the agent to forget its session; the rest goes to the root.
pub(super) fn jobs_said(o: jobs::Out) -> Vec<Out> {
    match o {
        jobs::Out::Prompt { key, text } => vec![Out::Prompt { key, text }],
        jobs::Out::Do(jobs::Cmd::ReadRecap { candidates, auto }) => {
            vec![Out::ReadRecap { candidates, auto }]
        }
        jobs::Out::Ended { key } => vec![
            Out::Forget(key.clone()),
            Out::Jobs(jobs::Out::Ended { key }),
        ],
        o => vec![Out::Jobs(o)],
    }
}

/// What the background processes tell: a line of a thread, the failure of the log and a stop go to
/// the agent group; the rest goes to the root.
pub(super) fn background_said(o: BgOut) -> Out {
    match o {
        BgOut::LogFailed(failure) => Out::LogFailed(failure),
        BgOut::Info { key, text } => Out::Info { key, text },
        BgOut::Do(background::Cmd::Stop { pgid, force, label }) => Out::Stop { pgid, force, label },
        BgOut::Place(groups) => Out::Place(groups),
        BgOut::Flash(text) => Out::Flash(text),
        BgOut::MayQuit(may) => Out::MayQuit(may),
        BgOut::Quit => Out::QuitNow,
    }
}

/// A question for a title went, or the question that the titles took had no float any more.
pub(super) fn title_asked(o: &Out) -> bool {
    matches!(
        o,
        Out::Titles(titles::Out::AskFloat(_) | titles::Out::Ask { .. } | titles::Out::Gone)
    )
}

/// A review or the question for the metadata of a file started.
pub(super) fn job_started(o: &jobs::Out) -> bool {
    matches!(o, jobs::Out::ReviewStart(_) | jobs::Out::MetaAsk(_))
}

/// The outs of a turn, with `Out::Took` after them where one of them is `asked`.
pub(super) fn took(mut outs: Vec<Out>, asked: fn(&Out) -> bool) -> Vec<Out> {
    if outs.iter().any(asked) {
        outs.push(Out::Took);
    }
    outs
}

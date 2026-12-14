//! The review on request in the app: the parent saves the file, starts the agent and sends the
//! prompt of the reviews component (COMP-3, COMP-7).
use super::{App, Cmd, Mode, RECAP_PREFIX, RecapJob, state};
use crate::core::reviews::{Msg as ReviewMsg, Out as ReviewOut, REVIEW_PROMPT};
pub use crate::core::reviews::{REVIEW_CHORD, REVIEW_LINES, Review, Reviews, parse_review};

/// `ctrl-r`, or the review key of the keymap: the first press waits for the second; the
/// second asks for the review.
pub fn review_key(app: &mut App, cmds: &mut crate::core::app::Commands) {
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(ReviewMsg::Key(
            app.now.instant,
        ))),
    );
}

/// Ask Claude to review the open file now.
fn review_now(app: &mut App, cmds: &mut crate::core::app::Commands) {
    let Some(path) =
        crate::core::app::info::active_doc(app, crate::core::app::Pass::Front).cloned()
    else {
        return;
    };
    if app.cfg.offline {
        return crate::core::app::info::flash(
            app,
            format!(
                "offline: start zendo without --offline to use {}",
                crate::core::app::info::names(app).agent
            ),
        );
    }
    if app.docs.writer().mode() == Mode::Write && app.docs.writer().editor().dirty {
        crate::core::app::files::save(app, cmds);
    }
    let rel = crate::core::app::info::rel(app, &path);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(ReviewMsg::Ask(rel))),
    );
    crate::core::app::info::flash(
        app,
        format!(
            "{} reads the file for confusing lines",
            crate::core::app::info::names(app).agent
        ),
    );
}

/// The review of a file, while it is the open file.
pub fn review_of<'a>(app: &'a App, rel: &str) -> Option<&'a Review> {
    app.agent
        .jobs()
        .reviews()
        .shown()
        .as_ref()
        .filter(|r| r.rel == rel)
}

/// The user opened another file: the review goes.
pub fn drop_old_review(app: &mut App, cmds: &mut crate::core::app::Commands) {
    let here = app
        .docs
        .library_view()
        .current
        .map(std::path::PathBuf::as_path)
        .map(|p| crate::core::app::info::rel(app, p));
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Reviews(ReviewMsg::Here(here))),
    );
}

/// The review of `rel` starts: the agent gets the file with line numbers. True also when the text
/// What the reviews tell the root: ask now, hint, start the agent, start a review (COMP-3). True
/// when a review started.
pub(crate) fn reviews_said(
    app: &mut App,
    cmds: &mut crate::core::app::Commands,
    out: ReviewOut,
) -> bool {
    match out {
        ReviewOut::Now => review_now(app, cmds),
        ReviewOut::Hint => {
            let pane = if app.docs.writer().mode() == crate::core::app::Mode::Write {
                crate::keys::Pane::Write
            } else {
                crate::keys::Pane::Read
            };
            if let Some(k) = app.keys.key(pane, "review") {
                crate::core::app::info::flash(
                    app,
                    format!(
                        "{k} again: {} marks the confusing lines",
                        crate::core::app::info::names(app).agent
                    ),
                );
            }
        }
        ReviewOut::Asked => crate::core::app::chat::ensure_agent(app, cmds),
        ReviewOut::Start(rel) => return start_review(app, cmds, rel),
        ReviewOut::Flash(text) => crate::core::app::info::flash(app, text),
    }
    false
}

/// is gone: the review does not wait.
fn start_review(app: &mut App, cmds: &mut crate::core::app::Commands, rel: String) -> bool {
    // The text of the model: the review is of a document that was open in this run.
    let Some(text) = app
        .docs
        .body_of(&app.cfg.root.join(&rel))
        .map(str::to_string)
    else {
        return true;
    };
    let numbered: String = text
        .lines()
        .enumerate()
        .map(|(i, l)| format!("{:>4}| {l}\n", i + 1))
        .collect();
    let prompt =
        format!("{REVIEW_PROMPT}File: {rel}\n--- the file, with line numbers ---\n{numbered}");
    let key = format!("{RECAP_PREFIX}review {rel}");
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Start(Box::new(RecapJob {
            rel,
            hash: state::hash(&text),
            text,
            buf: String::new(),
            auto: false,
            failed: None,
            meta: None,
            review: true,
            name: None,
            title: None,
        }))),
    );
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(Cmd::Prompt {
            key,
            known: None,
            text: prompt,
            attach: vec![],
            reads: vec![],
        })),
    );
    true
}

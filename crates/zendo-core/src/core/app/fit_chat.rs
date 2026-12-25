//! The fit of the chat transcript (MODEL-7, VIEW-4, PANES-51): the laid rows of the thread of the
//! chat follow the width of the pane, a part of its guessed items is counted, and the view of the
//! pane lays the items of its window and of a screen around it, keeps its cursor on its text and
//! freezes its rows while it has the keys. The session view that waits for a turn shows the end of
//! the same thread at its own width (HANDOFF-1).
use super::{App, Focus, Pass};
use crate::core::agent::TranscriptMsg;
use crate::core::agent::{around, settles};
use crate::core::app::ViewMsg;
use crate::core::app::{after, info};
use crate::core::ui::{ScreenLayout, cli};
use crate::core::{agent, ui};

/// What the chat of the screen shows: the transcript in the chat pane, `width` by `height`, or the
/// end of the thread in the session view that waits, `height` rows of `width`.
enum Shows {
    Pane { width: usize, height: usize },
    Tail { width: usize, height: usize },
}

fn shows(app: &App, lay: &ScreenLayout) -> Option<Shows> {
    if let Some(body) = lay
        .pane(Focus::Claude)
        .and_then(|area| ui::chat_places(app, area).rows.map(|rows| rows.body))
    {
        return Some(Shows::Pane {
            width: usize::from(body.width),
            height: usize::from(body.height),
        });
    }
    let tail = cli::hold_rows(lay.area);
    matches!(lay.base, ui::Base::Hold).then(|| Shows::Tail {
        width: usize::from(tail.width),
        height: usize::from(tail.height),
    })
}

/// The rows of the transcript in the chat pane, while the pane shows it.
pub(in crate::core) fn pane_height(app: &App) -> Option<usize> {
    match shows(app, &ui::layout(app, Pass::Front)) {
        Some(Shows::Pane { height, .. }) => Some(height),
        _ => None,
    }
}

fn transcript(app: &mut App, msg: TranscriptMsg) {
    app.agent.update(agent::Msg::Transcript(msg), app.now);
}

fn view(app: &mut App, msg: agent::Msg) {
    app.agent.update(msg, app.now);
}

/// The fit of the transcript of the screen `lay`: a cycle of its thread at the width of the pane,
/// which counts a part of its guesses, and the fit of the view.
pub(super) fn fit_chat(app: &mut App, pass: Pass, lay: &ScreenLayout) {
    let key = info::key(app);
    match shows(app, lay) {
        Some(Shows::Pane { width, height }) => {
            let hold = ui::transcript_holds(app);
            view(app, agent::Msg::view_before_fit(hold));
            transcript(
                app,
                TranscriptMsg::Fit {
                    key: key.clone(),
                    width,
                },
            );
            fit_view(app, pass, &key, (width, height), hold);
        }
        Some(Shows::Tail { width, height }) => {
            view(app, agent::Msg::view_away());
            transcript(
                app,
                TranscriptMsg::Fit {
                    key: key.clone(),
                    width,
                },
            );
            lay_after(app, pass, Shows::Tail { width, height });
            settle_tail(app, &key, height);
        }
        // The rows that come while the pane shows no transcript have no reader (PANES-66).
        None => view(app, agent::Msg::view_away()),
    }
}

/// The rows after the items of the thread that `shows` shows are laid with no theme, at its width
/// (MODEL-7): the model of the view holds them, and the draw fills their places (VIEW-8).
fn lay_after(app: &mut App, pass: Pass, shows: Shows) {
    match shows {
        Shows::Pane { width, .. } => {
            let rows = after::transcript_after(app, pass, width);
            let names = after::key_names(app, &rows);
            view(app, agent::Msg::View(ViewMsg::After { rows, names }));
        }
        Shows::Tail { width, .. } => view(
            app,
            agent::Msg::View(ViewMsg::Tail(after::thread_after(app, pass, width))),
        ),
    }
}

/// The view of the chat pane follows the rows of the thread `key`, `w` wide, in a view of `h`
/// rows: it lays the items of its window.
fn fit_view(app: &mut App, pass: Pass, key: &str, (w, h): (usize, usize), hold: bool) {
    lay_after(
        app,
        pass,
        Shows::Pane {
            width: w,
            height: h,
        },
    );
    view(
        app,
        agent::Msg::view_fit(key.to_string(), (w, h), hold, app.now),
    );
}

/// The items of the last `h` rows of the thread `key` are laid, until no row moves.
fn settle_tail(app: &mut App, key: &str, h: usize) {
    for _ in 0..settles(h) {
        let Some(laid) = app.agent.threads().get(key).map(|t| t.laid()) else {
            return;
        };
        let (moves, n) = (laid.moves(), laid.rows());
        transcript(
            app,
            TranscriptMsg::Settle {
                key: key.to_string(),
                rows: n.saturating_sub(h)..n,
            },
        );
        if app
            .agent
            .threads()
            .get(key)
            .is_none_or(|t| t.laid().moves() == moves)
        {
            return;
        }
    }
}

/// The items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a screen
/// around it are laid, and the sums follow their counts, until no row moves. The window is the one
/// that the draw shows, of the same rows (LAYOUT-3). The view keeps its state: the next fit
/// corrects it (PANES-58, PANES-60).
fn settle_window(app: &mut App, key: &str, (w, h): (usize, usize)) {
    for _ in 0..settles(h) {
        let Some(laid) = app.agent.threads().get(key).map(|t| t.laid()) else {
            return;
        };
        let view = app.agent.view();
        let (moves, start) = (
            laid.moves(),
            view.start_rows(
                &view.drawn((key, w), false, app.agent.threads(), app.now).0,
                h,
                false,
            ),
        );
        transcript(
            app,
            TranscriptMsg::Settle {
                key: key.to_string(),
                rows: around(start, h),
            },
        );
        if app
            .agent
            .threads()
            .get(key)
            .is_none_or(|t| t.laid().moves() == moves)
        {
            return;
        }
    }
}

/// The thread `key` has rows at the width `width`, or has none: a thread that the message made, or
/// that showed at no width yet, gets its rows with a fit.
fn laid_at(app: &App, key: &str, width: usize) -> bool {
    app.agent
        .threads()
        .get(key)
        .is_none_or(|t| t.laid().width() == width)
}

/// The cycle of the thread that the chat shows before a draw after events that left the layout as
/// it was and so skipped the fit (MODEL-7, review W52X-9): the items of its window that the
/// events changed or added are laid, with no count of the guesses, so that a burst of events
/// costs one layout of its window and no count. Below frozen rows, and in a thread with no rows at the width of the pane, the thread
/// lays its last item and counts a part of its guesses, as a fit does: the rows that wait below
/// frozen rows show their number (PANES-53).
pub(in crate::core) fn fit_shown(app: &mut App) {
    if !app.sized {
        return;
    }
    let lay = ui::layout(app, Pass::Front);
    let key = info::key(app);
    match shows(app, &lay) {
        Some(Shows::Pane { width, height }) => {
            let hold = ui::transcript_holds(app);
            if hold || !laid_at(app, &key, width) {
                transcript(
                    app,
                    TranscriptMsg::Fit {
                        key: key.clone(),
                        width,
                    },
                );
            }
            lay_after(app, Pass::Screen, Shows::Pane { width, height });
            if !hold {
                settle_window(app, &key, (width, height));
            }
        }
        Some(Shows::Tail { width, height }) => {
            view(app, agent::Msg::view_away());
            if !laid_at(app, &key, width) {
                transcript(
                    app,
                    TranscriptMsg::Fit {
                        key: key.clone(),
                        width,
                    },
                );
            }
            lay_after(app, Pass::Screen, Shows::Tail { width, height });
            settle_tail(app, &key, height);
        }
        None => view(app, agent::Msg::view_away()),
    }
}

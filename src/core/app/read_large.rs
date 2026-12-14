//! Read mode of a large document (A6b draft, stage 3a): a file longer than the budget of the
//! windows of a document opens from them, not read whole. The keys that move (down, up, a page,
//! the top, the end, the wheel) move the view over the line index and ask the owner of the
//! windows for the lines of the new view, which it reads off the loop: a key never waits for the
//! disk. The actions that need the whole text are refused with a line that says why; write mode
//! edits over the windows (`write_large`, DOC-32).
use crate::core::app::{App, Commands, FilesMsg, Mode, Pass};
use crate::core::docs::large::{self, Move};
use crate::keys::ReadAct;
use std::path::PathBuf;

fn send(app: &mut App, cmds: &mut Commands, msg: large::Msg) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Large(msg));
}

/// The lines of the read view of the note pane.
pub(crate) fn height(app: &App) -> usize {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    usize::from(crate::core::ui::read_area(app, area).1.height)
}

/// Why the actions that need the whole text do not run on a large document of the budget `budget`.
fn refused(budget: u64) -> String {
    let size = if budget >= 1 << 20 {
        format!("{} MB", budget >> 20)
    } else {
        format!("{} KB", budget >> 10)
    };
    format!("the file is larger than {size}: zendo shows it from the disk")
}

/// The answer of the open `ticket` of `path`, a file longer than `budget`: it shows from the
/// windows of its owner, with no text in the library; the actions that need the whole text are
/// refused.
pub(crate) fn opened(app: &mut App, cmds: &mut Commands, ticket: u64, path: PathBuf, budget: u64) {
    // A late answer of an earlier ticket of the open: the open of now still waits.
    if !crate::core::app::files_open::document_opened(app, cmds, ticket, path.clone(), None, None) {
        return;
    }
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Files(FilesMsg::Refused {
            path: path.clone(),
            why: refused(budget),
        }),
    );
    let shape = crate::text::windows::Shape {
        budget,
        margin: crate::text::windows::MARGIN,
    };
    let height = height(app);
    send(
        app,
        cmds,
        large::Msg::View {
            path,
            shape,
            height,
        },
    );
}

/// The read view of a large document takes the keys of the note pane.
fn shows(app: &App) -> bool {
    app.docs.large_view().is_some()
        && app.docs.writer().mode() != Mode::Write
        && app.docs.library_view().peek.is_none()
}

/// A key of read mode on a large document: true when it is done. The moves go to the view; an
/// action that needs the whole text says why it does not run; the others go on as on a note.
pub(crate) fn key(app: &mut App, cmds: &mut Commands, act: ReadAct, page: isize) -> bool {
    if !shows(app) {
        return false;
    }
    let by = match act {
        ReadAct::Down => Move::Lines(1),
        ReadAct::Up => Move::Lines(-1),
        ReadAct::PageDown => Move::Lines(page),
        ReadAct::PageUp => Move::Lines(-page),
        ReadAct::Top => Move::Home,
        ReadAct::Bottom => Move::End,
        act if needs_text(act) => {
            let why = app
                .docs
                .library_view()
                .refused
                .unwrap_or_default()
                .to_string();
            crate::core::app::info::flash(
                app,
                format!("{} does not work here: {why}", act.name().replace('_', " ")),
            );
            return true;
        }
        _ => return false,
    };
    by_hand(app, cmds);
    let height = height(app);
    send(app, cmds, large::Msg::Move { by, height });
    crate::core::app::work::interact(app, cmds, 1);
    true
}

/// The actions of read mode that need the whole text of the document, or a cursor in its rows.
fn needs_text(act: ReadAct) -> bool {
    use ReadAct::*;
    matches!(
        act,
        Left | Right
            | Select
            | SelectDown
            | SelectUp
            | SelectLeft
            | SelectRight
            | SelectWordLeft
            | SelectWordRight
            | Copy
            | Ask
            | AddToChat
            | Say
            | Split
            | ToSpec
            | Recap
            | Review
            | PeekMain
            | PeekDisk
            | Delta
    )
}

/// A turn of the wheel over the note pane: true when the view of a large document took it.
pub(crate) fn wheel(app: &mut App, cmds: &mut Commands, up: bool, n: usize) -> bool {
    if !shows(app) {
        return false;
    }
    by_hand(app, cmds);
    let height = height(app);
    send(
        app,
        cmds,
        large::Msg::Move {
            by: Move::Wheel { up, n },
            height,
        },
    );
    crate::core::app::work::interact(app, cmds, 1);
    true
}

/// The user moves the view of the large document that shows, or edits it: the place of an open
/// of that document that waits for its scan goes, so that the scan leaves the view where the user
/// put it (A6W-140). The place of an open of another document stays for that document.
pub(crate) fn by_hand(app: &mut App, cmds: &mut Commands) {
    crate::core::app::docs_calls::files(app, cmds, FilesMsg::ByHand);
}

/// After each message: the view of a large document that is no longer the current document
/// closes with its owner; else it keeps in the screen and in the document.
pub(crate) fn fit(app: &mut App, cmds: &mut Commands) {
    if app.docs.large().shown().is_none() {
        return;
    }
    if app.docs.large_view().is_none() {
        return send(app, cmds, large::Msg::Hide);
    }
    let height = height(app);
    let missed = app
        .docs
        .large_view()
        .and_then(crate::core::docs::large::View::missed);
    send(app, cmds, large::Msg::Fit { height });
    // A line past the end that a later scan counted: the view went there, and the words that the
    // file has no such line go (A6W-120).
    if let Some(line) = missed.filter(|_| {
        app.docs
            .large_view()
            .is_some_and(|view| view.missed().is_none())
    }) {
        crate::core::app::files_open::unsay_no_line(app, line);
    }
    // The place of the open goes to the view once the scan of the open counted the lines (A6W-92).
    if lines(app).is_some() {
        crate::core::app::files_open::place_when_open(app, cmds);
    }
}

/// The lines of the large document that the note pane shows, once a scan that started after its
/// last open counted them (A6W-120).
pub(crate) fn lines(app: &App) -> Option<usize> {
    let view = app.docs.large_view()?;
    app.docs.large().get(view.doc())?.counted()
}

/// An open of `path` is asked: when the note pane shows it as a large document, its file is
/// scanned again now, and the place of the open waits for that scan, not for an older one: a line
/// that the file got since is not said to be past the end (A6W-120).
pub(crate) fn opens(app: &mut App, cmds: &mut Commands, path: &std::path::Path) {
    if let Some(doc) = app
        .docs
        .large_view()
        .filter(|view| view.path() == path)
        .map(crate::core::docs::large::View::doc)
    {
        send(app, cmds, large::Msg::Reopen(doc));
    }
}

/// The view of the large document that the note pane shows goes to the line `row`, from the line
/// `top` when the place names it (A6W-92); the owner reads the lines of that place off the loop.
pub(crate) fn to(app: &mut App, cmds: &mut Commands, top: Option<usize>, row: usize) {
    let height = height(app);
    send(
        app,
        cmds,
        large::Msg::Move {
            by: Move::To { top, row },
            height,
        },
    );
}

/// A look at the disk saw a change of the notes or of the open document: the large document that
/// shows is scanned again (A6W-31). The look comes at most about once a second, so the watch
/// asks at most one scan for each interval (A6W-51).
pub(crate) fn touched(app: &mut App, cmds: &mut Commands) {
    if let Some(doc) = app
        .docs
        .large_view()
        .map(crate::core::docs::large::View::doc)
    {
        send(app, cmds, large::Msg::Touched(doc));
    }
}

#[cfg(test)]
#[path = "read_large_tests.rs"]
mod tests;

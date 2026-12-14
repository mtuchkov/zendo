//! Write mode of a large document (A6b stage 5b, DOC-32): `i` or enter starts it over the windows
//! of the document; the keys edit the lines of the view and the edits go into its draft (DOC-27).
//! The save, the autosave, esc, the quit and the open of another document send the draft off the
//! loop (DOC-31). A save that wrote the file scans it again; a save that met a change of the file
//! keeps the edits, not saved, and tells the user: the old file is gone, and zendo cannot make the
//! text of the edits over the file on the disk, so it asks no question with a choice of the two
//! texts. Esc twice drops such edits; the quit leaves without them the second time (A6W-102,
//! WRITE-7). A backup that waits shows its question with the bytes and the hashes of the two files
//! (WRITE-26, A6W-110).
use super::{App, Cmd, Commands, Duration, Focus, Instant, KeyEvent, PathBuf, Task};
use crate::core::docs::large::{self, Edit, Move, News, Saved, Step, Waiting};
use crate::keys::WriteAct;

fn send(app: &mut App, cmds: &mut Commands, step: Step) {
    let height = crate::core::app::read::large::height(app);
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Large(large::Msg::Write { step, height }),
    );
}

/// Write mode is on in the large document of the note pane.
pub(crate) fn writes(app: &App) -> bool {
    app.docs.large_view().is_some() && app.docs.large().writes()
}

/// `i` or enter: write mode on the large document of the note pane, if it shows one; true then.
pub(crate) fn start(app: &mut App, cmds: &mut Commands) -> bool {
    if app.docs.large_view().is_none() || app.docs.library_view().peek.is_some() {
        return false;
    }
    send(app, cmds, Step::Start);
    app.focus = Focus::Note;
    true
}

/// A key of write mode on a large document: true when it took the key.
pub(crate) fn key(app: &mut App, cmds: &mut Commands, k: &KeyEvent, act: Option<WriteAct>) -> bool {
    if !writes(app) {
        return false;
    }
    let page = crate::core::app::read::large::height(app)
        .saturating_sub(2)
        .max(1) as isize;
    let edit = match act {
        Some(WriteAct::Done) => return done(app, cmds),
        Some(WriteAct::Up) => return moved(app, cmds, -1),
        Some(WriteAct::Down) => return moved(app, cmds, 1),
        Some(WriteAct::PageUp) => return moved(app, cmds, -page),
        Some(WriteAct::PageDown) => return moved(app, cmds, page),
        Some(WriteAct::ToggleTree) => {
            crate::core::app::modes::toggle_tree(app, cmds);
            return true;
        }
        Some(WriteAct::Chat) => {
            send(app, cmds, Step::Save);
            crate::core::app::chat::toggle_chat(app, cmds);
            return true;
        }
        Some(act) => match edit_of(act) {
            Some(edit) => edit,
            None => return refuse(app, act),
        },
        None => match crate::keys::typed(k) {
            Some(c) => Edit::Type(c),
            None => return true,
        },
    };
    crate::core::app::read::large::by_hand(app, cmds);
    send(app, cmds, Step::Edit(edit));
    if !matches!(edit, Edit::Left | Edit::Right | Edit::Home | Edit::End) {
        app.wakes.large_edited = Some(app.now.instant);
    }
    crate::core::app::work::interact(app, cmds, 1);
    true
}

/// The edit of an action of the keymap; none for an action that write mode of a large document
/// does not have.
fn edit_of(act: WriteAct) -> Option<Edit> {
    Some(match act {
        WriteAct::Left => Edit::Left,
        WriteAct::Right => Edit::Right,
        WriteAct::Home => Edit::Home,
        WriteAct::End => Edit::End,
        WriteAct::Newline => Edit::Newline,
        WriteAct::Backspace => Edit::Backspace,
        WriteAct::Delete => Edit::Delete,
        WriteAct::Undo => Edit::Undo,
        WriteAct::Redo => Edit::Redo,
        _ => return None,
    })
}

/// An action that needs the whole text, a selection or the editor of notes says why it does not
/// run.
fn refuse(app: &mut App, act: WriteAct) -> bool {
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
    true
}

/// The cursor `by` lines down, up when negative.
fn moved(app: &mut App, cmds: &mut Commands, by: isize) -> bool {
    crate::core::app::read::large::by_hand(app, cmds);
    let height = crate::core::app::read::large::height(app);
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::Large(large::Msg::Move {
            by: Move::Lines(by),
            height,
        }),
    );
    crate::core::app::work::interact(app, cmds, 1);
    true
}

/// Edits that cannot be saved over the file on the disk (A6W-102).
fn stuck(app: &App) -> bool {
    app.docs
        .large()
        .writing()
        .is_some_and(|writing| writing.conflict() && writing.draft().edits().edited())
}

/// Esc: the edits go to the save and read mode shows them. Edits that cannot be saved stay, and
/// esc says so; a second esc drops them.
fn done(app: &mut App, cmds: &mut Commands) -> bool {
    if stuck(app)
        && !app
            .docs
            .large()
            .writing()
            .is_some_and(|writing| writing.warned())
    {
        send(app, cmds, Step::Warn);
        crate::core::app::info::flash(
            app,
            format!(
                "{}: {}",
                shown_name(app),
                crate::core::docs::large::CONFLICT
            ),
        );
        return true;
    }
    send(app, cmds, if stuck(app) { Step::Drop } else { Step::Save });
    send(app, cmds, Step::Stop);
    true
}

/// The quit: the edits of a large document go to the save, and the exit waits for it (WRITE-7).
/// False when zendo stays open: edits in no file keep it open once, and the status line names
/// the file and why; the second quit leaves without them (WRITE-34, A6W-180, A6W-191).
pub(crate) fn quit(app: &mut App, cmds: &mut Commands) -> bool {
    let Some(writing) = app.docs.large().writing() else {
        return true;
    };
    let warned = writing.warned();
    if let Some(why) = in_no_file(app) {
        if warned {
            return true;
        }
        // A save that failed gets one more try, which the exit waits for (WRITE-7, A6W-202).
        if app
            .docs
            .large()
            .shown_owner()
            .is_some_and(crate::core::docs::large::Large::retries)
        {
            send(app, cmds, Step::Save);
            return true;
        }
        send(app, cmds, Step::Warn);
        crate::core::app::info::flash(
            app,
            format!(
                "{}: the edits are in no file: {why}; quit again to leave without them",
                shown_name(app)
            ),
        );
        return false;
    }
    send(app, cmds, Step::Save);
    true
}

/// Why the edits of the large document of the note pane are in no file, when they are (WRITE-34).
fn in_no_file(app: &App) -> Option<&'static str> {
    app.docs
        .large()
        .shown_owner()
        .and_then(crate::core::docs::large::Large::in_no_file)
}

/// The name of the file of the large document of the note pane.
fn shown_name(app: &App) -> String {
    app.docs
        .large_view()
        .and_then(|view| view.path().file_name())
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The time of the autosave of the edits of a large document, `after` the last edit: none while
/// no change waits for it (WRITE-9).
pub(crate) fn autosave_at(app: &App, after: Duration) -> Option<Instant> {
    let waits = app
        .docs
        .large()
        .writing()
        .is_some_and(|writing| writing.changed_since_save() && !writing.saving());
    app.wakes
        .large_edited
        .filter(|_| waits)
        .map(|at| at + after)
}

/// The autosave once the edits paused for `after`.
pub(crate) fn autosave(app: &mut App, cmds: &mut Commands, after: Duration) {
    if autosave_at(app, after).is_some_and(|at| at <= app.now.instant) {
        send(app, cmds, Step::Save);
    }
}

/// What the large documents tell through the docs group: a command and a cancel go to the runtime
/// after the commands of the root, words to the status line (COMP-3, TICKET-7).
pub(crate) fn told(app: &mut App, cmds: &mut Commands, out: large::Out) {
    match out {
        large::Out::Do(cmd) => cmds.files.push(Cmd::Large(cmd)),
        large::Out::Cancel { doc, part, ticket } => {
            cmds.files.push(Cmd::Cancel(Task::Large(doc, part), ticket))
        }
        large::Out::Flash(words) => crate::core::app::info::flash(app, words),
    }
}

/// An answer of the runtime for a large document; a save that did not write tells why. A save that
/// a quit waits for and that did not write keeps zendo open once (WRITE-7).
pub(crate) fn answer(app: &mut App, cmds: &mut Commands, msg: News) {
    let told = match &msg {
        News::Saved { path, answer, .. } => Some((
            path.clone(),
            answer
                .as_ref()
                .map(|saved| matches!(saved, Saved::Written(_)))
                .map_err(String::clone),
            waiting(answer),
        )),
        _ => None,
    };
    let (was, drops) = (in_no_file(app).is_some(), app.docs.large().drops());
    crate::core::app::files_apply::docs_msg(
        app,
        cmds,
        crate::core::docs::Msg::News(crate::core::docs::News::Large(msg)),
    );
    let said = told.and_then(|told| saved_words(app, cmds, told));
    // An answer that leaves the edits in no file says so: a scan that makes them a conflict, a
    // scan after a save that fails (A6W-102, A6W-132, A6W-190).
    let lost = (!was)
        .then(|| in_no_file(app))
        .flatten()
        .map(|why| format!("{}: the edits are in no file: {why}", shown_name(app)));
    let words = said.or(lost);
    if let Some(words) = &words {
        crate::core::app::info::flash(app, words.clone());
    }
    // A quit that waited for the answer stays once; the second quit leaves (WRITE-7, WRITE-34).
    if app.quit && (words.is_some() || app.docs.large().drops() > drops) {
        app.quit = false;
        send(app, cmds, Step::Warn);
        app.status.update(
            crate::core::status::Msg::Append(
                "zendo stays open: quit again to leave without the edits".into(),
            ),
            app.now.instant,
        );
    }
}

/// The words of a save that did not write; a backup that waits shows its question.
fn saved_words(
    app: &mut App,
    cmds: &mut Commands,
    (path, written, waits): (PathBuf, Result<bool, String>, Option<Waiting>),
) -> Option<String> {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    Some(match (written, waits) {
        (Ok(true), _) => return None,
        (_, Some(waiting)) => {
            backup_waits(app, cmds, &waiting);
            format!("{name}: not saved: {name}~~ waits for the choice of the version that stays")
        }
        (Ok(false), None) => format!("{name}: {}", crate::core::docs::large::CONFLICT),
        (Err(error), None) => format!("{name}: not saved: {error}"),
    })
}

/// The backup of a save waits: its question shows with the bytes and the hashes of the two files
/// (WRITE-26, A6W-110).
fn backup_waits(app: &mut App, cmds: &mut Commands, waiting: &Waiting) {
    crate::core::app::conflict::backup_found(app, cmds, waiting.path.clone(), waiting.found());
}

fn waiting(answer: &Result<Saved, String>) -> Option<Waiting> {
    if let Ok(Saved::Waits(waiting)) = answer {
        Some(waiting.clone())
    } else {
        None
    }
}

#[cfg(test)]
#[path = "write_large_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "write_large_props_tests.rs"]
mod props;

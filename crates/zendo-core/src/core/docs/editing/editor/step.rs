//! The update of the editors of the writer: the edits of the text, the moves of the cursor, the
//! shared edits of the rich editors, and the life of the editors: the mode, the document, the float
//! and the saves.
use super::edits::{retitle, rich};
use super::{Cmd, Float, Key, Mode, Msg, News, Out, Pass, Writer, read};
use crate::core::shared::{AfterWrite, At, wrap};
use crate::text::edit;
use crate::text::editor::Editor;
use std::iter;

/// The active editor of the writer after the message, at the time `at` of the message of the root
/// (MSG-3): a touch takes its instant, a save and a float its local time, a typed date its day.
pub fn update(writer: &mut Writer, msg: Msg, at: At) -> Vec<Out> {
    let msg = match msg {
        Msg::Screen(msg) => return writer.on_screen(|writer| update(writer, *msg, at)),
        Msg::StartOn { .. } | Msg::StartHeld => return start(writer, msg, at),
        Msg::Read(msg) => return read::update(writer, (*msg).into(), at.instant),
        Msg::AfterWrite(step) => return after_write(writer, step, at),
        Msg::Leave => return front_writes(writer, Out::Leave),
        Msg::SaveWriting => return front_writes(writer, Out::Save),
        Msg::SaveDirty if writer.save_in(Pass::Front).dirty => {
            return front_writes(writer, Out::Save);
        }
        Msg::SaveDirty => return Vec::new(),
        Msg::Behind => return behind(writer, at),
        Msg::Finish => return front_writes(writer, Out::Finish),
        msg => msg,
    };
    let mut outs = match shared(writer.editor_mut(), msg) {
        Ok(out) => out,
        Err(msg) => edits(writer, msg, at),
    };
    // The cursor left the empty line that a line end made: the line goes (TEXT-27).
    if writer.editor_mut().leave_made_line() && !outs.iter().any(|o| matches!(o, Out::Edited)) {
        outs.push(Out::Edited);
    }
    outs
}

/// The edits of the text, the moves of the cursor and the life of the editors.
fn edits(writer: &mut Writer, msg: Msg, at: At) -> Vec<Out> {
    // A new note and a file of prose are prose; a file of code is code (TEXT-15).
    let prose = writer.path_in(Pass::Front).is_none_or(|p| wrap::prose(p));
    let edited = match edit(writer.editor_mut(), msg, prose, at) {
        Ok(edited) => edited,
        Err(other) => {
            life(writer, other, at);
            false
        }
    };
    edited.then_some(Out::Edited).into_iter().collect()
}

/// The chat opens beside the note pane: read mode stays read mode, and a float in front keeps the
/// keys (CLAUDE-26, FLOAT-3, FLOAT-10).
fn behind(writer: &mut Writer, at: At) -> Vec<Out> {
    let mut outs = if writer.writes_in(Pass::Front) {
        Vec::new()
    } else {
        update(writer, Msg::Mode(Mode::Read), at)
    };
    outs.extend(writer.float_in(Pass::Front).then_some(Out::KeepsKeys));
    outs
}

/// `out` while the editor in front is in write mode (DOC-12, WRITE-7).
fn front_writes(writer: &Writer, out: Out) -> Vec<Out> {
    writer
        .writes_in(Pass::Front)
        .then_some(out)
        .into_iter()
        .collect()
}

/// A step that waited for the save before it: the undo of a change from outside opens the question
/// first, and nothing changes yet (UNDO-12); another undo or a redo goes on (UNDO-16).
fn after_write(writer: &mut Writer, step: AfterWrite, at: At) -> Vec<Out> {
    let act = match step {
        AfterWrite::Undo if writer.undoes_external() => {
            return update(writer, Msg::AsksExternal(true), at);
        }
        AfterWrite::Undo => "undo",
        AfterWrite::Redo => "redo",
    };
    update(writer, Msg::Rich(act), at)
}

/// The edits of the text and the moves of the cursor: whether the text changed; another message
/// comes back.
fn edit(e: &mut Editor, msg: Msg, prose: bool, at: At) -> Result<bool, Msg> {
    Ok(match msg {
        Msg::Key(Key::Char { c, width, dates }) => {
            e.type_over(c);
            if prose && c == '/' {
                e.slashes_to_date(at.today(), dates);
            }
            if prose {
                e.hard_wrap(width);
            }
            true
        }
        // Prose parts its blocks or goes on with them (TEXT-19 to TEXT-26); code keeps the indent.
        Msg::Newline if prose => {
            e.newline();
            true
        }
        Msg::LineEnd if prose => {
            e.line_end();
            true
        }
        Msg::Newline | Msg::LineEnd => {
            e.enter(false);
            true
        }
        Msg::Backspace => {
            e.delete_selection_or(Editor::backspace);
            true
        }
        Msg::Delete => {
            e.delete_selection_or(Editor::delete);
            true
        }
        Msg::Left | Msg::Right => {
            e.clear_selection();
            if matches!(msg, Msg::Left) {
                e.left()
            } else {
                e.right()
            }
            false
        }
        Msg::Indent => {
            e.type_str("  ");
            true
        }
        Msg::Unselect => {
            e.clear_selection();
            false
        }
        Msg::Vertical { delta, width } => {
            e.vertical(delta, width);
            false
        }
        Msg::Place { row, col, want_x } => {
            (e.row, e.col, e.want_x) = (row, col, Some(want_x));
            false
        }
        Msg::Anchor(at) => {
            e.anchor = Some(at);
            false
        }
        Msg::TypeStr(text) => {
            e.type_str(&text);
            true
        }
        other => return Err(other),
    })
}

/// The shared edits of the rich editors, the selection, the date selector and the history: their
/// outs; another message comes back.
fn shared(e: &mut Editor, msg: Msg) -> Result<Vec<Out>, Msg> {
    Ok(match msg {
        Msg::Rich(act) => rich(e, act),
        Msg::Selected { cut } => match edit::selected(e, cut) {
            Some(text) => iter::once(Out::Copy(text))
                .chain(cut.then_some(Out::Edited))
                .collect(),
            None => vec![Out::Unused],
        },
        Msg::Key(Key::Date(key)) => vec![if edit::date(e, key) {
            Out::Edited
        } else {
            Out::Unused
        }],
        Msg::History => {
            let (log, text) = e.history();
            vec![Out::History { log, text }]
        }
        Msg::ResumeLog { rel } => vec![Out::ResumeLog { rel }],
        Msg::SaveText => vec![Out::SaveText(e.saved_text())],
        Msg::Save => vec![Out::Save],
        Msg::WriteNew => vec![Out::WriteNew],
        other => return Err(other),
    })
}

/// Write mode starts: a large document asks for the room of its first save, which the runtime
/// makes off the loop (BUDGET-1).
fn start(writer: &mut Writer, msg: Msg, at: At) -> Vec<Out> {
    life(writer, msg, at);
    writer
        .editor()
        .spare_wanted()
        .map(|bytes| Out::Do(Cmd::Spare { bytes }))
        .into_iter()
        .collect()
}

/// The life of the editors of the writer: the mode, the document, the float, the saves.
fn life(writer: &mut Writer, msg: Msg, at: At) {
    match msg {
        Msg::Mode(mode) => writer.set_mode(mode),
        Msg::Touch => writer.touch(at.instant),
        Msg::Document(change) => writer.change_document(*change),
        Msg::Written(change) => writer.write_document(*change),
        Msg::Live(live) => writer.live_document(live),
        Msg::NoDocument => writer.drop_document(),
        Msg::AskAnnotations(reserve) => writer.ask_annotations(&reserve),
        Msg::News(News::Annotated(answer)) => writer.annotated(*answer),
        Msg::News(News::Spare(room)) => writer.editor_mut().take_spare(room),
        Msg::Comments(comments) => writer.commented(*comments),
        Msg::Blocks { path, kept } => writer.take_blocks(path, *kept),
        Msg::Hold { path, text } => writer.hold(&text, path),
        Msg::Rebase { path, text } => writer.rebase(&text, &path),
        Msg::StartNew => writer.start_new(),
        Msg::StartOn { text, path } => writer.start_on(&text, path),
        Msg::StartHeld => writer.start_held(),
        Msg::Saved { path } => writer.saved(path, at.local),
        Msg::Flush { text, whole } => writer.editor_mut().flush(text, whole),
        Msg::Moved { old, new } => writer.moved(&old, &new),
        Msg::External { path, text } => writer.external(&path, &text),
        Msg::Take { path, text } => writer.take(&path, &text),
        Msg::AsksExternal(on) => writer.set_asks_external(on),
        Msg::KeepExternal => writer.editor_mut().keep_external(),
        Msg::OpenFloat { error } => writer.open_float(Float::new(at.local, error)),
        Msg::CloseFloat => drop(writer.take_float()),
        Msg::FloatRect(rect) => writer.place_float(rect),
        Msg::StartSay(say) => writer.start_say(say),
        Msg::EndSay => writer.end_say(),
        Msg::SaySent(key) => writer.say_sent(&key),
        Msg::SayNumbered { key, n } => writer.say_numbered(&key, n),
        Msg::SayTurnEnded { key, n } => writer.say_turn_ended(&key, n),
        Msg::SayWithdrawn { key, ns } => writer.say_withdrawn(&key, &ns),
        Msg::Cursor { row, col } => {
            let e = writer.editor_mut();
            e.row = row.min(e.lines.len().saturating_sub(1));
            e.col = col.min(e.lines[e.row].chars().count());
        }
        Msg::Line { row, text } => drop(writer.editor_mut().set_line(row, text)),
        Msg::Retitle(new) => retitle(writer.editor_mut(), &new),
        Msg::Resume { log, text } => writer.editor_mut().resume(log, text),
        Msg::NotWritten(path) => writer.not_written(&path),
        Msg::NotSaved => writer.not_saved(),
        _ => {}
    }
}

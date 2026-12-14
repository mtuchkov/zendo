//! The text of a question with its context: the rules of the file, its path, the line of the
//! cursor, the context of the chat input and the posts of the board.
use super::{ALL_KEY, App, Commands, Mode, NEW_KEY, Pass, Path, PathBuf, Thread, input};

/// The text of a question with its context, and the file to attach: the file on screen when
/// it did not go with one of the last ATTACH_EVERY questions. `fresh`: for a new thread (`/new`).
/// `doc`: the file that the question is about, in place of the file on screen; else the file on
/// screen goes only `with_doc` (TOOLS-3). A question in the queue goes to the thread as the
/// questions before it leave it (HISTORY-10).
pub(super) fn prompt_text(
    app: &mut App,
    cmds: &mut Commands,
    question: &str,
    scope: &str,
    key: &str,
    fresh: bool,
    (doc, with_doc): (Option<PathBuf>, bool),
) -> (String, (Option<PathBuf>, Option<PathBuf>)) {
    let mut text = String::new();
    if fresh
        || !app
            .agent
            .threads()
            .get(key)
            .is_some_and(Thread::primed_for_next)
    {
        text.push_str(app.docs.library_view().prompt_text);
        text.push_str("\n\n");
    }
    let mut file = (None, None);
    if let Some(p) = doc {
        file = (file_lines(app, &p, key, fresh, &mut text), Some(p));
    } else if scope == ALL_KEY {
        text.push_str(&format!(
            "Notes folder: {}\nSearch across all notes in that folder.\n",
            app.cfg.notes_dir.display()
        ));
    } else if !with_doc {
        // The user did not select the open document: nothing of it goes (TOOLS-3).
    } else if app.docs.library_view().open_missing {
        // No version of the document in this session: no note file (FILES-40).
    } else {
        // The document of the tool, as the screen shows it: not a float over it (TOOLS-16).
        file = screen_doc_lines(app, key, fresh, &mut text);
    }
    if let Some(c) = input(app, cmds, crate::core::app::ComposerMsg::TakeContext)
        .into_iter()
        .find_map(|o| {
            if let crate::core::app::ComposerOut::Context(v) = o {
                Some(v)
            } else {
                None
            }
        })
        .flatten()
    {
        text.push_str(&c);
        text.push('\n');
    }
    if let Some(n) = crate::core::app::side_info::id_of_key(key) {
        text.push_str(&crate::core::app::board::board_posts_context(app, n));
    }
    text.push_str(&format!("Question: {question}"));
    (text, file)
}

/// The lines of a question for the document of the note pane: its file, its rules and the current
/// line, or the text of a new note that is not saved yet (CLAUDE-26, TOOLS-16).
fn screen_doc_lines(
    app: &App,
    key: &str,
    fresh: bool,
    text: &mut String,
) -> (Option<PathBuf>, Option<PathBuf>) {
    let screen = app.docs.writer().seen(Pass::Screen);
    let new = crate::core::app::info::scope(app, Pass::Screen) == NEW_KEY;
    let Some(p) = app
        .docs
        .library_view()
        .current
        .map(|p| crate::core::app::version::session_path(app, p))
        .filter(|_| !new)
    else {
        text.push_str(&format!(
            "The note is not saved yet. Its text:\n{}\n",
            screen.editor().text()
        ));
        return (None, None);
    };
    let file = (file_lines(app, &p, key, fresh, text), Some(p));
    let e = screen.editor();
    if let Some(line) = e
        .lines
        .get(e.row)
        .filter(|l| screen.mode() == Mode::Write && !l.trim().is_empty())
    {
        text.push_str(&format!("Current line: {line}\n"));
    }
    file
}

/// The lines of a question for the file `p`: its rules, when the file did not go with one of
/// the last questions, and its path. The file to attach, when it has to go.
fn file_lines(app: &App, p: &Path, key: &str, fresh: bool, text: &mut String) -> Option<PathBuf> {
    let rel = crate::core::app::info::rel(app, p);
    let goes = fresh
        || !app
            .agent
            .threads()
            .get(key)
            .is_some_and(|t| t.sent_lately_for_next(&rel));
    if goes {
        text.push_str(&rules_for(app, p));
    }
    text.push_str(&format!("Note file: {}\n", p.display()));
    goes.then(|| p.to_path_buf())
}

/// The rules of project-structure.toml for a file: project rules first, then each folder.
fn rules_for(app: &App, p: &Path) -> String {
    let rules = app
        .docs
        .rules_for(p.strip_prefix(app.docs.library_view().root).unwrap_or(p));
    if rules.is_empty() {
        rules
    } else {
        rules + "\n"
    }
}

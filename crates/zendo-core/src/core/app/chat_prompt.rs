//! The text of a question with its context: the rules of the file, its path, the line of the
//! cursor, the context of the chat input and the posts of the board.
use super::{ALL_KEY, App, Commands, NEW_KEY, Pass, Path, PathBuf};
use crate::core::app::{board, info, side_info, version};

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
            .is_some_and(|t| t.primed_for_next())
    {
        first_words(app, &mut text);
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
    if let Some(c) = super::take_context(app, cmds) {
        text.push_str(&c);
        text.push('\n');
    }
    if let Some(n) = side_info::id_of_key(key) {
        text.push_str(&board::board_posts_context(app, n));
    }
    text.push_str(&format!("Question: {question}"));
    (text, file)
}

/// The prompt file of the repository, which starts a new thread; with no file nothing: zendo has no
/// words of its own for it (CLAUDE-9).
pub(in crate::core) fn first_words(app: &App, text: &mut String) {
    if let Some(words) = app.docs.library_view().prompt_text {
        text.push_str(words);
        text.push_str("\n\n");
    }
}

/// The lines of a question for the document of the note pane: its file, its rules and the current
/// line, or the text of a new note that is not saved yet (CLAUDE-26, TOOLS-16).
fn screen_doc_lines(
    app: &App,
    key: &str,
    fresh: bool,
    text: &mut String,
) -> (Option<PathBuf>, Option<PathBuf>) {
    let new = info::scope(app, Pass::Screen) == NEW_KEY;
    let Some(p) = app
        .docs
        .library_view()
        .current
        .map(|p| version::session_path(app, p))
        .filter(|_| !new)
    else {
        text.push_str(&format!(
            "The note is not saved yet. Its text:\n{}\n",
            app.docs.text_in(Pass::Screen)
        ));
        return (None, None);
    };
    let file = (file_lines(app, &p, key, fresh, text), Some(p));
    if let Some(line) = app
        .docs
        .cursor_line_in(Pass::Screen)
        .filter(|l| app.docs.writes_in(Pass::Screen) && !l.trim().is_empty())
    {
        text.push_str(&format!("Current line: {line}\n"));
    }
    file
}

/// The lines of a question for the file `p`: its rules, when the file did not go with one of
/// the last questions, and its path. The file to attach, when it has to go.
fn file_lines(app: &App, p: &Path, key: &str, fresh: bool, text: &mut String) -> Option<PathBuf> {
    let rel = info::rel(app, p);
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

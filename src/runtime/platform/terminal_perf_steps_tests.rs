//! The steps of the user in the acceptance test of the time budget: what the user does with a
//! large document, a long transcript and a large tree, each step with its name.
use super::user::User;
use crate::atomic;
use crate::core::app::Msg;
use crate::core::shared::agent::Event;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use std::fs;
use std::path::Path;
use std::time::Instant;
use zendo_test_support::testing::waits;

/// The pages of a run of page down, and then of page up.
const PAGES: usize = 200;
/// The turns of the wheel down, and then up.
const TURNS: usize = 100;
/// The cell of the text of the note under the pointer of the wheel.
const NOTE: (u16, u16) = (60, 20);
/// The cell of the transcript of the chat under the pointer of the wheel.
const CHAT: (u16, u16) = (100, 20);
const LOADING: &str = "loading…";

fn loaded(text: &str) -> bool {
    !text.contains(LOADING)
}

/// Where a run of the wheel and of the pages starts: at the top it goes down first, at the end up.
#[derive(Clone, Copy)]
enum From {
    Top,
    End,
}

/// The wheel at `at` and the pages in the mode `mode`, each a run away from `from` and back.
fn browse(user: &mut User, mode: &str, at: (u16, u16), from: From) {
    let down = matches!(from, From::Top);
    let (away, back) = if down {
        (KeyCode::PageDown, KeyCode::PageUp)
    } else {
        (KeyCode::PageUp, KeyCode::PageDown)
    };
    user.step(&format!("{mode}_wheel"), |user| {
        user.wheel(down, TURNS, at);
        user.wheel(!down, TURNS, at);
    });
    user.step(&format!("{mode}_pages"), |user| {
        user.keys(away, PAGES);
        user.keys(back, PAGES);
    });
}

/// The document `file`: the user finds it by its name in the find panel and opens it, until its
/// top shows; the step `open` also holds the cycles of the keys of the find panel (alt-/ and five
/// typed keys), so its longest cycle can be one of them. The wheel, the pages, the end and the top
/// in read mode, with pages up from the end; the same keys in write mode; typed keys, and the save.
pub(super) fn document(user: &mut User, file: &Path) {
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_string();
    user.step("open", |user| {
        let sent = Instant::now();
        user.press(KeyCode::Char('/'), KeyModifiers::ALT);
        name.chars()
            .take(5)
            .for_each(|c| user.key(KeyCode::Char(c)));
        user.shows(sent, "the document in the find panel", |text| {
            text.contains(&name)
        });
        let sent = Instant::now();
        user.key(KeyCode::Enter);
        user.shows(sent, "the document opens", |text| {
            text.contains("ZFIRST") && loaded(text)
        });
    });
    browse(user, "read", NOTE, From::Top);
    user.step("read_ends", |user| {
        let sent = Instant::now();
        user.key(KeyCode::End);
        user.shows(sent, "the end of the document", |text| {
            text.contains("ZLAST") && loaded(text)
        });
        user.keys(KeyCode::PageUp, PAGES);
        let sent = Instant::now();
        user.key(KeyCode::Home);
        user.shows(sent, "the top of the document", |text| {
            text.contains("ZFIRST") && loaded(text)
        });
    });
    user.step("write_on", |user| user.key(KeyCode::Char('i')));
    browse(user, "write", NOTE, From::Top);
    user.step("write_ends", |user| {
        user.key(KeyCode::End);
        user.key(KeyCode::Home);
    });
    let typed = "typed ";
    let len = fs::metadata(file).map(|meta| meta.len()).unwrap_or(0);
    user.step("write_type", |user| {
        typed.chars().for_each(|c| user.key(KeyCode::Char(c)))
    });
    user.step("write_save", |user| {
        user.key(KeyCode::Esc);
        let backup = atomic::backup_for(file);
        let saved = || {
            fs::metadata(file).is_ok_and(|meta| meta.len() == len + typed.len() as u64)
                && !backup.exists()
        };
        waits::wait_until("the save of the document", saved);
    });
}

/// The chat on the transcript: it opens at the end of the transcript; `more` events of the agent
/// come; the wheel and the pages from the end; then in the transcript itself its top and its end,
/// the wheel and the pages.
pub(super) fn transcript(user: &mut User, more: Vec<Event>) {
    user.step("chat_open", |user| {
        let sent = Instant::now();
        user.key(KeyCode::Char('c'));
        user.shows(sent, "the chat", |text| text.contains("CHAT"));
    });
    user.step("chat_stream", |user| {
        more.into_iter()
            .for_each(|event| user.serve(Msg::agent(event)))
    });
    browse(user, "chat", CHAT, From::End);
    user.step("transcript_on", |user| user.key(KeyCode::Tab));
    user.step("transcript_ends", |user| {
        user.key(KeyCode::Home);
        user.key(KeyCode::End);
    });
    browse(user, "transcript", CHAT, From::End);
}

/// The tree: it opens on the view of the docs, and scans; the view of all text files scans
/// again; each folder opens; the tree goes to its end and its top, and down a page of rows.
pub(super) fn tree(user: &mut User) {
    let scanned = |text: &str| text.contains("docs/") && !text.contains("the files…");
    user.step("tree_open", |user| {
        let sent = Instant::now();
        user.press(KeyCode::Char('b'), KeyModifiers::ALT);
        user.shows(sent, "the tree of the docs", scanned);
    });
    user.step("tree_scan", |user| {
        let sent = Instant::now();
        user.key(KeyCode::Char('v'));
        user.shows(sent, "the tree of the text files", |text| {
            scanned(text) && text.contains("text files")
        });
    });
    user.step("tree_expand", |user| {
        let sent = Instant::now();
        user.key(KeyCode::Char('*'));
        user.shows(sent, "each folder open", |text| text.contains("file_0.md"));
    });
    user.step("tree_ends", |user| {
        let sent = Instant::now();
        user.key(KeyCode::End);
        user.shows(sent, "the end of the tree", |text| {
            text.contains("area_49") || text.contains("zendo-config.toml")
        });
        user.key(KeyCode::Home);
    });
    user.step("tree_rows", |user| user.keys(KeyCode::Down, PAGES));
}

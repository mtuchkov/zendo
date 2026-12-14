//! Every action of every pane, by group, in the order of the help. The keys are in resources/keymap-linux.toml and keymap-mac.toml.
use super::{Action, Group, Pane};

pub(super) const fn a(pane: Pane, group: Group, name: &'static str, help: &'static str) -> Action {
    Action { pane, group, name, help }
}

use Group::{App, Editing, Features, Navigation, Selection, Sessions, View};
use Pane::{Chat, Global, Read, Write};

/// The actions of the panes that the help shows after the chat.
#[path = "actions_later.rs"]
mod later;

/// The actions of the panes that the help shows first: global, read, write and chat.
const FIRST: &[Action] = &[
    // global
    a(Global, Navigation, "next_pane", "next pane; in the suggestions of `/` and `@`, take one"),
    a(Global, Navigation, "find", "find: notes, docs and code; `/` where no text is typed"),
    a(Global, Editing, "new_note", "a new note in a float"),
    a(Global, Sessions, "session_0", "agent session 0, in the main checkout"),
    a(Global, Sessions, "session_1", "agent session 1"),
    a(Global, Sessions, "session_2", "agent session 2"),
    a(Global, Sessions, "session_3", "agent session 3"),
    a(Global, Sessions, "session_4", "agent session 4"),
    a(Global, Sessions, "next_session", "the next agent session"),
    a(Global, Sessions, "prev_session", "the previous agent session or terminal"),
    a(Global, Sessions, "terminal", "put the shell block under the cursor into a terminal; elsewhere the F5 terminal, in a terminal the next one"),
    a(Global, Sessions, "terminal_run", "put the shell block under the cursor into a terminal and run it"),
    a(Global, View, "toggle_tree", "file tree"),
    a(Global, View, "wider", "a wider text column"),
    a(Global, View, "narrower", "a narrower text column"),
    a(Global, View, "edge_left", "move the edge of the pane in focus"),
    a(Global, View, "edge_right", "move the edge of the pane in focus"),
    a(Global, View, "next_tab", "the next tab of the note"),
    a(Global, View, "prev_tab", "the previous tab of the note"),
    a(Global, View, "close_tab", "close the tab of the note"),
    a(Global, App, "music", "lofi music on or off"),
    a(Global, App, "help", "the keys of this pane"),
    a(Global, App, "quit", "quit"),
    // read
    a(Read, Navigation, "down", "cursor down"),
    a(Read, Navigation, "up", "cursor up"),
    a(Read, Navigation, "left", "cursor left"),
    a(Read, Navigation, "right", "cursor right"),
    a(Read, Navigation, "page_down", "page down"),
    a(Read, Navigation, "page_up", "page up"),
    a(Read, Navigation, "top", "top"),
    a(Read, Navigation, "bottom", "bottom"),
    a(Read, Navigation, "next_note", "next note"),
    a(Read, Navigation, "prev_note", "previous note"),
    a(Read, Navigation, "jump_back", "back to the place before: through documents, notes and code"),
    a(Read, Navigation, "jump_forward", "forward to the place after a step back"),
    a(Read, Navigation, "follow_link", "open the link under the cursor"),
    a(Read, Selection, "select", "start / stop a selection"),
    a(Read, Selection, "select_down", "select down"),
    a(Read, Selection, "select_up", "select up"),
    a(Read, Selection, "select_left", "select left"),
    a(Read, Selection, "select_right", "select right"),
    a(Read, Selection, "select_word_left", "select a word left"),
    a(Read, Selection, "select_word_right", "select a word right"),
    a(Read, Selection, "copy", "copy the selection"),
    a(Read, Editing, "write", "write here"),
    a(Read, Editing, "open_link", "open the link under the cursor; elsewhere write here"),
    a(Read, Editing, "new", "new note"),
    a(Read, Features, "ask", "ask {agent} about the selection"),
    a(Read, Features, "add_to_chat", "add the selection to the chat"),
    a(Read, Features, "say", "here is what I want to say: the agent writes it here, or writes the selection again"),
    a(Read, Features, "split", "over the word limit: {agent} splits it, keeps the altitude"),
    a(Read, Features, "to_spec", "turn the note into specifications: the agent updates them or writes new ones"),
    a(Read, Features, "recap", "recap now"),
    a(Read, Features, "recap_toggle", "show / hide the recap"),
    a(Read, Features, "review", "twice: {agent} marks the confusing lines and sums up the file"),
    a(Read, Features, "peek_main", "hold: the version of main"),
    a(Read, Features, "peek_disk", "hold: the version of the main checkout on disk"),
    a(Read, View, "chat", "chat on / off"),
    a(Read, View, "delta", "delta"),
    a(Read, View, "tree", "file tree"),
    a(Read, View, "notes", "notes"),
    a(Read, View, "theme", "theme"),
    a(Read, View, "back", "clear the selection, close a pane"),
    a(Read, App, "help", "all keys"),
    a(Read, App, "upgrade", "upgrade zendo"),
    a(Read, App, "quit", "quit"),
    // write
    a(Write, Navigation, "open_link", "open the link under the cursor"),
    a(Write, Navigation, "left", "cursor left"),
    a(Write, Navigation, "right", "cursor right"),
    a(Write, Navigation, "up", "cursor up"),
    a(Write, Navigation, "down", "cursor down"),
    a(Write, Navigation, "page_up", "page up"),
    a(Write, Navigation, "page_down", "page down"),
    a(Write, Navigation, "word_left", "word left"),
    a(Write, Navigation, "word_right", "word right"),
    a(Write, Navigation, "home", "line start"),
    a(Write, Navigation, "end", "line end"),
    a(Write, Selection, "select_left", "select left"),
    a(Write, Selection, "select_right", "select right"),
    a(Write, Selection, "select_up", "select up"),
    a(Write, Selection, "select_down", "select down"),
    a(Write, Selection, "select_word_left", "select a word left"),
    a(Write, Selection, "select_word_right", "select a word right"),
    a(Write, Selection, "select_home", "select to the line start"),
    a(Write, Selection, "select_end", "select to the line end"),
    a(Write, Selection, "copy", "copy"),
    a(Write, Editing, "done", "save and read"),
    a(Write, Editing, "newline", "new line; in a list the next item"),
    a(Write, Editing, "backspace", "delete the char before"),
    a(Write, Editing, "delete", "delete the char after"),
    a(Write, Editing, "cut", "cut"),
    a(Write, Editing, "paste", "paste"),
    a(Write, Editing, "undo", "undo the last change"),
    a(Write, Editing, "redo", "do the undone change again"),
    a(Write, Editing, "bold", "**bold** the selection or the word"),
    a(Write, Editing, "italic", "*italic* the selection or the word"),
    a(Write, Editing, "underline", "<u>underline</u> the selection or the word"),
    a(Write, Editing, "delete_word", "delete the word before"),
    a(Write, Editing, "indent", "indent"),
    a(Write, Features, "say", "here is what I want to say: the agent writes it here, or writes the selection again"),
    a(Write, Features, "add_to_chat", "add the selection, or the line, to the chat"),
    a(Write, Features, "review", "twice: {agent} marks the confusing lines and sums up the file"),
    a(Write, View, "chat", "chat on / off"),
    a(Write, View, "delta", "delta"),
    a(Write, View, "toggle_tree", "file tree"),
    // chat
    a(Chat, Navigation, "left", "cursor left"),
    a(Chat, Navigation, "right", "cursor right"),
    a(Chat, Navigation, "up", "line up; in the first line the message before"),
    a(Chat, Navigation, "down", "line down; in the last line the next message"),
    a(Chat, Navigation, "scroll_up", "scroll up"),
    a(Chat, Navigation, "scroll_down", "scroll down"),
    a(Chat, Navigation, "word_left", "word left"),
    a(Chat, Navigation, "word_right", "word right"),
    a(Chat, Navigation, "home", "line start"),
    a(Chat, Navigation, "end", "line end"),
    a(Chat, Selection, "select_left", "select left"),
    a(Chat, Selection, "select_right", "select right"),
    a(Chat, Selection, "select_word_left", "select a word left"),
    a(Chat, Selection, "select_word_right", "select a word right"),
    a(Chat, Selection, "select_up", "select up"),
    a(Chat, Selection, "select_down", "select down"),
    a(Chat, Selection, "select_home", "select to the line start"),
    a(Chat, Selection, "select_end", "select to the line end"),
    a(Chat, Selection, "copy", "copy"),
    a(Chat, Editing, "send", "send; in a code block a new line"),
    a(Chat, Editing, "send_now", "send, also from a code block"),
    a(Chat, Editing, "newline", "new line"),
    a(Chat, Editing, "backspace", "delete the char before"),
    a(Chat, Editing, "delete", "delete the char after"),
    a(Chat, Editing, "delete_word", "delete the word before"),
    a(Chat, Editing, "clear", "clear the input"),
    a(Chat, Editing, "paste", "paste"),
    a(Chat, Editing, "cut", "cut"),
    a(Chat, Editing, "undo", "undo the last change"),
    a(Chat, Editing, "redo", "do the undone change again"),
    a(Chat, Editing, "bold", "**bold** the selection or the word"),
    a(Chat, Editing, "italic", "*italic* the selection or the word"),
    a(Chat, Features, "new_thread", "new thread"),
    a(Chat, Features, "handoff", "open the {cli} session"),
    a(Chat, Features, "insert_output", "put the result of the last command of a terminal into the input; again: the next terminal"),
    a(Chat, Features, "templates", "add a template: the agent writes a new document from it"),
    a(Chat, Features, "side_open", "open a side chat: a read-only fork of the thread"),
    a(Chat, Features, "side_close", "close the side chat or the fork that shows"),
    a(Chat, Features, "side_next", "the next tab of the side chats and forks"),
    a(Chat, Features, "side_prev", "the previous tab of the side chats and forks"),
    a(Chat, Features, "fork", "make a fork of the thread: a child session in its own worktree"),
    a(Chat, View, "back", "stop the answer / back to the note"),
];

/// The actions of `first`, then the actions of `then`, as one array of `N`.
const fn join<const N: usize>(first: &[Action], then: &[Action]) -> [Action; N] {
    let mut out = [first[0]; N];
    let mut i = 0;
    while i < N {
        out[i] = if i < first.len() { first[i] } else { then[i - first.len()] };
        i += 1;
    }
    out
}

const ALL: [Action; FIRST.len() + later::LATER.len()] = join(FIRST, later::LATER);

/// Every action, by pane and group, in the order of the help and of the keymap file (PANES-30).
pub const ACTIONS: &[Action] = &ALL;

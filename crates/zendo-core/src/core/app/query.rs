//! The queries of the root (CORE-3): free functions that read the model and change nothing, which
//! the runtime calls in place of a function of the core past `update`, and in place of a read of
//! a field of `App`. A public field of `App` has the query of its name, but for two whose types
//! live outside the core: the keymap and the timing of the actions. A query that
//! names one would add a pair of the graph (`graph_core_to_io`, `graph_cross_edges`).
use super::{App, Config, Facts, Focus, KeyHelp, TabRun, Update};
use super::{At, Pointer, cli, conflict, count, find, overlays, rekey, status, tips};
use crate::core::agent::Agent;
use crate::core::app::leaving_group::Leaving;
use crate::core::codenav::CodeNav;
use crate::core::docs::Docs;
use crate::core::media::Sound;
use crate::core::screen::look::Look;
use crate::core::screen::rekey::Rekey;
use crate::core::shared::state::State;
use ratatui::layout::Size;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The steps of the quit ended zendo: the loop ends (WRITE-7).
pub fn quits(app: &App) -> bool {
    app.leaving.ends()
}

/// The root of the repository, from the config.
pub fn root(app: &App) -> &Path {
    &app.cfg.root
}

/// The config of the run.
pub fn cfg(app: &App) -> &Config {
    &app.cfg
}

/// What the start found out about the machine.
pub fn machine(app: &App) -> &Facts {
    &app.machine
}

/// The size of the terminal, as its last message told (LAYOUT-4).
pub fn screen(app: &App) -> Size {
    app.screen
}

/// The look group: the theme picker and the theme that shows (PANES-15), and the font list of
/// the theme picker (FONT-34).
pub fn look(app: &App) -> &Look {
    &app.look
}

/// The check for a newer zendo, and the upgrade at the quit.
pub fn update(app: &App) -> &Update {
    &app.update
}

/// The help of the keys: its pane, the keymap file, the problems of the keymap.
pub fn key_help(app: &App) -> &KeyHelp {
    &app.key_help
}

/// The pane that has the keys.
pub fn focus(app: &App) -> Focus {
    app.focus
}

/// The docs group (COMP-8).
pub fn docs(app: &App) -> &Docs {
    &app.docs
}

/// The saved state: the theme, the widths, the tree, the work on each file.
pub fn state(app: &App) -> &State {
    &app.state
}

/// The agent group (COMP-8).
pub fn agent(app: &App) -> &Agent {
    &app.agent
}

/// The run of `tab`s (CLAUDE-36).
pub fn tab_run(app: &App) -> &TabRun {
    &app.tab_run
}

/// The message of the status bar, and the ones that wait for it (ENV-7).
pub fn status(app: &App) -> &status::Status {
    &app.status
}

/// The messages that show in red (PROFILE-19).
pub fn red(app: &App) -> &HashSet<String> {
    &app.red
}

/// The user asked to quit.
pub fn quit(app: &App) -> bool {
    app.quit
}

/// The sound group: the bell and the blinking buttons when a turn ends (ATTN-1), and the lofi
/// music (LOFI-8).
pub fn sound(app: &App) -> &Sound {
    &app.sound
}

/// The leaving group: what the steps of the quit decided (WRITE-7), the background processes
/// (BG-1), and the log of the agent (TRUST-10).
pub fn leaving(app: &App) -> &Leaving {
    &app.leaving
}

/// The code group: the language servers and code navigation (ADR 0037).
pub fn codenav(app: &App) -> &CodeNav {
    &app.codenav
}

/// The key button and the key float (REKEY-1).
pub fn rekey(app: &App) -> &Rekey<rekey::Active> {
    &app.rekey
}

/// The tip menu at start and the tip of the status bar (TIPS-1).
pub fn tips(app: &App) -> &tips::Tips {
    &app.tips
}

/// The open overlays in the order of opening (OVERLAY-1).
pub fn overlays(app: &App) -> &overlays::Overlays {
    &app.overlays
}

/// The mouse: its selection, the pane edge in a drag, and the text that it copies.
pub fn pointer(app: &App) -> &Pointer {
    &app.pointer
}

/// The time of the message that `update` handled last (MSG-3).
pub fn now(app: &App) -> At {
    app.now
}

/// The words for the terminal after the exit: the files that the one more try wrote again, and
/// the moves that the disk refused during the quit (S76-17, FAIL-6).
pub fn exit_words(app: &App) -> Option<String> {
    conflict::exit_words(app)
}

/// The number of the problems of the keymap: the start names them once (ENV-7).
pub fn key_problems(app: &App) -> usize {
    app.key_help.problems().len()
}

/// The user asked for the upgrade at the quit: zendo upgrades and starts again.
pub fn upgrades(app: &App) -> bool {
    app.update.view().upgrades
}

/// The number of the last frame after messages (FRAME-6): the frame that a write shows.
pub fn frames(app: &App) -> u64 {
    count::frames(app)
}

/// The walk or the search of an open find panel has not ended: a test waits for it.
pub fn finding(app: &App) -> bool {
    find::finding(app)
}

/// No write of a document and no move of a note waits for its answer: the program can end
/// (S76-36).
pub fn writes_done(app: &App) -> bool {
    cli::writes_done(app)
}

/// The files whose write runs: the exit names them when it gives them up (B4B-120).
pub fn writes_running(app: &App) -> Vec<PathBuf> {
    app.docs.writes_running()
}

/// The files whose last write failed: their text is not saved (WRITE-7).
pub fn writes_failed(app: &App) -> Vec<PathBuf> {
    app.docs.writes_failed()
}

/// The writes that wait for the answer of a move, each with the move, as its old and new names:
/// the exit names them when it gives them up (B4B-91).
pub fn writes_held_by_moves(app: &App) -> Vec<(PathBuf, (PathBuf, PathBuf))> {
    app.docs.writes_held_by_moves()
}

/// The moves that wait for their answers, as their old and new names, in the order of their asks;
/// with `sent` false only the held ones (S76-38).
pub fn moves_waiting(app: &App, sent: bool) -> Vec<(PathBuf, PathBuf)> {
    app.docs.moves_waiting(sent)
}

/// Each document whose write waits for the choice of a version and whose text no file holds
/// (B4B-81).
pub fn texts_in_no_file(app: &App) -> Vec<PathBuf> {
    app.docs.texts_in_no_file()
}

#[cfg(test)]
#[path = "query_tests.rs"]
mod tests;

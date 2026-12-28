//! The program that the loop runs (ADR 0028): the model of the app with the step, the
//! subscriptions, the times and the view of the core over it. The binding at the runtime root
//! implements it, so that the loop and the exit name no step, query or view of the core
//! (PILLAR-18). The messages, the commands and the subscriptions are those of its router
//! (`Route`), which the executor runs.
use super::Executor;
use super::event_loop::Effect;
use super::route::Route;
use crate::core::shared::At;
use ratatui::crossterm::event::Event;
use ratatui::layout::Size;
use ratatui::style::Color;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A message that the loop itself gives to the program, which makes it a message of its own: an
/// event of the terminal or a step of the loop.
#[derive(Clone, Debug, PartialEq)]
pub enum Told {
    /// An event of the terminal: a key, a paste, a mouse event, the focus or the size (MSG-1);
    /// the program names the elements under the pointer of a mouse event (MOUSE-1).
    Input(Event),
    /// The keyboard protocol of the terminal: legacy without the kitty protocol.
    Keyboard { legacy: bool },
    /// The time that the program waits for came (VIEW-11, KEYMAP-9).
    Tick,
    /// A frame after messages comes: the core lays the rows that it shows (MSG-8).
    Frame,
    /// A write shows the frame after messages with this number (FRAME-7).
    Drawn(u64),
    /// The steps of a quit after the writes of the exit (WRITE-7).
    Settle,
    /// While a quit is asked: a change in order waits or runs, or none does any more (WRITE-7).
    InOrder(bool),
    /// After the notice of the quit: the programs and works that still stop (WRITE-46).
    Stopping(usize),
    /// A way out of the loop with no exit: the texts that wait go to the writer (B4B-2).
    WayOut,
    /// The words of what the exit gave up, for the status bar (FAIL-6).
    Say(String),
}

/// A message of the program `P`.
pub type MsgOf<P> = <<P as Program>::Route as Route>::Msg;
/// A command of the program `P`.
pub type CmdOf<P> = <<P as Program>::Route as Route>::Cmd;
/// A subscription of the program `P`.
pub type SubOf<P> = <<P as Program>::Route as Route>::Sub;

/// The shape and the color of the cursor; no color: the color of the terminal (FLOAT-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub block: bool,
    pub color: Option<Color>,
}

/// What the loop runs, one step at a time, and what it reads of it between the steps.
pub trait Program: Sized + 'static {
    /// The router of the commands of the program, which the executor runs.
    type Route: Route;
    /// One step: the message with its time, and the commands that the step returns (MSG-3).
    fn update(&mut self, msg: MsgOf<Self>, at: At) -> Vec<CmdOf<Self>>;
    /// The elements of a frame that the view names, which the program reads once the terminal
    /// shows the frame (MOUSE-1, MOUSE-2).
    type Hits: Send + 'static;
    /// The cache of the view, which the services of the executor fill (DOC-3).
    type Cache;
    /// The message of the program for what the loop tells it; a mouse event names the elements
    /// of the frame that the terminal shows (MOUSE-1).
    fn message(&mut self, told: Told) -> MsgOf<Self>;
    /// What the loop does with the command `cmd`: the program names its effect (PILLAR-18).
    fn effect(cmd: CmdOf<Self>) -> Effect<Self>;
    /// The sound of a turn that ended, from the player of the program; false when none plays: the
    /// loop then writes the terminal bell, between two frames (ATTN-12).
    fn ring() -> bool;
    /// The subscriptions as the model is now (SUB-2).
    fn subscriptions(&self) -> Vec<SubOf<Self>>;
    /// The time of the next timed change of the model.
    fn next_wake(&self) -> Option<Instant>;
    /// The wait for one more frame of an animation, with no message (VIEW-9).
    fn frame_wait(&self) -> Option<Duration>;
    /// The size of the screen that the model knows (LAYOUT-4).
    fn screen(&self) -> Size;
    /// The number of the last frame after messages (FRAME-7).
    fn frames(&self) -> u64;
    /// The cache of the view in the executor `executor`.
    fn cache(executor: &Executor<Self::Route>) -> &Mutex<Self::Cache>;
    /// The view at the time `at` with the cache `decor`: the elements of the frame for the mouse
    /// (VIEW-2, MOUSE-2).
    fn view(&self, frame: &mut ratatui::Frame, at: At, decor: &Self::Cache) -> Self::Hits;
    /// The terminal shows the frame whose view named `hits` (MOUSE-1).
    fn show(&mut self, hits: Self::Hits);
    /// The look of the cursor (FLOAT-16).
    fn cursor(&self) -> Cursor;
    /// The folder of the program, whose documents the executor writes.
    fn root(&self) -> &Path;
    /// A quit is asked (WRITE-7).
    fn quit(&self) -> bool;
    /// The steps of the quit are done: the program ends.
    fn quits(&self) -> bool;
    /// The quit waits for its writes, or for a change in order: the loop goes on, and the program
    /// decides (WRITE-7, CORE-3).
    fn exit_waits(&self) -> bool;
    /// The fact of the changes in order that the program has (`Told::InOrder`); none until it was
    /// told after the steps of the quit.
    fn in_order(&self) -> Option<bool>;
    /// The fact of the programs and works that stop that the program has (`Told::Stopping`); none
    /// before the notice of the quit.
    fn stopping(&self) -> Option<usize>;
    /// The moves that the exit gives up, in words; only a held move when `change` is none (S76-38).
    fn moves(&self, change: Option<&'static str>) -> Vec<String>;
    /// The words of what the exit gave up: the writes, the `moves` and the `unsent` texts, or else
    /// the `change` of the command that did not end (FAIL-6, S76-5).
    fn given_up(
        &self,
        change: Option<&'static str>,
        moves: Vec<String>,
        unsent: &[PathBuf],
    ) -> Option<String>;
    /// The words of what a way out gave up, with the texts that are not saved (FAIL-2, B4B-40).
    fn way_out_words(
        &self,
        change: Option<&'static str>,
        moves: Vec<String>,
        unsent: &[PathBuf],
    ) -> Option<String>;
}

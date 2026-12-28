//! What a draw leaves behind for the mouse: the panes, the buttons, and the texts that it drew,
//! with their places. `ui` builds a new frame in each draw and names its elements (`hits`); the
//! runtime keeps them, and the model holds no place of a frame (MOUSE-2).
use crate::core::app;
use crate::core::app::{Focus, leaving_group, overlays};
use crate::core::machine::{codex_trust, watch_limit};
use crate::core::screen::rekey::{FloatButton, KeyTarget};
use crate::core::shared::read_place;
use crate::core::shared::tree;
use crate::text::decor::Decor;
use crate::text::select::Region;
use ratatui::layout::Rect;
use std::path::PathBuf;

/// The places of one draw, and the cache of the view that it reads (VIEW-4). Only `ui` writes and
/// reads the fields.
#[derive(Default)]
pub struct Frame<'d> {
    /// The highlight of code that the runtime made (DOC-3): none in a draw of `update`.
    pub(super) decor: Option<&'d Decor>,
    /// The time of the frame: the view takes it as a parameter, and the model keeps the time of
    /// its last message (VIEW-1, VIEW-8). None in a frame that no draw made.
    now: Option<app::At>,
    /// The pass that draws into the frame: the screen, with the note pane as its editor, then
    /// what is in front, the float (FLOAT-8). The view reads the editor of its pass.
    pub(super) pass: read_place::Pass,
    pub(super) visible: Vec<Focus>,
    pub(super) pane_rects: Vec<(Focus, Rect)>,
    pub(super) regions: Vec<(Region, Rect)>,
    pub(super) tree_rows: Vec<(Rect, usize)>,
    /// `[+]` and `[-]` in the head of the tree: true opens every folder (FILES-57).
    pub(super) tree_fold: Vec<(Rect, bool)>,
    /// `[→]` and `[←]` of the moved files, with the place each one leads to (FILES-84, FILES-85).
    pub(super) tree_moves: Vec<(Rect, PathBuf)>,
    /// The letters of the view strip of the tree, or the names of its hint (FILES-73).
    pub(super) view_buttons: Vec<(Rect, tree::View)>,
    /// The name of the worktree changed view in the head of the tree, and the rows of the base
    /// window (FILES-91, FILES-92).
    pub(super) tree_base: Option<Rect>,
    pub(super) base_rows: Vec<(Rect, usize)>,
    /// The rows of the list of the find panel by their items, the list, and `[deps]` (NAV-29,
    /// NAV-37).
    pub(super) find_rows: Vec<(Rect, usize)>,
    pub(super) find_list: Option<Rect>,
    pub(super) find_deps: Option<Rect>,
    pub(super) session_buttons: Vec<(Rect, usize)>,
    /// The tabs of the second row: the key of the tab (none: the thread), and true for `×` (ASIDE-11).
    pub(super) side_tabs: Vec<(Rect, Option<String>, bool)>,
    /// The tabs of the note pane and the marks of the ends of their row, by the index of the tab,
    /// and whether the place is the `×` of the tab (TABS-8, TABS-18, TABS-20).
    pub(super) tab_buttons: Vec<(Rect, usize, bool)>,
    /// The back button of a jump inside a document (JUMP-1).
    pub(super) back_button: Option<Rect>,
    /// The hover in code with its border: the pointer on it keeps it (NAV-14).
    pub(super) hover: Option<Rect>,
    pub(super) play_buttons: Vec<(Rect, String)>,
    /// The names and the `×` of the background line, and their process groups (BG-3, BG-8).
    pub(super) bg_buttons: Vec<(Rect, u32, bool)>,
    /// `⏵ 2 running` of the background line: it opens and closes the list (BG-11).
    pub(super) bg_toggle: Option<Rect>,
    /// `[+]` under the terminal buttons: a new `[>]` terminal (TERM-53).
    pub(super) new_terminal_button: Option<Rect>,
    pub(super) view_height: usize,
    pub(super) text_width: usize,
    pub(super) word_limit: usize,
    pub(super) word_count: usize,
    pub(super) over_limit: Option<usize>,
    pub(super) input_width: usize,
    /// The chat input, its chips, the line of the open document, and the chip window.
    pub(super) input_rect: Option<Rect>,
    pub(super) chip_rects: Vec<(Rect, String)>,
    pub(super) doc_line: Option<Rect>,
    pub(super) chip_view_rect: Option<Rect>,
    pub(super) transcript_chips: Vec<(Rect, String)>,
    pub(super) sound_button: Option<Rect>,
    pub(super) music_button: Option<Rect>,
    pub(super) spec_button: Option<Rect>,
    pub(super) upgrade_button: Option<Rect>,
    /// `[.*]` of the find panel or of the filter of the tree (FIND-44, FILES-67).
    pub(super) find_regex: Option<Rect>,
    /// The order button of the find panel (FIND-59).
    pub(super) find_order: Option<Rect>,
    pub(super) music_answers: Option<(Rect, Rect)>,
    pub(super) watch_limit_answers: Option<Vec<(Rect, watch_limit::Answer)>>,
    /// The answers of the popup of the trust of the hooks of zendo in Codex (CODEXCLI-6).
    pub(super) codex_answers: Vec<(Rect, codex_trust::Answer)>,
    /// The answers of the window of the quit (WRITE-44, WRITE-45).
    pub(super) quit_answers: Vec<(Rect, leaving_group::Answer)>,
    /// The answers of the popup of the font recipe (CMD-31).
    pub(super) recipe_answers: Option<(Rect, Rect)>,
    /// The answers of the question about the syntaxes (SYNTAX-2).
    pub(super) syntax_answers: Option<(Rect, Rect)>,
    pub(super) conflict_answers: Option<(Rect, Rect)>,
    /// The button of the question of a backup that asks Claude to explain the lost changes
    /// (WRITE-20).
    pub(super) conflict_explain: Option<Rect>,
    /// The font list of the theme picker, and the fonts of the open list (FONT-36).
    pub(super) font_button: Option<Rect>,
    pub(super) font_items: Vec<Rect>,
    /// The two answers of the question before the undo of an external change (UNDO-12).
    pub(super) external_answers: Option<(Rect, Rect)>,
    /// The whole screen: the background of a modal layer (MOUSE-5).
    pub(super) screen: Rect,
    /// The layers that the view drew, from the bottom up, with their areas (LAYOUT-5); a click
    /// off the top one is a click off its overlay (PANES-47).
    pub(super) layers: Vec<(overlays::Overlay, Rect)>,
    /// The float with a new note.
    pub(super) float: Option<Rect>,
    /// The option and `[OK]` of the tip menu (TIPS-3, TIPS-5).
    pub(super) tip_buttons: Option<(Rect, Rect)>,
    /// The keys of the status bar and of the help, for a click that changes one (REKEY-1).
    pub(super) key_targets: Vec<(Rect, KeyTarget)>,
    /// The choices, `[remove]` and the suggested keys of the key float (REKEY-12, REKEY-25).
    pub(super) float_buttons: Vec<(Rect, FloatButton)>,
}

impl<'d> Frame<'d> {
    /// The cache of the view that the draw reads (DOC-3).
    pub(super) fn decor(&self) -> &'d Decor {
        self.decor.unwrap_or(Decor::none())
    }

    /// The frame before the first draw: the height of the view and the width of the text.
    pub(in crate::core) fn sized(
        view_height: usize,
        text_width: usize,
        word_limit: usize,
        now: app::At,
    ) -> Self {
        Self {
            now: Some(now),
            view_height,
            text_width,
            word_limit,
            input_width: 40,
            ..Self::default()
        }
    }

    /// The time of the draw that made the frame.
    pub(in crate::core) fn now(&self) -> app::At {
        self.now.expect("a draw makes the frame with its time")
    }

    /// Forget the buttons of the panes of the last draw: the sessions, the new terminal, the play
    /// buttons, the background line, and the fold of the tree.
    fn clear_pane_buttons(&mut self) {
        self.session_buttons.clear();
        self.side_tabs.clear();
        self.play_buttons.clear();
        self.bg_buttons.clear();
        self.bg_toggle = None;
        self.new_terminal_button = None;
        self.tree_fold.clear();
        self.tree_base = None;
    }

    /// The places for the mouse that each draw of the panes sets again.
    pub(super) fn clear_places(&mut self) {
        self.regions.clear();
        self.clear_pane_buttons();
        (self.input_rect, self.doc_line, self.chip_view_rect) = (None, None, None);
        self.chip_rects.clear();
        self.transcript_chips.clear();
        self.tab_buttons.clear();
        (self.back_button, self.hover) = (None, None);
    }

    /// A modal layer covers the screen: no element drawn so far gets the mouse. Each cell names
    /// the element that is drawn last into it, and what the layer draws comes after this
    /// (MOUSE-4, MOUSE-5).
    pub(super) fn cover(&mut self) {
        self.clear_places();
        self.clear_buttons();
        self.pane_rects.clear();
        self.tree_rows.clear();
        self.tree_moves.clear();
        self.view_buttons.clear();
        (
            self.font_button,
            self.external_answers,
            self.music_answers,
            self.conflict_answers,
            self.conflict_explain,
            self.float,
            self.recipe_answers,
            self.syntax_answers,
        ) = (None, None, None, None, None, None, None, None);
        self.watch_limit_answers = None;
        self.font_items.clear();
        self.codex_answers.clear();
        self.quit_answers.clear();
        self.layers.clear();
    }

    /// Before a draw: no button is on the screen yet.
    pub(super) fn clear_buttons(&mut self) {
        (
            self.sound_button,
            self.music_button,
            self.spec_button,
            self.upgrade_button,
        ) = (None, None, None, None);
        self.layers.clear();
        self.key_targets.clear();
        self.float_buttons.clear();
        self.tip_buttons = None;
        (self.find_regex, self.find_order) = (None, None);
        self.base_rows.clear();
        self.find_rows.clear();
        (self.find_list, self.find_deps) = (None, None);
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;

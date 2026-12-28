//! The elements of a frame for the mouse (MOUSE-3, MOUSE-4): what the view drew, as targets with
//! their places. The runtime keeps them; the model holds no place of a frame (MOUSE-2).
use super::frame::Frame;
use crate::core::app::{Focus, Target};
use ratatui::layout::Rect;

impl Frame<'_> {
    /// The elements of the frame, the lower ones first.
    pub fn hits(&self) -> Vec<(Rect, Target)> {
        let mut out: Vec<(Rect, Target)> = Vec::new();
        out.extend(
            self.pane_rects
                .iter()
                .map(|(pane, area)| (*area, Target::Pane(*pane))),
        );
        out.extend(
            self.regions
                .iter()
                .map(|(region, area)| (*area, Target::Region(*region))),
        );
        out.extend(self.hover.map(|area| (area, Target::Hover)));
        out.extend(
            self.tree_rows
                .iter()
                .map(|(area, row)| (*area, Target::TreeRow(*row))),
        );
        out.extend(
            self.tree_fold
                .iter()
                .map(|(area, open)| (*area, Target::TreeFold(*open))),
        );
        out.extend(
            self.tree_moves
                .iter()
                .map(|(area, to)| (*area, Target::TreeMove(to.clone()))),
        );
        out.extend(
            self.view_buttons
                .iter()
                .map(|(area, view)| (*area, Target::TreeView(*view))),
        );
        out.extend(self.buttons());
        out.extend(self.chips());
        out.extend(self.questions());
        // The edge between two panes, and the column on each side of it (PANES-10).
        let edge = |pair: &[(Focus, Rect)]| {
            (
                Rect {
                    x: pair[1].1.x.saturating_sub(1),
                    width: 3,
                    ..pair[1].1
                },
                Target::Edge(pair[1].0),
            )
        };
        out.extend(self.pane_rects.windows(2).map(edge));
        // Each layer: its background on the whole screen, then its area (MOUSE-5, LAYOUT-5).
        out.extend(self.layers.iter().flat_map(|(overlay, area)| {
            [
                (self.screen, Target::Backdrop(*overlay)),
                (*area, Target::Layer(*overlay)),
            ]
        }));
        out.extend(self.float.map(|area| (area, Target::Float)));
        out.extend(
            self.key_targets
                .iter()
                .map(|(area, key)| (*area, Target::Key(*key))),
        );
        out.extend(
            self.float_buttons
                .iter()
                .map(|(area, button)| (*area, Target::KeyFloat(*button))),
        );
        out.extend(
            self.tip_buttons
                .into_iter()
                .flat_map(|(option, ok)| [(option, Target::Tip(false)), (ok, Target::Tip(true))]),
        );
        out
    }

    /// The buttons of the panes and of the top line.
    fn buttons(&self) -> Vec<(Rect, Target)> {
        let mut out: Vec<(Rect, Target)> = Vec::new();
        out.extend(
            self.play_buttons
                .iter()
                .map(|(area, command)| (*area, Target::Play(command.clone()))),
        );
        out.extend(
            self.bg_buttons
                .iter()
                .map(|(area, pgid, stop)| (*area, Target::Bg(*pgid, *stop))),
        );
        out.extend(self.bg_toggle.map(|area| (area, Target::BgToggle)));
        out.extend(
            self.new_terminal_button
                .map(|area| (area, Target::NewTerminal)),
        );
        out.extend(
            self.session_buttons
                .iter()
                .map(|(area, n)| (*area, Target::Session(*n))),
        );
        out.extend(
            self.side_tabs
                .iter()
                .map(|(area, key, close)| (*area, Target::SideTab(key.clone(), *close))),
        );
        out.extend(self.tab_buttons.iter().map(|(area, i, close)| {
            (
                *area,
                if *close {
                    Target::TabClose(*i)
                } else {
                    Target::Tab(*i)
                },
            )
        }));
        out.extend(self.back_button.map(|area| (area, Target::JumpBack)));
        let single = [
            (self.upgrade_button, Target::Upgrade),
            (self.spec_button, Target::Spec),
            (self.sound_button, Target::Sound),
            (self.find_regex, Target::FindRegex),
            (self.find_deps, Target::FindDeps),
            (self.find_order, Target::FindOrder),
            (self.music_button, Target::Music),
            (self.tree_base, Target::TreeBase),
        ];
        out.extend(
            single
                .into_iter()
                .filter_map(|(area, target)| area.map(|area| (area, target))),
        );
        out
    }

    /// The chat input, its chips, the line of the open document, the chip window and the chips
    /// of the transcript.
    fn chips(&self) -> Vec<(Rect, Target)> {
        let mut out: Vec<(Rect, Target)> = Vec::new();
        out.extend(self.input_rect.map(|area| (area, Target::Input)));
        out.extend(self.doc_line.map(|area| (area, Target::DocLine)));
        out.extend(
            self.transcript_chips
                .iter()
                .map(|(area, text)| (*area, Target::MessageChip(text.clone()))),
        );
        out.extend(
            self.chip_rects
                .iter()
                .map(|(area, label)| (*area, Target::Chip(label.clone()))),
        );
        out.extend(self.chip_view_rect.map(|area| (area, Target::ChipView)));
        out
    }

    /// The font list of the theme picker and the answers of the questions.
    fn questions(&self) -> Vec<(Rect, Target)> {
        let mut out: Vec<(Rect, Target)> = Vec::new();
        out.extend(self.font_button.map(|area| (area, Target::FontButton)));
        out.extend(
            self.font_items
                .iter()
                .enumerate()
                .map(|(i, area)| (*area, Target::FontItem(i))),
        );
        out.extend(self.external_answers.into_iter().flat_map(|(yes, no)| {
            [
                (yes, Target::ExternalAnswer(true)),
                (no, Target::ExternalAnswer(false)),
            ]
        }));
        out.extend(self.conflict_answers.into_iter().flat_map(|(keep, file)| {
            [
                (keep, Target::ConflictAnswer(true)),
                (file, Target::ConflictAnswer(false)),
            ]
        }));
        out.extend(
            self.conflict_explain
                .map(|button| (button, Target::ConflictExplain)),
        );
        out.extend(
            self.base_rows
                .iter()
                .map(|(area, i)| (*area, Target::BaseRow(*i))),
        );
        out.extend(self.find_list.map(|area| (area, Target::FindList)));
        out.extend(
            self.find_rows
                .iter()
                .map(|(area, i)| (*area, Target::FindRow(*i))),
        );
        out.extend(self.music_answers.into_iter().flat_map(|(keep, off)| {
            [
                (keep, Target::MusicAnswer(true)),
                (off, Target::MusicAnswer(false)),
            ]
        }));
        out.extend(
            self.watch_limit_answers
                .iter()
                .flatten()
                .map(|(area, answer)| (*area, Target::WatchLimitAnswer(*answer))),
        );
        out.extend(
            self.codex_answers
                .iter()
                .map(|(area, answer)| (*area, Target::CodexAnswer(*answer))),
        );
        out.extend(
            self.quit_answers
                .iter()
                .map(|(area, answer)| (*area, Target::QuitAnswer(*answer))),
        );
        out.extend(self.recipe_answers.into_iter().flat_map(|(yes, no)| {
            [
                (yes, Target::RecipeAnswer(true)),
                (no, Target::RecipeAnswer(false)),
            ]
        }));
        out.extend(self.syntax_answers.into_iter().flat_map(|(yes, no)| {
            [
                (yes, Target::SyntaxAnswer(true)),
                (no, Target::SyntaxAnswer(false)),
            ]
        }));
        out
    }
}

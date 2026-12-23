//! What the last frame of a test shows for the mouse: the places of its elements, by kind. A
//! test finds the place of a button here, and clicks on it.
use ratatui::layout::Rect;

use super::Driver;
use crate::core::app::{Focus, Target};
use crate::core::screen::rekey::{FloatButton, KeyTarget};
use crate::core::shared::tree;
use crate::runtime::screen::pointer::Mouse;
use crate::text::select::Region;

/// The elements of the last frame of a test.
pub struct Screen<'a>(&'a Mouse);

impl Driver {
    pub fn screen(&self) -> Screen<'_> {
        Screen(&self.terminal.mouse)
    }

    /// Where the last frame shows `target`.
    pub fn place_of(&self, target: &Target) -> Option<Rect> {
        self.terminal.mouse.place_of(target)
    }
}

impl Screen<'_> {
    /// The panes with their areas, left to right.
    pub fn pane_rects(&self) -> Vec<(Focus, Rect)> {
        self.0
            .places(|t| {
                if let Target::Pane(pane) = t {
                    Some(*pane)
                } else {
                    None
                }
            })
            .into_iter()
            .map(|(area, pane)| (pane, area))
            .collect()
    }

    pub fn visible(&self) -> Vec<Focus> {
        self.pane_rects()
            .into_iter()
            .map(|(pane, _)| pane)
            .collect()
    }

    /// The texts that the mouse selects in.
    pub fn regions(&self) -> Vec<(Region, Rect)> {
        self.0
            .places(|t| {
                if let Target::Region(region) = t {
                    Some(*region)
                } else {
                    None
                }
            })
            .into_iter()
            .map(|(area, region)| (region, area))
            .collect()
    }

    pub fn tree_fold(&self) -> Vec<(Rect, bool)> {
        self.0.places(|t| {
            if let Target::TreeFold(open) = t {
                Some(*open)
            } else {
                None
            }
        })
    }

    pub fn view_buttons(&self) -> Vec<(Rect, tree::View)> {
        self.0.places(|t| {
            if let Target::TreeView(view) = t {
                Some(*view)
            } else {
                None
            }
        })
    }

    /// The names and the `×` of the background line, with their process groups.
    pub fn bg_buttons(&self) -> Vec<(Rect, u32, bool)> {
        self.0
            .places(|t| {
                if let Target::Bg(pgid, stop) = t {
                    Some((*pgid, *stop))
                } else {
                    None
                }
            })
            .into_iter()
            .map(|(area, (pgid, stop))| (area, pgid, stop))
            .collect()
    }

    pub fn bg_toggle(&self) -> Option<Rect> {
        self.0.place_of(&Target::BgToggle)
    }

    pub fn find_regex(&self) -> Option<Rect> {
        self.0.place_of(&Target::FindRegex)
    }

    /// The order button of the find panel (FIND-59).
    pub fn find_order(&self) -> Option<Rect> {
        self.0.place_of(&Target::FindOrder)
    }

    pub fn key_targets(&self) -> Vec<(Rect, KeyTarget)> {
        self.0.places(|t| {
            if let Target::Key(key) = t {
                Some(*key)
            } else {
                None
            }
        })
    }

    /// The buttons of the key float.
    pub fn key_float_buttons(&self) -> Vec<(Rect, FloatButton)> {
        self.0.places(|t| {
            if let Target::KeyFloat(button) = t {
                Some(*button)
            } else {
                None
            }
        })
    }

    /// The chips of the chat input, with their labels.
    pub fn chip_rects(&self) -> Vec<(Rect, String)> {
        self.0.places(|t| {
            if let Target::Chip(label) = t {
                Some(label.clone())
            } else {
                None
            }
        })
    }

    /// The chips of the messages in the transcript, with the text in their marks.
    pub fn transcript_chips(&self) -> Vec<(Rect, String)> {
        self.0.places(|t| {
            if let Target::MessageChip(text) = t {
                Some(text.clone())
            } else {
                None
            }
        })
    }

    pub fn chip_view_rect(&self) -> Option<Rect> {
        self.0.place_of(&Target::ChipView)
    }

    pub fn input_rect(&self) -> Option<Rect> {
        self.0.place_of(&Target::Input)
    }

    pub fn doc_line(&self) -> Option<Rect> {
        self.0.place_of(&Target::DocLine)
    }
}

#[cfg(test)]
#[path = "driver_screen_tests.rs"]
mod tests;

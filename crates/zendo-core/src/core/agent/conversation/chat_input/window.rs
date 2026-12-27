//! The chip window as a component (COMP-1, COMP-4; CLAUDE-48 to CLAUDE-53, CLAUDE-63 to
//! CLAUDE-65): what a chip of the chat input or of a message brings, after a double-click, and the
//! chat tools under the input (TOOLS-1 to TOOLS-12). Its model is the composer of a session; the
//! parent gives the session, the document and the time, and opens the file of a chip with the
//! runtime (COMP-7).
use super::Composer;
use super::chip_view::{ChipMove, ChipView, context_lines};
use super::chips;
use super::tools;
use crate::core::shared::agent::Attachment;
use crate::core::shared::disk::Opened;
use crate::core::shared::{At, CHAT_MARK, Ticket};
use crate::keys::{ChipAct, ToolsAct};
use std::path::PathBuf;
use std::time::Instant;

/// The move of the scroll of the window at the key `act`, with a page of `page` rows.
fn chip_move(act: Option<ChipAct>, page: usize) -> Option<ChipMove> {
    let page = page.max(1) as isize;
    match act? {
        ChipAct::Up => Some(ChipMove::Rows(-1)),
        ChipAct::Down => Some(ChipMove::Rows(1)),
        ChipAct::PageUp => Some(ChipMove::Rows(-page)),
        ChipAct::PageDown => Some(ChipMove::Rows(page)),
        ChipAct::Top => Some(ChipMove::Top),
        ChipAct::Bottom => Some(ChipMove::Bottom),
    }
}

/// A message of the chip window.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A click on a chip of the input; the second one of a double-click opens it.
    ClickChip { label: String },
    /// A click on a chip of a message; the second one of a double-click opens it (CLAUDE-63).
    ClickMessage { content: String },
    /// The file of a chip gave its text, opened in the program of the system, or did neither
    /// (CLAUDE-49, CLAUDE-52, CLAUDE-53).
    Opened {
        ticket: Ticket,
        label: String,
        opened: Opened,
    },
    /// Show a text that is no chip, such as the output of a step whose line is past the end of
    /// its file, in the window with the style of text from the chat (INTER-15).
    Show { label: String, lines: Vec<String> },
    /// The key `act` of the window: a row, a page of `page` rows, the top or the bottom, in rows of
    /// `width` cells; another key does nothing (CLAUDE-50).
    Key {
        act: Option<ChipAct>,
        page: usize,
        width: usize,
    },
    /// The wheel moves the scroll by `rows` rows of `width` cells (CLAUDE-50).
    ScrollRows { rows: isize, width: usize },
    /// `esc` closes the window (CLAUDE-51).
    Close,
    /// A message of the chat tools under the input (TOOLS-1 to TOOLS-12).
    Tools(tools::Msg),
}

/// What the chip window tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The runtime opens the file of a chip; the answer comes with the ticket.
    Fetch {
        ticket: Ticket,
        label: String,
        path: PathBuf,
        image: bool,
    },
    /// A line for the status bar.
    Flash(String),
    /// The open of a file with this ticket is old: a new one replaced it, or the window closed
    /// (TICKET-6, TICKET-7).
    Cancel(Ticket),
}

/// The update of the window of a chip, at the time `at` of the message of the root (MSG-3): the
/// second click of a double-click comes within a short time of the first.
pub fn update(composer: &mut Composer, msg: Msg, at: At) -> Vec<Out> {
    composer.window(msg, at.instant)
}

impl Composer {
    fn window(&mut self, msg: Msg, at: Instant) -> Vec<Out> {
        match msg {
            Msg::ClickChip { label } if self.double_click(&label, at) => {
                let Some(chip) = self.chips().iter().find(|c| c.label == label).cloned() else {
                    return Vec::new();
                };
                let name = label.trim_matches([chips::OPEN, chips::CLOSE]).to_string();
                return self.open_source(name, chip.attach, chip.context);
            }
            Msg::ClickMessage { content } if self.double_click(&content, at) => {
                return self.open_message_chip(&content);
            }
            Msg::ClickChip { .. } | Msg::ClickMessage { .. } => {}
            Msg::Opened {
                ticket,
                label,
                opened,
            } if self.view_opened(ticket) => {
                let view = |lines, style| Some(ChipView::new(label.clone(), lines, style));
                match opened {
                    Opened::Text(text) => {
                        self.view = view(
                            text.lines().map(|l| (l.to_string(), false)).collect(),
                            usize::from(label.starts_with(CHAT_MARK)),
                        )
                    }
                    Opened::Outside => {
                        return vec![Out::Flash(format!(
                            "{label} opens in the program of the system"
                        ))];
                    }
                    Opened::Failed(text) => self.view = view(vec![(text, false)], 2),
                }
            }
            Msg::Opened { .. } => {}
            Msg::Show { label, lines } => {
                // An open of a chip file that is still on its way does not replace this text.
                let (_, replaced) = self.open_view();
                self.view = Some(ChipView::new(
                    label,
                    lines.into_iter().map(|l| (l, false)).collect(),
                    1,
                ));
                return replaced.map(Out::Cancel).into_iter().collect();
            }
            Msg::Key { act, page, width } => {
                if let Some(by) = chip_move(act, page) {
                    self.scroll_view(by, width);
                }
            }
            Msg::ScrollRows { rows, width } => self.scroll_view(ChipMove::Rows(rows), width),
            Msg::Close => return self.close_view().map(Out::Cancel).into_iter().collect(),
            Msg::Tools(msg) => self.tools.update(msg),
        }
        Vec::new()
    }

    /// What a chip of a message brings, from the text in its marks: `@` and a file, or its text;
    /// a chip with only a label says that zendo does not know (CLAUDE-65).
    fn open_message_chip(&mut self, content: &str) -> Vec<Out> {
        let name = chips::label_of(content);
        if chips::unknown(content) {
            let lines = vec![(
                "zendo does not know what this chip brought".to_string(),
                true,
            )];
            self.view = Some(ChipView::new(name, lines, 0));
            return Vec::new();
        }
        let body = chips::body_of(content);
        match chips::unescape(body)
            .strip_prefix('@')
            .filter(|p| !p.contains('\n'))
        {
            Some(p) => self.open_source(name, Some(Attachment::of(PathBuf::from(p))), None),
            None => self.open_source(name, None, Some(body.to_string())),
        }
    }

    /// The window of a chip with its text; the runtime opens its file, and the window or the
    /// program of the system shows it with the answer. The text shows without its escapes
    /// (CLAUDE-61).
    fn open_source(
        &mut self,
        name: String,
        attach: Option<Attachment>,
        context: Option<String>,
    ) -> Vec<Out> {
        if let Some(a) = attach {
            let image = matches!(a, Attachment::Image(_));
            let (ticket, replaced) = self.open_view();
            return replaced
                .map(Out::Cancel)
                .into_iter()
                .chain([Out::Fetch {
                    ticket,
                    label: name,
                    path: a.path().to_path_buf(),
                    image,
                }])
                .collect();
        }
        let style = usize::from(name.starts_with(CHAT_MARK));
        let lines = context
            .map(|ctx| context_lines(&chips::unescape(&ctx)))
            .unwrap_or_default();
        self.view = Some(ChipView::new(name, lines, style));
        Vec::new()
    }
}

/// The messages of the chat tools of the input, built here from their data, so that the pane
/// names no message of the tools (COMP-5; TOOLS-2 to TOOLS-11).
impl Msg {
    pub fn tools_enter(count: usize) -> Msg {
        Msg::Tools(tools::Msg::Enters { count })
    }

    pub fn tools_key(act: Option<ToolsAct>, count: usize, doc: Option<String>) -> Msg {
        Msg::Tools(tools::Msg::Key { act, count, doc })
    }

    pub fn tools_click(on_tool: bool) -> Msg {
        Msg::Tools(tools::Msg::Clicked { on_tool })
    }

    pub fn tools_sync(id: Option<String>, count: usize) -> Msg {
        Msg::Tools(tools::Msg::Synced { id, count })
    }

    pub fn tools_toggle(id: String) -> Msg {
        Msg::Tools(tools::Msg::ToggleDoc { id })
    }

    pub fn tools_moved(old: String, new: String) -> Msg {
        Msg::Tools(tools::Msg::Moved { old, new })
    }
}

#[cfg(test)]
#[path = "window_tests.rs"]
mod tests;

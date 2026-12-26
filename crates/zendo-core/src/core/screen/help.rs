//! The help of the keys as a component (COMP-1, COMP-4): the pane that it shows, the keymap file
//! of the config, and what is wrong in the keymap (PANES-30, PANES-31). Whether it is open, the
//! stack of the overlays holds (OVERLAY-1).
use crate::keys::Pane;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

#[derive(Default)]
pub struct KeyHelp {
    /// The pane whose keys the help shows.
    pane: Pane,
    /// What is wrong in `[keys]` of the config.
    problems: Vec<String>,
    /// The keymap file that the config names (PANES-31).
    file: Option<String>,
}

/// A message of the help.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Show the keys of this pane (PANES-30).
    Show(Pane),
    /// The keymap changed: its problems and its file (PANES-31).
    Keymap {
        problems: Vec<String>,
        file: Option<String>,
    },
}

impl KeyHelp {
    /// The rows of the footer of the help: a free row, the keymap file and the version (PANES-31).
    pub const FOOTER_ROWS: u16 = 3;

    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Show(pane) => self.pane = pane,
            Msg::Keymap { problems, file } => (self.problems, self.file) = (problems, file),
        }
    }

    pub fn new(problems: Vec<String>, file: Option<String>) -> Self {
        Self {
            pane: Pane::default(),
            problems,
            file,
        }
    }

    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// The panes whose keys the help shows, a section each, in this order (PANES-30, VIEW-1):
    /// the pane; where the user writes, the keys while text is selected (PANES-39); where a
    /// one-line field takes keys, find and search (the global help) and the tree filter
    /// (TEXT-11); and the global keys. `code`: the pane `code` applies, so in read and write its
    /// keys come first (NAV-21).
    pub fn view(&self, code: bool) -> Vec<Pane> {
        let pane = self.pane;
        let writes = matches!(pane, Pane::Write | Pane::Chat);
        let field = matches!(pane, Pane::Global | Pane::Tree);
        let code = code && matches!(pane, Pane::Read | Pane::Write);
        [
            (code, Pane::Code),
            (true, pane),
            (writes, Pane::Selected),
            (field, Pane::Field),
            (pane != Pane::Global, Pane::Global),
        ]
        .into_iter()
        .filter_map(|(on, each)| on.then_some(each))
        .collect()
    }

    /// Draw the footer of the help in `area`, in `style` (VIEW-1): a free row, the keymap file
    /// that the config names or how to start one, and `version` (PANES-31), if it is not empty.
    pub fn draw(&self, f: &mut Frame, area: Rect, version: &str, style: Style) {
        let keymap = match &self.file {
            Some(path) => format!("  keymap: {path}"),
            None => "  keymap: none · start one: zendo keymap > ~/.zendo/keymap.toml".to_string(),
        };
        let close = match version {
            "" => "  any key closes this".to_string(),
            version => format!("  {version} · any key closes this"),
        };
        let lines = vec![
            Line::raw(""),
            Line::styled(keymap, style),
            Line::styled(close, style),
        ];
        f.render_widget(Paragraph::new(lines), area);
    }
}

#[cfg(test)]
#[path = "help_tests.rs"]
mod tests;

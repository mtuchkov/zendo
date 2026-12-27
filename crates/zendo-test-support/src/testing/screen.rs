//! The screen of a test of a view: a terminal of ratatui on its test backend, which draws into a
//! buffer in memory. The clippy files of base and of the core forbid the type of the terminal of
//! ratatui, which also drives the real terminal (ADR 0049): a test there draws only on this one.
use ratatui::Terminal;
use ratatui::backend::TestBackend;

/// A terminal that draws into the buffer of its test backend, with no IO.
pub type TestTerminal = Terminal<TestBackend>;

/// A test terminal of `width` columns and `height` rows.
pub fn test_terminal(width: u16, height: u16) -> TestTerminal {
    Terminal::new(TestBackend::new(width, height)).expect("the test backend has a size")
}

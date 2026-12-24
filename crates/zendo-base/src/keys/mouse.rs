//! The events of the mouse, as plain values of zendo (ADR 0049, step K1): the runtime converts
//! each mouse event of the terminal where it reads the terminal.
use super::modifiers::KeyModifiers;

/// A mouse event: what the mouse did, at which cell of the screen, with which modifiers.
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash)]
pub struct MouseEvent {
    pub kind: MouseEventKind,
    /// The column of the cell, from 0.
    pub column: u16,
    /// The row of the cell, from 0.
    pub row: u16,
    pub modifiers: KeyModifiers,
}

/// What the mouse did.
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash)]
pub enum MouseEventKind {
    Down(MouseButton),
    Up(MouseButton),
    /// The mouse moved with the button down.
    Drag(MouseButton),
    /// The mouse moved with no button down.
    Moved,
    ScrollDown,
    ScrollUp,
    ScrollLeft,
    ScrollRight,
}

/// A button of the mouse.
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

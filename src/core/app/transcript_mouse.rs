//! The mouse in the chat transcript: a drag selects its rows, also out of view, and a drag at the
//! edge of the pane scrolls it (PANES-50, PANES-52, ADR 0026).
use super::*;

impl App {
    /// A click in the transcript: the keys go there, with the cursor under the pointer; a drag
    /// from here selects its rows (PANES-46, PANES-50).
    pub(crate) fn click_rows(&mut self, y: usize, h: usize, x: usize) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::Click { y, h, x }));
        self.pointer.in_rows();
    }

    /// A drag that started in the transcript: the selection grows to the char under the pointer,
    /// or to the top or the bottom row of the view when the pointer is beyond it.
    pub(crate) fn drag_rows(&mut self) {
        let Some(s) = self.pointer.sel().filter(|_| self.pointer.rows()) else { return };
        let (x, y) = self.pointer.at();
        let dy = y.clamp(0, i32::from(s.rect.height.saturating_sub(1)));
        let drag = crate::app::ViewMsg::Drag { y: dy as usize, h: s.rect.height as usize, x: x.max(0) as usize, free: s.free };
        crate::app::events::agent_msg(self, crate::core::agent::Msg::View(drag));
    }

    /// The direction of the edge scroll: up while a drag in the transcript holds the pointer on
    /// the top row of the pane or above it, down on the bottom row or below it.
    pub fn edge_drag(&self) -> Option<isize> {
        let s = self.pointer.sel().filter(|_| self.pointer.rows() && self.pointer.dragging())?;
        let (_, y) = self.pointer.at();
        match () {
            _ if y <= 0 => Some(-1),
            _ if y + 1 >= i32::from(s.rect.height) => Some(1),
            _ => None,
        }
    }

    /// A tick of the edge scroll: the selection grows by a row, and the view follows it (PANES-52).
    pub(crate) fn edge_scroll(&mut self) {
        if let Some(by) = self.edge_drag() {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::View(crate::app::ViewMsg::EdgeScroll(by)));
        }
    }
}



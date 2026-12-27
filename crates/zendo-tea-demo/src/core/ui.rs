//! A frame and its clickable elements. A view draws into `buffer`; each element that the user
//! can click also names its message (MOUSE-3). The runtime turns `hits` into the hit map.
//!
//! The frame is generic over the message: a component draws with its own messages and knows no
//! parent. The parent adds the address of the component with `child` (COMP-5).

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use std::mem::take;

/// The message of a click, from the position inside the element (MOUSE-6).
pub type OnClick<M> = Box<dyn Fn(Position) -> M>;

pub struct Hit<M> {
    pub area: Rect,
    pub click: OnClick<M>,
}

pub struct Ui<M> {
    pub buffer: Buffer,
    /// In the order of drawing: a later hit covers an earlier one.
    pub hits: Vec<Hit<M>>,
}

impl<M: 'static> Ui<M> {
    pub fn new(area: Rect) -> Self {
        Self {
            buffer: Buffer::empty(area),
            hits: Vec::new(),
        }
    }

    pub fn on_click(&mut self, area: Rect, click: impl Fn(Position) -> M + 'static) {
        self.hits.push(Hit {
            area,
            click: Box::new(click),
        });
    }

    /// A child draws into the same frame, after what is drawn already, and names its own
    /// messages. `wrap` makes a message of this level from each of them.
    pub fn child<C: 'static>(
        &mut self,
        wrap: impl Fn(C) -> M + Clone + 'static,
        draw: impl FnOnce(&mut Ui<C>),
    ) {
        let mut child = Ui {
            buffer: take(&mut self.buffer),
            hits: Vec::new(),
        };
        draw(&mut child);
        self.buffer = child.buffer;
        self.hits.extend(child.hits.into_iter().map(|hit| {
            let wrap = wrap.clone();
            Hit {
                area: hit.area,
                click: Box::new(move |at| wrap((hit.click)(at))),
            }
        }));
    }
}

#[cfg(test)]
#[path = "ui_tests.rs"]
mod tests;

//! The model of the hover in code (docs/zendo/panes/code-hover.md, NAV-11 to NAV-17): where the
//! mouse pointer rests and since when, the request of the hover that waits, and the hover that
//! shows. The root reads the screen (`code_hover.rs`), the code group asks the server
//! (`core::codenav`), and the view draws the hover (`ui/code_hover.rs`).
use crate::core::shared::nav::{Here, HoverView, Name, Shown};
use crate::text::ink::Row;
use std::time::{Duration, Instant};

/// How long the pointer rests on a name before its hover is asked (NAV-11).
pub const PAUSE: Duration = Duration::from_millis(500);

/// The pointer rests on a name since `since`; `asked`: its pause is over, and the hover is asked
/// or will not be.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rest {
    name: Name,
    column: usize,
    since: Instant,
    asked: bool,
    at: Here,
}

/// The request of a hover that waits: for the name of the pointer or of the cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Asked {
    name: Name,
    pointer: bool,
    at: Here,
}

/// The rows of a hover with no theme, and the cells of its widest row (MODEL-7).
pub type Laid = (Vec<Row>, usize);

/// The hover that shows, with its name and where it was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Showing {
    shown: Shown,
    name: Name,
    /// The pointer asked it: it goes when the pointer leaves the name and the hover (NAV-14).
    pointer: bool,
    at: Here,
}

/// The hover in code.
#[derive(Clone, Debug, Default)]
pub struct Hover {
    rest: Option<Rest>,
    asked: Option<Asked>,
    showing: Option<Showing>,
}

/// A message of the hover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The pointer moved: onto the name `on` at the char `column` of its line, or off any name;
    /// `over`: onto the hover. The time is `now` (NAV-11, NAV-14, NAV-16).
    Moved {
        on: Option<(Name, usize)>,
        over: bool,
        now: Instant,
        at: Here,
    },
    /// The time is `now`: a pause that is over asks its hover once (NAV-11).
    Due(Instant),
    /// The request of the hover of `name` went, from the pointer or the cursor (NAV-12).
    Asked { name: Name, pointer: bool, at: Here },
    /// The answer of the server: its rows, or nothing to show (NAV-15).
    Answer(Option<Laid>, Here),
    /// A key, a click or a turn of the wheel over the code: the hover goes, and the pause of the
    /// pointer is spent (NAV-14).
    Close,
    /// The user is here now: a hover, a request or a pause of another place goes (NAV-14).
    Follow(Here),
    /// The end of a step: while the hover shows, waits or counts a pause, it asks where the user
    /// is (`Out::Locate`); otherwise it costs nothing (NAV-14, BUDGET-1).
    Step,
    /// The pointer moved, onto the text of the note pane or onto the hover (`text`, `over`): with
    /// nothing to follow and the pointer on neither, a move costs nothing; otherwise the hover asks
    /// where the user is (NAV-11, NAV-14, BUDGET-1).
    Moving { text: bool, over: bool },
    /// The pointer moved, and the hover does not apply here: no name is under it (NAV-14).
    Off { over: bool, now: Instant },
    /// The wheel over the hover, whose text shows this many rows: this many rows up or down
    /// (NAV-13).
    Scroll(isize, usize),
}

/// What the hover tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Done,
    /// The hover needs where the user is: the parent answers with `Follow` or `Close` (a step), or
    /// with `Moved` or `Off` (a move of the pointer), and computes it only on this out (BUDGET-1).
    Locate,
    /// The pause on this name is over: ask its hover at this line and char, where the user is
    /// (NAV-11); the user is there still, or the pause went with `Follow`.
    Ask(Name, (usize, usize), Here),
    /// The request that waited is not wanted any more: the parent cancels it at its server.
    Cancelled,
    /// The hover that showed went (NAV-14); `cancelled`: the request that waited as well.
    Closed {
        cancelled: bool,
    },
    /// The hover took the wheel: its scroll changed, or it stands at its end (NAV-13).
    Scrolled,
}

impl Hover {
    pub fn update(&mut self, msg: Msg) -> Out {
        match msg {
            Msg::Moved { on, over, now, at } => return self.moved(on, over, now, Some(at)),
            Msg::Due(now) => return self.due(now),
            Msg::Step => return self.locate(self.busy()),
            Msg::Moving { text, over } => return self.locate(!self.idle() || text || over),
            Msg::Off { over, now } => return self.moved(None, over, now, None),
            Msg::Asked { name, pointer, at } => self.asked = Some(Asked { name, pointer, at }),
            Msg::Answer(text, here) => self.answer(text, &here),
            Msg::Close => return self.close(),
            Msg::Follow(here) => return self.follow(&here),
            Msg::Scroll(by, height) => return self.scroll(by, height),
        }
        Out::Done
    }

    /// What the screen draws of the hover: the hover that shows (VIEW-1, NAV-11, NAV-13).
    pub fn view(&self) -> HoverView<'_> {
        HoverView {
            shown: self.showing.as_ref().map(|s| &s.shown),
        }
    }

    /// The hover needs where the user is, or nothing changes (BUDGET-1).
    fn locate(&self, needs: bool) -> Out {
        if needs { Out::Locate } else { Out::Done }
    }

    /// The hover shows, waits for its answer, or waits for the end of a pause.
    fn busy(&self) -> bool {
        self.showing.is_some()
            || self.asked.is_some()
            || self.rest.as_ref().is_some_and(|r| !r.asked)
    }

    /// No pause, spent or not, no request and no hover: a move off the text changes nothing.
    fn idle(&self) -> bool {
        self.showing.is_none() && self.asked.is_none() && self.rest.is_none()
    }

    /// The time at which the pause of the pointer is over, while it is not yet asked (NAV-11).
    pub fn due_at(&self) -> Option<Instant> {
        self.rest
            .as_ref()
            .filter(|r| !r.asked)
            .map(|r| r.since + PAUSE)
    }

    /// The pointer on the hover keeps it; off the name of a hover of the pointer, the hover goes;
    /// on another name a new pause starts; a request of the pointer for a name that it left ends
    /// (NAV-14, NAV-16).
    fn moved(
        &mut self,
        on: Option<(Name, usize)>,
        over: bool,
        now: Instant,
        at: Option<Here>,
    ) -> Out {
        if over && self.showing.is_some() {
            return Out::Done;
        }
        let on_it = |name: &Name| on.as_ref().is_some_and(|(n, _)| n == name);
        let showed = self
            .showing
            .as_ref()
            .is_some_and(|s| s.pointer && !on_it(&s.name));
        if showed {
            self.showing = None;
        }
        let left = self
            .asked
            .as_ref()
            .is_some_and(|a| a.pointer && !on_it(&a.name));
        if !self
            .rest
            .as_ref()
            .is_some_and(|r| on_it(&r.name) && Some(&r.at) == at.as_ref())
        {
            self.rest = on.zip(at).map(|((name, column), at)| Rest {
                name,
                column,
                since: now,
                asked: false,
                at,
            });
        }
        self.ends(showed, left)
    }

    fn due(&mut self, now: Instant) -> Out {
        match self
            .rest
            .as_mut()
            .filter(|r| !r.asked && now >= r.since + PAUSE)
        {
            Some(rest) => {
                rest.asked = true;
                Out::Ask(
                    rest.name.clone(),
                    (rest.name.line, rest.column),
                    rest.at.clone(),
                )
            }
            None => Out::Done,
        }
    }

    /// The answer shows where it was asked; an empty one shows nothing (NAV-15, NAV-16).
    fn answer(&mut self, laid: Option<Laid>, here: &Here) {
        let Some(asked) = self.asked.take().filter(|a| a.at == *here) else {
            return;
        };
        if let Some((rows, width)) = laid.filter(|(rows, _)| !rows.is_empty()) {
            let shown = Shown {
                row: asked.name.row,
                x: asked.name.x,
                rows,
                width,
                scroll: 0,
            };
            self.showing = Some(Showing {
                shown,
                name: asked.name,
                pointer: asked.pointer,
                at: asked.at,
            });
        }
    }

    fn close(&mut self) -> Out {
        let showed = self.showing.take().is_some();
        if let Some(rest) = &mut self.rest {
            rest.asked = true;
        }
        let waits = self.asked.is_some();
        self.ends(showed, waits)
    }

    fn scroll(&mut self, by: isize, height: usize) -> Out {
        let Some(s) = self.showing.as_mut().map(|s| &mut s.shown) else {
            return Out::Done;
        };
        s.scroll = s
            .scroll
            .saturating_add_signed(by)
            .min(s.rows.len().saturating_sub(height));
        Out::Scrolled
    }

    fn follow(&mut self, here: &Here) -> Out {
        let showed = self.showing.as_ref().is_some_and(|s| s.at != *here);
        if showed {
            self.showing = None;
        }
        if self.rest.as_ref().is_some_and(|r| r.at != *here) {
            self.rest = None;
        }
        let left = self.asked.as_ref().is_some_and(|a| a.at != *here);
        self.ends(showed, left)
    }

    /// The end of a path that may drop the hover that showed (`showed`) and the request that waits
    /// (`left`): the hover that showed went (NAV-14), or the request is not wanted any more.
    fn ends(&mut self, showed: bool, left: bool) -> Out {
        let out = self.drop_asked(left);
        match showed {
            true => Out::Closed {
                cancelled: out == Out::Cancelled,
            },
            false => out,
        }
    }

    fn drop_asked(&mut self, drop: bool) -> Out {
        if !drop {
            return Out::Done;
        }
        self.asked = None;
        Out::Cancelled
    }
}

#[cfg(test)]
#[path = "hover_tests.rs"]
mod tests;

//! The messages of the read view in plain data, which cross the threads of the runtime: the root
//! `Msg` is `Send`, and the rows of a fit are in an `Rc` (CORE-3, issue #188). The core puts the
//! rows of a plain fit into an `Rc`; the rows stay no `Arc`.
use super::super::{Geometry, Pos, TextPlace};
use super::Msg;
use std::fmt;
use std::fmt::{Debug, Formatter};
use std::rc::Rc;

/// A message of the read view in plain data: each variant is the one of `Msg` with its name, and
/// `Fit` holds its rows by value.
#[derive(Clone)]
pub enum PlainMsg {
    Place {
        row: usize,
        col: usize,
    },
    Jump(usize),
    SetPlace {
        scroll: usize,
        row: usize,
        col: usize,
    },
    ToTop,
    ToStart,
    Select,
    Unselect,
    ToggleSelect,
    MoveRows {
        by: isize,
    },
    MoveCol {
        right: bool,
    },
    MoveWord {
        right: bool,
    },
    Wheel {
        up: bool,
        n: usize,
    },
    SoftStop {
        act: &'static str,
        before: Pos,
    },
    KeepScreenRow,
    Remember(TextPlace),
    PutBack {
        cursor: Pos,
        anchor: Option<Pos>,
    },
    Fit {
        rows: Geometry,
        height: usize,
    },
    Follow {
        vrow: usize,
        height: usize,
        total: usize,
    },
    RowsMoved {
        scroll: usize,
        row: usize,
        anchor: Option<usize>,
    },
    Screen(Box<PlainMsg>),
    Click(usize),
}

impl Debug for PlainMsg {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("reader::PlainMsg")
    }
}

impl From<Msg> for PlainMsg {
    /// The message in plain data: the rows of a fit by value, a copy only where another part holds
    /// them too.
    fn from(msg: Msg) -> Self {
        match msg {
            Msg::Place { row, col } => PlainMsg::Place { row, col },
            Msg::Jump(row) => PlainMsg::Jump(row),
            Msg::SetPlace { scroll, row, col } => PlainMsg::SetPlace { scroll, row, col },
            Msg::ToTop => PlainMsg::ToTop,
            Msg::ToStart => PlainMsg::ToStart,
            Msg::Select => PlainMsg::Select,
            Msg::Unselect => PlainMsg::Unselect,
            Msg::ToggleSelect => PlainMsg::ToggleSelect,
            Msg::MoveRows { by } => PlainMsg::MoveRows { by },
            Msg::MoveCol { right } => PlainMsg::MoveCol { right },
            Msg::MoveWord { right } => PlainMsg::MoveWord { right },
            Msg::Wheel { up, n } => PlainMsg::Wheel { up, n },
            Msg::SoftStop { act, before } => PlainMsg::SoftStop { act, before },
            Msg::KeepScreenRow => PlainMsg::KeepScreenRow,
            Msg::Remember(place) => PlainMsg::Remember(place),
            Msg::PutBack { cursor, anchor } => PlainMsg::PutBack { cursor, anchor },
            Msg::Fit { rows, height } => PlainMsg::Fit {
                rows: Rc::unwrap_or_clone(rows),
                height,
            },
            Msg::Follow {
                vrow,
                height,
                total,
            } => PlainMsg::Follow {
                vrow,
                height,
                total,
            },
            Msg::RowsMoved {
                scroll,
                row,
                anchor,
            } => PlainMsg::RowsMoved {
                scroll,
                row,
                anchor,
            },
            Msg::Screen(msg) => PlainMsg::Screen(Box::new((*msg).into())),
            Msg::Click(row) => PlainMsg::Click(row),
        }
    }
}

impl From<PlainMsg> for Msg {
    /// The message of the read view: the core puts the rows of a fit into an `Rc`.
    fn from(msg: PlainMsg) -> Self {
        match msg {
            PlainMsg::Place { row, col } => Msg::Place { row, col },
            PlainMsg::Jump(row) => Msg::Jump(row),
            PlainMsg::SetPlace { scroll, row, col } => Msg::SetPlace { scroll, row, col },
            PlainMsg::ToTop => Msg::ToTop,
            PlainMsg::ToStart => Msg::ToStart,
            PlainMsg::Select => Msg::Select,
            PlainMsg::Unselect => Msg::Unselect,
            PlainMsg::ToggleSelect => Msg::ToggleSelect,
            PlainMsg::MoveRows { by } => Msg::MoveRows { by },
            PlainMsg::MoveCol { right } => Msg::MoveCol { right },
            PlainMsg::MoveWord { right } => Msg::MoveWord { right },
            PlainMsg::Wheel { up, n } => Msg::Wheel { up, n },
            PlainMsg::SoftStop { act, before } => Msg::SoftStop { act, before },
            PlainMsg::KeepScreenRow => Msg::KeepScreenRow,
            PlainMsg::Remember(place) => Msg::Remember(place),
            PlainMsg::PutBack { cursor, anchor } => Msg::PutBack { cursor, anchor },
            PlainMsg::Fit { rows, height } => Msg::Fit {
                rows: Rc::new(rows),
                height,
            },
            PlainMsg::Follow {
                vrow,
                height,
                total,
            } => Msg::Follow {
                vrow,
                height,
                total,
            },
            PlainMsg::RowsMoved {
                scroll,
                row,
                anchor,
            } => Msg::RowsMoved {
                scroll,
                row,
                anchor,
            },
            PlainMsg::Screen(msg) => Msg::Screen(Box::new((*msg).into())),
            PlainMsg::Click(row) => Msg::Click(row),
        }
    }
}

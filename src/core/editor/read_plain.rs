//! The messages of the read view that the test driver sends, in plain data: the root `Msg` is
//! `Send`, and the rows of a fit are in an `Rc` (CORE-3, issue #188). A fit and the other
//! corrections of the view come from the core alone, so the plain form has none of them; the rows
//! stay no `Arc`.
use super::Msg;

/// A message of the read view that a test sends, as a key or a click sends it: each variant is the
/// one of `Msg` with its name.
#[derive(Clone, Debug, PartialEq, Eq)]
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
    Select,
    Unselect,
    RowsMoved {
        scroll: usize,
        row: usize,
        anchor: Option<usize>,
    },
}

impl TryFrom<Msg> for PlainMsg {
    /// A message that a test does not send comes back.
    type Error = Msg;

    fn try_from(msg: Msg) -> Result<Self, Msg> {
        Ok(match msg {
            Msg::Place { row, col } => PlainMsg::Place { row, col },
            Msg::Jump(row) => PlainMsg::Jump(row),
            Msg::SetPlace { scroll, row, col } => PlainMsg::SetPlace { scroll, row, col },
            Msg::ToTop => PlainMsg::ToTop,
            Msg::Select => PlainMsg::Select,
            Msg::Unselect => PlainMsg::Unselect,
            Msg::RowsMoved {
                scroll,
                row,
                anchor,
            } => PlainMsg::RowsMoved {
                scroll,
                row,
                anchor,
            },
            other => return Err(other),
        })
    }
}

impl From<PlainMsg> for Msg {
    fn from(msg: PlainMsg) -> Self {
        match msg {
            PlainMsg::Place { row, col } => Msg::Place { row, col },
            PlainMsg::Jump(row) => Msg::Jump(row),
            PlainMsg::SetPlace { scroll, row, col } => Msg::SetPlace { scroll, row, col },
            PlainMsg::ToTop => Msg::ToTop,
            PlainMsg::Select => Msg::Select,
            PlainMsg::Unselect => Msg::Unselect,
            PlainMsg::RowsMoved {
                scroll,
                row,
                anchor,
            } => Msg::RowsMoved {
                scroll,
                row,
                anchor,
            },
        }
    }
}

//! The code group (docs/zendo/language-servers.md, docs/zendo/panes/code-navigation.md), and what
//! the root does with its outs (COMP-3, COMP-6): it passes the commands to the runtime, shows the
//! words in the flash line, opens the places, shows the symbols in the Symbols tab, gives the
//! comments to the document, and measures the facts of the screen that the group asks for. The
//! group decides the messages between its children: a request that is not wanted any more ends at
//! its server, and the answer of a request goes to the part of navigation that waits for it
//! (COMP-8).
use super::{App, Cmd, Commands, PointerMsg};
use crate::core::app::code_nav::{comments, hover, search, spot};
use crate::core::app::{code_nav, info, pointer};
use crate::core::codenav::{Msg, Out};

/// What a message of the group gave back to the function of the root that sent it: the root
/// measures a fact of the screen only on the out that asks for it (BUDGET-1).
#[derive(Debug, Default)]
pub(in crate::core) struct Taken {
    /// A request that the root sent went: the name of its server while it is in its first
    /// indexing, which holds the answer back (NAV-24).
    pub asked: Option<Option<String>>,
    /// A request of navigation waited, and is cancelled (NAV-7).
    pub cancelled: bool,
    /// The hover needs where the user is (NAV-14).
    pub locate: bool,
    /// The occurrences need the name under the cursor (NAV-28).
    pub look: bool,
    /// The hover went (NAV-14).
    pub closed: bool,
    /// The hover took the wheel (NAV-13).
    pub scrolled: bool,
    /// The name is not the name of the call where a call opened (NAV-33).
    pub no_level: bool,
}

/// A message of the code group, at the time of the step and where the user is now (MSG-3, NAV-7).
pub(in crate::core) fn code_msg(app: &mut App, cmds: &mut Commands, msg: Msg) -> Taken {
    let mut taken = Taken::default();
    let here = spot(app);
    for out in app.codenav.update(msg, app.now.instant, &here) {
        match out {
            Out::Ask(ask) => cmds.push(Cmd::Code(ask)),
            Out::Flash(text) => info::flash(app, text),
            Out::Asked { indexing } => taken.asked = Some(indexing),
            Out::Cancelled => taken.cancelled = true,
            Out::Places { kind, name, answer } => code_nav::places(app, cmds, kind, &name, answer),
            Out::Symbols(answer) => search::answered(app, cmds, answer),
            Out::Hovered(text) => hover::answered(app, cmds, text),
            Out::Tokens(lines) => comments::answered(app, cmds, lines),
            Out::Comments {
                path,
                version,
                lines,
            } => comments::give(app, cmds, (path, version), lines),
            Out::Locate => taken.locate = true,
            Out::Look => taken.look = true,
            // A selection in a hover that went, or whose text the scroll changed, ends at once, not
            // at the next step (NAV-13, NAV-14).
            Out::HoverClosed => {
                pointer::pointer_msg(app, cmds, PointerMsg::HoverChanged);
                taken.closed = true;
            }
            Out::Scrolled => {
                pointer::pointer_msg(app, cmds, PointerMsg::HoverChanged);
                taken.scrolled = true;
            }
            Out::NoLevel => taken.no_level = true,
        }
    }
    taken
}

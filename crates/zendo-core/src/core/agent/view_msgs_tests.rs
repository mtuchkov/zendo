//! The constructors of the messages of the chat view (COMP-5, step S6): each one builds the
//! message of the view that the root built before.
use super::super::Msg;
use crate::core::agent::conversation::transcript::ViewMsg;
use crate::core::agent::support;
use crate::core::times;

/// The printed form of a message: the message of the view has no `PartialEq`.
fn shown(msg: Msg) -> String {
    format!("{msg:?}")
}

// COMP-5, PANES-15, PANES-46: the root builds the messages of the chat view with the constructors
// of the group, and names no message of the view.
#[test]
fn the_constructors_build_the_messages_of_the_view() {
    let view = |m: ViewMsg| shown(support::to_view(m));
    assert_eq!(shown(Msg::view_open()), view(ViewMsg::Open));
    assert_eq!(shown(Msg::view_show()), view(ViewMsg::Show));
    assert_eq!(shown(Msg::view_hide()), view(ViewMsg::Hide));
    assert_eq!(
        shown(Msg::view_pin("k".into())),
        view(ViewMsg::Pin("k".into()))
    );
    assert_eq!(shown(Msg::view_unpin()), view(ViewMsg::Unpin));
    assert_eq!(shown(Msg::view_to_end()), view(ViewMsg::ToEnd));
    assert_eq!(shown(Msg::view_focus(true)), view(ViewMsg::Focus(true)));
    assert_eq!(shown(Msg::view_unselect()), view(ViewMsg::Unselect));
    assert_eq!(shown(Msg::view_away()), view(ViewMsg::Away));
    assert_eq!(
        shown(Msg::view_settle_selection()),
        view(ViewMsg::SettleSelection)
    );
}

// COMP-5, PANES-14, PANES-50, PANES-51: the constructors of the messages with data of the view
// keep each field in its place.
#[test]
fn the_constructors_keep_the_data_of_the_messages_of_the_view() {
    let now = times::now();
    let view = |m: ViewMsg| shown(support::to_view(m));
    assert_eq!(
        shown(Msg::view_scroll(true, 3)),
        view(ViewMsg::Scroll { up: true, n: 3 })
    );
    assert_eq!(
        shown(Msg::view_wheel(false, 2)),
        view(ViewMsg::Wheel { up: false, n: 2 })
    );
    assert_eq!(
        shown(Msg::view_click(1, 2, 3)),
        view(ViewMsg::Click { y: 1, h: 2, x: 3 })
    );
    let drag = ViewMsg::Drag {
        y: 1,
        h: 2,
        x: 3,
        free: true,
    };
    assert_eq!(shown(Msg::view_drag(1, 2, 3, true)), view(drag));
    assert_eq!(
        shown(Msg::view_edge_scroll(-2)),
        view(ViewMsg::EdgeScroll(-2))
    );
    assert_eq!(
        shown(Msg::view_place(4, 5)),
        view(ViewMsg::Place { row: 4, col: 5 })
    );
    let key = ViewMsg::Key {
        act: "down",
        page: 7,
        now: now.instant,
    };
    assert_eq!(shown(Msg::view_key("down", 7, now.instant)), view(key));
    assert_eq!(
        shown(Msg::view_bottom()),
        "Conversation(View(Refreeze(End)))"
    );
    let follow = ViewMsg::Follow {
        height: 9,
        now: now.instant,
    };
    assert_eq!(shown(Msg::view_follow(9, now.instant)), view(follow));
    assert_eq!(
        shown(Msg::view_before_fit(true)),
        view(ViewMsg::BeforeFit { hold: true })
    );
    let fit = ViewMsg::Fit {
        key: "k".into(),
        width: 80,
        height: 20,
        hold: false,
        now,
    };
    assert_eq!(
        shown(Msg::view_fit("k".into(), (80, 20), false, now)),
        view(fit)
    );
}

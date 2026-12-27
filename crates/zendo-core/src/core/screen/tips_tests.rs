//! The tips component alone (COMP-4).
use super::{Cmd, Msg, Out, Shown, TIPS, Tips};

// COMP-4, TIPS-1, TIPS-4, TIPS-7: the start asks the runtime with the command of the tips, the
// menu waits for the music question, opens after it, and `[OK]` with the option on saves
// `tips = false`.
#[test]
fn the_tips_run_alone() {
    let mut tips = Tips {
        config: "/c.toml".into(),
        ..Tips::default()
    };
    assert_eq!(
        tips.update(Msg::Start),
        [Out::Ask(Cmd::Load("/c.toml".into()))]
    );
    tips.update(Msg::Loaded(true));
    tips.update(Msg::MusicWaits(true));
    assert!(!tips.open, "the music question first");
    tips.update(Msg::MusicWaits(false));
    assert!(tips.open);
    tips.update(Msg::Toggle);
    assert_eq!(tips.update(Msg::Ok), [Out::SaveOff("/c.toml".into())]);
    assert!(!tips.open);
}

// TIPS-4, TIPS-5, TIPS-8, VIEW-1: the view of the tips gives what the screen draws of them: the
// option `Do not show tips at start` of the menu, and the tip of the status bar.
#[test]
fn the_view_gives_the_option_and_the_tip_of_the_status_bar() {
    let mut tips = Tips::default().picked(0);
    assert_eq!(
        tips.view(),
        Shown {
            off: false,
            status: TIPS[0]
        }
    );
    tips.update(Msg::Toggle);
    assert!(tips.view().off, "the option is on");
}

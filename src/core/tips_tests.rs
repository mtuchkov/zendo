//! The tips component alone (COMP-4).
use super::{Cmd, Msg, Out, Tips};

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

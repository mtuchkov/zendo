use super::*;
use crate::core::rekey::{Cmd as RekeyCmd, KeyTarget};

/// A command of the change of a key, with no layers.
fn rekey(ask: RekeyCmd) -> Cmd {
    Cmd::Rekey {
        ask,
        layers: Default::default(),
    }
}

// WRITE-1, REKEY-4: the write of the keys goes in the lane of the writes, in the order of the
// writes of the config; the question to the light model runs beside it, so that its wait holds
// no write.
#[test]
fn a_write_of_the_keys_is_in_order_and_a_question_is_not() {
    let key = crate::keys::KeySeq::parse("alt-t").expect("a key");
    let target = KeyTarget {
        pane: crate::keys::Pane::Global,
        action: "toggle_tree",
        key,
    };
    let write = RekeyCmd::Write {
        config: "config".into(),
        target,
        keys: vec![key],
        word: "w".into(),
    };
    assert!(rekey(write).in_order(), "a write of the keys");
    let api = crate::agent::api::Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let ask = RekeyCmd::Ask {
        api,
        generation: 1,
        prompt: "keys".into(),
    };
    assert!(!rekey(ask).in_order(), "a question to the light model");
}

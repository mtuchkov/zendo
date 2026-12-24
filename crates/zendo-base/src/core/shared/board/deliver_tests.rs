use super::{label, tagged};
use crate::core::shared::board::{Kind, Msg};

// BOARD-11: the agent gets the message in a tag; the chat shows the sender.
#[test]
fn a_message_is_tagged_for_the_agent_and_labeled_for_the_chat() {
    let m = Msg {
        id: "m1".into(),
        repo: "/r".into(),
        from: 3,
        to: Some("session:2".into()),
        kind: Kind::Task,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: "rebase".into(),
    };
    let t = tagged(&m);
    assert!(
        t.starts_with("<zendo_message from=\"3\" id=\"m1\" kind=\"task\" reply_to=\"session:3\""),
        "{t}"
    );
    assert!(
        t.trim_end().ends_with("</zendo_message>") && t.contains("\nrebase\n"),
        "{t}"
    );
    assert_eq!(label(&m, "oci"), "from 3 · oci · task: rebase");
    assert_eq!(label(&m, ""), "from 3 · task: rebase");
}

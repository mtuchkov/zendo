use super::*;
use crate::core::docs::large::{LargeCmd, Part, Scan};
use crate::text::windows::LineIndex;

const SHAPE: Shape = Shape { budget: 1024, margin: 4 };

/// The scan that `cmds` asks for.
fn scan_in(cmds: &[Cmd]) -> LargeCmd {
    cmds.iter().find_map(|cmd| if let Cmd::Large(ask @ LargeCmd::Index { .. }) = cmd { Some(ask.clone()) } else { None }).expect("a scan")
}

/// The good answer to the scan `ask` of a file of `lines` lines.
fn indexed(ask: &LargeCmd, lines: usize) -> LargeMsg {
    let LargeCmd::Index { doc, ticket, .. } = ask.clone() else { panic!("not a scan: {ask:?}") };
    let mut index = LineIndex::new(64);
    index.push("line\n".repeat(lines).as_bytes());
    LargeMsg::Indexed { doc, ticket, answer: Ok(Box::new(Scan { index, ..Scan::default() })), grown: false, more: false }
}

// DOC-28 (A6b read off the loop), A6W-25, A6W-26: the registry routes each answer to the owner of
// its document; a document that closed takes no answer, and its number is never given again, so
// that its late answer cannot reach the owner of a document that opened after it.
#[test]
fn an_answer_goes_to_the_owner_of_its_document() {
    let mut docs = LargeDocs::default();
    let (first, cmds) = docs.open("/docs/a.md".into(), SHAPE);
    let old = scan_in(&cmds);
    let (second, cmds) = docs.open("/docs/b.md".into(), SHAPE);
    assert_ne!(first, second);
    docs.update(indexed(&scan_in(&cmds), 7));
    assert_eq!((docs.get(first).unwrap().lines(), docs.get(second).unwrap().lines()), (None, Some(7)));
    assert!(docs.close(first).iter().any(|cmd| matches!(cmd, Cmd::Cancel(..))), "the scan that waits is cancelled");
    let (third, cmds) = docs.open("/docs/c.md".into(), SHAPE);
    assert!(![first, second].contains(&third), "a number is never given twice");
    assert!(docs.update(indexed(&old, 3)).is_empty());
    assert_eq!(docs.get(third).unwrap().lines(), None, "the late answer of a closed document is dropped");
    assert!(docs.show(third, 0..2).is_empty() && docs.get(first).is_none());
    docs.update(indexed(&scan_in(&cmds), 5));
    assert_eq!(docs.get(third).unwrap().lines(), Some(5));
}

// DOC-28 (A6b read off the loop), A6W-34: an answer of the runtime goes from `step` through the
// docs group to the owner of its document, which asks for its first reads.
#[test]
fn an_answer_goes_through_the_step_to_its_owner() {
    let at = crate::testing::now();
    let mut app = crate::core::app::new::tests::app();
    let open = app.docs.update(crate::core::docs::Msg::Large(LargeEvent::Open { path: "/docs/big.md".into(), shape: SHAPE }));
    let scan = open.into_iter().find_map(|out| if let crate::core::docs::Out::Cmd(Cmd::Large(ask @ LargeCmd::Index { .. })) = out { Some(ask) } else { None }).expect("the scan");
    let cmds = crate::core::app::step::update(&mut app, crate::core::app::Msg::Large(indexed(&scan, 7)), at);
    assert!(cmds.iter().any(|cmd| matches!(cmd, Cmd::Large(LargeCmd::Read { part: Part::Head, .. }))), "{cmds:?}");
}

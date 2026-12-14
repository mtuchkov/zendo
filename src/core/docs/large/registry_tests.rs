use super::{LargeDocs, Msg, News, Out, Shape, Step};
use crate::core::docs::large::{LargeCmd, Part, Scan};
use crate::text::windows::LineIndex;

const SHAPE: Shape = Shape {
    budget: 1024,
    margin: 4,
};

/// The scan that `outs` asks for.
fn scan_in(outs: &[Out]) -> LargeCmd {
    outs.iter()
        .find_map(|out| {
            if let Out::Do(ask @ LargeCmd::Index { .. }) = out {
                Some(ask.clone())
            } else {
                None
            }
        })
        .expect("a scan")
}

/// The good answer to the scan `ask` of a file of `lines` lines.
fn indexed(ask: &LargeCmd, lines: usize) -> News {
    let LargeCmd::Index { doc, ticket, .. } = ask.clone() else {
        panic!("not a scan: {ask:?}")
    };
    let mut index = LineIndex::new(64);
    index.push("line\n".repeat(lines).as_bytes());
    News::Indexed {
        doc,
        ticket,
        answer: Ok(Box::new(Scan {
            index,
            ..Scan::default()
        })),
        grown: false,
        more: false,
    }
}

// DOC-28 (A6b read off the loop), A6W-25, A6W-26: the registry routes each answer to the owner of
// its document; a document that closed takes no answer, and its number is never given again, so
// that its late answer cannot reach the owner of a document that opened after it.
#[test]
fn an_answer_goes_to_the_owner_of_its_document() {
    let mut docs = LargeDocs::default();
    let (first, outs) = docs.open("/docs/a.md".into(), SHAPE);
    let old = scan_in(&outs);
    let (second, outs) = docs.open("/docs/b.md".into(), SHAPE);
    assert_ne!(first, second);
    docs.update(Msg::News(indexed(&scan_in(&outs), 7)));
    assert_eq!(
        (
            docs.get(first).unwrap().lines(),
            docs.get(second).unwrap().lines()
        ),
        (None, Some(7))
    );
    assert!(
        docs.close(first)
            .iter()
            .any(|out| matches!(out, Out::Cancel { .. })),
        "the scan that waits is cancelled"
    );
    let (third, outs) = docs.open("/docs/c.md".into(), SHAPE);
    assert!(
        ![first, second].contains(&third),
        "a number is never given twice"
    );
    assert!(docs.update(Msg::News(indexed(&old, 3))).is_empty());
    assert_eq!(
        docs.get(third).unwrap().lines(),
        None,
        "the late answer of a closed document is dropped"
    );
    assert!(docs.show(third, 0..2).is_empty() && docs.get(first).is_none());
    docs.update(Msg::News(indexed(&scan_in(&outs), 5)));
    assert_eq!(docs.get(third).unwrap().lines(), Some(5));
}

// COMP-3, COMP-4, TICKET-7: the large documents tell their parent what they need with their own
// out-messages, and name no command of the root: the scan of a document that opens, the cancel of
// the scan that waits when the document closes, and the words of a step of write mode that does
// not go.
#[test]
fn the_large_documents_ask_with_their_own_out_messages() {
    let mut docs = LargeDocs::default();
    let open = docs.update(Msg::Open {
        path: "/docs/a.md".into(),
        shape: SHAPE,
    });
    let [Out::Do(LargeCmd::Index { doc, ticket, .. })] = &open[..] else {
        panic!("one scan: {open:?}")
    };
    let closed = docs.update(Msg::Close(*doc));
    assert!(
        matches!(&closed[..], [Out::Cancel { doc: d, part: Part::Index, ticket: t }] if d == doc && t == ticket),
        "{closed:?}"
    );
    docs.update(Msg::View {
        path: "/docs/b.md".into(),
        shape: SHAPE,
        height: 10,
    });
    let start = docs.update(Msg::Write {
        step: Step::Start,
        height: 10,
    });
    assert!(
        matches!(&start[..], [Out::Flash(words)] if !words.is_empty()),
        "write mode waits for the scan: {start:?}"
    );
}

// DOC-28 (A6b read off the loop), A6W-34, COMP-6: an answer of the runtime goes from `step`
// through the news of the docs group to the owner of its document, which asks for its first
// reads.
#[test]
fn an_answer_goes_through_the_step_to_its_owner() {
    let at = crate::testing::now();
    let mut app = crate::core::app::new::tests::app();
    let open = app.docs.update(
        crate::core::docs::Msg::Large(Msg::Open {
            path: "/docs/big.md".into(),
            shape: SHAPE,
        }),
        at,
    );
    let scan = open
        .into_iter()
        .find_map(|out| {
            if let crate::core::docs::Out::Large(Out::Do(ask @ LargeCmd::Index { .. })) = out {
                Some(ask)
            } else {
                None
            }
        })
        .expect("the scan");
    let answer = crate::core::app::Msg::Docs(crate::core::docs::News::Large(indexed(&scan, 7)));
    let cmds = crate::core::app::step::update(&mut app, answer, at);
    assert!(
        cmds.iter().any(|cmd| matches!(
            cmd,
            crate::core::app::Cmd::Large(LargeCmd::Read {
                part: Part::Head,
                ..
            })
        )),
        "{cmds:?}"
    );
}

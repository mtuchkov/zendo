use super::{BTreeMap, DocLog, Loglet, Loglets, Shared, SharedLog};
use crate::text::ot::Op;
use zendo_test_support::testing;

fn doc(text: &str) -> SharedLog {
    let mut log = Loglet::default();
    log.record(Op::diff("", text));
    SharedLog::new(DocLog {
        text: text.into(),
        log,
        at: testing::clock().1,
    })
}

// UNDO-4, FILES-146: the file holds its form and the number of its write first, then the loglets
// of each workspace by document, and gives them back.
#[test]
fn the_file_holds_the_loglets_by_workspace_and_document() {
    let file = Loglets::of(BTreeMap::from([("docs/a.md".to_string(), doc("ab"))]));
    let text = file.text();
    assert!(text.starts_with(r#"{"v":1,"gen":0,"#), "{text}");
    let json: serde_json::Value = serde_json::from_str(&text).expect("the text of the file");
    assert_eq!(json["ws"]["0"]["docs"]["docs/a.md"]["text"], "ab", "{json}");
    let back: Loglets = serde_json::from_str(&file.text()).expect("the loglets");
    let doc = back.get("docs/a.md").expect("the loglet");
    assert_eq!((doc.text.as_str(), doc.log.len()), ("ab", 1));
}

// BUDGET-1: a copy of the loglets shares the text of each document.
#[test]
fn a_copy_shares_the_texts() {
    let file = Loglets::of(BTreeMap::from([("docs/a.md".to_string(), doc("ab"))]));
    let copy = file.clone();
    let (a, b) = (
        &file.get("docs/a.md").expect("the loglet").text,
        &copy.get("docs/a.md").expect("the copy").text,
    );
    assert!(Shared::same(a, b));
}

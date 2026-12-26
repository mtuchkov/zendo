//! The answers about symbols as zendo types: the occurrences of a name (part of NAV-28), the calls
//! of a function (part of NAV-29, NAV-33) and the symbols of the project (part of NAV-29, NAV-37).

use super::{
    Access, Encoding, Occurrence, PathBuf, Value, call_item_json, files, json, letter, occurrences,
    raws, symbol_params, symbols,
};
use std::path::Path;

fn range(line: u32, from: u32, to: u32) -> Value {
    json!({"start": {"line": line, "character": from}, "end": {"line": line, "character": to}})
}

/// The lines of the files of the tests: `b.rs` has `漢` before its names.
fn lines(path: &Path, line: usize) -> Option<String> {
    (path == Path::new("/r/b.rs"))
        .then(|| ["fn main() {}", "    漢 x = x + 1"][line.min(1)].to_string())
}

// NAV-28: each highlight is an occurrence in chars, with its access; text where the server gives
// no kind.
#[test]
fn a_highlight_is_an_occurrence_in_chars_with_its_access() {
    let result = json!([{"range": range(1, 8, 9), "kind": 3}, {"range": range(1, 12, 13), "kind": 2}, {"range": range(0, 3, 7)}]);
    let line = |n: usize| lines(Path::new("/r/b.rs"), n);
    let got = occurrences(&result, Encoding::Utf8, &line);
    let want = [
        Occurrence {
            line: 1,
            from: 6,
            to: 7,
            access: Access::Write,
        },
        Occurrence {
            line: 1,
            from: 10,
            to: 11,
            access: Access::Read,
        },
        Occurrence {
            line: 0,
            from: 3,
            to: 7,
            access: Access::Text,
        },
    ];
    assert_eq!(got, want, "8 bytes are 6 chars");
    assert!(
        occurrences(&Value::Null, Encoding::Utf8, &line).is_empty(),
        "null is none"
    );
}

fn item(name: &str, file: &str, line: u32) -> Value {
    json!({"name": name, "kind": 12, "detail": format!("fn {name}()"), "uri": format!("file:///r/{file}"), "range": range(line, 0, 9), "selectionRange": range(line, 3, 6)})
}

// NAV-29: a caller is the function that calls, at the place of the call in its own file; it keeps
// its item for the next level (NAV-33).
#[test]
fn a_caller_is_the_calling_function_at_the_place_of_the_call() {
    let result = json!([{"from": item("open", "b.rs", 0), "fromRanges": [range(1, 8, 9)]}]);
    let raws = raws(&result, Some((false, &item("x", "c.rs", 4))));
    assert_eq!(files(&raws), [PathBuf::from("/r/b.rs")]);
    let got = symbols(raws, Encoding::Utf8, &lines);
    assert_eq!(
        (got[0].kind, got[0].name.as_str(), got[0].container.as_str()),
        ('F', "open", "fn open()")
    );
    assert_eq!(
        (
            got[0].place.path.as_path(),
            got[0].place.line,
            got[0].place.column
        ),
        (Path::new("/r/b.rs"), 1, 6)
    );
    assert_eq!(
        got[0].item.as_ref().map(call_item_json),
        Some(item("open", "b.rs", 0))
    );
}

// NAV-29: a callee is the function that is called, at the place of the call in the file of the
// function that calls it.
#[test]
fn a_callee_is_the_called_function_at_the_place_of_the_call() {
    let result = json!([{"to": item("new", "d.rs", 9), "fromRanges": [range(1, 12, 13)]}]);
    let got = symbols(
        raws(&result, Some((true, &item("main", "b.rs", 0)))),
        Encoding::Utf8,
        &lines,
    );
    assert_eq!(
        (
            got[0].name.as_str(),
            got[0].place.path.as_path(),
            got[0].place.line,
            got[0].place.column
        ),
        ("new", Path::new("/r/b.rs"), 1, 10)
    );
    let none = json!([{"to": item("new", "d.rs", 9), "fromRanges": []}]);
    let got = symbols(
        raws(&none, Some((true, &item("main", "b.rs", 0)))),
        Encoding::Utf8,
        &lines,
    );
    assert_eq!(
        (
            got[0].place.path.as_path(),
            got[0].place.line,
            got[0].place.column
        ),
        (Path::new("/r/d.rs"), 9, 3),
        "no range: the name of the function"
    );
}

// NAV-29: a symbol of the project has its kind, its name, its container and its place.
#[test]
fn a_symbol_of_the_project_has_its_kind_name_container_and_place() {
    let result = json!([
        {"name": "Store", "kind": 23, "containerName": "zendo::docs", "location": {"uri": "file:///r/b.rs", "range": range(1, 8, 13)}},
        {"name": "String", "kind": 23, "containerName": "std::string", "location": {"uri": "file:///r/s.rs"}},
    ]);
    let got = symbols(raws(&result, None), Encoding::Utf8, &lines);
    assert_eq!(
        (
            got[0].kind,
            got[0].name.as_str(),
            got[0].container.as_str(),
            got[0].place.column
        ),
        ('S', "Store", "zendo::docs", 6)
    );
    assert_eq!(
        (
            got[1].place.line,
            got[1].place.column,
            got[1].item.is_none()
        ),
        (0, 0, true),
        "a location with no range is the top of its file"
    );
}

// NAV-37: the dependencies come with the scope of rust-analyzer, and every kind of symbol.
#[test]
fn the_params_of_the_symbols_name_the_scope() {
    assert_eq!(symbol_params("sto", false)["searchScope"], "workspace");
    assert_eq!(
        symbol_params("sto", true)["searchScope"],
        "workspaceAndDependencies"
    );
    assert_eq!(symbol_params("sto", true)["searchKind"], "allSymbols");
}

// NAV-29: each row shows the kind of its symbol as one letter.
#[test]
fn each_kind_has_a_letter() {
    assert_eq!(
        [
            letter(23),
            letter(12),
            letter(6),
            letter(11),
            letter(2),
            letter(99)
        ],
        ['S', 'F', 'f', 'T', 'M', '·']
    );
}

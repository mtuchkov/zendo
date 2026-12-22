//! The searches of code without a server: what the query line of the Symbols tab names, and the
//! rows of the places that the server gives with no symbol.
use super::{Found, Kind, title, use_of};

// NAV-29: the query line names what code asked, about which name.
#[test]
fn the_query_line_names_what_code_asked() {
    assert_eq!(title(Kind::References, "Store"), "uses of Store");
    assert_eq!(title(Kind::Implementation, "Tab"), "implementations of Tab");
    assert_eq!(title(Kind::Callers, "open"), "callers of open");
    assert_eq!(title(Kind::Callees, "open"), "callees of open");
}

// NAV-29: a use has the name, the text of its line in place of a container, and its place.
#[test]
fn a_use_shows_the_name_and_its_line() {
    let place = Found {
        path: "/r/src/main.rs".into(),
        line: 4,
        column: 12,
        text: "    let _ = Store::new();".into(),
    };
    let row = use_of("Store", place.clone());
    assert_eq!(
        (
            row.kind,
            row.name.as_str(),
            row.container.as_str(),
            row.place,
            row.item
        ),
        ('·', "Store", "let _ = Store::new();", place, None)
    );
}

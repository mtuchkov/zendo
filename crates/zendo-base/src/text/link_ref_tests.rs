use super::{Target, links_at, name_at, slug};

fn path(p: &str, line: Option<u32>, col: Option<u32>) -> Target {
    Target::Path {
        path: p.into(),
        line,
        col,
    }
}

/// The targets of the candidates at `col`, best first.
fn at(text: &str, col: usize) -> Vec<Target> {
    links_at(text, col).into_iter().map(|f| f.target).collect()
}

#[test]
fn a_path_with_a_line_gives_the_path_and_the_line() {
    // LINK-3: the parser gives the candidate; the resolver checks the file.
    let t = "see src/a.rs:3 and src/b.rs:4";
    assert_eq!(at(t, 6)[0], path("src/a.rs", Some(3), None));
    assert_eq!(at(t, 21)[0], path("src/b.rs", Some(4), None));
    assert!(
        at(t, 1)
            .iter()
            .all(|t| *t != path("src/a.rs", Some(3), None)),
        "not on the link"
    );
}

#[test]
fn each_common_line_reference_is_read() {
    // LINK-6
    let cases = [
        ("a.rs:12", Some(12), None),
        ("a.rs:12:5", Some(12), Some(5)),
        ("a.rs:12-20", Some(12), None),
        ("a.rs#L12", Some(12), None),
        ("a.rs#L12-L20", Some(12), None),
        ("a.rs#L12C5", Some(12), Some(5)),
        ("a.rs(12)", Some(12), None),
        ("a.rs(12,5)", Some(12), Some(5)),
        ("a.rs", None, None),
    ];
    for (text, line, col) in cases {
        assert_eq!(at(text, 1)[0], path("a.rs", line, col), "{text}");
    }
}

#[test]
fn a_python_trace_names_the_file_and_the_line() {
    // LINK-6
    let t = r#"  File "/x/y z.py", line 42, in main"#;
    assert_eq!(at(t, 10)[0], path("/x/y z.py", Some(42), None));
    assert_eq!(
        at(t, 22)[0],
        path("/x/y z.py", Some(42), None),
        "on the line number"
    );
}

#[test]
fn trailing_marks_give_shorter_candidates() {
    // LINK-3: the longest form whose file exists wins, so the parser gives each form.
    let t = "open docs/a.md.";
    let all = at(t, 7);
    assert_eq!(all[0], path("docs/a.md.", None, None));
    assert!(all.contains(&path("docs/a.md", None, None)));
    let t = "(see `src/x.rs:9`)";
    assert_eq!(at(t, 9)[0], path("src/x.rs", Some(9), None));
}

#[test]
fn a_markdown_link_gives_its_target_on_the_text_and_on_the_target() {
    // LINK-5
    let t = "read [the spec](docs/s.md#L7) now";
    for col in [6, 12, 20] {
        let f = &links_at(t, col)[0];
        assert_eq!(f.target, path("docs/s.md", Some(7), None), "col {col}");
        assert!(f.explicit);
    }
    assert_eq!(
        at("[x](https://e.com/a)", 1)[0],
        Target::Url("https://e.com/a".into())
    );
    assert_eq!(at("<docs/s.md>", 3)[0], path("docs/s.md", None, None));
    assert_eq!(
        at("[x](file:///tmp/a.md)", 1)[0],
        path("/tmp/a.md", None, None)
    );
}

#[test]
fn a_note_link_gives_the_name() {
    // LINK-5, NOTE-11
    let t = "see [[my note]] here";
    let f = &links_at(t, 8)[0];
    assert_eq!(f.target, Target::Note("my note".into()));
    assert!(f.explicit);
}

#[test]
fn a_web_address_drops_the_mark_at_its_end() {
    // LINK-5
    assert_eq!(
        at("see https://example.com/x.", 8)[0],
        Target::Url("https://example.com/x".into())
    );
    assert_eq!(
        at("(http://e.com/a_(b))", 5)[0],
        Target::Url("http://e.com/a_(b)".into())
    );
    assert_eq!(
        at("go http://e.com, now", 6)[0],
        Target::Url("http://e.com".into())
    );
}

#[test]
fn home_and_absolute_paths_are_kept() {
    // LINK-5
    assert_eq!(at("~/n/a.md:3", 2)[0], path("~/n/a.md", Some(3), None));
    assert_eq!(at("/etc/hosts", 2)[0], path("/etc/hosts", None, None));
}

#[test]
fn columns_count_chars_not_bytes() {
    let t = "ünïcode → src/a.rs:2";
    assert_eq!(at(t, 12)[0], path("src/a.rs", Some(2), None));
    assert!(links_at(t, 2).is_empty());
}

#[test]
fn a_span_covers_the_link_in_chars() {
    let f = &links_at("ab src/a.rs:2 cd", 4)[0];
    assert_eq!((f.start, f.end), (3, 13));
}

#[test]
fn an_angle_word_is_no_link() {
    // LINK-5: `<String>` or `<br>` is no autolink; `<docs/s.md>` is.
    assert!(
        links_at("Vec<String>", 5)
            .iter()
            .all(|f| f.target != path("String", None, None) && !f.explicit)
    );
    assert!(links_at("a <br> b", 3).is_empty());
    assert_eq!(at("<docs/s.md>", 3)[0], path("docs/s.md", None, None));
}

#[test]
fn a_link_to_a_heading_names_the_heading() {
    // JUMP-3: the heading of the same document, or of another one.
    let heading = |p: &str, s: &str| Target::Heading {
        path: p.into(),
        slug: s.into(),
    };
    assert_eq!(at("[x](#the-plan)", 1)[0], heading("", "the-plan"));
    assert_eq!(
        at("[x](docs/b.md#intro)", 1)[0],
        heading("docs/b.md", "intro")
    );
    assert_eq!(
        at("[x](docs/b.md#L4)", 1)[0],
        path("docs/b.md", Some(4), None),
        "a line is no heading"
    );
    assert!(links_at("[x](#)", 1).is_empty());
}

#[test]
fn a_heading_has_the_slug_of_github() {
    // JUMP-3
    assert_eq!(slug("Assignment."), "assignment");
    assert_eq!(slug("The plan: step 2 (draft)"), "the-plan-step-2-draft");
    assert_eq!(slug("Über  große_Dinge"), "über--große_dinge");
}

// FILES-122: a link to a name gives the char of the name; a link to a web address or a path, or a
// char out of a link, gives none.
#[test]
fn a_link_to_a_name_gives_the_char_of_the_name() {
    let text = "/// See [`Note`], [Store] and [the note](crate::Note), [docs](docs/notes.md).";
    let at = |s: &str| {
        text.find(s)
            .map(|b| text[..b].chars().count())
            .expect("in the text")
    };
    assert_eq!(name_at(text, at("[`Note`]")), Some(at("Note`]")));
    assert_eq!(name_at(text, at("Note`]") + 2), Some(at("Note`]")));
    assert_eq!(name_at(text, at("Store")), Some(at("Store")));
    assert_eq!(name_at(text, at("the note")), Some(at("crate::Note")));
    assert_eq!(name_at(text, at("[docs]") + 1), None, "a path");
    assert_eq!(name_at(text, at("See")), None);
}

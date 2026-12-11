use super::*;

fn kinds() -> CodeKinds {
    let syntaxes: Vec<(&str, Vec<String>)> = vec![
        ("Rust", vec!["rs".into()]),
        ("Makefile", vec!["Makefile".into(), "mk".into()]),
        ("Plain Text", vec!["txt".into()]),
        ("Markdown", vec!["md".into(), "markdown".into()]),
        ("Proto Text", vec!["pb.txt".into(), "textpb".into()]),
    ];
    CodeKinds::of(syntaxes.iter().map(|(n, e)| (*n, e.as_slice())))
}

// FIND-50: a file is code by the longest end of its name that a syntax names: `a.pb.txt` is the
// plugin syntax, `a.txt` is plain text.
#[test]
fn the_longest_end_of_the_name_decides() {
    let k = kinds();
    assert!(k.is_code(Path::new("src/a.pb.txt")));
    assert!(!k.is_code(Path::new("src/a.txt")));
    assert!(k.is_code(Path::new("src/x.y.rs")));
}

// FIND-50: the whole name counts, as `Makefile`.
#[test]
fn the_whole_name_counts() {
    let k = kinds();
    assert!(k.is_code(Path::new("Makefile")));
    assert!(!k.is_code(Path::new("README")), "no syntax names it");
}

// FIND-50: markdown and plain text are no code; a markdown file stays no code also when a syntax of
// code names `md`, and an extension that a syntax of code names is code, as the colors take it.
#[test]
fn markdown_and_plain_text_are_no_code() {
    assert!(!kinds().is_code(Path::new("a.txt")));
    assert!(!kinds().is_code(Path::new("a.markdown")));
    let syntaxes: Vec<(&str, Vec<String>)> = vec![("Markdown", vec!["md".into()]), ("Plain Text", vec!["txt".into()]), ("Plugin", vec!["md".into(), "txt".into()])];
    let k = CodeKinds::of(syntaxes.iter().map(|(n, e)| (*n, e.as_slice())));
    assert!(!k.is_code(Path::new("a.md")), "a markdown file is never code");
    assert!(k.is_code(Path::new("a.txt")), "a plugin of code names txt");
}

// FIND-50: letter case does not count, as for the colors.
#[test]
fn letter_case_does_not_count() {
    let k = kinds();
    assert!(k.is_code(Path::new("A.RS")));
    assert!(k.is_code(Path::new("MAKEFILE")));
    assert!(!k.is_code(Path::new("README.MD")));
}

// FIND-50: the syntaxes of zendo come with it: Rust and TOML are code, markdown is not.
#[test]
fn the_syntaxes_of_zendo_are_known() {
    let k = CodeKinds::load(&std::env::temp_dir().join(format!("zendo-no-plugins-{}", crate::runtime::test_folder::tag())));
    assert!(k.is_code(Path::new("src/main.rs")));
    assert!(k.is_code(Path::new("Cargo.toml")));
    assert!(!k.is_code(Path::new("docs/a.md")));
    assert!(!k.is_code(Path::new("notes.txt")));
    for f in ["a.ts", "b.tsx", "c.ini", "Dockerfile", "d.conf"] {
        assert!(k.is_code(Path::new(f)), "{f}: zendo colors it as code");
    }
}

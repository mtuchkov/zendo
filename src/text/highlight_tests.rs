use super::*;

fn kinds(lang: &str, code: &str) -> Vec<(Kind, String)> {
    let lines: Vec<String> = code.lines().map(str::to_string).collect();
    pieces(lang, &lines).unwrap_or_default().into_iter().flatten().collect()
}

#[test]
fn the_default_languages_are_on() {
    for (lang, code, want) in [
        ("rust", "fn main() { let x = 42; } // c", Kind::Keyword),
        ("sh", "echo \"hi\" # note", Kind::String),
        ("python", "def f():\n    return 1", Kind::Keyword),
        ("go", "package main", Kind::Keyword),
        ("java", "public class A {}", Kind::Keyword),
        ("yaml", "name: zendo", Kind::Name),
        ("json", "{\"a\": 1}", Kind::Constant),
    ] {
        let k = kinds(lang, code);
        assert!(k.iter().any(|(kind, _)| *kind == want), "{lang}: {k:?}");
        assert_eq!(k.iter().map(|(_, s)| s.as_str()).collect::<String>(), code.replace('\n', ""), "{lang}: no text lost");
    }
    assert!(pieces("ruby", &["puts 1".into()]).is_none(), "ruby is not on by default");
    assert!(pieces("nonsense", &["x".into()]).is_none());
}

#[test]
fn a_language_is_on_by_config_or_by_plugin_file() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-syntax-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("ears.sublime-syntax"),
        "%YAML 1.2\n---\nname: EARS\nfile_extensions: [ears]\nscope: source.ears\ncontexts:\n  main:\n    - match: '\\b(WHEN|SHALL)\\b'\n      scope: keyword.control.ears\n",
    )
    .unwrap();
    std::fs::write(dir.join("broken.sublime-syntax"), "not: [yaml").unwrap();
    let e = build(Some(&Config { languages: Some(vec!["ruby".into(), "klingon".into()]), ..Config::default() }), &dir);
    assert!(e.on.contains("Ruby") && e.on.contains("EARS") && !e.on.contains("Rust"), "{:?}", e.on);
    assert_eq!(e.problems.len(), 2, "{:?}", e.problems);
    let _ = std::fs::remove_dir_all(&dir);
}

// FILES-21: a whole file in the note pane: every language that zendo knows, TOML too, and the file name when
// the file has no extension.
#[test]
fn a_whole_file_uses_every_language_that_zendo_knows() {
    let flat = |lang: &str, code: &str| -> Vec<(Kind, String)> {
        let lines: Vec<String> = code.lines().map(str::to_string).collect();
        file_pieces(lang, &lines).unwrap_or_default().into_iter().flatten().collect()
    };
    for (lang, code, want) in [
        ("rb", "def f; end", Kind::Keyword),
        ("toml", "[package]\nname = \"zendo\" # c", Kind::String),
        ("toml", "[package]", Kind::Name),
        ("ts", "const x = 1;", Kind::Keyword),
        ("Makefile", "all:\n\techo hi # c", Kind::Comment),
    ] {
        let k = flat(lang, code);
        assert!(k.iter().any(|(kind, _)| *kind == want), "{lang}: {k:?}");
        assert_eq!(k.iter().map(|(_, s)| s.as_str()).collect::<String>(), code.replace('\n', ""), "{lang}: no text lost");
    }
    assert!(pieces("rb", &["def f; end".into()]).is_none(), "a fence in a note still uses only the languages that are on");
}

// SYNTAX-9: a plugin that refers to a syntax that zendo does not have is a problem that doctor names;
// with the syntax that it refers to, it is not.
#[test]
fn doctor_names_a_missing_referenced_syntax() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-syntax-ref-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("outer.sublime-syntax"),
        "%YAML 1.2\n---\nname: Outer\nfile_extensions: [outer]\nscope: source.outer\ncontexts:\n  main:\n    - match: '='\n      push: value\n  value:\n    - include: scope:text.inner#value_or_pop\n",
    )
    .unwrap();
    let e = build(None, &dir);
    let named: Vec<&String> = e.problems.iter().filter(|p| p.contains("outer.sublime-syntax") && p.contains("text.inner")).collect();
    assert_eq!(named.len(), 1, "{:?}", e.problems);
    std::fs::write(
        dir.join("inner.sublime-syntax"),
        "%YAML 1.2\n---\nname: Inner\nscope: text.inner\nhidden: true\ncontexts:\n  main: []\n  value_or_pop:\n    - match: '(?=\\S)'\n      pop: true\n",
    )
    .unwrap();
    let e = build(None, &dir);
    assert!(e.problems.is_empty(), "{:?}", e.problems);
    let _ = std::fs::remove_dir_all(&dir);
}

// SYNTAX-5: a syntax that comes into the plugin folder shows its colors after a reload, with no
// restart; the look at the folder sees it come. The syntaxes are global to the process: nextest
// runs each test in a process of its own.
#[test]
fn a_new_syntax_file_shows_colors_without_restart() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-syntax-reload-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    crate::text::syntaxes::init_at(None, dir.clone());
    let code = vec!["WHEN it rains".to_string()];
    assert!(pieces("ears", &code).is_none());
    let before = crate::runtime::syntax_stamp(&dir);
    let carry = start("rust", false).unwrap();
    std::fs::write(
        dir.join("ears.sublime-syntax"),
        "%YAML 1.2\n---\nname: EARS\nfile_extensions: [ears]\nscope: source.ears\ncontexts:\n  main:\n    - match: '\\b(WHEN|SHALL)\\b'\n      scope: keyword.control.ears\n",
    )
    .unwrap();
    assert_ne!(crate::runtime::syntax_stamp(&dir), before, "the look sees the new file");
    let old = generation();
    reload();
    assert!(generation() > old);
    let kinds: Vec<Kind> = pieces("ears", &code).unwrap().into_iter().flatten().map(|(k, _)| k).collect();
    assert!(kinds.contains(&Kind::Keyword), "{kinds:?}");
    assert!(carry.pieces(["fn main() {}"]).is_none(), "a parse state of the old syntaxes does not go on");
    let _ = std::fs::remove_dir_all(&dir);
}

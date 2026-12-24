use super::{FIX_PROMPT, FORMAT, check, quick_fix};
use crate::core::shared::structure::{Entry, Structure};
use std::path::Path;
use std::{env, fs};
use zendo_test_support::test_folder;

const EXAMPLE: &str = r#"
[meta]
date = "2026-01-01"

[project]
name = "x"
claude = "Write in English."

[[entry]]
path = "docs/design"
label = "Design"
about = "Design notes."
claude = "Write each decision with its reason."
main = true

[[entry]]
path = "docs"
about = "Documentation."
claude = "Keep the documents short."

[[entry]]
path = "generated/*"
about = "Generated files."
claude = "Do not edit generated files."
"#;

#[test]
fn parses_and_finds_rules_from_general_to_specific() {
    let s: Structure = toml::from_str(EXAMPLE).unwrap();
    assert_eq!(
        s.main().map(|e| e.label()).collect::<Vec<_>>(),
        vec!["Design"]
    );
    let rules = s.rules_for(Path::new("docs/design/a.md"));
    let docs = rules.find("- docs:").unwrap();
    let design = rules.find("- docs/design:").unwrap();
    assert!(rules.starts_with("Project rules:\nWrite in English."));
    assert!(docs < design, "{rules}");
    assert_eq!(
        s.about(Path::new("docs/design/a.md")),
        Some("Design notes.")
    );
    assert_eq!(s.about(Path::new("docs/guide.md")), Some("Documentation."));
}

#[test]
fn globs_cover_paths_inside() {
    let s: Structure = toml::from_str(EXAMPLE).unwrap();
    assert!(
        s.rules_for(Path::new("generated/api/index.md"))
            .contains("Do not edit generated files.")
    );
    assert!(
        !s.rules_for(Path::new("src/api/index.md"))
            .contains("generated files")
    );
}

#[test]
fn checks_find_what_zendo_does_not_understand() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-structure-check-{}", test_folder::tag())),
    );
    fs::create_dir_all(root.join("docs/specs")).unwrap();
    let text = "extra = 1\n[project]\nowner = \"x\"\n[[entry]]\npath = \"docs/specs\"\nmain = true\n[[entry]]\npath = \"./docs\"\ndescription = \"d\"\n[[entry]]\npath = \"docs/specs\"\n[[entry]]\npath = \"nope\"\nmain = true\n[[entry]]\npath = \"out/*\"\nmain = true\n";
    let r = check(text, &root);
    let all: Vec<String> = r
        .issues
        .iter()
        .map(|i| format!("{}: {}", i.at, i.what))
        .collect();
    let has = |s: &str| all.iter().any(|x| x.contains(s));
    assert!(has("top level: unknown key `extra`"), "{all:#?}");
    assert!(has("[project]: unknown key `owner`"));
    assert!(has("unknown key `description`; did you mean `about`?"));
    assert!(has("without `/`, `./`"));
    assert!(has("the same path"));
    assert!(has(
        "entry 4 (nope): a main entry names a path that does not exist"
    ));
    assert!(has("cannot have `*`"));
    assert!(check("not toml = = 1", &root).parsed.is_err());
}

#[test]
fn quick_fix_renames_keys_and_paths_and_keeps_comments() {
    let text = "# my file\n[[entry]]\n# the specs\npath = \"./docs/specs/\"\ndescription = \"Specs.\" # why\ninstructions = \"Keep it.\"\nmain = \"yes\"\n";
    let (fixed, changed) = quick_fix(text).unwrap();
    assert!(
        fixed.contains("# my file") && fixed.contains("# the specs") && fixed.contains("# why"),
        "{fixed}"
    );
    let st: Structure = toml::from_str(&fixed).unwrap();
    let e = &st.entries[0];
    assert_eq!(e.path(), "docs/specs/");
    assert_eq!(e.about.as_deref(), Some("Specs."));
    assert_eq!(e.claude.as_deref(), Some("Keep it."));
    assert!(e.main);
    assert_eq!(changed.len(), 4, "{changed:?}");
    assert!(quick_fix(&fixed).is_none());
}

#[test]
fn the_embedded_format_example_is_valid() {
    let toml_block = FORMAT
        .split("```toml")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let st: Structure = toml::from_str(toml_block).unwrap();
    assert_eq!(st.main().count(), 3);
    assert!(
        st.entries.iter().any(|e| e.is_group()),
        "the example has a list of paths"
    );
    assert!(FIX_PROMPT.contains("{{FILE}}") && FIX_PROMPT.contains("{{FORMAT}}"));
}

#[test]
fn label_defaults_to_the_last_part() {
    let e = Entry {
        paths: vec!["docs/architecture/decisions/".into()],
        label: None,
        about: None,
        claude: None,
        main: true,
        words: None,
        template: None,
    };
    assert_eq!(e.label(), "decisions");
}

// STRUCT-13: an entry can name the template of the new documents in its folder.
#[test]
fn a_folder_names_its_template() {
    let text = "[project]\nname = \"x\"\n[[entry]]\npath = \"docs\"\n[[entry]]\npath = \"docs/specs\"\ntemplate = \"docs/templates/spec.md\"\n[[entry]]\npath = \"docs/adr\"\ntemplate = \"docs/templates/adr.md\"\n";
    let s: Structure = toml::from_str(text).unwrap();
    assert_eq!(
        s.template_for(Path::new("docs/specs/new.md")),
        Some("docs/templates/spec.md")
    );
    assert_eq!(
        s.template_for(Path::new("docs/specs/deep/new.md")),
        Some("docs/templates/spec.md")
    );
    assert_eq!(s.template_for(Path::new("docs/other.md")), None);
    let all: Vec<(String, String)> = s
        .templates()
        .map(|(t, at)| (t.to_string(), at.to_string()))
        .collect();
    assert_eq!(
        all,
        vec![
            ("docs/templates/spec.md".into(), "docs/specs".into()),
            ("docs/templates/adr.md".into(), "docs/adr".into())
        ]
    );
}

// STRUCT-14: rules name an entry by its label, so two entries cannot have the same label.
#[test]
fn a_label_in_two_entries_is_an_issue() {
    // A folder of its own that does not exist: the check reads no folder that other programs share.
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-structure-labels-{}", test_folder::tag())),
    );
    let text = "[[entry]]\npath = \"a\"\nlabel = \"Code reviews\"\n[[entry]]\npath = \"b\"\nlabel = \"code reviews\"\n[[entry]]\npath = \"c/*\"\n[[entry]]\npath = \"d/*\"\n";
    let all: Vec<String> = check(text, &root)
        .issues
        .iter()
        .map(|i| format!("{}: {}", i.at, i.what))
        .collect();
    assert_eq!(
        all,
        vec!["entry 2 (b): the label \"code reviews\" is in another entry".to_string()]
    );
}

// STRUCT-13: a template that is not there is a problem that `zendo doctor` shows.
#[test]
fn a_missing_template_is_an_issue() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-structure-tmpl-{}", test_folder::tag())),
    );
    fs::create_dir_all(root.join("docs/specs")).unwrap();
    let r = check(
        "[project]\nname = \"x\"\n[[entry]]\npath = \"docs/specs\"\ntemplate = \"docs/templates/none.md\"\n",
        &root,
    );
    assert!(
        r.issues.iter().any(|i| i.what.contains("template")),
        "{:?}",
        r.issues.iter().map(|i| &i.what).collect::<Vec<_>>()
    );
    let _ = fs::remove_dir_all(&root);
}

// STRUCT-15: an entry can have a list of paths; a main list can have `*`; each path is checked.
#[test]
fn an_entry_can_have_a_list_of_paths() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-structure-group-{}", test_folder::tag())),
    );
    fs::create_dir_all(root.join("docs/adr")).unwrap();
    let text = "[[entry]]\npath = [\"docs/adr\", \"svc/*/docs/adr\"]\nlabel = \"Decisions\"\nmain = true\n[[entry]]\npath = [\"docs/none\", \"./x\"]\nmain = true\n";
    let r = check(text, &root);
    let s = r.parsed.as_ref().unwrap();
    assert!(s.entries[0].is_group() && s.entries[0].covers(Path::new("svc/orders/docs/adr/1.md")));
    assert_eq!(s.main().count(), 2, "a list with `*` is a main material");
    let all: Vec<String> = r.issues.iter().map(|i| i.what.clone()).collect();
    assert_eq!(all.len(), 3, "{all:?}");
    assert!(
        all.iter().any(|w| w.contains("does not exist"))
            && all.iter().any(|w| w.contains("relative")),
        "{all:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-34, FIND-35: `tag_patterns` is a list in `[project]`; a pattern that does not compile is an
// issue.
#[test]
fn a_bad_tag_pattern_falls_back() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-structure-tags-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let good = check(
        "[project]\ntag_patterns = [\"REQ_[0-9]+\", \"ADR-[0-9]{4}\"]\n",
        &root,
    );
    assert!(good.ok(), "{:?}", good.issues);
    assert_eq!(
        good.parsed.unwrap().project.tag_patterns,
        Some(vec!["REQ_[0-9]+".to_string(), "ADR-[0-9]{4}".to_string()])
    );
    let bad = check(
        "[project]\ntag_patterns = [\"REQ_[0-9]+\", \"REQ_[0-9\"]\n",
        &root,
    );
    let what: Vec<&str> = bad
        .issues
        .iter()
        .filter(|i| i.at == "[project]")
        .map(|i| i.what.as_str())
        .collect();
    assert!(
        what.len() == 1 && what[0].contains("`REQ_[0-9` is not a valid regular expression"),
        "{what:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-48: more than five tag patterns get a warning about the speed of the search, not an issue.
#[test]
fn many_tag_patterns_get_a_warning() {
    let few: Structure =
        toml::from_str("[project]\ntag_patterns = [\"A-[0-9]+\", \"B-[0-9]+\"]\n").unwrap();
    assert_eq!(few.tag_patterns_warning(), None);
    let many: Structure =
        toml::from_str("[project]\ntag_patterns = [\"A\", \"B\", \"C\", \"D\", \"E\", \"F\"]\n")
            .unwrap();
    let w = many.tag_patterns_warning().expect("a warning");
    assert!(w.contains("6 tag patterns") && w.contains("slow"), "{w}");
}

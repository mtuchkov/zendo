use super::{BTreeMap, Entry, Language, Path, language_of, languages, problem};

fn user(text: &str) -> BTreeMap<String, Entry> {
    toml::from_str::<BTreeMap<String, BTreeMap<String, Entry>>>(text)
        .unwrap()
        .remove("lsp")
        .unwrap_or_default()
}

fn names(langs: &[Language]) -> Vec<&str> {
    langs.iter().map(|l| l.name.as_str()).collect()
}

// LSP-2: without a table `[lsp]`, zendo has the built-in entry `rust`.
#[test]
fn rust_is_built_in() {
    let langs = languages(&BTreeMap::new());
    assert_eq!(names(&langs), ["rust"]);
    let rust = &langs[0];
    assert_eq!(rust.command, ["rust-analyzer"]);
    assert_eq!(rust.extensions, ["rs"]);
    assert_eq!(rust.detect, ["Cargo.toml"]);
    assert_eq!(
        rust.install,
        ["rustup", "component", "add", "rust-analyzer"]
    );
    assert!(rust.on.is_empty() && rust.off.is_empty());
}

// LSP-2: a table `[lsp.rust]` changes the built-in entry key by key: a key that it sets replaces
// that key, the others stay built in.
#[test]
fn a_user_table_changes_the_built_in_entry_key_by_key() {
    let langs = languages(&user(
        "[lsp.rust]\ncommand = [\"/opt/ra\", \"--log\"]\non = [\"~/src/x\"]\n",
    ));
    let rust = &langs[0];
    assert_eq!(rust.command, ["/opt/ra", "--log"]);
    assert_eq!(rust.on, ["~/src/x"]);
    assert_eq!(
        (rust.extensions.as_slice(), rust.detect.as_slice()),
        (&["rs".to_string()][..], &["Cargo.toml".to_string()][..])
    );
    assert_eq!(
        rust.install,
        ["rustup", "component", "add", "rust-analyzer"]
    );
}

// LSP-2: a new table adds a language with no change of zendo.
#[test]
fn a_new_table_adds_a_language() {
    let langs = languages(&user(
        "[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n",
    ));
    assert_eq!(names(&langs), ["go", "rust"]);
    assert_eq!(langs[0].command, ["gopls"]);
    assert!(
        langs[0].install.is_empty(),
        "an entry without install has no install"
    );
    assert_eq!(
        problem(&user(
            "[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n"
        )),
        None
    );
}

// LSP-2, CMD-17: a new language without command, extensions or detect is a problem that names the
// entry and the keys that it lacks; zendo uses no such entry.
#[test]
fn a_new_language_needs_command_extensions_and_detect() {
    let lacks = user("[lsp.go]\ncommand = [\"gopls\"]\n");
    assert_eq!(
        problem(&lacks).as_deref(),
        Some("lsp.go has no extensions, detect: a language needs command, extensions and detect")
    );
    assert_eq!(names(&languages(&lacks)), ["rust"]);
    let empty = user("[lsp.rust]\ncommand = []\n");
    assert_eq!(
        problem(&empty).as_deref(),
        Some("lsp.rust has no command: a language needs command, extensions and detect")
    );
    // The choice alone of the built-in entry needs nothing more.
    assert_eq!(problem(&user("[lsp.rust]\noff = [\"/x\"]\n")), None);
}

// LSP-2: the language of a file is the one of its extension.
#[test]
fn the_language_of_a_file_is_by_its_extension() {
    let langs = languages(&user(
        "[lsp.toy]\ncommand = [\"toy-ls\"]\nextensions = [\"toy\", \"ty\"]\ndetect = [\"toy.json\"]\n",
    ));
    let of = |p: &str| language_of(Path::new(p), &langs).map(|l| l.name.as_str());
    assert_eq!(of("src/main.rs"), Some("rust"));
    assert_eq!(of("a/b.ty"), Some("toy"));
    assert_eq!(of("a.toy"), Some("toy"));
    assert_eq!(of("README.md"), None);
    assert_eq!(of("Makefile"), None);
}

// LSP-23: the built-in entry of Rust turns the check of rust-analyzer after a save off; a table of
// the user lies over the table `options` key by key, also in a table in it, and a new language has
// none unless it gives it.
#[test]
fn the_options_of_a_language_come_from_its_entry() {
    let rust = |text: &str| {
        languages(&user(text))
            .into_iter()
            .find(|l| l.name == "rust")
            .unwrap()
            .options
    };
    let object = |v: serde_json::Value| v.as_object().cloned();
    assert_eq!(rust(""), object(serde_json::json!({"checkOnSave": false})));
    assert_eq!(
        rust("[lsp.rust]\noptions = { checkOnSave = true, cargo = { features = \"all\" } }\n"),
        object(serde_json::json!({"checkOnSave": true, "cargo": {"features": "all"}}))
    );
    assert_eq!(
        rust("[lsp.rust]\noptions = { cargo = { features = \"all\" } }\n"),
        object(serde_json::json!({"checkOnSave": false, "cargo": {"features": "all"}})),
        "the built-in key stays"
    );
    assert_eq!(
        rust("[lsp.rust]\noptions = { checkOnSave = true }\n"),
        object(serde_json::json!({"checkOnSave": true})),
        "the user sets the built-in key"
    );
    let deep = languages(&user(
        "[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\noptions = { a = { b = 1, c = 2 } }\n[lsp.rust]\n",
    ));
    assert_eq!(
        deep[0].options,
        object(serde_json::json!({"a": {"b": 1, "c": 2}}))
    );
    let go = "[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n";
    assert_eq!(languages(&user(go))[0].options, None);
    assert_eq!(
        languages(&user(&format!("{go}options = {{ staticcheck = true }}\n")))[0].options,
        object(serde_json::json!({"staticcheck": true}))
    );
}

// LSP-23, CMD-17: `options` gives JSON to the server: a date or a number that is not finite has no
// JSON form, so it is a problem that names the entry, and zendo uses no such entry.
#[test]
fn options_with_no_json_form_are_a_problem() {
    for value in ["1979-05-27", "nan", "inf", "{ deep = [-inf] }"] {
        let text = format!("[lsp.rust]\noptions = {{ x = {value} }}\n");
        assert_eq!(
            problem(&user(&text)).as_deref(),
            Some(
                "lsp.rust has options with a date or a number that is not finite: options is a table of JSON values"
            ),
            "{value}"
        );
        assert!(languages(&user(&text)).is_empty(), "{value}");
    }
    assert_eq!(
        problem(&user(
            "[lsp.rust]\noptions = { x = 1.5, y = \"1979-05-27\" }\n"
        )),
        None
    );
}

use super::*;

fn user(text: &str) -> BTreeMap<String, Entry> {
    toml::from_str::<BTreeMap<String, BTreeMap<String, Entry>>>(text).unwrap().remove("lsp").unwrap_or_default()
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
    assert_eq!(rust.install, ["rustup", "component", "add", "rust-analyzer"]);
    assert!(rust.on.is_empty() && rust.off.is_empty());
}

// LSP-2: a table `[lsp.rust]` changes the built-in entry key by key: a key that it sets replaces
// that key, the others stay built in.
#[test]
fn a_user_table_changes_the_built_in_entry_key_by_key() {
    let langs = languages(&user("[lsp.rust]\ncommand = [\"/opt/ra\", \"--log\"]\non = [\"~/src/x\"]\n"));
    let rust = &langs[0];
    assert_eq!(rust.command, ["/opt/ra", "--log"]);
    assert_eq!(rust.on, ["~/src/x"]);
    assert_eq!((rust.extensions.as_slice(), rust.detect.as_slice()), (&["rs".to_string()][..], &["Cargo.toml".to_string()][..]));
    assert_eq!(rust.install, ["rustup", "component", "add", "rust-analyzer"]);
}

// LSP-2: a new table adds a language with no change of zendo.
#[test]
fn a_new_table_adds_a_language() {
    let langs = languages(&user("[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n"));
    assert_eq!(names(&langs), ["go", "rust"]);
    assert_eq!(langs[0].command, ["gopls"]);
    assert!(langs[0].install.is_empty(), "an entry without install has no install");
    assert_eq!(problem(&user("[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n")), None);
}

// LSP-2, CMD-17: a new language without command, extensions or detect is a problem that names the
// entry and the keys that it lacks; zendo uses no such entry.
#[test]
fn a_new_language_needs_command_extensions_and_detect() {
    let lacks = user("[lsp.go]\ncommand = [\"gopls\"]\n");
    assert_eq!(problem(&lacks).as_deref(), Some("lsp.go has no extensions, detect: a language needs command, extensions and detect"));
    assert_eq!(names(&languages(&lacks)), ["rust"]);
    let empty = user("[lsp.rust]\ncommand = []\n");
    assert_eq!(problem(&empty).as_deref(), Some("lsp.rust has no command: a language needs command, extensions and detect"));
    // The choice alone of the built-in entry needs nothing more.
    assert_eq!(problem(&user("[lsp.rust]\noff = [\"/x\"]\n")), None);
}

// LSP-2: the language of a file is the one of its extension.
#[test]
fn the_language_of_a_file_is_by_its_extension() {
    let langs = languages(&user("[lsp.toy]\ncommand = [\"toy-ls\"]\nextensions = [\"toy\", \"ty\"]\ndetect = [\"toy.json\"]\n"));
    let of = |p: &str| language_of(Path::new(p), &langs).map(|l| l.name.as_str());
    assert_eq!(of("src/main.rs"), Some("rust"));
    assert_eq!(of("a/b.ty"), Some("toy"));
    assert_eq!(of("a.toy"), Some("toy"));
    assert_eq!(of("README.md"), None);
    assert_eq!(of("Makefile"), None);
}

// LSP-23: the built-in entry of Rust names the checks of rust-analyzer; a table of the user
// replaces the list as a whole, and a new language has none unless it names them.
#[test]
fn the_checks_of_a_language_come_from_its_entry() {
    let rust = |text: &str| languages(&user(text)).into_iter().find(|l| l.name == "rust").unwrap().checks;
    assert_eq!(rust(""), ["cargo check", "cargo clippy"]);
    assert_eq!(rust("[lsp.rust]\nchecks = [\"cargo test\"]\n"), ["cargo test"]);
    assert_eq!(rust("[lsp.rust]\nchecks = []\n"), Vec::<String>::new());
    let go = languages(&user("[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\nchecks = [\"go vet\"]\n"));
    assert_eq!(go[0].checks, ["go vet"]);
    let plain = languages(&user("[lsp.go]\ncommand = [\"gopls\"]\nextensions = [\"go\"]\ndetect = [\"go.mod\"]\n"));
    assert!(plain[0].checks.is_empty());
}

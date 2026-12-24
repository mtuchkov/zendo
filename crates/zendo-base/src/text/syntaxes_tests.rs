use super::{
    Config, DEFAULT_LANGUAGES, Engine, PathBuf, SyntaxDefinition, Syntaxes, build_from, generation,
};
use crate::text::highlight;

const EARS: &str = "%YAML 1.2\n---\nname: EARS\nfile_extensions: [ears]\nscope: source.ears\ncontexts:\n  main:\n    - match: '\\b(WHEN|SHALL)\\b'\n      scope: keyword.control.ears\n";

fn ears() -> Engine {
    let def = SyntaxDefinition::load_from_str(EARS, true, None).unwrap();
    build_from(
        None,
        &[(PathBuf::from("ears.sublime-syntax"), def)],
        Vec::new(),
    )
}

// NOTE-21, SYNTAX-5: the syntaxes of zendo that a load gives over the syntaxes of zendo change
// nothing: the generation and the pieces of the code stay, as the start of each app of a test
// process with no plugin finds them. The syntaxes of the test are its own.
#[test]
fn the_syntaxes_of_zendo_over_the_syntaxes_of_zendo_keep_their_generation() {
    let syntaxes = Syntaxes::new();
    let first = syntaxes.generation();
    let code = vec!["fn main() {}".to_string()];
    let colors = syntaxes.pieces("rust", &code, false);
    assert_eq!(
        cached(&syntaxes),
        1,
        "the pieces of the code are in the cache"
    );
    syntaxes.install(build_from(None, &[], Vec::new()), 1);
    assert_eq!(
        syntaxes.generation(),
        first,
        "the same syntaxes: the same generation"
    );
    let languages = Config {
        languages: Some(DEFAULT_LANGUAGES.iter().map(|l| l.to_string()).collect()),
        ..Config::default()
    };
    syntaxes.install(build_from(Some(&languages), &[], Vec::new()), 2);
    assert_eq!(
        syntaxes.generation(),
        first,
        "the default languages by name: the same syntaxes"
    );
    assert_eq!(cached(&syntaxes), 1, "the pieces stay in the cache");
    assert_eq!(syntaxes.pieces("rust", &code, false), colors);
}

/// The number of entries in the cache of the highlight of `syntaxes`.
fn cached(syntaxes: &Syntaxes) -> usize {
    syntaxes.cache.get().map_or(0, |c| c.lock().unwrap().len())
}

// SYNTAX-5: a load that changes the syntaxes gives a new generation, also a load that takes a
// plugin away again; an older load that comes after them changes nothing.
#[test]
fn a_load_that_changes_the_syntaxes_gives_a_new_generation() {
    let syntaxes = Syntaxes::new();
    let first = syntaxes.generation();
    syntaxes.install(ears(), 1);
    let with_ears = syntaxes.generation();
    assert!(with_ears > first, "a plugin comes");
    syntaxes.install(build_from(None, &[], Vec::new()), 2);
    let without = syntaxes.generation();
    assert!(without > with_ears, "the plugin goes");
    assert!(
        syntaxes
            .pieces("ears", &["WHEN".to_string()], false)
            .is_none()
    );
    syntaxes.install(ears(), 1);
    assert_eq!(syntaxes.generation(), without, "an older load goes");
    let ruby = Config {
        languages: Some(vec!["ruby".into()]),
        ..Config::default()
    };
    syntaxes.install(build_from(Some(&ruby), &[], Vec::new()), 3);
    assert!(
        syntaxes.generation() > without,
        "other languages are other syntaxes"
    );
}

// SYNTAX-5: syntaxes of their own: a load into them is not a load into the syntaxes of the process.
#[test]
fn a_load_into_syntaxes_of_their_own_leaves_the_syntaxes_of_the_process() {
    let process = generation();
    let syntaxes = Syntaxes::new();
    syntaxes.install(ears(), 1);
    assert!(
        syntaxes
            .pieces("ears", &["WHEN".to_string()], false)
            .is_some()
    );
    assert!(
        highlight::pieces("ears", &["WHEN".to_string()]).is_none(),
        "the process has no EARS"
    );
    assert_eq!(generation(), process);
}

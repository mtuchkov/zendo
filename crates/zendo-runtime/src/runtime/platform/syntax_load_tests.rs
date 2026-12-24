use super::{Config, Loader, Mutex, Path, PathBuf, SyntaxDefinition, Syntaxes, build, build_from};
use crate::runtime::machine::syntax_watch;
use crate::text::highlight::{Kind, generation, pieces};
use std::sync::{TryLockError, mpsc};
use std::{env, fs, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

// NOTE-21: a plugin file turns its language on, and the config turns on other languages by name.
#[test]
fn a_language_is_on_by_config_or_by_plugin_file() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-syntax-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("ears.sublime-syntax"), EARS).unwrap();
    fs::write(dir.join("broken.sublime-syntax"), "not: [yaml").unwrap();
    let e = build(
        Some(&Config {
            languages: Some(vec!["ruby".into(), "klingon".into()]),
            ..Config::default()
        }),
        &dir,
    );
    assert!(
        e.on().contains("Ruby") && e.on().contains("EARS") && !e.on().contains("Rust"),
        "{:?}",
        e.on()
    );
    assert_eq!(e.problems().len(), 2, "{:?}", e.problems());
    let _ = fs::remove_dir_all(&dir);
}

// SYNTAX-9: a plugin that refers to a syntax that zendo does not have is a problem that doctor names;
// with the syntax that it refers to, it is not.
#[test]
fn doctor_names_a_missing_referenced_syntax() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-syntax-ref-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("outer.sublime-syntax"),
        "%YAML 1.2\n---\nname: Outer\nfile_extensions: [outer]\nscope: source.outer\ncontexts:\n  main:\n    - match: '='\n      push: value\n  value:\n    - include: scope:text.inner#value_or_pop\n",
    )
    .unwrap();
    let e = build(None, &dir);
    let named: Vec<&String> = e
        .problems()
        .iter()
        .filter(|p| p.contains("outer.sublime-syntax") && p.contains("text.inner"))
        .collect();
    assert_eq!(named.len(), 1, "{:?}", e.problems());
    fs::write(
        dir.join("inner.sublime-syntax"),
        "%YAML 1.2\n---\nname: Inner\nscope: text.inner\nhidden: true\ncontexts:\n  main: []\n  value_or_pop:\n    - match: '(?=\\S)'\n      pop: true\n",
    )
    .unwrap();
    let e = build(None, &dir);
    assert!(e.problems().is_empty(), "{:?}", e.problems());
    let _ = fs::remove_dir_all(&dir);
}

const EARS: &str = "%YAML 1.2\n---\nname: EARS\nfile_extensions: [ears]\nscope: source.ears\ncontexts:\n  main:\n    - match: '\\b(WHEN|SHALL)\\b'\n      scope: keyword.control.ears\n";

// SYNTAX-5: a syntax that comes into the plugin folder shows its colors after a reload, with no
// restart. The test loads into syntaxes of its own: the syntaxes of the process stay.
#[test]
fn a_new_syntax_file_shows_colors_without_restart() {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-syntax-reload-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let process = generation();
    let syntaxes = Syntaxes::new();
    let loader = Loader::new(&syntaxes);
    loader.init(None, &dir);
    let code = vec!["WHEN it rains".to_string()];
    assert!(syntaxes.pieces("ears", &code, false).is_none());
    let carry = syntaxes.start("rust", false).1.unwrap();
    fs::write(dir.join("ears.sublime-syntax"), EARS).unwrap();
    let old = syntaxes.generation();
    loader.load(&dir);
    assert!(syntaxes.generation() > old);
    let kinds: Vec<Kind> = syntaxes
        .pieces("ears", &code, false)
        .unwrap()
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
        .collect();
    assert!(kinds.contains(&Kind::Keyword), "{kinds:?}");
    assert!(
        carry.pieces_with(&syntaxes, ["fn main() {}"]).is_none(),
        "a parse state of the old syntaxes does not go on"
    );
    assert!(
        pieces("ears", &code).is_none(),
        "the syntaxes of the process do not have the syntax of the test"
    );
    assert_eq!(
        generation(),
        process,
        "the load of the test is not a load of the process"
    );
    let _ = fs::remove_dir_all(&dir);
}

// SYNTAX-5: a load that started before the syntaxes of now is too old: its install goes, and the
// syntaxes and their generation stay. The test installs into syntaxes of its own.
#[test]
fn an_older_load_does_not_replace_a_newer_one() {
    let ears = SyntaxDefinition::load_from_str(EARS, true, None).unwrap();
    let syntaxes = Syntaxes::new();
    let (older, newer_load) = (1, 2);
    syntaxes.install(
        build_from(
            None,
            &[(PathBuf::from("ears.sublime-syntax"), ears)],
            Vec::new(),
        ),
        newer_load,
    );
    let newer = syntaxes.generation();
    let code = vec!["WHEN it rains".to_string()];
    assert!(syntaxes.pieces("ears", &code, false).is_some());
    syntaxes.install(build_from(None, &[], Vec::new()), older);
    assert_eq!(syntaxes.generation(), newer, "the older load goes");
    assert!(
        syntaxes.pieces("ears", &code, false).is_some(),
        "the syntaxes of the newer load stay"
    );
}

// SYNTAX-5: the look at the plugin folder starts from the folder as the load read it. The test
// loads with a loader of its own.
#[test]
fn the_look_starts_from_the_folder_that_the_load_read() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-syntax-read-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let syntaxes = Syntaxes::new();
    let loader = Loader::new(&syntaxes);
    loader.load(&dir);
    assert_eq!(loader.read_stamp(&dir), Some(syntax_watch::stamp(&dir)));
    assert_eq!(
        loader.read_stamp(&dir.join("other")),
        None,
        "another folder: no stamp"
    );
    let _ = fs::remove_dir_all(&dir);
}

// NOTE-21: an app that starts while the first app of the process loads the syntaxes highlights
// with the languages of the config of the first, not with the syntaxes of zendo that a draw before
// the install takes: the install in the middle of a draw left a code block with no colors. The
// test gives the init a loader and a load of its own, so it touches no syntaxes of the process.
#[test]
fn a_later_init_returns_with_the_syntaxes_of_the_first() {
    let dir = PathBuf::from("plugins");
    let syntaxes = Syntaxes::new();
    let loader = Loader::new(&syntaxes);
    let loads: Mutex<Vec<Option<Vec<String>>>> = Mutex::new(Vec::new());
    let ruby = Config {
        languages: Some(vec!["ruby".into()]),
        ..Config::default()
    };
    let (started, first_loads) = mpsc::channel();
    let (go, wait) = mpsc::channel::<()>();
    let record = |cfg: Option<&Config>, _: &Path| {
        loads
            .lock()
            .unwrap()
            .push(cfg.and_then(|c| c.languages.clone()))
    };
    let (loader, dir) = (&loader, dir.as_path());
    let seen = thread::scope(|s| {
        let ruby = &ruby;
        s.spawn(move || {
            loader.init_with(Some(ruby), dir, move |cfg, dir| {
                started.send(()).unwrap();
                wait.recv_timeout(waits::WITHIN)
                    .expect("the test lets the load of the first init go on");
                record(cfg, dir);
            })
        });
        first_loads
            .recv_timeout(waits::WITHIN)
            .expect("the first init starts its load");
        // Checked before the later init starts: only the first init can hold the lock here.
        let held = matches!(loader.setup.try_lock(), Err(TryLockError::WouldBlock));
        let later = s.spawn(|| {
            loader.init_with(None, dir, record);
            loads.lock().unwrap().clone()
        });
        // The first init goes on before the assert: a failed assert does not leave it waiting.
        go.send(()).unwrap();
        assert!(held, "the setup stays locked while the first init loads");
        later.join().unwrap()
    });
    assert_eq!(
        seen,
        [Some(vec!["ruby".to_string()])],
        "a later init returns after the load of the first, and loads nothing of its own"
    );
}

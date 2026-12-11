use super::*;
use crate::lsp::entry::{Entry, languages};
use std::collections::BTreeMap;

fn rust(on: &[&str], off: &[&str]) -> Language {
    let list = |l: &[&str]| (!l.is_empty()).then(|| l.iter().map(|s| s.to_string()).collect());
    let entry = Entry { on: list(on), off: list(off), ..Default::default() };
    languages(&BTreeMap::from([("rust".to_string(), entry)])).remove(0)
}

// LSP-8: the choice is by the path of the main checkout: `~/` is the home folder, a slash at the
// end does not count; a path in neither list is not asked.
#[test]
fn the_choice_is_by_the_path_of_the_main_checkout() {
    let home = Path::new("/home/u");
    let main = Path::new("/home/u/src/zendo");
    assert_eq!(rust(&["~/src/zendo"], &[]).choice(main, home), Choice::On);
    assert_eq!(rust(&[], &["/home/u/src/zendo/"]).choice(main, home), Choice::Off);
    assert_eq!(rust(&["~/src/other"], &["/x"]).choice(main, home), Choice::NotAsked);
    assert_eq!(rust(&[], &[]).choice(main, home), Choice::NotAsked);
    // Design: a path in both lists is off, as the server then does not start.
    assert_eq!(rust(&["~/src/zendo"], &["~/src/zendo"]).choice(main, home), Choice::Off);
}

// LSP-8: a path of the config that is a link to the main checkout names it too.
#[test]
fn a_link_to_the_main_checkout_names_it() {
    let dir = crate::test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("target/test-files/lsp-choice-link-{}", crate::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("repo")).unwrap();
    std::os::unix::fs::symlink(dir.join("repo"), dir.join("link")).unwrap();
    let main = std::fs::canonicalize(dir.join("repo")).unwrap();
    assert_eq!(rust(&[&dir.join("link").display().to_string()], &[]).choice(&main, Path::new("/nowhere")), Choice::On);
}

// LSP-8, LSP-12: the choice goes into its list and out of the other one; the other paths stay, and
// a path under the home folder is written with `~/`.
#[test]
fn a_choice_moves_the_path_between_the_lists() {
    let home = Path::new("/home/u");
    let main = Path::new("/home/u/src/zendo");
    let mut e = Entry { on: Some(vec!["/a".into()]), off: Some(vec!["~/src/zendo/".into(), "/b".into()]), ..Default::default() };
    set_choice(&mut e, main, true, home);
    assert_eq!((e.on.clone().unwrap(), e.off.clone().unwrap()), (vec!["/a".to_string(), "~/src/zendo".into()], vec!["/b".to_string()]));
    set_choice(&mut e, main, false, home);
    assert_eq!((e.on.unwrap(), e.off.unwrap()), (vec!["/a".to_string()], vec!["/b".to_string(), "~/src/zendo".into()]));
    let mut e = Entry::default();
    set_choice(&mut e, Path::new("/srv/x"), false, home);
    assert_eq!((e.on, e.off), (None, Some(vec!["/srv/x".to_string()])));
}

// LSP-7, LSP-9: the lines of the config that set the choice name the table and the path, quoted
// as TOML.
#[test]
fn the_lines_of_the_config_set_the_choice() {
    let lines = config_lines("rust", Path::new("/home/u/src/zendo"), Path::new("/home/u"));
    assert_eq!(lines, "[lsp.rust]\non = [\"~/src/zendo\"]    # or off = [\"~/src/zendo\"] to say no");
    let odd = config_lines("rust", Path::new("/srv/a \"b\""), Path::new("/home/u"));
    let table: toml::Table = odd.parse().unwrap();
    assert_eq!(table["lsp"]["rust"]["on"][0].as_str(), Some("/srv/a \"b\""));
}

// LSP-8: a path of a list that is not a full path names no folder, also not the current one.
#[test]
fn a_relative_path_names_nothing() {
    let here = std::fs::canonicalize(std::env::current_dir().unwrap()).unwrap();
    assert_eq!(rust(&["."], &[]).choice(&here, Path::new("/home/u")), Choice::NotAsked);
    assert_eq!(rust(&[], &[""]).choice(&here, Path::new("/home/u")), Choice::NotAsked);
}

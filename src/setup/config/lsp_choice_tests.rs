use super::{Choice, Entry, Language, Path, choice, config_lines, set_choice};
use crate::core::shared::lsp::entry::languages;
use std::collections::BTreeMap;
use std::fs as std_fs;
use std::os::unix::fs as unix_fs;
use zendo_test_support::test_folder;

fn rust(on: &[&str]) -> Language {
    let entry = Entry {
        on: Some(on.iter().map(|s| s.to_string()).collect()),
        ..Default::default()
    };
    languages(&BTreeMap::from([("rust".to_string(), entry)])).remove(0)
}

// LSP-8: a path of the config that is a link to the main checkout names it too.
#[test]
fn a_link_to_the_main_checkout_names_it() {
    let dir = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/lsp-choice-link-{}",
        test_folder::tag()
    )));
    let _ = std_fs::remove_dir_all(&dir);
    std_fs::create_dir_all(dir.join("repo")).unwrap();
    unix_fs::symlink(dir.join("repo"), dir.join("link")).unwrap();
    assert_eq!(
        choice(
            &rust(&[&dir.join("link").display().to_string()]),
            &dir.join("repo"),
            Path::new("/nowhere")
        ),
        Choice::On
    );
    assert_eq!(
        choice(
            &rust(&[&dir.join("repo").display().to_string()]),
            &dir.join("link"),
            Path::new("/nowhere")
        ),
        Choice::On,
        "a main checkout through a link"
    );
}

// LSP-8, LSP-12: the choice goes into its list and out of the other one; the other paths stay, and
// a path under the home folder is written with `~/`.
#[test]
fn a_choice_moves_the_path_between_the_lists() {
    let home = Path::new("/home/u");
    let main = Path::new("/home/u/src/zendo");
    let mut e = Entry {
        on: Some(vec!["/a".into()]),
        off: Some(vec!["~/src/zendo/".into(), "/b".into()]),
        ..Default::default()
    };
    set_choice(&mut e, main, true, home);
    assert_eq!(
        (e.on.clone().unwrap(), e.off.clone().unwrap()),
        (
            vec!["/a".to_string(), "~/src/zendo".into()],
            vec!["/b".to_string()]
        )
    );
    set_choice(&mut e, main, false, home);
    assert_eq!(
        (e.on.unwrap(), e.off.unwrap()),
        (
            vec!["/a".to_string()],
            vec!["/b".to_string(), "~/src/zendo".into()]
        )
    );
    let mut e = Entry::default();
    set_choice(&mut e, Path::new("/srv/x"), false, home);
    assert_eq!((e.on, e.off), (None, Some(vec!["/srv/x".to_string()])));
}

// LSP-7, LSP-9: the lines of the config that set the choice name the table and the path, quoted
// as TOML.
#[test]
fn the_lines_of_the_config_set_the_choice() {
    let lines = config_lines("rust", Path::new("/home/u/src/zendo"), Path::new("/home/u"));
    assert_eq!(
        lines,
        "[lsp.rust]\non = [\"~/src/zendo\"]    # or off = [\"~/src/zendo\"] to say no"
    );
    let odd = config_lines("rust", Path::new("/srv/a \"b\""), Path::new("/home/u"));
    let table: toml::Table = odd.parse().unwrap();
    assert_eq!(table["lsp"]["rust"]["on"][0].as_str(), Some("/srv/a \"b\""));
}

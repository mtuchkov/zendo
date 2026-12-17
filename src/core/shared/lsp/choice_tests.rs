use super::{Choice, Language, Listed, Path, PathBuf};
use crate::core::shared::lsp::entry::{Entry, languages};
use std::collections::BTreeMap;

fn rust(on: &[&str], off: &[&str]) -> Language {
    let list = |l: &[&str]| (!l.is_empty()).then(|| l.iter().map(|s| s.to_string()).collect());
    let entry = Entry {
        on: list(on),
        off: list(off),
        ..Default::default()
    };
    languages(&BTreeMap::from([("rust".to_string(), entry)])).remove(0)
}

// LSP-8: the choice is by the path of the main checkout: `~/` is the home folder, a slash at the
// end does not count; a path in neither list is not asked.
#[test]
fn the_choice_is_by_the_path_of_the_main_checkout() {
    let home = Path::new("/home/u");
    let main = Path::new("/home/u/src/zendo");
    let choice = |l: Language| l.listed(home).choice(main);
    assert_eq!(choice(rust(&["~/src/zendo"], &[])), Choice::On);
    assert_eq!(choice(rust(&[], &["/home/u/src/zendo/"])), Choice::Off);
    assert_eq!(choice(rust(&["~/src/other"], &["/x"])), Choice::NotAsked);
    assert_eq!(choice(rust(&[], &[])), Choice::NotAsked);
    // Design: a path in both lists is off, as the server then does not start.
    assert_eq!(
        choice(rust(&["~/src/zendo"], &["~/src/zendo"])),
        Choice::Off
    );
}

// LSP-8: the choice compares the paths as the caller gives them: a path that the caller resolves
// to the main checkout, as a link to it, names it.
#[test]
fn the_choice_takes_the_paths_as_the_caller_resolves_them() {
    let listed = rust(&["/srv/link"], &[]).listed(Path::new("/home/u"));
    assert_eq!(
        listed.clone().choice(Path::new("/srv/repo")),
        Choice::NotAsked
    );
    let real = |p: &Path| {
        if p == Path::new("/srv/link") {
            PathBuf::from("/srv/repo")
        } else {
            p.to_path_buf()
        }
    };
    assert_eq!(
        listed.through(real).choice(Path::new("/srv/repo")),
        Choice::On
    );
}

// LSP-8: a path of a list that is not a full path names no folder, also not the current one.
#[test]
fn a_relative_path_names_nothing() {
    let listed = rust(&["."], &["", "src/zendo"]).listed(Path::new("/home/u"));
    assert_eq!(listed, Listed::default());
    assert_eq!(
        listed.choice(Path::new("/home/u/src/zendo")),
        Choice::NotAsked
    );
}

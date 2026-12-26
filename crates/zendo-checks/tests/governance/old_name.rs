//! zendo has no logic for its old name any more: the installer, the install guide and the code
//! of `src` do not name it.

use std::fs;
use std::path::{Path, PathBuf};

const OLD: &str = "dawn";

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let p = e.path();
        if zendo_checks::at(&p).is_dir() {
            files(&p, out)
        } else {
            out.push(p)
        }
    }
}

#[test]
fn nothing_names_the_old_command() {
    let root = zendo_checks::root();
    let mut all = vec![root.join("install.sh"), root.join("INSTALLATION.md")];
    zendo_checks::folders("src")
        .iter()
        .for_each(|src| files(&zendo_checks::at(src), &mut all));
    let with: Vec<&PathBuf> = all
        .iter()
        .filter(|p| {
            fs::read_to_string(zendo_checks::at(p)).is_ok_and(|t| t.to_lowercase().contains(OLD))
        })
        .collect();
    assert!(
        with.is_empty(),
        "these files name the old command `{OLD}`:\n{with:#?}"
    );
}

use super::uncovered_with;
use crate::core::app;
use crate::setup::config::{self, UserConfig, layers};
use crate::text::syntaxes::Syntaxes;
use std::path::Path;
use std::{env, fs};
use zendo_test_support::test_folder;

// SYNTAX-1, SYNTAX-12: the list has the extensions of the text files that no syntax covers; a known language,
// a binary file, a file of data, a hidden file, a file that git ignores and a declined extension
// are not in it, and outside a repository the list is empty.
#[test]
fn uncovered_extensions_skip_binary_known_and_declined() {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-uncovered-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("api")).unwrap();
    fs::write(root.join("api/run.log"), "started\n").unwrap();
    // The syntaxes of the test, its own: the syntaxes of zendo with no plugin, and no load of
    // another test changes them.
    let syntaxes = Syntaxes::new();
    let uncovered = |root: &Path, declined: &[String]| {
        uncovered_with(root, declined, |ext| syntaxes.knows(ext))
    };
    fs::write(root.join("api/a.proto"), "syntax = \"proto3\";\n").unwrap();
    fs::write(root.join("api/B.PROTO"), "message B {}\n").unwrap();
    fs::write(root.join("b.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join("c.png"), [0x89, b'P', b'N', b'G', 0, 0, 0, 13]).unwrap();
    fs::write(root.join("d.tf"), "resource \"x\" \"y\" {}\n").unwrap();
    fs::write(root.join("Makefile"), "all:\n").unwrap();
    assert!(
        uncovered(&root, &[]).is_empty(),
        "outside a repository, none"
    );
    for dir in [".git/objects", ".git/refs"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::create_dir_all(root.join(".tools")).unwrap();
    fs::write(root.join(".tools/a.zz"), "hidden\n").unwrap();
    fs::create_dir_all(root.join("gen")).unwrap();
    fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    fs::write(root.join("gen/x.pb"), "generated\n").unwrap();
    assert_eq!(
        uncovered(&root, &[".TF".to_string()]),
        vec!["proto".to_string()],
        "a file that git ignores does not count"
    );
    assert_eq!(
        uncovered(&root, &[]),
        vec!["proto".to_string(), "tf".to_string()]
    );
    let _ = fs::remove_dir_all(&root);
}

// SYNTAX-10: the no of the question changes only `[highlight] declined` in the config, keeps the
// other lines and the comments, and adds each extension once.
#[test]
fn declined_write_keeps_the_rest_of_the_config() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-declined-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("locks")).unwrap();
    let (locks, config) = (dir.join("locks"), dir.join("config.toml"));
    let before = "music = false # quiet\n\n[highlight]\n# the languages of fences\nlanguages = [\"rust\", \"toml\"]\ndeclined = [\"tf\"]\n";
    fs::write(&config, before).unwrap();
    let file = layers::file_for_in(&locks, &config, &Default::default(), "highlight");
    let declined = app::Setting::Declined(vec!["proto".into(), "tf".into()]);
    assert_eq!(
        UserConfig::update(&locks, &file, |u| config::apply_setting(&declined, u)),
        Ok(())
    );
    let after = fs::read_to_string(&config).unwrap();
    assert_eq!(
        after,
        before.replace("declined = [\"tf\"]", "declined = [\"proto\", \"tf\"]"),
        "{after}"
    );
    let _ = fs::remove_dir_all(&dir);
}

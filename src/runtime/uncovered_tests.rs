use super::uncovered_with;

// SYNTAX-1, SYNTAX-12: the list has the extensions of the text files that no syntax covers; a known language,
// a binary file, a file of data, a hidden file, a file that git ignores and a declined extension
// are not in it, and outside a repository the list is empty.
#[test]
fn uncovered_extensions_skip_binary_known_and_declined() {
    let root = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-uncovered-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("api")).unwrap();
    std::fs::write(root.join("api/run.log"), "started\n").unwrap();
    // The syntaxes of the test, its own: the syntaxes of zendo with no plugin, and no load of
    // another test changes them.
    let syntaxes = crate::text::syntaxes::Syntaxes::new();
    let uncovered = |root: &std::path::Path, declined: &[String]| uncovered_with(root, declined, |ext| syntaxes.knows(ext));
    std::fs::write(root.join("api/a.proto"), "syntax = \"proto3\";\n").unwrap();
    std::fs::write(root.join("api/B.PROTO"), "message B {}\n").unwrap();
    std::fs::write(root.join("b.rs"), "fn main() {}\n").unwrap();
    std::fs::write(root.join("c.png"), [0x89, b'P', b'N', b'G', 0, 0, 0, 13]).unwrap();
    std::fs::write(root.join("d.tf"), "resource \"x\" \"y\" {}\n").unwrap();
    std::fs::write(root.join("Makefile"), "all:\n").unwrap();
    assert!(uncovered(&root, &[]).is_empty(), "outside a repository, none");
    for dir in [".git/objects", ".git/refs"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::create_dir_all(root.join(".tools")).unwrap();
    std::fs::write(root.join(".tools/a.zz"), "hidden\n").unwrap();
    std::fs::create_dir_all(root.join("gen")).unwrap();
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    std::fs::write(root.join("gen/x.pb"), "generated\n").unwrap();
    assert_eq!(uncovered(&root, &[".TF".to_string()]), vec!["proto".to_string()], "a file that git ignores does not count");
    assert_eq!(uncovered(&root, &[]), vec!["proto".to_string(), "tf".to_string()]);
    let _ = std::fs::remove_dir_all(&root);
}

// SYNTAX-10: the no of the question changes only `[highlight] declined` in the config, keeps the
// other lines and the comments, and adds each extension once.
#[test]
fn declined_write_keeps_the_rest_of_the_config() {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-declined-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("locks")).unwrap();
    let (locks, config) = (dir.join("locks"), dir.join("config.toml"));
    let before = "music = false # quiet\n\n[highlight]\n# the languages of fences\nlanguages = [\"rust\", \"toml\"]\ndeclined = [\"tf\"]\n";
    std::fs::write(&config, before).unwrap();
    let file = crate::setup::config::layers::file_for_in(&locks, &config, &Default::default(), "highlight");
    let declined = crate::core::app::Setting::Declined(vec!["proto".into(), "tf".into()]);
    assert_eq!(crate::setup::config::UserConfig::update(&locks, &file, |u| declined.apply(u)), Ok(()));
    let after = std::fs::read_to_string(&config).unwrap();
    assert_eq!(after, before.replace("declined = [\"tf\"]", "declined = [\"proto\", \"tf\"]"), "{after}");
    let _ = std::fs::remove_dir_all(&dir);
}

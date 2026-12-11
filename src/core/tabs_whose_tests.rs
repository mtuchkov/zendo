use super::*;

fn files(checkout: &str, tabs: &[&str]) -> Files {
    Files { checkout: PathBuf::from(checkout), tabs: tabs.iter().map(|p| ((*p).to_string(), Path::new(checkout).join(p))).collect(), ..Files::default() }
}

/// The question that a follow of `files` asks: its ticket and the ticket that it replaces.
fn ask(classes: &mut Classes, files: &Files) -> (Ticket, Option<Ticket>) {
    match classes.update(Msg::Follow(files.clone())) {
        Some((ticket, replaced, asked)) => {
            assert_eq!(&asked, files, "the question names the files");
            (ticket, replaced)
        }
        None => panic!("no question for {files:?}"),
    }
}

// TABS-21, TABS-22, TICKET-4: the tabs ask whose files they show once for each set of files; the
// answer gives the class of each file, and a file that no answer names has none.
#[test]
fn the_answer_gives_whose_each_file_is() {
    let mut classes = Classes::default();
    let asked = files("/r", &["src/a.rs", "target/gen.rs"]);
    let (ticket, replaced) = ask(&mut classes, &asked);
    assert_eq!(replaced, None);
    assert_eq!(classes.update(Msg::Follow(asked.clone())), None, "the same files: no second question");
    assert_eq!(classes.of(Path::new("/r"), "target/gen.rs", Path::new("/r/target/gen.rs")), None, "not known yet");
    classes.update(Msg::Found { ticket, files: asked, whose: vec![Whose::Ours, Whose::Foreign], rules: Vec::new() });
    assert_eq!(classes.of(Path::new("/r"), "target/gen.rs", Path::new("/r/target/gen.rs")), Some(Whose::Foreign));
    assert_eq!(classes.of(Path::new("/r"), "src/a.rs", Path::new("/r/src/a.rs")), Some(Whose::Ours));
    assert_eq!(classes.of(Path::new("/r"), "src/b.rs", Path::new("/r/src/b.rs")), None, "no tab of it was asked");
    assert_eq!(classes.of(Path::new("/r/.worktrees/1"), "src/a.rs", Path::new("/r/src/a.rs")), None, "another checkout asks again");
}

// TABS-21, TICKET-1, TICKET-5, TICKET-6: a newer question makes the older one old: its answer, which
// comes late, does not count, and the newer one cancels it; the answer that the tabs have stays
// until the newer one comes.
#[test]
fn a_late_answer_of_an_old_question_does_not_count() {
    let mut classes = Classes::default();
    let first = files("/r", &["a.md"]);
    let (one, _) = ask(&mut classes, &first);
    classes.update(Msg::Found { ticket: one, files: first.clone(), whose: vec![Whose::Ours], rules: Vec::new() });
    let second = files("/r", &["a.md", "nested/n.md"]);
    let (two, replaced) = ask(&mut classes, &second);
    assert_eq!(replaced, None, "the first question has its answer");
    let third = files("/r", &["a.md", "nested/n.md", "c.md"]);
    let (three, replaced) = ask(&mut classes, &third);
    assert_eq!(replaced, Some(two), "the second question waits: the third cancels it");
    classes.update(Msg::Found { ticket: two, files: second, whose: vec![Whose::Foreign, Whose::Outside], rules: Vec::new() });
    assert_eq!(classes.of(Path::new("/r"), "a.md", Path::new("/r/a.md")), Some(Whose::Ours), "the old answer does not count");
    assert_eq!(classes.of(Path::new("/r"), "nested/n.md", Path::new("/r/nested/n.md")), None);
    classes.update(Msg::Found { ticket: three, files: third, whose: vec![Whose::Ours, Whose::Outside, Whose::Ours], rules: Vec::new() });
    assert_eq!(classes.of(Path::new("/r"), "nested/n.md", Path::new("/r/nested/n.md")), Some(Whose::Outside));
}

// TABS-14, TABS-22: a renamed tab shows another file: its class is not known until the tabs ask
// for the new file, so an old class never colors a new file.
#[test]
fn a_tab_of_another_file_asks_again() {
    let mut classes = Classes::default();
    let before = files("/r", &["target/gen.rs"]);
    let (ticket, _) = ask(&mut classes, &before);
    classes.update(Msg::Found { ticket, files: before, whose: vec![Whose::Foreign], rules: Vec::new() });
    let after = Files { checkout: PathBuf::from("/r"), tabs: vec![("target/gen.rs".into(), PathBuf::from("/r/src/gen.rs"))], ..Files::default() };
    assert_eq!(classes.of(Path::new("/r"), "target/gen.rs", Path::new("/r/src/gen.rs")), None, "another file under the old name");
    ask(&mut classes, &after);
}

// TABS-21, TABS-22: the class follows the disk: when a look finds a file of a tab that it did not
// find, the head of git moved, or a walk of the tree came, as after a change of `.gitignore`, the
// tabs ask again, with no other change of the tabs.
#[test]
fn a_change_of_the_disk_asks_again() {
    let mut classes = Classes::default();
    let missing = Files { missing: vec!["target/gen.rs".into()], ..files("/r", &["target/gen.rs"]) };
    let (ticket, _) = ask(&mut classes, &missing);
    classes.update(Msg::Found { ticket, files: missing.clone(), whose: vec![Whose::Ours], rules: Vec::new() });
    assert_eq!(classes.update(Msg::Follow(missing)), None, "the same disk: no question");
    let there = files("/r", &["target/gen.rs"]);
    let (ticket, _) = ask(&mut classes, &there);
    classes.update(Msg::Found { ticket, files: there.clone(), whose: vec![Whose::Foreign], rules: Vec::new() });
    assert_eq!(classes.of(Path::new("/r"), "target/gen.rs", Path::new("/r/target/gen.rs")), Some(Whose::Foreign));
    let moved = Files { head: Some(std::time::SystemTime::UNIX_EPOCH), ..there };
    ask(&mut classes, &moved);
    let walked = Files { walks: 1, ..moved };
    ask(&mut classes, &walked);
}

// TICKET-1, TICKET-7: an answer counts only for the files that the tabs asked about last: the
// answer to a question of tabs that are gone, whose ticket a new question can have again, does not.
#[test]
fn an_answer_about_other_files_does_not_count() {
    let mut classes = Classes::default();
    let asked = files("/r", &["b.md"]);
    let (ticket, _) = ask(&mut classes, &asked);
    assert_eq!(classes.waiting(), Some(ticket));
    classes.update(Msg::Found { ticket, files: files("/r", &["a.md"]), whose: vec![Whose::Outside], rules: Vec::new() });
    assert_eq!(classes.of(Path::new("/r"), "a.md", Path::new("/r/a.md")), None);
    assert_eq!(classes.waiting(), Some(ticket), "the question still waits");
    classes.update(Msg::Found { ticket, files: asked, whose: vec![Whose::Ours], rules: Vec::new() });
    assert_eq!(classes.of(Path::new("/r"), "b.md", Path::new("/r/b.md")), Some(Whose::Ours));
}

// TABS-22: the answer keeps the rule files that it lists, for the look; an old answer leaves them.
#[test]
fn the_answer_keeps_its_rule_files() {
    let mut classes = Classes::default();
    let asked = files("/r", &["a.md"]);
    let (ticket, _) = ask(&mut classes, &asked);
    assert!(classes.rules().is_empty());
    let rules = vec![PathBuf::from("/r/.gitignore")];
    classes.update(Msg::Found { ticket, files: asked.clone(), whose: vec![Whose::Ours], rules: rules.clone() });
    assert_eq!(classes.rules(), rules);
    let stamped = Files { stamps: vec![(PathBuf::from("/r/.gitignore"), Some((std::time::SystemTime::UNIX_EPOCH, 8)))], ..asked };
    ask(&mut classes, &stamped);
    assert_eq!(classes.rules(), rules, "the rules stay while the next question waits");
}

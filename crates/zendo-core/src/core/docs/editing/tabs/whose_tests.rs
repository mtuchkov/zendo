use super::{Classes, Facts, Files, Msg, Nested, PathBuf, Ticket, Whose, whose};
use std::path::Path;
use std::time::SystemTime;

fn files(checkout: &str, tabs: &[&str]) -> Files {
    Files {
        checkout: PathBuf::from(checkout),
        tabs: tabs
            .iter()
            .map(|p| ((*p).to_string(), Path::new(checkout).join(p)))
            .collect(),
        ..Files::default()
    }
}

/// Facts of the disk that give each class of `whose`, in its order.
fn of(whose: &[Whose]) -> Vec<Facts> {
    let fact = |w: &Whose| match w {
        Whose::Ours => Facts {
            inside: true,
            ..Facts::default()
        },
        Whose::Foreign => Facts {
            inside: true,
            ignored: true,
            ..Facts::default()
        },
        Whose::Outside => Facts::default(),
    };
    whose.iter().map(fact).collect()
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
    assert_eq!(
        classes.update(Msg::Follow(asked.clone())),
        None,
        "the same files: no second question"
    );
    assert_eq!(
        classes.view().of(
            Path::new("/r"),
            "target/gen.rs",
            Path::new("/r/target/gen.rs")
        ),
        None,
        "not known yet"
    );
    classes.update(Msg::Found {
        ticket,
        files: asked,
        facts: of(&[Whose::Ours, Whose::Foreign]),
        rules: Vec::new(),
    });
    assert_eq!(
        classes.view().of(
            Path::new("/r"),
            "target/gen.rs",
            Path::new("/r/target/gen.rs")
        ),
        Some(Whose::Foreign)
    );
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "src/a.rs", Path::new("/r/src/a.rs")),
        Some(Whose::Ours)
    );
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "src/b.rs", Path::new("/r/src/b.rs")),
        None,
        "no tab of it was asked"
    );
    assert_eq!(
        classes.view().of(
            Path::new("/r/.worktrees/1"),
            "src/a.rs",
            Path::new("/r/src/a.rs")
        ),
        None,
        "another checkout asks again"
    );
}

// TABS-21, TICKET-1, TICKET-5, TICKET-6: a newer question makes the older one old: its answer, which
// comes late, does not count, and the newer one cancels it; the answer that the tabs have stays
// until the newer one comes.
#[test]
fn a_late_answer_of_an_old_question_does_not_count() {
    let mut classes = Classes::default();
    let first = files("/r", &["a.md"]);
    let (one, _) = ask(&mut classes, &first);
    classes.update(Msg::Found {
        ticket: one,
        files: first.clone(),
        facts: of(&[Whose::Ours]),
        rules: Vec::new(),
    });
    let second = files("/r", &["a.md", "nested/n.md"]);
    let (two, replaced) = ask(&mut classes, &second);
    assert_eq!(replaced, None, "the first question has its answer");
    let third = files("/r", &["a.md", "nested/n.md", "c.md"]);
    let (three, replaced) = ask(&mut classes, &third);
    assert_eq!(
        replaced,
        Some(two),
        "the second question waits: the third cancels it"
    );
    classes.update(Msg::Found {
        ticket: two,
        files: second,
        facts: of(&[Whose::Foreign, Whose::Outside]),
        rules: Vec::new(),
    });
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "a.md", Path::new("/r/a.md")),
        Some(Whose::Ours),
        "the old answer does not count"
    );
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "nested/n.md", Path::new("/r/nested/n.md")),
        None
    );
    classes.update(Msg::Found {
        ticket: three,
        files: third,
        facts: of(&[Whose::Ours, Whose::Outside, Whose::Ours]),
        rules: Vec::new(),
    });
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "nested/n.md", Path::new("/r/nested/n.md")),
        Some(Whose::Outside)
    );
}

// TABS-14, TABS-22: a renamed tab shows another file: its class is not known until the tabs ask
// for the new file, so an old class never colors a new file.
#[test]
fn a_tab_of_another_file_asks_again() {
    let mut classes = Classes::default();
    let before = files("/r", &["target/gen.rs"]);
    let (ticket, _) = ask(&mut classes, &before);
    classes.update(Msg::Found {
        ticket,
        files: before,
        facts: of(&[Whose::Foreign]),
        rules: Vec::new(),
    });
    let after = Files {
        checkout: PathBuf::from("/r"),
        tabs: vec![("target/gen.rs".into(), PathBuf::from("/r/src/gen.rs"))],
        ..Files::default()
    };
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "target/gen.rs", Path::new("/r/src/gen.rs")),
        None,
        "another file under the old name"
    );
    ask(&mut classes, &after);
}

// TABS-21, TABS-22: the class follows the disk: when a look finds a file of a tab that it did not
// find, the head of git moved, or a walk of the tree came, as after a change of `.gitignore`, the
// tabs ask again, with no other change of the tabs.
#[test]
fn a_change_of_the_disk_asks_again() {
    let mut classes = Classes::default();
    let missing = Files {
        missing: vec!["target/gen.rs".into()],
        ..files("/r", &["target/gen.rs"])
    };
    let (ticket, _) = ask(&mut classes, &missing);
    classes.update(Msg::Found {
        ticket,
        files: missing.clone(),
        facts: of(&[Whose::Ours]),
        rules: Vec::new(),
    });
    assert_eq!(
        classes.update(Msg::Follow(missing)),
        None,
        "the same disk: no question"
    );
    let there = files("/r", &["target/gen.rs"]);
    let (ticket, _) = ask(&mut classes, &there);
    classes.update(Msg::Found {
        ticket,
        files: there.clone(),
        facts: of(&[Whose::Foreign]),
        rules: Vec::new(),
    });
    assert_eq!(
        classes.view().of(
            Path::new("/r"),
            "target/gen.rs",
            Path::new("/r/target/gen.rs")
        ),
        Some(Whose::Foreign)
    );
    let moved = Files {
        head: Some(SystemTime::UNIX_EPOCH),
        ..there
    };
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
    classes.update(Msg::Found {
        ticket,
        files: files("/r", &["a.md"]),
        facts: of(&[Whose::Outside]),
        rules: Vec::new(),
    });
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "a.md", Path::new("/r/a.md")),
        None
    );
    assert_eq!(classes.waiting(), Some(ticket), "the question still waits");
    classes.update(Msg::Found {
        ticket,
        files: asked,
        facts: of(&[Whose::Ours]),
        rules: Vec::new(),
    });
    assert_eq!(
        classes
            .view()
            .of(Path::new("/r"), "b.md", Path::new("/r/b.md")),
        Some(Whose::Ours)
    );
}

// TABS-22: the answer keeps the rule files that it lists, for the look; an old answer leaves them.
#[test]
fn the_answer_keeps_its_rule_files() {
    let mut classes = Classes::default();
    let asked = files("/r", &["a.md"]);
    let (ticket, _) = ask(&mut classes, &asked);
    assert!(classes.rules().is_empty());
    let rules = vec![PathBuf::from("/r/.gitignore")];
    classes.update(Msg::Found {
        ticket,
        files: asked.clone(),
        facts: of(&[Whose::Ours]),
        rules: rules.clone(),
    });
    assert_eq!(classes.rules(), rules);
    let stamped = Files {
        stamps: vec![(
            PathBuf::from("/r/.gitignore"),
            Some((SystemTime::UNIX_EPOCH, 8)),
        )],
        ..asked
    };
    ask(&mut classes, &stamped);
    assert_eq!(
        classes.rules(),
        rules,
        "the rules stay while the next question waits"
    );
}

// TABS-6, TABS-21, TABS-22, CORE-3: the tabs make whose a file is of the facts of the disk that the
// runtime found: outside the checkout is outside; in its `.git` folder is foreign; in a folder
// with a `.git` of its own, a linked worktree and a clone that `.gitmodules` does not name are
// another checkout, outside, and any other `.git` file and a listed `.git` folder are a submodule,
// foreign, also where git does not ignore the file; else a file that git ignores is foreign, and
// every other file, also one that is not there, is ours.
#[test]
fn the_facts_of_the_disk_give_whose_a_file_is() {
    use Whose::{Foreign, Ours, Outside};
    let plain = Facts {
        inside: true,
        ..Facts::default()
    };
    let nested = |n: Nested, ignored: bool| Facts {
        nested: Some(n),
        ignored,
        ..plain
    };
    let outside_git = Facts {
        ignored: true,
        nested: Some(Nested::GitFile),
        ..Facts::default()
    };
    let in_git = Facts {
        in_git: true,
        ..plain
    };
    let in_git_worktree = Facts {
        nested: Some(Nested::Worktree),
        ..in_git
    };
    let (worktree, ignored_worktree) = (
        nested(Nested::Worktree, false),
        nested(Nested::Worktree, true),
    );
    let (clone, git_file, listed) = (
        nested(Nested::Unlisted, false),
        nested(Nested::GitFile, false),
        nested(Nested::Listed, false),
    );
    let ignored = Facts {
        ignored: true,
        ..plain
    };
    let cases = [
        (Facts::default(), Outside, "outside the checkout"),
        (outside_git, Outside, "outside, whatever else"),
        (in_git, Foreign, "the .git folder"),
        (in_git_worktree, Foreign, "the .git folder first"),
        (worktree, Outside, "a linked worktree"),
        (
            ignored_worktree,
            Outside,
            "a linked worktree in an ignored folder",
        ),
        (clone, Outside, "a clone of its own"),
        (git_file, Foreign, "a submodule with a .git file"),
        (listed, Foreign, "a submodule that .gitmodules names"),
        (ignored, Foreign, "a file that git ignores"),
        (
            plain,
            Ours,
            "a file of the checkout, or one that is not there",
        ),
    ];
    for (facts, class, why) in cases {
        assert_eq!(whose(&facts), class, "{why}");
    }
}

// TABS-21, TABS-22, VIEW-1: the view of the classes gives what the tab row draws of them: the files
// of the last answer and whose each one is; before an answer it names no file.
#[test]
fn the_view_gives_the_files_of_the_answer_and_whose_each_is() {
    let mut classes = Classes::default();
    let asked = files("/r", &["a.md", "b.md"]);
    let (ticket, _) = ask(&mut classes, &asked);
    assert_eq!(classes.view().whose, [], "no answer yet");
    classes.update(Msg::Found {
        ticket,
        files: asked.clone(),
        facts: of(&[Whose::Outside, Whose::Ours]),
        rules: Vec::new(),
    });
    let view = classes.view();
    assert_eq!(
        (view.files, view.whose),
        (&asked, &[Whose::Outside, Whose::Ours][..])
    );
    assert_eq!(
        view.of(Path::new("/r"), "a.md", Path::new("/r/a.md")),
        Some(Whose::Outside)
    );
}

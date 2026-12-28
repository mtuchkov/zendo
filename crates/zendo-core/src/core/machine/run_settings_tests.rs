use super::{Answer, Files, Msg, Name, Out, RunSettings, Values};
use crate::core::shared::setting::{Keep, Level, Setting};

fn files() -> Files {
    Files {
        width: "profiles/work.toml".into(),
        code_width: "config.toml".into(),
    }
}

fn run(width: u16, code_width: u16) -> RunSettings {
    RunSettings::new(Values { width, code_width }, true, files())
}

/// The rows of the open question: the setting, its old and new value, and its mark.
fn rows(s: &RunSettings) -> Vec<(Name, u16, u16, bool)> {
    let shown = s.view().expect("the question is open");
    shown
        .rows
        .iter()
        .map(|r| (r.name, r.old, r.new, r.marked))
        .collect()
}

// PANES-22, KEEP-1: the width keys change the column of the run in steps of 4, within 30 and 300,
// and the status bar says the new width; nothing goes to the runtime.
#[test]
fn the_width_keys_change_the_columns_of_the_run() {
    let mut s = run(76, 120);
    let outs = s.update(Msg::Wider { code: false, by: 4 });
    assert_eq!(outs, vec![Out::Tell("text width 80".into())]);
    assert_eq!(
        s.update(Msg::Wider { code: true, by: -4 }),
        vec![Out::Tell("code width 116".into())]
    );
    assert_eq!((s.width(), s.code_width()), (80, 116));
    let mut narrow = run(32, 298);
    narrow.update(Msg::Wider {
        code: false,
        by: -4,
    });
    narrow.update(Msg::Wider { code: true, by: 4 });
    assert_eq!((narrow.width(), narrow.code_width()), (30, 300));
}

// KEEP-2, KEEP-7: with no change the quit goes on; with a change it opens the question with each
// changed setting marked, and the checkbox below the rule not marked; while
// `ask_to_keep_settings` is false the quit goes on.
#[test]
fn the_quit_asks_only_for_the_settings_that_changed() {
    let mut s = run(76, 120);
    assert_eq!(s.update(Msg::Quit { project: true }), vec![Out::Quit]);
    s.update(Msg::Wider { code: false, by: 4 });
    assert!(s.update(Msg::Quit { project: true }).is_empty());
    assert!(s.asking());
    assert_eq!(rows(&s), vec![(Name::Width, 76, 80, true)]);
    let shown = s.view().unwrap();
    assert_eq!((shown.cursor, shown.never, shown.project), (0, false, true));
    assert!(
        s.update(Msg::Quit { project: true }).is_empty(),
        "a quit while the question is open"
    );
    let mut never = RunSettings::new(
        Values {
            width: 76,
            code_width: 120,
        },
        false,
        files(),
    );
    never.update(Msg::Wider { code: true, by: 4 });
    assert_eq!(never.update(Msg::Quit { project: true }), vec![Out::Quit]);
    assert!(!never.asking());
}

// KEEP-3, KEEP-11: the arrows move over the rows and the row of the checkbox, the toggle takes the
// mark of a row, and the answer project keeps only the marked settings there, then quits.
#[test]
fn the_answer_project_keeps_the_marked_settings() {
    let mut s = run(76, 120);
    s.update(Msg::Wider { code: false, by: 4 });
    s.update(Msg::Wider { code: true, by: -8 });
    s.update(Msg::Quit { project: true });
    assert_eq!(
        rows(&s),
        vec![
            (Name::Width, 76, 80, true),
            (Name::CodeWidth, 120, 112, true)
        ]
    );
    s.update(Msg::Down);
    s.update(Msg::Toggle);
    s.update(Msg::Down);
    s.update(Msg::Down);
    assert_eq!(s.view().unwrap().cursor, 2, "the last row is the checkbox");
    s.update(Msg::Up);
    s.update(Msg::Up);
    s.update(Msg::Up);
    assert_eq!(s.view().unwrap().cursor, 0);
    let outs = s.update(Msg::Answer(Answer::Project));
    let keep = Keep {
        level: Some(Level::Project),
        settings: vec![Setting::Width(80)],
        never_ask: false,
    };
    assert_eq!(outs, vec![Out::Keep(keep), Out::Quit]);
    assert!(!s.asking() && s.keeping());
    // A later quit asks only for a newer change.
    assert_eq!(s.update(Msg::Quit { project: true }), vec![Out::Quit]);
}

// KEEP-4, KEEP-6: the answer profile keeps the marked settings at the level of the profile; the
// checkbox below the rule writes that the question comes no more, and no later quit asks.
#[test]
fn the_answer_profile_with_the_checkbox_asks_no_more() {
    let mut s = run(76, 120);
    s.update(Msg::Wider {
        code: false,
        by: -4,
    });
    s.update(Msg::Quit { project: false });
    s.update(Msg::Down);
    s.update(Msg::Toggle);
    assert!(s.view().unwrap().never);
    let outs = s.update(Msg::Answer(Answer::Profile));
    let keep = Keep {
        level: Some(Level::Profile),
        settings: vec![Setting::Width(72)],
        never_ask: true,
    };
    assert_eq!(outs, vec![Out::Keep(keep), Out::Quit]);
    s.update(Msg::Wider {
        code: false,
        by: -4,
    });
    assert_eq!(s.update(Msg::Quit { project: false }), vec![Out::Quit]);
}

// KEEP-2, KEEP-5, KEEP-12: without a main checkout the answer project does nothing; nowhere keeps no
// setting and quits; `esc` closes the question, keeps the values of the run and quits not; a quit
// after it asks again.
#[test]
fn nowhere_keeps_nothing_and_back_stays() {
    let mut s = run(76, 120);
    s.update(Msg::Wider { code: false, by: 4 });
    s.update(Msg::Quit { project: false });
    assert!(s.update(Msg::Answer(Answer::Project)).is_empty());
    assert!(s.asking());
    s.update(Msg::Down);
    s.update(Msg::Toggle);
    assert!(s.update(Msg::Back).is_empty());
    assert!(!s.asking());
    assert_eq!(s.width(), 80);
    s.update(Msg::Quit { project: false });
    assert!(
        !s.view().unwrap().never,
        "the checkbox of the last question is gone"
    );
    assert_eq!(s.update(Msg::Answer(Answer::Nowhere)), vec![Out::Quit]);
    assert!(!s.keeping());
}

// KEEP-3, KEEP-6, KEEP-12: with no setting marked, project keeps nothing; with the checkbox, nowhere still writes
// that the question comes no more.
#[test]
fn an_answer_with_no_mark_keeps_no_setting() {
    let mut s = run(76, 120);
    s.update(Msg::Wider { code: false, by: 4 });
    s.update(Msg::Quit { project: true });
    s.update(Msg::Toggle);
    assert_eq!(s.update(Msg::Answer(Answer::Project)), vec![Out::Quit]);
    s.update(Msg::Wider { code: false, by: 4 });
    s.update(Msg::Quit { project: true });
    s.update(Msg::Down);
    s.update(Msg::Toggle);
    let keep = Keep {
        level: None,
        settings: Vec::new(),
        never_ask: true,
    };
    assert_eq!(
        s.update(Msg::Answer(Answer::Nowhere)),
        vec![Out::Keep(keep), Out::Quit]
    );
}

// KEEP-9, TICKET-1: the answer of a keep counts only while a keep waits; its failures go to the
// status bar and stay for the words after the exit.
#[test]
fn the_answer_of_a_keep_counts_while_a_keep_waits() {
    let mut s = run(76, 120);
    assert!(s.update(Msg::Kept(vec!["late".into()])).is_empty());
    s.update(Msg::Wider { code: false, by: 4 });
    s.update(Msg::Quit { project: true });
    s.update(Msg::Answer(Answer::Profile));
    let words = "text width is not kept: disk full".to_string();
    assert_eq!(
        s.update(Msg::Kept(vec![words.clone()])),
        vec![Out::Tell(words.clone())]
    );
    assert!(!s.keeping());
    assert_eq!(s.failed(), [words]);
}

// KEEP-13, KEEP-4: the question names the file that the answer profile writes for each of its
// settings, each file once.
#[test]
fn the_question_names_the_files_of_the_answer_profile() {
    let mut s = run(76, 120);
    s.update(Msg::Wider { code: false, by: 4 });
    s.update(Msg::Quit { project: true });
    assert_eq!(s.view().unwrap().profile, ["profiles/work.toml"]);
    s.update(Msg::Back);
    s.update(Msg::Wider { code: true, by: 4 });
    s.update(Msg::Quit { project: true });
    assert_eq!(
        s.view().unwrap().profile,
        ["profiles/work.toml", "config.toml"]
    );
    let same = Files {
        width: "config.toml".into(),
        code_width: "config.toml".into(),
    };
    let mut both = RunSettings::new(
        Values {
            width: 76,
            code_width: 120,
        },
        true,
        same,
    );
    both.update(Msg::Wider { code: false, by: 4 });
    both.update(Msg::Wider { code: true, by: 4 });
    both.update(Msg::Quit { project: true });
    assert_eq!(both.view().unwrap().profile, ["config.toml"]);
}

//! The backups that wait, alone (COMP-4).
use super::*;
use std::time::{Duration, SystemTime};

fn path() -> PathBuf {
    PathBuf::from("/r/docs/a.md")
}

fn text(t: &str) -> Version {
    Version::Text(t.to_string())
}

fn both(file: Version, backup: Version) -> Found {
    Found::Both(Versions { file, backup })
}

/// The backups after a conflict of `a.md`: the file holds "outside", the backup the text of zendo.
fn kept() -> Conflicts {
    let mut c = Conflicts::default();
    c.update(Msg::Keep { path: path(), text: "zendo\nmine\n".into() });
    c.update(Msg::Found { path: path(), found: both(text("zendo\noutside\n"), text("zendo\nmine\n")) });
    c
}

fn stamp(secs: u64) -> Stamp {
    Stamp { file: Some((SystemTime::UNIX_EPOCH + Duration::from_secs(secs), 4)), backup: Some((SystemTime::UNIX_EPOCH, 4)) }
}

// WRITE-18: two changes of one line meet; changes of two paragraphs, a change of one side only,
// and the same change on both sides do not.
#[test]
fn changes_of_one_line_meet() {
    let base = "# A\n\nfirst\n\nlast\n";
    assert!(meet(base, "# A\n\nfirst mine\n\nlast\n", "# A\n\nfirst theirs\n\nlast\n"));
    assert!(!meet(base, "# A\n\nfirst mine\n\nlast\n", "# A\n\nfirst\n\nlast\n"));
    assert!(!meet(base, "# A\n\nfirst\n\nlast mine\n", "# A\n\nfirst theirs\n\nlast\n"));
    assert!(!meet(base, "# A\n\nfirst same\n\nlast\n", "# A\n\nfirst same\n\nlast\n"));
    assert!(!meet(base, "# A\n\nfirst\n\nlast\nmine\n", "# A\n\nfirst\n\nlast\ntheirs\n"), "new lines at one place");
    assert!(!meet("a", "a one two", "a\noutside"), "a new line after a changed line");
    assert!(meet(base, "# A\n\n\nlast\n", "# A\n\nfirst theirs\n\nlast\n"), "a deleted line that changed");
}

// WRITE-19, WRITE-26: a conflict keeps the text of zendo beside the file and holds the writes; the
// question shows when the runtime tells the two versions, and names the lines that can be lost.
#[test]
fn a_conflict_keeps_the_text_of_zendo_and_asks() {
    let mut c = Conflicts::default();
    let outs = c.update(Msg::Keep { path: path(), text: "zendo\nmine\n".into() });
    assert_eq!(outs, vec![Out::Ask(Reconcile::Keep { path: path(), text: "zendo\nmine\n".into() }), Out::Hold(path())]);
    assert!(c.holds(&path()));
    assert!(c.shown().is_none(), "no question before the backup is there");
    c.update(Msg::Found { path: path(), found: both(text("zendo\noutside\n"), text("zendo\nmine\n")) });
    let (shown, question) = c.shown().expect("the question");
    assert_eq!(shown, path());
    assert!(question.contains("a.md~~") && question.contains("mine") && !question.contains("zendo\n"), "{question}");
}

// WRITE-29: the answer goes with the hashes of what the question showed; the choice on the disk
// ends the wait, with the text of the side.
#[test]
fn the_answer_goes_with_what_the_question_showed() {
    let mut c = kept();
    let outs = c.update(Msg::Answer(Some(Side::Backup)));
    let (file, backup) = (Some(BaseHash::of("zendo\noutside\n")), Some(BaseHash::of("zendo\nmine\n")));
    assert_eq!(outs, vec![Out::Ask(Reconcile::Choose { path: path(), keep: Side::Backup, file, backup })]);
    assert!(c.shown().is_none(), "the question goes while the choice runs");
    let outs = c.update(Msg::Found { path: path(), found: Found::Chosen(Side::Backup) });
    assert_eq!(outs, vec![Out::Done { path: path(), side: Some(Side::Backup), ours: true, text: Some("zendo\nmine\n".into()) }]);
    assert!(!c.holds(&path()));
}

// WRITE-29: a file that changed before the choice shows the conflict again, with what it holds now.
#[test]
fn a_changed_file_shows_the_conflict_again() {
    let mut c = kept();
    c.update(Msg::Answer(Some(Side::File)));
    let outs = c.update(Msg::Found { path: path(), found: both(text("zendo\nagain\n"), text("zendo\nmine\n")) });
    assert_eq!(outs, vec![Out::Hold(path())]);
    let (_, question) = c.shown().expect("the question again");
    assert!(question.contains("mine"), "{question}");
    let outs = c.update(Msg::Answer(Some(Side::File)));
    assert!(matches!(&outs[..], [Out::Ask(Reconcile::Choose { file, .. })] if *file == Some(BaseHash::of("zendo\nagain\n"))), "{outs:?}");
}

// WRITE-27: neither file holds text: a failure names the backup and the step; nothing is asked,
// and the writes wait.
#[test]
fn no_valid_version_is_a_failure() {
    let mut c = Conflicts::default();
    let outs = c.update(Msg::Found { path: path(), found: both(Version::Missing, Version::Bytes(BaseHash::of("x"))) });
    assert!(matches!(&outs[..], [Out::Hold(_), Out::Flash(f)] if f.contains("a.md~~") && f.contains("delete")), "{outs:?}");
    assert!(c.shown().is_none());
    assert!(c.holds(&path()));
    assert!(c.update(Msg::Answer(Some(Side::File))).is_empty(), "no answer to a question that does not show");
}

// WRITE-23, WRITE-28: a look that finds a backup, or a backup whose file changed, asks for the two
// files; a backup as it was asks nothing; a busy look asks again.
#[test]
fn a_look_asks_for_a_new_or_changed_backup() {
    let mut c = Conflicts::default();
    let look = || vec![Out::Ask(Reconcile::Look { path: path() })];
    assert_eq!(c.update(Msg::Seen(BTreeMap::from([(path(), stamp(1))]))), look());
    c.update(Msg::Found { path: path(), found: both(Version::Missing, Version::Missing) });
    assert_eq!(c.update(Msg::Seen(BTreeMap::from([(path(), stamp(1))]))), vec![], "the same backup");
    assert_eq!(c.update(Msg::Seen(BTreeMap::from([(path(), stamp(2))]))), look(), "the file changed");
    c.update(Msg::Found { path: path(), found: Found::Busy });
    assert_eq!(c.update(Msg::Seen(BTreeMap::from([(path(), stamp(2))]))), look(), "a busy look asks again");
}

// WRITE-23: a backup that went with no choice of zendo ends the wait; the file is read again.
#[test]
fn a_backup_that_went_ends_the_wait() {
    let mut c = kept();
    c.update(Msg::Seen(BTreeMap::from([(path(), stamp(1))])));
    assert_eq!(c.update(Msg::Seen(BTreeMap::new())), vec![Out::Ask(Reconcile::Look { path: path() })]);
    let outs = c.update(Msg::Found { path: path(), found: Found::None });
    assert_eq!(outs, vec![Out::Done { path: path(), side: None, ours: true, text: None }]);
    assert!(!c.holds(&path()));
}

// WRITE-26: the user puts the question off; a write of the file brings it again.
#[test]
fn a_question_put_off_comes_again_at_a_write() {
    let mut c = kept();
    c.update(Msg::Answer(None));
    assert!(c.shown().is_none());
    assert!(c.holds(&path()), "the writes still wait");
    c.update(Msg::Again(path()));
    assert!(c.shown().is_some());
}

// WRITE-23: a backup of a write that did not end with the text of the file loses nothing: it goes
// with no question.
#[test]
fn a_backup_like_the_file_goes_with_no_question() {
    let mut c = Conflicts::default();
    let outs = c.update(Msg::Found { path: path(), found: both(text("same\n"), text("same\n")) });
    let hash = Some(BaseHash::of("same\n"));
    assert_eq!(outs, vec![Out::Hold(path()), Out::Ask(Reconcile::Choose { path: path(), keep: Side::File, file: hash, backup: hash })]);
    assert!(c.shown().is_none());
}

// WRITE-23: the question of a backup of a write that did not end says so.
#[test]
fn the_question_of_a_stopped_write_says_so() {
    let mut c = Conflicts::default();
    c.update(Msg::Found { path: path(), found: both(text("half"), text("before\n")) });
    let (_, question) = c.shown().expect("the question");
    assert!(question.contains("did not end") && question.contains("before"), "{question}");
}

// FAIL-6: a failure of the runtime is told, and the backup still waits.
#[test]
fn a_failure_is_told_and_the_backup_waits() {
    let mut c = kept();
    c.update(Msg::Answer(Some(Side::Backup)));
    let outs = c.update(Msg::Found { path: path(), found: Found::Failed("the disk is full".into()) });
    assert!(matches!(&outs[..], [Out::Flash(f)] if f.contains("a.md") && f.contains("the disk is full")), "{outs:?}");
    assert!(c.holds(&path()));
    assert!(c.shown().is_some(), "the question shows again");
}

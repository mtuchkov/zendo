//! The backups that wait, alone (COMP-4).
use super::view::{Window, last_scroll};
use super::{
    BTreeMap, BaseHash, Cmd, Conflicts, Found, Light, Lost, Msg, News, Out, PathBuf, Row, Side,
    Stamp, Version, Versions, View, lost, window,
};
use crate::core::shared::agent::api::Api;
use std::time::{Duration, SystemTime};

fn path() -> PathBuf {
    PathBuf::from("/r/docs/a.md")
}

/// The light model that the root gives with a click (WRITE-20).
fn api() -> Api {
    Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: BTreeMap::new(),
    }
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
    c.update(Msg::Keep {
        path: path(),
        text: "zendo\nmine\n".into(),
        chosen: false,
    });
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\noutside\n"), text("zendo\nmine\n")),
    }));
    c
}

fn stamp(secs: u64) -> Stamp {
    Stamp {
        file: Some((SystemTime::UNIX_EPOCH + Duration::from_secs(secs), 4)),
        backup: Some((SystemTime::UNIX_EPOCH, 4)),
    }
}

// WRITE-19, WRITE-26: a conflict keeps the text of zendo beside the file and holds the writes; the
// question shows when the runtime tells the two versions, and names the lines that can be lost.
#[test]
fn a_conflict_keeps_the_text_of_zendo_and_asks() {
    let mut c = Conflicts::default();
    let outs = c.update(Msg::Keep {
        path: path(),
        text: "zendo\nmine\n".into(),
        chosen: false,
    });
    assert_eq!(
        outs,
        vec![
            Out::Ask(Cmd::Keep {
                path: path(),
                text: "zendo\nmine\n".into()
            }),
            Out::Hold(path())
        ]
    );
    assert!(c.holds(&path()));
    assert!(
        c.shown().is_none(),
        "no question before the backup is there"
    );
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\noutside\n"), text("zendo\nmine\n")),
    }));
    let (shown, question) = c.shown().expect("the question");
    assert_eq!(shown, path());
    assert!(
        question.contains("a.md~~") && question.contains("1 change of a.md~~"),
        "{question}"
    );
}

// WRITE-29: the answer goes with the hashes of what the question showed; the choice on the disk
// ends the wait, with the text of the side.
#[test]
fn the_answer_goes_with_what_the_question_showed() {
    let mut c = kept();
    let outs = c.update(Msg::Answer(Some(Side::Backup)));
    let (file, backup) = (
        Some(BaseHash::of("zendo\noutside\n")),
        Some(BaseHash::of("zendo\nmine\n")),
    );
    assert_eq!(
        outs,
        vec![Out::Ask(Cmd::Choose {
            path: path(),
            keep: Side::Backup,
            file,
            backup
        })]
    );
    assert!(
        c.shown().is_none(),
        "the question goes while the choice runs"
    );
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: Found::Chosen(Side::Backup),
    }));
    let versions = Versions {
        file: text("zendo\noutside\n"),
        backup: text("zendo\nmine\n"),
    };
    assert_eq!(
        outs,
        vec![Out::Done {
            path: path(),
            side: Some(Side::Backup),
            ours: true,
            versions: Some(versions),
            apart: false
        }]
    );
    assert!(!c.holds(&path()));
}

// WRITE-29: a file that changed before the choice shows the conflict again, with what it holds now.
#[test]
fn a_changed_file_shows_the_conflict_again() {
    let mut c = kept();
    c.update(Msg::Answer(Some(Side::File)));
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\nagain\n"), text("zendo\nmine\n")),
    }));
    assert_eq!(outs, vec![Out::Hold(path())]);
    assert!(c.shown().is_some(), "the question again");
    assert!(
        c.lost_rows()
            .unwrap()
            .iter()
            .any(|(_, row)| row == "− mine")
    );
    let outs = c.update(Msg::Answer(Some(Side::File)));
    assert!(
        matches!(&outs[..], [Out::Ask(Cmd::Choose { file, .. })] if *file == Some(BaseHash::of("zendo\nagain\n"))),
        "{outs:?}"
    );
}

// WRITE-27: neither file holds text: a failure names the backup and the step; nothing is asked,
// and the writes wait.
#[test]
fn no_valid_version_is_a_failure() {
    let mut c = Conflicts::default();
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: both(Version::Missing, Version::Bytes(BaseHash::of("x"))),
    }));
    assert!(
        matches!(&outs[..], [Out::Hold(_), Out::Flash(f)] if f.contains("a.md~~") && f.contains("delete")),
        "{outs:?}"
    );
    assert!(c.shown().is_none());
    assert!(c.holds(&path()));
    assert!(
        c.update(Msg::Answer(Some(Side::File))).is_empty(),
        "no answer to a question that does not show"
    );
}

// WRITE-23, WRITE-28: a look that finds a backup, or a backup whose file changed, asks for the two
// files; a backup as it was asks nothing; a busy look asks again.
#[test]
fn a_look_asks_for_a_new_or_changed_backup() {
    let mut c = Conflicts::default();
    let look = || vec![Out::Ask(Cmd::Look { path: path() })];
    assert_eq!(
        c.update(Msg::Seen(BTreeMap::from([(path(), stamp(1))]))),
        look()
    );
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(Version::Missing, Version::Missing),
    }));
    assert_eq!(
        c.update(Msg::Seen(BTreeMap::from([(path(), stamp(1))]))),
        vec![],
        "the same backup"
    );
    assert_eq!(
        c.update(Msg::Seen(BTreeMap::from([(path(), stamp(2))]))),
        look(),
        "the file changed"
    );
    c.update(Msg::News(News::Found {
        path: path(),
        found: Found::Busy,
    }));
    assert_eq!(
        c.update(Msg::Seen(BTreeMap::from([(path(), stamp(2))]))),
        look(),
        "a busy look asks again"
    );
}

// WRITE-23: a backup that went with no choice of zendo ends the wait; the file is read again.
#[test]
fn a_backup_that_went_ends_the_wait() {
    let mut c = kept();
    c.update(Msg::Seen(BTreeMap::from([(path(), stamp(1))])));
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\noutside\n"), text("zendo\nmine\n")),
    }));
    assert_eq!(
        c.update(Msg::Seen(BTreeMap::new())),
        vec![Out::Ask(Cmd::Look { path: path() })],
        "S74-13 (m6): the look of a backup that went"
    );
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: Found::None,
    }));
    assert!(
        matches!(
            &outs[..],
            [Out::Done {
                side: None,
                ours: true,
                ..
            }]
        ),
        "{outs:?}"
    );
    assert!(!c.holds(&path()));
}

// WRITE-26: the user puts the question off; a write of the file brings it again.
#[test]
fn a_question_put_off_comes_again_at_a_write() {
    let mut c = kept();
    c.update(Msg::Answer(None));
    assert!(c.shown().is_none());
    assert!(c.holds(&path()), "the writes still wait");
    c.update(Msg::Again {
        path: path(),
        text: "zendo\nmine\n".into(),
    });
    assert!(c.shown().is_some());
}

// WRITE-23: a backup of a write that did not end with the text of the file loses nothing: it goes
// with no question.
#[test]
fn a_backup_like_the_file_goes_with_no_question() {
    let mut c = Conflicts::default();
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("same\n"), text("same\n")),
    }));
    let hash = Some(BaseHash::of("same\n"));
    assert_eq!(
        outs,
        vec![
            Out::Hold(path()),
            Out::Ask(Cmd::Choose {
                path: path(),
                keep: Side::File,
                file: hash.clone(),
                backup: hash
            })
        ]
    );
    assert!(c.shown().is_none());
}

// WRITE-23: the question of a backup of a write that did not end says so.
#[test]
fn the_question_of_a_stopped_write_says_so() {
    let mut c = Conflicts::default();
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("half"), text("before\n")),
    }));
    let (_, question) = c.shown().expect("the question");
    assert!(
        question.contains("did not end") && question.contains("before"),
        "{question}"
    );
    assert!(
        !question.contains("from before the write"),
        "S74-8: no claim of which file is whole: {question}"
    );
}

// FAIL-6, COMP-3: a failure of the runtime is told, to the parent too, and the backup still waits.
#[test]
fn a_failure_is_told_and_the_backup_waits() {
    let mut c = kept();
    c.update(Msg::Answer(Some(Side::Backup)));
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: Found::Failed("the disk is full".into()),
    }));
    assert!(
        matches!(&outs[..], [Out::Flash(f), Out::Failed(p)] if f.contains("a.md") && f.contains("the disk is full") && *p == path()),
        "{outs:?}"
    );
    assert!(c.holds(&path()));
    assert!(c.shown().is_some(), "the question shows again");
}

// WRITE-18, FAIL-6 (S74-1): a keep that fails holds the writes, says that the text is only in the
// editor, marks it not saved, tells the parent (COMP-3), and the next write tries the keep again
// with its text.
#[test]
fn a_failed_keep_is_told_and_tried_again() {
    let mut c = Conflicts::default();
    c.update(Msg::Keep {
        path: path(),
        text: "zendo\nmine\n".into(),
        chosen: false,
    });
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: Found::Failed("Permission denied".into()),
    }));
    assert!(
        matches!(&outs[..], [Out::Flash(f), Out::Unsaved(p), Out::Failed(q)] if f.contains("only in the editor") && f.contains("Permission denied") && *p == path() && *q == path()),
        "{outs:?}"
    );
    assert!(c.holds(&path()));
    let outs = c.update(Msg::Again {
        path: path(),
        text: "zendo\nmine more\n".into(),
    });
    assert_eq!(
        outs,
        vec![Out::Ask(Cmd::Keep {
            path: path(),
            text: "zendo\nmine more\n".into()
        })]
    );
}

// WRITE-26: a write that waits asks nothing of the disk: `name~~` keeps its text.
#[test]
fn a_held_write_leaves_the_backup_as_it_is() {
    let mut c = kept();
    assert!(
        c.update(Msg::Again {
            path: path(),
            text: "zendo\nmine more\n".into()
        })
        .is_empty()
    );
}

// WRITE-27, FAIL-6 (S74-10): each write held by a backup with no valid version shows the failure.
#[test]
fn a_held_write_with_no_valid_version_shows_the_failure_again() {
    let mut c = Conflicts::default();
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(Version::Missing, Version::Bytes(BaseHash::of("x"))),
    }));
    let outs = c.update(Msg::Again {
        path: path(),
        text: "t".into(),
    });
    assert!(
        matches!(&outs[..], [Out::Flash(f)] if f.contains("a.md~~")),
        "{outs:?}"
    );
}

// WRITE-20 (S74-9): a long lost line stays out of the words of the question: they and the
// answers fit a screen; the list of the changes has the line.
#[test]
fn a_long_lost_line_stays_out_of_the_question() {
    let mut c = Conflicts::default();
    let long = "word ".repeat(100);
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("file\n"), text(&format!("{long}\n"))),
    }));
    let (_, question) = c.shown().expect("the question");
    assert!(
        !question.contains("word word") && question.len() < 400,
        "{question}"
    );
    assert!(
        c.lost_rows()
            .unwrap()
            .iter()
            .any(|(_, row)| row.contains(long.trim_end()))
    );
}

// WRITE-29 (S74-13, m2): a question put off comes again when a choice of zendo met other files.
#[test]
fn a_choice_that_met_other_files_shows_the_question_put_off() {
    let mut c = kept();
    c.update(Msg::Answer(None));
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("same\n"), text("same\n")),
    }));
    assert!(c.shown().is_none(), "two equal files go with no question");
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("other\n"), text("same\n")),
    }));
    assert!(c.shown().is_some());
}

// WRITE-20: the question shows each change of `name~~` that the version from outside loses: the
// lines of `name~~`, and the lines of the file in their place.
#[test]
fn the_question_shows_each_lost_change() {
    let mut c = Conflicts::default();
    let backup = "# A\n\nfirst mine\n\nkept\n\nlast mine\n";
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(
            text("# A\n\nfirst\n\nkept\n\nnew from outside\n"),
            text(backup),
        ),
    }));
    let (_, question) = c.shown().expect("the question");
    assert!(question.contains("2 changes of a.md~~"), "{question}");
    let rows: Vec<String> = c
        .lost_rows()
        .expect("the changes")
        .iter()
        .map(|(_, row)| row.clone())
        .collect();
    assert_eq!(
        rows,
        [
            "line 3",
            "− first mine",
            "+ first",
            "line 7",
            "− last mine",
            "+ new from outside"
        ]
    );
    assert!(
        lost("x\nnew from outside\n", "x\n").is_empty(),
        "a line that only the file has loses nothing of name~~"
    );
}

// WRITE-20 (S77-1): the list of the changes scrolls within its rows, no further than its last
// full window; a new read of the files starts it at the top.
#[test]
fn the_list_of_the_changes_scrolls() {
    let mut c = kept();
    assert_eq!(c.lost_rows().unwrap().len(), 3);
    assert_eq!(c.lost_scroll(), 0);
    c.update(Msg::Scroll { by: 1, room: 2 });
    assert_eq!(c.lost_scroll(), 1);
    c.update(Msg::Scroll { by: 100, room: 2 });
    assert_eq!(
        c.lost_scroll(),
        2,
        "the last window of 2 rows: the row of more and the last row"
    );
    c.update(Msg::Scroll { by: 1, room: 3 });
    assert_eq!(c.lost_scroll(), 0, "the whole list fits: no scroll");
    c.update(Msg::Scroll { by: 1, room: 2 });
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\nagain\n"), text("zendo\nmine\n")),
    }));
    assert_eq!(c.lost_scroll(), 0);
}

// WRITE-20 (S77-1, S77-2): each row of the list can show in each room, the rows of more count the
// rows that do not show, and the last scroll shows the last row with no row of more below.
#[test]
fn the_window_of_the_list_shows_each_row_and_counts_the_rest() {
    for (n, room, scroll) in (0..30)
        .flat_map(|n| (0..12).flat_map(move |room| (0..34).map(move |scroll| (n, room, scroll))))
    {
        let w = window(n, room, scroll);
        let case = format!("{n} rows, room {room}, scroll {scroll}: {w:?}");
        assert!(
            w.len + usize::from(w.above) + usize::from(w.below) <= room,
            "{case}"
        );
        assert_eq!(
            w.above,
            w.start > 0 && room >= 2,
            "a row of more above when rows are above: {case}"
        );
        assert!(!w.below || w.start + w.len < n, "{case}");
        assert!(
            w.below || w.start + w.len == n || room < 3,
            "a row of more below when rows are below: {case}"
        );
        assert!(
            w.start <= last_scroll(n, room) && w.start + w.len <= n,
            "{case}"
        );
        assert!(
            room == 0 || n == 0 || w.len >= 1,
            "a row of the list shows: {case}"
        );
        let last = window(n, room, last_scroll(n, room));
        assert!(
            room == 0 || last.start + last.len == n,
            "the last scroll shows the last row: {case}"
        );
    }
    assert_eq!(
        window(36, 10, 0),
        Window {
            start: 0,
            len: 9,
            above: false,
            below: true
        }
    );
    assert_eq!(
        window(36, 10, 100),
        Window {
            start: 27,
            len: 9,
            above: true,
            below: false
        }
    );
    assert_eq!(
        window(36, 10, 5),
        Window {
            start: 5,
            len: 8,
            above: true,
            below: true
        }
    );
}

// WRITE-20 (S77-6): when each paragraph changed on both sides, each lost paragraph has its own
// paragraph of the file in its place.
#[test]
fn each_lost_paragraph_has_its_paragraph_in_its_place() {
    let text = |who: &str| -> String {
        format!(
            "# A\n\n{}",
            (0..12)
                .map(|n| format!("paragraph {n} {who}\n\n"))
                .collect::<String>()
        )
    };
    let changes = lost(&text("theirs"), text("mine").trim_end());
    assert_eq!(changes.len(), 12, "{changes:?}");
    for (n, change) in changes.iter().enumerate() {
        assert_eq!(
            change,
            &Lost {
                at: 3 + 2 * n,
                backup: vec![format!("paragraph {n} mine")],
                file: vec![format!("paragraph {n} theirs")]
            }
        );
    }
}

// WRITE-20 (S77-7): a blank line is no lost change: a backup with one blank line more loses
// nothing to read, and the question says that the file has each line with text.
#[test]
fn a_blank_line_is_no_lost_change() {
    assert_eq!(lost("# A\nfirst\n", "# A\n\nfirst\n\n"), Vec::new());
    assert_eq!(
        lost("# A\n\nfirst\n", "# A\n\nfirst\n\nsecond\n"),
        vec![Lost {
            at: 5,
            backup: vec!["second".into()],
            file: Vec::new()
        }]
    );
    let mut c = Conflicts::default();
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("# A\nfirst\n"), text("# A\n\nfirst\n")),
    }));
    assert!(
        c.shown()
            .unwrap()
            .1
            .contains("The file has each line of a.md~~ that is not empty."),
        "{:?}",
        c.shown()
    );
}

// WRITE-20 (S77-8, Q12): a line that each text has once, as the title, holds its place: the lost
// change is the line around it that the file has not, not the title.
#[test]
fn a_line_that_each_text_has_once_holds_its_place() {
    assert_eq!(
        lost("# A\nend\nend\n", "end\n# A\n"),
        vec![Lost {
            at: 1,
            backup: vec!["end".into()],
            file: Vec::new()
        }]
    );
}

// WRITE-19 (S74-21): a keep that failed and goes again with a later text keeps that text as the
// text of zendo: its backup is no backup that was there.
#[test]
fn a_keep_again_with_a_later_text_is_the_text_of_zendo() {
    let mut c = Conflicts::default();
    c.update(Msg::Keep {
        path: path(),
        text: "zendo\nmine\n".into(),
        chosen: false,
    });
    c.update(Msg::News(News::Found {
        path: path(),
        found: Found::Failed("Permission denied".into()),
    }));
    c.update(Msg::Again {
        path: path(),
        text: "zendo\nmine more\n".into(),
    });
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\noutside\n"), text("zendo\nmine more\n")),
    }));
    assert_eq!(
        outs,
        vec![Out::Hold(path())],
        "no word of a backup that was there"
    );
    assert!(c.shown().unwrap().1.contains("keeps the text of zendo"));
}

// FAIL-6 (S74-22): the words fit the case: a backup that was there and equal to the file goes
// with no word of a question; a backup of zendo that changed since is told so; the question after
// a choice says that the file keeps the version that the user chose.
#[test]
fn the_words_fit_the_case() {
    let mut c = Conflicts::default();
    c.update(Msg::Keep {
        path: path(),
        text: "zendo\nmine\n".into(),
        chosen: false,
    });
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("same\n"), text("same\n")),
    }));
    assert!(
        !outs
            .iter()
            .any(|o| matches!(o, Out::Flash(f) if f.contains("asks about it first"))),
        "{outs:?}"
    );

    let mut c = kept();
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\noutside\n"), text("zendo\nmerged by hand\n")),
    }));
    assert!(
        outs.iter()
            .any(|o| matches!(o, Out::Flash(f) if f.contains("changed since zendo wrote it"))),
        "{outs:?}"
    );
    assert!(
        c.shown()
            .unwrap()
            .1
            .contains("changed since zendo wrote it")
    );

    let mut c = Conflicts::default();
    c.update(Msg::Keep {
        path: path(),
        text: "zendo\nmine\n".into(),
        chosen: true,
    });
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("zendo\nchosen\n"), text("zendo\nmine\n")),
    }));
    assert!(
        c.shown().unwrap().1.contains("the version that you chose"),
        "{}",
        c.shown().unwrap().1
    );
}

// VIEW-1, WRITE-18, WRITE-20: the view gives what the question draws: the name of the file, its
// words, the lost changes from the first row that shows, and the button that asks the agent; with
// no question, nothing shows.
#[test]
fn the_view_gives_what_the_question_shows() {
    assert_eq!(
        Conflicts::default().view(),
        View::default(),
        "no question shows"
    );
    let mut c = kept();
    c.update(Msg::Scroll { by: 1, room: 2 });
    let view = c.view();
    assert!(
        view.shows && view.name == "a.md" && view.words.contains("1 change of a.md~~"),
        "{view:?}"
    );
    let rows: Vec<(Row, &str)> = view
        .rows
        .iter()
        .map(|(row, text)| (*row, text.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            (Row::At, "line 2"),
            (Row::Lost, "− mine"),
            (Row::File, "+ outside")
        ]
    );
    assert_eq!(
        (view.scroll, view.explanation, view.can_explain),
        (1, None, true)
    );
}

// WRITE-20, TICKET-1, NAMES-21: a click on the button asks the light model that the root told
// once, with a new ticket and the lost changes; a second click while it runs asks nothing, and with
// no model the question says why and asks nothing.
#[test]
fn a_click_on_explain_asks_the_light_model_once() {
    let mut c = kept();
    assert!(c.update(Msg::Light(Light::Ready(api()))).is_empty());
    let outs = c.update(Msg::Explain {
        agent: "claude".into(),
    });
    let [
        Out::Ask(Cmd::Explain {
            api: asked,
            ticket,
            prompt,
        }),
    ] = &outs[..]
    else {
        panic!("one question to the model: {outs:?}")
    };
    assert!(
        *asked == api()
            && *ticket == 1
            && prompt.contains("− mine")
            && prompt.contains("zendo\noutside"),
        "{prompt}"
    );
    assert_eq!(
        c.update(Msg::Explain {
            agent: "claude".into()
        }),
        vec![],
        "the question runs"
    );
    assert_eq!(
        c.view().explanation.as_deref(),
        Some("claude explains the lost changes…")
    );
    let mut missing = kept();
    missing.update(Msg::Light(Light::Ready(api())));
    missing.update(Msg::Light(Light::Missing));
    assert_eq!(
        missing.update(Msg::Explain {
            agent: "claude".into()
        }),
        vec![]
    );
    assert!(
        missing
            .view()
            .explanation
            .is_some_and(|said| said.contains("no light model"))
    );
}

// WRITE-20, WRITE-1: the question to the light model names no file, so it waits in the queue of
// no path; each command of a backup names its file.
#[test]
fn only_the_question_to_the_light_model_names_no_file() {
    let explain = Cmd::Explain {
        api: api(),
        ticket: 1,
        prompt: "why".into(),
    };
    assert_eq!(explain.path(), None);
    assert_eq!(Cmd::Look { path: path() }.path(), Some(&path()));
}

// WRITE-20 (S77-3, S77-9): a page down moves the list by the rows that show; a page up by the
// rows of the window that it reaches, so that it ends right above the first row that showed.
#[test]
fn a_page_moves_the_list_by_the_rows_that_show() {
    let mut c = Conflicts::default();
    let backup: String = (1..=12).map(|n| format!("mine {n}\n\n")).collect();
    let file: String = (1..=12).map(|n| format!("theirs {n}\n\n")).collect();
    c.update(Msg::News(News::Found {
        path: path(),
        found: both(text(&file), text(&backup)),
    }));
    assert_eq!(c.view().rows.len(), 36, "12 changes of 3 rows");
    c.update(Msg::Page { up: false, room: 6 });
    assert_eq!(
        c.view().scroll,
        5,
        "down by the 5 rows that showed under no row of more above"
    );
    c.update(Msg::Page { up: false, room: 6 });
    assert_eq!(
        c.view().scroll,
        9,
        "down by the 4 rows between the rows of more"
    );
    c.update(Msg::Page { up: true, room: 6 });
    assert_eq!(
        c.view().scroll,
        5,
        "up by the 4 rows of a window with a row of more above and below"
    );
    c.update(Msg::Page { up: true, room: 6 });
    c.update(Msg::Page { up: true, room: 6 });
    assert_eq!(c.view().scroll, 0, "no further than the top");
    c.update(Msg::Scroll {
        by: isize::MAX,
        room: 6,
    });
    c.update(Msg::Page { up: true, room: 6 });
    assert_eq!(
        c.view().scroll,
        27,
        "up from the bottom by 4, not by the 5 rows that showed there"
    );
}

// COMP-6, TICKET-1, WRITE-20: the answer of the light model comes back as news of the backups
// with the ticket of their question; the answer of an older ticket goes.
#[test]
fn the_answer_of_the_model_is_news_of_the_backups_with_its_ticket() {
    let mut c = kept();
    c.update(Msg::Light(Light::Ready(api())));
    let asked = c.update(Msg::Explain {
        agent: "claude".into(),
    });
    let [Out::Ask(Cmd::Explain { ticket, .. })] = &asked[..] else {
        panic!("the question goes to the model: {asked:?}");
    };
    let old = Msg::News(News::Explained {
        ticket: ticket + 1,
        answer: Ok("not this one".into()),
    });
    assert_eq!(c.update(old), []);
    assert_eq!(
        c.view().explanation.as_deref(),
        Some("claude explains the lost changes…"),
        "an answer of another ticket goes"
    );
    let answer = Msg::News(News::Explained {
        ticket: *ticket,
        answer: Ok("The heading loses a word.".into()),
    });
    assert_eq!(c.update(answer), []);
    assert_eq!(
        c.view().explanation.as_deref(),
        Some("claude: The heading loses a word.")
    );
}

// WRITE-26, COMP-6: a write that met a backup that waits makes the backups look at the two files,
// and the writes of the file wait; the answer of the look shows the question. A look that finds no
// backup any more ends the wait.
#[test]
fn a_write_over_a_backup_that_waits_asks_for_a_look() {
    let mut c = Conflicts::default();
    assert_eq!(
        c.update(Msg::Look(path())),
        vec![Out::Ask(Cmd::Look { path: path() }), Out::Hold(path())]
    );
    assert!(
        c.holds(&path()) && c.shown().is_none(),
        "no question before the look"
    );
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: both(text("outside\n"), text("zendo\n")),
    }));
    assert_eq!(outs, vec![Out::Hold(path())]);
    assert!(c.shown().is_some(), "the question of the backup");

    let mut c = Conflicts::default();
    c.update(Msg::Look(path()));
    let outs = c.update(Msg::News(News::Found {
        path: path(),
        found: Found::None,
    }));
    assert!(
        matches!(
            &outs[..],
            [Out::Done {
                side: None,
                versions: None,
                ..
            }]
        ),
        "{outs:?}"
    );
    assert!(!c.holds(&path()));
}

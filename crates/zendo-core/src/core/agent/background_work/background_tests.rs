//! The background processes alone (COMP-4).
use super::{Background, Bg, Cmd, Duration, FORCE_AFTER, Instant, Msg, Out, Proc};
use crate::core::shared::LogFailure;
use ratatui::layout::Rect;
use ratatui::style::Style;
use zendo_test_support::testing;
use zendo_test_support::testing::screen::test_terminal;

fn bg(pgid: u32, key: &str, at: Instant) -> Bg {
    Bg {
        pgid,
        label: format!("job {pgid}"),
        started: at,
        key: key.into(),
        stopping: None,
    }
}

/// A process that leads its own group, `secs` old.
fn proc(pid: u32, ppid: u32, secs: u64, args: &str) -> Proc {
    Proc {
        pid,
        ppid,
        pgid: pid,
        secs,
        args: args.into(),
    }
}

fn stop(pgid: u32, force: bool) -> Out {
    Out::Do(Cmd::Stop {
        pgid,
        force,
        label: format!("job {pgid}"),
    })
}

/// A scan of zendo, the process 1, with no terminal of the user.
fn scan(b: &mut Background, procs: Vec<Proc>, exist: Vec<u32>, at: Instant) -> Vec<Out> {
    b.update(
        Msg::Procs {
            me: 1,
            procs,
            exist,
        },
        at,
        &[],
    )
}

// COMP-4, BG-1, BG-3, BG-4, BG-7: the list takes a new group once, says when it ended, signals a
// stop, and asks at the first quit; `esc` after the question leaves the processes running.
#[test]
fn the_background_runs_alone() {
    let (mut b, at) = (Background::default(), testing::now());
    b.update(Msg::Found(vec![bg(7, "s0", at), bg(8, "s0", at)]), at, &[]);
    b.update(Msg::Found(vec![bg(7, "s0", at)]), at, &[]);
    assert_eq!(b.list.len(), 2, "a group comes once");
    let out = scan(&mut b, Vec::new(), vec![7], at);
    assert_eq!(
        out,
        [Out::Info {
            key: "s0".into(),
            text: "job 8 ended · 0 s".into()
        }]
    );
    assert_eq!(b.update(Msg::Stop(7), at, &[]), [stop(7, false)]);
    // KEYMAP-11: the question names the key of `ok` that the parent gives, from the keymap.
    let asked = b.update(
        Msg::Quit {
            ok: Some("f9".into()),
        },
        at,
        &[],
    );
    assert_eq!(
        asked.last(),
        Some(&Out::MayQuit(false)),
        "the first quit asks"
    );
    let text = |t: &str| t.contains("quit again or f9 stops it") && !t.contains("enter");
    assert!(
        matches!(asked.first(), Some(Out::Flash(t)) if text(t)),
        "{asked:?}"
    );
    assert_eq!(
        b.update(
            Msg::Answer {
                ok: false,
                esc: true
            },
            at,
            &[]
        ),
        [Out::Quit]
    );
    assert!(
        b.list.is_empty(),
        "esc leaves them running and out of the list"
    );
}

// COMP-3, BG-1, BG-2, BG-10: a scan of the runtime keeps each group whose process still runs,
// and asks the parent to place each new group of a command under zendo, out of the terminals of
// the user; the list takes them only with `Found`.
#[test]
fn a_scan_asks_the_parent_to_place_the_new_groups() {
    let (mut b, at) = (Background::default(), testing::now());
    b.update(Msg::Found(vec![bg(7, "s0", at)]), at, &[]);
    let agent = [
        proc(10, 1, 9, "agent"),
        proc(7, 10, 9, "sh -c job"),
        proc(20, 10, 3, "sh -c sleep 9"),
    ];
    let terminal = [proc(30, 1, 9, "zsh"), proc(40, 30, 1, "sh -c npm run dev")];
    let msg = Msg::Procs {
        me: 1,
        procs: [&agent[..], &terminal[..]].concat(),
        exist: Vec::new(),
    };
    let out = b.update(msg, at, &[30]);
    let started = at - Duration::from_secs(3);
    assert_eq!(
        out,
        [Out::Place(vec![(10, started)])],
        "the group 7 runs: no line, and the parent places the new one by the process 10"
    );
    assert_eq!(
        b.list.iter().map(|b| b.pgid).collect::<Vec<_>>(),
        [7],
        "no new group before the parent places it"
    );
    assert!(
        scan(&mut b, vec![proc(7, 1, 9, "sh -c job")], Vec::new(), at).is_empty(),
        "nothing new"
    );
}

// COMP-3, COMP-9, BG-1: the parent gives the thread of each new group of the last scan, in its
// order; a group whose command a step runs now gets none and stays out of the list, and an answer
// with no scan before it adds nothing.
#[test]
fn the_threads_of_the_parent_place_the_new_groups() {
    let (mut b, at) = (Background::default(), testing::now());
    let procs = vec![
        proc(10, 1, 0, "agent"),
        proc(20, 10, 0, "sh -c sleep 9"),
        proc(21, 10, 0, "sh -c npm test"),
    ];
    let out = scan(&mut b, procs, Vec::new(), at);
    assert_eq!(out, [Out::Place(vec![(10, at), (10, at)])]);
    assert!(
        b.update(Msg::Placed(vec![Some("s1".into()), None]), at, &[])
            .is_empty()
    );
    let list: Vec<_> = b
        .list
        .iter()
        .map(|b| (b.pgid, &*b.label, &*b.key))
        .collect();
    assert_eq!(list, [(20, "sleep 9", "s1")], "only the placed group joins");
    b.update(Msg::Placed(vec![Some("s0".into())]), at, &[]);
    assert_eq!(b.list.len(), 1, "no scan waits for its threads");
}

// COMP-6, BG-3, BG-9: a stopped group that still runs after `FORCE_AFTER` gets the kill signal as
// a command of the component; a group that the runtime did not signal leaves the list.
#[test]
fn a_stop_that_does_not_end_goes_by_force() {
    let (mut b, at) = (Background::default(), testing::now());
    b.update(Msg::Found(vec![bg(7, "s0", at), bg(8, "s0", at)]), at, &[]);
    assert_eq!(b.update(Msg::Stop(7), at, &[]), [stop(7, false)]);
    assert!(
        b.update(Msg::Stop(7), at, &[]).is_empty(),
        "one signal for one stop"
    );
    let early = scan(&mut b, Vec::new(), vec![7, 8], at + FORCE_AFTER / 2);
    assert!(early.is_empty(), "{early:?}");
    let late = scan(&mut b, Vec::new(), vec![7, 8], at + FORCE_AFTER);
    assert_eq!(late, [stop(7, true)]);
    let refused = b.update(
        Msg::Refused {
            pgid: 8,
            label: "job 8".into(),
        },
        at,
        &[],
    );
    let text = "zendo did not stop job 8: its group 8 is not a background process";
    assert_eq!(refused, [Out::Flash(text.into())]);
    assert_eq!(b.list.iter().map(|b| b.pgid).collect::<Vec<_>>(), [7]);
}

// BG-15, BG-7, #94: a group that the user stopped ends with its line in the chat and a note for
// the agent of its thread; a group that ends by itself gives the agent no note.
#[test]
fn the_agent_learns_that_the_user_stopped_a_process() {
    let (mut b, at) = (Background::default(), testing::now());
    b.update(Msg::Found(vec![bg(7, "s0", at), bg(8, "s1", at)]), at, &[]);
    b.update(Msg::Stop(7), at, &[]);
    let ended = scan(&mut b, Vec::new(), Vec::new(), at);
    let note =
        "The user stopped the background process `job 7` in zendo: it did not end by itself.";
    assert_eq!(
        ended,
        [
            Out::Info {
                key: "s0".into(),
                text: "job 7 ended · 0 s".into()
            },
            Out::Note {
                key: "s0".into(),
                text: note.into()
            },
            Out::Info {
                key: "s1".into(),
                text: "job 8 ended · 0 s".into()
            },
        ]
    );
}

// COMMAND-8, FAIL-1, COMP-3, #354: the log of a stop that zendo cannot append goes up to the
// parent each time, which gives it to the one owner of the log file; the background processes
// keep no state for it, and the stop itself went on.
#[test]
fn a_log_of_the_stops_that_fails_goes_up() {
    let (mut b, at) = (Background::default(), testing::now());
    let failure = LogFailure {
        file: "/repo/.zendo/agent.log".into(),
        error: "Not a directory".into(),
    };
    let failed = || Msg::LogFailed(failure.clone());
    assert_eq!(
        b.update(failed(), at, &[]),
        [Out::LogFailed(failure.clone())]
    );
    assert_eq!(
        b.update(failed(), at, &[]),
        [Out::LogFailed(failure.clone())]
    );
}

type Places = (Option<Rect>, Vec<(Rect, u32, bool)>);

/// The rows that `b` draws for the thread `key` in an area of 40 × 3 at `at`, and the places
/// that it gives for the mouse.
fn drawn(b: &Background, key: &str, at: Instant) -> (Vec<String>, Places) {
    let mut term = test_terminal(40, 3);
    let mut places = (None, Vec::new());
    let area = Rect::new(0, 0, 40, 3);
    term.draw(|f| places = b.draw(f, area, Style::new(), key, at))
        .unwrap();
    let buffer = term.backend().buffer();
    let row = |y| {
        (0..40)
            .map(|x| buffer[(x, y)].symbol())
            .collect::<String>()
            .trim_end()
            .to_string()
    };
    ((0..3).map(row).collect(), places)
}

// VIEW-1, BG-1, BG-8, BG-11: the view draws the background line of a thread with the places of
// its mark, its names and its `×` in the last row of its area, and the list under `⏷` above the
// line, so the mark stays in its place; a click on a name tells its whole command in its chat.
#[test]
fn the_view_draws_the_line_of_a_thread() {
    let (mut b, at) = (Background::default(), testing::now());
    b.update(Msg::Found(vec![bg(7, "s0", at), bg(8, "s1", at)]), at, &[]);
    assert_eq!(b.height("s0"), 1);
    let (rows, (toggle, buttons)) = drawn(&b, "s0", at);
    assert_eq!(rows, ["", "", "⏵ 1 running · job 7 0 s ×"]);
    assert_eq!(
        toggle,
        Some(Rect::new(0, 2, 11, 1)),
        "the mark and the number"
    );
    assert_eq!(
        buttons,
        [
            (Rect::new(14, 2, 10, 1), 7, false),
            (Rect::new(24, 2, 1, 1), 7, true)
        ]
    );
    b.update(Msg::ToggleList, at, &[]);
    assert_eq!(b.height("s1"), 2, "the line and a row for each process");
    let (rows, (toggle, buttons)) = drawn(&b, "s1", at);
    assert_eq!(rows, ["", "  job 8 0 s ×", "⏷ 1 running"]);
    assert_eq!(toggle, Some(Rect::new(0, 2, 11, 1)), "the mark stays");
    assert_eq!(
        buttons,
        [
            (Rect::new(2, 1, 10, 1), 8, false),
            (Rect::new(12, 1, 1, 1), 8, true)
        ]
    );
    assert_eq!(b.height("s2"), 0, "no line without a process");
    assert_eq!(drawn(&b, "s2", at).1, (None, Vec::new()));
    let shown = b.update(Msg::Show(8), at + Duration::from_secs(40), &[]);
    let text = "runs in the background since 40 s ago: job 8";
    assert_eq!(
        shown,
        [Out::Info {
            key: "s1".into(),
            text: text.into()
        }]
    );
}

// BG-1, BG-7: the time of a process, as a line says it.
#[test]
fn the_time_of_a_process_reads_short() {
    use super::view::ran;
    assert_eq!(ran(Duration::from_secs(40)), "40 s");
    assert_eq!(ran(Duration::from_secs(14 * 60 + 5)), "14 min");
}

//! A probe of #216, only on the branch `ci/macos-probe`: the F5 terminal runs the wide command of
//! `alt_o_again_goes_through_the_terminals` before b4b251f9 (the absolute path of the test folder,
//! wider than the terminal) in a shell without marks, many times, each in new terminals, and the
//! probe keeps the raw bytes and the result of each run whose result keeps a tail of the command.
//!
//! `ZENDO_PROBE_DIR`: the folder of the records; `ZENDO_PROBE_RUNS`: the runs of each mode (100);
//! `ZENDO_PROBE_MODES`: the modes, `0` one write, `1` two writes split at the last column of the
//! prompt row, `2` one character later (`0,1,2`); `ZENDO_PROBE_SHELL`: the shell (`/bin/sh`), or
//! `bash-posix` for `bash --posix`.
mod common;

use common::waits::tick_until_told;
use common::{key, repo};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs};
use zendo::core::app::query;
use zendo::core::app::{Focus, ViewMsg};
use zendo::core::terms_io;
use zendo::core::{agent, app};
use zendo::runtime::Driver as App;
use zendo::session::probe::{self, Event, Record};
use zendo::text::terminal::shell;

fn app_with(name: &str, program: &str) -> (PathBuf, App) {
    let root = if env::var("ZENDO_PROBE_LINKED").is_ok() {
        // The test folder by the path of the temporary folder, not its real path: on macOS the
        // link `/var/folders/…` of the tests before 13b504a5.
        let d = env::temp_dir().join(format!("zendo-ui-{name}-{}", zendo::test_folder::tag()));
        let _ = fs::remove_dir_all(&d);
        common::make_repo(&d);
        fs::create_dir_all(d.join("docs/notes")).unwrap();
        fs::write(d.join("docs/notes/2026-11-12-a.md"), "# A\n").unwrap();
        d
    } else {
        repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n")])
    };
    let home = root.join(".home");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join(".bashrc"), "").unwrap();
    let program = if program == "bash-posix" {
        let wrapper = root.join("bash-posix");
        fs::write(&wrapper, "#!/bin/sh\nexec bash --posix \"$@\"\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
        wrapper.display().to_string()
    } else {
        program.to_string()
    };
    let programs = app::Programs {
        shell: Some(program),
        home: Some(home),
        ..Default::default()
    };
    let mut a = App::new(app::Config {
        programs,
        ..common::config(&root)
    })
    .unwrap();
    a.open_panel();
    (root, a)
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn wait(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    tick_until_told(a, what, done, |a| {
        (5..10)
            .map(|n| a.terminal_text(n))
            .collect::<Vec<_>>()
            .join("\n----\n")
    });
}

fn result(a: &App, i: usize) -> Option<(bool, String, String)> {
    let text = query::agent(a).result_text(shell(i), "t")?;
    let (head, rest) = text.split_once("\n```text\n")?;
    let output = rest.strip_suffix("\n```\n")?;
    let ended = !head.contains("runs, not complete");
    Some((ended, head.to_string(), output.to_string()))
}

fn to_input(a: &mut App) {
    alt(a, 'q');
    a.focus_on(Focus::Claude);
    a.agent_msg(agent::Msg::View(ViewMsg::Focus(false)));
}

/// `two_results` of b4b251f9^ with the API of today: the F5 terminal runs the wide command.
fn two_results(name: &str, program: &str) -> (PathBuf, App, String) {
    let (root, mut a) = app_with(name, program);
    key(&mut a, KeyCode::F(5));
    let go = root.join("go");
    let command = format!(
        "sh -c 'until [ -e {} ]; do sleep 0.01; done'; echo first",
        go.display()
    );
    a.term_put(0, &command, true);
    wait(&mut a, "the F5 terminal runs its command", |a| {
        query::agent(a).terminal_busy(0)
    });
    a.agent_msg(agent::Msg::Terms(terms_io::Msg::Put {
        command: "echo second".into(),
        run: true,
    }));
    wait(&mut a, "the result of the [>] terminal", |a| {
        result(a, 1).is_some_and(|(ended, _, output)| ended && output.contains("second"))
    });
    fs::write(&go, "").unwrap();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::F(5));
    wait(&mut a, "the result of the F5 terminal", |a| {
        result(a, 0).is_some_and(|(ended, _, output)| ended && output.contains("first"))
    });
    to_input(&mut a);
    (root, a, command)
}

/// What one run saw.
struct Run {
    command: String,
    texts: Vec<String>,
    failed: bool,
    first: Option<Record>,
    second: Option<Record>,
    screen: String,
}

fn one_run(program: &str, name: &str) -> Run {
    let (root, mut a, command) = two_results(name, program);
    a.open_shell(2, &root);
    let mut texts = Vec::new();
    let mut failed = false;
    for want in ["first", "second", "first"] {
        alt(&mut a, 'o');
        let text = common::input::text(&a);
        failed |= !(text.contains(want) && text.matches("echo ").count() == 1);
        texts.push(text);
    }
    let records = probe::take();
    let pick = |w: &str| records.iter().find(|r| r.command.contains(w)).cloned();
    let (first, second) = (pick("echo first"), pick("echo second"));
    // The result itself keeps a tail of the command: a part of the command or a second `echo `.
    let tail = first
        .as_ref()
        .is_some_and(|r| r.text.contains("echo ") || r.text.contains("done'"));
    let screen = a.terminal_text(shell(0));
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    Run {
        command,
        texts,
        failed: failed || tail,
        first,
        second,
        screen,
    }
}

fn shown(bytes: &[u8]) -> String {
    bytes.escape_ascii().to_string()
}

fn events(out: &mut String, r: &Record) {
    let _ = writeln!(out, "command: {}\nsent: {}", r.command, r.sent);
    for e in &r.events {
        let _ = match e {
            Event::Chunk(t, phase, b) => {
                writeln!(out, "{t:>9} read {phase} {} {}", b.len(), shown(b))
            }
            Event::Run(t) => writeln!(out, "{t:>9} run"),
            Event::Enter(t) => writeln!(out, "{t:>9} enter"),
            Event::Write(t, b) => writeln!(out, "{t:>9} write {} {}", b.len(), shown(b)),
            Event::Resize(t, r, c) => writeln!(out, "{t:>9} resize {r}x{c}"),
            Event::Put(t, r, c, col) => writeln!(out, "{t:>9} put {r}x{c} cursor col {col}"),
        };
    }
    let _ = writeln!(
        out,
        "out ({} bytes): {}\nresult text:\n{}\n",
        r.out.len(),
        shown(&r.out),
        r.text
    );
}

/// The sizes of the reads after `run`, and the resizes.
fn summary(r: Option<&Record>) -> String {
    let Some(r) = r else {
        return "no record".into();
    };
    let ran = r
        .events
        .iter()
        .position(|e| matches!(e, Event::Run(_)))
        .unwrap_or(0);
    let parts: Vec<String> = r.events[ran..]
        .iter()
        .filter_map(|e| match e {
            Event::Chunk(_, _, b) => Some(b.len().to_string()),
            Event::Write(_, b) => Some(format!("w{}", b.len())),
            Event::Resize(_, rows, cols) => Some(format!("resize{rows}x{cols}")),
            Event::Put(_, rows, cols, col) => Some(format!("put{rows}x{cols}@{col}")),
            _ => None,
        })
        .collect();
    let before: Vec<String> = r.events[..ran]
        .iter()
        .filter_map(|e| match e {
            Event::Resize(_, rows, cols) => Some(format!("resize{rows}x{cols}")),
            Event::Put(_, rows, cols, col) => Some(format!("put{rows}x{cols}@{col}")),
            _ => None,
        })
        .collect();
    // The first raw row holds a bare carriage return after text: the wrap of readline.
    let row = r.out.split(|b| *b == b'\n').next().unwrap_or_default();
    let bare = row
        .windows(2)
        .skip(1)
        .any(|w| w[0] == b'\r' && w[1] != b'\n');
    format!(
        "before run [{}] after run [{}] bare-cr-in-row-0 {bare}",
        before.join(" "),
        parts.join(" ")
    )
}

fn save(dir: &Path, label: &str, run: &Run) {
    let mut out = format!("command: {}\n", run.command);
    for (i, t) in run.texts.iter().enumerate() {
        let _ = writeln!(out, "--- alt-o {i}:\n{t}");
    }
    let _ = writeln!(out, "--- screen of F5:\n{}\n--- record of F5:", run.screen);
    if let Some(r) = &run.first {
        events(&mut out, r);
        fs::write(dir.join(format!("{label}.raw")), &r.out).unwrap();
    }
    let _ = writeln!(out, "--- record of [>]:");
    if let Some(r) = &run.second {
        events(&mut out, r);
    }
    fs::write(dir.join(format!("{label}.txt")), out).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "a probe of #216: run with --ignored"]
async fn probe_216_wrapped_command() {
    let dir = env::var("ZENDO_PROBE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| env::temp_dir().join("zendo-probe-216"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let runs: usize = env::var("ZENDO_PROBE_RUNS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(100);
    let modes = env::var("ZENDO_PROBE_MODES").unwrap_or_else(|_| "0,1,2".into());
    let program = env::var("ZENDO_PROBE_SHELL").unwrap_or_else(|_| "/bin/sh".into());
    let mut lines = vec![format!("shell {program}, {runs} runs of each mode {modes}")];
    let mut counts = Vec::new();
    for mode in modes
        .split(',')
        .filter_map(|m| m.trim().parse::<usize>().ok())
    {
        probe::SPLIT.store(mode, std::sync::atomic::Ordering::SeqCst);
        let (mut failed, mut kept_pass, mut done) = (0, false, 0);
        // `ZENDO_PROBE_PADS=a-b`: one run for each pad from a to b, the folder name longer by the
        // pad, so the end of the command falls on each column of its row.
        let pads: Vec<usize> = match env::var("ZENDO_PROBE_PADS").ok().and_then(|p| {
            let (a, b) = p.split_once('-')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        }) {
            Some((a, b)) => (a..=b).collect(),
            None => vec![0; runs],
        };
        for (k, pad) in pads.into_iter().enumerate() {
            let name = format!("out-again{}", "x".repeat(pad));
            probe::take();
            let run = one_run(&program, &name);
            let status = if run.failed { "FAIL" } else { "pass" };
            let label = format!("mode{mode}-{k:03}-pad{pad:02}-{status}");
            lines.push(format!("{label} {}", summary(run.first.as_ref())));
            eprintln!("{}", lines.last().unwrap());
            if run.failed || !kept_pass {
                save(&dir, &label, &run);
            }
            // The raw bytes of each run, for a replay with other rules.
            if let Some(r) = &run.first {
                fs::write(dir.join(format!("{label}.out")), &r.out).unwrap();
            }
            kept_pass |= !run.failed;
            failed += usize::from(run.failed);
            done += 1;
        }
        counts.push(format!("mode {mode}: {failed} of {done} failed"));
    }
    lines.extend(counts.iter().cloned());
    fs::write(dir.join("summary.txt"), lines.join("\n") + "\n").unwrap();
    eprintln!("{}", counts.join("\n"));
}

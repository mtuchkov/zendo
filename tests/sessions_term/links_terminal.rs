//! Links of the transcript from the bytes of a terminal (docs/zendo/panes/links.md): the program
//! runs in a pseudo-terminal with the mock agent, and the test writes the SGR mouse reports that a
//! terminal sends for a click, as the terminal of the user does. The other link tests give the
//! core mouse messages; this one goes through the input parser, the hit map and the executor.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::os::unix::fs::PermissionsExt;
use std::{env, fs, mem, thread};
use zendo_test_support::test_folder;

const COLS: u16 = 120;
const REPLY: &str = "see the [manual](https://example.com/docs) and [b.rs](src/b.rs#L40) and the [faq](https://example.com/faq) now";

/// A folder of its own for the test: a repository with `src/b.rs` of 60 lines, the folders of the
/// user, and a program `xdg-open` that writes what it gets to `opened`; what an earlier run left
/// is gone.
fn place(name: &str) -> (PathBuf, PathBuf) {
    let dir = test_folder::own(env::temp_dir().join(format!(
        "zendo-links-terminal-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    let root = dir.join("repo");
    for folder in ["docs/notes", "src", ".git/objects", ".git/refs"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::write(
        root.join("docs/notes/2026-12-08-a.md"),
        "# A\n\nfirst line\n",
    )
    .unwrap();
    let code: String = (1..=60).map(|i| format!("fn g{i}() {{}}\n")).collect();
    fs::write(root.join("src/b.rs"), code).unwrap();
    fs::create_dir_all(dir.join("home/.zendo")).unwrap();
    let config = format!(
        "music = false\nsound = false\ntips = false\nstats = false\ntrusted_dirs = [{{ dir = \"{}\", user = \"tester\" }}]\n",
        dir.display()
    );
    fs::write(dir.join("home/.zendo/config.toml"), config).unwrap();
    fs::create_dir_all(dir.join("bin")).unwrap();
    let opener = dir.join("bin/xdg-open");
    fs::write(
        &opener,
        format!(
            "#!/bin/sh\necho \"$1\" >> '{}'\n",
            dir.join("opened").display()
        ),
    )
    .unwrap();
    fs::set_permissions(&opener, PermissionsExt::from_mode(0o755)).unwrap();
    (dir, root)
}

/// The program in its terminal: the process, the bytes that go to it, and the screen that it
/// draws.
type Program = (
    Box<dyn portable_pty::Child + Send + Sync>,
    Box<dyn Write + Send>,
    Arc<Mutex<vt100::Parser>>,
);

/// The program with the mock agent in a terminal of 120 by 40.
fn start(dir: &Path, root: &Path) -> Program {
    let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_zendo"));
    command.cwd(root);
    let path = format!(
        "{}:{}",
        dir.join("bin").display(),
        env::var("PATH").unwrap_or_default()
    );
    let vars = [
        ("HOME", dir.join("home").display().to_string()),
        ("USER", "tester".into()),
        ("SHELL", "/bin/sh".into()),
        ("PATH", path),
    ];
    let more = [
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_CACHE_HOME", "cache"),
    ]
    .map(|(name, sub)| (name, dir.join(sub).display().to_string()));
    let agent = [
        (
            "ZENDO_AGENT",
            env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        ),
        ("ZENDO_MOCK_REPLY", REPLY.into()),
        ("ZENDO_NO_UPDATE_CHECK", "1".into()),
        ("TERM", "xterm-256color".into()),
    ];
    vars.into_iter()
        .chain(more)
        .chain(agent)
        .for_each(|(name, value)| command.env(name, value));
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 40,
            cols: COLS,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let child = pair.slave.spawn_command(command).unwrap();
    drop(pair.slave);
    let screen = Arc::new(Mutex::new(vt100::Parser::new(
        40.try_into().unwrap(),
        COLS.try_into().unwrap(),
        0,
    )));
    let (mut reader, seen) = (pair.master.try_clone_reader().unwrap(), screen.clone());
    thread::spawn(move || {
        let mut bytes = [0u8; 4096];
        while let Ok(n @ 1..) = reader.read(&mut bytes) {
            seen.lock().unwrap().process(&bytes[..n]);
        }
    });
    let keys = pair.master.take_writer().unwrap();
    // The terminal lives as long as the test: the child reads from it.
    mem::forget(pair.master);
    (child, keys, screen)
}

/// Wait at most 30 s until `done` holds; the timeout shows the screen.
fn until(what: &str, screen: &Mutex<vt100::Parser>, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(30);
    while !done() {
        assert!(
            Instant::now() < end,
            "timeout: {what}\n{}",
            screen.lock().unwrap().screen().contents()
        );
        thread::sleep(Duration::from_millis(50));
    }
}

/// The cell, from 1 as the terminal counts, of the char `at` of the last `text` on the screen.
fn cell(screen: &Mutex<vt100::Parser>, text: &str, at: usize) -> (usize, usize) {
    let rows: Vec<String> = screen.lock().unwrap().screen().rows(0, COLS).collect();
    let y = rows
        .iter()
        .rposition(|r| r.contains(text))
        .unwrap_or_else(|| panic!("{text} is on the screen: {rows:#?}"));
    (
        rows[y][..rows[y].rfind(text).unwrap()].chars().count() + at + 1,
        y + 1,
    )
}

/// The bytes of a press (`down`) or a release of the left button at `(x, y)` in SGR mouse reports
/// (mode 1006), with ctrl (`16`) or without.
fn button(keys: &mut dyn Write, (x, y): (usize, usize), ctrl: bool, down: bool) {
    let (button, end) = (if ctrl { 16 } else { 0 }, if down { 'M' } else { 'm' });
    keys.write_all(format!("\x1b[<{button};{x};{y}{end}").as_bytes())
        .unwrap();
    keys.flush().unwrap();
}

/// The chat on, the input, a question with the open document, and the answer of the mock agent.
fn ask_with_the_open_document(keys: &mut dyn Write, screen: &Mutex<vt100::Parser>) {
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    write(keys, b"c");
    until("the input of the chat has the keys", screen, || {
        shows("CHAT")
    });
    write(keys, b"\t");
    until("the transcript has the keys", screen, || {
        shows("TRANSCRIPT")
    });
    write(keys, b"i");
    until("the input has the keys", screen, || {
        shows("CHAT") && !shows("TRANSCRIPT")
    });
    // The open document goes with the question: `down` to the chat tools, `space` selects it, and
    // `k` goes back to the input (TOOLS-4, TOOLS-6, TOOLS-8).
    write(keys, b"\x1b[B");
    write(keys, b" ");
    until("the tool is selected", screen, || {
        shows("[x] open document")
    });
    write(keys, b"k");
    write(keys, b"hello there\r");
    until("the turn ends", screen, || shows("faq") && shows("Done."));
}

/// The bytes of keys. The program takes the keys in their order: a test waits only for what a
/// key shows.
fn write(keys: &mut dyn Write, bytes: &[u8]) {
    keys.write_all(bytes).unwrap();
    keys.flush().unwrap();
}

// LINK-1, LINK-2, LINK-4, LINK-9, PANES-45: the transcript shows the markdown links of the agent
// as their text. A ctrl-click there, as the terminal sends it, gives the web address to the
// program of the system and opens the file in a tab at the line of the link; a plain click opens
// nothing. A press that does not move, plain or with ctrl, is a click: while its button is down,
// the status line shows the keys of the transcript, and no mouse selection (PANES-45).
#[test]
fn a_ctrl_click_from_the_terminal_opens_the_links_of_the_transcript() {
    let (dir, root) = place("ctrl-click");
    let (mut child, mut keys, screen) = start(&dir, &root);
    let shows = |text: &str| screen.lock().unwrap().screen().contents().contains(text);
    until("the note of the start shows", &screen, || {
        shows("first line")
    });
    ask_with_the_open_document(&mut keys, &screen);
    let opened = || fs::read_to_string(dir.join("opened")).unwrap_or_default();
    // A link of one word: the length of the temp folder, in the answer above, moves the breaks of
    // the lines, and a break never splits a word.
    let (docs, faq) = (cell(&screen, "manual", 1), cell(&screen, "faq", 1));
    // Each press comes while the input has the keys (badge `CHAT`): the badge of the transcript
    // or of a mouse selection shows when the program took the press; only the first may show.
    let taken = |what: &str| {
        until(what, &screen, || {
            shows("TRANSCRIPT") || shows("MOUSE SELECTION")
        });
        assert!(
            !shows("MOUSE SELECTION"),
            "{what}: a click shows no selection\n{}",
            screen.lock().unwrap().screen().contents()
        );
    };
    button(&mut keys, docs, false, true);
    taken("a plain press on a link");
    button(&mut keys, docs, false, false);
    write(&mut keys, b"i");
    until("the input has the keys again", &screen, || {
        !shows("TRANSCRIPT")
    });
    button(&mut keys, faq, true, true);
    taken("a ctrl-press on a link");
    button(&mut keys, faq, true, false);
    // The ctrl-click opens another address than the plain click, later. The program does not
    // wait for the program of the system, so an open of the plain click could reach the log after
    // this check: the check of LINK-9 that holds is the one of the core with an opener of the test,
    // `tests/ui_panes/links.rs` `a_ctrl_press_on_a_link_of_the_transcript_starts_no_selection`;
    // this one shows the path through the terminal.
    until(
        "the web address goes to the program of the system",
        &screen,
        || opened().contains("https://example.com/faq"),
    );
    assert_eq!(
        opened(),
        "https://example.com/faq\n",
        "only the ctrl-click opens, not the plain click (LINK-9)"
    );
    write(&mut keys, b"i");
    until("the input has the keys again", &screen, || {
        !shows("TRANSCRIPT")
    });
    let file = cell(&screen, "b.rs", 1);
    button(&mut keys, file, true, true);
    taken("a ctrl-press on a link to a file");
    button(&mut keys, file, true, false);
    // The open is a move of the history: the back button stands on the number of line 40 (JUMP-1,
    // HIST-2).
    until("the file opens in a tab at line 40", &screen, || {
        shows("b.rs ×") && shows("↩  fn g40() {}") && shows("41 fn g41() {}")
    });
    assert_eq!(
        opened(),
        "https://example.com/faq\n",
        "a file opens in a tab, not in the program of the system"
    );
    let _ = child.kill();
    let _ = fs::remove_dir_all(&dir);
}

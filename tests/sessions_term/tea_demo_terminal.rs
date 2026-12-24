//! FAIL-8: the demo gives the terminal back after a panic. The demo runs in a pseudo-terminal,
//! with its state in a folder of this test, and a variable of the environment asks for a panic
//! at the moment the demo holds the terminal.

use std::io::Read;

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::fs::OpenOptions;
use std::{env, fs, thread};
use zendo_test_support::test_folder;

/// What the terminal gets when a program leaves the alternate screen and lets the mouse go.
const LEAVE_SCREEN: &str = "\x1b[?1049l";
const MOUSE_OFF: &str = "\x1b[?1000l";

#[test]
fn the_terminal_goes_back_after_a_panic() {
    let dir = env::temp_dir().join(format!(
        "zendo-tea-demo-terminal-{:016x}",
        fxhash(env!("CARGO_MANIFEST_DIR"))
    ));
    // A second run of this test, in another process, waits for this one before it cleans the folder.
    // The lock is in the one folder of the locks of the checkout (D27-8).
    let locks = test_folder::locks();
    fs::create_dir_all(&locks).unwrap();
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(locks.join("tea-demo-terminal.lock"))
        .unwrap();
    lock.lock().unwrap();
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 50,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_zendo"));
    command.arg("tea-demo");
    command.env("XDG_DATA_HOME", &dir);
    command.env("ZENDO_TEA_DEMO_PANIC", "1");
    let mut child = pair.slave.spawn_command(command).unwrap();
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().unwrap();
    let output = thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = reader.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let status = child.wait().unwrap();
    drop(pair.master);
    let output = output.join().unwrap();

    assert!(
        !status.success(),
        "the panic did not end the demo with a failure"
    );
    let entered = output
        .find("\x1b[?1049h")
        .expect("the demo took the alternate screen");
    // The first time the demo leaves the screen: the hook of the panic does it before it prints,
    // and the end of `run` does it once more.
    let left = entered
        + output[entered..]
            .find(LEAVE_SCREEN)
            .expect("the demo did not leave the alternate screen");
    assert!(
        output.contains(MOUSE_OFF),
        "the mouse stayed with the demo: {output:?}"
    );
    let message = output
        .rfind("a panic for the test of the terminal")
        .expect("the panic was not printed");
    assert!(
        message > left,
        "the failure was printed on the screen that the demo left"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// A number of the checkout, so that a second checkout has a folder of its own.
fn fxhash(text: &str) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    BuildHasherDefault::<DefaultHasher>::default().hash_one(text)
}

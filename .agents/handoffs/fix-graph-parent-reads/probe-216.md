# Probe of #216: the wrapped command in a shell without marks on macOS

## Result in short

The failure of #216 is deterministic. It has no timing element. The bytes that bash writes are the
same in every run, also when the input comes in two writes and when the machine is loaded. The
read sizes differ from run to run, but the byte stream does not. The rule of #373 (`wrapped` in
`src/session/echo.rs`) already removes the tail in every case the probe made, on Linux and on
macOS. The one failure in CI came from the length of the test folder path at one commit:

- At commit `0f104627` (run 49033008935, the only FAIL) the tests named the test folder by the link
  path `/var/folders/…`. The command was 144 columns, 152 with the prompt `sh-3.2$ `. bash 3.2
  ended the full first row with ` \r`. `plain()` then kept only the second row, and the rule before
  #373 did not drop it. The result held `-ui-out-…; echo first`, so it had a second `echo `.
- Commit `13b504a5` (the next run, 49034173404, and all runs after it) added `real_parent`, so the
  path became `/private/var/folders/…`, 8 columns longer. The line was then exactly 160 columns, two
  full rows. bash 3.2 then redraws the last character (`\x1b[Kt`), and the rule before #373 kept the
  line `t`. The result was `t\nfirst`. That result is wrong, but the old test only counted `echo `,
  so it passed. "Passed on the next run" means the path got longer, not that the timing changed.

## Commits and runs (branch `ci/macos-probe`, not deleted)

| Commit | Message | Run | Outcome |
|---|---|---|---|
| `025db46d` | test(probe): capture the wrapped command of #216 on macOS | 51210761559 | arm64 runner not acquired (also after a rerun): cancelled |
| `c6a7b5ad` | test(probe): keep the raw bytes of each run of #216 | 51213729843 | arm64 not acquired: cancelled |
| `cc954a4f` | ci(probe): run the probe of #216 on Intel macOS too | 51216476152 | `macos-15-intel` success; arm64 cancelled |
| `39a679a2` | test(probe): sweep the end column of the command of #216 | 51221874464 | `macos-15-intel` success; arm64 cancelled |

No `macos-latest` (arm64) job ran: GitHub reported "not acquired … capacity constraints" each
time. Every macOS number below comes from `macos-15-intel`, which has the same `/bin/sh` and
`/bin/bash`: GNU bash 3.2.57(1)-release. On macOS, `bash --posix` is also bash 3.2.57.

Artifacts: `/tmp/probe-216/mac/probe-216-macos-15-intel/{sh,bash-posix,sh-loaded}` (run
51216476152) and `/tmp/probe-216/mac/run4/probe-216-macos-15-intel/{sh-linked,sh-pads}` (run
51221874464). Each folder has `summary.txt` (one line per run with the read sizes), a `.out` file
per run (the raw `out` of the recorder from the enter of the command), and the `.txt` and `.raw`
files of the first passing run.

## The probe

`tests/probe_216.rs` (ignored) runs `two_results` of b4b251f9^ with the old wide command
`sh -c 'until [ -e <abs test folder>/go ]; do sleep 0.01; done'; echo first`, each run with new
terminals and one run after the other, then presses alt-o three times. A run fails when an alt-o text
lacks its result, when it has more than one `echo `, or when the recorder result has `echo ` or
`done'`. The debug hook lives only in this copy (`src/session/probe.rs`). It records each read with
its phase, each write, each resize and the size at the put. It sends a split command as a second
write only after the screen shows the echo of the first part, so no sleep acts as a signal. A
bracketed paste becomes two pastes, because readline echoes a paste only at its end.

The modes are: 0, the command in one write; 1, two writes split at the last column of the prompt
row; 2, the split one character later. `ZENDO_PROBE_LINKED=1` uses the link path of the temporary
folder. `ZENDO_PROBE_PADS=0-80` makes the folder name 0 to 80 characters longer, so the end of the
command falls on every column. `/tmp/probe-216/scripts/replay.py` and `replay_pads.py` run each
`.out` file again through the rule before #373 and the rule of #373.

## Counts

Each count gives the failures of the current code (2816fa9c), and in parentheses the failures of
the rule before #373 when the same raw bytes are run through it again.

| System | Shell | Runs | Mode 0 | Mode 1 | Mode 2 |
|---|---|---|---|---|---|
| Linux | `/bin/sh` (bash 5.2) | 100 per mode | 0 (0) | 0 (100) | 0 (100) |
| Linux | `bash --posix` | 100 per mode | 0 | 0 | 0 |
| Linux | `/bin/sh`, pads 0–80 | 81 per mode | 0 (1: line of exactly 160) | 0 (81) | – |
| macOS | `/bin/sh` (bash 3.2.57), `/private` path, 152 cols | 100 per mode | 0 (100) | 0 (100) | 0 (100) |
| macOS | `bash --posix` (3.2.57) | 50 per mode | 0 (50) | 0 (50) | 0 (50) |
| macOS | `/bin/sh` with `yes` on every CPU | 50 per mode | 0 (50) | 0 (50) | 0 (50) |
| macOS | `/bin/sh`, link path `/var`, 144 cols | 30 per mode | 0 (30) | 0 (30) | – |
| macOS | `/bin/sh`, pads 0–80 (line 160–240) | 81 per mode | 0 (81) | 0 (81) | – |

All 300 runs of macOS `/bin/sh` gave byte-identical `out` (one md5). The 150 loaded runs gave the
same md5, and so did all 60 link-path runs (one md5 of their own). On macOS the reads came in
pieces of 1 to 30 bytes, in a different pattern every run. On Linux each mode gave one md5.

## Raw bytes (macOS, bash 3.2.57, 80 columns)

These bytes made the CI failure: link path, 144 columns. The rule before #373 gives
`-ui-out-again-6200852462175836726/go ]; do sleep 0.01; done'; echo first\nfirst`. That is the CI
text of run 49033008935, apart from the random TMPDIR. #373 gives `first`.

```
sh -c 'until [ -e /var/folders/kl/lhh6k5f533nfshpqxfwsbm7r0000gn/T/zendo \r-ui-out-again-6200852462175836726/go ]; do sleep 0.01; done'; echo first\r\nfirst\r\nsh-3.2$ 
```

These bytes made the old false pass: real path, 152 columns, two full rows. The rule before #373
gives `t\nfirst`, and #373 gives `first`.

```
sh -c 'until [ -e /private/var/folders/kl/lhh6k5f533nfshpqxfwsbm7r0000gn \r/T/zendo-ui-out-again-6200852462175836726/go ]; do sleep 0.01; done'; echo first \r\x1b[A(\x1b[C × 79)\x1b[Kt\r\nfirst\r\nsh-3.2$ 
```

Linux bash 5.2 with bracketed paste, one write: readline paints the paste in reverse video, goes
up, and paints the line again. The rule before #373 already passes here, except when the line ends
at the margin:

```
\x1b[7msh -c '… do \x1b[27m\x1b[7ms\x1b[27m\x1b[7mleep 0.01; done'; echo first\x1b[27m\x1b[A\r\x1b[C×8sh -c '…'; echo first\r\n\x1b[?2004l\rfirst\r\n…
```

Linux, split at the margin (mode 1): the first paste fills the row and gets ` \r`. The repaint ends
with `\rsleep 0.01; done'; echo first`, so the rule before #373 keeps the tail. This is the macOS
shape of #216, reproduced on Linux.

## Cause

`plain()` treats a bare `\r` as the start of the line again. readline (bash 3.2, and bash 5.2 at
the margin) ends each full row with ` \r`, or redraws the last character after `\r`. The first plain
line of the echo is therefore only the last segment of the command. The rule before #373 dropped
that line only when it was blank or ended with the whole command. #373 also drops it when the first
raw row has a bare `\r` after text and the line is a suffix of the command. That catches every shape
above. The remaining edge of #373 (`printf done` after `x \r`) does not change.

## Proposed fix and tests

No change of `echo.rs` or `output.rs` is needed beyond #373. The proposals:

1. Add two unit tests with the macOS captures to `src/session/output_tests.rs` (in #373 or a
   follow-up). They are checked in the probe copy: both pass on 2816fa9c, and both fail when
   `wrapped` returns false (the rule before #373), with exactly the two texts above. The text built
   by each test is byte-equal to its capture.

```rust
/// The command of the macOS probe of #216 with the test folder at `dir`: 144 columns with the
/// link path `/var/folders/…`, 152 with the real path `/private/var/folders/…`.
fn probe_216_command(dir: &str) -> String {
    format!(
        "sh -c 'until [ -e {dir}/T/zendo-ui-out-again-6200852462175836726/go ]; do sleep 0.01; done'; echo first"
    )
}

// TERM-27, TERM-78: bash 3.2.57 (`/bin/sh` of macOS, no bracketed paste) wraps the echo of a
// command of 144 columns after the prompt `sh-3.2$ ` at 80 columns with a space and a bare
// carriage return; the rule before #373 kept the second row, with `echo first` (#216, the macOS
// run 49033008935). The bytes are a capture of the macOS probe of #216 (run 51221874464), the
// same in each of its runs.
#[test]
fn a_command_wrapped_by_bash_3_2_leaves_no_tail_in_the_result() {
    let command = probe_216_command("/var/folders/kl/lhh6k5f533nfshpqxfwsbm7r0000gn");
    let (row, rest) = command.split_at(72);
    let mut r = Recorder::default();
    r.feed(b"sh-3.2$ ");
    r.run(&command, &command);
    r.feed(format!("{row} \r{rest}\r\nfirst\r\nsh-3.2$ ").as_bytes());
    r.free();
    assert_eq!(r.result().unwrap().text, "first");
}

// TERM-27, TERM-78: a command that ends at the last column of its second row: bash 3.2.57 writes
// a space and a bare carriage return at each full row, goes up, right 79 columns, clears the row
// and writes the last character again; the rule before #373 kept the line `t`. The macOS probe of
// #216 read the echo in pieces of 1 to 30 bytes: the bytes come here one at a time.
#[test]
fn a_command_that_fills_its_rows_in_bash_3_2_leaves_no_tail() {
    let command = probe_216_command("/private/var/folders/kl/lhh6k5f533nfshpqxfwsbm7r0000gn");
    let (row, rest) = command.split_at(72);
    let echo = format!(
        "{row} \r{rest} \r\x1b[A{}\x1b[Kt\r\nfirst\r\nsh-3.2$ ",
        "\x1b[C".repeat(79)
    );
    let mut r = Recorder::default();
    r.feed(b"sh-3.2$ ");
    r.run(&command, &command);
    echo.as_bytes().iter().for_each(|b| r.feed(&[*b]));
    r.free();
    assert_eq!(r.result().unwrap().text, "first");
}
```

2. Correct the text of #216 and #373. They describe a timing element and say that no macOS capture
   exists. Both are now wrong: the cause is the length of the line (the path), and captures exist.
   #216 can close with #373 and these tests.
3. Optional: `alt_o_again_goes_through_the_terminals` checks only `matches("echo ").count() == 1`,
   so it cannot see a one-character tail (`t`). An exact check of the output (`"first"`) would have
   caught the false pass.

## Notes

- The probe commits were built with a temporary index and pushed fast-forward only. They have no
  version bump, because they are probe-only and never merge. They touch no work branch, and nothing
  was changed in `.worktrees/4`.
- The build folders `/tmp/probe-216/target` and `/data0/tmp-s4/probe-216-target` were removed to
  free disk space (`/` had 5 GB free). The probe copy stays in `/tmp/probe-216/tree`; its
  `output_tests.rs` holds the two proposed tests.

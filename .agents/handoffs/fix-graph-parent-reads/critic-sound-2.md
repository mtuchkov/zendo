# Critic review: #301 group `sound`, round 2 (the fixes of F1–F4)

Reviewer: a critic with a fresh context that did not write the fixes. Read-only review of the
staged change (`git diff --cached` on top of 5eb38e30); no cargo run.

## Verdict

**Accept.** F1–F4 are fixed. The format of `src/core/app/sound.rs` changes only the layout. No new
finding.

## The findings of round 1

| # | Outcome | Evidence |
|---|---------|----------|
| F1 | fixed | `src/core/music_tests.rs:161-163` now says that the sound group wraps the command in `sound::Cmd::Music` and the root in `Cmd::Sound`. `sound::Cmd::Music(music::Cmd)` exists (`src/core/sound.rs:97-99`). Lines fit in 100 columns. |
| F2 | fixed | `src/core/music.rs:1-6`: the module comment is wrapped at 100 columns again; the words are the same. |
| F3 | fixed | `src/core/app/step.rs:165-167`: "the music," is gone from the list above `Msg::Version`; the music arrives through `Msg::Sound` a few lines above. The comment is re-wrapped at 100 columns. |
| F4 | fixed (required part) | `src/core/sound.rs:21-22` now says "names no type of a child of the group (COMP-2)". The optional part (root tests that build `attention::SafeCmd::Ring`) is not done; round 1 marked it optional, and the count of `tea_components_without_alone_test` does not change. Acceptable. |
| F5 | no change needed | Unchanged, as in round 1. |

## The format of `src/core/app/sound.rs`

- With all whitespace and newlines removed, HEAD and the staged file differ only in tokens that
  rustfmt adds and that do not change the code: trailing commas (in the `use super::{…}` list, in
  the struct literals `Cmd::SetConfig { … }` and `Setting::Music { … }`, in the pattern
  `SoundOut::SaveMusic { … }`), and braces around two closure bodies (`how.then(|| { format!(…) })`
  and `p.find(|t| { if let … })`). Each is the same expression. No identifier, literal, comment or
  order changed.
- `git show :src/core/app/sound.rs | rustfmt --edition 2024 --check` gives no diff (exit 0), so the
  file has the format of rustfmt, and its removal from `tests/unformatted-files.txt` is right.
  The list stays sorted; `tests/lists-baseline.toml` holds no count for it.
- Limits: the file has 85 lines; `sound_msg` has 45 lines (14-58), `key_music` 11, `click_music`
  12. Each is far under 70.

## New findings

None.

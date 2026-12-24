---
status: "approved"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "attention-forks.md"
next: "project-structure.md"
level: "the sound when a turn ends: the sound button, its setting, and the system sound or the terminal bell"
note: "Split from attention.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; attention.md is approved, and these requirements were part of it. Approved by the user on 2026-12-15 (#323)."
---

# Sound of attention

When a turn ends, and what rings and blinks, are in [Attention](attention.md), with ATTN-1 for the
sound. This document states the sound button and how zendo plays the sound.

**The sound button.** `[sound]` is right of the name of the git branch in the top line. A click
turns the bell off (the button turns gray) or on, and saves `sound` in `~/.zendo/config.toml`. The
sound does not depend on the terminal: on a Mac, zendo plays a system sound itself, so the user
hears it also where the bell of the terminal is off. Over SSH and on other systems zendo rings the
terminal bell, and the terminal decides what the user hears.

## Architecturally significant requirements

| ID     | Pattern  | Requirement | Source |
| ------ | -------- | ----------- | ------ |
| ATTN-7 | Ubiquitous | The system shall show the sound button `[sound]` right of the name of the git branch in the top line: in the blue of the theme while the sound is on, in the gray of the theme while it is off. | User, 2026-11-12; User, 2026-11-14; User, 2026-11-18 |
| ATTN-8 | Event    | When the user clicks the sound button, the system shall turn the sound off or on and save the setting `sound` in `~/.zendo/config.toml`. | User, 2026-11-12 |

### Acceptance tests

The tests are in `tests/sessions_term/attention.rs`.

**`the_sound_button_turns_the_bell_off_and_saves_it`** (unit test of the frame; verifies ATTN-7, ATTN-8, ATTN-1)

- Given the branch `main` in the top line.
- When the user clicks `[sound]`, a turn ends, and the user clicks again.
- Then `[sound]` is right of `main`; after the first click it is gray, the config has
  `sound = false`, and the turn only blinks; after the second, `sound = true`.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| ATTN-9  | Optional   | Where `~/.zendo/config.toml` has `sound = false`, the system shall start with the sound off; without the setting, with the sound on. | User, 2026-11-12 |
| ATTN-12 | Optional   | Where zendo runs on macOS and not over SSH, the system shall play the sound of ATTN-1 itself, with a system sound; elsewhere, or if the player does not start, the system shall ring the terminal bell. While the [music](lofi.md) plays, its chime takes the place of this sound (LOFI-13). | User, 2026-11-14 |

Tests: `the_config_sets_the_sound` (ATTN-9), `sound_goes_into_the_config_and_back` (ATTN-8,
ATTN-9), and the tests of `crates/zendo-runtime/src/runtime/platform/terminal_sound_tests.rs` (ATTN-12).

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| The sound button has no key yet. Should a key of the keymap turn the sound off and on? | ATTN-8 | User |

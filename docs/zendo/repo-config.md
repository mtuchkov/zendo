---
status: "draft"
approved: "2026-12-11"
revision: "2"
date: "2026-12-11"
parent: "zendo.md"
prev: "profile-errors.md"
next: "repo-consent.md"
level: "the layers of the settings: the file of a repository for its team, and the overrides of the user over it"
note: "From the decisions of the user on 2026-12-11 in chat, for issue 163: a repository can set any setting for its team in `zendo.toml`, and the user can always opt out with an overrides file of the config or of a profile. Changes PROFILE-20 and PROFILE-23 (profile-files.md, profile-errors.md). Approved by the user on 2026-12-11 in chat. On 2026-12-11 the user approved the EARS form of REPO-4 (no change of meaning). On 2026-12-11 the user approved that REPO-3 names the case of a key under a keymap file of a later layer. Revision 2 (issue #97): REPO-1 adds `.zendo/overrides.toml` of the main checkout as the last layer, from the design that the user accepted on 2026-12-27 (relayed: \"I like 97\"); the text waits for the review of the user."
---

# Settings of a repository

A team can keep settings of zendo in its repository, for example the rules of the find panel
([Find: code and the rules of the modes](find-code.md)). The user keeps the last word: an
overrides file applies over the file of the repository. What the file of a repository may hold, and
when zendo uses it, is in [Consent to the settings of a repository](repo-consent.md).

## The layers

zendo reads the settings in this order. Each file applies over the ones before it as a
[profile file](profile-files.md) does: a table key by key, a list as a whole.

1. `~/.zendo/config.toml`, the config.
2. `~/.zendo/profiles/<name>.toml`, the profile file of the run.
3. `zendo.toml` at the root of the main checkout, the repository file, as for `.envrc` and the
   profile; a worktree uses the file of its main checkout. It is not in `.zendo/`, because git
   ignores that folder (STRUCT-18). The notes repo has no repository file.
4. `~/.zendo/config.overrides.toml`, the overrides of the user.
5. `~/.zendo/overrides/<name>.toml`, the overrides of the profile of the run. It applies only
   while its profile applies.
6. `.zendo/overrides.toml` of the main checkout, the overrides of the project
   ([Settings of the run](run-settings.md)).

Outside a repository, in a folder that is not trusted, or without consent, layer 3 is missing. An overrides file
that is not there is no error: zendo makes it with the first change that goes into it.

A list goes as a whole, so a list of the repository file replaces the list of the config, and an
override replaces the list of the repository:

```toml
# ~/.zendo/config.overrides.toml
[find.code]
exclude = { glob = [] }        # none of the globs of the team
```

## Opting out

- A value: the overrides file sets it.
- A key or a table: Design: `ignore_repo` in the config, a profile file or an overrides file.
  `ignore_repo = true` takes nothing from the repository file. A list, as `["env", "find.code"]`,
  takes none of the tables and keys that it names. The lists of the files of the user add up,
  unlike other lists, and `true` in any of them wins.
- A whole repository: the answer `never` to the question of consent (REPO-6).
- Some settings of one repository: a profile for its folder in `[profile_dirs]`, with an overrides
  file ([Agent profiles](agent-profiles.md)), or `.zendo/overrides.toml`.

## Changes in zendo and in setup

Design: a change of a setting in zendo goes into the last overrides file of the run that sets it;
else, when the repository file sets it, or for a key a later layer than the profile file names a
keymap file, into the overrides file of the run: the one of the profile
while a profile applies, else `~/.zendo/config.overrides.toml`; else as PROFILE-23 says. zendo
never writes the repository file. The write changes no other line of any file. A write that fails
leaves the file as it was (FAIL-2), and the change counts for this run only. Design: a change that
goes into `~/.zendo/config.overrides.toml` applies with every profile and in every repository.

`zendo setup` writes as PROFILE-17 says. When a later layer sets the same setting, setup names
the file that wins (REPO-12). `zendo doctor --fix` and the move of PROFILE-18 never write the
repository file or an overrides file (REPO-13).

## Architecturally significant requirements

| ID     | Pattern  | Requirement | Source |
| ------ | -------- | ----------- | ------ |
| REPO-1 | Ubiquitous | The system shall read the config, the profile file of the run, `zendo.toml` of the main checkout with the consent of REPO-5 and REPO-6, `~/.zendo/config.overrides.toml`, `~/.zendo/overrides/<name>.toml` of the profile of the run, and `.zendo/overrides.toml` of the main checkout with only the settings of zendo itself, in this order, each over the ones before, a table key by key and a list as a whole. | User, 2026-12-11; User, 2026-12-27 (relayed, issue #97) |
| REPO-2 | Optional | Where the config, a profile file or an overrides file sets `ignore_repo`, the system shall take nothing from the repository file for `true`, and none of the tables and keys that the lists of these files name together; `true` in any of them wins. | Design |
| REPO-3 | Event    | When the user changes a setting in zendo, the system shall write it into the last overrides file of the run that sets it, else into the overrides file of the run if the repository file sets it or, for a key, a later layer than the profile file names a keymap file, else as PROFILE-23 says, never into the repository file, and change no other line of any file. | Design |

### Acceptance tests

**`the_layers_apply_in_order`** (unit test; verifies REPO-1)

- Given a trusted repository with consent, the profile `work` that applies, `width` set to 80 in
  the config, 85 in `work.toml`, 90 in `zendo.toml`, 95 in `config.overrides.toml` and 99 in
  `overrides/work.toml`.
- When zendo starts in the repository, then in a worktree of it, and again after each of `overrides/work.toml`,
  `config.overrides.toml` and `zendo.toml` is removed, one after another.
- Then the width is 99 twice, then 95, then 90, then 85.

**`ignore_repo_drops_the_settings_of_the_team`** (unit test; verifies REPO-2)

- Given a trusted repository with consent, `zendo.toml` with `width = 90`, `[find] sort = "dir"`
  and `[env] A = "1"`, `ignore_repo = ["find"]` in the config, and `ignore_repo = ["env"]` in the
  profile file of the run.
- When zendo starts in the repository.
- Then the width is 90, the order is rank, and the agents get no `A`.

**`a_change_of_a_team_setting_goes_into_the_overrides`** (unit test; verifies REPO-3)

- Given a trusted repository with consent, `zendo.toml` with `sound = false` and a comment, and no
  profile.
- When the user turns the sound on in zendo.
- Then `~/.zendo/config.overrides.toml` has `sound = true`, and `zendo.toml` and the config keep
  every byte.

## Detailed requirements

| ID     | Pattern    | Requirement | Source |
| ------ | ---------- | ----------- | ------ |
| REPO-4 | Unwanted   | If the write of REPO-3 fails, then the system shall count the change for this run only. | FAIL-2 |
| REPO-12 | Event      | When `zendo setup` writes a setting that a later layer sets, the system shall name the file that wins. | Design |
| REPO-13 | Ubiquitous | The system shall write the repository file and the overrides files only as REPO-3 says, never from `zendo doctor --fix` or the move of PROFILE-18. | Design |

Tests that verify detailed requirements: `a_failed_write_of_an_override_counts_for_the_run`
(REPO-4), `setup_names_the_file_that_wins` (REPO-12), `doctor_fix_writes_no_layer` (REPO-13).

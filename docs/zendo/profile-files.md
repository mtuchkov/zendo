---
status: "implemented"
approved: "2026-12-11"
revision: "3"
date: "2026-12-11"
parent: "zendo.md"
prev: "agent-profiles.md"
next: "profile-errors.md"
level: "the file of a profile: what it can set over config.toml, the notes repo of a run, how setup writes it, and the move of older profiles"
note: "From the requests of the user on 2026-11-30 in chat: each profile can use its own notes repo; a profile is a file that overrides any section of the config; a setting falls back on an error only when it changes the state of zendo itself, and any other fallback needs a requirement that gives its reason. Approved by the user on 2026-11-30 in chat. Revision 2, from the answers of the user on 2026-11-30 after the review of the code: the table that results is checked (PROFILE-11), `notes = false` (PROFILE-22), the file that a change in zendo writes (PROFILE-23), the move keeps every line (PROFILE-18), unknown settings are named (PROFILE-13). The user approved revision 2 on 2026-12-01 in chat. Revision 3 (2026-12-11, approved by the user on 2026-12-11; the code implements it): PROFILE-12 gives the agents the variables of the layers of REPO-7; PROFILE-23 yields to REPO-3. PROFILE-13 names `repo_consents`."
---

# The file of a profile

A [profile](agent-profiles.md) is a file, `~/.zendo/profiles/<name>.toml`, in the format of
`~/.zendo/config.toml`. While the profile applies, by `--profile` or by `[profile_dirs]`, a setting
of the file takes the place of that setting of the config: a table key by key, a list as a whole.
zendo checks the setting that results, so a table of the profile can set only the keys that
differ, as `machine` of `[notes]`.

```toml
# ~/.zendo/profiles/work.toml
width = 100                    # the text column; a setting before the first table

[env]                          # the variables of the agents
CLAUDE_CONFIG_DIR = "~/.claude-work"

[notes]                        # the notes repo of the profile
path = "~/work-notes"
machine = "mbp"
```

The variables of the agents are `[env]` of the profile file, with the layers of REPO-7.
`trusted_dirs`, `profile_dirs` and `repo_consents` belong to the user, not to a profile: zendo does not use them from a profile file. Nor does it use
a setting that it does not know, as a misspelt `agnet`; it names each of them.

## An error in a setting

A setting of a profile file with an error is strict or falls back, as
[Errors of the settings of a profile](profile-errors.md) says.

## The notes repo

A run uses the folder of `--notes DIR`, else the `notes` of the run, else `docs/notes`.
`notes = false` in a profile file means that the profile has no notes repo, also when the config
has one. The sync and
`zendo notes` use the notes repo of the run; `zendo doctor` names it with its file.

## Setup and the old profiles

`zendo setup` with `--profile <name>` writes the settings that it changes, as `--notes-repo`, into
the profile file only, and keeps the config as it is; without `--profile` it writes the config.
With `--profile`, `--notes-repo off` writes `notes = false`.

A change in zendo itself, as the sound or the music button, the tips or a new key, goes into the
profile file of the run when that file sets the setting, else into the config; a setting of the
repository file or of an overrides file goes as REPO-3 says. A change then counts at the next
start, and the other profiles keep their settings, unless it goes into
`~/.zendo/config.overrides.toml`, which applies with every profile.

An older config holds the variables of a profile in `[profiles.<name>]`. At its start zendo moves
them into `[env]` of the profile file, removes the table, and says so; if it cannot write the file,
it reads the table as before. Every other line of the config stays, also a comment above the table.
A table with a line or a variable that zendo cannot move as it is, as a table in a variable, stays
in the config, and zendo names it.

## Requirements

These requirements change PROFILE-1, PROFILE-3, PROFILE-5 and PROFILE-9 of
[Agent profiles](agent-profiles.md): a profile is a file, and its variables are its `[env]`.

| ID         | Pattern    | Requirement | Source |
| ---------- | ---------- | ----------- | ------ |
| PROFILE-11 | State      | While a profile applies, the system shall read each setting of `~/.zendo/profiles/<name>.toml` in place of the same setting of `~/.zendo/config.toml`, a table key by key, and shall check the setting that results. | User, 2026-11-30 |
| PROFILE-12 | Ubiquitous | The system shall give the agents the table `[env]` of the profile file, with the layers of REPO-7, as their variables. | User, 2026-11-30; User, 2026-12-11 |
| PROFILE-13 | Unwanted   | If a profile file holds `trusted_dirs`, `profile_dirs`, `repo_consents` or a setting that zendo does not know, then the system shall not use it and shall name it with the problems of the config. | TRUST-9 |
| PROFILE-17 | Event      | When the user runs `zendo setup` with `--profile <name>`, the system shall write the settings that it changes into the profile file only, and `notes = false` for `--notes-repo off`. | User, 2026-11-20 |
| PROFILE-18 | Event      | When zendo starts with a table `[profiles.<name>]` in the config, the system shall move its variables into `[env]` of the profile file, remove the table, keep every other line of the config, and say so; if it cannot write the file, or cannot move each line of the table as it is, it shall leave the table in the config and read it as before. | FAIL-1 |
| PROFILE-22 | State      | While a profile file with `notes = false` applies, the system shall use no notes repo. | User, 2026-11-30 |
| PROFILE-23 | Event      | When the user changes a setting in zendo, the system shall write it into the profile file of the run if that file sets the setting, else into the config, unless REPO-3 names an overrides file. | User, 2026-11-30; Design |

The width keys follow PANES-22 and PANES-72 of [Panes and layouts](panes/panes.md).

Property tests check PROFILE-11 on generated configs and profile files.

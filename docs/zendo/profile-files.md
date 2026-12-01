---
status: "draft"
revision: "1"
date: "2026-11-30"
parent: "zendo.md"
prev: "agent-profiles.md"
next: "trust.md"
level: "the file of a profile: what it can set over config.toml, which settings fall back when they have an error, and how setup writes it"
note: "From the requests of the user on 2026-11-30 in chat: each profile can use its own notes repo; a profile is a file that overrides any section of the config; a setting falls back on an error only when it changes the state of zendo itself, and any other fallback needs a requirement that gives its reason. Not reviewed by the user."
---

# The file of a profile

A [profile](agent-profiles.md) is a file, `~/.zendo/profiles/<name>.toml`, in the format of
`~/.zendo/config.toml`. While the profile applies, by `--profile` or by `[profile_dirs]`, a setting
of the file takes the place of that setting of the config: a table key by key, a list as a whole.

```toml
# ~/.zendo/profiles/work.toml
[env]                          # the variables of the agents
CLAUDE_CONFIG_DIR = "~/.claude-work"

[notes]                        # the notes repo of the profile
path = "~/work-notes"
machine = "mbp"

width = 100
```

The variables of the agents are `[env]` of the profile file. `trusted_dirs` and `profile_dirs`
belong to the user, not to a profile: zendo does not use them from a profile file.

## An error in a setting

**Settings of zendo itself** change only the state of zendo: its screen, its sounds, its keys and
its own files in its data folder. They are `width`, `sound`, `music`, `keys`, `keymap`,
`highlight`, `tips`, `stats` and `usage`. With an error in the profile file, zendo uses the setting
of the config, else the default, and names the error with the problems of the config.

**Every other setting is strict**: `notes`, `env`, `agent`, `system_ca`, `name_models`, and each new
setting. A wrong value of it can send data to another place (a folder, a repository, a server,
an account, a model), or change the program that runs or the certificates that zendo trusts. A strict setting with an error is used from no other place, and the feature that needs it does
not run: without `notes` no note opens, saves or syncs, and the float of a new note shows the error;
without `env` or `agent` no agent starts; without `system_ca` no certificate is added; without
`name_models` no model names a session or a note.

**The message.** At its start zendo shows each such error in red: the setting, its file and line,
and the feature that is off. `zendo doctor` checks the config and every profile file, and explains
each error: the setting, the file and line, the feature that is off, and the fix.

A strict setting falls back only where a requirement of its own allows it and gives the reason.

Only a setting that is not there passes the choice on to the config, then to the default.

## The notes repo

A run uses the folder of `--notes DIR`, else the `notes` of the run, else `docs/notes`. The sync and
`zendo notes` use the notes repo of the run; `zendo doctor` names it with its file.

## Setup and the old profiles

`zendo setup` with `--profile <name>` writes the settings that it changes, as `--notes-repo`, into
the profile file only, and keeps the config as it is; without `--profile` it writes the config.

An older config holds the variables of a profile in `[profiles.<name>]`. At its start zendo moves
them into `[env]` of the profile file, removes the table, and says so; if it cannot write the file,
it reads the table as before.

## Requirements

These requirements change PROFILE-1, PROFILE-3, PROFILE-5 and PROFILE-9 of
[Agent profiles](agent-profiles.md): a profile is a file, and its variables are its `[env]`.

| ID         | Pattern    | Requirement | Source |
| ---------- | ---------- | ----------- | ------ |
| PROFILE-11 | State      | While a profile applies, the system shall read each setting of `~/.zendo/profiles/<name>.toml` in place of the same setting of `~/.zendo/config.toml`, a table key by key. | User, 2026-11-30 |
| PROFILE-12 | Ubiquitous | The system shall give the agents the table `[env]` of the profile file as their variables. | User, 2026-11-30 |
| PROFILE-13 | Unwanted   | If a profile file holds `trusted_dirs` or `profile_dirs`, then the system shall not use them and shall name them with the problems of the config. | TRUST-9 |
| PROFILE-14 | Unwanted   | If a setting that is no setting of zendo itself has an error, then the system shall not take it from another place, shall not run the feature that needs it, and shall show the error, unless a requirement of that setting allows a fallback and gives the reason. | User, 2026-11-30 |
| PROFILE-15 | Unwanted   | If a setting of zendo itself, which changes only the screen, the sounds, the keys or the own files of zendo, has an error in a profile file, then the system shall use the setting of the config, else the default, and shall name the error. | User, 2026-11-30 |
| PROFILE-16 | State      | While the `notes` of a run has an error, the system shall show the error in the float of a new note in place of the note, and shall save no note. | User, 2026-11-30 |
| PROFILE-19 | Event      | When zendo starts with a strict setting that has an error, the system shall show the error in red, with the setting, its file and line, and the feature that is off. | User, 2026-11-30 |
| PROFILE-20 | Event      | When the user runs `zendo doctor`, the system shall check the config and every profile file, and shall explain each error of a strict setting: the setting, its file and line, the feature that is off, and the fix. | User, 2026-11-30 |
| PROFILE-17 | Event      | When the user runs `zendo setup` with `--profile <name>`, the system shall write the settings that it changes into the profile file only. | User, 2026-11-20 |
| PROFILE-18 | Event      | When zendo starts with a table `[profiles.<name>]` in the config, the system shall move its variables into `[env]` of the profile file, remove the table, and say so; if it cannot write the file, it shall read the table as before. | FAIL-1 |

Property tests check PROFILE-11, PROFILE-14 and PROFILE-15 on generated pairs of a config and a
profile file.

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
`~/.zendo/config.toml`. While the profile applies, by `--profile` or by `[profile_dirs]`, its file
lies over the config: a setting of the profile file takes the place of the same setting of the
config, a table takes the place of the table key by key, and a list takes the place of the list.

```toml
# ~/.zendo/profiles/work.toml
[env]                          # the variables of the agents
CLAUDE_CONFIG_DIR = "~/.claude-work"

[notes]                        # the notes repo of the profile
path = "~/work-notes"
machine = "mbp"

width = 100
```

The variables of the agents are the table `[env]` of the profile file; `config.toml` holds none.
`trusted_dirs` and `profile_dirs` are settings of the user, not of a profile: in a profile file
zendo does not use them, and names them as a problem.

## An error in a setting

A setting can have an error in the profile file or in the config. What zendo does then depends on
what a wrong value reaches.

**Settings of zendo itself** change only the state of zendo: its screen, its sounds, its keys and
its own files in its data folder. They are `width`, `sound`, `music`, `keys`, `keymap`,
`highlight`, `tips`, `stats` and `usage`. With an error in the profile file, zendo uses the setting
of the config, else the default, and names the error with the problems of the config.

**Every other setting is strict**: `notes`, `env`, `agent`, `system_ca`, `name_models`, and each new
setting. A wrong value of such a setting can send or write data to another place (a folder, a
repository, a server, an account, a model), or change which program runs or which certificates
zendo trusts. A strict setting with an error is used from no other place: the feature that needs it
does not run in that run, and zendo shows the error. Without `notes`, zendo opens, writes and syncs
no note, the float of a new note shows the error in place of the note, and `zendo notes` stops with
the error. Without `env` or `agent`, zendo starts no agent. Without `system_ca`, zendo adds no
certificates. Without `name_models`, zendo names no session and no note with a model.

A strict setting falls back only where a requirement of its own allows it and gives the reason.

Only a setting that is not there passes the choice on to the config and then to the default, as
`[notes]` that a profile does not set.

## The notes repo

A run uses the folder of `--notes DIR`; else the `notes` of the run, from the profile file or the
config; else `docs/notes` of the repository. The sync, `zendo notes move` and `zendo notes
consolidate` use the notes repo of the run, and `zendo doctor` names it with its file.

## Setup and the old profiles

`zendo setup` with `--profile <name>` writes the settings that it changes, as `--notes-repo`, into
the profile file only, and keeps the config as it is; without `--profile` it writes the config.

A config of an older zendo holds the variables of a profile in a table `[profiles.<name>]`. At its
start zendo moves them into `[env]` of the profile file, removes the table, and says so. If zendo
cannot write the profile file, then it reads the table as before and moves it at the next start.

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
| PROFILE-17 | Event      | When the user runs `zendo setup` with `--profile <name>`, the system shall write the settings that it changes into the profile file only. | User, 2026-11-20 |
| PROFILE-18 | Event      | When zendo starts with a table `[profiles.<name>]` in the config, the system shall move its variables into `[env]` of the profile file, remove the table, and say so; if it cannot write the file, it shall read the table as before. | FAIL-1 |

Property tests check PROFILE-11, PROFILE-14 and PROFILE-15 on generated pairs of a config and a
profile file, each setting there, missing, or with an error.

---
status: "approved"
approved: "2026-11-30"
revision: "1"
date: "2026-11-30"
parent: "zendo.md"
prev: "agent-profiles.md"
next: "profile-errors.md"
level: "the file of a profile: what it can set over config.toml, the notes repo of a run, how setup writes it, and the move of older profiles"
note: "From the requests of the user on 2026-11-30 in chat: each profile can use its own notes repo; a profile is a file that overrides any section of the config; a setting falls back on an error only when it changes the state of zendo itself, and any other fallback needs a requirement that gives its reason. Approved by the user on 2026-11-30 in chat."
---

# The file of a profile

A [profile](agent-profiles.md) is a file, `~/.zendo/profiles/<name>.toml`, in the format of
`~/.zendo/config.toml`. While the profile applies, by `--profile` or by `[profile_dirs]`, a setting
of the file takes the place of that setting of the config: a table key by key, a list as a whole.

```toml
# ~/.zendo/profiles/work.toml
width = 100                    # the text column; a setting before the first table

[env]                          # the variables of the agents
CLAUDE_CONFIG_DIR = "~/.claude-work"

[notes]                        # the notes repo of the profile
path = "~/work-notes"
machine = "mbp"
```

The variables of the agents are `[env]` of the profile file. `trusted_dirs` and `profile_dirs`
belong to the user, not to a profile: zendo does not use them from a profile file.

## An error in a setting

A setting of a profile file with an error is strict or falls back, as
[Errors of the settings of a profile](profile-errors.md) says.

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
| PROFILE-17 | Event      | When the user runs `zendo setup` with `--profile <name>`, the system shall write the settings that it changes into the profile file only. | User, 2026-11-20 |
| PROFILE-18 | Event      | When zendo starts with a table `[profiles.<name>]` in the config, the system shall move its variables into `[env]` of the profile file, remove the table, and say so; if it cannot write the file, it shall read the table as before. | FAIL-1 |

Property tests check PROFILE-11 on generated configs and profile files.

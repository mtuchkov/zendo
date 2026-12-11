---
status: "implemented"
approved: "2026-12-11"
revision: "3"
date: "2026-12-11"
parent: "zendo.md"
prev: "profile-files.md"
next: "repo-config.md"
level: "an error in a setting of the config or of a profile file: which settings fall back, which are strict, what zendo and zendo doctor show"
note: "From the requests of the user on 2026-11-30 in chat: a setting falls back on an error only when it changes the state of zendo itself, and any other fallback needs a requirement that gives its reason; a strict error shows in red and in zendo doctor; doctor may start an agent without the variables of a broken profile after a question. Approved by the user on 2026-11-30 in chat. Revision 2, after the review of the code on 2026-11-30: a line with an error in a strict setting is an error of the setting; `hint_models` is strict; `[env]` in the config is a notice (PROFILE-24). The user approved revision 2 on 2026-12-01 in chat. Revision 3 (2026-12-11, approved by the user on 2026-12-11; the code implements it): PROFILE-20 checks every layer (REPO-1). PROFILE-21 leaves out the variables of each layer with the error. The user approved on 2026-12-11 in chat that `find`, the rules of the find panel, is a setting of zendo itself. On 2026-12-11 `auto_recap` joined the strict settings (WORK-18, WORK-19)."
---

# Errors of the settings of a profile

A setting can have an error in a [profile file](profile-files.md) or in the config. What zendo does
then depends on what a wrong value reaches.

**Settings of zendo itself** change only the state of zendo: its screen, its sounds, its keys and
its own files in its data folder. They are `width`, `sound`, `music`, `keys`, `keymap`,
`highlight`, `find`, `tips`, `stats` and `usage`. With an error in the profile file, zendo uses the setting
of the config, else the default, and names the error with the problems of the config.

**Every other setting is strict**: `notes`, `env`, `agent`, `system_ca`, `name_models`,
`hint_models`, `auto_recap`, and each new setting. A wrong value of it can send data to another place (a folder, a repository, a server,
an account, a model), or change the program that runs or the certificates that zendo trusts. A strict setting with an error is used from no other place, and the feature that needs it does
not run: without `notes` no note opens, saves or syncs, and the float of a new note shows the error;
without `env` or `agent` no agent starts, also none that names a session or a note; without
`system_ca` no certificate is added; without `name_models` nothing names a session, a note or an
image; without `hint_models` no key hint comes; without `auto_recap` no recap comes while the user is idle (WORK-18).

A line with an error in a strict setting, as a value without its closing quote or a header without
its `]`, is an error of the whole setting: zendo does not use the other lines of it. A record of
`trusted_dirs` keeps its own rule: a record with an error trusts nothing (TRUST-9). A table `[env]`
in the config is no error of a setting: the config holds no variables of the agents, so zendo
names the table and uses it nowhere.

**The message.** At its start zendo shows each such error in red: the setting, its file and line,
and the feature that is off. `zendo doctor` checks the config, the profile file of the run, by
`--profile` or by `[profile_dirs]`, and the other layers (REPO-1), and explains each error with its fix.

A strict setting falls back only where a requirement of its own allows it and gives the reason.
One does: the checks of `zendo doctor` need an agent, so with an error in `env` doctor asks in the
terminal whether to start the agent without the variables of the layers with the error, and says
that it did.

Only a setting that is not there passes the choice on to the config, then to the default.

## Requirements

| ID         | Pattern    | Requirement | Source |
| ---------- | ---------- | ----------- | ------ |
| PROFILE-14 | Unwanted   | If a setting that is no setting of zendo itself has an error, also in one line of it, then the system shall not take it from another place, shall not run the feature that needs it, and shall show the error, unless a requirement of that setting allows a fallback and gives the reason. | User, 2026-11-30 |
| PROFILE-15 | Unwanted   | If a setting of zendo itself, which changes only the screen, the sounds, the keys or the own files of zendo, has an error in a profile file, then the system shall use the setting of the config, else the default, and shall name the error. | User, 2026-11-30 |
| PROFILE-16 | State      | While the `notes` of a run has an error, the system shall show the error in the float of a new note in place of the note, and shall save no note. | User, 2026-11-30 |
| PROFILE-19 | Event      | When zendo starts with a strict setting that has an error, the system shall show the error in red, with the setting, its file and line, and the feature that is off. | User, 2026-11-30 |
| PROFILE-20 | Event      | When the user runs `zendo doctor`, the system shall check the config, the profile file of the run and the other layers (REPO-1), and shall explain each error of a strict setting: the setting, its file and line, the feature that is off, and the fix. | User, 2026-11-30 |
| PROFILE-21 | Event      | When `zendo doctor` would start an agent while the `env` of the run has an error, the system shall ask in the terminal whether to start it without the variables of the layers with the error, start it so only after the answer `y`, and say so in its output; without a terminal or with another answer, it shall start no agent. | User, 2026-11-30 |
| PROFILE-24 | Unwanted   | If the config holds a table `[env]`, then the system shall name it with the problems of the config, use it nowhere, and run every feature as without it. | PROFILE-5 |

Property tests check PROFILE-14 and PROFILE-15 on generated configs and profile files, each
setting there, missing, or with an error.

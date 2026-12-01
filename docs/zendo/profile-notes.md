---
status: "draft"
revision: "1"
date: "2026-11-30"
parent: "zendo.md"
prev: "agent-profiles.md"
next: "trust.md"
level: "the notes repo of a profile: its table, which notes repo a run uses, and how setup writes it"
note: "From the request of the user on 2026-11-30 in chat: different profiles use different notes repos, as part of the profiles. Not reviewed by the user."
---

# The notes repo of a profile

A [profile](agent-profiles.md) can keep its notes in a [notes repo](notes-repo.md) of its own, for
example the notes of a work account in a repository of the work organisation and the other notes in
a private one.

## The table

A profile holds its notes repo in a table `notes`, with the settings of `[notes]`:

```toml
[notes]                     # the notes repo without a profile, or of a profile without one
path = "~/notes"
machine = "mbp"

[profiles.work]
CLAUDE_CONFIG_DIR = "~/.claude-work"

[profiles.work.notes]       # the notes repo of the profile work
path = "~/work-notes"
machine = "mbp"
```

The table `notes` of a profile is no variable of the agents: PROFILE-9 does not apply to it, and
the agents do not get it.

## Which notes repo a run uses

A run uses one notes repo, in this order: the folder of `--notes DIR`; the table `notes` of the
profile of the run, by `--profile` or by `[profile_dirs]`; the table `[notes]`; else the notes stay
in the repository, in `docs/notes`. The sync, `zendo notes move` and `zendo notes consolidate`
use the notes repo of the run, and `zendo doctor` names it, with the profile when the profile gives
it. A profile whose table `notes` has an error is a problem of the config file; the run then uses
`[notes]`.

## Setup

`zendo setup --notes-repo <folder or git URL>` writes the table `[notes]`, and with
`--profile <name>` the table `[profiles.<name>.notes]` only. `--notes-repo off` removes the same
table: a profile without its table uses `[notes]` again.

## Requirements

| ID         | Pattern  | Requirement | Source |
| ---------- | -------- | ----------- | ------ |
| PROFILE-11 | State    | While the profile of a run has a table `notes`, the system shall use that notes repo for the notes, the sync and `zendo notes`, in place of `[notes]`. | User, 2026-11-30 |
| PROFILE-12 | State    | While the profile of a run has no table `notes`, or no profile applies, the system shall use `[notes]`. | User, 2026-11-30 |
| PROFILE-13 | Event    | When the user runs `zendo setup --notes-repo` with `--profile <name>`, the system shall write or remove the table `[profiles.<name>.notes]` only, and shall keep `[notes]`. | User, 2026-11-30 |
| PROFILE-14 | Ubiquitous | The table `notes` of a profile shall be no variable of the agents. | PROFILE-5 |
| PROFILE-15 | Unwanted | If the table `notes` of a profile has an error, then the system shall name it with the problems of the config file and shall use `[notes]`. | CMD-17 |

### Acceptance tests

**`each_profile_has_its_notes_repo`** (unit test; verifies PROFILE-11, PROFILE-12, PROFILE-14)

- Given a config with `[notes]`, a profile `work` with a table `notes`, and a profile `home`
  without one.
- When zendo chooses the notes repo of a run with `work`, with `home` and with no profile.
- Then the run with `work` uses the notes repo of `work`, the other runs use `[notes]`, and the
  agents of `work` get no variable `notes`.

**`setup_writes_the_notes_repo_of_the_profile`** (binary test; verifies PROFILE-13)

- Given a config with `[notes]`.
- When the user runs `zendo setup --notes-repo <folder> --profile work`, and then with `off`.
- Then `[profiles.work.notes]` comes and goes, and `[notes]` stays as it was.

---
status: "implemented"
approved: "2026-12-11"
revision: "1"
date: "2026-12-11"
parent: "zendo.md"
prev: "repo-config.md"
next: "run-settings.md"
level: "the consent of the user to the file of a repository, what that file and the overrides files may hold, and their errors"
note: "From the decisions of the user on 2026-12-11 in chat, for issue 163. Changes PROFILE-5, PROFILE-12, PROFILE-13, PROFILE-20, PROFILE-21 and ENV-2 for the new files. PROFILE-24 stays: the config holds no variables of the agents; the overrides files of the user may. Approved by the user on 2026-12-11 in chat. On 2026-12-11 the user approved that REPO-5 states that a record changes no other line of the config."
---

# Consent to the settings of a repository

The layers of the settings are in [Settings of a repository](repo-config.md).

## Why a consent

The repository file can set `[env]` and `agent`, so a cloned repository could run code through the
agents. The trust of a folder ([Trusted folders](trust.md)) covers every repository in it, also one
cloned later, so it is not enough. Design: as `direnv allow` does, zendo asks about each repository
file, and asks again when its content changes.

## The question

When `zendo`, `zendo notes`, `zendo doctor` or `zendo setup` starts in a trusted folder whose
`zendo.toml` has no consent for its content, zendo asks in the terminal, before it uses the file, as
the question of the trust does (TRUST-2):

```text
zendo.toml of /home/u/src/app sets env, agent, find. Use these settings? [y/n/never]
```

- `y`: zendo uses the file, and keeps a record in `repo_consents` of the config: the folder, the
  hash of the content, the user and the time. It replaces the record of the user for the folder.
- `n`, or any other answer: this run goes without the file, and the next start asks again.
- `never`: zendo keeps a record `never` for the folder, and does not ask about it again, until
  the user removes the record from `repo_consents`.

A record counts for its user and follows the rules of the records of `trusted_dirs`
([Trust records](trust-records.md)); a record with an error gives no consent. A change of the file,
as a `git pull`, changes the hash: the next start asks again. Without a terminal, zendo
goes on without the file and names it. `zendo doctor` without `--fix` writes no
record (CMD-14), and if zendo cannot write the record, the answer counts for this run only.

## What the files may hold

- The repository file holds each setting that a profile file holds, `[env]` too, but not
  `trusted_dirs`, `profile_dirs`, `repo_consents`, `ignore_repo` and `notes`. Design: `notes`
  stays a setting of the user, so a team cannot send the notes of the user to another folder.
- An overrides file holds each setting that a profile file holds, but not `trusted_dirs`,
  `profile_dirs` and `repo_consents`.
- zendo names each setting that a file may not hold, and does not use it.

`[env]` of the repository file and of the overrides files applies key by key over `[env]` of the
profile file: the agents get the variables of each layer, a later layer over an earlier one.

## Errors

A setting with an error in the repository file or in an overrides file is strict or falls back as
in a profile file ([Errors of the settings of a profile](profile-errors.md)), with the files before
it in place of the config. `ignore_repo` drops a setting of
the repository file with an error. An error in `ignore_repo` takes nothing from the repository
file. `zendo doctor` checks each layer of the run (PROFILE-20).

zendo reads the layers at its start, and the rules of `[find]` again at each open of the find panel
(FIND-57): a repository file whose content has no consent is not used then.

## Architecturally significant requirements

| ID     | Pattern  | Requirement | Source |
| ------ | -------- | ----------- | ------ |
| REPO-5 | Event    | When `zendo`, `zendo notes`, `zendo doctor` or `zendo setup` starts in a trusted folder whose `zendo.toml` has no record of the user for its content and no record `never` of the user, the system shall ask in the terminal whether to use it, and for `y` use it and keep the folder and the hash of its content, for `never` keep a record `never` for the folder, and for any other answer go on without it; a record changes no other line of the config. | User, 2026-12-11; Design |
| REPO-6 | State    | While the location is not trusted (TRUST-1), the folder has a record `never` of the user, or the hash of `zendo.toml` has neither a record of the user nor an answer `y` of this run, the system shall not use the file. | Design |
| REPO-7 | Ubiquitous | The system shall give the agents `[env]` of the profile file, of the repository file and of the overrides files, a later layer over an earlier one, key by key. | User, 2026-12-11 |

### Acceptance tests

**`a_new_repository_file_asks_and_a_change_asks_again`** (unit test; verifies REPO-5, REPO-6)

- Given a trusted folder with `zendo.toml` that sets `width = 90`.
- When zendo starts with the answer `y`, starts again, the file gets `width = 95`, and zendo starts
  with the answer `never`, and again.
- Then the first start asks and the width is 90; the second asks nothing; the third asks and the
  width is that of the config; the fourth asks nothing and the width is that of the config.

**`env_comes_from_every_layer`** (unit test; verifies REPO-7)

- Given a trusted repository with consent, `[env]` with `A = "p"` and `B = "p"` in the profile
  file, `B = "r"` and `C = "r"` in `zendo.toml`, and `C = "o"` in `config.overrides.toml`.
- When zendo starts an agent.
- Then the agent gets `A=p`, `B=r` and `C=o`.

## Detailed requirements

| ID      | Pattern    | Requirement | Source |
| ------- | ---------- | ----------- | ------ |
| REPO-8  | Unwanted   | If the repository file holds `trusted_dirs`, `profile_dirs`, `repo_consents`, `ignore_repo` or `notes`, or an overrides file holds `trusted_dirs`, `profile_dirs` or `repo_consents`, or either holds a setting that zendo does not know, then the system shall not use it and shall name it with the problems of the config. | PROFILE-13 |
| REPO-9  | Unwanted   | If a setting of the repository file or of an overrides file has an error, then the system shall treat it as PROFILE-14 and PROFILE-15 treat a profile file, with the files before it in place of the config. | PROFILE-14, PROFILE-15 |
| REPO-10 | Unwanted   | If `ignore_repo` has an error, then the system shall take nothing from the repository file. | Design |
| REPO-11 | Unwanted   | If zendo has no terminal for the question of REPO-5, then the system shall go on without the repository file and name it. | TRUST-6 |
| REPO-14 | Unwanted   | If zendo cannot write the record of REPO-5, or `zendo doctor` runs without `--fix`, then the system shall count the answer for this run only. | TRUST-8, CMD-14 |

Tests that verify detailed requirements: `a_repository_file_cannot_trust_a_folder` (REPO-8),
`an_error_in_the_repository_file_falls_back_to_the_layers_before` (REPO-9),
`a_bad_ignore_repo_takes_nothing` (REPO-10), `no_terminal_goes_without_the_repository_file`
(REPO-11), `an_answer_without_a_record_counts_for_the_run` (REPO-14).

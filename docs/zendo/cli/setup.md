---
status: "draft"
approved: "2026-11-19"
revision: "3"
date: "2026-12-27"
parent: "cli.md"
next: "init.md"
level: "what the installer and zendo setup do on the machine"
note: "Draft, split from commands.md on 2026-11-14. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document. The flags: `--claude` of doctor is `--agent`, and `--agent CMD` is `--agent-cmd CMD`, on the request of the user on 2026-11-18 (approved by the user on 2026-11-18). CMD-21 (2026-11-19, from the fix of an empty XDG_DATA_HOME) is a proposal, approved by the user on 2026-11-19. Revision 2 adds CMD-36 to CMD-39, the release download of the installer, from the plan of issue #190 (2026-12-12); the user reviews them in the diff of its pull request. Revision 3, a draft for issue #83: CMD-5 installs for Claude a pinned build of the adapter of zendo (ADR 0055); it waits for the review of the user."
---

# Setup

`zendo setup` prepares the machine. The installer runs it, and the user can run it again at any
time: a second run changes nothing. See [Commands](cli.md) for the other commands.

**What it writes.** The pinned adapter of the agent in the data folder of zendo, when it is not
there; for Claude, a pinned build of the adapter of zendo from the releases of its repository
([ADR 0055](../../architecture/decisions/0055-zendo-ships-its-own-fork-of-the-claude-acp-adapter.md)).
The config of the user, `~/.zendo/config.toml`: the agent and the notes repo
(`--agent-cmd`, `--notes-repo`, see [Claude](../claude.md) and [Notes repo](../notes-repo.md)). The
zendo section in the instructions of the user (SESSIONS-22, see [zendo session](../zendo-session.md)). It
writes nothing in the repository.

**Then it checks.** After the writes, setup runs the checks of [Doctor](doctor.md). Outside a
repository it does not report the repository checks as failures.

**Then the fonts.** When the list of recommended fonts changed since the last time, setup names
`zendo setup fonts` at its end (FONT-18, see [Font tip](../fonts-tip.md)).

**Then the keys.** At its end, setup offers the [keymap wizard](keymap-wizard.md) to a person in a
terminal. When the installer or an agent runs setup, it asks nothing and ends with an instruction
for the agent to ask the user to run `zendo doctor --keys` (WIZARD-15, WIZARD-16).

**Certificates.** Company proxies often replace the TLS certificate. When the adapter install fails
with a certificate error, setup tries again with the certificate store of the system, and keeps that
setting when it works.

**The installer.** `install.sh` is POSIX `sh` and runs piped, so it never waits for input (CMD-3).
It installs the programs of the latest GitHub release for the machine, `zendo` and
`zendo-mock-agent`, puts them on the `PATH`, and runs `zendo setup`. It checks the archive against
its line in `SHA256SUMS` and runs `zendo --version` before it replaces each old program by one
rename (CMD-36); under Rosetta, the machine counts as arm64 (CMD-39). A wrong sum stops it (CMD-37).
When there is no release program for the machine, or it does not start, it builds zendo from
source, as it does from a clone of zendo or with `ZENDO_REPO` (CMD-38). Only the build needs git
and Rust.

## Detailed requirements

| ID     | Pattern    | Requirement                                                                                                                                                           | Source           |
| ------ | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
| CMD-5  | Event      | When `zendo setup` runs, the system shall install the pinned adapter of the agent, for Claude a pinned build of the adapter of zendo, in the data folder of zendo, if it is not there. | User, 2026-11-11; Design |
| CMD-6  | Unwanted   | If the adapter install fails with a certificate error, then the system shall try again with the certificate store of the system, and keep that setting when it works. | User, 2026-11-11 |
| CMD-12 | Unwanted   | If `zendo setup` runs outside a repository, then the system shall not report the repository checks as failures.                                                       | Design           |
| CMD-13 | Ubiquitous | The installer shall put zendo on the `PATH` and tell the user how to get the new `PATH` in the open shell.                                                            | Design           |
| CMD-21 | Unwanted   | If `XDG_CONFIG_HOME`, `XDG_DATA_HOME` or `XDG_CACHE_HOME` is empty or is not an absolute path, then the system shall use the default folder in the home folder of the user in its place. | Design; XDG Base Directory Specification |
| CMD-36 | Event      | When the installer has downloaded the archive of the machine from the latest release, the installer shall install the programs of the archive only after the sum of the archive matches its line in `SHA256SUMS` and `zendo --version` of the archive runs. | User, 2026-12-12 (plan of #190) |
| CMD-37 | Unwanted   | If `SHA256SUMS` of the release cannot be downloaded, has no line for the archive, or gives another sum, or the programs cannot be written into the bin folder, then the installer shall stop with an error and keep the installed zendo as it was. | User, 2026-12-12 (plan of #190) |
| CMD-38 | Unwanted   | If the installer finds no release, the machine is not Linux or macOS on x86_64 or arm64, the machine has no `curl`, `tar`, `sha256sum` or `shasum`, the release has no archive for the machine, the archive cannot be stored or unpacked, or `zendo --version` of the archive does not run, then the installer shall build zendo from source. | User, 2026-12-12 (plan of #190) |
| CMD-39 | Optional   | Where the installer runs under Rosetta on a Mac with Apple silicon, the installer shall take the arm64 archive as the archive of the machine. | User, 2026-12-12 (plan of #190) |

Tests that verify detailed requirements: `detects_the_npm_tls_error_from_the_field` (CMD-6),
`system_ca_is_appended_once` (CMD-6), `an_empty_or_relative_xdg_folder_counts_as_not_set` (CMD-21), `installer_runs_without_a_terminal`
(CMD-36, CMD-37, CMD-38), `a_sum_file_without_the_line_of_the_archive_stops` (CMD-37),
`rosetta_counts_as_arm64` (CMD-39), `a_program_that_does_not_start_builds_from_source` (CMD-38),
`a_latest_page_without_a_safe_tag_builds_from_source` (CMD-38).

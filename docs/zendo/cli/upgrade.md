---
status: "draft"
revision: "3"
date: "2026-12-12"
parent: "cli.md"
prev: "keymap-wizard.md"
next: "config-errors.md"
level: "what zendo upgrade builds and repairs, the version, and the update suggestion"
note: "Draft from the requests of the user on 2026-11-14, split from commands.md. Not reviewed by the user. The requirement IDs are proposals until the user reviews this document. The user approved CMD-29 on 2026-12-09. On 2026-12-09 the user changed CMD-29: the mark is made when install-dev.sh builds. On 2026-12-10 the user decided that the upgrade asks the questions of doctor that changed: in the terminal, or in popups after the upgrade of the top bar (CMD-30, CMD-31, new identifiers, approved by the user on 2026-12-10). Revision 3 adds CMD-35, from the plan of issue #190 (2026-12-12): `zendo upgrade` of a release build shows the line of install.sh, and its upgrade key names install.sh and `zendo upgrade`."
---

# Upgrade

`zendo upgrade` brings zendo and its state to the newest version. It builds the newest zendo, and
then runs `zendo doctor --fix` with the new program (see [Doctor](doctor.md)). So the new program
repairs the state of the machine, and the state of the repository when the user runs the upgrade in
one. See [Commands](cli.md) for the other commands.

**One repository at most.** The state of the machine is there one time, and the upgrade repairs
it. Each repository has its own state. In the other repositories of the user, the state stays as
it is until `zendo doctor --fix` runs there. The open point in [Commands](cli.md) is about this.

**No agent call.** `zendo doctor --fix` does not call the agent, so an upgrade does not need a
Claude login. In a terminal it asks its questions, but only those whose state changed since the
user answered them (CMD-32). The upgrade of the top bar runs it with no input; the new zendo then
asks the questions that it skipped in popups. The installer runs piped and asks nothing.

**Builds from a clone.** When the user runs the installer or `zendo upgrade` from a clone of zendo,
zendo builds that clone and not the main branch of GitHub.

**Version and update suggestion.** `zendo --version` shows the version and the commit. While zendo
starts, it looks for a newer version in the background (CMD-4). When there is one, the top bar
shows the message "new version available" and the button `[upgrade]`. A click on the button
upgrades zendo and starts it again. The message names no commit and no key.

**Release builds.** The release workflow builds zendo from a tag `vX.Y.Z` of `main` (ADR 0041). A
release build suggests no update from the commits of `main` (CMD-34, in [Commands](cli.md)). Its
`zendo upgrade` builds nothing: it shows the line of `install.sh`, which installs the newest
release. Its upgrade key names `install.sh` and `zendo upgrade` (CMD-35).

## Detailed requirements

| ID     | Pattern  | Requirement                                                                                                                              | Source                             |
| ------ | -------- | ---------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------- |
| CMD-8  | Event    | When the user runs `zendo upgrade`, the system shall build the newest zendo and then run `zendo doctor --fix` with the new program.     | User, 2026-11-11; User, 2026-11-14 |
| CMD-9  | Optional | Where the installer or `zendo upgrade` runs from a clone of zendo, the system shall build that clone.                                    | User, 2026-11-11                   |
| CMD-10 | Event    | When the user runs `zendo --version`, the system shall show the version and the commit of the build.                                     | User, 2026-11-11                   |
| CMD-11 | Event    | When a newer version exists, the system shall show a message and an upgrade button in the top bar. When the user clicks the button, the system shall upgrade zendo and start it again. | User, 2026-11-11; User, 2026-11-17 |
| CMD-22 | Ubiquitous | The system shall start git and cargo of `zendo upgrade` in the data folder of zendo, not in the folder where the user runs the upgrade. | TRUST-1 |
| CMD-30 | Event    | When the user runs `zendo upgrade` in a terminal, the system shall run `zendo doctor --fix` with that terminal, so that it asks its questions there. | User, 2026-12-10 |
| CMD-31 | Event    | When zendo starts again after the upgrade of its top bar (CMD-11), the system shall ask in popups the questions of `zendo doctor --fix` that the upgrade skipped: the trust of the hooks of zendo for Codex, and the font recipe, which runs `zendo setup fonts` in the `F5` terminal. | User, 2026-12-10 |
| CMD-29 | Optional | Where zendo is a development build made by install-dev.sh, the system shall not upgrade, and `zendo upgrade` and the upgrade button shall say to run install-dev.sh. | User, 2026-12-09 |
| CMD-35 | Optional | Where zendo is a release build, the system shall not build zendo: `zendo upgrade` shall show the line of `install.sh`, and the upgrade key shall name `install.sh` and `zendo upgrade`. | User, 2026-12-12 (plan of #190) |

Tests that verify detailed requirements: `an_upgrade_ends_with_doctor_fix` (CMD-8),
`this_checkout_is_the_zendo_repo` (CMD-9),
`short_and_long_commits_match` (CMD-10),
`a_newer_version_shows_a_message_and_a_button` and `the_upgrade_button_upgrades` (CMD-11),
`the_upgrade_starts_its_programs_outside_the_folder_of_the_user` (CMD-22),
`a_dev_build_does_not_upgrade`, `the_upgrade_button_of_a_dev_build_says_to_run_install_dev`,
`the_upgrade_of_a_dev_build_says_to_run_install_dev` and
`install_dev_marks_the_build_as_a_dev_build` (CMD-29),
`the_upgrade_of_a_release_build_gives_the_line_of_install_sh`,
`the_upgrade_of_a_release_build_runs_no_cargo` and
`the_upgrade_key_of_a_release_build_names_install_sh` (CMD-35).

Revision 1 changed CMD-8: before, the upgrade ran `zendo setup` with the new program. Revision 2
changed CMD-11: before, the hint named the commit and the key `U`; now the top bar has a button.
CMD-22 came with the trusted folders: git and cargo take settings from the folder where they
start, and that folder can be a repository that the user does not trust.

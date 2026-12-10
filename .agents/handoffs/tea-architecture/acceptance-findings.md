---
status: "draft"
date: "2026-12-09"
branch: "tea-architecture"
level: "the findings of the manual acceptance test of the branch by the user, before the merge into main"
---

# Acceptance test findings

The user tests the whole branch by hand with a build of `install-dev.sh` (`zendo-dev`). Findings
are recorded here and not fixed until the user says so.

| ID   | Date       | Where | Finding | Requirement | State |
| ---- | ---------- | ----- | ------- | ----------- | ----- |
| AT-1 | 2026-12-09 | the transcript, ctrl-click | A path to a file outside the repository opens nothing: `/etc/hosts` and `~/.config/zendo/config.toml` (as a markdown link to `/home/<user>/.config/zendo/config.toml`). A path of the repository (`docs/zendo/board-leases.md`, a markdown link, `docs/zendo/cli/upgrade.md:38`) opens in a tab, and a web address opens in the browser. | LINK-2, LINK-3, LINK-5 (absolute paths and paths from `~/` are links) | open; not investigated: the lookup is `files::find_link` in `src/runtime/perform.rs:128`, the open is `link_found` in `src/core/app/link_open.rs:69` |

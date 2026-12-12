---
status: "implemented"
approved: "2026-12-11"
revision: "2"
date: "2026-12-10"
parent: "files.md"
level: "how the file tree follows the changes on the disk, and the question of the limit of the watches"
note: "Draft from the decisions of the user of 2026-12-10: watches without recursion, no check in `zendo doctor`, and a question with the command in the F5 terminal when the limit of the watches stops the watch. The mechanism is in ADR 0036. Approved by the user on 2026-12-10 with the defaults of FILES-108 to FILES-110 and the new text of FILES-79. Implemented in zendo 0.150.0. The IDs were FILES-91 to FILES-100 in the approved text; files-worktree-base.md took those numbers first on main, so these requirements are FILES-101 to FILES-110 with the same text (2026-12-11). Revision 2 (request of the user on 2026-12-11 in chat): after lost events, the folders whose watches went get them again (FILES-117), from the review of the fix of a folder that came back. The user approved the text of FILES-117 on 2026-12-11 in chat."
---

# File tree: the watch of the disk

Parent: [File tree](files.md).

The file tree follows the changes on the disk: a file or a folder that another program adds,
removes or renames shows in the tree at once. The operating system tells zendo of each change, so
the tree walks again only the folder that changed. The folders that git ignores and the hidden
folders get no watch.

On Linux, each folder of the tree needs one watch, and the number of watches of a user has a limit
for the whole computer. When a large repository reaches it, the tree walks the repository every 5
seconds, as before the watch, and zendo asks once:

```
The file tree watches 10,474 folders, and the limit of the watches of the computer is 8,192.
Raise it to 32,768?
[until restart]  [permanent]  [not now]
```

An answer other than "not now" opens the F5 terminal with the command typed, not run:

- **until restart**: `sudo sysctl -w fs.inotify.max_user_watches=32768`;
- **permanent**: `echo fs.inotify.max_user_watches=32768 | sudo tee
  /etc/sysctl.d/90-zendo-inotify.conf && sudo sysctl -p /etc/sysctl.d/90-zendo-inotify.conf`.

The user reads the command, presses `enter` and types the password in that terminal. When the
limit is high enough, the tree starts its watches again, without a restart of zendo. Design: zendo
itself runs no `sudo`; the command is the user's.

Another failure of the watch, such as a file system that tells no changes, follows the
[failure default](../failures.md): the tree walks every 5 seconds and tells the reason once.

## Architecturally significant requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| FILES-101 | Ubiquitous | The system shall show in the file tree a file or a folder that another program adds, removes or renames, within 2 seconds of the change. | User, 2026-12-10 |
| FILES-102 | Ubiquitous | The system shall watch no folder that git ignores and no hidden folder, and shall need at most one watch of the operating system for each folder of the tree. | User, 2026-12-10 |
| FILES-103 | State | While the watch works, the system shall walk again only the folders that changed, and the whole tree at most once a minute and after a lost event. | User, 2026-12-10; Design |
| FILES-104 | Unwanted | If the limit of the watches of the user stops a watch, then the system shall walk the whole tree every 5 seconds and ask the question of the limit once. | User, 2026-12-10 |

### Acceptance tests

**`a_change_from_outside_shows_in_the_tree`** (unit test; verifies FILES-101, FILES-103)

- Given the text view of a repository with `a.md` and `src/main.rs`, and its watch on.
- When a test adds `src/new.rs` and removes `a.md`.
- Then within 2 seconds the tree shows `src/new.rs` and no `a.md`, after a walk of `src` and of the
  root alone.

**`ignored_and_hidden_folders_get_no_watch`** (unit test; verifies FILES-102)

- Given a repository with `build/` in `.gitignore`, a folder `.cache`, and the folders `src` and
  `docs`.
- When the watch starts.
- Then the root, `src` and `docs` have a watch, and `build` and `.cache` have none.

**`the_limit_walks_and_asks_once`** (unit test; verifies FILES-104)

- Given a watch that the limit of the watches stops.
- When a test adds a file, and the limit stops the watch a second time.
- Then the tree shows the file after the next walk of 5 seconds, and the question shows once.

## Detailed requirements

| ID | Pattern | Requirement | Source |
| -- | ------- | ----------- | ------ |
| FILES-105 | Ubiquitous | The system shall name in the question of the limit the number of folders of the tree, the limit, and the new limit, and shall offer the answers until restart, permanent and not now. | User, 2026-12-10 |
| FILES-106 | Event | When the user answers until restart, the system shall open the F5 terminal with the command that sets the new limit until the restart of the computer, typed and not run. | User, 2026-12-10 |
| FILES-107 | Event | When the user answers permanent, the system shall open the F5 terminal with the command that writes the new limit to `/etc/sysctl.d/90-zendo-inotify.conf` and loads it, typed and not run. | User, 2026-12-10 |
| FILES-108 | Event | When the user answers not now, the system shall not ask the question of the limit again until zendo starts again. | Design |
| FILES-109 | Event | When the limit of the watches grows to the number of folders of the tree or above, the system shall start the watch again, without a restart of zendo. | Design |
| FILES-110 | Ubiquitous | The system shall propose as the new limit the least power of two that is at least the limit plus twice the number of folders of the tree. | Design |
| FILES-117 | Event | When a watch loses events, as when the queue of the events of the system runs over, the system shall walk the whole tree and add again the watch of each folder whose watch the system dropped, so that the next change of such a folder shows within the time of FILES-101. | User, 2026-12-11 |

Tests that verify detailed requirements: `the_question_names_the_limit_and_the_folders`
(FILES-105, FILES-110), `an_answer_types_the_command_in_f5` (FILES-106, FILES-107),
`not_now_asks_no_more` (FILES-108), `a_higher_limit_starts_the_watch_again` (FILES-109),
`a_lost_event_watches_again_the_folders_whose_watch_went` and
`the_full_walk_after_a_lost_event_watches_the_dropped_folders` (FILES-117).

---
status: "approved"
approved: "2026-12-10"
date: "2026-12-10"
note: "From the decisions of the user of 2026-12-10: watches without recursion, no check in `zendo doctor`, and a question with the command in the F5 terminal when the limit of the watches stops the watch. Approved by the user on 2026-12-10 with the defaults of the open questions. Amended on 2026-12-11 (approved by the user in chat): a folder in a folder that is walked again counts as new when its device, inode or birth time changed, from a bug that a property test found."
sources:
  - "../../zendo/files/files-watch.md (FILES-101 to FILES-110)"
  - "../../zendo/files/files-views.md (FILES-79)"
  - "../../zendo/failures.md (FAIL-1)"
  - "ADR 0009 (git and agent sessions without UI stalls)"
---

# 0036 The file tree follows the disk through folder watches

## Context

The file tree walks the whole repository every 5 seconds on a thread of its own (FILES-79,
ADR 0009). In a repository with submodules of 75,000 text files and 10,500 folders that git does
not ignore, one walk takes 2 to 4 seconds of CPU. The walk thus keeps half of a core busy also when
nothing changes, and a change from outside shows after 5 to 8 seconds.

The document folders already have a watch of their own (`folder_watch`, WRITE-16, WRITE-25): an
event wakes the look at once, and the look keeps its interval for the changes that a watch does not
see.

On Linux, inotify has no recursion: each folder needs a watch of its own. The watches of a user
are limited by `fs.inotify.max_user_watches`, a limit for the whole system that only root can
change. On macOS, FSEvents watches a folder and everything under it with one stream and has no such
limit.

## Options

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| The walk every 5 seconds (now) | Simple; works on every file system. | Half of a core in a large repository; changes show late. |
| A watch of the root with recursion | One call. | On Linux it watches every folder, also the ones that git ignores: 87,000 in the repository above, and every build makes events. |
| A watch without recursion for each folder that the walk found | Watches only what the tree shows: 10,500 above. A change walks one folder. | New folders need a watch of their own; a lost event needs a full walk. |
| A watcher program such as watchman | Mature. | A utility that the user must install, which zendo shall not need. |

For the limit of the watches:

| Option | Benefit | Cost or constraint |
| ------ | ------- | ------------------ |
| zendo runs `sudo` itself | One step for the user. | A new program for zendo; `sudo` cannot ask for the password while the TUI holds the terminal. |
| A check in `zendo doctor` before the start | Finds the problem early. | The number of folders changes; the user decided against it (User, 2026-12-10). |
| A question when the limit stops a watch, then the command typed in the F5 terminal | The user sees the command, runs it and types the password in a terminal of zendo; zendo starts no new program. | The user acts once more. |

## Decision

1. After each full walk, the tree source shall watch each folder that the walk found, without
   recursion, on Linux. On macOS it shall watch the root with one FSEvents stream and drop the
   events of the folders that the walk skips.
2. An event shall walk again only its folder, with the rules of `.gitignore` of the folders above
   it. A new folder gets a watch and a walk; a folder that went loses its files and its watches.
   A folder in a folder that is walked again counts as new when it is another folder on the disk
   (device, inode and birth time), as one that went and came back under the same name in one burst
   (`git checkout`, `mv c c_old && mkdir c`): it is walked whole, what the tree knew under it goes,
   and its folders get their watches again. A folder that stayed, as after `touch` or `chmod`, is
   walked as before.
3. A lost event (`IN_Q_OVERFLOW`) or an error of a watch shall start a full walk. A full walk shall
   come at least once a minute.
4. If the limit of the watches stops a watch, then the source shall drop its watches and walk
   every 5 seconds as now. The core shall ask the question of the limit once (FILES-104, FILES-105).
   The answer types `sudo sysctl -w …` (until the restart of the computer) or the write of
   `/etc/sysctl.d/90-zendo-inotify.conf` (permanent) into the F5 terminal, and does not run it.
5. The source shall read `/proc/sys/fs/inotify/max_user_watches` at each full walk, and shall start
   the watches again when the limit is enough for the folders.

Another failure of the watch, such as no inotify instance left or a file system without events,
shall walk every 5 seconds and tell the reason once (FAIL-1), without the question.

## Consequences

- A large repository costs a walk at the start and once a minute, not every 5 seconds.
- A change from outside shows within 2 seconds (FILES-101).
- The tree source keeps the set of watched folders; the core keeps the answer of the question for
  the run of zendo.
- `tests/external_programs.rs` gets no new program: the user runs `sudo` in the F5 terminal.

### Answers of the user

1. **FILES-79.** Its text names "the walks that follow the disk" (User, 2026-12-10).
2. **Not now.** The question does not come again until zendo starts again (FILES-108).

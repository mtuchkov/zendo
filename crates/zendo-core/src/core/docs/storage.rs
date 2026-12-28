//! The storage group of the documents (docs/zendo/internals/pillars.md, the groups of the
//! documents): the writes that the runtime has not confirmed (WRITE-13), the loads that waited for
//! them (WRITE-31), the moves that wait for their answers (S76-26), the undo history of the
//! documents (UNDO-4) and the backups that wait for the choice of the user (WRITE-23). Its parent,
//! the docs group, gives it what the library and the editors know as facts in its messages, and
//! does what it asks of them, which it tells as out-messages (COMP-3, COMP-7).
use crate::core::shared::backup::QuestionView;
use crate::core::shared::{At, TreeEntry};
use std::path::PathBuf;

pub(in crate::core::docs) mod conflicts;
pub(in crate::core::docs) mod logs;
pub(in crate::core::docs) mod writes;

mod backups;
mod facts;
mod follows;
mod loads;
mod move_names;
mod moves;
mod msg;
mod saves;
use msg::Load;
pub(in crate::core::docs) use msg::{Loaded, Msg, Out};

/// The models of the storage group.
#[derive(Default)]
pub struct Storage {
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    writes: writes::Writes,
    /// For each write that the runtime has not answered, whether the load that waited when the
    /// model asked for it still waits, as the library tells its loads (WRITE-31, S75-4, S75-9).
    load_before: loads::Loads,
    /// The moves that the core asked for and the runtime has not answered: the library has the
    /// text under the new name, the editors and the writes under the old one (S76-26, S76-27).
    moving: moves::Moves,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    logs: logs::Logs,
    /// The backups `name~~` that wait for the choice of the user (WRITE-23).
    conflicts: conflicts::Conflicts,
}

impl Storage {
    /// The message goes to its child, or is a step of the group; what they tell goes to the docs
    /// group (COMP-3). `at`: the time of the message of the root, whose local time the undo
    /// history keeps (MSG-3).
    pub(in crate::core::docs) fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        match msg {
            Msg::Writes(msg) => self.writes_msg(msg),
            Msg::News(news) => saves::news(self, news),
            Msg::LoadWaits(waiting) => {
                self.load_before.load_changed(waiting.is_some());
                Vec::new()
            }
            // The paths whose write waits go up when they changed (WRITE-13).
            Msg::Settle => self.writes_msg(writes::Msg::Settle),
            Msg::Logs(msg) => self.logs_msg(msg, at),
            Msg::Conflicts(msg) => backups::conflicts_msg(self, msg),
            Msg::Saw { there, gone } => {
                drop(self.writes_update(writes::Msg::Saw { there, gone }));
                Vec::new()
            }
            Msg::Save { path, body, new } => {
                let names = self.save_names(&path, new);
                vec![Out::Base {
                    path,
                    body,
                    new,
                    names,
                }]
            }
            Msg::SaveOn {
                path,
                body,
                new,
                known,
            } => self.save(path, body, new, known),
            Msg::Loaded(docs) => backups::loaded(self, docs),
            Msg::Load(load) => vec![self.load(load)],
            Msg::Keep {
                path,
                own,
                chosen,
                disk,
            } => backups::keep(self, path, own, chosen, disk),
            Msg::Chosen {
                path,
                chosen,
                zendo,
                typed,
            } => self.chosen(path, chosen, zendo, typed),
            Msg::Retry => saves::retry(self),
            Msg::Quit => saves::quit(self),
            Msg::Moved { old, new, follow } => follows::moved(self, old, new, follow),
            Msg::Followed { old, target } => follows::followed(self, old, target),
            Msg::Rebased { old, target } => {
                self.moving.rebase(&old, &target);
                self.renamed(old, target);
                Vec::new()
            }
            Msg::Renamed { old, new } => {
                self.renamed(old, new);
                Vec::new()
            }
            Msg::MoveRefused(words) => {
                self.moving.2.push(words);
                Vec::new()
            }
            Msg::TreeMove { old, target, asked } => {
                self.moving.tree_move(old, target, asked);
                Vec::new()
            }
        }
    }

    /// What the question of a backup that waits for the choice of the user shows (WRITE-18 to
    /// WRITE-20).
    /// The newest action of the undo list of the file tree of the workspace `ws` (FILES-136).
    pub(in crate::core::docs) fn newest_tree(&self, ws: usize) -> Option<&TreeEntry> {
        self.logs.newest_tree(ws)
    }

    pub(in crate::core::docs) fn view(&self) -> QuestionView {
        self.conflicts.view()
    }

    /// The load `load`, which the writes build, so that it also reads the files of the failed
    /// writes (S76-22).
    fn load(&self, (ticket, replaces, dir, extra, open): Load) -> Out {
        let load = self.writes.load(ticket, dir, extra, open);
        Out::Load { load, replaces }
    }

    /// A message of the undo history; what it tells goes on: the text of the history file when the
    /// history changed, which stays the last out of an update that changes it, so that the root
    /// writes the newest text last, and the history that the editor asked for (UNDO-4).
    fn logs_msg(&mut self, msg: logs::Msg, at: At) -> Vec<Out> {
        let outs = self.logs.update(msg, at.local);
        let said = |out| match out {
            logs::Out::Changed(file) => Out::Logs(file),
            logs::Out::Resume(kept) => Out::Resume(kept),
        };
        outs.into_iter().map(said).collect()
    }

    /// A message of the writes: the loads follow it, and the writes of a path that the writes
    /// tell as settled have their loads no more (WRITE-31, S75-12).
    fn writes_update(&mut self, msg: writes::Msg) -> Vec<writes::Out> {
        self.load_before.follow(&msg);
        let outs = self.writes.update(msg);
        let settled = outs.iter().filter_map(|out| match out {
            writes::Out::Settled(path) => Some(path),
            _ => None,
        });
        settled.for_each(|path| self.load_before.forget(path));
        outs
    }

    /// A message of the writes: the end of the requests of a path settles it (S76-21); the rest
    /// tells the docs group what the writes tell the root.
    fn writes_msg(&mut self, msg: writes::Msg) -> Vec<Out> {
        match msg {
            writes::Msg::News(writes::News::Ended { path, done }) => saves::ended(self, path, done),
            msg => self
                .writes_update(msg)
                .into_iter()
                .filter_map(msg::writes_said)
                .collect(),
        }
    }

    /// The file `path` holds the version that the user chose, `chosen`: the writes take the choice
    /// with `zendo` and `typed`, and the write on the chosen file goes as each write (S74-3,
    /// S76-25).
    fn chosen(
        &mut self,
        path: PathBuf,
        chosen: Option<String>,
        zendo: Option<String>,
        typed: Option<(String, String)>,
    ) -> Vec<Out> {
        let msg = writes::Msg::Chosen {
            path: path.clone(),
            chosen,
            zendo,
            typed,
        };
        let mut said = Vec::new();
        for out in self.writes_update(msg) {
            said.extend(match out {
                writes::Out::Again { body, base } => {
                    Some(self.write(path.clone(), body, (base, false, false)))
                }
                out => msg::chosen_said(out),
            });
        }
        said
    }

    /// The file `old` is `new` now: its writes follow it. They tell nothing for a move.
    fn renamed(&mut self, old: PathBuf, new: PathBuf) {
        let said = self.writes_msg(writes::Msg::Renamed { old, new });
        debug_assert!(said.is_empty(), "a move tells nothing: {said:?}");
    }
}

#[cfg(test)]
#[path = "storage_tests.rs"]
mod tests;

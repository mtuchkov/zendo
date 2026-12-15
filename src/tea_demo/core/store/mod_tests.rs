//! The store alone (COMP-4): the version, the base, and the conflict with a different writer.
//! Here a state is a number, and each other text is not valid: the store does not care.

use super::{Cmd, Msg, Out, Resolution, State, Store, Sub};
use crate::tea_demo::core::file::{FileText, Hash, Stored};

type Outs = Vec<Out<u32>>;

fn parse(text: &str) -> Result<u32, String> {
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn tell(store: &mut Store, msg: Msg) -> (Vec<Cmd>, Outs) {
    store.update(msg, parse)
}

fn file(text: &str, hash: u8) -> FileText {
    FileText {
        text: text.to_owned(),
        hash: Hash([hash; 32]),
    }
}

fn found(file: Option<FileText>, backup: Option<&str>) -> Result<Stored, String> {
    Ok(Stored {
        file,
        backup: backup.map(str::to_owned),
    })
}

/// Reads the file: the store asks, and the answer comes with the ticket of the request.
fn read(store: &mut Store, result: Result<Stored, String>) -> (Vec<Cmd>, Outs) {
    let ticket = match tell(store, Msg::Changed).0.pop() {
        Some(Cmd::Read(ticket)) => ticket,
        _ => panic!("no read"),
    };
    tell(store, Msg::Read { ticket, result })
}

fn start(result: Result<Stored, String>) -> (Store, Outs) {
    let (mut store, cmds) = Store::init();
    let [Cmd::Read(ticket)] = cmds[..] else {
        panic!("the first command reads: {cmds:?}")
    };
    let (_, outs) = tell(&mut store, Msg::Read { ticket, result });
    (store, outs)
}

/// A store whose file holds the state `state`, with the hash `hash`.
fn loaded(state: u32, hash: u8) -> Store {
    let (store, outs) = start(found(Some(file(&state.to_string(), hash)), None));
    assert_eq!(
        outs,
        vec![Out::Loaded {
            state,
            outside: false
        }]
    );
    store
}

#[test]
fn the_file_is_watched_after_the_first_read() {
    // SUB-1, SUB-5: the store declares its own source.
    assert_eq!(Store::init().0.subscriptions(), vec![]);
    assert_eq!(loaded(1, 1).subscriptions(), vec![Sub::File]);
}

#[test]
fn a_missing_file_is_reported_and_written() {
    // TEA-7: no file; the first state is written with no base.
    let (mut store, outs) = start(found(None, None));
    assert_eq!(outs, vec![Out::Missing]);
    tell(&mut store, Msg::Touch);
    assert_eq!(store.pending(), Some((1, None)));
}

#[test]
fn an_invalid_file_blocks_the_save() {
    // TEA-12, FAIL-5: the file is not written until the user asks for a new state.
    let (mut store, outs) = start(found(Some(file("x", 1)), None));
    assert_eq!(
        outs,
        vec![Out::Invalid {
            error: "not a number: x".into(),
            again: false
        }]
    );
    tell(&mut store, Msg::Touch);
    assert_eq!(store.state(), &State::Invalid);
    assert_eq!(store.pending(), None);
    tell(&mut store, Msg::Unblock);
    assert_eq!(store.pending(), Some((1, Some(Hash([1; 32])))));
}

#[test]
fn a_second_invalid_file_is_reported_as_one_more() {
    // TEA-12: the parent makes a new state only for the first one.
    let (mut store, _) = start(found(Some(file("x", 1)), None));
    assert_eq!(
        read(&mut store, found(Some(file("y", 2)), None)).1,
        vec![Out::Invalid {
            error: "not a number: y".into(),
            again: true
        }]
    );
}

#[test]
fn an_invalid_file_fixed_outside_loads() {
    // FAIL-4, WRITE-11: the state that took the place of the file is not a change of the user.
    let (mut store, _) = start(found(Some(file("x", 1)), None));
    tell(&mut store, Msg::Touch);
    assert_eq!(
        read(&mut store, found(Some(file("2", 2)), None)).1,
        vec![Out::Loaded {
            state: 2,
            outside: true
        }]
    );
    assert_eq!(store.state(), &State::Ready);
    assert_eq!(store.pending(), None);
}

#[test]
fn a_failed_write_keeps_the_state_unsaved() {
    // WRITE-3: the failure shows, and the version stays unsaved.
    let mut store = loaded(1, 1);
    tell(&mut store, Msg::Touch);
    let (_, outs) = tell(
        &mut store,
        Msg::WriteFailed {
            version: 1,
            error: "disk full".into(),
        },
    );
    assert_eq!(
        outs,
        vec![Out::WriteFailed("disk full".into())],
        "the status bar shows it"
    );
    assert_eq!(store.state(), &State::Failed);
    assert_eq!(store.pending(), Some((1, Some(Hash([1; 32])))));
    tell(
        &mut store,
        Msg::Written {
            version: 1,
            hash: Hash([2; 32]),
        },
    );
    assert_eq!(store.state(), &State::Ready);
    assert_eq!(store.pending(), None);
}

#[test]
fn own_write_changes_nothing() {
    // WRITE-14: the echo of the own write has the hash of the base.
    let mut store = loaded(1, 1);
    tell(&mut store, Msg::Touch);
    tell(
        &mut store,
        Msg::Written {
            version: 1,
            hash: Hash([2; 32]),
        },
    );
    assert_eq!(
        read(&mut store, found(Some(file("2", 2)), None)),
        (vec![], vec![])
    );
}

#[test]
fn an_old_read_is_discarded() {
    // TICKET-1, TICKET-5: two reads overlap, and the older answer comes last.
    let mut store = loaded(1, 1);
    let Some(Cmd::Read(older)) = tell(&mut store, Msg::Changed).0.pop() else {
        panic!()
    };
    assert_eq!(
        read(&mut store, found(Some(file("3", 3)), None)).1,
        vec![Out::Loaded {
            state: 3,
            outside: true
        }]
    );
    let stale = found(Some(file("2", 2)), None);
    assert_eq!(
        tell(
            &mut store,
            Msg::Read {
                ticket: older,
                result: stale
            }
        ),
        (vec![], vec![])
    );
}

#[test]
fn a_change_outside_reloads_a_clean_state() {
    // WRITE-11: the model follows the new file, and the parent learns that it came from outside.
    let mut store = loaded(1, 1);
    assert_eq!(
        read(&mut store, found(Some(file("7", 7)), None)).1,
        vec![Out::Loaded {
            state: 7,
            outside: true
        }]
    );
}

#[test]
fn a_change_outside_does_not_replace_unsaved_changes() {
    // WRITE-10: the next write finds the other hash and gives the conflict.
    let mut store = loaded(1, 1);
    tell(&mut store, Msg::Touch);
    assert_eq!(read(&mut store, found(Some(file("7", 7)), None)).1, vec![]);
    assert_eq!(store.pending(), Some((1, Some(Hash([1; 32])))));
}

#[test]
fn a_backup_or_a_gone_file_later_changes_nothing() {
    // WRITE-24: while the demo runs, a backup is not a conflict, and a lost file keeps the state.
    let mut store = loaded(1, 1);
    assert_eq!(
        read(&mut store, found(Some(file("1", 1)), Some("0"))).1,
        vec![]
    );
    assert_eq!(read(&mut store, found(None, None)).1, vec![]);
    assert_eq!(read(&mut store, Err("busy".into())).1, vec![]);
    assert_eq!(store.state(), &State::Ready);
}

#[test]
fn a_backup_at_start_opens_the_conflict() {
    // TEA-13, WRITE-23: the backup is the version of the demo, the file the version from outside;
    // the model shows the file.
    let (store, outs) = start(found(Some(file("7", 7)), Some("1")));
    assert_eq!(
        outs,
        vec![
            Out::Loaded {
                state: 7,
                outside: false
            },
            Out::Conflict {
                mine_valid: true,
                disk_valid: Some(true)
            }
        ]
    );
    assert_eq!(store.state(), &State::Conflict { mine: "1".into() });
}

#[test]
fn a_backup_at_start_shows_the_version_that_is_valid() {
    // TEA-13: a file that is not valid, or no file, leaves the backup to show.
    let (_, outs) = start(found(Some(file("x", 7)), Some("1")));
    assert_eq!(
        outs,
        vec![
            Out::Loaded {
                state: 1,
                outside: false
            },
            Out::Conflict {
                mine_valid: true,
                disk_valid: Some(false)
            }
        ]
    );
    let (_, outs) = start(found(None, Some("1")));
    assert_eq!(
        outs,
        vec![
            Out::Loaded {
                state: 1,
                outside: false
            },
            Out::Conflict {
                mine_valid: true,
                disk_valid: None
            }
        ]
    );
}

/// A store that started beside a file and a backup that are both not valid.
fn blocked() -> Store {
    let (store, outs) = start(found(Some(file("x", 7)), Some("y")));
    assert_eq!(outs, vec![Out::Blocked { again: false }]);
    store
}

#[test]
fn no_valid_version_beside_a_backup_blocks_each_write() {
    // WRITE-27, WRITE-26: with no version to choose, the backup waits for the user. A new state
    // does not unblock the save, and a read that fails tells nothing new.
    let mut store = blocked();
    tell(&mut store, Msg::Unblock);
    tell(&mut store, Msg::Touch);
    assert_eq!(store.state(), &State::Blocked);
    assert_eq!(store.pending(), None);
    assert_eq!(read(&mut store, Err("busy".into())).1, vec![]);
    tell(
        &mut store,
        Msg::WriteFailed {
            version: 1,
            error: "late".into(),
        },
    );
    assert_eq!(
        (store.state(), store.pending()),
        (&State::Blocked, None),
        "no late answer unblocks the save"
    );
    // No state file, and a backup that is not valid: the same.
    let (store, outs) = start(found(None, Some("y")));
    assert_eq!(
        (store.state(), outs),
        (&State::Blocked, vec![Out::Blocked { again: false }])
    );
}

#[test]
fn a_blocked_store_looks_at_both_files_again() {
    // WRITE-27, TEA-13, TEA-12: the user repairs or removes a file while the demo runs, and the
    // next read handles the two files as the first read did.
    let mut store = blocked();
    // Still no valid version, with a file that changed or is gone: the parent keeps its state.
    assert_eq!(
        read(&mut store, found(Some(file("z", 8)), Some("y"))).1,
        vec![Out::Blocked { again: true }]
    );
    assert_eq!(
        read(&mut store, found(None, Some("y"))).1,
        vec![Out::Blocked { again: true }]
    );
    assert_eq!(store.pending(), None);
    // The file is repaired and the backup is still there: the conflict, with one version to take.
    let outs = read(&mut store, found(Some(file("7", 9)), Some("y"))).1;
    assert_eq!(
        outs,
        vec![
            Out::Loaded {
                state: 7,
                outside: false
            },
            Out::Conflict {
                mine_valid: false,
                disk_valid: Some(true)
            }
        ]
    );
    assert_eq!(store.state(), &State::Conflict { mine: "y".into() });
    // The backup is removed and the file is as it was: a new state may now be written over it.
    let mut store = blocked();
    assert_eq!(
        read(&mut store, found(Some(file("x", 7)), None)).1,
        vec![Out::Invalid {
            error: "not a number: x".into(),
            again: true
        }]
    );
    tell(&mut store, Msg::Unblock);
    tell(&mut store, Msg::Touch);
    assert_eq!(store.pending(), Some((1, Some(Hash([7; 32])))));
    // The backup is removed and the file is repaired: the file is the state, from outside.
    let mut store = blocked();
    assert_eq!(
        read(&mut store, found(Some(file("7", 9)), None)).1,
        vec![Out::Loaded {
            state: 7,
            outside: true
        }]
    );
    assert_eq!(store.state(), &State::Ready);
    // Both files are removed: as a start with no file, and the next write has no base.
    let mut store = blocked();
    assert_eq!(read(&mut store, found(None, None)).1, vec![Out::Missing]);
    tell(&mut store, Msg::Touch);
    assert_eq!(
        (store.state(), store.pending()),
        (&State::Ready, Some((1, None)))
    );
}

#[test]
fn a_conflict_with_no_version_left_to_choose_ends() {
    // WRITE-27, TEA-14: the backup is not valid, and the file of the conflict breaks or goes. The
    // dialog would offer nothing, so the conflict ends, and the backup waits for the user.
    for now in [found(Some(file("x", 8)), Some("y")), found(None, Some("y"))] {
        let (mut store, _) = start(found(Some(file("7", 7)), Some("y")));
        assert_eq!(store.state(), &State::Conflict { mine: "y".into() });
        assert_eq!(
            read(&mut store, now).1,
            vec![Out::Blocked { again: false }, Out::ConflictEnded]
        );
        assert_eq!(tell(&mut store, Msg::TakeDisk), (vec![], vec![]));
        assert_eq!((store.state(), store.pending()), (&State::Blocked, None));
    }
    // "Take disk" met a file that changed and is not valid: the answer of the disk is no conflict.
    let (mut store, _) = start(found(Some(file("7", 7)), Some("y")));
    let (cmds, outs) = tell(
        &mut store,
        Msg::Conflict {
            mine: "y".into(),
            disk: file("x", 8),
        },
    );
    assert!(matches!(cmds[..], [Cmd::Read(_)]), "{cmds:?}");
    assert_eq!(
        (store.state(), outs),
        (
            &State::Blocked,
            vec![Out::Blocked { again: false }, Out::ConflictEnded]
        )
    );
    // The backup is gone too by now: the files are handled as at the start, with no backup.
    let (mut store, _) = start(found(Some(file("7", 7)), Some("y")));
    let outs = read(&mut store, found(Some(file("x", 8)), None)).1;
    assert_eq!(
        outs,
        vec![
            Out::Invalid {
                error: "not a number: x".into(),
                again: false
            },
            Out::ConflictEnded
        ]
    );
    let (mut store, _) = start(found(Some(file("7", 7)), Some("y")));
    assert_eq!(
        read(&mut store, found(None, None)).1,
        vec![Out::Missing, Out::ConflictEnded]
    );
    assert_eq!(store.state(), &State::Ready);
    // The backup was repaired by hand and the file broke: a new conflict, with a dialog of its own.
    let (mut store, _) = start(found(Some(file("7", 7)), Some("y")));
    let outs = read(&mut store, found(Some(file("x", 8)), Some("1"))).1;
    let conflict = Out::Conflict {
        mine_valid: true,
        disk_valid: Some(false),
    };
    assert_eq!(
        outs,
        vec![
            Out::ConflictEnded,
            Out::Loaded {
                state: 1,
                outside: false
            },
            conflict
        ]
    );
    assert_eq!(store.state(), &State::Conflict { mine: "1".into() });
    // A version of the demo that is valid stays a choice.
    let (mut store, _) = start(found(Some(file("7", 7)), Some("1")));
    assert_eq!(
        read(&mut store, found(Some(file("x", 8)), Some("1"))).1,
        vec![Out::DiskChanged {
            disk_valid: Some(false)
        }]
    );
}

/// A store with unsaved changes whose write met the version 7 from outside.
fn conflicted() -> Store {
    let mut store = loaded(1, 1);
    tell(&mut store, Msg::Touch);
    let (_, outs) = tell(
        &mut store,
        Msg::Conflict {
            mine: "1".into(),
            disk: file("7", 7),
        },
    );
    assert_eq!(
        outs,
        vec![Out::Conflict {
            mine_valid: true,
            disk_valid: Some(true)
        }]
    );
    store
}

#[test]
fn no_save_during_a_conflict() {
    // WRITE-26: nothing is written, and the file is still followed.
    let mut store = conflicted();
    assert_eq!(store.pending(), None);
    assert!(matches!(
        tell(&mut store, Msg::Changed).0[..],
        [Cmd::Read(_)]
    ));
    assert_eq!(store.pending(), None);
}

#[test]
fn keep_mine_and_take_disk_settle_the_conflict() {
    // TEA-14, WRITE-19: the store keeps the version of the demo and the base for "keep mine";
    // the model becomes the file as the choice left it.
    let mut store = conflicted();
    let keep = Cmd::Resolve(Resolution::KeepMine {
        text: "1".into(),
        base: Some(Hash([7; 32])),
    });
    assert_eq!(tell(&mut store, Msg::KeepMine), (vec![keep], vec![]));
    let (_, outs) = tell(&mut store, Msg::Resolved(Ok(file("1", 3))));
    assert_eq!(
        outs,
        vec![
            Out::Loaded {
                state: 1,
                outside: false
            },
            Out::ConflictEnded
        ]
    );
    assert_eq!(store.pending(), None);

    let mut store = conflicted();
    let take = Cmd::Resolve(Resolution::TakeDisk {
        mine: "1".into(),
        base: Some(Hash([7; 32])),
    });
    assert_eq!(tell(&mut store, Msg::TakeDisk), (vec![take], vec![]));
    let (_, outs) = tell(&mut store, Msg::Resolved(Ok(file("8", 8))));
    assert_eq!(
        outs,
        vec![
            Out::Loaded {
                state: 8,
                outside: false
            },
            Out::ConflictEnded
        ],
        "a file newer than the dialog wins"
    );
    tell(&mut store, Msg::Touch);
    assert_eq!(store.pending(), Some((2, Some(Hash([8; 32])))));
}

#[test]
fn a_choice_without_a_conflict_does_nothing() {
    // TEA-14: the choice belongs to the conflict.
    let mut store = loaded(1, 1);
    assert_eq!(tell(&mut store, Msg::KeepMine), (vec![], vec![]));
    assert_eq!(tell(&mut store, Msg::TakeDisk), (vec![], vec![]));
}

#[test]
fn a_failed_choice_keeps_the_conflict() {
    // TEA-14: the parent shows the failure, and the user chooses again.
    let mut store = conflicted();
    assert_eq!(
        tell(&mut store, Msg::Resolved(Err("busy".into()))),
        (vec![], vec![Out::ResolveFailed("busy".into())])
    );
    assert!(matches!(store.state(), State::Conflict { .. }));
}

#[test]
fn a_file_changed_again_before_keep_mine_gives_the_new_base() {
    // WRITE-10, WRITE-19: "keep mine" never writes over a version that the user did not see.
    let mut store = conflicted();
    let (_, outs) = tell(
        &mut store,
        Msg::Conflict {
            mine: "1".into(),
            disk: file("x", 9),
        },
    );
    assert_eq!(
        outs,
        vec![Out::Conflict {
            mine_valid: true,
            disk_valid: Some(false)
        }]
    );
    let keep = Cmd::Resolve(Resolution::KeepMine {
        text: "1".into(),
        base: Some(Hash([9; 32])),
    });
    assert_eq!(tell(&mut store, Msg::KeepMine).0, vec![keep]);
}

#[test]
fn a_new_file_during_the_conflict_changes_the_version_from_outside() {
    // WRITE-19: a read during the conflict changes the base and the version from outside only.
    let mut store = conflicted();
    let Some(Cmd::Read(early)) = tell(&mut store, Msg::Changed).0.pop() else {
        panic!()
    };
    let third = found(Some(file("9", 9)), None);
    assert_eq!(
        tell(
            &mut store,
            Msg::Read {
                ticket: early,
                result: third.clone()
            }
        ),
        (
            vec![],
            vec![Out::DiskChanged {
                disk_valid: Some(true)
            }]
        )
    );
    assert_eq!(
        read(&mut store, third),
        (vec![], vec![]),
        "the same file again changes nothing"
    );
    assert!(matches!(store.state(), State::Conflict { .. }));
    let keep = Cmd::Resolve(Resolution::KeepMine {
        text: "1".into(),
        base: Some(Hash([9; 32])),
    });
    assert_eq!(tell(&mut store, Msg::KeepMine).0, vec![keep]);
}

#[test]
fn a_file_gone_during_the_conflict_leaves_only_mine() {
    // TEA-14: "keep mine" writes a new file; there is nothing from outside to take.
    let mut store = conflicted();
    assert_eq!(
        read(&mut store, found(None, None)).1,
        vec![Out::DiskChanged { disk_valid: None }]
    );
    let keep = Cmd::Resolve(Resolution::KeepMine {
        text: "1".into(),
        base: None,
    });
    assert_eq!(tell(&mut store, Msg::KeepMine).0, vec![keep]);
}

#[test]
fn a_read_from_before_the_own_write_is_old() {
    // TICKET-1, TICKET-2, WRITE-14: a read that was asked before a write of the demo may hold the
    // file as it was before. Its answer counts no more, and a new read takes its place, so a
    // change that came after the write is still seen.
    let mut store = loaded(1, 1);
    let Some(Cmd::Read(before)) = tell(&mut store, Msg::Changed).0.pop() else {
        panic!()
    };
    tell(&mut store, Msg::Touch);
    let (cmds, outs) = tell(
        &mut store,
        Msg::Written {
            version: 1,
            hash: Hash([2; 32]),
        },
    );
    let [Cmd::Read(after)] = cmds[..] else {
        panic!("a new read: {cmds:?}")
    };
    assert_eq!(outs, vec![]);
    let old = found(Some(file("1", 1)), None);
    assert_eq!(
        tell(
            &mut store,
            Msg::Read {
                ticket: before,
                result: old
            }
        ),
        (vec![], vec![]),
        "the file from before the write"
    );
    let newer = found(Some(file("9", 9)), None);
    assert_eq!(
        tell(
            &mut store,
            Msg::Read {
                ticket: after,
                result: newer
            }
        )
        .1,
        vec![Out::Loaded {
            state: 9,
            outside: true
        }]
    );
}

#[test]
fn a_read_follows_each_write_of_the_demo() {
    // WRITE-11, WRITE-14: a different program can write between the write of the demo and its
    // answer, and the read of that change can come while the demo still has unsaved changes. So
    // the demo reads after its own write; its own text changes nothing, a newer file is taken.
    let mut store = loaded(1, 1);
    tell(&mut store, Msg::Touch);
    assert_eq!(
        read(&mut store, found(Some(file("9", 9)), None)).1,
        vec![],
        "unsaved changes: the read waits for the write"
    );
    let (cmds, outs) = tell(
        &mut store,
        Msg::Written {
            version: 1,
            hash: Hash([2; 32]),
        },
    );
    let [Cmd::Read(after)] = cmds[..] else {
        panic!("a read after the write: {cmds:?}")
    };
    assert_eq!(outs, vec![]);
    let newer = found(Some(file("9", 9)), None);
    assert_eq!(
        tell(
            &mut store,
            Msg::Read {
                ticket: after,
                result: newer
            }
        )
        .1,
        vec![Out::Loaded {
            state: 9,
            outside: true
        }]
    );

    let mut store = loaded(1, 1);
    tell(&mut store, Msg::Touch);
    let (cmds, _) = tell(
        &mut store,
        Msg::Written {
            version: 1,
            hash: Hash([2; 32]),
        },
    );
    let [Cmd::Read(echo)] = cmds[..] else {
        panic!("a read after the write: {cmds:?}")
    };
    let own = found(Some(file("2", 2)), None);
    assert_eq!(
        tell(
            &mut store,
            Msg::Read {
                ticket: echo,
                result: own
            }
        ),
        (vec![], vec![]),
        "the own write changes nothing"
    );
}

#[test]
fn a_read_from_before_a_choice_is_old() {
    // TICKET-1, TEA-14: the file as the choice left it is newer than a read that was asked before.
    let mut store = conflicted();
    let Some(Cmd::Read(before)) = tell(&mut store, Msg::Changed).0.pop() else {
        panic!()
    };
    let (cmds, outs) = tell(&mut store, Msg::Resolved(Ok(file("1", 3))));
    assert!(matches!(cmds[..], [Cmd::Read(_)]), "a new read: {cmds:?}");
    assert_eq!(
        outs,
        vec![
            Out::Loaded {
                state: 1,
                outside: false
            },
            Out::ConflictEnded
        ]
    );
    let old = found(Some(file("7", 7)), None);
    assert_eq!(
        tell(
            &mut store,
            Msg::Read {
                ticket: before,
                result: old
            }
        ),
        (vec![], vec![]),
        "the version from outside does not come back"
    );
}

#[test]
fn a_first_read_that_fails_blocks_each_write_until_a_read_succeeds() {
    // WRITE-33: the demo does not know what the disk holds. A new state does not unblock the
    // save, a second failure tells nothing new, and the next good read is a first read.
    let (mut store, outs) = start(Err("state.toml~: no permission".into()));
    assert_eq!(
        outs,
        vec![Out::ReadFailed("state.toml~: no permission".into())]
    );
    tell(&mut store, Msg::Unblock);
    tell(&mut store, Msg::Touch);
    assert_eq!((store.state(), store.pending()), (&State::Unread, None));
    assert_eq!(read(&mut store, Err("busy".into())).1, vec![]);
    assert_eq!(
        read(&mut store, found(Some(file("7", 7)), Some("1"))).1,
        vec![
            Out::Loaded {
                state: 7,
                outside: false
            },
            Out::Conflict {
                mine_valid: true,
                disk_valid: Some(true)
            }
        ]
    );
    // A file that is not valid after the failure: the parent keeps the state that it made.
    let (mut store, _) = start(Err("busy".into()));
    assert_eq!(
        read(&mut store, found(Some(file("x", 1)), None)).1,
        vec![Out::Invalid {
            error: "not a number: x".into(),
            again: true
        }]
    );
}

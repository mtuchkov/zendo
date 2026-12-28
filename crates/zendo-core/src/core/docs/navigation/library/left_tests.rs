//! The folders of deletes that did not finish, in the library alone (COMP-4): what goes back, what
//! stays, and the one message of the status bar.
use crate::core::docs::navigation::library::{Library, Msg, Out};
use crate::core::shared::At;
use crate::core::shared::library_io::{Cmd, Left, LeftDelete};
use std::path::{Path, PathBuf};
use zendo_test_support::testing;

fn at() -> At {
    At {
        instant: testing::now(),
        local: testing::clock().1,
    }
}

fn library() -> Library {
    let root = PathBuf::from("/zendo-left");
    Library::blank(root.clone(), root.join("docs"), at())
}

/// The folder `docs/<name>` of a delete that did not finish.
fn left(name: &str, (running, free): (bool, bool)) -> LeftDelete {
    let docs = Path::new("/zendo-left/docs");
    LeftDelete {
        aside: docs.join(format!(".{name}.zendo-delete-77-0")),
        path: docs.join(name),
        running,
        free,
    }
}

fn found(f: &mut Library, left: Vec<LeftDelete>) -> Vec<Out> {
    f.update(Msg::Left(Left::Found(left)), at())
}

/// The answer of the move back of `docs/<name>`.
fn back(f: &mut Library, name: &str, result: Result<bool, String>) -> Vec<Out> {
    let LeftDelete { aside, path, .. } = left(name, (false, true));
    f.update(
        Msg::Left(Left::Back {
            aside,
            path,
            result,
        }),
        at(),
    )
}

fn put_back(name: &str) -> Out {
    let LeftDelete { aside, path, .. } = left(name, (false, true));
    Out::Do(Cmd::PutBackLeft { aside, path })
}

// COMP-4, FILES-151: zendo starts: the library asks the runtime to look in the repository, which
// holds the notes folder.
#[test]
fn the_start_looks_for_the_deletes_that_did_not_finish() {
    let mut f = library();
    let out = f.update(Msg::FindLeft, at());
    let roots = vec![PathBuf::from("/zendo-left")];
    assert_eq!(out, [Out::Do(Cmd::FindLeft { roots })]);
}

// COMP-4, FILES-151: a folder whose name is free goes back, and the status bar says so when it
// went.
#[test]
fn a_folder_with_a_free_name_goes_back() {
    let mut f = library();
    assert_eq!(
        found(&mut f, vec![left("free", (false, true))]),
        [put_back("free")]
    );
    let said = "a delete of docs/free did not finish; it is back";
    assert_eq!(back(&mut f, "free", Ok(true)), [Out::Flash(said.into())]);
}

// COMP-4, FILES-151: a folder whose name is taken stays, and the status bar names its whole path.
#[test]
fn a_folder_with_a_taken_name_stays_and_is_named() {
    let mut f = library();
    let said = "a delete of docs/taken did not finish; it is in \
                /zendo-left/docs/.taken.zendo-delete-77-0";
    let out = found(&mut f, vec![left("taken", (false, false))]);
    assert_eq!(out, [Out::Flash(said.into())]);
}

// COMP-4, FILES-151: a folder of a zendo that runs stays as it is, and nothing names it.
#[test]
fn a_folder_of_a_running_zendo_stays_as_it_is() {
    let mut f = library();
    assert!(found(&mut f, vec![left("running", (true, true))]).is_empty());
}

// COMP-4, FILES-151: a move back that fails names the whole path of the folder and why.
#[test]
fn a_folder_that_cannot_go_back_is_named_with_why() {
    let mut f = library();
    found(&mut f, vec![left("free", (false, true))]);
    let said = "a delete of docs/free did not finish; it is in \
                /zendo-left/docs/.free.zendo-delete-77-0: free is taken";
    let out = back(&mut f, "free", Err("free is taken".into()));
    assert_eq!(out, [Out::Flash(said.into())]);
}

// COMP-4, FILES-151: a folder that was gone when its move back ran, as another zendo moved it
// back, gives no message.
#[test]
fn a_folder_that_was_gone_says_nothing() {
    let mut f = library();
    found(&mut f, vec![left("free", (false, true))]);
    assert!(back(&mut f, "free", Ok(false)).is_empty());
}

// COMP-4, FILES-151: with a free and a taken folder, one message names both once the move back
// answered: the path of the taken one is not lost behind the message of the other.
#[test]
fn one_message_names_each_folder() {
    let mut f = library();
    let both = vec![left("free", (false, true)), left("taken", (false, false))];
    assert_eq!(found(&mut f, both), [put_back("free")], "no message yet");
    let said = "a delete of docs/taken did not finish; it is in \
                /zendo-left/docs/.taken.zendo-delete-77-0; \
                a delete of docs/free did not finish; it is back";
    assert_eq!(back(&mut f, "free", Ok(true)), [Out::Flash(said.into())]);
}

//! The folders of deletes that did not finish, in the library alone (COMP-4): what goes back, what
//! stays, and what the status bar says.
use crate::core::docs::navigation::library::{Library, Msg, Out};
use crate::core::shared::At;
use crate::core::shared::library_io::{Cmd, Left, LeftDelete};
use std::path::{Path, PathBuf};
use zendo_test_support::testing;

fn library() -> Library {
    let root = PathBuf::from("/zendo-left");
    Library::blank(root.clone(), root.join("docs"), at())
}

fn at() -> At {
    At {
        instant: testing::now(),
        local: testing::clock().1,
    }
}

/// The folder `docs/<name>` of a delete that did not finish, of the process `pid`.
fn left(name: &str, (running, free): (bool, bool)) -> LeftDelete {
    let docs = Path::new("/zendo-left/docs");
    LeftDelete {
        aside: docs.join(format!(".{name}.zendo-delete-77-0")),
        path: docs.join(name),
        running,
        free,
    }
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
// went; a folder whose name is taken stays, and the status bar names its whole path; a folder of
// a process that runs stays as it is, and nothing names it.
#[test]
fn a_left_folder_goes_back_only_to_a_free_name_of_an_ended_delete() {
    let mut f = library();
    let found = vec![
        left("free", (false, true)),
        left("taken", (false, false)),
        left("running", (true, true)),
    ];
    let out = f.update(Msg::Left(Left::Found(found)), at());
    let back = Cmd::PutBackLeft {
        aside: "/zendo-left/docs/.free.zendo-delete-77-0".into(),
        path: "/zendo-left/docs/free".into(),
    };
    assert_eq!(out, [Out::Do(back)], "no message before the move back answers");
    let went = Left::Back {
        aside: "/zendo-left/docs/.free.zendo-delete-77-0".into(),
        path: "/zendo-left/docs/free".into(),
        result: Ok(true),
    };
    // One message names each folder: the path of the taken one is not lost behind the other.
    let said = "a delete of docs/taken did not finish; it is in \
                /zendo-left/docs/.taken.zendo-delete-77-0; \
                a delete of docs/free did not finish; it is back";
    assert_eq!(f.update(Msg::Left(went), at()), [Out::Flash(said.into())]);
    let refused = Left::Back {
        aside: "/zendo-left/docs/.free.zendo-delete-77-0".into(),
        path: "/zendo-left/docs/free".into(),
        result: Err("free is taken".into()),
    };
    let said = "a delete of docs/free did not finish; it is in \
                /zendo-left/docs/.free.zendo-delete-77-0: free is taken";
    assert_eq!(
        f.update(Msg::Left(refused), at()),
        [Out::Flash(said.into())]
    );
}

// COMP-4, FILES-151: a folder that was gone when its move back ran, as another zendo moved it
// back, gives no message.
#[test]
fn a_folder_that_was_gone_says_nothing() {
    let mut f = library();
    let one = vec![left("free", (false, true))];
    f.update(Msg::Left(Left::Found(one)), at());
    let gone = Left::Back {
        aside: "/zendo-left/docs/.free.zendo-delete-77-0".into(),
        path: "/zendo-left/docs/free".into(),
        result: Ok(false),
    };
    assert!(f.update(Msg::Left(gone), at()).is_empty());
}

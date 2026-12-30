//! The file of each tab, as the disk tells it.
use super::perform;
use crate::core::app::Latest;
use crate::core::shared::tabs_io::News;
use std::fs;
use std::os::unix::fs::symlink;
use zendo_test_support::test_folder;

// TABS-29: a symbolic link and its file are one file; another file and a file that is not there
// are not.
#[test]
fn two_paths_of_one_file_have_one_identity() {
    let d = test_folder::temp("zendo-tab-files");
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join("a.md"), "a").unwrap();
    fs::write(d.join("b.md"), "b").unwrap();
    symlink(d.join("a.md"), d.join("link.md")).unwrap();
    let names = ["a.md", "b.md", "link.md", "gone.md"];
    let tabs = names.map(|n| (n.to_string(), d.join(n))).to_vec();
    let ticket = Latest::<()>::default().start().0;
    let News::Files {
        session,
        ticket: told,
        files,
    } = perform(2, ticket, tabs)
    else {
        panic!("the files of the tabs");
    };
    assert_eq!((session, told), (2, ticket));
    assert_eq!(
        files.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
        names
    );
    let [a, b, link, gone] = &files[..] else {
        panic!("four files");
    };
    assert!(a.1.is_some() && a.1 == link.1, "{files:?}");
    assert!(b.1.is_some() && a.1 != b.1, "{files:?}");
    assert_eq!(gone.1, None);
    let _ = fs::remove_dir_all(&d);
}

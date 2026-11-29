//! The services of the runtime, with the real find worker.
use super::*;
use crate::docs::grep::{Ask, Out};

// COMMAND-1, FIND-36, FIND-39: a command of the find panel goes to the find service, which
// answers later with messages; a command of no service comes back for the executor.
#[test]
fn a_find_command_goes_to_the_find_service() {
    let root = std::env::temp_dir().join(format!("zendo-services-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n\nneedle\n").unwrap();
    let (sink, _inbox) = tokio::sync::mpsc::unbounded_channel();
    let mut services = Services::new(sink);
    assert!(services.poll().is_empty(), "no service runs yet");
    let other = Cmd::LoadStructure { root: root.clone() };
    assert!(matches!(services.take(other), Some(Cmd::LoadStructure { .. })));
    assert!(services.take(Cmd::Find(FindCmd::Walk(vec![root.clone()]))).is_none());
    let Some(Msg::Found(Out::Files(files))) = services.wait(Duration::from_secs(10)) else { panic!("the files of the walk") };
    assert_eq!(files, vec![root.join("docs/a.md")]);
    let ask = Ask::Text { query: "needle".into(), regex: false };
    assert!(services.take(Cmd::Find(FindCmd::Search { seq: 1, ask })).is_none());
    let Some(Msg::Found(Out::Hits { seq: 1, hits })) = services.wait(Duration::from_secs(10)) else { panic!("the matches of the search") };
    assert_eq!(hits.len(), 1);
    let _ = std::fs::remove_dir_all(&root);
}

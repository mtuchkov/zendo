//! The start of zendo: the saved state, the documents and the facts of the disk come as messages,
//! in an order that the start does not choose (CORE-7).

mod common;

use common::*;

const A: &str = "docs/notes/2026-11-20-a.md";
const B: &str = "docs/notes/2026-11-19-b.md";

// FILES-51, FILES-55: the last document of the session is gone at the start: the newest note
// shows, not a document without a file.
#[tokio::test]
async fn the_start_does_not_open_a_last_document_that_is_gone() {
    let root = repo("start-last-gone", &[(B, "# B\n\nolder\n")]);
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(root.join(A), "# A\n\nnewest\n").unwrap();
    let mut a = app(&root);
    assert_eq!(a.files.current(), Some(&root.join(A)), "the newest note at the first start");
    a.open_file(root.join(B));
    a.tick();
    draw(&mut a, 120, 30);
    a.tick();
    a.quit = true;
    assert!(a.settle_quit());
    assert!(a.state.session_docs.values().any(|doc| doc.path == B), "the session keeps its last document");
    drop(a);
    std::fs::remove_file(root.join(B)).unwrap();
    let mut a = app(&root);
    let screen = draw(&mut a, 120, 30).join("\n");
    assert_eq!(a.files.current(), Some(&root.join(A)), "the last document is gone: the newest note\n{screen}");
    assert!(screen.contains("newest"), "{screen}");
    let _ = std::fs::remove_dir_all(&root);
}

//! The reads of the files of the hooks by the thread of a terminal.
use super::*;

// ATTN-1, ASYNC-1 (S81-54): a hook that writes a word of the same size within one tick of the
// clock of the file system leaves the size and the time of the file as they were: the thread reads
// the file at every tenth look too, so the new word still comes.
#[test]
fn a_word_of_the_same_size_at_the_same_time_still_comes() {
    let dir = crate::runtime::test_folder::temp("zendo-teller-same");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let state = dir.join("1.state");
    let write = |word: &str, at: std::time::SystemTime| {
        std::fs::write(&state, word).unwrap();
        std::fs::File::options().write(true).open(&state).unwrap().set_modified(at).unwrap();
    };
    let at = std::time::SystemTime::now() - Duration::from_secs(60);
    write("works", at);
    let hooks = Hooks { state: state.clone(), inbox: None };
    let mut teller = Teller::new((false, Instant::now()), Tell::nowhere(), Some(hooks), None, Arc::default());
    assert_eq!(teller.hooks().0, Some(State::Works));
    write("waits", at);
    let words: Vec<Option<State>> = (0..READ_ANYWAY).map(|_| {
        teller.looks = teller.looks.wrapping_add(1);
        teller.hooks().0
    }).collect();
    assert!(words.contains(&Some(State::Waits)), "{words:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

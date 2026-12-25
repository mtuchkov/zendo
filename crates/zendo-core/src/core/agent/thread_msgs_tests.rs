use super::super::{Agent, Msg};
use crate::core::shared::Item;
use crate::core::shared::agent::session_key;
use crate::core::times;

// COMP-5, COMP-2: the root tells the threads through the constructors of the group, and names no
// message of the transcript: an item, a session, a rename and a removal reach the thread.
#[test]
fn the_constructors_of_the_group_reach_the_threads() {
    let mut g = Agent::default();
    let (key, moved) = (session_key(0), "moved".to_string());
    g.update(
        Msg::thread_item(key.clone(), Item::Info("hi".into())),
        times::now(),
    );
    let items = |g: &Agent, key: &str| g.threads().get(key).map(|t| t.items.len());
    assert_eq!(items(&g, &key), Some(1));
    g.update(
        Msg::thread_session(key.clone(), "s1".into(), false),
        times::now(),
    );
    let session = g.threads().get(&key).and_then(|t| t.session.clone());
    assert_eq!(session.as_deref(), Some("s1"));
    g.update(Msg::thread_rename(key.clone(), moved.clone()), times::now());
    assert_eq!((items(&g, &key), items(&g, &moved)), (None, Some(1)));
    g.update(Msg::thread_remove(moved.clone()), times::now());
    assert_eq!(items(&g, &moved), None);
}

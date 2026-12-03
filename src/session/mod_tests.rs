//! The terminals as a service: what wakes the loop.
use super::*;

/// A clean folder of the test `name`.
fn folder(name: &str) -> std::path::PathBuf {
    let dir = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-sessions-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// True when the terminals woke the loop within `wait`; a wake that came before counts too.
async fn woke(notify: &tokio::sync::Notify, wait: Duration) -> bool {
    tokio::time::timeout(wait, notify.notified()).await.is_ok()
}

// SUB-2, ASYNC-7: the output of a terminal wakes the loop only while the model watches its
// screen: a terminal that does not show prints without a wake, and its screen comes when the
// model watches it again.
#[tokio::test]
async fn only_a_watched_terminal_wakes_the_loop() {
    let dir = folder("wake");
    let mut s = Sessions::default();
    let n = shell(0);
    s.open_shell(0, &dir, (Some("/bin/sh".into()), &Default::default()), None, (10, 40)).unwrap();
    s.write(n, b"echo first\r");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!woke(&s.notify, Duration::from_millis(200)).await, "a terminal that the model does not watch printed and woke the loop");
    s.watch(n, true);
    assert!(woke(&s.notify, Duration::from_millis(200)).await, "a new watch asks for a snapshot");
    s.write(n, b"echo second\r");
    assert!(woke(&s.notify, Duration::from_secs(5)).await, "a watched terminal printed");
    tokio::time::sleep(Duration::from_millis(300)).await;
    let _ = woke(&s.notify, Duration::from_millis(10)).await;
    s.watch(n, false);
    s.write(n, b"echo third\r");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!woke(&s.notify, Duration::from_millis(200)).await, "the watch ended, and the output woke the loop");
    assert!(s.text(n).contains("third"), "the screen of the service still follows the output: {}", s.text(n));
    s.stop_all();
    let _ = std::fs::remove_dir_all(&dir);
}

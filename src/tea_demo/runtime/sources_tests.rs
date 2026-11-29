use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use tokio::sync::mpsc::unbounded_channel;

use super::Sources;
use crate::tea_demo::core::{Sub, store};
use crate::tea_demo::runtime::watch::{Tell, Watch};

/// A watch that counts its starts and tells when it ends.
#[derive(Default)]
struct Counted {
    starts: AtomicUsize,
    ended: Arc<AtomicBool>,
}

struct Running(Arc<AtomicBool>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl Watch for Counted {
    fn start(&self, _: Tell) -> Result<Box<dyn Send>, String> {
        self.starts.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Running(Arc::clone(&self.ended))))
    }
}

/// Waits for what a thread of the sources does.
fn soon(what: impl Fn() -> bool) -> bool {
    (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        what()
    })
}

#[test]
fn the_source_follows_the_subscription() {
    // SUB-2, SUB-4, SUB-8: a new subscription starts its source; one that stays is not touched,
    // and the runtime keeps its source; one that is gone stops its source.
    let watch = Arc::new(Counted::default());
    let (sender, _events) = unbounded_channel();
    let mut sources = Sources::new(sender, Some(watch.clone()));
    let file = [Sub::Store(store::Sub::File)];

    sources.sync(&file);
    assert!(soon(|| watch.starts.load(Ordering::SeqCst) == 1), "the source did not start");
    sources.sync(&file);
    assert!(!soon(|| watch.starts.load(Ordering::SeqCst) > 1 || watch.ended.load(Ordering::SeqCst)), "the source did not stay as it was");

    sources.sync(&[]);
    assert!(soon(|| watch.ended.load(Ordering::SeqCst)), "the source still runs");
    sources.sync(&file);
    assert!(soon(|| watch.starts.load(Ordering::SeqCst) == 2), "a subscription that is back starts its source again");
}

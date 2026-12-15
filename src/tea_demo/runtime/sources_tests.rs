use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use tokio::sync::mpsc::unbounded_channel;

use super::Sources;
use crate::tea_demo::core::{Sub, store};
use crate::tea_demo::runtime::test_folder::wait_until;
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

#[test]
fn the_source_follows_the_subscription() {
    // SUB-2, SUB-4, SUB-8: a new subscription starts its source; one that stays is not touched,
    // and the runtime keeps its source; one that is gone stops its source.
    let watch = Arc::new(Counted::default());
    let (sender, _events) = unbounded_channel();
    let mut sources = Sources::new(sender, Some(watch.clone()));
    let file = [Sub::Store(store::Sub::File)];

    sources.sync(&file);
    wait_until("the source starts", || {
        watch.starts.load(Ordering::SeqCst) == 1
    });
    // The test keeps a copy of the stop of the source, so that its thread runs on also when a
    // sync drops the stop; each thread of a source holds the watch while it runs.
    let first = sources.file.clone().expect("the runtime keeps the source");
    sources.sync(&file);
    assert!(
        sources.file.is_some(),
        "the runtime keeps the source that stays"
    );
    assert_eq!(
        Arc::strong_count(&watch),
        3,
        "no second source: the test, the sources and one thread of a source hold the watch"
    );
    drop(first);

    sources.sync(&[]);
    wait_until("the source that is gone stops", || {
        watch.ended.load(Ordering::SeqCst)
    });
    sources.sync(&file);
    wait_until(
        "a subscription that is back starts its source again",
        || watch.starts.load(Ordering::SeqCst) == 2,
    );
}

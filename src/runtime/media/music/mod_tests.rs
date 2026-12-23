use super::{Arc, Control, Speaker};
use std::sync::mpsc::Receiver;
use std::sync::{Barrier, Mutex, mpsc};
use std::thread;

// LOFI-4, LOFI-3: while the output opens, the music is not available yet; a failed output stays so.
#[test]
fn an_opening_output_is_not_available_yet() {
    let c = Control::default();
    assert!(!c.open() && !c.failed());
    c.report(false);
    assert!(c.failed());
}

// LOFI-3, LOFI-13: an output that died while it opened stays dead: a late report that it plays
// does not hide the failure, so the bell still rings.
#[test]
fn a_failure_is_not_overwritten_by_a_late_open() {
    let c = Control::default();
    c.report(false);
    c.report(true);
    assert!(c.failed() && !c.open());
}

/// A speaker whose tells go to the list that comes back.
fn told_speaker() -> (Speaker, Arc<Mutex<Vec<bool>>>) {
    let told = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&told);
    (
        Speaker::telling(Arc::new(move |open| heard.lock().unwrap().push(open))),
        told,
    )
}

// LOFI-3, ASYNC-1 (S81-49): after a new start, the output of the start before tells nothing: its
// late death does not say that the music has no output while the new output plays.
#[test]
fn a_late_report_of_an_old_output_tells_nothing() {
    let (mut speaker, told) = told_speaker();
    // Two starts of the output of a test, which plays at once.
    speaker.restart();
    speaker.control().report(true);
    let old = Arc::clone(&speaker.control);
    speaker.restart();
    speaker.control().report(true);
    old.report(false);
    assert!(speaker.control().open());
    let told = told.lock().unwrap().clone();
    assert_eq!(told.last(), Some(&true), "{told:?}");
}

// LOFI-3, ASYNC-1 (S81-49): two reports at once, as the error callback of the output and the
// thread that opens it: the last tell is the state of the output, in each of many rounds.
#[test]
fn two_reports_at_once_end_with_the_tell_of_the_state() {
    let (mut speaker, told) = told_speaker();
    let gate = Arc::new(Barrier::new(3));
    let (to_a, from_a) = mpsc::channel::<Arc<Control>>();
    let (to_b, from_b) = mpsc::channel::<Arc<Control>>();
    let reporter = |from: Receiver<Arc<Control>>, open: bool, gate: Arc<Barrier>| {
        thread::spawn(move || {
            while let Ok(control) = from.recv() {
                gate.wait();
                control.report(open);
                gate.wait();
            }
        })
    };
    let threads = [
        reporter(from_a, true, Arc::clone(&gate)),
        reporter(from_b, false, Arc::clone(&gate)),
    ];
    let wrong = (0..20_000).filter(|_| {
        // A start whose output opens on its own: the two threads report for it.
        speaker.restart();
        told.lock().unwrap().clear();
        to_a.send(Arc::clone(&speaker.control)).unwrap();
        to_b.send(Arc::clone(&speaker.control)).unwrap();
        gate.wait();
        gate.wait();
        told.lock().unwrap().last().copied().unwrap_or(false) != speaker.control().open()
    });
    let wrong = wrong.count();
    drop((to_a, to_b));
    threads.into_iter().for_each(|t| t.join().unwrap());
    assert_eq!(wrong, 0, "rounds whose last tell is not the state");
}

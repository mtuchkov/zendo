use super::{Arc, Cmd, Control, Music, Output, Player, State, follow, synth};
use crate::setup::config::UserConfig;

// LOFI-11: without the setting the music is on and zendo has not asked yet; `music = false` keeps
// it off.
#[test]
fn the_config_sets_the_music() {
    let fresh = Music::from_config(&UserConfig::default());
    assert!(fresh.on && !fresh.asked);
    let off = Music::from_config(&UserConfig {
        music: Some(false),
        ..Default::default()
    });
    assert!(!off.on && off.asked);
}

// LOFI-3: without an output the music is not available and does not sound.
#[test]
fn no_output_means_not_available() {
    let mut m = Music::default();
    let mut asks = Vec::new();
    m.start(Output::Missing, &mut asks);
    assert_eq!(m.state(), State::Unavailable);
    m.set(true, &mut asks);
    assert!(!m.sounds());
}

// LOFI-8, LOFI-15: the music sounds while it is on and the terminal has the focus.
#[test]
fn the_music_follows_the_setting_and_the_focus() {
    let mut m = Music::default();
    let mut asks = Vec::new();
    m.start(Output::Test, &mut asks);
    assert_eq!((m.state(), m.sounds()), (State::Plays, true));
    m.focus(false, &mut asks);
    assert_eq!((m.state(), m.sounds()), (State::Plays, false));
    m.focus(true, &mut asks);
    m.set(false, &mut asks);
    assert_eq!((m.state(), m.sounds()), (State::Stopped, false));
}

// LOFI-13: a chime goes to the music only while it sounds.
#[test]
fn a_chime_goes_to_the_music_only_while_it_sounds() {
    let mut m = Music::default();
    let mut asks = Vec::new();
    m.start(Output::Test, &mut asks);
    assert!(m.chime(&mut asks));
    m.set(false, &mut asks);
    assert!(!m.chime(&mut asks));
    assert_eq!(m.chimes(), 1);
}

// LOFI-4, LOFI-13: the audio thread takes the commands of the control before each block.
#[test]
fn the_synth_follows_the_control() {
    let mut m = Music::default();
    let mut asks = Vec::new();
    m.start(Output::Test, &mut asks);
    m.chime(&mut asks);
    // The runtime gives what the model asked to the player.
    let mut player = Player::default();
    asks.into_iter().for_each(|ask| player.ask(ask));
    assert!(player.control().open(), "the output of a test plays");
    assert!(player.control().playing());
    let mut s = synth::Synth::new(8000, 1);
    let mut seen = 0;
    follow(player.control(), &mut s, &mut seen);
    assert_eq!(seen, 1);
    follow(player.control(), &mut s, &mut seen);
    assert_eq!(seen, 1);
}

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

// LOFI-3, ASYNC-1 (8.5): the player tells by itself when its output opens or dies, once for each
// change: the loop asks for no news.
#[test]
fn the_player_tells_each_change_of_its_output() {
    let told = Arc::new(std::sync::Mutex::new(Vec::new()));
    let heard = Arc::clone(&told);
    let mut player = Player::telling(Arc::new(move |open| heard.lock().unwrap().push(open)));
    player.ask(Cmd::Start(Output::Test));
    player.control().report(false);
    player.control().report(false);
    player.ask(Cmd::Start(Output::Missing));
    assert_eq!(
        *told.lock().unwrap(),
        [true, false],
        "open, then gone; an output that never opened tells nothing"
    );
}

/// A player whose tells go to the list that comes back.
fn told_player() -> (Player, Arc<std::sync::Mutex<Vec<bool>>>) {
    let told = Arc::new(std::sync::Mutex::new(Vec::new()));
    let heard = Arc::clone(&told);
    (
        Player::telling(Arc::new(move |open| heard.lock().unwrap().push(open))),
        told,
    )
}

// LOFI-3, ASYNC-1 (S81-49): after a new start, the output of the start before tells nothing: its
// late death does not say that the music has no output while the new output plays.
#[test]
fn a_late_report_of_an_old_output_tells_nothing() {
    let (mut player, told) = told_player();
    player.ask(Cmd::Start(Output::Test));
    let old = Arc::clone(&player.control);
    player.ask(Cmd::Start(Output::Test));
    old.report(false);
    assert!(player.control().open());
    let told = told.lock().unwrap().clone();
    assert_eq!(told.last(), Some(&true), "{told:?}");
}

// LOFI-3, ASYNC-1 (S81-49): two reports at once, as the error callback of the output and the
// thread that opens it: the last tell is the state of the output, in each of many rounds.
#[test]
fn two_reports_at_once_end_with_the_tell_of_the_state() {
    let (mut player, told) = told_player();
    let gate = Arc::new(std::sync::Barrier::new(3));
    let (to_a, from_a) = std::sync::mpsc::channel::<Arc<Control>>();
    let (to_b, from_b) = std::sync::mpsc::channel::<Arc<Control>>();
    let reporter = |from: std::sync::mpsc::Receiver<Arc<Control>>,
                    open: bool,
                    gate: Arc<std::sync::Barrier>| {
        std::thread::spawn(move || {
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
        let tell = player
            .tell
            .as_ref()
            .map(|teller| (Arc::clone(teller), teller.restart()));
        player.control = Arc::new(Control {
            tell,
            ..Control::default()
        });
        told.lock().unwrap().clear();
        to_a.send(Arc::clone(&player.control)).unwrap();
        to_b.send(Arc::clone(&player.control)).unwrap();
        gate.wait();
        gate.wait();
        told.lock().unwrap().last().copied().unwrap_or(false) != player.control().open()
    });
    let wrong = wrong.count();
    drop((to_a, to_b));
    threads.into_iter().for_each(|t| t.join().unwrap());
    assert_eq!(wrong, 0, "rounds whose last tell is not the state");
}

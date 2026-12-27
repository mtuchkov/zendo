//! The pins of the model of the root (MODEL-2, ADR 0050).
use super::{
    CodeNav, Config, Facts, Focus, KeyHelp, Leaving, Look, Own, Pointer, Rekey, Responsiveness,
    SidePanels, Sound, State, SyntaxAsk, TabRun, Update, WatchLimit, attention, copies, forks,
    held, key_seq, keys, overlays, rekey, shown, status, steps, tips, wake,
};

/// A part of the model that the compiler holds as data only: it is `Sync`.
fn data_only<T: Sync>() {}

// MODEL-2 (ADR 0050): the model holds no channel, no handle and no cell. Each part of `App` but
// the docs and the agent is `Sync`, so it holds no `Cell`, `RefCell`, `OnceCell`, `Rc` or
// `Receiver` (E0277); the forbid of `disallowed_types` of the core refuses the handles that are
// `Sync` (a `File`, a `Command`, a `Child`, a `TcpStream`, a `JoinHandle`, a `Sender`). The docs and
// the agent keep rows in an `Rc`, so they have no pin, and a lock or an atomic is `Sync`: the known
// limits of ADR 0050.
#[test]
fn the_model_holds_no_handle() {
    data_only::<Config>();
    data_only::<Facts>();
    data_only::<SidePanels>();
    data_only::<Look>();
    data_only::<State>();
    data_only::<Update>();
    data_only::<KeyHelp>();
    data_only::<Focus>();
    data_only::<shown::Shown>();
    data_only::<keys::Keymap>();
    data_only::<TabRun>();
    data_only::<key_seq::KeySeq>();
    data_only::<status::Status>();
    data_only::<Responsiveness>();
    data_only::<Leaving>();
    data_only::<attention::Looked>();
    data_only::<Sound>();
    data_only::<copies::Copies>();
    data_only::<WatchLimit>();
    data_only::<SyntaxAsk>();
    data_only::<Rekey<rekey::Active>>();
    data_only::<tips::Tips>();
    data_only::<overlays::Overlays>();
    data_only::<Pointer>();
    data_only::<wake::Wakes>();
    data_only::<held::Held>();
    data_only::<steps::StepWait>();
    data_only::<Own>();
    data_only::<CodeNav>();
    data_only::<forks::pending::Waits>();
}

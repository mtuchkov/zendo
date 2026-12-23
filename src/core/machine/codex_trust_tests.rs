//! The questions of the machine alone (COMP-4).
use super::{Answer, Cmd, CodexTrust, Msg, Out, Question, Told};

/// A model with the Codex config `/codex/config.toml`; with `kept`, the file of the answers
/// `/data/answers.json`.
fn trust(kept: bool) -> CodexTrust {
    CodexTrust::of(
        Some("/codex/config.toml".into()),
        kept.then(|| "/data/answers.json".into()),
        "zendo".into(),
    )
}

fn wait(n: usize) -> Msg {
    Msg::Wait { n, prompt: None }
}

fn start(n: usize, hooks: bool) -> Out {
    Out::Start {
        n,
        prompt: None,
        hooks,
    }
}

fn check(needs_home: bool) -> Out {
    Out::Ask(Cmd::Check {
        config: "/codex/config.toml".into(),
        answers: None,
        needs_home,
    })
}

fn untrusted() -> Msg {
    Msg::Told(Told::Checked {
        trusted: false,
        state: "s".into(),
        said_no: false,
    })
}

// COMP-4, CODEXCLI-6, CMD-31: one check at a time; each start of Codex that comes while the trust
// is checked or asked for waits, and starts after the answer.
#[test]
fn every_start_waits_for_the_answer() {
    let mut t = trust(false);
    assert_eq!(t.update(wait(0)), [check(false)]);
    assert_eq!(t.update(wait(1)), [], "a check runs: no second one");
    assert_eq!(t.update(untrusted()), []);
    assert!(t.asking() && t.pending());
    assert_eq!(t.update(wait(2)), [], "the popup asks: no check");
    assert_eq!(
        t.update(Msg::Answer(Answer::No)),
        [start(0, false), start(1, false), start(2, false)]
    );
    assert!(!t.asking() && !t.pending());
}

// CODEXCLI-6: zendo does not look at the trust without a Codex config: Codex starts without the
// hooks of zendo at once.
#[test]
fn without_a_config_codex_starts_at_once() {
    let mut t = CodexTrust::of(None, None, "zendo".into());
    assert_eq!(t.update(wait(3)), [start(3, false)]);
    assert!(!t.pending());
}

// CODEXCLI-6, CMD-32: a config that trusts the hooks starts Codex with them; a no from before, or
// no Codex home, starts it without them; neither asks.
#[test]
fn a_known_answer_asks_nothing() {
    let told = [
        (
            Told::Checked {
                trusted: true,
                state: "s".into(),
                said_no: false,
            },
            true,
        ),
        (
            Told::Checked {
                trusted: false,
                state: "s".into(),
                said_no: true,
            },
            false,
        ),
        (Told::NoCodex, false),
    ];
    for (told, hooks) in told {
        let mut t = trust(false);
        t.update(wait(0));
        assert_eq!(t.update(Msg::Told(told)), [start(0, hooks)]);
        assert!(!t.pending());
    }
}

// CODEXCLI-7, CMD-33: the answer *trust* goes to the runtime as the record alone; the record that
// is done starts Codex with the hooks of zendo.
#[test]
fn trust_sends_the_record_alone() {
    let mut t = trust(true);
    t.update(wait(0));
    t.update(untrusted());
    assert_eq!(
        t.update(Msg::Answer(Answer::Trust)),
        [Out::Ask(Cmd::Record {
            config: "/codex/config.toml".into(),
            answers: Some("/data/answers.json".into()),
        })]
    );
    assert!(t.pending(), "the record runs");
    assert_eq!(
        t.update(Msg::Told(Told::Recorded { error: None })),
        [start(0, true)]
    );
}

// CODEXCLI-7, CODEXCLI-8: a record that fails shows the review of Codex with the error, and Codex
// starts without the hooks of zendo.
#[test]
fn a_failed_record_shows_the_review() {
    let mut t = trust(false);
    t.update(wait(0));
    t.update(untrusted());
    t.update(Msg::Answer(Answer::Trust));
    let out = t.update(Msg::Told(Told::Recorded {
        error: Some("denied".into()),
    }));
    assert!(
        matches!(&out[..], [Out::Review { before }, s] if before.contains("denied") && *s == start(0, false)),
        "{out:?}"
    );
}

// CODEXCLI-8, CMD-32, CMD-33: *trust in Codex* drops the mark of the question and shows the review
// of Codex; a no is kept for the state that it was about.
#[test]
fn the_answers_of_the_popup_are_kept() {
    let answered = |no| {
        Out::Ask(Cmd::Answered {
            answers: "/data/answers.json".into(),
            question: Question::Trust,
            state: "s".into(),
            no,
        })
    };
    let mut t = trust(true);
    t.update(wait(0));
    t.update(untrusted());
    assert_eq!(
        t.update(Msg::Answer(Answer::InCodex)),
        [
            answered(false),
            Out::Review {
                before: String::new()
            },
            start(0, false)
        ]
    );
    t.update(wait(1));
    t.update(untrusted());
    assert_eq!(
        t.update(Msg::Answer(Answer::No)),
        [answered(true), start(1, false)]
    );
    assert_eq!(t.update(Msg::Answer(Answer::No)), [], "no popup: no answer");
}

// CMD-31, CMD-33: the start asks about the trust only on a machine with a Codex home, and about the
// font recipe of its terminal; a yes to a recipe that does not work runs `zendo setup fonts` for
// that terminal, and a no is kept.
#[test]
fn the_questions_of_the_start() {
    let mut t = trust(false);
    let recipe = Out::Ask(Cmd::Recipe {
        answers: None,
        recipes: "/fonts.toml".into(),
        terminal: "term".into(),
    });
    let at_start = Msg::AtStart {
        trust: true,
        recipe: Some(("/fonts.toml".into(), "term".into())),
    };
    assert_eq!(t.update(at_start), [check(true), recipe]);
    let told = |works| {
        Msg::Told(Told::Recipe {
            works,
            state: "r".into(),
            said_no: false,
            terminal: "term".into(),
        })
    };
    let mut works = t.clone();
    assert_eq!(works.update(told(true)), []);
    assert!(!works.asking_recipe(), "a recipe that works asks nothing");
    t.update(told(false));
    assert!(t.asking_recipe());
    assert_eq!(
        t.update(Msg::RecipeAnswer(true)),
        [Out::Fonts {
            terminal: "term".into(),
            zendo: "zendo".into()
        }]
    );
    let mut kept = trust(true);
    kept.update(Msg::AtStart {
        trust: false,
        recipe: Some(("/fonts.toml".into(), "term".into())),
    });
    kept.update(told(false));
    assert_eq!(
        kept.update(Msg::RecipeAnswer(false)),
        [Out::Ask(Cmd::Answered {
            answers: "/data/answers.json".into(),
            question: Question::Recipe("term".into()),
            state: "r".into(),
            no: true,
        })]
    );
    assert!(!kept.asking_recipe());
}

// TICKET-1, CODEXCLI-6, CMD-31: an answer that the model does not wait for changes nothing: no
// popup, no start, and a check that runs stays the one that runs.
#[test]
fn a_late_answer_changes_nothing() {
    let mut t = trust(false);
    let recipe = Msg::Told(Told::Recipe {
        works: false,
        state: "r".into(),
        said_no: false,
        terminal: "term".into(),
    });
    assert_eq!(t.update(recipe), []);
    assert_eq!(t.update(untrusted()), []);
    assert_eq!(
        t.update(Msg::Told(Told::Recorded {
            error: Some("e".into())
        })),
        []
    );
    assert!(!t.asking() && !t.asking_recipe() && !t.pending());
    t.update(wait(0));
    assert!(t.pending(), "the check runs");
    assert_eq!(t.update(Msg::Told(Told::NoCodex)), [start(0, false)]);
    assert_eq!(
        t.update(Msg::Told(Told::NoCodex)),
        [],
        "the answer came once"
    );
}

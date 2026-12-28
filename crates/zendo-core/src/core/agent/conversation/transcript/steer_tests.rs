//! The messages during a turn as a component (COMP-4): the threads and a message, then the threads,
//! the commands and the out-messages, with no other component.
use super::super::{Item, Msg, Out, Outgoing, Threads, update};
use super::ANSWER_WITHIN;
use crate::core::shared::ToolUse;
use crate::core::shared::agent::{
    Attachment, Priority, SteerOutcome, Steering, Way, ZendoMeta, wire_id,
};
use crate::core::times;

const K: &str = "k";

fn outgoing(text: &str) -> Outgoing {
    Outgoing {
        question: text.into(),
        text: text.into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: text.starts_with("/new"),
    }
}

/// Threads of an agent that steers as `kind`, with a turn of the thread `k` that runs.
fn running(kind: Steering) -> Threads {
    let mut th = Threads::default();
    update(&mut th, Msg::Steering(kind), times::now());
    let send = Msg::Send {
        key: K.into(),
        out: outgoing("first"),
        known: None,
    };
    update(&mut th, send, times::now());
    th
}

/// The user sends `text` the way `way` in the thread `k`.
fn ask(th: &mut Threads, text: &str, way: Way) -> Vec<Out> {
    let msg = Msg::Ask {
        key: K.into(),
        out: outgoing(text),
        way,
    };
    update(th, msg, times::now())
}

/// The number of the message `text` of the thread `k`, on the wire.
fn id_of(th: &Threads, text: &str) -> String {
    let t = &th[K];
    let n = t
        .steering()
        .map(|(o, _)| o)
        .chain(t.queue())
        .find(|o| o.question == text)
        .map(|o| o.n);
    wire_id(n.expect("the message waits"))
}

fn answer(th: &mut Threads, ticket: &str, outcome: SteerOutcome) -> Vec<Out> {
    let msg = Msg::Steered {
        key: K.into(),
        ticket: ticket.into(),
        outcome,
    };
    update(th, msg, times::now())
}

fn end(th: &mut Threads, stop: &str, held: bool) -> Vec<Out> {
    let msg = Msg::TurnEnd {
        key: K.into(),
        stop: stop.into(),
        held,
    };
    update(th, msg, times::now())
}

/// The messages that go back into the input among `outs`.
fn put_back(outs: &[Out]) -> Vec<String> {
    outs.iter()
        .find_map(|o| match o {
            Out::Queued { parts, .. } => Some(parts.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// The question that goes next among `outs`.
fn next(outs: &[Out]) -> Option<String> {
    outs.iter().find_map(|o| match o {
        Out::Ended { next, .. } => next.as_ref().map(|o| o.question.clone()),
        Out::Dispatch { out, .. } => Some(out.question.clone()),
        _ => None,
    })
}

/// The steering requests among `outs`.
fn steers(outs: &[Out]) -> Vec<(Priority, Option<ZendoMeta>, Vec<String>)> {
    outs.iter()
        .filter_map(|o| match o {
            Out::Steer {
                priority,
                zendo,
                prompt,
                ..
            } => Some((
                *priority,
                zendo.clone(),
                prompt.iter().map(|p| p.text.clone()).collect(),
            )),
            _ => None,
        })
        .collect()
}

/// What waits in the thread `k`, in order, and whether the agent holds it.
fn waiting(th: &Threads) -> Vec<(String, bool)> {
    let t = &th[K];
    let mut all: Vec<(usize, String, bool)> = t
        .steering()
        .map(|(o, agent)| (o.n, o.question.clone(), agent))
        .chain(t.queue().iter().map(|o| (o.n, o.question.clone(), false)))
        .collect();
    all.sort();
    all.into_iter().map(|(_, q, a)| (q, a)).collect()
}

/// `a` goes with `chat.send` to the adapter of zendo, which holds it.
fn held_a(th: &mut Threads) -> String {
    ask(th, "a", Way::Send);
    let id = id_of(th, "a");
    answer(th, &id, SteerOutcome::Held);
    id
}

// INTER-1, INTER-6: a message of `chat.send` during a turn goes to the adapter of zendo with its
// id at the priority "next"; it shows as `↪ next step` while the agent holds it, and at its place
// with `↪` when the agent got it.
#[test]
fn a_send_during_a_turn_goes_to_the_agent_and_waits_for_its_step() {
    let mut th = running(Steering::Hold);
    let outs = ask(&mut th, "a", Way::Send);
    let id = id_of(&th, "a");
    assert_eq!(
        steers(&outs),
        [(
            Priority::Next,
            Some(ZendoMeta::Id(id.clone())),
            vec!["a".into()]
        )]
    );
    answer(&mut th, &id, SteerOutcome::Held);
    assert_eq!(waiting(&th), [("a".into(), true)]);
    let handed = Msg::HandedOver {
        key: K.into(),
        ids: vec![id],
    };
    update(&mut th, handed, times::now());
    assert!(waiting(&th).is_empty());
    let last = th[K].items().last().cloned();
    assert!(
        matches!(&last, Some(Item::Steered(q)) if q == "a"),
        "{last:?}"
    );
}

// INTER-8, CLAUDE-78, CLAUDE-14: an agent that cannot steer gets nothing during the turn; the
// message goes as the next question when the turn ends. `chat.steer_now` keeps its text the same
// way and says why: the adapter of zendo for Claude, no adapter for another agent.
#[test]
fn a_send_without_steering_waits_for_the_end_of_the_turn() {
    for (kind, says) in [
        (Steering::NoAdapter, "adapter of zendo"),
        (Steering::Cannot, "takes no message"),
    ] {
        let mut th = running(kind);
        assert!(steers(&ask(&mut th, "a", Way::Send)).is_empty());
        assert!(steers(&ask(&mut th, "b", Way::SteerNow)).is_empty());
        let info = th[K].items().last().cloned();
        assert!(
            matches!(&info, Some(Item::Info(t)) if t.contains(says)),
            "{info:?}"
        );
        assert!(!format!("{info:?}").contains("adapter") || kind == Steering::NoAdapter);
        assert_eq!(next(&end(&mut th, "end_turn", false)).as_deref(), Some("a"));
        assert_eq!(waiting(&th), [("b".into(), false)]);
    }
}

// INTER-13, CLAUDE-82: a message that the agent did not take waits in zendo, and goes as the next
// question before the queue of `chat.send_now`.
#[test]
fn a_refused_steer_goes_as_the_next_question_before_the_queue() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "later", Way::Later);
    ask(&mut th, "a", Way::Send);
    let id = id_of(&th, "a");
    answer(&mut th, &id, SteerOutcome::Failed);
    assert_eq!(next(&end(&mut th, "end_turn", false)).as_deref(), Some("a"));
    assert_eq!(waiting(&th), [("later".into(), false)]);
}

// INTER-13, TICKET-1 (A-2 of #132): a steering request that has no answer when the turn ends holds
// the next question back; its answer "no turn runs" sends it first, and a late answer again for the
// same ticket changes nothing.
#[test]
fn a_late_steer_answer_after_the_turn_end_keeps_the_order() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "a", Way::Send);
    ask(&mut th, "later", Way::Later);
    let id = id_of(&th, "a");
    assert_eq!(next(&end(&mut th, "end_turn", false)), None, "it waits");
    let outs = answer(&mut th, &id, SteerOutcome::PromptRequired);
    assert_eq!(next(&outs).as_deref(), Some("a"));
    assert!(answer(&mut th, &id, SteerOutcome::Held).is_empty());
    assert_eq!(waiting(&th), [("later".into(), false)]);
}

// FAIL-1, TICKET-1 (B-3 of #132): a steering request with no answer within its time is overdue:
// zendo holds the message again, the next question goes, and a late answer finds nothing.
#[test]
fn an_unanswered_steer_is_held_by_zendo_after_its_time() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "a", Way::Send);
    let id = id_of(&th, "a");
    end(&mut th, "end_turn", false);
    let due = th.steer_due_at().expect("the request has its time");
    assert!(
        update(
            &mut th,
            Msg::SteerTick(due - ANSWER_WITHIN / 2),
            times::now()
        )
        .is_empty()
    );
    let outs = update(&mut th, Msg::SteerTick(due), times::now());
    assert_eq!(next(&outs).as_deref(), Some("a"));
    assert!(answer(&mut th, &id, SteerOutcome::Injected).is_empty());
    assert!(th.steer_due_at().is_none());
}

// INTER-7, CLAUDE-74: `chat.steer_now` gives the adapter of zendo, in the order sent, the id of
// each message that it holds, the text of each message that zendo holds, and the new text, as
// one urgent message; after its answer each of them is read, and none goes again.
#[test]
fn a_steer_now_carries_the_held_ids_and_the_texts_in_order() {
    let mut th = running(Steering::Hold);
    let a = held_a(&mut th);
    ask(&mut th, "b", Way::Later);
    let b = id_of(&th, "b");
    let outs = ask(&mut th, "c", Way::SteerNow);
    let c = id_of(&th, "c");
    let sequence = vec![
        (a, None),
        (b, Some("b".to_string())),
        (c.clone(), Some("c".to_string())),
    ];
    let got: Vec<_> = steers(&outs)
        .into_iter()
        .map(|(p, z, prompt)| match z {
            Some(ZendoMeta::Sequence(s)) => (
                p,
                s.into_iter()
                    .map(|(id, t)| (id, t.map(|t| t.text)))
                    .collect::<Vec<_>>(),
                prompt,
            ),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(got, [(Priority::Now, sequence, Vec::<String>::new())]);
    answer(&mut th, &tickets(&outs)[0], SteerOutcome::Injected);
    assert!(waiting(&th).is_empty());
    assert!(
        put_back(&end(&mut th, "cancelled", false)).is_empty(),
        "each once"
    );
}

// CLAUDE-74, INTER-7: a message that the adapter handed over is not sent again by
// `chat.steer_now` on an empty input: nothing waits.
#[test]
fn a_handed_over_id_is_not_sent_again() {
    let mut th = running(Steering::Hold);
    let a = held_a(&mut th);
    let handed = Msg::HandedOver {
        key: K.into(),
        ids: vec![a],
    };
    update(&mut th, handed, times::now());
    let outs = update(&mut th, Msg::SteerNow { key: K.into() }, times::now());
    assert!(steers(&outs).is_empty(), "{outs:?}");
}

// CLAUDE-80, CLAUDE-81 (A-4 of #132): Codex gets the queue and the new text as one urgent message
// with no part for the adapter of zendo; they stay unread until Codex shows a text or a step, so
// a stop before that puts them back, and a stop after it does not.
#[test]
fn a_codex_steer_now_stays_unread_until_a_step() {
    for step in [false, true] {
        let mut th = running(Steering::NextStep);
        ask(&mut th, "b", Way::Later);
        let outs = ask(&mut th, "c", Way::SteerNow);
        assert_eq!(
            steers(&outs),
            [(Priority::Now, None, vec!["b".into(), "c".into()])]
        );
        answer(&mut th, &tickets(&outs)[0], SteerOutcome::Injected);
        assert_eq!(waiting(&th), [("b".into(), true), ("c".into(), true)]);
        if step {
            let text = Msg::Text {
                key: K.into(),
                text: "ok".into(),
            };
            update(&mut th, text, times::now());
        }
        let back = put_back(&end(&mut th, "cancelled", false));
        let want: Vec<String> = if step {
            vec![]
        } else {
            vec!["b".into(), "c".into()]
        };
        assert_eq!(back, want, "step {step}");
    }
}

// CLAUDE-79: Codex gets a message of `chat.send` at once, at the priority "next", with no part
// for the adapter of zendo.
#[test]
fn codex_gets_a_send_at_once() {
    let mut th = running(Steering::NextStep);
    let outs = ask(&mut th, "a", Way::Send);
    assert_eq!(steers(&outs), [(Priority::Next, None, vec!["a".into()])]);
}

// CLAUDE-75: a stop with no report of the adapter puts back each message whose hand-over the
// adapter did not report.
#[test]
fn a_stop_without_a_report_puts_back_what_was_not_handed_over() {
    let mut th = running(Steering::Hold);
    let a = held_a(&mut th);
    ask(&mut th, "b", Way::Send);
    let b = id_of(&th, "b");
    answer(&mut th, &b, SteerOutcome::Held);
    let handed = Msg::HandedOver {
        key: K.into(),
        ids: vec![a],
    };
    update(&mut th, handed, times::now());
    assert_eq!(put_back(&end(&mut th, "cancelled", false)), ["b"]);
}

// CLAUDE-75, CLAUDE-34: a stop with the report of the adapter puts back only what it dropped, with
// the queue, in the order sent, once.
#[test]
fn a_stop_with_a_report_puts_back_only_what_the_adapter_dropped() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    ask(&mut th, "b", Way::Send);
    let b = id_of(&th, "b");
    answer(&mut th, &b, SteerOutcome::Held);
    ask(&mut th, "c", Way::Later);
    let dropped = Msg::Dropped {
        key: K.into(),
        ids: vec![b],
    };
    update(&mut th, dropped, times::now());
    assert_eq!(put_back(&end(&mut th, "cancelled", false)), ["b", "c"]);
    assert!(waiting(&th).is_empty());
}

// CLAUDE-75, INTER-13 (contract of the adapter, a turn that failed; C-2 of #132): a turn that fails
// puts back as a stop does: with no report, each message whose hand-over did not come, and the
// queue of `chat.send_now`, in the order sent; nothing goes by itself.
#[test]
fn a_failed_turn_puts_back_what_was_not_handed_over() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    ask(&mut th, "x", Way::Later);
    let outs = end(&mut th, "error", false);
    assert_eq!(put_back(&outs), ["a", "x"]);
    assert_eq!(next(&outs), None);
}

// CLAUDE-34, CLAUDE-4 (A-7 of #132): when the agent process ends, each message that it held and
// the queue go back into the input, in order.
#[test]
fn an_agent_exit_puts_back_what_it_held() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    ask(&mut th, "b", Way::Later);
    let outs = update(&mut th, Msg::Exited, times::now());
    assert_eq!(put_back(&outs), ["a", "b"]);
    assert!(th[K].busy().is_none());
}

// HANDOFF-11, CLAUDE-34 (A-1 of #132): the stop of a hand-off puts back what the agent did not
// read, and the waiting view hears of the end.
#[test]
fn a_hand_off_stop_puts_back_what_the_agent_did_not_read() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    let outs = end(&mut th, "cancelled", true);
    assert_eq!(put_back(&outs), ["a"]);
    assert!(outs.iter().any(|o| matches!(o, Out::Held(_))), "{outs:?}");
}

// HANDOFF-11: a turn that ends by itself in the waiting view leaves to the agent what it holds;
// what zendo holds goes into the input.
#[test]
fn the_end_in_the_waiting_view_leaves_what_the_agent_holds() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    ask(&mut th, "b", Way::Later);
    assert!(put_back(&end(&mut th, "end_turn", true)).is_empty());
    let taken = update(&mut th, Msg::TakeQueue(K.into()), times::now());
    assert_eq!(put_back(&taken), ["b"]);
}

// INTER-14: `up` on a message that zendo holds takes it out of the waiting messages; on a message
// that the agent holds, it leaves it there and says that it already went.
#[test]
fn up_takes_back_only_what_zendo_holds() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    ask(&mut th, "b", Way::Later);
    let back = |th: &mut Threads, text: &str| {
        let msg = Msg::TakeBack {
            key: K.into(),
            text: text.into(),
        };
        update(th, msg, times::now())
    };
    assert!(matches!(&back(&mut th, "b")[..], [Out::Withdrawn { ns, .. }] if ns.len() == 1));
    assert!(back(&mut th, "a").is_empty());
    let info = th[K].items().last().cloned();
    assert!(matches!(info, Some(Item::Info(t)) if t.contains("already went")));
    assert_eq!(waiting(&th), [("a".into(), true)]);
}

// HISTORY-10: during a turn `/new` waits in the queue whatever key sent it, and each later message
// waits behind it for the new thread.
#[test]
fn a_queued_new_takes_later_messages_behind_it() {
    let mut th = running(Steering::Hold);
    assert!(steers(&ask(&mut th, "/new x", Way::Send)).is_empty());
    assert!(steers(&ask(&mut th, "y", Way::Send)).is_empty());
    assert!(steers(&ask(&mut th, "z", Way::SteerNow)).is_empty());
    assert_eq!(
        waiting(&th),
        [
            ("/new x".into(), false),
            ("y".into(), false),
            ("z".into(), false)
        ]
    );
}

// CLAUDE-77: an answer that comes with no turn shows as an answer of its own, not in the answer
// of the turn before it.
#[test]
fn an_answer_outside_a_turn_is_a_turn_of_its_own() {
    let mut th = running(Steering::Hold);
    let text = |t: &str| Msg::Text {
        key: K.into(),
        text: t.into(),
    };
    update(&mut th, text("one"), times::now());
    end(&mut th, "end_turn", false);
    update(&mut th, text("late"), times::now());
    update(&mut th, text(" more"), times::now());
    let items = format!("{:?}", th[K].items().to_vec());
    assert!(
        items.ends_with(r#"Agent("one"), Agent("late more")]"#),
        "{items}"
    );
}

// CLAUDE-77, FORK-24 (B-4 of #132): a fork made while an answer with no turn runs shares none of
// that answer.
#[test]
fn a_fork_during_an_answer_outside_a_turn_shares_none_of_it() {
    let mut th = running(Steering::Hold);
    let text = |t: &str| Msg::Text {
        key: K.into(),
        text: t.into(),
    };
    update(&mut th, text("one"), times::now());
    end(&mut th, "end_turn", false);
    update(&mut th, text("half"), times::now());
    let share = Msg::Share {
        from: K.into(),
        to: "f".into(),
    };
    update(&mut th, share, times::now());
    let items = format!("{:?}", th["f"].items().to_vec());
    assert_eq!(items, r#"[User("first"), Agent("one")]"#);
}

// CLAUDE-34, HANDOFF-4: the end of a turn that the user stopped is a stop, also when the agent
// tells it as a normal end: what the agent did not read goes back, and nothing goes by itself.
#[test]
fn a_stop_that_the_agent_ends_as_a_normal_end_still_puts_back() {
    let mut th = running(Steering::Cannot);
    ask(&mut th, "a", Way::Send);
    ask(&mut th, "b", Way::Later);
    update(&mut th, Msg::Stopping(K.into()), times::now());
    let outs = end(&mut th, "end_turn", false);
    assert_eq!(put_back(&outs), ["a", "b"]);
    assert_eq!(next(&outs), None);
}

// HANDOFF-11, TICKET-1 (C-1 of #132): a turn that ends in the waiting view resolves a request
// with no answer at once: zendo holds its message, it goes into the input with the others, and a
// late answer or the tick sends nothing while Claude Code runs.
#[test]
fn a_held_end_resolves_a_request_with_no_answer_and_sends_nothing() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "a", Way::Send);
    let a = id_of(&th, "a");
    assert!(next(&end(&mut th, "end_turn", true)).is_none());
    let taken = update(&mut th, Msg::TakeQueue(K.into()), times::now());
    assert_eq!(put_back(&taken), ["a"]);
    assert!(answer(&mut th, &a, SteerOutcome::Held).is_empty());
    assert!(th.steer_due_at().is_none(), "nothing waits for an answer");
}

// CLAUDE-74 (C-4 of #132): the adapter of zendo held a message whose answer came after the end of
// the turn: the end handed it over, so it leaves the thread, and the queue goes on.
#[test]
fn a_late_hold_after_the_end_leaves_with_the_agent() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "a", Way::Send);
    let a = id_of(&th, "a");
    ask(&mut th, "x", Way::Later);
    assert!(next(&end(&mut th, "end_turn", false)).is_none());
    assert_eq!(
        next(&answer(&mut th, &a, SteerOutcome::Held)).as_deref(),
        Some("x")
    );
    assert!(waiting(&th).is_empty());
}

// CLAUDE-82, CLAUDE-75 (C-4 of #132): the drop report of the end holds for a request that had no
// answer then: the dropped message goes as the next question, before the queue.
#[test]
fn a_dropped_request_after_the_end_goes_as_the_next_question() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "a", Way::Send);
    let a = id_of(&th, "a");
    ask(&mut th, "x", Way::Later);
    let dropped = Msg::Dropped {
        key: K.into(),
        ids: vec![a.clone()],
    };
    update(&mut th, dropped, times::now());
    end(&mut th, "end_turn", false);
    assert_eq!(
        next(&answer(&mut th, &a, SteerOutcome::Held)).as_deref(),
        Some("a")
    );
}

// INTER-13 (C-8 of #132): a question that comes while the turn ended and a request has no answer
// waits behind the message of that request.
#[test]
fn a_question_while_a_request_waits_after_the_end_waits_behind_it() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "a", Way::Send);
    let a = id_of(&th, "a");
    end(&mut th, "end_turn", false);
    assert!(next(&ask(&mut th, "q", Way::Send)).is_none(), "it waits");
    let outs = answer(&mut th, &a, SteerOutcome::PromptRequired);
    assert_eq!(next(&outs).as_deref(), Some("a"));
    assert_eq!(waiting(&th), [("q".into(), false)]);
}

// CLAUDE-34, FAIL-1 (A-7, C-3 of #132): a stop that the agent never ends puts back what the agent
// did not read when the stop time is over, as the stop of a hand-off does (HANDOFF-6).
#[test]
fn an_esc_that_the_agent_never_ends_puts_back_after_the_stop_time() {
    let mut th = running(Steering::Cannot);
    ask(&mut th, "a", Way::Send);
    update(&mut th, Msg::Stopping(K.into()), times::now());
    let due = th.steer_due_at().expect("the stop has its time");
    let outs = update(&mut th, Msg::SteerTick(due), times::now());
    assert_eq!(put_back(&outs), ["a"]);
    assert!(th[K].busy().is_none());
}

// CLAUDE-74 (C-5 of #132): a hand-over proves that the agent got the message, also after zendo
// took it back for a slow answer: the end of the turn sends it no second time.
#[test]
fn a_hand_over_after_an_overdue_answer_sends_the_message_once() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "a", Way::Send);
    let a = id_of(&th, "a");
    let due = th.steer_due_at().expect("the request has its time");
    update(&mut th, Msg::SteerTick(due), times::now());
    assert_eq!(waiting(&th), [("a".into(), false)], "zendo holds it again");
    let handed = Msg::HandedOver {
        key: K.into(),
        ids: vec![a],
    };
    update(&mut th, handed, times::now());
    assert!(waiting(&th).is_empty());
    assert_eq!(next(&end(&mut th, "end_turn", false)), None);
}

/// The tickets of the steering requests among `outs`.
fn tickets(outs: &[Out]) -> Vec<String> {
    outs.iter()
        .filter_map(|o| match o {
            Out::Steer { ticket, .. } => Some(ticket.clone()),
            _ => None,
        })
        .collect()
}

// TICKET-1, CLAUDE-74 (C-7 of #132): each steering request has a ticket of its own: a ctrl-s on an
// empty input while a message of `chat.send` has no answer yet does not take its ticket, so the
// answer of that request does not change the state of the ctrl-s.
#[test]
fn each_steering_request_has_a_ticket_of_its_own() {
    let mut th = running(Steering::Hold);
    let first = tickets(&ask(&mut th, "a", Way::Send));
    let urgent = tickets(&update(
        &mut th,
        Msg::SteerNow { key: K.into() },
        times::now(),
    ));
    assert_eq!((first.len(), urgent.len()), (1, 1));
    assert_ne!(first, urgent, "a ticket of its own");
    assert!(answer(&mut th, &first[0], SteerOutcome::Failed).is_empty());
    assert_eq!(
        waiting(&th),
        [("a".into(), true)],
        "the ctrl-s waits for its answer"
    );
    answer(&mut th, &urgent[0], SteerOutcome::Injected);
    assert!(waiting(&th).is_empty());
}

// CLAUDE-81 (C-10 of #132): Codex read a message when it shows a new step or a new message after
// it, not with the next part of the message that streams already.
#[test]
fn codex_reads_a_message_at_a_new_step_not_at_the_next_part() {
    let mut th = running(Steering::NextStep);
    let text = |t: &str| Msg::Text {
        key: K.into(),
        text: t.into(),
    };
    update(&mut th, text("start"), times::now());
    let outs = ask(&mut th, "a", Way::Send);
    answer(&mut th, &tickets(&outs)[0], SteerOutcome::Injected);
    update(&mut th, text(" more"), times::now());
    assert_eq!(
        waiting(&th),
        [("a".into(), true)],
        "the same message streams"
    );
    let tool = Msg::Tool {
        key: K.into(),
        tool: ToolUse {
            id: "t1".into(),
            title: "Read a".into(),
            kind: "read".into(),
            ..Default::default()
        },
    };
    update(&mut th, tool, times::now());
    assert!(waiting(&th).is_empty(), "a new step");
}

// INTER-14 (C-6 of #132): a message that `up` took back comes back to its place when the browse of
// the history leaves it, in the order sent.
#[test]
fn a_message_that_the_history_leaves_comes_back_to_its_place() {
    let mut th = running(Steering::Cannot);
    ask(&mut th, "a", Way::Send);
    ask(&mut th, "b", Way::Later);
    let msg = |text: &str, back: bool| match back {
        true => Msg::TakeBack {
            key: K.into(),
            text: text.into(),
        },
        false => Msg::GiveBack {
            key: K.into(),
            text: text.into(),
        },
    };
    update(&mut th, msg("b", true), times::now());
    update(&mut th, msg("a", true), times::now());
    assert!(waiting(&th).is_empty());
    update(&mut th, msg("b", false), times::now());
    update(&mut th, msg("a", false), times::now());
    assert_eq!(waiting(&th), [("a".into(), false), ("b".into(), false)]);
    assert_eq!(next(&end(&mut th, "end_turn", false)).as_deref(), Some("a"));
}

/// The ids of the sequence of the first urgent request among `outs`.
fn sequence_ids(outs: &[Out]) -> Vec<String> {
    steers(outs)
        .into_iter()
        .find_map(|(_, z, _)| match z {
            Some(ZendoMeta::Sequence(s)) => Some(s.into_iter().map(|(id, _)| id).collect()),
            _ => None,
        })
        .unwrap_or_default()
}

// CLAUDE-34 (C-13, M1 of #132): a stop puts back in the order sent, also a message of the queue
// that came before a message of `chat.send`.
#[test]
fn a_stop_puts_back_in_the_order_sent_also_before_a_steer() {
    let mut th = running(Steering::Cannot);
    ask(&mut th, "x", Way::Later);
    ask(&mut th, "y", Way::Send);
    update(&mut th, Msg::Stopping(K.into()), times::now());
    assert_eq!(put_back(&end(&mut th, "end_turn", false)), ["x", "y"]);
}

// INTER-7 (C-13, M2 of #132): `chat.steer_now` keeps the order sent of the queue and of the
// messages that the adapter of zendo holds.
#[test]
fn a_steer_now_keeps_the_order_sent_of_the_queue_and_the_held_messages() {
    let mut th = running(Steering::Hold);
    ask(&mut th, "b", Way::Later);
    let b = id_of(&th, "b");
    let a = held_a(&mut th);
    let outs = ask(&mut th, "c", Way::SteerNow);
    let c = id_of(&th, "c");
    assert_eq!(sequence_ids(&outs), [b, a, c]);
}

// CLAUDE-82, CLAUDE-75 (C-13, M12 of #132): at a normal end, a message that the adapter of zendo
// dropped goes as the next question, before the queue.
#[test]
fn a_dropped_message_at_a_normal_end_goes_as_the_next_question() {
    let mut th = running(Steering::Hold);
    let a = held_a(&mut th);
    ask(&mut th, "x", Way::Later);
    let dropped = Msg::Dropped {
        key: K.into(),
        ids: vec![a],
    };
    update(&mut th, dropped, times::now());
    assert_eq!(next(&end(&mut th, "end_turn", false)).as_deref(), Some("a"));
}

// HANDOFF-6, CLAUDE-75 (C-13, M14 of #132): a stopped turn that did not end in its time puts back
// what the agent held, with no report.
#[test]
fn a_late_turn_puts_back_what_the_agent_held() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    let outs = update(&mut th, Msg::Late { key: K.into() }, times::now());
    assert_eq!(put_back(&outs), ["a"]);
}

// CLAUDE-74 (C-13, M16 of #132): an urgent request with no answer in its time leaves with the
// agent a message that the agent held before, and gives zendo the new one.
#[test]
fn an_overdue_steer_now_leaves_a_held_message_with_the_agent() {
    let mut th = running(Steering::Hold);
    held_a(&mut th);
    ask(&mut th, "c", Way::SteerNow);
    let due = th.steer_due_at().expect("the request has its time");
    update(&mut th, Msg::SteerTick(due), times::now());
    assert_eq!(waiting(&th), [("a".into(), true), ("c".into(), false)]);
}

// FORK-1, FORK-24, CLAUDE-77 (C-9 of #132): an answer that came with no turn and has ended, with no
// event for its time, is history like any other: a later fork shares it, as the fork of the agent
// session holds it.
#[test]
fn a_fork_after_an_answer_outside_a_turn_ended_shares_it() {
    let mut th = running(Steering::Hold);
    let at = times::now();
    let text = |t: &str| Msg::Text {
        key: K.into(),
        text: t.into(),
    };
    update(&mut th, text("one"), at);
    end(&mut th, "end_turn", false);
    update(&mut th, text("late"), at);
    let share = Msg::Share {
        from: K.into(),
        to: "f".into(),
    };
    let later = times::at(at.instant + ANSWER_WITHIN);
    update(&mut th, share, later);
    let items = format!("{:?}", th["f"].items().to_vec());
    assert_eq!(items, r#"[User("first"), Agent("one"), Agent("late")]"#);
}

// FORK-25: the texts that went to the agent as user messages stay the texts that a copy of the
// session may end with, also after the end of their turn: a question, a message of `chat.send`
// that the agent got, and an urgent send, which the adapter writes as one message of its texts
// joined.
#[test]
fn the_texts_that_reached_the_agent_stay_after_the_turn() {
    let mut th = running(Steering::Hold);
    let a = held_a(&mut th);
    ask(&mut th, "b", Way::Later);
    let outs = ask(&mut th, "c", Way::SteerNow);
    assert!(!steers(&outs).is_empty(), "the urgent send goes");
    answer(&mut th, &tickets(&outs)[0], SteerOutcome::Injected);
    end(&mut th, "end_turn", false);
    assert!(waiting(&th).is_empty(), "no message waits: {a}");
    let sent = th[K].sent_last();
    assert_eq!(
        sent.texts,
        ["first", "abc"],
        "the question and the urgent send; the held message went in it"
    );
}

// FORK-25 (B-14 of #454): a message of `chat.send` that the adapter of zendo holds is not in the
// agent session yet: four of them keep the question of the turn among the texts sent; at its
// hand-over a message is sent.
#[test]
fn held_messages_keep_the_question_until_their_hand_over() {
    let mut th = running(Steering::Hold);
    let ids: Vec<String> = ["a", "b", "c", "d"]
        .into_iter()
        .map(|m| {
            ask(&mut th, m, Way::Send);
            let id = id_of(&th, m);
            answer(&mut th, &id, SteerOutcome::Held);
            id
        })
        .collect();
    assert_eq!(th[K].sent_last().texts, ["first", "a", "b", "c", "d"]);
    let handed = Msg::HandedOver {
        key: K.into(),
        ids: vec![ids[0].clone()],
    };
    update(&mut th, handed, times::now());
    assert_eq!(th[K].sent_last().texts[..2], ["first", "a"]);
}

// FORK-25 (B-15 of #454): an urgent send is one text as the adapter of zendo writes it: the text of
// each message, then the link of each of its files.
#[test]
fn an_urgent_send_is_written_with_the_links_of_its_files() {
    let mut th = running(Steering::Hold);
    let with_file = Outgoing {
        attach: vec![Attachment::File("/r/x.md".into())],
        ..outgoing("a")
    };
    let msg = Msg::Ask {
        key: K.into(),
        out: with_file,
        way: Way::Later,
    };
    update(&mut th, msg, times::now());
    ask(&mut th, "b", Way::SteerNow);
    let sent = th[K].sent_last().texts;
    assert_eq!(sent[1], "a[@x.md](file:///r/x.md)b", "{sent:?}");
}

// FORK-25 (B-13 of #454): after a restart the replay joins the user messages that come one after
// the other, also the mark of a stopped turn that Claude Code wrote before the next question: the
// thread offers its replayed messages as replayed, so a copy may end inside one.
#[test]
fn a_replayed_thread_offers_its_joined_user_messages_as_replayed() {
    let mut th = Threads::default();
    for (user, text) in [
        (true, "Question: first"),
        (false, "one"),
        (true, "[Request interrupted by user for tool use]"),
        (true, "Question: second"),
    ] {
        let replay = Msg::Replay {
            key: K.into(),
            user,
            text: text.into(),
        };
        update(&mut th, replay, times::now());
    }
    let sent = th[K].sent_last();
    assert!(sent.replayed);
    assert_eq!(
        sent.texts,
        [
            "[Request interrupted by user for tool use]Question: second",
            "Question: first"
        ]
    );
}

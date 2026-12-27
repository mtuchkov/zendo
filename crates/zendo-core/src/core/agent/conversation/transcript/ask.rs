//! The question of the agent in a thread, and the steps of its turns, in the transcript
//! (docs/zendo/activity.md: ACT-4, ACT-5, ACT-11; docs/zendo/interactivity.md: INTER-2): the user
//! moves the cursor over the choices, picks, answers or cancels; a step opens or closes.
use super::{Item, Out, Thread, Threads};
use crate::core::shared::Ask;

/// What the user does with the question of the agent that waits in a thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// The cursor goes to the choice before, or after the last one to the first.
    Up,
    Down,
    /// The choice under the cursor goes in or out, in a question with many answers.
    Toggle,
    /// The own text, or else the choice under the cursor, answers the question; after the last
    /// one, the picks go to the agent.
    Answer(String),
    /// The turn stops: the question is cancelled.
    Cancel,
}

/// The question that waits in the thread `key` takes `choice`.
pub(super) fn choose(threads: &mut Threads, key: &str, choice: Choice) -> Option<Out> {
    let items = &mut threads.get_mut(key)?.items;
    items
        .change(items.last_question()?, waits, |it| {
            if let Item::Question(a) = it {
                choose_in(a, choice)
            } else {
                None
            }
        })
        .flatten()
}

/// The turn of the thread `t` ended: its open question waits no more, as no answer reaches the
/// agent after the turn (ACT-4). A question of no turn, such as one of the board, still waits.
pub(super) fn close_in_turn(t: &mut Thread) {
    let Some(at) = t.items.last_question() else {
        return;
    };
    let of_turn = |it: &Item| matches!(it, Item::Question(a) if !a.done && a.in_turn);
    t.items.change(at, of_turn, |it| {
        if let Item::Question(a) = it {
            a.done = true;
        }
    });
}

/// A question of the agent that waits for an answer.
pub(super) fn waits(it: &Item) -> bool {
    matches!(it, Item::Question(a) if !a.done)
}

/// The question `a` takes `choice`.
fn choose_in(a: &mut Ask, choice: Choice) -> Option<Out> {
    let n = a.current().map_or(0, |q| q.choices.len()).max(1);
    match choice {
        Choice::Up => a.cursor = (a.cursor + n - 1) % n,
        Choice::Down => a.cursor = (a.cursor + 1) % n,
        Choice::Toggle => toggle(a),
        Choice::Answer(own) => return answer(a, own),
        Choice::Cancel => {
            a.done = true;
            return Some(Out::Reply {
                request: a.request,
                picks: None,
            });
        }
    }
    None
}

/// `o` or a click on a step of the item `item` of the thread `key`: open or close step `step`; on
/// the line of a run, all of its steps (INTER-2).
pub(super) fn toggle_step(threads: &mut Threads, key: &str, item: usize, step: Option<usize>) {
    threads.entry(key).items.change(
        item,
        |it| matches!(it, Item::Tools { .. }),
        |it| {
            let Item::Tools { uses, .. } = it else { return };
            match step {
                Some(j) => uses
                    .iter_mut()
                    .skip(j)
                    .take(1)
                    .for_each(|u| u.open = !u.open),
                None => {
                    let open = !uses.iter().any(|u| u.open);
                    uses.iter_mut().for_each(|u| u.open = open);
                }
            }
        },
    );
}

/// The choice under the cursor goes in or out, in a question with many answers.
fn toggle(a: &mut Ask) {
    if !a.current().is_some_and(|q| q.many) {
        return;
    }
    let Some(v) = a
        .current()
        .and_then(|q| q.choices.get(a.cursor))
        .map(|(v, _)| v.clone())
    else {
        return;
    };
    let values = &mut a.picks[a.at].values;
    match values.iter().position(|x| *x == v) {
        Some(i) => drop(values.remove(i)),
        None => values.push(v),
    }
}

fn answer(a: &mut Ask, own: String) -> Option<Out> {
    let q = a.current().cloned()?;
    let pick = &mut a.picks[a.at];
    if !own.is_empty() {
        pick.own = own;
    } else if pick.values.is_empty() {
        pick.values
            .extend(q.choices.get(a.cursor).map(|(v, _)| v.clone()));
    }
    (a.at, a.cursor) = (a.at + 1, 0);
    if a.at < a.questions.len() {
        return None;
    }
    a.done = true;
    Some(Out::Reply {
        request: a.request,
        picks: Some(a.picks.clone()),
    })
}

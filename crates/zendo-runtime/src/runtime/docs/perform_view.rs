//! The commands that fill the cache of the view away from the loop: the highlight of the code of
//! a window, and the commands of the work, with the diffs of the delta pane (DOC-3, ASYNC-4).
use crate::core::shared::work_io;
use crate::core::shared::work_io::Diffed;
use crate::docs::delta;
use crate::runtime::platform::perform::Context;
use crate::text::decor;
use crate::text::decor::{Diff, DiffAsk};

/// The highlight of the code of a window into the cache of the view, away from the loop (DOC-3,
/// ASYNC-4): the parse of a run, or the asks of a frame, whose parses start and run here, one after
/// the other, as the executor starts them (the driver of the tests). A message asks for a draw when
/// the cache got something new: the answer is the number of runs that filled it with something
/// new, one message of the root (`Highlighted`) each, which `perform` builds.
pub(in crate::runtime) fn highlight(context: &Context, highlight: decor::Highlight) -> usize {
    use crate::text::decor::{Filled, Highlight, run};
    let runs = match highlight {
        Highlight::Run(id, ask) => vec![(id, ask)],
        asks => context.decor.lock().unwrap().begin(&asks),
    };
    runs.into_iter()
        .map(|(id, ask)| run(&context.decor, id, ask))
        .filter(|filled| *filled == Filled::New)
        .count()
}

/// The diff of the delta pane into the cache of the view, away from the loop (ASYNC-4, VIEW-4): the
/// message tells the model its rows and the diffs that the cache keeps, and asks for a draw
/// (VIEW-7). A diff that the cache has comes again with no work.
fn diff(context: &Context, ask: DiffAsk) -> work_io::News {
    use crate::core::shared::work_io::News;
    let lock = || context.decor.lock().unwrap();
    let diffed = |rows| Diffed {
        key: ask.key,
        path: ask.path.clone(),
        rows,
    };
    if let Some((rows, kept)) = lock().reuse_diff(ask.key) {
        return News::Diffed(Box::new(diffed(rows)), kept);
    }
    let d = delta::compute(&ask.old, &ask.new, 2);
    let rows = (!d.is_empty()).then(|| delta::rows(&d, ask.width));
    let answer = diffed(rows.as_ref().map(Vec::len));
    let kept = lock().keep_diff(
        ask.key,
        Diff {
            label: ask.label,
            added: d.added,
            removed: d.removed,
            rows,
        },
    );
    News::Diffed(Box::new(answer), kept)
}

/// A command of the work, done: the diff of the delta pane, the text of the changes of the note
/// for the chat (WORK-8), or the text of a base of the delta with what the base was (WORK-15,
/// WORK-17). The answer is the news of the work, which `perform` gives to the docs group (COMP-6).
pub(in crate::runtime) fn work(context: &Context, command: work_io::Cmd) -> work_io::News {
    use crate::core::shared::work_io::{Cmd, News};
    match command {
        Cmd::Diff(ask) => diff(context, *ask),
        Cmd::DeltaText(ask) => News::Told {
            diff: delta::unified(&ask.old, &ask.new, &ask.rel),
            label: ask.label,
        },
        Cmd::Read {
            rel,
            ticket,
            root,
            rev: Some(rev),
        } => News::Read {
            read: Box::new(super::tree_git_read::at_base(&root, &rel, &rev)),
            rel,
            ticket,
        },
        Cmd::Read {
            rel,
            ticket,
            root,
            rev: None,
        } => News::Read {
            read: Box::new(super::tree_git_read::at_head(&root, &rel)),
            rel,
            ticket,
        },
    }
}

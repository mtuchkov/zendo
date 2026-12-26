//! The kinds of the jobs of the agent (ADR 0008).
use super::RecapJob;
use crate::core::agent::background_work::meta::Meta;
use crate::core::shared::TitleJob;
use crate::core::times;

// WORK-9, WORK-12, FILES-29, WORK-13, NOTE-22, NAMES-1, FLOAT-19: only the recap of a file or of a
// worktree is a recap job; a review, a title and front matter, a name and a title of a float are
// not.
#[test]
fn only_a_recap_of_a_file_or_a_worktree_is_a_recap_job() {
    let recap = RecapJob {
        rel: "a.md".into(),
        ..RecapJob::default()
    };
    let worktree = RecapJob {
        rel: ".worktrees/3".into(),
        auto: true,
        ..RecapJob::default()
    };
    assert!(recap.is_recap() && worktree.is_recap());
    let review = RecapJob {
        review: true,
        ..recap.clone()
    };
    let meta = RecapJob {
        meta: Some(Meta {
            title: true,
            front: false,
        }),
        ..recap.clone()
    };
    let name = RecapJob {
        name: Some((0, "id".into())),
        ..RecapJob::default()
    };
    let title = RecapJob {
        title: Some(TitleJob {
            opened: times::now().local,
            old: None,
        }),
        ..RecapJob::default()
    };
    for job in [review, meta, name, title] {
        assert!(!job.is_recap(), "{job:?}");
    }
}

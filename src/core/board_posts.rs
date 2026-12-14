//! The posts of the board: their leases, and the ones that a session did not see yet, for its
//! next question (BOARD-17, BOARD-30, BOARD-31, BOARD-35).
use super::{BoardLink, Out};
use crate::board;
use crate::board::Event;

impl BoardLink {
    /// The lease of a post ends with its process, and goes on when the process runs again after a
    /// restart (BOARD-30, BOARD-31): the source told which posts have a running process.
    pub(super) fn leases(&mut self) -> Option<Out> {
        let (alive, repo) = (&self.alive, &self.repo);
        let ev: Vec<Event> = self
            .state
            .live_posts()
            .filter(|p| p.post.repo == *repo && p.post.pid.is_some())
            .filter_map(|p| {
                let id = p.post.id.clone();
                match (alive.contains(&id), p.expired()) {
                    (false, false) => Some(Event::Expired { post: id }),
                    (true, true) => Some(Event::Renewed { post: id }),
                    _ => None,
                }
            })
            .collect();
        if ev.is_empty() { None } else { self.append(ev) }
    }

    /// The posts that session `n` did not see yet, and the posts whose lease expired since it saw
    /// them, as context of its next question (BOARD-17). The source of the board beats each
    /// second for this repository: its newest heartbeat is of `now`.
    pub(super) fn posts_context(&mut self, n: usize, now: u64) -> String {
        let beat = Some(now);
        let seen = self.seen.entry(n).or_default();
        let mut lines = Vec::new();
        for p in self.state.live_posts() {
            let lease = p.lease(
                now,
                if p.post.repo == self.repo {
                    beat
                } else {
                    Some(now)
                },
            );
            let new = match seen.get(&p.post.id) {
                None => true,
                Some(expired) => !*expired && !lease.live,
            };
            if new {
                seen.insert(p.post.id.clone(), !lease.live);
                let state = if lease.live {
                    "lease live".to_string()
                } else {
                    format!(
                        "lease expired {} s ago",
                        now.saturating_sub(lease.since) / 1000
                    )
                };
                lines.push(format!(
                    "- {} · post {} · session {} of {}: {} ({state})",
                    p.post.resource, p.post.id, p.post.session, p.post.repo, p.post.text
                ));
            }
        }
        lines.extend(self.tombstones(n));
        if lines.is_empty() {
            String::new()
        } else {
            format!(
                "Board posts about shared resources of the machine:\n{}\n",
                lines.join("\n")
            )
        }
    }

    /// The posts of session `n` that another session tombstoned, once (BOARD-35).
    fn tombstones(&mut self, n: usize) -> Vec<String> {
        let seen = self.seen.entry(n).or_default();
        let mut lines = Vec::new();
        for p in self
            .state
            .history()
            .filter(|p| p.post.repo == self.repo && p.post.session == n)
        {
            let Some(board::End::Tombstone { repo, session }) = &p.end else {
                continue;
            };
            if seen
                .insert(format!("tombstone {}", p.post.id), true)
                .is_none()
            {
                lines.push(format!("- your post {} about {} was tombstoned by session {session} of {repo}: post again if you still use it", p.post.id, p.post.resource));
            }
        }
        lines
    }
}

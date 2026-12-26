//! The posts of the board: their leases, and the ones that a session did not see yet, for its
//! next question (BOARD-17, BOARD-30, BOARD-31, BOARD-35).
use super::{BoardLink, Out};
use crate::core::shared::board;
use crate::core::shared::board::Event;
use std::collections::HashMap;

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
    /// second for this repository: its newest heartbeat is of `now`. The question marks them as
    /// seen.
    pub(super) fn posts_context(&mut self, n: usize, now: u64) -> String {
        let (lines, marks) = self.unseen(n, now);
        self.seen.entry(n).or_default().extend(marks);
        context_of(&lines)
    }

    /// The text of `posts_context` with no change: a read of what the next question of session
    /// `n` carries, for a unit test of the board.
    #[cfg(test)]
    pub(in crate::core) fn unseen_posts(&self, n: usize, now: u64) -> String {
        context_of(&self.unseen(n, now).0)
    }

    /// The lines of the posts that session `n` did not see yet, with the marks that seeing them
    /// leaves: a post with whether its lease expired, a tombstone of its own post (BOARD-35).
    fn unseen(&self, n: usize, now: u64) -> (Vec<String>, Vec<(String, bool)>) {
        let beat = Some(now);
        let none = HashMap::new();
        let seen = self.seen.get(&n).unwrap_or(&none);
        let mut lines = Vec::new();
        let mut marks = Vec::new();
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
                marks.push((p.post.id.clone(), !lease.live));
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
        for p in self
            .state
            .history()
            .filter(|p| p.post.repo == self.repo && p.post.session == n)
        {
            let Some(board::End::Tombstone { repo, session }) = &p.end else {
                continue;
            };
            let mark = format!("tombstone {}", p.post.id);
            if !seen.contains_key(&mark) && marks.iter().all(|(m, _)| *m != mark) {
                marks.push((mark, true));
                lines.push(format!("- your post {} about {} was tombstoned by session {session} of {repo}: post again if you still use it", p.post.id, p.post.resource));
            }
        }
        (lines, marks)
    }
}

/// The context of a question with the lines of the posts, or none.
fn context_of(lines: &[String]) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        format!(
            "Board posts about shared resources of the machine:\n{}\n",
            lines.join("\n")
        )
    }
}

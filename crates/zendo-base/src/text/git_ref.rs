//! The names of the refs of git that the user types (FILES-93).

/// The kinds of refs that a typed name can name, in the order in which they count (FILES-93).
pub const KINDS: [&str; 3] = ["refs/heads/", "refs/remotes/", "refs/tags/"];

/// The name of a ref without its kind, as the user typed it: `refs/heads/topic` is `topic`.
pub fn short(name: &str) -> &str {
    KINDS
        .iter()
        .find_map(|kind| name.strip_prefix(kind))
        .unwrap_or(name)
}

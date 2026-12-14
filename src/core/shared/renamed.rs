//! A path after a rename or a move in zendo (TABS-14, FILES-53, B4B-223): the tabs and their
//! history, the last document of each session and the recent files follow it.

/// The path `path` after the rename of `old` to `new`, also when `old` is a folder that holds it.
pub fn renamed(path: &str, old: &str, new: &str) -> String {
    match path.strip_prefix(old) {
        Some("") => new.to_string(),
        Some(rest) if rest.starts_with('/') => format!("{new}{rest}"),
        _ => path.to_string(),
    }
}

#[cfg(test)]
#[path = "renamed_tests.rs"]
mod tests;

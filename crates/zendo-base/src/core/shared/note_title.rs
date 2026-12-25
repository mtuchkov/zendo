//! The title of a note: its title line, the text of the title, the body after it, and the text
//! with a new title (FLOAT-17, FLOAT-18, FLOAT-21). The titles of the floats ask the agent for a
//! title and put it in with these.

/// The title line of a note and its index: the first line with text, when it is `# …` or an
/// empty title, `#` (FLOAT-17).
pub fn title_line(text: &str) -> Option<(usize, &str)> {
    text.split('\n')
        .enumerate()
        .find(|(_, l)| !l.trim().is_empty())
        .filter(|(_, l)| l.trim() == "#" || l.starts_with("# "))
}

/// The title of a note: the text of its title line, when it has some.
pub fn title_of(text: &str) -> Option<&str> {
    title_line(text)
        .map(|(_, l)| l.trim().trim_start_matches('#').trim())
        .filter(|t| !t.is_empty())
}

/// The body of a note: the text after the title line, without the blank lines around it.
pub fn body_of(text: &str) -> &str {
    let body = match title_line(text) {
        Some((i, _)) => text.splitn(i + 2, '\n').nth(i + 1).unwrap_or(""),
        None => text,
    };
    body.trim()
}

/// The text with the title of the agent: in the empty title line, as the first line when the
/// text has no title line, or in place of `old` while the title is still `old`. None: the title
/// stays (FLOAT-18, FLOAT-21).
pub fn with_title(text: &str, title: &str, old: Option<&str>) -> Option<String> {
    let title = title.trim();
    let at = match (title_line(text), title_of(text)) {
        (None, _) => return Some(format!("# {title}\n\n{text}")),
        (Some((i, _)), None) => i,
        (Some((i, _)), Some(t)) if Some(t) == old && t != title => i,
        _ => return None,
    };
    let line = format!("# {title}");
    let lines: Vec<&str> = text
        .split('\n')
        .enumerate()
        .map(|(k, l)| if k == at { line.as_str() } else { l })
        .collect();
    Some(lines.join("\n"))
}

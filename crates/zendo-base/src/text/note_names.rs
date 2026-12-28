//! The names that a note takes from its text and its file name: the title, the date, the slug, and
//! the tags. No function here reads a file.
use chrono::NaiveDate;
use std::path::Path;

/// The title and the date of creation of the note `path` with the text `body`.
pub fn name_of(path: &Path, body: &str) -> (String, Option<NaiveDate>) {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let created = stem
        .get(..10)
        .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
    // Only markdown has a `# ` title; other files use their name.
    let is_md = path.extension().is_some_and(|e| e == "md");
    let title = if is_md { title_of(body) } else { None }.unwrap_or_else(|| {
        if is_md {
            strip_date(&stem).replace('-', " ")
        } else {
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        }
    });
    (title, created)
}

/// The title of a note: its first line with text after the front matter, when it is `# `
/// (NOTE-10). A front matter with no end holds the whole text, as read mode shows it.
pub fn title_of(body: &str) -> Option<String> {
    let mut lines = body.lines().peekable();
    if lines.next_if(|l| l.trim() == "---").is_some() {
        lines.by_ref().find(|l| l.trim() == "---")?;
    }
    lines
        .find(|l| !l.trim().is_empty())
        .and_then(|l| l.trim().strip_prefix("# "))
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

pub fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    out.chars()
        .take(60)
        .collect::<String>()
        .trim_end_matches('-')
        .to_string()
}

pub fn strip_date(stem: &str) -> &str {
    let b = stem.as_bytes();
    let is_date = b.len() > 11
        && b[..10].iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
        && b[10] == b'-';
    if is_date { &stem[11..] } else { stem }
}

/// Tags are `#word` tokens outside headings and code fences.
pub fn tags_in(body: &str) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    let mut fence = false;
    for line in body.lines() {
        match line_tags(line) {
            None => fence = !fence,
            Some(found) if !fence => found.into_iter().for_each(|tag| add_tag(&mut tags, tag)),
            Some(_) => {}
        }
    }
    tags
}

/// The tags of one line outside a code fence, none on a heading; no list at a line that opens or
/// closes a code fence.
pub fn line_tags(line: &str) -> Option<Vec<String>> {
    let t = line.trim_start();
    if t.starts_with("```") {
        return None;
    }
    let mut tags = Vec::new();
    if t.starts_with('#') && t.trim_start_matches('#').starts_with(' ') {
        return Some(tags);
    }
    for word in line.split(|c: char| c.is_whitespace() || c == ',' || c == '(' || c == ')') {
        if let Some(tag) = word.strip_prefix('#') {
            let tag: String = tag
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !tag.is_empty() && !tag.chars().all(|c| c.is_ascii_digit()) {
                add_tag(&mut tags, tag);
            }
        }
    }
    Some(tags)
}

/// The tag `tag` at the end of `tags`, when it is not there yet: the tags keep the order in which
/// they first come.
pub fn add_tag(tags: &mut Vec<String>, tag: String) {
    if !tags.contains(&tag) {
        tags.push(tag);
    }
}

#[cfg(test)]
#[path = "note_names_tests.rs"]
mod tests;

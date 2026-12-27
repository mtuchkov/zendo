//! The cut of lines from the text of a config: each other byte stays, also a byte order mark and a
//! line end `\r\n` (PROFILE-18, CMD-27).

/// The comment after the header `line`, as `# my work account` of `[profiles.work] # my work account`.
fn header_comment(line: &[u8]) -> Option<&[u8]> {
    let mut quote = None;
    let close = line.iter().position(|&c| {
        match (quote, c) {
            (None, b'"' | b'\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            _ => {}
        }
        quote.is_none() && c == b']'
    })?;
    let rest = line[close + 1..].trim_ascii_start();
    rest.starts_with(b"#").then_some(rest)
}

/// What a cut does with a line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Line {
    Keep,
    Gone,
    /// The header of a table that goes: only its comment stays.
    Header,
}

/// `bytes` without the lines that `gone` marks, but the comment of a header; each other byte stays,
/// also a byte order mark and a line end `\r\n`.
pub(super) fn cut(bytes: &[u8], gone: &[Line]) -> Vec<u8> {
    const BOM: &[u8] = "\u{feff}".as_bytes();
    if let Some(rest) = bytes.strip_prefix(BOM) {
        return [BOM, &cut(rest, gone)].concat();
    }
    let line = |i: usize| gone.get(i).copied().unwrap_or(Line::Keep);
    let keep: Vec<&[u8]> = bytes
        .split(|&b| b == b'\n')
        .enumerate()
        .filter_map(|(i, l)| match line(i) {
            Line::Keep => Some(l),
            Line::Gone => None,
            Line::Header => header_comment(l),
        })
        .collect();
    keep.join(&b'\n')
}

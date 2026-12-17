//! Columns and files between zendo and a language server (ADR 0037). zendo counts a column in the
//! chars of its line; a server counts it in the units of its position encoding: the bytes of UTF-8
//! or the units of UTF-16. A file is a path for zendo and a `file://` URI for the server.

#[cfg(unix)]
use std::ffi::OsString;
#[cfg(unix)]
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

/// The position encoding of a server: zendo asks for UTF-8, and a server that does not say uses
/// UTF-16, the default of the protocol.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    #[default]
    Utf16,
}

impl Encoding {
    /// The encoding of the name that the server gives in its capabilities.
    pub fn of(name: Option<&str>) -> Encoding {
        match name {
            Some("utf-8") => Encoding::Utf8,
            _ => Encoding::Utf16,
        }
    }

    /// The units of the char `c`.
    fn units(self, c: char) -> usize {
        match self {
            Encoding::Utf8 => c.len_utf8(),
            Encoding::Utf16 => c.len_utf16(),
        }
    }
}

/// The column of the server of the char column `column` of `line`; a column beyond the end of the
/// line is its end.
pub fn to_server(line: &str, column: usize, encoding: Encoding) -> u32 {
    let units: usize = line.chars().take(column).map(|c| encoding.units(c)).sum();
    u32::try_from(units).unwrap_or(u32::MAX)
}

/// The char column of the column `units` of the server in `line`: a column inside a char is the
/// start of the char, and a column beyond the end of the line is its end.
pub fn from_server(line: &str, units: u32, encoding: Encoding) -> usize {
    let units = units as usize;
    let ends = line.chars().scan(0, |sum, c| {
        *sum += encoding.units(c);
        Some(*sum)
    });
    ends.take_while(|end| *end <= units).count()
}

/// The `file://` URI of the absolute path `path`: each byte that is not a letter, a digit, `/`,
/// `-`, `.`, `_` or `~` as `%XX`; a path that is no UTF-8 keeps its bytes.
pub fn uri(path: &Path) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"/-._~".contains(&b);
    let encoded: String = bytes_of(path)
        .iter()
        .map(|&b| {
            if plain(b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("file://{encoded}")
}

/// The path of a `file://` URI; none for a URI of another scheme or a broken one.
pub fn path_of(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut k = 0;
    while k < bytes.len() {
        let hex = (bytes[k] == b'%')
            .then(|| rest.get(k + 1..k + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        out.push(hex.unwrap_or(bytes[k]));
        k += if hex.is_some() { 3 } else { 1 };
    }
    (out.first() == Some(&b'/')).then(|| path_from(out))?
}

#[cfg(unix)]
fn bytes_of(path: &Path) -> Vec<u8> {
    OsStrExt::as_bytes(path.as_os_str()).to_vec()
}

#[cfg(not(unix))]
fn bytes_of(path: &Path) -> Vec<u8> {
    path.to_string_lossy().as_bytes().to_vec()
}

#[cfg(unix)]
fn path_from(bytes: Vec<u8>) -> Option<PathBuf> {
    Some(PathBuf::from(<OsString as OsStringExt>::from_vec(bytes)))
}

#[cfg(not(unix))]
fn path_from(bytes: Vec<u8>) -> Option<PathBuf> {
    String::from_utf8(bytes).ok().map(PathBuf::from)
}

#[cfg(test)]
#[path = "position_tests.rs"]
mod tests;

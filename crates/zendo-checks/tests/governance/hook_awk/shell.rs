//! The words of the commands of a shell script, as the shell reads them. The reader knows quotes,
//! `\`, comments, `$(…)`, the separators of commands and the bodies of here-documents; it runs no
//! command and expands no variable.

use std::mem;

/// A part of a word of the shell: plain text, a string in single quotes with the line where it
/// starts, or the text of a string in double quotes.
#[derive(Debug)]
pub(super) enum Part {
    Plain(String),
    Single(String, usize),
    Double(String),
}

/// The command that the reader builds: its words so far and the word that it reads.
#[derive(Default)]
struct Building {
    words: Vec<Vec<Part>>,
    word: Vec<Part>,
}

impl Building {
    fn plain(&mut self, c: char) {
        match self.word.last_mut() {
            Some(Part::Plain(text)) => text.push(c),
            _ => self.word.push(Part::Plain(c.to_string())),
        }
    }

    fn end_word(&mut self) {
        if !self.word.is_empty() {
            self.words.push(mem::take(&mut self.word));
        }
    }

    fn end(&mut self, commands: &mut Vec<Vec<Vec<Part>>>) {
        self.end_word();
        if !self.words.is_empty() {
            commands.push(mem::take(&mut self.words));
        }
    }
}

/// The reader of a script: its bytes, the place, the line, the delimiters of the here-documents
/// whose bodies start on the next line, and the commands that it has read.
struct Reader<'a> {
    s: &'a [u8],
    i: usize,
    line: usize,
    heredocs: Vec<(String, bool)>,
    found: Vec<Vec<Vec<Part>>>,
}

impl Reader<'_> {
    fn at(&self, k: usize) -> Option<u8> {
        self.s.get(self.i + k).copied()
    }

    fn text(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.s[from..self.i]).into_owned()
    }

    /// Reads the commands up to the end, or, when `nested`, up to the `)` that closes `$(`.
    fn commands(&mut self, nested: bool) {
        let mut command = Building::default();
        let mut depth = 0usize;
        while let Some(b) = self.at(0) {
            if b == b')' && nested && depth == 0 {
                self.i += 1;
                break;
            }
            depth = match b {
                b'(' => depth + 1,
                b')' => depth.saturating_sub(1),
                _ => depth,
            };
            self.token(b, &mut command);
        }
        command.end(&mut self.found);
    }

    fn token(&mut self, b: u8, command: &mut Building) {
        match (b, self.at(1)) {
            (b'\'', _) => command.word.push(self.single()),
            (b'"', _) => command.word.push(self.double()),
            (b'$', Some(b'(')) => {
                self.i += 2;
                self.commands(true);
                command.plain('$');
            }
            (b'\\', Some(b'\n')) => {
                self.i += 2;
                self.line += 1;
            }
            (b'\\', Some(c)) => {
                self.i += 2;
                command.plain(char::from(c));
            }
            (b'#', _) if command.word.is_empty() => self.skip_line(),
            (b'<', Some(b'<')) => {
                command.end_word();
                self.i += 2;
                if self.at(0) == Some(b'<') {
                    self.i += 1;
                } else {
                    self.heredoc();
                }
            }
            (b'\n', _) => {
                self.i += 1;
                self.line += 1;
                command.end(&mut self.found);
                self.skip_heredocs();
            }
            (b' ' | b'\t' | b'\r', _) => {
                self.i += 1;
                command.end_word();
            }
            (b'|' | b'&' | b';' | b'(' | b')', _) => {
                self.i += 1;
                command.end(&mut self.found);
            }
            _ => {
                self.i += 1;
                command.plain(char::from(b));
            }
        }
    }

    fn skip_line(&mut self) {
        while self.at(0).is_some_and(|b| b != b'\n') {
            self.i += 1;
        }
    }

    fn single(&mut self) -> Part {
        let line = self.line;
        self.i += 1;
        let from = self.i;
        while let Some(b) = self.at(0).filter(|&b| b != b'\'') {
            self.line += usize::from(b == b'\n');
            self.i += 1;
        }
        let text = self.text(from);
        self.i += 1;
        Part::Single(text, line)
    }

    fn double(&mut self) -> Part {
        self.i += 1;
        let mut text = String::new();
        while let Some(b) = self.at(0).filter(|&b| b != b'"') {
            let next = self.at(1);
            self.line += usize::from(b == b'\n' || (b == b'\\' && next == Some(b'\n')));
            if b == b'$' && next == Some(b'(') {
                self.i += 2;
                self.commands(true);
            } else {
                let len = if b == b'\\' { 2 } else { 1 };
                text.push_str(&String::from_utf8_lossy(
                    self.s.get(self.i..self.i + len).unwrap_or_default(),
                ));
                self.i += len;
            }
        }
        self.i += 1;
        Part::Double(text)
    }

    /// Takes the delimiter after `<<` or `<<-`; the body starts on the next line.
    fn heredoc(&mut self) {
        let tabs = self.at(0) == Some(b'-');
        self.i += usize::from(tabs);
        while self.at(0) == Some(b' ') {
            self.i += 1;
        }
        let from = self.i;
        while self.at(0).is_some_and(|b| !b" \t\r\n;|&)".contains(&b)) {
            self.i += 1;
        }
        let word = self.text(from).replace(['\'', '"', '\\'], "");
        self.heredocs.push((word, tabs));
    }

    fn skip_heredocs(&mut self) {
        for (word, tabs) in mem::take(&mut self.heredocs) {
            while self.at(0).is_some() {
                let from = self.i;
                self.skip_line();
                let line = self.text(from);
                self.i += 1;
                self.line += 1;
                let line = if tabs {
                    line.trim_start_matches('\t')
                } else {
                    &line
                };
                if line == word {
                    break;
                }
            }
        }
    }
}

/// The commands of the shell script `text`, each as its words, in the order in which they end: a
/// command in `$(…)` before the command that holds it.
pub(super) fn commands(text: &str) -> Vec<Vec<Vec<Part>>> {
    let mut reader = Reader {
        s: text.as_bytes(),
        i: 0,
        line: 1,
        heredocs: Vec::new(),
        found: Vec::new(),
    };
    reader.commands(false);
    reader.found
}

//! The expressions of `print` and `printf` in a program of awk. The reader splits the program
//! into tokens: strings, regular expressions, comments and `\` at the end of a line are no code.
//! A statement of `print` ends at `;`, `}`, a pipe `|`, a redirection `>` or `>>`, a `)` that it
//! does not open, or the end of a line that does not end with `,`, `&&` or `||`; blank lines after
//! these go on with the statement.

/// The comparisons that the expression of `print` holds only in parentheses.
const COMPARISONS: [&str; 5] = ["==", "!=", "<=", ">=", "<"];

/// The operators of two characters, read before the operators of one.
const PAIRS: [&str; 16] = [
    "==", "!=", "<=", ">=", "&&", "||", ">>", "++", "--", "+=", "-=", "*=", "/=", "%=", "^=", "**",
];

/// A token of awk: a word (a name, a keyword or a number), a string or a regular expression, an
/// operator, or the end of a line.
#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    Text,
    Op(String),
    Newline,
}

/// The reader of a program: its bytes, the place, the line, and the tokens with their lines.
struct Reader<'a> {
    s: &'a [u8],
    i: usize,
    line: usize,
    tokens: Vec<(usize, Token)>,
}

impl Reader<'_> {
    fn at(&self, k: usize) -> Option<u8> {
        self.s.get(self.i + k).copied()
    }

    fn push(&mut self, token: Token) {
        self.tokens.push((self.line, token));
    }

    fn token(&mut self, b: u8) {
        let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'.';
        match (b, self.at(1)) {
            (b'\\', Some(b'\n')) => {
                self.i += 2;
                self.line += 1;
            }
            (b'\n', _) => {
                self.push(Token::Newline);
                self.i += 1;
                self.line += 1;
            }
            (b' ' | b'\t' | b'\r', _) => self.i += 1,
            (b'#', _) => {
                while self.at(0).is_some_and(|c| c != b'\n') {
                    self.i += 1;
                }
            }
            (b'"', _) => self.quoted(b'"'),
            (b'/', _) if self.regex_may_start() => self.quoted(b'/'),
            _ if word(b) => {
                let from = self.i;
                while self.at(0).is_some_and(word) {
                    self.i += 1;
                }
                let text = String::from_utf8_lossy(&self.s[from..self.i]).into_owned();
                self.push(Token::Word(text));
            }
            _ => {
                let pair = PAIRS
                    .iter()
                    .find(|p| self.s[self.i..].starts_with(p.as_bytes()));
                let op = pair.map_or_else(|| char::from(b).to_string(), |p| p.to_string());
                self.i += pair.map_or(1, |p| p.len());
                self.push(Token::Op(op));
            }
        }
    }

    /// A `/` starts a regular expression where an operand starts, else it divides.
    fn regex_may_start(&self) -> bool {
        match self.tokens.last() {
            None | Some((_, Token::Newline)) => true,
            Some((_, Token::Op(op))) => !matches!(op.as_str(), ")" | "]" | "$"),
            Some((_, Token::Word(w))) => matches!(w.as_str(), "print" | "printf" | "return"),
            Some(_) => false,
        }
    }

    /// Skips the string or the regular expression that ends with `end`; a regular expression
    /// may hold `end` in a bracket expression.
    fn quoted(&mut self, end: u8) {
        self.push(Token::Text);
        self.i += 1;
        while let Some(b) = self.at(0) {
            self.i += 1;
            match b {
                b'\\' => self.i += 1,
                b'[' if end == b'/' => {
                    self.i += usize::from(self.at(0) == Some(b'^'));
                    self.i += usize::from(self.at(0) == Some(b']'));
                    while self.at(0).is_some_and(|c| c != b']' && c != b'\n') {
                        self.i += 1;
                    }
                }
                b'\n' => self.line += 1,
                _ if b == end => break,
                _ => {}
            }
        }
    }
}

fn tokens(code: &str) -> Vec<(usize, Token)> {
    let mut reader = Reader {
        s: code.as_bytes(),
        i: 0,
        line: 0,
        tokens: Vec::new(),
    };
    while let Some(b) = reader.at(0) {
        reader.token(b);
    }
    reader.tokens
}

/// True when the end of a line after `token` does not end the statement.
fn continues(token: &Token) -> bool {
    matches!(token, Token::Op(op) if matches!(op.as_str(), "," | "&&" | "||"))
}

/// The comparisons outside parentheses in the statement of `print` whose expression starts
/// `tokens`, each with its line.
fn in_statement(tokens: &[(usize, Token)]) -> Vec<(usize, String)> {
    let mut depth = 0usize;
    let mut found = Vec::new();
    let mut before: Option<&Token> = None;
    for (line, token) in tokens {
        match token {
            Token::Newline if !before.is_some_and(continues) => break,
            Token::Op(op) => match op.as_str() {
                "(" | "[" => depth += 1,
                ")" | "]" if depth == 0 => break,
                ")" | "]" => depth -= 1,
                ";" | "}" | "|" | ">" | ">>" if depth == 0 => break,
                op if depth == 0 && COMPARISONS.contains(&op) => {
                    found.push((*line, op.to_string()))
                }
                _ => {}
            },
            _ => {}
        }
        if *token != Token::Newline {
            before = Some(token);
        }
    }
    found
}

/// The comparisons outside parentheses in the expressions of `print` and `printf` of the
/// program `code`, each with its line, counted from 0 at the first line of `code`.
pub(super) fn bare_comparisons(code: &str) -> Vec<(usize, String)> {
    let tokens = tokens(code);
    let prints = tokens
        .iter()
        .enumerate()
        .filter(|(_, (_, t))| matches!(t, Token::Word(w) if w == "print" || w == "printf"));
    prints
        .flat_map(|(k, _)| in_statement(&tokens[k + 1..]))
        .collect()
}

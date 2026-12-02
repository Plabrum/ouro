//! The lexer: source text to tokens with INDENT/DEDENT.
//!
//! - Indentation produces `Indent`/`Dedent` from a stack of widths. Tabs in
//!   indentation are an error. Blank and comment-only lines produce nothing.
//! - Newlines inside `()`, `[]`, `{}` are ignored.
//! - Comments go to a side table, not the token stream.
//! - f-strings are lexed into literal pieces and the byte ranges of their
//!   embedded expressions; the parser lexes those with [`lex_fstring_expr`].
//! - Lexical errors are reported as diagnostics. Where a token was malformed
//!   the lexer emits a [`TokenKind::Error`] token; the parser treats it as
//!   "already reported" and never adds a second diagnostic for it.

use crate::diag::Diagnostic;
use crate::span::{FileId, Span};
use crate::syntax::ast::{Align, FormatSpec};

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Name(String),
    Int(i64),
    /// The decimal literal `9223372036854775808` (one more than the largest
    /// `int`). It is only valid directly after a unary `-`, where it spells
    /// the smallest `int`; the parser reports it anywhere else.
    IntMinMagnitude,
    Float(f64),
    Str(String),
    FStr(Vec<FStrPiece>),

    // Ouro keywords.
    Def,
    Return,
    If,
    Elif,
    Else,
    Pass,
    And,
    Or,
    Not,
    Is,
    True,
    False,
    None,
    /// `for` and `in` are legal inside comprehensions (v1).
    For,
    In,
    /// `try`, `except`, `raise` and `raises`: typed errors.
    Try,
    Except,
    Raise,
    Raises,
    /// `fn`: lambdas and function types.
    Fn,
    /// A Python keyword that Ouro reserves (`while`, `class`, ...). The
    /// parser turns it into a guiding error.
    Reserved(&'static str),

    // Punctuation and operators.
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    Arrow,
    /// `=>`, between a lambda's parameters and its body.
    FatArrow,
    Assign,
    Plus,
    Minus,
    Star,
    StarStar,
    Slash,
    SlashSlash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Pipe,
    /// `+=`, `-=`, ...: lexed specially so the parser can explain that
    /// bindings are immutable. Holds the operator text.
    AugAssign(&'static str),

    Newline,
    Indent,
    Dedent,
    Eof,
    /// A malformed token. Its diagnostic has already been reported.
    Error,
}

/// One piece of an f-string.
#[derive(Clone, Debug, PartialEq)]
pub enum FStrPiece {
    /// Literal text (escapes and `{{`/`}}` already processed) and the span of
    /// its source.
    Lit(String, Span),
    /// An embedded expression: the byte range of its source inside the
    /// braces, and its format spec, if it has a valid one.
    Expr(Span, Option<FormatSpec>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    /// The comment text including the leading `#`.
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Default)]
pub struct LexOutput {
    pub tokens: Vec<Token>,
    pub comments: Vec<Comment>,
    pub diagnostics: Vec<Diagnostic>,
    /// Source ranges that hold the fallout of an unclosed bracket: from the
    /// bracket to where the lexer gave up on it. Parse errors inside one are
    /// consequences of the missing closer.
    pub unclosed: Vec<(usize, usize)>,
}

/// Python keywords that Ouro reserves, plus a few that are Ouro keywords in
/// later milestones.
const RESERVED: &[&str] = &[
    "while", "class", "lambda", "global", "nonlocal", "finally", "del", "yield", "with", "assert",
    "break", "continue", "async", "await", "import", "from", "as",
];

fn keyword(word: &str) -> Option<TokenKind> {
    Some(match word {
        "def" => TokenKind::Def,
        "return" => TokenKind::Return,
        "if" => TokenKind::If,
        "elif" => TokenKind::Elif,
        "else" => TokenKind::Else,
        "pass" => TokenKind::Pass,
        "and" => TokenKind::And,
        "or" => TokenKind::Or,
        "not" => TokenKind::Not,
        "is" => TokenKind::Is,
        "True" => TokenKind::True,
        "False" => TokenKind::False,
        "None" => TokenKind::None,
        "for" => TokenKind::For,
        "in" => TokenKind::In,
        "try" => TokenKind::Try,
        "except" => TokenKind::Except,
        "raise" => TokenKind::Raise,
        "raises" => TokenKind::Raises,
        "fn" => TokenKind::Fn,
        _ => {
            return RESERVED
                .iter()
                .find(|&&r| r == word)
                .map(|&r| TokenKind::Reserved(r))
        }
    })
}

/// Keywords that can only start a statement or declaration. Seeing one at the
/// start of a line inside brackets means the bracket was never closed.
fn starts_statement_only(word: &str) -> bool {
    matches!(
        word,
        "def" | "return" | "pass" | "elif" | "try" | "except" | "raise"
    ) || RESERVED.contains(&word) && !matches!(word, "await" | "as")
}

/// Lex a whole file.
pub fn lex(file: FileId, src: &str) -> LexOutput {
    let mut lx = Lexer::new(file, src, 0, src.len(), Mode::File);
    lx.run();
    LexOutput {
        tokens: lx.tokens,
        comments: lx.comments,
        diagnostics: lx.diags,
        unclosed: lx.unclosed,
    }
}

/// Lex the source of an f-string's embedded expression (`span` is the range
/// inside the braces). Newlines are ignored and no indentation tokens are
/// produced. The result ends with `Eof`.
pub fn lex_fstring_expr(src: &str, span: Span) -> LexOutput {
    let mut lx = Lexer::new(span.file, src, span.start, span.end, Mode::Embedded);
    lx.run();
    LexOutput {
        tokens: lx.tokens,
        comments: Vec::new(),
        diagnostics: lx.diags,
        unclosed: Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    File,
    Embedded,
}

/// One level of the indentation stack. `alias` is a second width the block
/// accepts after a line was indented inconsistently (reported once).
#[derive(Clone, Copy)]
struct Level {
    width: usize,
    alias: Option<usize>,
}

struct Lexer<'a> {
    file: FileId,
    src: &'a str,
    pos: usize,
    end: usize,
    mode: Mode,
    tokens: Vec<Token>,
    comments: Vec<Comment>,
    diags: Vec<Diagnostic>,
    indents: Vec<Level>,
    /// Open brackets: the bracket char and its offset.
    brackets: Vec<(char, usize)>,
    /// Indentation width of the current logical line.
    line_indent: usize,
    reported_tab: bool,
    extra_tab_lines: usize,
    /// Start of the line that holds the last lexical error.
    last_error_line: Option<usize>,
    /// Set when an unclosed bracket was abandoned at a line break, to the
    /// indentation of the line that opened it: lines it swallowed (all
    /// indented deeper than that) may have an indentation that matches no
    /// block, which is a consequence of that one error and isn't reported
    /// again. Cleared by a line at or above that indentation.
    abandoned: Option<usize>,
    /// Where the first abandoned bracket opened (its `unclosed` range is
    /// stretched over every line it swallowed).
    abandoned_from: usize,
    /// Indentation width of the logical line before the current one.
    prev_indent: usize,
    /// An unclosed bracket was already reported for the brackets still open,
    /// so reporting the outer ones too would be a second error for one slip.
    unclosed_reported: bool,
    unclosed: Vec<(usize, usize)>,
}

impl<'a> Lexer<'a> {
    fn new(file: FileId, src: &'a str, start: usize, end: usize, mode: Mode) -> Lexer<'a> {
        Lexer {
            file,
            src,
            pos: start,
            end,
            mode,
            tokens: Vec::new(),
            comments: Vec::new(),
            diags: Vec::new(),
            indents: vec![Level {
                width: 0,
                alias: None,
            }],
            brackets: Vec::new(),
            line_indent: 0,
            reported_tab: false,
            extra_tab_lines: 0,
            last_error_line: None,
            abandoned: None,
            abandoned_from: 0,
            prev_indent: 0,
            unclosed_reported: false,
            unclosed: Vec::new(),
        }
    }

    fn span(&self, start: usize, end: usize) -> Span {
        Span::new(self.file, start, end)
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..self.end].chars().next()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.src[self.pos..self.end].chars().nth(n)
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn push(&mut self, kind: TokenKind, start: usize, end: usize) {
        let span = self.span(start, end);
        self.tokens.push(Token { kind, span });
    }

    fn error(&mut self, start: usize, end: usize, message: impl Into<String>) {
        let span = self.span(start, end);
        self.report(Diagnostic::error(span, message));
    }

    /// Record a diagnostic, keeping at most one per source line: a second
    /// lexical error on the same line is almost always fallout from the
    /// first (a stray quote, a missing `#`, ...).
    fn report(&mut self, diag: Diagnostic) {
        let line_start = self.src[..diag.span.start].rfind('\n').map_or(0, |i| i + 1);
        if self.last_error_line == Some(line_start) {
            return;
        }
        self.last_error_line = Some(line_start);
        self.diags.push(diag);
    }

    fn last_is_line_end(&self) -> bool {
        matches!(
            self.tokens.last().map(|t| &t.kind),
            None | Some(TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent)
        )
    }

    fn run(&mut self) {
        if self.mode == Mode::File {
            self.start_line();
        }
        while let Some(c) = self.peek() {
            let start = self.pos;
            match c {
                ' ' | '\t' | '\x0c' => {
                    self.bump();
                }
                '\r' if self.peek_at(1) == Some('\n') => {
                    self.bump();
                }
                '\n' => {
                    self.bump();
                    self.newline(start);
                }
                '#' => self.comment(),
                '\\' => {
                    self.bump();
                    self.error(
                        start,
                        self.pos,
                        "backslash line continuations aren't supported; wrap the expression in parentheses instead",
                    );
                    self.push(TokenKind::Error, start, self.pos);
                }
                '"' | '\'' => self.string(start, false),
                c if c.is_ascii_digit() => self.number(),
                '.' if self.peek_at(1).is_some_and(|d| d.is_ascii_digit()) => {
                    // `.5`: lex as a float anyway, but ask for a leading digit.
                    self.number_from_dot();
                }
                c if c == '_' || c.is_alphabetic() => self.word(),
                _ => self.punct(c),
            }
        }
        self.finish();
    }

    /// At end of input: close any brackets, end the last line, and dedent.
    fn finish(&mut self) {
        let end = self.end;
        if self.mode == Mode::Embedded {
            self.push(TokenKind::Eof, end, end);
            return;
        }
        if !self.brackets.is_empty() {
            self.report_unclosed(end);
        }
        if self.abandoned.take().is_some() {
            self.stretch_abandoned(end);
        }
        if !self.last_is_line_end() {
            self.push(TokenKind::Newline, end, end);
        }
        while self.indents.len() > 1 {
            self.indents.pop();
            self.push(TokenKind::Dedent, end, end);
        }
        self.push(TokenKind::Eof, end, end);
    }

    fn report_unclosed(&mut self, at: usize) {
        let (c, off) = self.brackets[0];
        let rest = &self.src[at..self.end];
        let reach = at + rest.len() - rest.trim_start().len();
        self.unclosed.push((off, reach));
        // A bracket cut off by an unterminated string on the same line has
        // that one error already.
        let line = self.src[..at].rfind('\n').map_or(0, |i| i + 1);
        if !self.unclosed_reported && self.last_error_line != Some(line) {
            self.error(off, off + 1, format!("`{c}` was never closed"));
        }
        self.unclosed_reported = false;
        self.brackets.clear();
        // Stops the parser where the closing bracket was expected.
        self.push(TokenKind::Error, at, at);
    }

    fn comment(&mut self) {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c == '\n' {
                break;
            }
            self.bump();
        }
        let text = self.src[start..self.pos].trim_end_matches('\r').to_string();
        let end = start + text.len();
        if self.mode == Mode::File {
            self.comments.push(Comment {
                text,
                span: self.span(start, end),
            });
        }
    }

    /// Handle a `\n` at `nl` (already consumed).
    fn newline(&mut self, nl: usize) {
        if self.mode == Mode::Embedded {
            return;
        }
        if !self.brackets.is_empty() {
            if !self.bracket_continues() {
                self.report_unclosed(nl);
                if self.abandoned.is_none() {
                    self.abandoned_from = self.unclosed.last().map_or(0, |r| r.0);
                }
                self.abandoned = Some(
                    self.abandoned
                        .map_or(self.line_indent, |a| a.min(self.line_indent)),
                );
            } else {
                return;
            }
        }
        if !self.last_is_line_end() {
            self.push(TokenKind::Newline, nl, nl + 1);
        }
        self.start_line();
    }

    /// Inside brackets at a line break: does the next non-blank line look
    /// like a continuation? It does not if it is indented no deeper than the
    /// line that opened the bracket (and does not start with a closing
    /// bracket), or if it starts with a keyword that only begins statements.
    fn bracket_continues(&self) -> bool {
        let rest = &self.src[self.pos..self.end];
        for line in rest.split('\n') {
            let body = line.trim_start_matches([' ', '\t']);
            let body = body.trim_end_matches('\r');
            if body.is_empty() || body.starts_with('#') {
                continue;
            }
            let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
            let first = body.chars().next().unwrap();
            if matches!(first, ')' | ']' | '}') {
                return true;
            }
            if indent <= self.line_indent {
                return false;
            }
            let word: String = body
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            // `if`, `for` and `else` also continue a bracketed expression
            // (`a if c else b`, a comprehension), but a line that ends in
            // `:` is a statement header.
            if matches!(word.as_str(), "if" | "for" | "else") && body.trim_end().ends_with(':') {
                return false;
            }
            return !starts_statement_only(&word);
        }
        // Only blank lines remain: let `finish` report it.
        true
    }

    /// At the start of a physical line (outside brackets): measure its
    /// indentation and emit INDENT/DEDENT tokens. Blank and comment-only lines
    /// are skipped entirely.
    fn start_line(&mut self) {
        loop {
            let line_start = self.pos;
            let mut width = 0;
            let mut tab_at = None;
            while let Some(c) = self.peek() {
                match c {
                    ' ' => width += 1,
                    '\t' => {
                        tab_at.get_or_insert(self.pos);
                        width += 4;
                    }
                    '\x0c' => {}
                    _ => break,
                }
                self.bump();
            }
            match self.peek() {
                None => return,
                Some('\n') => {
                    self.bump();
                    continue;
                }
                Some('\r') if self.peek_at(1) == Some('\n') => {
                    self.bump();
                    self.bump();
                    continue;
                }
                Some('#') => {
                    self.comment();
                    continue;
                }
                _ => {}
            }
            if let Some(tab) = tab_at {
                if !self.reported_tab {
                    self.reported_tab = true;
                    self.error(
                        tab,
                        tab + 1,
                        "tabs can't be used for indentation; indent with spaces",
                    );
                } else {
                    self.extra_tab_lines += 1;
                    let n = self.extra_tab_lines;
                    if let Some(d) = self
                        .diags
                        .iter_mut()
                        .find(|d| d.message.starts_with("tabs can't"))
                    {
                        d.notes = vec![format!(
                            "{n} more line{} in this file {} indented with tabs",
                            if n == 1 { "" } else { "s" },
                            if n == 1 { "is" } else { "are" }
                        )];
                    }
                }
            }
            self.prev_indent = self.line_indent;
            self.line_indent = width;
            self.indent_to(width, line_start);
            return;
        }
    }

    /// A line of this width is no longer inside the lines an abandoned
    /// bracket swallowed if it is not deeper than the line that opened it.
    fn leave_abandoned(&mut self, width: usize, line_start: usize) {
        if self.abandoned.is_some_and(|a| width <= a) {
            self.abandoned = None;
            self.stretch_abandoned(line_start);
        }
    }

    /// The lines an abandoned bracket swallowed, up to `end`, are in doubt
    /// like the rest of its range: errors there are its fallout.
    fn stretch_abandoned(&mut self, end: usize) {
        let from = self.abandoned_from;
        if let Some(r) = self.unclosed.iter_mut().find(|r| r.0 == from) {
            r.1 = r.1.max(end);
        }
    }

    fn indent_to(&mut self, width: usize, line_start: usize) {
        let at = self.pos;
        let fits = |level: &Level| level.width == width || level.alias == Some(width);
        let top = *self.indents.last().unwrap();
        if fits(&top) {
            self.leave_abandoned(width, line_start);
            return;
        }
        if width > top.width {
            self.indents.push(Level { width, alias: None });
            self.push(TokenKind::Indent, line_start, at);
            return;
        }
        if self.indents.iter().any(fits) {
            self.leave_abandoned(width, line_start);
            while !fits(self.indents.last().unwrap()) {
                self.indents.pop();
                self.push(TokenKind::Dedent, at, at);
            }
            return;
        }
        // The width matches no enclosing block. Treat the line as continuing
        // the innermost block it could belong to (the shallowest level deeper
        // than `width`), and let that block accept this width from now on, so
        // neither this width nor the original one is reported again.
        if self.abandoned.is_none_or(|a| width <= a) {
            self.leave_abandoned(width, line_start);
            self.error(
                line_start,
                at,
                "this line's indentation doesn't match any enclosing block",
            );
        }
        while self.indents[self.indents.len() - 2].width > width {
            self.indents.pop();
            self.push(TokenKind::Dedent, at, at);
        }
        // `width` now lies between the top level and the one below it.
        // Attach the line to whichever is nearer (the inner one on a tie, so
        // names bound above it stay visible), but never to the top level:
        // an indented line is never top-level.
        let upper = self.indents[self.indents.len() - 1].width;
        let lower = self.indents[self.indents.len() - 2].width;
        if self.indents.len() > 2 && width - lower < upper - width {
            self.indents.pop();
            self.push(TokenKind::Dedent, at, at);
        }
        self.indents.last_mut().unwrap().alias = Some(width);
    }

    fn word(&mut self) {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c == '_' || c.is_alphanumeric() {
                self.bump();
            } else {
                break;
            }
        }
        let word = &self.src[start..self.pos];
        if matches!(self.peek(), Some('"' | '\'')) {
            if word == "f" || word == "F" {
                self.string(start, true);
                return;
            }
            let lower = word.to_ascii_lowercase();
            if matches!(lower.as_str(), "r" | "b" | "u" | "rb" | "br" | "fr" | "rf") {
                let prefix = word.to_string();
                self.string(start, false);
                self.tokens.pop();
                self.error(
                    start,
                    self.pos,
                    format!(
                        "`{prefix}` string prefixes aren't supported; only `f\"...\"` strings are"
                    ),
                );
                self.push(TokenKind::Error, start, self.pos);
                return;
            }
        }
        let kind = keyword(word).unwrap_or_else(|| TokenKind::Name(word.to_string()));
        self.push(kind, start, self.pos);
    }

    fn number_from_dot(&mut self) {
        let start = self.pos;
        self.bump();
        self.digits(10);
        self.exponent();
        self.error(
            start,
            self.pos,
            "a float literal needs a digit before the `.`, as in `0.5`",
        );
        self.push(TokenKind::Error, start, self.pos);
    }

    /// Consume digits (and `_` separators) in `radix`; returns whether any
    /// digit was consumed.
    fn digits(&mut self, radix: u32) -> bool {
        let mut any = false;
        while let Some(c) = self.peek() {
            if c.is_digit(radix) {
                any = true;
            } else if c != '_' {
                break;
            }
            self.bump();
        }
        any
    }

    fn exponent(&mut self) -> bool {
        if matches!(self.peek(), Some('e' | 'E')) {
            let sign = matches!(self.peek_at(1), Some('+' | '-'));
            let digit_at = if sign { 2 } else { 1 };
            if self.peek_at(digit_at).is_some_and(|c| c.is_ascii_digit()) {
                self.bump();
                if sign {
                    self.bump();
                }
                self.digits(10);
                return true;
            }
        }
        false
    }

    fn number(&mut self) {
        let start = self.pos;
        let radix = match (self.peek(), self.peek_at(1)) {
            (Some('0'), Some('x' | 'X')) => 16,
            (Some('0'), Some('o' | 'O')) => 8,
            (Some('0'), Some('b' | 'B')) => 2,
            _ => 10,
        };
        let mut is_float = false;
        if radix != 10 {
            self.bump();
            self.bump();
            if !self.digits(radix) {
                self.error(start, self.pos, "this number literal has no digits");
                self.push(TokenKind::Error, start, self.pos);
                return;
            }
        } else {
            self.digits(10);
            if self.peek() == Some('.') && self.peek_at(1).is_some_and(|c| c.is_ascii_digit()) {
                is_float = true;
                self.bump();
                self.digits(10);
            }
            is_float |= self.exponent();
        }
        // A name glued to a number (`12abc`) is one malformed token.
        if self.peek().is_some_and(|c| c == '_' || c.is_alphanumeric()) {
            while self.peek().is_some_and(|c| c == '_' || c.is_alphanumeric()) {
                self.bump();
            }
            let text = &self.src[start..self.pos];
            self.error(start, self.pos, format!("invalid number literal `{text}`"));
            self.push(TokenKind::Error, start, self.pos);
            return;
        }
        let raw = &self.src[start..self.pos];
        if let Some(message) = literal_mistake(raw, radix, is_float) {
            let d = Diagnostic::error(self.span(start, self.pos), message);
            let d = if message == LEADING_ZEROS {
                d
            } else {
                d.with_note("a `_` in a number goes between two digits, as in `1_000`")
            };
            self.report(d);
            self.push(TokenKind::Error, start, self.pos);
            return;
        }
        let text: String = raw.chars().filter(|&c| c != '_').collect();
        if is_float {
            match text.parse::<f64>() {
                Ok(v) if v.is_finite() => self.push(TokenKind::Float(v), start, self.pos),
                _ => {
                    self.error(
                        start,
                        self.pos,
                        "this float literal is too large for a 64-bit `float`",
                    );
                    self.push(TokenKind::Error, start, self.pos);
                }
            }
            return;
        }
        let digits = if radix == 10 { &text[..] } else { &text[2..] };
        match i64::from_str_radix(digits, radix) {
            Ok(v) => self.push(TokenKind::Int(v), start, self.pos),
            Err(_) if radix == 10 && digits == "9223372036854775808" => {
                self.push(TokenKind::IntMinMagnitude, start, self.pos)
            }
            Err(_) => {
                self.report(
                    Diagnostic::error(self.span(start, self.pos), INT_TOO_LARGE)
                        .with_note(int_too_large_note()),
                );
                self.push(TokenKind::Error, start, self.pos);
            }
        }
    }

    /// Lex a string or f-string literal. `start` is where its prefix began;
    /// the lexer is at the opening quote.
    fn string(&mut self, start: usize, is_f: bool) {
        let quote = self.bump().unwrap();
        let mut pieces = Vec::new();
        let mut lit = String::new();
        let mut lit_start = self.pos;
        let mut ok = true;
        loop {
            let Some(c) = self.peek() else {
                self.unterminated(start, quote);
                ok = false;
                break;
            };
            match c {
                '\n' => {
                    self.unterminated(start, quote);
                    ok = false;
                    break;
                }
                '\r' if self.peek_at(1) == Some('\n') => {
                    self.unterminated(start, quote);
                    ok = false;
                    break;
                }
                c if c == quote => {
                    if is_f && !lit.is_empty() {
                        pieces.push(FStrPiece::Lit(
                            std::mem::take(&mut lit),
                            self.span(lit_start, self.pos),
                        ));
                    }
                    self.bump();
                    break;
                }
                '\\' => {
                    if !self.escape(&mut lit) {
                        ok = false;
                    }
                }
                '{' if is_f => {
                    if self.peek_at(1) == Some('{') {
                        self.bump();
                        self.bump();
                        lit.push('{');
                        continue;
                    }
                    if !lit.is_empty() {
                        pieces.push(FStrPiece::Lit(
                            std::mem::take(&mut lit),
                            self.span(lit_start, self.pos),
                        ));
                    }
                    match self.fstring_expr(quote) {
                        Some(Some(piece)) => pieces.push(piece),
                        Some(None) => ok = false,
                        None => {
                            ok = false;
                            // Unterminated braces: the string ends here too.
                            break;
                        }
                    }
                    lit_start = self.pos;
                }
                '}' if is_f => {
                    if self.peek_at(1) == Some('}') {
                        self.bump();
                        self.bump();
                        lit.push('}');
                        continue;
                    }
                    let at = self.pos;
                    self.bump();
                    self.error(
                        at,
                        self.pos,
                        "single `}` in an f-string; write `}}` for a literal brace",
                    );
                    ok = false;
                }
                _ => {
                    self.bump();
                    lit.push(c);
                }
            }
        }
        let end = self.pos;
        let kind = if !ok {
            TokenKind::Error
        } else if is_f {
            TokenKind::FStr(pieces)
        } else {
            TokenKind::Str(lit)
        };
        self.push(kind, start, end);
    }

    fn unterminated(&mut self, start: usize, quote: char) {
        let line_end = self.pos;
        // A bracket left open on this line is cut off by the same slip.
        if !self.brackets.is_empty() {
            self.unclosed_reported = true;
        }
        self.report(
            Diagnostic::error(
                self.span(start, line_end),
                format!("this string is missing its closing `{quote}`"),
            )
            .with_note("strings must end on the line they start"),
        );
    }

    /// Lex the placeholder `{expr}` or `{expr:spec}` of an f-string; the
    /// lexer is at `{`. Returns `None` if the braces are never closed (the
    /// string is then unterminated too), `Some(None)` if the expression was
    /// malformed but the braces were closed, and `Some(Some(piece))`
    /// otherwise. A malformed format spec is reported and dropped; the
    /// expression is still returned so it gets checked.
    fn fstring_expr(&mut self, quote: char) -> Option<Option<FStrPiece>> {
        let open = self.pos;
        self.bump();
        let expr_start = self.pos;
        let mut depth = 0usize;
        let mut nested_quote = false;
        // Where the expression ends: `:` (a spec), `!` (a conversion) or
        // `=` (the debug form), at bracket depth 0.
        let mut stop = None;
        while let Some(c) = self.peek() {
            match c {
                '\n' => break,
                c if c == quote => {
                    if self.nested_same_quote(quote) {
                        nested_quote = true;
                        continue;
                    }
                    break;
                }
                '(' | '[' | '{' => depth += 1,
                ')' | ']' => depth = depth.saturating_sub(1),
                '}' if depth == 0 => break,
                '}' => depth -= 1,
                ':' if depth == 0 => {
                    stop = Some(self.pos);
                    break;
                }
                '!' if depth == 0 && self.peek_at(1) != Some('=') => {
                    stop = Some(self.pos);
                    break;
                }
                '=' if depth == 0 && self.is_debug_equals(expr_start) => {
                    stop = Some(self.pos);
                    break;
                }
                '"' | '\'' => {
                    // A nested string using the other quote character.
                    let q = c;
                    self.bump();
                    while let Some(n) = self.peek() {
                        if n == q || n == '\n' || n == quote {
                            break;
                        }
                        if n == '\\' {
                            self.bump();
                        }
                        self.bump();
                    }
                    if self.peek() == Some(q) {
                        self.bump();
                    }
                    continue;
                }
                _ => {}
            }
            self.bump();
        }
        let expr_end = self.pos;
        if stop.is_some() {
            // The spec is literal text up to the matching `}`; a nested
            // `{...}` is kept in it (and rejected below).
            let mut depth = 0usize;
            while let Some(c) = self.peek() {
                match c {
                    '\n' => break,
                    c if c == quote => break,
                    '{' => depth += 1,
                    '}' if depth == 0 => break,
                    '}' => depth -= 1,
                    _ => {}
                }
                self.bump();
            }
        }
        if self.peek() != Some('}') {
            self.error(
                open,
                open + 1,
                "this `{` in an f-string is never closed with `}`",
            );
            // Consume the rest of the string so its closing quote isn't
            // lexed as the start of a new one.
            if self.peek() == Some(quote) {
                self.bump();
            }
            return None;
        }
        let close = self.pos;
        self.bump();
        let spec = match stop {
            Some(at) if self.src[at..].starts_with(':') => self.format_spec(at + 1, close),
            Some(at) => {
                let text = &self.src[at..close];
                if text.trim() == "=" {
                    // `{x=}`: Python's debug form.
                    let name = self.src[expr_start..at].trim();
                    let simple =
                        !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_');
                    let mut d = Diagnostic::error(
                        self.span(at, close),
                        "`=` after a name (Python's debug form) isn't supported in f-strings",
                    );
                    d = if simple {
                        d.with_note(format!("write `{name}={{{name}}}` instead"))
                    } else {
                        d.with_note("write the text out, as in `x={x}`")
                    };
                    self.report(d);
                } else {
                    // `{x!r}`: reported like any unsupported spec.
                    self.report(
                        Diagnostic::error(
                            self.span(at, close),
                            format!("unsupported format spec `{text}`"),
                        )
                        .with_note(SPEC_SUPPORTED_NOTE),
                    );
                }
                None
            }
            None => None,
        };
        if nested_quote {
            return Some(None);
        }
        if self.src[expr_start..expr_end].trim().is_empty() {
            self.error(open, self.pos, "empty `{}` in an f-string; put an expression inside, or write `{{` for a literal brace");
            return Some(None);
        }
        Some(Some(FStrPiece::Expr(self.span(expr_start, expr_end), spec)))
    }

    /// Inside an f-string's `{}` at bracket depth 0, the lexer is at `=`.
    /// Whether it is Python's debug form `{x=}` (an `=` that isn't part of
    /// `==`, `!=`, `<=` or `>=`, followed by the end of the placeholder).
    fn is_debug_equals(&self, expr_start: usize) -> bool {
        let at = self.pos;
        let before = self.src[expr_start..at].chars().next_back();
        if matches!(before, Some('=' | '!' | '<' | '>')) {
            return false;
        }
        let after = self.src[at + 1..self.end].trim_start_matches([' ', '\t']);
        matches!(after.chars().next(), Some('}' | ':' | '!'))
    }

    /// Parse the format spec `src[start..end]` (JC-002):
    /// `[<|>][0][width][,]`. Reports and returns `None` if it is malformed.
    fn format_spec(&mut self, start: usize, end: usize) -> Option<FormatSpec> {
        let text = &self.src[start..end];
        let span = self.span(start, end);
        if text.is_empty() {
            // Point at the `:`.
            self.error(start - 1, start, "empty format spec; remove the `:`");
            return None;
        }
        let unsupported = |note: Option<&str>| {
            let mut d = Diagnostic::error(span, format!("unsupported format spec `{text}`"))
                .with_note(SPEC_SUPPORTED_NOTE);
            if let Some(n) = note {
                d = d.with_note(n);
            }
            d
        };
        if text.contains(['{', '}']) {
            self.report(unsupported(Some(
                "the width must be a number written in the spec",
            )));
            return None;
        }
        let b = text.as_bytes();
        let mut i = 0;
        let align = match b.first() {
            Some(b'<') => Some(Align::Left),
            Some(b'>') => Some(Align::Right),
            _ => None,
        };
        if align.is_some() {
            i += 1;
        }
        let zero = b.get(i) == Some(&b'0');
        if zero {
            i += 1;
        }
        let digits_start = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        let digits = &text[digits_start..i];
        let grouping = b.get(i) == Some(&b',');
        if grouping {
            i += 1;
        }
        let mut precision = None;
        if b.get(i) == Some(&b'.') {
            let pstart = i + 1;
            let mut j = pstart;
            while b.get(j).is_some_and(u8::is_ascii_digit) {
                j += 1;
            }
            if j > pstart && b.get(j) == Some(&b'f') && j + 1 == b.len() {
                match text[pstart..j].parse::<u32>() {
                    Ok(n) if n <= 100 => precision = Some(n),
                    _ => {
                        self.report(Diagnostic::error(
                            span,
                            format!(
                                "precision `.{}f` is too large; the most Ouro allows is 100",
                                text[pstart..j].trim_start_matches('0')
                            ),
                        ));
                        return None;
                    }
                }
                i = b.len();
            }
        }
        if i != b.len() || digits.starts_with('0') {
            self.report(unsupported(None));
            return None;
        }
        if zero && (align.is_some() || grouping || digits.is_empty()) {
            self.report(Diagnostic::error(
                span,
                "`0` (zero-padding) needs a width and can't be combined with `<`, `>` or `,`",
            ));
            return None;
        }
        let width = if digits.is_empty() {
            None
        } else {
            match digits.parse::<i64>() {
                Ok(w) => Some(w),
                Err(_) => {
                    self.report(
                        Diagnostic::error(
                            span,
                            "this format spec width is too large for a 64-bit `int`",
                        )
                        .with_note(int_too_large_note()),
                    );
                    return None;
                }
            }
        };
        Some(FormatSpec {
            align,
            zero,
            width,
            grouping,
            precision,
            span,
        })
    }

    /// Inside an f-string's `{}`, the lexer is at the f-string's own quote.
    /// If the rest of the line reads like a nested string using that quote
    /// (`f"{"a"}"`: a matching quote follows, and a `}` after it), report
    /// it, skip the nested string, and return true. Otherwise the f-string
    /// really ends here (`f"{x"`), and nothing is consumed.
    fn nested_same_quote(&mut self, quote: char) -> bool {
        let at = self.pos;
        let line_end = self.src[at..]
            .find('\n')
            .map_or(self.end, |n| (at + n).min(self.end));
        let rest = &self.src[at + 1..line_end];
        let Some(close) = rest.find(quote) else {
            return false;
        };
        if !rest[close + 1..].contains('}') {
            return false;
        }
        let inner = &rest[..close];
        let other = if quote == '"' { '\'' } else { '"' };
        let escaped = inner.replace(other, &format!("\\{other}"));
        self.error(
            at,
            at + 1,
            format!(
                "a string inside an f-string `{{}}` can't use the same quote as the f-string; use `{other}{escaped}{other}`"
            ),
        );
        self.pos = at + 1 + close + 1;
        true
    }

    /// Lex one escape sequence (the lexer is at `\`), appending its value.
    fn escape(&mut self, out: &mut String) -> bool {
        let start = self.pos;
        self.bump();
        let Some(c) = self.peek() else { return true };
        if c == '\n' {
            // Let the caller report the unterminated string.
            return true;
        }
        self.bump();
        let simple = match c {
            'n' => Some('\n'),
            't' => Some('\t'),
            'r' => Some('\r'),
            '0' => Some('\0'),
            'a' => Some('\x07'),
            'b' => Some('\x08'),
            'f' => Some('\x0c'),
            'v' => Some('\x0b'),
            '\\' => Some('\\'),
            '\'' => Some('\''),
            '"' => Some('"'),
            _ => None,
        };
        if let Some(v) = simple {
            out.push(v);
            return true;
        }
        let hex_len = match c {
            'x' => 2,
            'u' => 4,
            'U' => 8,
            _ => {
                self.error(start, self.pos, format!("unknown escape sequence `\\{c}`"));
                return false;
            }
        };
        let mut value = 0u32;
        for _ in 0..hex_len {
            match self.peek().and_then(|d| d.to_digit(16)) {
                Some(d) => {
                    value = value * 16 + d;
                    self.bump();
                }
                None => {
                    self.error(
                        start,
                        self.pos,
                        format!("`\\{c}` must be followed by {hex_len} hex digits"),
                    );
                    return false;
                }
            }
        }
        match char::from_u32(value) {
            Some(ch) => {
                out.push(ch);
                true
            }
            None => {
                self.error(
                    start,
                    self.pos,
                    "this escape is not a valid Unicode character",
                );
                false
            }
        }
    }

    fn punct(&mut self, c: char) {
        use TokenKind as T;
        let start = self.pos;
        let next = self.peek_at(1);
        let (kind, len) = match (c, next) {
            ('*', Some('*')) if self.peek_at(2) == Some('=') => (T::AugAssign("**="), 3),
            ('/', Some('/')) if self.peek_at(2) == Some('=') => (T::AugAssign("//="), 3),
            ('*', Some('*')) => (T::StarStar, 2),
            ('/', Some('/')) => (T::SlashSlash, 2),
            ('-', Some('>')) => (T::Arrow, 2),
            ('=', Some('=')) => (T::EqEq, 2),
            ('=', Some('>')) => (T::FatArrow, 2),
            ('!', Some('=')) => (T::NotEq, 2),
            ('<', Some('=')) => (T::LtEq, 2),
            ('>', Some('=')) => (T::GtEq, 2),
            ('+', Some('=')) => (T::AugAssign("+="), 2),
            ('-', Some('=')) => (T::AugAssign("-="), 2),
            ('*', Some('=')) => (T::AugAssign("*="), 2),
            ('/', Some('=')) => (T::AugAssign("/="), 2),
            ('%', Some('=')) => (T::AugAssign("%="), 2),
            ('|', Some('=')) => (T::AugAssign("|="), 2),
            ('(', _) => (T::LParen, 1),
            (')', _) => (T::RParen, 1),
            ('[', _) => (T::LBracket, 1),
            (']', _) => (T::RBracket, 1),
            ('{', _) => (T::LBrace, 1),
            ('}', _) => (T::RBrace, 1),
            (',', _) => (T::Comma, 1),
            (':', _) => (T::Colon, 1),
            ('.', _) => (T::Dot, 1),
            ('=', _) => (T::Assign, 1),
            ('+', _) => (T::Plus, 1),
            ('-', _) => (T::Minus, 1),
            ('*', _) => (T::Star, 1),
            ('/', _) => (T::Slash, 1),
            ('%', _) => (T::Percent, 1),
            ('<', _) => (T::Lt, 1),
            ('>', _) => (T::Gt, 1),
            ('|', _) => (T::Pipe, 1),
            _ => {
                self.bump();
                let message = match c {
                    '&' | '^' | '~' => {
                        format!("unexpected character `{c}`; Ouro has no bitwise operators")
                    }
                    '!' => "unexpected character `!`; use `not` for negation".to_string(),
                    ';' => "unexpected `;`; put each statement on its own line".to_string(),
                    _ => format!("unexpected character `{c}`"),
                };
                self.error(start, self.pos, message);
                self.push(T::Error, start, self.pos);
                return;
            }
        };
        for _ in 0..len {
            self.bump();
        }
        if self.mode == Mode::File {
            match kind {
                T::LParen | T::LBracket | T::LBrace => self.brackets.push((c, start)),
                T::RParen | T::RBracket | T::RBrace => {
                    let want = match c {
                        ')' => '(',
                        ']' => '[',
                        _ => '{',
                    };
                    // A closer that matches an outer bracket means the inner
                    // ones were never closed: say so once, at the innermost.
                    if let Some(i) = self.brackets.iter().rposition(|b| b.0 == want) {
                        if i + 1 < self.brackets.len() {
                            let (open, off) = self.brackets[i + 1];
                            self.error(off, off + 1, format!("`{open}` was never closed"));
                            self.unclosed.push((off, self.pos));
                            self.push(T::Error, start, start);
                            self.brackets.truncate(i + 1);
                            self.unclosed_reported = true;
                        }
                    }
                    match self.brackets.pop() {
                        None => {
                            // After a dangling `,` this is the tail of a
                            // multi-line list whose opening line was edited;
                            // that line already has the error.
                            let mut real = self
                                .tokens
                                .iter()
                                .rev()
                                .map(|t| &t.kind)
                                .filter(|k| !matches!(k, T::Dedent | T::Indent));
                            let first_on_line = real.next() == Some(&T::Newline);
                            let orphan_tail = first_on_line
                                && (real.next() == Some(&T::Comma)
                                    || self.prev_indent > self.line_indent);
                            if !orphan_tail {
                                self.error(start, self.pos, format!("unmatched `{c}`"));
                            }
                            self.push(T::Error, start, self.pos);
                            return;
                        }
                        Some((open, off)) if open != want => {
                            self.report(
                                Diagnostic::error(
                                    self.span(start, self.pos),
                                    format!("`{c}` doesn't match the `{open}` it closes"),
                                )
                                .with_label(self.span(off, off + 1), "opened here"),
                            );
                            self.push(T::Error, start, self.pos);
                            return;
                        }
                        Some(_) => {
                            if self.brackets.is_empty() {
                                self.unclosed_reported = false;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        self.push(kind, start, self.pos);
    }
}

/// The message for an integer literal that doesn't fit in an `int`.
pub(crate) const INT_TOO_LARGE: &str = "this integer literal is too large for a 64-bit `int`";

const LEADING_ZEROS: &str = "leading zeros in decimal integer literals are not permitted; use an 0o prefix for octal integers";

/// What is wrong with the number literal `raw` (in `radix`, already lexed
/// as one token), by Python's rules: a `_` must sit between two digits (or
/// right after a `0x`/`0o`/`0b` prefix), and a decimal integer other than
/// zero can't start with `0`.
fn literal_mistake(raw: &str, radix: u32, is_float: bool) -> Option<&'static str> {
    let b = raw.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c != b'_' {
            continue;
        }
        let digit = |j: usize| b.get(j).is_some_and(|&d| (d as char).is_digit(radix));
        let after_prefix = radix != 10 && i == 2;
        if !(i > 0 && (digit(i - 1) || after_prefix) && digit(i + 1)) {
            return Some(match radix {
                16 => "invalid hexadecimal literal",
                8 => "invalid octal literal",
                2 => "invalid binary literal",
                _ => "invalid decimal literal",
            });
        }
    }
    if radix == 10 && !is_float && b[0] == b'0' && b.iter().any(|&c| matches!(c, b'1'..=b'9')) {
        return Some(LEADING_ZEROS);
    }
    None
}

/// The note on every "unsupported format spec" error.
const SPEC_SUPPORTED_NOTE: &str = "Ouro supports `<` or `>`, a width, `0` for zero-padding, `,` for thousands, and `.Nf` for floats (e.g. `{x:>8.2f}`)";

pub(crate) fn int_too_large_note() -> String {
    format!("the largest `int` is {}", i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use TokenKind as T;

    fn kinds(src: &str) -> Vec<TokenKind> {
        let out = lex(FileId(0), src);
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        out.tokens.into_iter().map(|t| t.kind).collect()
    }

    fn name(s: &str) -> TokenKind {
        T::Name(s.to_string())
    }

    #[test]
    fn lambda_tokens() {
        assert_eq!(
            kinds("fn(x) => x\n"),
            vec![
                T::Fn,
                T::LParen,
                name("x"),
                T::RParen,
                T::FatArrow,
                name("x"),
                T::Newline,
                T::Eof
            ]
        );
        // `==` and `->` are unaffected.
        assert_eq!(kinds("a == b -> c\n")[1..4], [T::EqEq, name("b"), T::Arrow]);
    }

    #[test]
    fn indent_dedent() {
        let src = "def f() -> int:\n    if x:\n        return 1\n    return 2\n";
        assert_eq!(
            kinds(src),
            vec![
                T::Def,
                name("f"),
                T::LParen,
                T::RParen,
                T::Arrow,
                name("int"),
                T::Colon,
                T::Newline,
                T::Indent,
                T::If,
                name("x"),
                T::Colon,
                T::Newline,
                T::Indent,
                T::Return,
                T::Int(1),
                T::Newline,
                T::Dedent,
                T::Return,
                T::Int(2),
                T::Newline,
                T::Dedent,
                T::Eof,
            ]
        );
    }

    #[test]
    fn dedents_at_eof_without_trailing_newline() {
        assert_eq!(
            kinds("def f() -> None:\n    pass"),
            vec![
                T::Def,
                name("f"),
                T::LParen,
                T::RParen,
                T::Arrow,
                T::None,
                T::Colon,
                T::Newline,
                T::Indent,
                T::Pass,
                T::Newline,
                T::Dedent,
                T::Eof,
            ]
        );
    }

    #[test]
    fn blank_and_comment_lines_produce_nothing() {
        let src = "# top\n\ndef f() -> None:\n\n    # inside\n    pass  # trailing\n\n";
        let out = lex(FileId(0), src);
        let ks: Vec<_> = out.tokens.iter().map(|t| t.kind.clone()).collect();
        assert_eq!(
            ks,
            vec![
                T::Def,
                name("f"),
                T::LParen,
                T::RParen,
                T::Arrow,
                T::None,
                T::Colon,
                T::Newline,
                T::Indent,
                T::Pass,
                T::Newline,
                T::Dedent,
                T::Eof,
            ]
        );
        let texts: Vec<_> = out.comments.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(texts, vec!["# top", "# inside", "# trailing"]);
        assert_eq!(
            &src[out.comments[2].span.start..out.comments[2].span.end],
            "# trailing"
        );
    }

    #[test]
    fn newlines_ignored_in_brackets() {
        let src = "x = f(\n    1,\n    2,\n)\ny = 3\n";
        assert_eq!(
            kinds(src),
            vec![
                name("x"),
                T::Assign,
                name("f"),
                T::LParen,
                T::Int(1),
                T::Comma,
                T::Int(2),
                T::Comma,
                T::RParen,
                T::Newline,
                name("y"),
                T::Assign,
                T::Int(3),
                T::Newline,
                T::Eof,
            ]
        );
    }

    #[test]
    fn numbers() {
        assert_eq!(
            kinds("1_000 0x1f 0b101 0o17 1.5 2e3 1.5e-2"),
            vec![
                T::Int(1000),
                T::Int(31),
                T::Int(5),
                T::Int(15),
                T::Float(1.5),
                T::Float(2000.0),
                T::Float(0.015),
                T::Newline,
                T::Eof,
            ]
        );
        assert_eq!(kinds("9223372036854775807")[0], T::Int(i64::MAX));
        // Python accepts these.
        assert_eq!(
            kinds("0 00 0_0 0.5 007.5 0e0 0x_1f 1_000_000 1_0.0_1 1e1_0")[..10],
            [
                T::Int(0),
                T::Int(0),
                T::Int(0),
                T::Float(0.5),
                T::Float(7.5),
                T::Float(0.0),
                T::Int(31),
                T::Int(1_000_000),
                T::Float(10.01),
                T::Float(1e10),
            ]
        );
    }

    #[test]
    fn number_literal_mistakes_python_rejects() {
        for (src, msg) in [
            ("007", "leading zeros"),
            ("01", "leading zeros"),
            ("0_7", "leading zeros"),
            ("1__0", "invalid decimal literal"),
            ("1_", "invalid decimal literal"),
            ("1_.5", "invalid decimal literal"),
            ("1.5_", "invalid decimal literal"),
            ("1_e5", "invalid decimal literal"),
            ("0x__1", "invalid hexadecimal literal"),
            ("0x1_", "invalid hexadecimal literal"),
            ("0b1__0", "invalid binary literal"),
            ("0o7_", "invalid octal literal"),
        ] {
            let out = lex(FileId(0), &format!("x = {src}\n"));
            assert_eq!(out.diagnostics.len(), 1, "{src}: {:?}", out.diagnostics);
            assert!(
                out.diagnostics[0].message.starts_with(msg),
                "{src}: {}",
                out.diagnostics[0].message
            );
            assert_eq!(out.tokens[2].kind, T::Error, "{src}");
        }
    }

    #[test]
    fn int_too_large_is_an_error_token() {
        let out = lex(FileId(0), "x = 9223372036854775809\n");
        assert_eq!(out.diagnostics.len(), 1);
        assert_eq!(out.tokens[2].kind, T::Error);
        // One more than the largest `int` is left to the parser, which
        // accepts it only right after a unary minus.
        let out = lex(FileId(0), "x = 9223372036854775808\n");
        assert!(out.diagnostics.is_empty());
        assert_eq!(out.tokens[2].kind, T::IntMinMagnitude);
    }

    #[test]
    fn strings_and_escapes() {
        assert_eq!(
            kinds(r#"'a\n' "b\"c" "\x41\u00e9\t""#)[..3],
            [
                T::Str("a\n".into()),
                T::Str("b\"c".into()),
                T::Str("Aé\t".into())
            ]
        );
    }

    #[test]
    fn keywords_operators_and_reserved() {
        assert_eq!(
            kinds("a is not None and b != c or not d // e ** f\nwhile x += 1"),
            vec![
                name("a"),
                T::Is,
                T::Not,
                T::None,
                T::And,
                name("b"),
                T::NotEq,
                name("c"),
                T::Or,
                T::Not,
                name("d"),
                T::SlashSlash,
                name("e"),
                T::StarStar,
                name("f"),
                T::Newline,
                T::Reserved("while"),
                name("x"),
                T::AugAssign("+="),
                T::Int(1),
                T::Newline,
                T::Eof,
            ]
        );
    }

    #[test]
    fn fstring_pieces_and_spans() {
        let src = "f\"a {x + 1} b {{c}} {g(y)}\"";
        let out = lex(FileId(0), src);
        assert!(out.diagnostics.is_empty());
        let T::FStr(pieces) = &out.tokens[0].kind else {
            panic!("{:?}", out.tokens)
        };
        let shown: Vec<String> = pieces
            .iter()
            .map(|p| match p {
                FStrPiece::Lit(s, _) => format!("lit:{s}"),
                FStrPiece::Expr(sp, _) => format!("expr:{}", &src[sp.start..sp.end]),
            })
            .collect();
        assert_eq!(
            shown,
            vec!["lit:a ", "expr:x + 1", "lit: b {c} ", "expr:g(y)"]
        );
    }

    #[test]
    fn fstring_embedded_expression_has_file_offsets() {
        let src = "f\"{a  +  bb}\"";
        let out = lex(FileId(0), src);
        let T::FStr(pieces) = &out.tokens[0].kind else {
            panic!()
        };
        let FStrPiece::Expr(span, _) = pieces[0] else {
            panic!()
        };
        let sub = lex_fstring_expr(src, span);
        let spans: Vec<(TokenKind, usize, usize)> = sub
            .tokens
            .into_iter()
            .map(|t| (t.kind, t.span.start, t.span.end))
            .collect();
        assert_eq!(
            spans,
            vec![
                (name("a"), 3, 4),
                (T::Plus, 6, 7),
                (name("bb"), 9, 11),
                (T::Eof, 11, 11)
            ]
        );
    }

    #[test]
    fn fstring_errors() {
        for (src, msg) in [
            ("f\"{x\"\n", "never closed"),
            ("f\"}\"\n", "single `}`"),
            ("f\"{}\"\n", "empty `{}`"),
            ("f\"{x:^3}\"\n", "unsupported format spec `^3`"),
            ("f\"{\"a\"}\"\n", "use `'a'`"),
            ("f'{'a'}'\n", "use `\"a\"`"),
            ("f\"{\"it's\"} {x}\"\n", "use `'it\\'s'`"),
            ("f\"{x\" + y\n", "never closed"),
        ] {
            let out = lex(FileId(0), src);
            assert_eq!(out.diagnostics.len(), 1, "{src}: {:?}", out.diagnostics);
            assert!(
                out.diagnostics[0].message.contains(msg),
                "{src}: {}",
                out.diagnostics[0].message
            );
        }
    }

    /// The spec of the only placeholder in `src`, or the one diagnostic.
    fn spec_of(src: &str) -> Result<Option<FormatSpec>, String> {
        let out = lex(FileId(0), src);
        if let Some(d) = out.diagnostics.first() {
            assert_eq!(out.diagnostics.len(), 1, "{src}: {:?}", out.diagnostics);
            let shown = &src[d.span.start..d.span.end];
            return Err(format!("{} @{shown}", d.message));
        }
        let T::FStr(pieces) = &out.tokens[0].kind else {
            panic!("{src}: {:?}", out.tokens)
        };
        match &pieces[..] {
            [FStrPiece::Expr(_, spec)] => Ok(spec.clone()),
            _ => panic!("{src}: {pieces:?}"),
        }
    }

    #[test]
    fn format_specs_accepted() {
        let spec = |s: &str| spec_of(&format!("f\"{{x:{s}}}\"")).unwrap().unwrap();
        let shape = |s: &str| {
            let f = spec(s);
            (f.align, f.zero, f.width, f.grouping)
        };
        use Align::{Left, Right};
        assert_eq!(shape(">4"), (Some(Right), false, Some(4), false));
        assert_eq!(shape("<12"), (Some(Left), false, Some(12), false));
        assert_eq!(shape("4"), (None, false, Some(4), false));
        assert_eq!(shape("02"), (None, true, Some(2), false));
        assert_eq!(shape(","), (None, false, None, true));
        assert_eq!(shape(">12,"), (Some(Right), false, Some(12), true));
        assert_eq!(shape(">"), (Some(Right), false, None, false));
        // The span covers the spec text.
        let f = spec(">4");
        assert_eq!((f.span.start, f.span.end), (5, 7));
        // `:` inside brackets, and `!=` and `==`, are part of the expression.
        assert_eq!(spec_of("f\"{f(a, b)}\""), Ok(None));
        assert_eq!(spec_of("f\"{a != b}\""), Ok(None));
        assert_eq!(spec_of("f\"{a == b}\""), Ok(None));
        assert!(spec_of("f\"{g(x):>14}\"").unwrap().is_some());
        assert!(spec_of("f\"{'Year':>4}\"").unwrap().is_some());
    }

    #[test]
    fn format_specs_rejected() {
        let err = |s: &str| spec_of(s).unwrap_err();
        for spec in [
            "^8", "*>8", "0<5", "+", "-5", " 5", "#x", "x", "d", "s", "%", "_", "=8", ">8_", "00",
            "004", ",4", "e",
        ] {
            assert_eq!(
                err(&format!("f\"{{x:{spec}}}\"")),
                format!("unsupported format spec `{spec}` @{spec}")
            );
        }
        for spec in [".2", ".f", ".2e", ".2g", ".2%", ".2d", ".2f ", "..2f"] {
            assert!(err(&format!("f\"{{x:{spec}}}\"")).starts_with("unsupported format spec"));
        }
        assert!(err("f\"{x:.101f}\"").contains("too large"));
        let ok = |s: &str| spec_of(&format!("f\"{{x:{s}}}\"")).unwrap().unwrap();
        assert_eq!(ok(".0f").precision, Some(0));
        assert_eq!(ok(".01f").precision, Some(1));
        assert_eq!(ok(">8.100f").precision, Some(100));
        assert_eq!(ok("<9.3f").width, Some(9));
        assert_eq!(ok(">8").precision, None);
        let out = lex(FileId(0), "f\"{x:>{w}}\"");
        assert_eq!(out.diagnostics.len(), 1);
        assert!(out.diagnostics[0].notes[1].contains("written in the spec"));
        assert_eq!(err("f\"{x:}\""), "empty format spec; remove the `:` @:");
        for spec in ["0", ">05", "<05", "05,", "0,"] {
            assert!(
                err(&format!("f\"{{x:{spec}}}\"")).starts_with("`0` (zero-padding) needs a width"),
                "{spec}"
            );
        }
        assert_eq!(
            err("f\"{x:99999999999999999999}\""),
            "this format spec width is too large for a 64-bit `int` @99999999999999999999"
        );
        assert_eq!(err("f\"{x!r}\""), "unsupported format spec `!r` @!r");
        assert_eq!(
            err("f\"{x=}\""),
            "`=` after a name (Python's debug form) isn't supported in f-strings @="
        );
        assert_eq!(
            err("f\"{x = }\""),
            "`=` after a name (Python's debug form) isn't supported in f-strings @= "
        );
        assert!(err("f\"{x:>4\"").contains("never closed"));
    }

    #[test]
    fn tab_indent_reported_once() {
        let out = lex(FileId(0), "def f() -> None:\n\tx = 1\n\tpass\n");
        assert_eq!(out.diagnostics.len(), 1);
        assert_eq!(out.diagnostics[0].span.start, 17);
        assert_eq!(out.diagnostics[0].notes.len(), 1);
    }

    #[test]
    fn unclosed_bracket_stops_at_next_statement() {
        let src = "def f() -> int:\n    x = g(1,\n    return x\n";
        let out = lex(FileId(0), src);
        assert_eq!(out.diagnostics.len(), 1);
        assert_eq!(out.diagnostics[0].message, "`(` was never closed");
        let ks: Vec<_> = out.tokens.iter().map(|t| t.kind.clone()).collect();
        assert!(ks.contains(&T::Return), "{ks:?}");
    }

    #[test]
    fn mismatched_dedent_reports_once() {
        let src =
            "def f() -> None:\n    x = 1\n  y = 2\n  pass\n    z = 3\ndef g() -> None:\n    pass\n";
        let out = lex(FileId(0), src);
        assert_eq!(out.diagnostics.len(), 1, "{:?}", out.diagnostics);
        let dedents = out.tokens.iter().filter(|t| t.kind == T::Dedent).count();
        let indents = out.tokens.iter().filter(|t| t.kind == T::Indent).count();
        assert_eq!(indents, dedents);
        assert_eq!(indents, 2);
    }
}

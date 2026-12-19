//! Lexer and parser for the RISC-V backend.
//!
//! The shared ARM-oriented tokenizer does not understand RISC-V relocation
//! operators (`%hi`, `%pcrel_lo`, ...) or local label references such as `1f`,
//! and it limits numeric literals to `i64`.  This small front end therefore has
//! its own lexer.  It intentionally recognises the same broad source shape as
//! LLVM's assembler: one statement per line (or separated by `;`), labels before a
//! directive/instruction, and `#`/`//`/`/* ... */` comments.

use crate::AsmError;
use crate::target::{Extensions, RiscVTarget};

use super::ast::{
    BinaryOp, Directive, Expr, Instruction, Label, Operand, Reg, RelocKind, Statement,
    StatementKind, UnaryOp,
};
use super::fp::{parse_fp_register, parse_real_literal};
use super::vector::{is_mask_operand, parse_vector_register};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Ident(String),
    Number(i128),
    /// A floating-point literal (`1.5`, `.5`, `1e3`, `0x1.8p1`): `f64` bits.
    Real(u64),
    StringLit(Vec<u8>),
    LocalRef {
        number: u64,
        forward: bool,
    },
    Comma,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Percent,
    Colon,
    Plus,
    Minus,
    Star,
    Slash,
    ShiftLeft,
    ShiftRight,
    Amp,
    Pipe,
    Caret,
    Tilde,
    EqEq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    LogicalAnd,
    LogicalOr,
    Bang,
    Eq,
    At,
    Newline,
    Eof,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Self::Ident(name) => return write!(f, "`{name}`"),
            Self::Number(value) => return write!(f, "`{value}`"),
            Self::Real(_) => "a floating-point literal",
            Self::StringLit(_) => "a string literal",
            Self::LocalRef { .. } => "a local label reference",
            Self::Comma => "`,`",
            Self::LParen => "`(`",
            Self::RParen => "`)`",
            Self::LBracket => "`[`",
            Self::RBracket => "`]`",
            Self::LBrace => "`{`",
            Self::RBrace => "`}`",
            Self::Percent => "`%`",
            Self::Colon => "`:`",
            Self::Plus => "`+`",
            Self::Minus => "`-`",
            Self::Star => "`*`",
            Self::Slash => "`/`",
            Self::ShiftLeft => "`<<`",
            Self::ShiftRight => "`>>`",
            Self::Amp => "`&`",
            Self::Pipe => "`|`",
            Self::Caret => "`^`",
            Self::Tilde => "`~`",
            Self::EqEq => "`==`",
            Self::Ne => "`!=`",
            Self::Lt => "`<`",
            Self::Gt => "`>`",
            Self::Le => "`<=`",
            Self::Ge => "`>=`",
            Self::LogicalAnd => "`&&`",
            Self::LogicalOr => "`||`",
            Self::Bang => "`!`",
            Self::Eq => "`=`",
            Self::At => "`@`",
            Self::Newline => "end of line",
            Self::Eof => "end of input",
        };
        f.write_str(text)
    }
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    line: usize,
    column: usize,
}

pub fn parse(source: &str) -> Result<Vec<Statement>, AsmError> {
    let tokens = lex(source)?;
    Parser {
        tokens,
        pos: 0,
        expression_depth: 0,
        vector_operands: false,
        fp_operands: false,
        fence_operands: false,
    }
    .parse_program()
}

// ---------------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------------

fn lex(source: &str) -> Result<Vec<Token>, AsmError> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1usize;
    let mut line_start = 0usize;

    let push_newline = |tokens: &mut Vec<Token>, line: usize, column: usize| {
        if tokens
            .last()
            .is_none_or(|t: &Token| t.kind != TokenKind::Newline)
        {
            tokens.push(Token {
                kind: TokenKind::Newline,
                line,
                column,
            });
        }
    };

    while i < chars.len() {
        let ch = chars[i];

        if ch == ' ' || ch == '\t' || ch == '\r' {
            i += 1;
            continue;
        }

        if ch == '\n' {
            push_newline(&mut tokens, line, i - line_start + 1);
            line += 1;
            i += 1;
            line_start = i;
            continue;
        }

        // A semicolon is a statement separator in RISC-V assembly.
        if ch == ';' {
            push_newline(&mut tokens, line, i - line_start + 1);
            i += 1;
            continue;
        }

        // RISC-V comments: `#` to end of line, `//` to end of line, and
        // C-style block comments.
        if ch == '#' || (ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let comment_column = i - line_start + 1;
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                if chars[i] == '\n' {
                    line += 1;
                    line_start = i + 1;
                }
                i += 1;
            }
            if i + 1 < chars.len() {
                i += 2;
            } else {
                return Err(AsmError::at(
                    line,
                    comment_column,
                    "unterminated block comment",
                ));
            }
            continue;
        }

        if ch == '"' {
            let column = i - line_start + 1;
            let (value, next) = lex_string(&chars, i, line, column)?;
            tokens.push(Token {
                kind: TokenKind::StringLit(value),
                line,
                column,
            });
            i = next;
            continue;
        }

        if ch == '\'' {
            let column = i - line_start + 1;
            let (value, next) = lex_char(&chars, i, line, column)?;
            tokens.push(Token {
                kind: TokenKind::Number(value as i128),
                line,
                column,
            });
            i = next;
            continue;
        }

        // A real literal starting with the decimal point, such as `.5`.
        // (`.2byte` and `.4byte` are directives, not literals.)
        if ch == '.'
            && chars.get(i + 1).is_some_and(char::is_ascii_digit)
            && !chars
                .get(real_literal_end(&chars, i))
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.' || *c == '$')
        {
            let start = i;
            let column = i - line_start + 1;
            let end = real_literal_end(&chars, i);
            let text: String = chars[start..end].iter().collect();
            let Some(bits) = parse_real_literal(&text) else {
                return Err(AsmError::at(line, column, "invalid floating-point literal"));
            };
            tokens.push(Token {
                kind: TokenKind::Real(bits),
                line,
                column,
            });
            i = end;
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' || ch == '.' || ch == '$' {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric()
                    || chars[i] == '_'
                    || chars[i] == '.'
                    || chars[i] == '$')
            {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            tokens.push(Token {
                kind: TokenKind::Ident(ident),
                line,
                column: start - line_start + 1,
            });
            continue;
        }

        if ch.is_ascii_digit() {
            let start = i;
            let column = i - line_start + 1;
            let mut base = 10u32;
            if ch == '0' && i + 1 < chars.len() {
                match chars[i + 1].to_ascii_lowercase() {
                    'x' => {
                        base = 16;
                        i += 2;
                    }
                    // `0b` alone is a backward reference to local label 0.
                    'b' if chars.get(i + 2).is_some_and(|c| *c == '0' || *c == '1') => {
                        base = 2;
                        i += 2;
                    }
                    // As in LLVM, a leading zero means octal.
                    c if c.is_ascii_digit() => {
                        base = 8;
                        i += 1;
                    }
                    _ => {}
                }
            }

            let digit_start = i;
            // LLVM has no `_` digit separator: `1_0` is `1` followed by the
            // identifier `_0`.
            while i < chars.len()
                && (chars[i].is_ascii_digit() || (base == 16 && chars[i].is_ascii_hexdigit()))
            {
                i += 1;
            }
            let digits: String = chars[digit_start..i].iter().collect();
            if digits.is_empty() && base == 16 && chars.get(i) == Some(&'.') {
                // `0x.8p0`: a hexadecimal real with no integer digits.
                if let Some(end) = hex_real_end(&chars, i) {
                    let text: String = chars[start..end].iter().collect();
                    let Some(bits) = parse_real_literal(&text) else {
                        return Err(AsmError::at(line, column, "invalid floating-point literal"));
                    };
                    tokens.push(Token {
                        kind: TokenKind::Real(bits),
                        line,
                        column,
                    });
                    i = end;
                    continue;
                }
            }
            if digits.is_empty() {
                return Err(AsmError::at(line, column, "numeric literal has no digits"));
            }
            let value = i128::from_str_radix(&digits, base).map_err(|_| {
                AsmError::at(
                    line,
                    column,
                    format!(
                        "invalid numeric literal: {}",
                        chars[start..i].iter().collect::<String>()
                    ),
                )
            })?;

            // Like LLVM, integer literals are 64-bit patterns: anything above
            // 2^64 - 1 is an error, and values above `i64::MAX` wrap.
            let wrapped = u64::try_from(value).map(|bits| i128::from(bits as i64));

            // A decimal or hexadecimal real literal (`1.5`, `1e3`, `0x1p-4`).
            if let Some(end) = real_suffix_end(&chars, start, i, base) {
                let text: String = chars[start..end].iter().collect();
                // LLVM rejects a decimal real literal immediately followed
                // by a sign (`1.5+2`); after an exponent the sign is fine.
                if !text.chars().any(|c| c.eq_ignore_ascii_case(&'e'))
                    && chars
                        .get(end)
                        .is_some_and(|c| matches!(c, '+' | '-'))
                {
                    return Err(AsmError::at(line, column, "invalid sign in float literal"));
                }
                let Some(bits) = parse_real_literal(&text) else {
                    return Err(AsmError::at(line, column, "invalid floating-point literal"));
                };
                tokens.push(Token {
                    kind: TokenKind::Real(bits),
                    line,
                    column,
                });
                i = end;
                continue;
            }

            // `1f` and `1b` are local-label references.  They are only formed
            // from decimal literals and only when no identifier character
            // immediately follows.
            if base == 10 && i < chars.len() {
                let suffix = chars[i];
                let next_is_ident = i + 1 < chars.len()
                    && (chars[i + 1].is_ascii_alphanumeric()
                        || chars[i + 1] == '_'
                        || chars[i + 1] == '.'
                        || chars[i + 1] == '$');
                if (suffix == 'f' || suffix == 'b') && !next_is_ident {
                    let number = u64::try_from(value).map_err(|_| {
                        AsmError::at(line, column, "local label number is too large")
                    })?;
                    tokens.push(Token {
                        kind: TokenKind::LocalRef {
                            number,
                            forward: suffix == 'f',
                        },
                        line,
                        column,
                    });
                    i += 1;
                    continue;
                }
            }

            let value = wrapped.map_err(|_| {
                AsmError::at(line, column, "integer literal does not fit in 64 bits")
            })?;
            tokens.push(Token {
                kind: TokenKind::Number(value),
                line,
                column,
            });
            continue;
        }

        if (ch == '<' || ch == '>') && i + 1 < chars.len() {
            let next = chars[i + 1];
            let kind = match (ch, next) {
                ('<', '<') => Some(TokenKind::ShiftLeft),
                ('>', '>') => Some(TokenKind::ShiftRight),
                ('<', '=') => Some(TokenKind::Le),
                ('>', '=') => Some(TokenKind::Ge),
                ('<', '>') => Some(TokenKind::Ne),
                _ => None,
            };
            if let Some(kind) = kind {
                tokens.push(Token {
                    kind,
                    line,
                    column: i - line_start + 1,
                });
                i += 2;
                continue;
            }
        }

        if (ch == '=' || ch == '!' || ch == '&' || ch == '|') && i + 1 < chars.len() {
            let next = chars[i + 1];
            let kind = match (ch, next) {
                ('=', '=') => Some(TokenKind::EqEq),
                ('!', '=') => Some(TokenKind::Ne),
                ('&', '&') => Some(TokenKind::LogicalAnd),
                ('|', '|') => Some(TokenKind::LogicalOr),
                _ => None,
            };
            if let Some(kind) = kind {
                tokens.push(Token {
                    kind,
                    line,
                    column: i - line_start + 1,
                });
                i += 2;
                continue;
            }
        }

        let kind = match ch {
            ',' => TokenKind::Comma,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '%' => TokenKind::Percent,
            ':' => TokenKind::Colon,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '&' => TokenKind::Amp,
            '|' => TokenKind::Pipe,
            '^' => TokenKind::Caret,
            '~' => TokenKind::Tilde,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '!' => TokenKind::Bang,
            '=' => TokenKind::Eq,
            '@' => TokenKind::At,
            _ => {
                return Err(AsmError::at(
                    line,
                    i - line_start + 1,
                    format!("unexpected character: '{ch}'"),
                ));
            }
        };
        tokens.push(Token {
            kind,
            line,
            column: i - line_start + 1,
        });
        i += 1;
    }

    push_newline(&mut tokens, line, i - line_start + 1);
    tokens.push(Token {
        kind: TokenKind::Eof,
        line,
        column: i - line_start + 1,
    });
    Ok(tokens)
}

/// Where the decimal real literal starting at `start` ends: digits, an
/// optional fraction and an optional exponent.  As in LLVM, an exponent marker
/// need not be followed by digits (`1e+` is 1.0).
fn real_literal_end(chars: &[char], start: usize) -> usize {
    let mut i = start;
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    if i < chars.len() && chars[i] == '.' {
        i += 1;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
    }
    exponent_end(chars, i, 'e')
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$'
}

/// The end of an optional decimal exponent (`e5`, `E-3`, or a bare `e`/`e+`)
/// at `i`.  A bare marker only counts when it ends the token, so `1else`
/// has no exponent.
fn exponent_end(chars: &[char], i: usize, marker: char) -> usize {
    if chars
        .get(i)
        .is_none_or(|c| c.to_ascii_lowercase() != marker)
    {
        return i;
    }
    let mut j = i + 1;
    if matches!(chars.get(j), Some('+' | '-')) {
        j += 1;
    }
    let digits = j;
    while chars.get(j).is_some_and(char::is_ascii_digit) {
        j += 1;
    }
    if j > digits || !chars.get(j).is_some_and(|c| is_ident_char(*c)) {
        j
    } else {
        i
    }
}

/// If the integer literal `chars[start..int_end]` continues as a real
/// literal (a fraction and/or an exponent), the end of that literal.
fn real_suffix_end(chars: &[char], start: usize, int_end: usize, base: u32) -> Option<usize> {
    let next = chars.get(int_end).copied()?;
    match base {
        10 => {
            let is_fraction = next == '.'
                && !chars
                    .get(int_end + 1)
                    .is_some_and(|c| c.is_ascii_alphabetic() && !c.eq_ignore_ascii_case(&'e'));
            let is_exponent = next.eq_ignore_ascii_case(&'e');
            if !is_fraction && !is_exponent {
                return None;
            }
            let end = real_literal_end(chars, start);
            (end > int_end).then_some(end)
        }
        16 => hex_real_end(chars, int_end),
        _ => None,
    }
}

/// The end of a hexadecimal real literal whose integer digits end at `i`
/// (there may be none: `0x.8p0`).  A binary exponent needs digits.
fn hex_real_end(chars: &[char], int_end: usize) -> Option<usize> {
    let mut i = int_end;
    if chars.get(i) == Some(&'.') {
        i += 1;
        while i < chars.len() && chars[i].is_ascii_hexdigit() {
            i += 1;
        }
    }
    let after_fraction = i;
    if chars.get(i).is_some_and(|c| c.eq_ignore_ascii_case(&'p')) {
        let mut j = i + 1;
        if matches!(chars.get(j), Some('+' | '-')) {
            j += 1;
        }
        let digits = j;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
        if j == digits {
            return None;
        }
        return Some(j);
    }
    (after_fraction > int_end).then_some(after_fraction)
}

fn lex_string(
    chars: &[char],
    start: usize,
    line: usize,
    column: usize,
) -> Result<(Vec<u8>, usize), AsmError> {
    let mut i = start + 1;
    let mut value = Vec::new();
    while i < chars.len() && chars[i] != '"' {
        if chars[i] == '\n' {
            return Err(AsmError::at(line, column, "unterminated string literal"));
        }
        if chars[i] == '\\' {
            let (byte, next) = lex_escape(chars, i, line, column, false)?;
            value.push(byte);
            i = next;
        } else {
            let mut buf = [0; 4];
            value.extend_from_slice(chars[i].encode_utf8(&mut buf).as_bytes());
            i += 1;
        }
    }
    if i >= chars.len() {
        return Err(AsmError::at(line, column, "unterminated string literal"));
    }
    Ok((value, i + 1))
}

/// Character literal, following LLVM: `\n`, `\t`, `\r`, `\b`, `\f` and `\'` are
/// escapes; any other escaped character stands for itself (so `'\0'` is
/// `'0'`).
fn lex_char(
    chars: &[char],
    start: usize,
    line: usize,
    column: usize,
) -> Result<(u32, usize), AsmError> {
    let mut i = start + 1;
    let value = match chars.get(i) {
        Some('\\') => {
            i += 1;
            match chars.get(i) {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some('b') => '\u{8}',
                Some('f') => '\u{c}',
                Some(other) if *other != '\n' => *other,
                _ => return Err(AsmError::at(line, column, "unterminated character literal")),
            }
        }
        Some(c) if *c != '\n' => *c,
        _ => return Err(AsmError::at(line, column, "unterminated character literal")),
    };
    i += 1;
    if chars.get(i) != Some(&'\'') {
        return Err(AsmError::at(
            line,
            column,
            "character literal must contain exactly one character",
        ));
    }
    Ok((value as u32, i + 1))
}

fn lex_escape(
    chars: &[char],
    start: usize,
    line: usize,
    column: usize,
    allow_single_quote: bool,
) -> Result<(u8, usize), AsmError> {
    debug_assert_eq!(chars[start], '\\');
    let mut i = start + 1;
    if i >= chars.len() {
        return Err(AsmError::at(line, column, "incomplete escape sequence"));
    }
    let c = chars[i];
    i += 1;
    let value = match c {
        'n' => b'\n',
        't' => b'\t',
        'r' => b'\r',
        'b' => 0x08,
        'f' => 0x0c,
        '\\' => b'\\',
        '"' => b'"',
        '\'' if allow_single_quote => b'\'',
        '0'..='7' => {
            let mut value = c.to_digit(8).unwrap() as u16;
            let mut digits = 1;
            while i < chars.len() && digits < 3 && ('0'..='7').contains(&chars[i]) {
                value = value
                    .wrapping_mul(8)
                    .wrapping_add(chars[i].to_digit(8).unwrap() as u16);
                i += 1;
                digits += 1;
            }
            u8::try_from(value)
                .map_err(|_| AsmError::at(line, column, "octal escape out of range"))?
        }
        'x' | 'X' => {
            let mut value = 0u8;
            let mut digits = 0;
            while i < chars.len() && chars[i].is_ascii_hexdigit() {
                value = value
                    .wrapping_mul(16)
                    .wrapping_add(chars[i].to_digit(16).unwrap() as u8);
                i += 1;
                digits += 1;
            }
            if digits == 0 {
                return Err(AsmError::at(
                    line,
                    column,
                    format!("\\{c} escape requires hex digits"),
                ));
            }
            value
        }
        _ => {
            return Err(AsmError::at(
                line,
                column,
                format!("unsupported escape sequence: \\{c}"),
            ));
        }
    };
    Ok((value, i))
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

/// Check an ISA string in `.option arch` before handing it to the target
/// parser.  LLVM only accepts lowercase characters, and its experimental
/// extensions must be explicitly versioned in a full ISA string.
fn validate_option_isa(isa: &str) -> Result<(), String> {
    if isa.is_empty() {
        return Err("invalid `.option arch` value: empty ISA string".to_string());
    }
    if !isa
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    {
        return Err(format!(
            "invalid `.option arch` value `{isa}`: may only contain [a-z0-9_]"
        ));
    }
    for experimental in ["zicfilp", "zicfiss"] {
        let mut rest = isa;
        while let Some(offset) = rest.find(experimental) {
            let after = &rest[offset + experimental.len()..];
            if !after.starts_with(|c: char| c.is_ascii_digit()) {
                return Err(format!(
                    "invalid `.option arch` value `{isa}`: experimental extension `{experimental}` requires an explicit version number"
                ));
            }
            rest = after;
        }
    }
    Ok(())
}

fn validate_option_extension(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("expected extension name".to_string());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return Err(format!(
            "invalid `.option arch` extension name `{name}`: must be lowercase"
        ));
    }
    if name == "g" {
        return Err("unknown extension feature `g`".to_string());
    }
    if matches!(name, "zicfilp" | "zicfiss") {
        return Err("unexpected experimental extensions".to_string());
    }
    Ok(())
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    expression_depth: usize,
    /// Whether `v0`..`v31` and `v0.t` are registers (vector instructions)
    /// rather than symbols.
    vector_operands: bool,
    /// Whether `f0`.. and `ft0`.. are registers (floating-point and vector
    /// instructions) rather than symbols.
    fp_operands: bool,
    /// Parsing the operands of `fence`, which are bare words or digits.
    fence_operands: bool,
}

const MAX_EXPRESSION_DEPTH: usize = 128;

impl Parser {
    fn cur(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn line(&self) -> usize {
        self.cur().line
    }

    fn column(&self) -> usize {
        self.cur().column
    }

    fn error(&self, message: impl Into<String>) -> AsmError {
        AsmError::at(self.line(), self.column(), message)
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos.min(self.tokens.len() - 1)].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        token
    }

    fn at_end_of_statement(&self) -> bool {
        matches!(self.cur().kind, TokenKind::Newline | TokenKind::Eof)
    }

    fn skip_newlines(&mut self) {
        while matches!(self.cur().kind, TokenKind::Newline) {
            self.advance();
        }
    }

    fn expect_end_of_statement(&mut self) -> Result<(), AsmError> {
        if self.at_end_of_statement() {
            Ok(())
        } else {
            Err(self.error(format!("expected end of line, got {}", self.cur().kind)))
        }
    }

    fn parse_program(mut self) -> Result<Vec<Statement>, AsmError> {
        let mut statements = Vec::new();
        loop {
            self.skip_newlines();
            if matches!(self.cur().kind, TokenKind::Eof) {
                break;
            }

            let mut emitted_label = false;
            loop {
                match (
                    &self.cur().kind,
                    self.tokens.get(self.pos + 1).map(|t| &t.kind),
                ) {
                    (TokenKind::Ident(name), Some(TokenKind::Colon)) => {
                        let label = name.clone();
                        let line = self.line();
                        let column = self.column();
                        self.advance();
                        self.advance();
                        statements.push(Statement {
                            kind: StatementKind::Label(Label::Named(label)),
                            line,
                            column,
                        });
                        emitted_label = true;
                    }
                    (TokenKind::Number(number), Some(TokenKind::Colon)) => {
                        let line = self.line();
                        let column = self.column();
                        let number = u64::try_from(*number).map_err(|_| {
                            AsmError::at(line, column, "numeric local label must be non-negative")
                        })?;
                        self.advance();
                        self.advance();
                        statements.push(Statement {
                            kind: StatementKind::Label(Label::Local(number)),
                            line,
                            column,
                        });
                        emitted_label = true;
                    }
                    _ => break,
                }
                if self.at_end_of_statement() {
                    break;
                }
            }

            if self.at_end_of_statement() {
                continue;
            }

            if emitted_label {
                // A label may share its line with a directive or instruction.
            }

            let line = self.line();
            let column = self.column();
            let kind = match self.cur().kind.clone() {
                TokenKind::Ident(name) if name.starts_with('.') => {
                    StatementKind::Directive(self.parse_directive(name)?)
                }
                TokenKind::Ident(name)
                    if self
                        .tokens
                        .get(self.pos + 1)
                        .is_some_and(|token| token.kind == TokenKind::Eq) =>
                {
                    self.advance();
                    self.advance();
                    StatementKind::Directive(Directive::Equ {
                        name,
                        value: self.parse_expr()?,
                    })
                }
                TokenKind::Ident(name) => StatementKind::Instruction(self.parse_instruction(name)?),
                other => {
                    return Err(AsmError::at(
                        line,
                        column,
                        format!("expected directive or instruction, got {other}"),
                    ));
                }
            };
            statements.push(Statement { kind, line, column });
            self.expect_end_of_statement()?;
        }
        Ok(statements)
    }

    fn parse_directive(&mut self, name: String) -> Result<Directive, AsmError> {
        // Caller only enters here when the name is an identifier.  Consume it.
        let directive = self.advance();
        // LLVM's directive parsing is case-sensitive for some directives and
        // case-insensitive for the traditional data/alignment/global ones.
        let canonical = match name.as_str() {
            ".GLOBAL" => ".global",
            ".GLOBL" => ".globl",
            ".ALIGN" => ".align",
            ".P2ALIGN" => ".p2align",
            ".BALIGN" => ".balign",
            ".BYTE" => ".byte",
            ".SHORT" => ".short",
            ".HALF" => ".half",
            ".HWORD" => ".hword",
            ".2BYTE" => ".2byte",
            ".WORD" => ".word",
            ".LONG" => ".long",
            ".4BYTE" => ".4byte",
            ".DWORD" => ".dword",
            ".QUAD" => ".quad",
            ".8BYTE" => ".8byte",
            ".SPACE" => ".space",
            ".SKIP" => ".skip",
            ".ZERO" => ".zero",
            ".FILL" => ".fill",
            ".ASCII" => ".ascii",
            ".ASCIZ" => ".asciz",
            ".STRING" => ".string",
            ".EQU" => ".equ",
            ".SET" => ".set",
            ".FILE" => ".file",
            ".END" => ".end",
            ".EXTERN" => ".extern",
            _ => name.as_str(),
        };
        match canonical {
            ".text" => {
                // LLVM accepts (and ignores) trailing section arguments.
                self.skip_to_end_of_statement();
                Ok(Directive::Section(".text".into()))
            }
            ".data" => {
                self.skip_to_end_of_statement();
                Ok(Directive::Section(".data".into()))
            }
            ".rodata" => {
                self.skip_to_end_of_statement();
                Ok(Directive::Section(".rodata".into()))
            }
            ".bss" => {
                self.skip_to_end_of_statement();
                Ok(Directive::Section(".bss".into()))
            }
            ".section" => {
                let token = self.advance();
                let section = match token.kind {
                    TokenKind::Ident(name) => name,
                    TokenKind::Number(value) => value.to_string(),
                    TokenKind::StringLit(name) => String::from_utf8(name).map_err(|_| {
                        AsmError::at(token.line, token.column, "section name must be UTF-8")
                    })?,
                    other => {
                        return Err(AsmError::at(
                            token.line,
                            token.column,
                            format!("expected section name, got {other}"),
                        ));
                    }
                };
                if self.eat_comma() {
                    let flags_token = self.advance();
                    let TokenKind::StringLit(flags) = flags_token.kind else {
                        return Err(AsmError::at(
                            flags_token.line,
                            flags_token.column,
                            format!(
                                "expected section flags string, got {}",
                                flags_token.kind
                            ),
                        ));
                    };
                    if flags
                        .iter()
                        .any(|byte| !matches!(byte, b'a' | b'w' | b'x' | b'e' | b'R' | b'S' | b'T' | b'?' | b'0'..=b'9'))
                    {
                        return Err(AsmError::at(
                            flags_token.line,
                            flags_token.column,
                            "invalid section flags",
                        ));
                    }
                    if self.eat_comma() {
                        let sigil = self.advance();
                        if !matches!(sigil.kind, TokenKind::At | TokenKind::Percent) {
                            return Err(AsmError::at(
                                sigil.line,
                                sigil.column,
                                "expected `@` or `%` before section type",
                            ));
                        }
                        let ty = self.advance();
                        let TokenKind::Ident(name) = ty.kind else {
                            return Err(AsmError::at(
                                ty.line,
                                ty.column,
                                format!("expected section type, got {}", ty.kind),
                            ));
                        };
                        if !matches!(
                            name.as_str(),
                            "progbits" | "note" | "init_array" | "fini_array" | "preinit_array"
                                | "unwind"
                        ) {
                            return Err(AsmError::at(
                                ty.line,
                                ty.column,
                                format!("unknown section type `{name}`"),
                            ));
                        }
                    }
                }
                if !self.at_end_of_statement() {
                    return Err(AsmError::at(
                        self.cur().line,
                        self.cur().column,
                        "unexpected token after section directive",
                    ));
                }
                self.skip_to_end_of_statement();
                Ok(Directive::Section(section))
            }
            ".global" | ".globl" | ".weak" => {
                let mut names = Vec::new();
                if !self.at_end_of_statement() {
                    loop {
                        let token = self.advance();
                        match token.kind {
                            TokenKind::Ident(name) => names.push(name),
                            other => {
                                return Err(AsmError::at(
                                    token.line,
                                    token.column,
                                    format!("expected symbol name, got {other}"),
                                ));
                            }
                        }
                        if !self.eat_comma() {
                            break;
                        }
                    }
                }
                Ok(Directive::Global(names))
            }
            ".align" | ".p2align" => {
                if self.at_end_of_statement() {
                    return Ok(Directive::Align {
                        power: Expr::Const(0),
                        fill: None,
                        max_skip: None,
                    });
                }
                let power = self.parse_expr()?;
                let (fill, max_skip) = self.parse_align_arguments()?;
                Ok(Directive::Align {
                    power,
                    fill,
                    max_skip,
                })
            }
            ".balign" => {
                let alignment = self.parse_expr()?;
                let (fill, max_skip) = self.parse_align_arguments()?;
                Ok(Directive::Balign {
                    alignment,
                    fill,
                    max_skip,
                })
            }
            ".byte" => Ok(Directive::Byte(self.parse_expr_list()?)),
            ".short" | ".half" | ".hword" | ".2byte" => {
                Ok(Directive::Short(self.parse_expr_list()?))
            }
            ".word" | ".long" | ".4byte" => Ok(Directive::Word(self.parse_expr_list()?)),
            ".dword" | ".quad" | ".8byte" => Ok(Directive::Dword(self.parse_expr_list()?)),
            ".space" | ".skip" | ".zero" => {
                let size = self.parse_expr()?;
                let fill = if self.eat_comma() {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(Directive::Space { size, fill })
            }
            ".fill" => {
                let count = self.parse_expr()?;
                let size = if self.eat_comma() {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                let value = if self.eat_comma() {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(Directive::Fill { count, size, value })
            }
            ".ascii" => Ok(Directive::Ascii(self.parse_string_list()?)),
            ".asciz" | ".string" => Ok(Directive::Asciz(self.parse_string_list()?)),
            ".equ" | ".set" => {
                let token = self.advance();
                let symbol = match token.kind {
                    TokenKind::Ident(name) => name,
                    other => {
                        return Err(AsmError::at(
                            token.line,
                            token.column,
                            format!("expected symbol name, got {other}"),
                        ));
                    }
                };
                if !self.eat_comma() {
                    return Err(self.error("expected comma"));
                }
                let value = self.parse_expr()?;
                Ok(Directive::Equ {
                    name: symbol,
                    value,
                })
            }
            ".option" => {
                if self.at_end_of_statement() {
                    return Err(self.error("unsupported `.option` form"));
                }
                let token = self.advance();
                let word = match token.kind {
                    TokenKind::Ident(word) => word,
                    other => {
                        return Err(AsmError::at(
                            token.line,
                            token.column,
                            format!("expected `.option` name, got {other}"),
                        ));
                    }
                };
                match word.as_str() {
                    "rvc" | "norvc" | "push" | "pop" | "relax" | "norelax" | "pic"
                    | "nopic" | "exact" | "noexact" => {
                        if !self.at_end_of_statement() {
                            return Err(self.error("expected newline"));
                        }
                        match word.as_str() {
                            "rvc" => Ok(Directive::OptionRvc(true)),
                            "norvc" => Ok(Directive::OptionRvc(false)),
                            "push" => Ok(Directive::OptionPush),
                            "pop" => Ok(Directive::OptionPop),
                            _ => Ok(Directive::Ignored),
                        }
                    }
                    "arch" => {
                        if !self.eat_comma() {
                            return Err(self.error("expected comma"));
                        }
                        if matches!(self.cur().kind, TokenKind::Plus | TokenKind::Minus) {
                            let mut changes = Vec::new();
                            loop {
                                let token = self.advance();
                                let sign = match token.kind {
                                    TokenKind::Plus => true,
                                    TokenKind::Minus => false,
                                    other => {
                                        return Err(AsmError::at(
                                            token.line,
                                            token.column,
                                            format!("expected + or -, got {other}"),
                                        ));
                                    }
                                };
                                let next = self.advance();
                                let name = match next.kind {
                                    TokenKind::Ident(name) => name,
                                    other => {
                                        return Err(AsmError::at(
                                            next.line,
                                            next.column,
                                            format!("expected extension name, got {other}"),
                                        ));
                                    }
                                };
                                validate_option_extension(&name).map_err(|message| {
                                    AsmError::at(directive.line, directive.column, message)
                                })?;
                                let extension = Extensions::parse_one(&name).map_err(|message| {
                                    AsmError::at(directive.line, directive.column, message)
                                })?;
                                changes.push((sign, extension));
                                if self.at_end_of_statement() {
                                    break;
                                }
                                if !self.eat_comma() {
                                    return Err(self.error("expected comma"));
                                }
                                if self.at_end_of_statement() {
                                    return Err(self.error("expected + or -"));
                                }
                            }
                            Ok(Directive::OptionArchModify(changes))
                        } else {
                            if self.at_end_of_statement() {
                                return Err(self.error("expected ISA string"));
                            }
                            let token = self.advance();
                            let isa = match token.kind {
                                TokenKind::Ident(isa) => isa,
                                other => {
                                    return Err(AsmError::at(
                                        token.line,
                                        token.column,
                                        format!("expected ISA string, got {other}"),
                                    ));
                                }
                            };
                            validate_option_isa(&isa).map_err(|message| {
                                AsmError::at(directive.line, directive.column, message)
                            })?;
                            if !self.at_end_of_statement() {
                                return Err(self.error("expected newline"));
                            }
                            let target = RiscVTarget::from_march(&isa).map_err(|message| {
                                AsmError::at(
                                    directive.line,
                                    directive.column,
                                    format!("invalid `.option arch` value: {message}"),
                                )
                            })?;
                            Ok(Directive::OptionArchSet {
                                xlen: target.xlen,
                                extensions: target.extensions,
                            })
                        }
                    }
                    // LLVM warns about and ignores options it does not know.
                    // Option names are case-sensitive (`RVC` is not `rvc`).
                    _ => {
                        self.skip_to_end_of_statement();
                        Ok(Directive::Ignored)
                    }
                }
            }
            ".type" => {
                let token = self.advance();
                if !matches!(token.kind, TokenKind::Ident(_)) {
                    return Err(AsmError::at(
                        token.line,
                        token.column,
                        format!("expected identifier, got {}", token.kind),
                    ));
                }
                if !self.eat_comma() {
                    return Err(self.error("expected comma"));
                }
                if self.at_end_of_statement() {
                    return Err(self.error("expected symbol type"));
                }
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            ".file" => {
                let token = self.advance();
                match token.kind {
                    TokenKind::StringLit(_) => {}
                    TokenKind::Number(_) => {
                        let next = self.advance();
                        if !matches!(next.kind, TokenKind::StringLit(_)) {
                            return Err(AsmError::at(
                                next.line,
                                next.column,
                                format!("expected string, got {}", next.kind),
                            ));
                        }
                    }
                    other => {
                        return Err(AsmError::at(
                            token.line,
                            token.column,
                            format!("expected string, got {other}"),
                        ));
                    }
                }
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            ".ident" => {
                let token = self.advance();
                if !matches!(token.kind, TokenKind::StringLit(_)) {
                    return Err(AsmError::at(
                        token.line,
                        token.column,
                        format!("expected string, got {}", token.kind),
                    ));
                }
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            ".attribute" => {
                let token = self.advance();
                let attribute = match token.kind {
                    TokenKind::Ident(name) => name,
                    other => {
                        return Err(AsmError::at(
                            token.line,
                            token.column,
                            format!("expected identifier, got {other}"),
                        ));
                    }
                };
                if !matches!(
                    attribute.as_str(),
                    "arch" | "unaligned_access" | "stack_align"
                ) {
                    return Err(AsmError::at(
                        token.line,
                        token.column,
                        format!("attribute name not recognised: {attribute}"),
                    ));
                }
                if !self.eat_comma() {
                    return Err(self.error("expected comma"));
                }
                if self.at_end_of_statement() {
                    return Err(self.error("expected attribute value"));
                }
                if attribute == "arch" {
                    let value = self.advance();
                    if !matches!(value.kind, TokenKind::StringLit(_)) {
                        return Err(AsmError::at(
                            value.line,
                            value.column,
                            format!("expected string constant, got {}", value.kind),
                        ));
                    }
                }
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            ".syntax" | ".end" | ".extern" | ".local" | ".hidden" | ".protected" => {
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            _ => Err(AsmError::at(
                directive.line,
                directive.column,
                format!("unsupported RISC-V directive `{name}`"),
            )),
        }
    }

    /// The optional `, fill, max-skip` of an alignment directive; the fill
    /// may be left empty (`.p2align 2, , 3`).
    fn parse_align_arguments(&mut self) -> Result<(Option<Expr>, Option<Expr>), AsmError> {
        let mut fill = None;
        let mut max_skip = None;
        if self.eat_comma() {
            if !matches!(self.cur().kind, TokenKind::Comma) {
                fill = Some(self.parse_expr()?);
            }
            if self.eat_comma() {
                max_skip = Some(self.parse_expr()?);
            }
        }
        Ok((fill, max_skip))
    }

    fn parse_expr_list(&mut self) -> Result<Vec<Expr>, AsmError> {
        let mut values = Vec::new();
        if self.at_end_of_statement() {
            return Ok(values);
        }
        loop {
            values.push(self.parse_expr()?);
            if !self.eat_comma() {
                break;
            }
        }
        Ok(values)
    }

    fn parse_string_list(&mut self) -> Result<Vec<Vec<u8>>, AsmError> {
        let mut values = Vec::new();
        if self.at_end_of_statement() {
            return Ok(values);
        }
        loop {
            let token = self.advance();
            match token.kind {
                TokenKind::StringLit(value) => values.push(value),
                other => {
                    return Err(AsmError::at(
                        token.line,
                        token.column,
                        format!("expected string literal, got {other}"),
                    ));
                }
            }
            if !self.eat_comma() {
                break;
            }
        }
        Ok(values)
    }

    fn parse_instruction(&mut self, mnemonic: String) -> Result<Instruction, AsmError> {
        self.advance();
        let mnemonic = match mnemonic.to_ascii_lowercase().as_str() {
            // Legacy aliases of `ecall` and `ebreak`.
            "scall" => "ecall".to_string(),
            "sbreak" => "ebreak".to_string(),
            _ => mnemonic.to_ascii_lowercase(),
        };
        self.vector_operands = super::vector::is_vector_mnemonic(&mnemonic);
        self.fence_operands = mnemonic == "fence";
        self.fp_operands =
            self.vector_operands || mnemonic.starts_with('f') || mnemonic.starts_with("c.f");
        let mut operands = Vec::new();
        if !self.at_end_of_statement() {
            loop {
                operands.push(self.parse_operand()?);
                if !self.eat_comma() {
                    break;
                }
                // LLVM accepts a trailing comma after a `vtype` name.
                if matches!(mnemonic.as_str(), "vsetvli" | "vsetivli")
                    && self.at_end_of_statement()
                    && self.pos > 0
                    && matches!(self.tokens[self.pos - 2].kind, TokenKind::Ident(_))
                {
                    break;
                }
            }
        }
        self.vector_operands = false;
        self.fp_operands = false;
        self.fence_operands = false;
        Ok(Instruction { mnemonic, operands })
    }

    fn parse_operand(&mut self) -> Result<Operand, AsmError> {
        if self.fence_operands
            && !matches!(self.cur().kind, TokenKind::Ident(_) | TokenKind::Number(_))
        {
            return Err(self.error(format!(
                "fence operand must be letters selected in-order from `iorw`, or 0, got {}",
                self.cur().kind
            )));
        }
        if let TokenKind::Ident(name) = &self.cur().kind
            && let Some(reg) = parse_register(name)
        {
            let reg = Reg(reg);
            self.advance();
            return Ok(Operand::Reg(reg));
        }
        if let TokenKind::Ident(name) = &self.cur().kind
            && self.fp_operands
            && let Some(reg) = parse_fp_register(name)
        {
            self.advance();
            return Ok(Operand::FpReg(Reg(reg)));
        }
        if self.vector_operands
            && let TokenKind::Ident(name) = &self.cur().kind
        {
            if is_mask_operand(name) {
                self.advance();
                return Ok(Operand::VMask);
            }
            if let Some(reg) = parse_vector_register(name) {
                self.advance();
                return Ok(Operand::VReg(Reg(reg)));
            }
        }
        // Floating-point literals (`fli.*`), optionally negated.
        if let TokenKind::Real(bits) = self.cur().kind {
            self.advance();
            return Ok(Operand::Real(bits));
        }
        if matches!(self.cur().kind, TokenKind::Minus)
            && let Some(TokenKind::Real(bits)) = self.tokens.get(self.pos + 1).map(|t| &t.kind)
        {
            let bits = *bits;
            self.advance();
            self.advance();
            return Ok(Operand::Real((-f64::from_bits(bits)).to_bits()));
        }

        // `(reg)` is a zero-offset memory operand.  A parenthesised
        // expression such as `(1 + 2)` starts with the same token, so only
        // take the memory form when the next two tokens are `register )`.
        if self.is_parenthesized_register() {
            self.advance(); // (
            let base = self.parse_register_operand()?;
            self.expect_rparen()?;
            return Ok(Operand::Mem {
                base,
                offset: Expr::Const(0),
            });
        }

        if self.eat_kind(&TokenKind::LBrace) {
            let mut items = Vec::new();
            let mut styles = Vec::new();
            loop {
                let (first, numeric) = self.parse_list_register()?;
                styles.push(numeric);
                let last = if self.eat_kind(&TokenKind::Minus) {
                    let (last, numeric) = self.parse_list_register()?;
                    styles.push(numeric);
                    Some(last)
                } else {
                    None
                };
                items.push((first, last));
                if !self.eat_comma() {
                    break;
                }
            }
            self.expect_kind(&TokenKind::RBrace)?;
            let numeric = styles[0];
            if styles.iter().any(|style| *style != numeric) {
                return Err(self.error("a register list cannot mix `xN` and ABI register names"));
            }
            return Ok(Operand::RegList { items, numeric });
        }

        // Vector memory operands are either `(rs1)` or `0(rs1)`.  LLVM's
        // vector parser does not accept a parenthesised address expression
        // followed by a base register (`(0)(a0)`), even though the scalar
        // instruction parser treats it as a zero offset.
        let parenthesized_offset =
            self.vector_operands && matches!(self.cur().kind, TokenKind::LParen);
        let offset = self.parse_expr()?;
        if self.eat_lparen() {
            if parenthesized_offset {
                return Err(self.error("expected register in vector memory operand"));
            }
            let base = self.parse_register_operand()?;
            self.expect_rparen()?;
            Ok(Operand::Mem { base, offset })
        } else {
            Ok(Operand::Expr(offset))
        }
    }

    /// A register in a `{...}` list, and whether it was spelled `xN`.
    fn parse_list_register(&mut self) -> Result<(Reg, bool), AsmError> {
        let numeric = matches!(&self.cur().kind, TokenKind::Ident(name)
            if name.len() > 1 && name.starts_with('x') && name[1..].bytes().all(|b| b.is_ascii_digit()));
        Ok((self.parse_register_operand()?, numeric))
    }

    fn parse_register_operand(&mut self) -> Result<Reg, AsmError> {
        let line = self.line();
        let column = self.column();
        match self.advance().kind {
            TokenKind::Ident(name) => parse_register(&name).map(Reg).ok_or_else(|| {
                AsmError::at(line, column, format!("expected register, got `{name}`"))
            }),
            other => Err(AsmError::at(
                line,
                column,
                format!("expected register, got {other}"),
            )),
        }
    }

    fn is_parenthesized_register(&self) -> bool {
        if !matches!(self.cur().kind, TokenKind::LParen) {
            return false;
        }
        let Some(Token {
            kind: TokenKind::Ident(name),
            ..
        }) = self.tokens.get(self.pos + 1)
        else {
            return false;
        };
        parse_register(name).is_some()
            && matches!(
                self.tokens.get(self.pos + 2).map(|token| &token.kind),
                Some(TokenKind::RParen)
            )
    }

    fn eat_lparen(&mut self) -> bool {
        self.eat_kind(&TokenKind::LParen)
    }

    fn expect_rparen(&mut self) -> Result<(), AsmError> {
        self.expect_kind(&TokenKind::RParen)
    }

    fn eat_comma(&mut self) -> bool {
        self.eat_kind(&TokenKind::Comma)
    }

    fn eat_kind(&mut self, kind: &TokenKind) -> bool {
        if std::mem::discriminant(&self.cur().kind) == std::mem::discriminant(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect_kind(&mut self, kind: &TokenKind) -> Result<(), AsmError> {
        if self.eat_kind(kind) {
            Ok(())
        } else {
            Err(self.error(format!("expected {kind}, got {}", self.cur().kind)))
        }
    }

    fn skip_to_end_of_statement(&mut self) {
        while !self.at_end_of_statement() {
            self.advance();
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, AsmError> {
        self.parse_logical_or()
    }

    fn parse_logical_or(&mut self) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_logical_and()?;
        while self.cur().kind == TokenKind::LogicalOr {
            self.advance();
            let rhs = self.parse_logical_and()?;
            lhs = Expr::Binary {
                op: BinaryOp::LogicalOr,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_logical_and(&mut self) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_relational()?;
        while self.cur().kind == TokenKind::LogicalAnd {
            self.advance();
            let rhs = self.parse_relational()?;
            lhs = Expr::Binary {
                op: BinaryOp::LogicalAnd,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    /// `==`, `!=`, `<>`, `<`, `<=`, `>` and `>=` share one precedence level
    /// and associate left to right, as in LLVM's GNU-style expression parser.
    fn parse_relational(&mut self) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_additive()?;
        loop {
            let op = match self.cur().kind {
                TokenKind::EqEq => BinaryOp::Eq,
                TokenKind::Ne => BinaryOp::Ne,
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::Le => BinaryOp::Le,
                TokenKind::Ge => BinaryOp::Ge,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_additive()?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_additive(&mut self) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_bitwise()?;
        loop {
            let op = match self.cur().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_bitwise()?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_bitwise(&mut self) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_mul_shift()?;
        loop {
            let op = match self.cur().kind {
                TokenKind::Amp => BinaryOp::And,
                TokenKind::Pipe => BinaryOp::Or,
                TokenKind::Caret => BinaryOp::Xor,
                // Binary `!` is "or not": `a ! b` is `a | ~b`.
                TokenKind::Bang => BinaryOp::OrNot,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_mul_shift()?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_mul_shift(&mut self) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.cur().kind {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Mod,
                TokenKind::ShiftLeft => BinaryOp::Shl,
                TokenKind::ShiftRight => BinaryOp::Shr,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_unary()?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, AsmError> {
        self.expression_depth += 1;
        if self.expression_depth > MAX_EXPRESSION_DEPTH {
            self.expression_depth -= 1;
            return Err(self.error(format!(
                "expression nesting exceeds {MAX_EXPRESSION_DEPTH} levels"
            )));
        }
        let result = self.parse_unary_inner();
        self.expression_depth -= 1;
        result
    }

    fn parse_unary_inner(&mut self) -> Result<Expr, AsmError> {
        match self.cur().kind {
            TokenKind::Plus => {
                self.advance();
                Ok(Expr::Unary {
                    op: UnaryOp::Plus,
                    value: Box::new(self.parse_unary()?),
                })
            }
            TokenKind::Minus => {
                self.advance();
                Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    value: Box::new(self.parse_unary()?),
                })
            }
            TokenKind::Tilde => {
                self.advance();
                Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    value: Box::new(self.parse_unary()?),
                })
            }
            TokenKind::Bang => {
                self.advance();
                Ok(Expr::Unary {
                    op: UnaryOp::LogicalNot,
                    value: Box::new(self.parse_unary()?),
                })
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, AsmError> {
        let token = self.advance();
        match token.kind {
            TokenKind::Number(value) => Ok(Expr::Const(value)),
            // LLVM treats a floating-point literal in a data directive as
            // its bit pattern (for example `.quad 1.5`).
            TokenKind::Real(bits) => Ok(Expr::Const(i128::from(bits))),
            TokenKind::LocalRef { number, forward } => Ok(Expr::Local { number, forward }),
            TokenKind::Ident(name) if name == "." => Ok(Expr::CurrentLocation),
            TokenKind::Ident(name) => Ok(Expr::Symbol(name)),
            TokenKind::LParen => {
                let value = self.parse_expr()?;
                self.expect_rparen()?;
                Ok(value)
            }
            TokenKind::Percent => {
                let line = self.line();
                let column = self.column();
                let name = match self.advance().kind {
                    TokenKind::Ident(name) => name.to_ascii_lowercase(),
                    other => {
                        return Err(AsmError::at(
                            line,
                            column,
                            format!("expected relocation name after `%`, got {other}"),
                        ));
                    }
                };
                let kind = match name.as_str() {
                    "hi" => RelocKind::Hi,
                    "lo" => RelocKind::Lo,
                    "pcrel_hi" => RelocKind::PcrelHi,
                    "pcrel_lo" => RelocKind::PcrelLo,
                    _ => {
                        return Err(AsmError::at(
                            line,
                            column,
                            format!("unsupported relocation operator `%{name}`"),
                        ));
                    }
                };
                self.expect_lparen()?;
                let value = self.parse_expr()?;
                self.expect_rparen()?;
                Ok(Expr::Reloc {
                    kind,
                    value: Box::new(value),
                })
            }
            other => Err(AsmError::at(
                token.line,
                token.column,
                format!("expected expression, got {other}"),
            )),
        }
    }

    fn expect_lparen(&mut self) -> Result<(), AsmError> {
        self.expect_kind(&TokenKind::LParen)
    }
}

/// Map a register name to `x0`..`x31`.  As in LLVM, names are lowercase only
/// and `x` numbers have no leading zeros.
pub fn parse_register(name: &str) -> Option<u8> {
    let lower = name;
    if let Some(number) = lower.strip_prefix('x') {
        if number.is_empty()
            || !number.chars().all(|c| c.is_ascii_digit())
            || (number.len() > 1 && number.starts_with('0'))
        {
            return None;
        }
        let value: u32 = number.parse().ok()?;
        return u8::try_from(value).ok().filter(|v| *v < 32);
    }

    let reg = match lower {
        "zero" => 0,
        "ra" => 1,
        "sp" => 2,
        "gp" => 3,
        "tp" => 4,
        "t0" => 5,
        "t1" => 6,
        "t2" => 7,
        "s0" | "fp" => 8,
        "s1" => 9,
        "a0" => 10,
        "a1" => 11,
        "a2" => 12,
        "a3" => 13,
        "a4" => 14,
        "a5" => 15,
        "a6" => 16,
        "a7" => 17,
        "s2" => 18,
        "s3" => 19,
        "s4" => 20,
        "s5" => 21,
        "s6" => 22,
        "s7" => 23,
        "s8" => 24,
        "s9" => 25,
        "s10" => 26,
        "s11" => 27,
        "t3" => 28,
        "t4" => 29,
        "t5" => 30,
        "t6" => 31,
        _ => return None,
    };
    Some(reg)
}

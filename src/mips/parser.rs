//! Lexer and parser for the MIPS backend.
//!
//! Like LLVM's assembler: one statement per line (or separated by `;`),
//! labels before a directive/instruction, `#`/`//`/`/* ... */` comments, `$`
//! register names and `%hi`/`%lo`/`%higher`/`%highest` operators.

use super::MipsArch;
use super::MipsExt;
use super::ast::{
    BinaryOp, Directive, Expr, FpMode, Instruction, Label, Lane, Operand, RelocKind, SetOption,
    Statement, StatementKind, UnaryOp,
};
use crate::AsmError;

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Ident(String),
    Number(i128),
    Float(u64),
    StringLit(Vec<u8>),
    LocalRef { number: u32, forward: bool },
    Comma,
    LParen,
    RParen,
    LBracket,
    RBracket,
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
    /// The token as it reads in the source.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            TokenKind::Ident(name) => return write!(f, "`{name}`"),
            TokenKind::Number(value) => return write!(f, "`{value}`"),
            TokenKind::Float(bits) => return write!(f, "`{}`", f64::from_bits(*bits)),
            TokenKind::StringLit(bytes) => {
                return write!(f, "\"{}\"", String::from_utf8_lossy(bytes));
            }
            TokenKind::LocalRef { number, forward } => {
                return write!(f, "`{number}{}`", if *forward { 'f' } else { 'b' });
            }
            TokenKind::Comma => ",",
            TokenKind::LParen => "(",
            TokenKind::RParen => ")",
            TokenKind::LBracket => "[",
            TokenKind::RBracket => "]",
            TokenKind::Percent => "%",
            TokenKind::Colon => ":",
            TokenKind::Plus => "+",
            TokenKind::Minus => "-",
            TokenKind::Star => "*",
            TokenKind::Slash => "/",
            TokenKind::ShiftLeft => "<<",
            TokenKind::ShiftRight => ">>",
            TokenKind::Amp => "&",
            TokenKind::Pipe => "|",
            TokenKind::Caret => "^",
            TokenKind::Tilde => "~",
            TokenKind::EqEq => "==",
            TokenKind::Ne => "!=",
            TokenKind::Lt => "<",
            TokenKind::Gt => ">",
            TokenKind::Le => "<=",
            TokenKind::Ge => ">=",
            TokenKind::LogicalAnd => "&&",
            TokenKind::LogicalOr => "||",
            TokenKind::Bang => "!",
            TokenKind::Eq => "=",
            TokenKind::At => "@",
            TokenKind::Newline => return write!(f, "the end of the line"),
            TokenKind::Eof => return write!(f, "the end of the input"),
        };
        write!(f, "`{text}`")
    }
}

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    line: usize,
    column: usize,
}

/// Parse `source`; `n64` selects the N64 register names (`$a4`-`$a7` are
/// `$8`-`$11`, and `$t0`-`$t7` name `$12`-`$15`, `$t4`-`$t7` being aliases).
pub fn parse(source: &str, n64: bool) -> Result<Vec<Statement>, AsmError> {
    let tokens = lex(source)?;
    Parser {
        tokens,
        n64,
        pos: 0,
        expression_depth: 0,
        binary_nodes: 0,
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

        if ch.is_ascii_digit()
            && let Some(end) = float_literal_end(&chars, i)
        {
            let text: String = chars[i..end].iter().collect();
            let value: f64 = text.parse().map_err(|_| {
                AsmError::at(
                    line,
                    i - line_start + 1,
                    format!("invalid float literal {text}"),
                )
            })?;
            tokens.push(Token {
                kind: TokenKind::Float(value.to_bits()),
                line,
                column: i - line_start + 1,
            });
            i = end;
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
            while i < chars.len()
                && (chars[i] == '_'
                    || chars[i].is_ascii_digit()
                    || (base == 16 && chars[i].is_ascii_hexdigit()))
            {
                i += 1;
            }
            let digits: String = chars[digit_start..i]
                .iter()
                .filter(|c| **c != '_')
                .collect();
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
                    let number = u32::try_from(value).map_err(|_| {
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

/// End of a decimal floating-point literal (`1.5`, `2e3`, `1.5e-2`) starting
/// at `start`, if there is one.
fn float_literal_end(chars: &[char], start: usize) -> Option<usize> {
    let mut i = start;
    while chars.get(i).is_some_and(|c| c.is_ascii_digit()) {
        i += 1;
    }
    let mut is_float = false;
    if chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        is_float = true;
        i += 1;
        while chars.get(i).is_some_and(|c| c.is_ascii_digit()) {
            i += 1;
        }
    }
    if matches!(chars.get(i), Some('e' | 'E')) {
        let mut j = i + 1;
        if matches!(chars.get(j), Some('+' | '-')) {
            j += 1;
        }
        if chars.get(j).is_some_and(|c| c.is_ascii_digit()) {
            while chars.get(j).is_some_and(|c| c.is_ascii_digit()) {
                j += 1;
            }
            return Some(j);
        }
    }
    if is_float { Some(i) } else { None }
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

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    expression_depth: usize,
    binary_nodes: usize,
    n64: bool,
}

const MAX_EXPRESSION_DEPTH: usize = 128;
/// Most binary operators in one expression.
const MAX_BINARY_NODES: usize = 1024;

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
                        let number = u32::try_from(*number).map_err(|_| {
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
        let directive = self.advance();
        let name = name.to_ascii_lowercase();
        match name.as_str() {
            ".text" => Ok(Directive::Section(".text".into())),
            ".data" => Ok(Directive::Section(".data".into())),
            ".rodata" => Ok(Directive::Section(".rodata".into())),
            ".bss" => Ok(Directive::Section(".bss".into())),
            ".sdata" => Ok(Directive::Section(".sdata".into())),
            ".sbss" => Ok(Directive::Section(".sbss".into())),
            ".section" => {
                let token = self.advance();
                let section = match token.kind {
                    TokenKind::Ident(name) => name,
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
                self.skip_to_end_of_statement();
                Ok(Directive::Section(section))
            }
            ".global" | ".globl" | ".weak" => {
                let mut names = Vec::new();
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
                Ok(Directive::Global(names))
            }
            ".align" | ".p2align" => {
                let power = self.parse_expr()?;
                let (fill, max) = self.parse_optional_fill()?;
                Ok(Directive::Align { power, fill, max })
            }
            ".balign" => {
                let alignment = self.parse_expr()?;
                let (fill, max) = self.parse_optional_fill()?;
                Ok(Directive::Balign {
                    alignment,
                    fill,
                    max,
                })
            }
            ".byte" => Ok(Directive::Byte(self.parse_expr_list()?)),
            ".short" | ".hword" | ".2byte" => Ok(Directive::Short(self.parse_expr_list()?)),
            ".word" | ".long" | ".4byte" | ".int" => Ok(Directive::Word(self.parse_expr_list()?)),
            ".dword" | ".quad" | ".8byte" => Ok(Directive::Dword(self.parse_expr_list()?)),
            ".dc.b" => Ok(Directive::Byte(self.parse_expr_list()?)),
            ".dc.w" => Ok(Directive::Short(self.parse_expr_list()?)),
            ".dc.l" => Ok(Directive::Word(self.parse_expr_list()?)),
            ".dc.s" => Ok(Directive::Float(self.parse_expr_list()?)),
            ".dc.d" => Ok(Directive::Double(self.parse_expr_list()?)),
            ".ds.b" | ".ds.w" | ".ds.l" => {
                let unit: i64 = match name.as_str() {
                    ".ds.b" => 1,
                    ".ds.w" => 2,
                    _ => 4,
                };
                let count = self.parse_expr()?;
                let size = Expr::Binary {
                    op: BinaryOp::Mul,
                    lhs: Box::new(count),
                    rhs: Box::new(Expr::Const(unit.into())),
                };
                Ok(Directive::Space { size, fill: None })
            }
            ".float" | ".single" => Ok(Directive::Float(self.parse_expr_list()?)),
            ".double" => Ok(Directive::Double(self.parse_expr_list()?)),
            ".space" | ".skip" | ".zero" => {
                let size = self.parse_expr()?;
                let fill = if self.eat_comma() {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(Directive::Space { size, fill })
            }
            ".insn" => {
                self.expect_end_of_statement()?;
                Ok(Directive::Insn)
            }
            ".line" => {
                if !self.at_end_of_statement() {
                    self.advance_number()?;
                }
                self.expect_end_of_statement()?;
                Ok(Directive::Ignored)
            }
            ".warning" | ".print" => {
                if name == ".warning" && self.at_end_of_statement() {
                    return Ok(Directive::Ignored);
                }
                let token = self.advance();
                if !matches!(token.kind, TokenKind::StringLit(_)) {
                    return Err(AsmError::at(
                        token.line,
                        token.column,
                        format!("{name} expects a string"),
                    ));
                }
                self.expect_end_of_statement()?;
                Ok(Directive::Ignored)
            }
            ".internal" => {
                while !self.at_end_of_statement() {
                    let token = self.advance();
                    if !matches!(token.kind, TokenKind::Ident(_)) {
                        return Err(AsmError::at(token.line, token.column, "expected a symbol"));
                    }
                    if !self.eat_comma() {
                        break;
                    }
                }
                self.expect_end_of_statement()?;
                Ok(Directive::Ignored)
            }
            ".org" => {
                let offset = self.parse_expr()?;
                let fill = if self.eat_comma() {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                Ok(Directive::Org { offset, fill })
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
            ".rept" => Ok(Directive::Rept(self.parse_expr()?)),
            ".endr" => Ok(Directive::Endr),
            ".ascii" => Ok(Directive::Ascii(self.parse_string_list()?)),
            ".asciz" | ".asciiz" | ".string" => Ok(Directive::Asciz(self.parse_string_list()?)),
            ".equ" | ".equiv" => self.parse_equ(),
            ".set" => {
                // `.set sym, expr` defines a symbol; `.set option` changes state.
                let option_with_value = matches!(
                    &self.cur().kind,
                    TokenKind::Ident(name) if matches!(name.as_str(), "at" | "fp" | "arch")
                ) && matches!(
                    self.tokens.get(self.pos + 1).map(|t| &t.kind),
                    Some(TokenKind::Eq)
                );
                if !option_with_value
                    && matches!(self.cur().kind, TokenKind::Ident(_))
                    && matches!(
                        self.tokens.get(self.pos + 1).map(|t| &t.kind),
                        Some(TokenKind::Comma) | Some(TokenKind::Eq)
                    )
                {
                    return self.parse_equ();
                }
                self.parse_set(&directive, "")
            }
            ".module" => self.parse_set(&directive, "module"),
            ".type" | ".size" | ".file" | ".ident" | ".end" | ".ent" | ".frame" | ".mask"
            | ".fmask" | ".extern" | ".local" | ".hidden" | ".protected" | ".nan" | ".abicalls"
            | ".loc" | ".cfi_startproc" | ".cfi_endproc" => {
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            _ => Err(AsmError::at(
                directive.line,
                directive.column,
                format!("unsupported MIPS directive `{name}`"),
            )),
        }
    }

    fn parse_equ(&mut self) -> Result<Directive, AsmError> {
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
            let _ = self.eat_eq();
        }
        let value = self.parse_expr()?;
        Ok(Directive::Equ {
            name: symbol,
            value,
        })
    }

    /// `.set`/`.module` options.  `prefix` is `"module"` for `.module`, which
    /// accepts a smaller set.
    fn parse_set(&mut self, directive: &Token, prefix: &str) -> Result<Directive, AsmError> {
        let token = self.advance();
        let word = match token.kind {
            TokenKind::Ident(word) => word.to_ascii_lowercase(),
            other => {
                return Err(AsmError::at(
                    token.line,
                    token.column,
                    format!("expected `.set` option, got {other}"),
                ));
            }
        };
        let unsupported = |what: &str| {
            Err(AsmError::at(
                directive.line,
                directive.column,
                format!("unsupported {what} `{word}`"),
            ))
        };
        let option = match word.as_str() {
            "reorder" => SetOption::Reorder(true),
            "noreorder" => SetOption::Reorder(false),
            "macro" => SetOption::Macro(true),
            "nomacro" => SetOption::Macro(false),
            "noat" => SetOption::At(None),
            "at" => {
                if self.eat_eq() {
                    let line = self.line();
                    let column = self.column();
                    match self.advance().kind {
                        TokenKind::Ident(name) => match parse_gpr(&name, self.n64) {
                            Some(reg) => SetOption::At(Some(reg)),
                            None => {
                                return Err(AsmError::at(line, column, "expected register"));
                            }
                        },
                        _ => return Err(AsmError::at(line, column, "expected register")),
                    }
                } else {
                    SetOption::At(Some(1))
                }
            }
            "push" => SetOption::Push,
            "pop" => SetOption::Pop,
            "fp" | "fp32" | "fp64" | "fpxx" if prefix == "module" || word == "fp" => {
                let mode = if word == "fp" {
                    if !self.eat_eq() {
                        // `.module fp=...` and `.set fp=...` both use `=`.
                        return Err(self.error("expected `=` after `fp`"));
                    }
                    let token = self.advance();
                    match token.kind {
                        TokenKind::Number(32) => FpMode::Fp32,
                        TokenKind::Number(64) => FpMode::Fp64,
                        TokenKind::Ident(name) if name.eq_ignore_ascii_case("xx") => FpMode::Fpxx,
                        _ => {
                            return Err(AsmError::at(
                                token.line,
                                token.column,
                                "expected 32, 64 or xx",
                            ));
                        }
                    }
                } else if word == "fp32" {
                    FpMode::Fp32
                } else if word == "fp64" {
                    FpMode::Fp64
                } else {
                    FpMode::Fpxx
                };
                SetOption::Fp(mode)
            }
            "arch" if self.eat_eq() => {
                let token = self.advance();
                let name = match &token.kind {
                    TokenKind::Ident(name) => name.to_ascii_lowercase(),
                    _ => String::new(),
                };
                if name == "octeon" {
                    let plus = matches!(self.cur().kind, TokenKind::Plus);
                    if plus {
                        self.advance();
                    }
                    self.expect_end_of_statement()?;
                    return Ok(Directive::Set(SetOption::Octeon { plus }));
                }
                match MipsArch::parse(&name) {
                    Some(arch) => SetOption::Arch(arch),
                    None => {
                        return Err(AsmError::at(
                            token.line,
                            token.column,
                            "unknown architecture",
                        ));
                    }
                }
            }
            "dsp" | "dspr2" | "msa" | "mt" | "virt" | "ginv" | "crc" | "micromips" | "nodsp"
            | "nomsa" | "nomt" | "novirt" | "noginv" | "nocrc" | "nomicromips" => {
                let on = !word.starts_with("no");
                let name = word.trim_start_matches("no");
                let ext = match name {
                    "dsp" if on => MipsExt::DSP,
                    // Disabling `dsp` also disables the later revisions.
                    "dsp" => MipsExt::DSP.with(MipsExt::DSPR2).with(MipsExt::DSPR3),
                    "dspr2" => MipsExt::DSP.with(MipsExt::DSPR2),
                    "msa" => MipsExt::MSA,
                    "mt" => MipsExt::MT,
                    "virt" => MipsExt::VIRT,
                    "ginv" => MipsExt::GINV,
                    "crc" => MipsExt::CRC,
                    _ => MipsExt::MICROMIPS,
                };
                SetOption::Ext { on, ext }
            }
            "oddspreg" | "nooddspreg" => SetOption::Ext {
                on: word == "nooddspreg",
                ext: MipsExt::NOODDSPREG,
            },
            "mips3d" | "nomips3d" | "nomips16" | "hardfloat" => SetOption::Ignored,
            "mips16" | "softfloat" => {
                return unsupported("(unimplemented ISA extension) option");
            }
            "mips0" => SetOption::ResetArch,
            other => match MipsArch::parse(other) {
                Some(arch) => SetOption::Arch(arch),
                None => return unsupported("`.set` option"),
            },
        };
        self.skip_to_end_of_statement();
        Ok(Directive::Set(option))
    }
    /// `[, fill] [, max-skip]`; the fill may be left empty (`, , 2`).
    fn parse_optional_fill(&mut self) -> Result<(Option<Expr>, Option<Expr>), AsmError> {
        if !self.eat_comma() {
            return Ok((None, None));
        }
        let fill = if self.cur().kind == TokenKind::Comma {
            None
        } else {
            Some(self.parse_expr()?)
        };
        let max = if self.eat_comma() {
            Some(self.parse_expr()?)
        } else {
            None
        };
        Ok((fill, max))
    }

    fn parse_expr_list(&mut self) -> Result<Vec<Expr>, AsmError> {
        let mut values = Vec::new();
        loop {
            values.push(self.parse_expr()?);
            if !self.eat_comma() {
                break;
            }
        }
        if values.is_empty() {
            return Err(self.error("expected expression"));
        }
        Ok(values)
    }

    fn advance_number(&mut self) -> Result<(), AsmError> {
        let token = self.advance();
        match token.kind {
            TokenKind::Number(_) => Ok(()),
            _ => Err(AsmError::at(token.line, token.column, "expected a number")),
        }
    }

    fn parse_string_list(&mut self) -> Result<Vec<Vec<u8>>, AsmError> {
        let mut values = Vec::new();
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
        let mut operands = Vec::new();
        let mut numeric = 0u32;
        if !self.at_end_of_statement() {
            loop {
                if let TokenKind::Ident(name) = &self.cur().kind
                    && name.len() > 1
                    && name.starts_with('$')
                    && name[1..].chars().all(|c| c.is_ascii_digit())
                    && operands.len() < 32
                {
                    numeric |= 1 << operands.len();
                }
                let operand = self.parse_operand()?;
                // `$16-$18` in a register list stands for `$16, $17, $18`.
                if is_register_list_insn(&mnemonic)
                    && let Operand::Gpr(first) = operand
                    && self.cur().kind == TokenKind::Minus
                {
                    self.advance();
                    let last = self.parse_register_operand()?;
                    if first <= last {
                        operands.extend((first..=last).map(Operand::Gpr));
                    } else {
                        operands.extend([Operand::Gpr(first), Operand::Gpr(last)]);
                    }
                } else {
                    operands.push(operand);
                }
                if !self.eat_comma() {
                    break;
                }
            }
        }
        // The registers before the memory operand of `lwm32` & co form one list.
        if is_register_list_insn(&mnemonic) && operands.len() >= 2 {
            let split = operands.len() - 1;
            if operands[..split]
                .iter()
                .all(|o| matches!(o, Operand::Gpr(_)))
            {
                let regs = operands[..split]
                    .iter()
                    .map(|o| match o {
                        Operand::Gpr(r) => *r,
                        _ => 0,
                    })
                    .collect();
                operands.splice(..split, [Operand::RegList(regs)]);
                numeric = 0;
            }
        }
        Ok(Instruction {
            mnemonic: mnemonic.to_ascii_lowercase(),
            operands,
            numeric,
        })
    }

    fn parse_operand(&mut self) -> Result<Operand, AsmError> {
        if let TokenKind::Ident(name) = &self.cur().kind
            && let Some(operand) = parse_register(name, self.n64)
        {
            let numeric_reg = match (&operand, self.cur().kind.clone()) {
                (Operand::Gpr(n), TokenKind::Ident(text))
                    if text.len() > 1 && text[1..].chars().all(|c| c.is_ascii_digit()) =>
                {
                    Some(*n)
                }
                _ => None,
            };
            self.advance();
            // `$4[1]` is another spelling of `$w4[1]`.
            let operand = match (operand, numeric_reg) {
                (Operand::Gpr(_), Some(n)) if self.cur().kind == TokenKind::LBracket => {
                    Operand::Wreg(n)
                }
                (other, _) => other,
            };
            if let Operand::Wreg(reg) = operand
                && self.cur().kind == TokenKind::LBracket
            {
                self.advance();
                let lane = match &self.cur().kind {
                    TokenKind::Ident(name) if parse_gpr(name, self.n64).is_some() => {
                        Lane::Reg(self.parse_register_operand()?)
                    }
                    _ => Lane::Imm(self.parse_expr()?),
                };
                self.expect_kind(&TokenKind::RBracket)?;
                return Ok(Operand::Wlane { reg, lane });
            }
            if let Operand::Gpr(index) = operand
                && self.is_parenthesized_register()
            {
                self.advance();
                let base = self.parse_register_operand()?;
                self.expect_rparen()?;
                return Ok(Operand::Index { index, base });
            }
            return Ok(operand);
        }

        // `(reg)` is a zero-offset memory operand.  A parenthesised
        // expression such as `(1 + 2)` starts with the same token, so only
        // take the memory form when the next two tokens are `register )`.
        if self.is_parenthesized_register() {
            self.advance(); // (
            let base = self.parse_register_operand()?;
            self.expect_rparen()?;
            return Ok(Operand::Mem {
                offset: Expr::Const(0),
                base,
            });
        }

        let offset = self.parse_expr()?;
        if self.eat_lparen() {
            let base = self.parse_register_operand()?;
            self.expect_rparen()?;
            Ok(Operand::Mem { offset, base })
        } else {
            Ok(Operand::Expr(offset))
        }
    }

    fn parse_register_operand(&mut self) -> Result<u8, AsmError> {
        let line = self.line();
        let column = self.column();
        match self.advance().kind {
            TokenKind::Ident(name) => parse_gpr(&name, self.n64).ok_or_else(|| {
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
        parse_gpr(name, self.n64).is_some()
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

    fn eat_eq(&mut self) -> bool {
        self.eat_kind(&TokenKind::Eq)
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
        if self.expression_depth == 0 {
            self.binary_nodes = 0;
        }
        self.parse_logical_or()
    }

    /// Left-associative chains build deep trees without parser recursion;
    /// bound them so later passes (and `Drop`) cannot overflow the stack.
    fn count_binary_node(&mut self) -> Result<(), AsmError> {
        self.binary_nodes += 1;
        if self.binary_nodes > MAX_BINARY_NODES {
            return Err(self.error(format!(
                "expression has more than {MAX_BINARY_NODES} operators"
            )));
        }
        Ok(())
    }

    fn parse_logical_or(&mut self) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_logical_and()?;
        while self.cur().kind == TokenKind::LogicalOr {
            self.advance();
            let rhs = self.parse_logical_and()?;
            self.count_binary_node()?;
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
            self.count_binary_node()?;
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
            self.count_binary_node()?;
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
            self.count_binary_node()?;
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
            self.count_binary_node()?;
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
            self.count_binary_node()?;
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
            TokenKind::Float(bits) => Ok(Expr::Float(bits)),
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
                    "higher" => RelocKind::Higher,
                    "highest" => RelocKind::Highest,
                    _ => {
                        return Err(AsmError::at(
                            line,
                            column,
                            format!(
                                "unsupported relocation operator `%{name}` \
                                 (PIC, GOT and TLS relocations need a linker)"
                            ),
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

/// Map a general register name (`$4`, `$a0`, `$fp`, ...) to its number.
pub fn parse_gpr(name: &str, n64: bool) -> Option<u8> {
    let lower = name.strip_prefix('$')?.to_ascii_lowercase();
    if let Some(first) = lower.chars().next()
        && first.is_ascii_digit()
    {
        let value: u32 = lower.parse().ok()?;
        return u8::try_from(value).ok().filter(|v| *v < 32);
    }
    let reg = match lower.as_str() {
        "zero" => 0,
        "at" => 1,
        "v0" => 2,
        "v1" => 3,
        "a0" => 4,
        "a1" => 5,
        "a2" => 6,
        "a3" => 7,
        "a4" | "a5" | "a6" | "a7" if n64 => 8 + (lower.as_bytes()[1] - b'4'),
        "t0" | "t1" | "t2" | "t3" if n64 => 12 + (lower.as_bytes()[1] - b'0'),
        "t4" | "t5" | "t6" | "t7" if n64 => 12 + (lower.as_bytes()[1] - b'4'),
        "t0" => 8,
        "t1" => 9,
        "t2" => 10,
        "t3" => 11,
        "t4" => 12,
        "t5" => 13,
        "t6" => 14,
        "t7" => 15,
        "s0" => 16,
        "s1" => 17,
        "s2" => 18,
        "s3" => 19,
        "s4" => 20,
        "s5" => 21,
        "s6" => 22,
        "s7" => 23,
        "t8" => 24,
        "t9" => 25,
        "k0" => 26,
        "k1" => 27,
        "gp" => 28,
        "sp" => 29,
        "fp" | "s8" => 30,
        "ra" => 31,
        _ => return None,
    };
    Some(reg)
}

/// Map a register operand name to an operand: GPR, FPR (`$f0`), condition
/// code (`$fcc0`) or DSP accumulator (`$ac0`).
/// The load and store multiple instructions of microMIPS, which take a register list.
fn is_register_list_insn(mnemonic: &str) -> bool {
    matches!(
        mnemonic.to_ascii_lowercase().as_str(),
        "lwm32" | "swm32" | "lwm16" | "swm16" | "lwm" | "swm"
    )
}

pub fn parse_register(name: &str, n64: bool) -> Option<Operand> {
    if let Some(reg) = parse_gpr(name, n64) {
        return Some(Operand::Gpr(reg));
    }
    let lower = name.strip_prefix('$')?.to_ascii_lowercase();
    let numbered = |prefix: &str, limit: u32| -> Option<u8> {
        let digits = lower.strip_prefix(prefix)?;
        if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        u8::try_from(digits.parse::<u32>().ok().filter(|v| *v < limit)?).ok()
    };
    if let Some(n) = numbered("fcc", 8) {
        return Some(Operand::Fcc(n));
    }
    if let Some(n) = numbered("ac", 4) {
        return Some(Operand::Acc(n));
    }
    if let Some(n) = numbered("w", 32) {
        return Some(Operand::Wreg(n));
    }
    if let Some(n) = [
        "msair",
        "msacsr",
        "msaaccess",
        "msasave",
        "msamodify",
        "msarequest",
        "msamap",
        "msaunmap",
    ]
    .iter()
    .position(|c| *c == lower)
    {
        return Some(Operand::Msac(n as u8));
    }
    numbered("f", 32).map(Operand::Fpr)
}

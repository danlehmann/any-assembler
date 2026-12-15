//! Lexer and parser for the PowerPC backend.
//!
//! The syntax follows LLVM's PowerPC assembly parser for ELF targets: `#`
//! starts a comment, `;` separates statements, registers are written
//! `%r3`/`%f1`/`%v2`/`%vs3`/`%cr1` or as plain numbers (LLVM treats them all as
//! immediates and checks the value against the operand's register class),
//! and `4*cr1+eq` style expressions name condition register bits.

use crate::AsmError;

use super::ast::{
    BinaryOp, Directive, Expr, Instruction, Label, Modifier, Operand, Statement, StatementKind,
    UnaryOp,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TokenKind {
    Ident(String),
    Number(i128),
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

#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    line: usize,
    column: usize,
}

pub fn parse(source: &str) -> Result<Vec<Statement>, AsmError> {
    let tokens = lex(source)?;
    let mut statements = Vec::new();
    Parser {
        tokens,
        pos: 0,
        expression_depth: 0,
        registers: 0,
    }
    .parse_program(&mut statements, 0)?;
    Ok(statements)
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
    /// How many `%reg` primaries have been parsed so far.
    registers: usize,
}

const MAX_EXPRESSION_DEPTH: usize = 128;
/// Upper bound on the statements `.rept` may expand to.
const MAX_STATEMENTS: usize = 1 << 20;
const MAX_REPT_DEPTH: usize = 16;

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

    fn peek(&self, n: usize) -> Option<&TokenKind> {
        self.tokens.get(self.pos + n).map(|t| &t.kind)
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
            Err(self.error(format!(
                "unexpected {:?} at end of statement",
                self.cur().kind
            )))
        }
    }

    fn skip_to_end_of_statement(&mut self) {
        while !self.at_end_of_statement() {
            self.advance();
        }
    }

    fn parse_program(
        mut self,
        statements: &mut Vec<Statement>,
        rept_depth: usize,
    ) -> Result<(), AsmError> {
        loop {
            self.skip_newlines();
            if matches!(self.cur().kind, TokenKind::Eof) {
                break;
            }
            if statements.len() > MAX_STATEMENTS {
                return Err(self.error(format!("more than {MAX_STATEMENTS} statements")));
            }

            // Labels, possibly several, before the statement proper.
            loop {
                let (line, column) = (self.line(), self.column());
                match (&self.cur().kind, self.peek(1)) {
                    (TokenKind::Ident(name), Some(TokenKind::Colon)) => {
                        let label = Label::Named(name.clone());
                        self.advance();
                        self.advance();
                        statements.push(Statement {
                            kind: StatementKind::Label(label),
                            line,
                            column,
                        });
                    }
                    (TokenKind::Number(number), Some(TokenKind::Colon)) => {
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
                    }
                    _ => break,
                }
            }
            if self.at_end_of_statement() {
                continue;
            }

            let line = self.line();
            let column = self.column();
            let kind = match self.cur().kind.clone() {
                TokenKind::Ident(name) if name.eq_ignore_ascii_case(".rept") => {
                    self.advance();
                    self.parse_rept(statements, rept_depth)?;
                    continue;
                }
                TokenKind::Ident(name) if name.eq_ignore_ascii_case(".endr") => {
                    return Err(AsmError::at(line, column, ".endr without .rept"));
                }
                TokenKind::Ident(name) if name.starts_with('.') => {
                    StatementKind::Directive(self.parse_directive(name)?)
                }
                TokenKind::Ident(name) if self.peek(1) == Some(&TokenKind::Eq) => {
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
                        format!("expected directive or instruction, got {other:?}"),
                    ));
                }
            };
            statements.push(Statement { kind, line, column });
            self.expect_end_of_statement()?;
        }
        Ok(())
    }

    /// `.rept count` ... `.endr`: parse the body `count` times.
    fn parse_rept(
        &mut self,
        statements: &mut Vec<Statement>,
        rept_depth: usize,
    ) -> Result<(), AsmError> {
        let (line, column) = (self.line(), self.column());
        if rept_depth >= MAX_REPT_DEPTH {
            return Err(AsmError::at(line, column, ".rept nesting is too deep"));
        }
        let count = match self.parse_expr()? {
            Expr::Const(value) if value >= 0 => value,
            _ => {
                return Err(AsmError::at(
                    line,
                    column,
                    ".rept count must be a non-negative constant",
                ));
            }
        };
        self.expect_end_of_statement()?;
        let start = self.pos;
        let mut depth = 1usize;
        let mut end = None;
        let mut i = start;
        while i < self.tokens.len() {
            if let TokenKind::Ident(name) = &self.tokens[i].kind {
                if name.eq_ignore_ascii_case(".rept") {
                    depth += 1;
                } else if name.eq_ignore_ascii_case(".endr") {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
            }
            i += 1;
        }
        let Some(end) = end else {
            return Err(AsmError::at(line, column, ".rept without matching .endr"));
        };
        let mut body: Vec<Token> = self.tokens[start..end].to_vec();
        let last = self.tokens[end].clone();
        body.push(Token {
            kind: TokenKind::Eof,
            ..last
        });
        self.pos = end + 1;
        for _ in 0..count {
            if statements.len() > MAX_STATEMENTS {
                return Err(AsmError::at(
                    line,
                    column,
                    format!(".rept expands to more than {MAX_STATEMENTS} statements"),
                ));
            }
            Parser {
                tokens: body.clone(),
                pos: 0,
                expression_depth: 0,
                registers: 0,
            }
            .parse_program(statements, rept_depth + 1)?;
            if body.len() <= 1 {
                break;
            }
        }
        Ok(())
    }

    fn parse_directive(&mut self, name: String) -> Result<Directive, AsmError> {
        let directive = self.advance();
        let name = name.to_ascii_lowercase();
        let data = |size: u8, this: &mut Self| -> Result<Directive, AsmError> {
            Ok(Directive::Data {
                size,
                values: this.parse_expr_list()?,
            })
        };
        match name.as_str() {
            ".text" => Ok(Directive::Section {
                name: ".text".into(),
                executable: Some(true),
            }),
            ".data" | ".bss" | ".rodata" => Ok(Directive::Section {
                name: name.clone(),
                executable: Some(false),
            }),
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
                            format!("expected section name, got {other:?}"),
                        ));
                    }
                };
                let mut executable = None;
                if self.eat_comma()
                    && let TokenKind::StringLit(flags) = self.cur().kind.clone()
                {
                    self.advance();
                    executable = Some(flags.contains(&b'x'));
                }
                self.skip_to_end_of_statement();
                Ok(Directive::Section {
                    name: section,
                    executable,
                })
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
                                format!("expected symbol name, got {other:?}"),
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
                let (fill, max) = self.parse_fill_and_max()?;
                Ok(Directive::Align { power, fill, max })
            }
            ".balign" => {
                let alignment = self.parse_expr()?;
                let (fill, max) = self.parse_fill_and_max()?;
                Ok(Directive::Balign {
                    alignment,
                    fill,
                    max,
                })
            }
            ".byte" => data(1, self),
            ".short" | ".word" | ".2byte" | ".value" => data(2, self),
            ".long" | ".int" | ".4byte" => data(4, self),
            ".quad" | ".8byte" => data(8, self),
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
                            format!("expected symbol name, got {other:?}"),
                        ));
                    }
                };
                if !self.eat_comma() {
                    return Err(self.error("expected `,`"));
                }
                let value = self.parse_expr()?;
                Ok(Directive::Equ {
                    name: symbol,
                    value,
                })
            }
            ".type" | ".file" | ".ident" | ".size" | ".local" | ".hidden" | ".protected"
            | ".internal" | ".machine" | ".abiversion" | ".localentry" | ".previous" => {
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            _ => Err(AsmError::at(
                directive.line,
                directive.column,
                format!("unsupported PowerPC directive `{name}`"),
            )),
        }
    }

    fn parse_fill_and_max(&mut self) -> Result<(Option<Expr>, Option<Expr>), AsmError> {
        let mut fill = None;
        let mut max = None;
        if self.eat_comma() {
            if !matches!(self.cur().kind, TokenKind::Comma) {
                fill = Some(self.parse_expr()?);
            }
            if self.eat_comma() {
                max = Some(self.parse_expr()?);
            }
        }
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
        Ok(values)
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
                        format!("expected string literal, got {other:?}"),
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
        let mut mnemonic = mnemonic.to_ascii_lowercase();
        // A `+` or `-` right after the mnemonic is a branch prediction hint,
        // whether or not a space separates them (`bne+ x`, `bne -8`).
        if let Some(sign) = match self.cur().kind {
            TokenKind::Plus => Some('+'),
            TokenKind::Minus => Some('-'),
            _ => None,
        } {
            self.advance();
            mnemonic.push(sign);
            // LLVM rejects `bne+ -4`, though `bne- -4` is fine.
            if sign == '+' && self.cur().kind == TokenKind::Minus {
                return Err(self.error("unexpected `-` after a `+` branch hint"));
            }
        }
        let mut operands = Vec::new();
        if !self.at_end_of_statement() {
            loop {
                operands.push(self.parse_operand()?);
                if !self.eat_comma() {
                    break;
                }
            }
        }
        Ok(Instruction { mnemonic, operands })
    }

    /// An expression in which a `%reg` register name, if any, stands alone.
    fn parse_operand_expr(&mut self) -> Result<Expr, AsmError> {
        let (start, registers) = (self.pos, self.registers);
        let expr = self.parse_expr()?;
        if self.registers != registers && self.pos - start != 2 {
            return Err(
                self.error("unexpected token: a register name cannot be part of an expression")
            );
        }
        Ok(expr)
    }

    fn parse_operand(&mut self) -> Result<Operand, AsmError> {
        let offset = self.parse_operand_expr()?;
        if self.eat_lparen() {
            let base = self.parse_operand_expr()?;
            self.expect_rparen()?;
            Ok(Operand::Mem { offset, base })
        } else {
            Ok(Operand::Expr(offset))
        }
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
            Err(self.error(format!("expected {kind:?}, got {:?}", self.cur().kind)))
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, AsmError> {
        let expr = self.parse_logical_or()?;
        // A modifier after a number or a group covers the whole expression.
        if self.cur().kind == TokenKind::At {
            let kind = self.parse_modifier()?;
            if self.cur().kind == TokenKind::At {
                return Err(self.error("only one `@` modifier is allowed"));
            }
            return Ok(Expr::Modifier {
                kind,
                value: Box::new(expr),
            });
        }
        Ok(expr)
    }

    /// Parse `@name`, the cursor being on the `@`.
    fn parse_modifier(&mut self) -> Result<Modifier, AsmError> {
        let (line, column) = (self.line(), self.column());
        self.advance();
        let TokenKind::Ident(name) = self.advance().kind else {
            return Err(AsmError::at(line, column, "expected modifier after `@`"));
        };
        Ok(match name.to_ascii_lowercase().as_str() {
            "l" => Modifier::Lo,
            "h" => Modifier::Hi,
            "ha" => Modifier::Ha,
            "higher" => Modifier::Higher,
            "highera" => Modifier::HigherA,
            "highest" => Modifier::Highest,
            "highesta" => Modifier::HighestA,
            "pcrel" => Modifier::PcRel,
            other => {
                return Err(AsmError::at(
                    line,
                    column,
                    format!("unsupported relocation modifier `@{other}`"),
                ));
            }
        })
    }

    fn binary_level(
        &mut self,
        next: fn(&mut Self) -> Result<Expr, AsmError>,
        ops: &[(TokenKind, BinaryOp)],
    ) -> Result<Expr, AsmError> {
        let mut lhs = next(self)?;
        while let Some(op) = ops
            .iter()
            .find(|(kind, _)| *kind == self.cur().kind)
            .map(|(_, op)| *op)
        {
            self.advance();
            let rhs = next(self)?;
            lhs = Expr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_logical_or(&mut self) -> Result<Expr, AsmError> {
        self.binary_level(
            Self::parse_logical_and,
            &[(TokenKind::LogicalOr, BinaryOp::LogicalOr)],
        )
    }

    fn parse_logical_and(&mut self) -> Result<Expr, AsmError> {
        self.binary_level(
            Self::parse_relational,
            &[(TokenKind::LogicalAnd, BinaryOp::LogicalAnd)],
        )
    }

    /// Comparisons share one precedence level, as in LLVM.
    fn parse_relational(&mut self) -> Result<Expr, AsmError> {
        self.binary_level(
            Self::parse_additive,
            &[
                (TokenKind::EqEq, BinaryOp::Eq),
                (TokenKind::Ne, BinaryOp::Ne),
                (TokenKind::Lt, BinaryOp::Lt),
                (TokenKind::Gt, BinaryOp::Gt),
                (TokenKind::Le, BinaryOp::Le),
                (TokenKind::Ge, BinaryOp::Ge),
            ],
        )
    }

    fn parse_additive(&mut self) -> Result<Expr, AsmError> {
        self.binary_level(
            Self::parse_bitwise,
            &[
                (TokenKind::Plus, BinaryOp::Add),
                (TokenKind::Minus, BinaryOp::Sub),
            ],
        )
    }

    fn parse_bitwise(&mut self) -> Result<Expr, AsmError> {
        self.binary_level(
            Self::parse_mul_shift,
            &[
                (TokenKind::Amp, BinaryOp::And),
                (TokenKind::Pipe, BinaryOp::Or),
                (TokenKind::Caret, BinaryOp::Xor),
                (TokenKind::Bang, BinaryOp::OrNot),
            ],
        )
    }

    fn parse_mul_shift(&mut self) -> Result<Expr, AsmError> {
        self.binary_level(
            Self::parse_unary,
            &[
                (TokenKind::Star, BinaryOp::Mul),
                (TokenKind::Slash, BinaryOp::Div),
                (TokenKind::Percent, BinaryOp::Mod),
                (TokenKind::ShiftLeft, BinaryOp::Shl),
                (TokenKind::ShiftRight, BinaryOp::Shr),
            ],
        )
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
        let op = match self.cur().kind {
            TokenKind::Plus => UnaryOp::Plus,
            TokenKind::Minus => UnaryOp::Neg,
            TokenKind::Tilde => UnaryOp::Not,
            TokenKind::Bang => UnaryOp::LogicalNot,
            _ => return self.parse_primary(),
        };
        self.advance();
        Ok(Expr::Unary {
            op,
            value: Box::new(self.parse_unary()?),
        })
    }

    fn parse_primary(&mut self) -> Result<Expr, AsmError> {
        let token = self.advance();
        let is_symbol = matches!(token.kind, TokenKind::Ident(_) | TokenKind::LocalRef { .. });
        let mut expr = match token.kind {
            TokenKind::Number(value) => Expr::Const(value),
            TokenKind::LocalRef { number, forward } => Expr::Local { number, forward },
            TokenKind::Ident(name) if name == "." => Expr::CurrentLocation,
            TokenKind::Ident(name) => Expr::Symbol(name),
            TokenKind::LParen => {
                let value = self.parse_expr()?;
                self.expect_rparen()?;
                value
            }
            // `%r3`, `%f1`, `%cr2`, `%lr`: register names are immediates.
            TokenKind::Percent => match self.advance().kind {
                TokenKind::Ident(name) => match register_value(&name) {
                    Some(value) => {
                        self.registers += 1;
                        Expr::Const(value)
                    }
                    None => {
                        return Err(AsmError::at(
                            token.line,
                            token.column,
                            format!("invalid register name `%{name}`"),
                        ));
                    }
                },
                _ => {
                    return Err(AsmError::at(
                        token.line,
                        token.column,
                        "expected register name after `%`",
                    ));
                }
            },
            other => {
                return Err(AsmError::at(
                    token.line,
                    token.column,
                    format!("expected expression, got {other:?}"),
                ));
            }
        };
        // `sym@l`, `sym@ha`, ...
        if self.cur().kind == TokenKind::At && is_symbol {
            let kind = self.parse_modifier()?;
            if self.cur().kind == TokenKind::At {
                return Err(self.error("only one `@` modifier is allowed"));
            }
            expr = Expr::Marked {
                kind,
                value: Box::new(expr),
            };
        }
        Ok(expr)
    }
}

/// The value of a register written with a `%` prefix.
fn register_value(name: &str) -> Option<i128> {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "lr" => return Some(8),
        "ctr" => return Some(9),
        "vrsave" => return Some(256),
        _ => {}
    }
    for (prefix, limit) in [("vs", 64), ("cr", 8), ("r", 32), ("f", 32), ("v", 32)] {
        if let Some(digits) = lower.strip_prefix(prefix)
            && !digits.is_empty()
            && digits.bytes().all(|c| c.is_ascii_digit())
        {
            return digits.parse::<i128>().ok().filter(|v| *v < limit);
        }
    }
    None
}

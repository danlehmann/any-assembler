use crate::error::AsmError;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Number(i64),
    /// A floating-point literal after `#`: `1.5`, `3.5e+0`, `.5`, `0x1p0`.
    Float(f64),
    StringLit(Vec<u8>),
    Comma,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Hash,
    Colon,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LParen,
    RParen,
    Bang,
    Tilde,
    Amp,
    Pipe,
    Caret,
    ShiftLeft,
    ShiftRight,
    EqEq,
    NotEq,
    Lt,
    Gt,
    Le,
    Ge,
    AndAnd,
    OrOr,
    Eq,
    Newline,
    Eof,
}

impl TokenKind {
    /// The token as it reads in source, for error messages.
    pub fn describe(&self) -> String {
        match self {
            TokenKind::Ident(name) => format!("`{name}`"),
            TokenKind::Number(value) => format!("number {value}"),
            TokenKind::Float(value) => format!("number {value}"),
            TokenKind::StringLit(_) => "a string".to_string(),
            TokenKind::Newline => "end of line".to_string(),
            TokenKind::Eof => "end of input".to_string(),
            other => {
                let text = match other {
                    TokenKind::Comma => ",",
                    TokenKind::LBracket => "[",
                    TokenKind::RBracket => "]",
                    TokenKind::LBrace => "{",
                    TokenKind::RBrace => "}",
                    TokenKind::Hash => "#",
                    TokenKind::Colon => ":",
                    TokenKind::Plus => "+",
                    TokenKind::Minus => "-",
                    TokenKind::Star => "*",
                    TokenKind::Slash => "/",
                    TokenKind::Percent => "%",
                    TokenKind::LParen => "(",
                    TokenKind::RParen => ")",
                    TokenKind::Bang => "!",
                    TokenKind::Tilde => "~",
                    TokenKind::Amp => "&",
                    TokenKind::Pipe => "|",
                    TokenKind::Caret => "^",
                    TokenKind::ShiftLeft => "<<",
                    TokenKind::ShiftRight => ">>",
                    TokenKind::EqEq => "==",
                    TokenKind::NotEq => "!=",
                    TokenKind::Lt => "<",
                    TokenKind::Gt => ">",
                    TokenKind::Le => "<=",
                    TokenKind::Ge => ">=",
                    TokenKind::AndAnd => "&&",
                    TokenKind::OrOr => "||",
                    TokenKind::Eq => "=",
                    _ => "?",
                };
                format!("`{text}`")
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
}

/// Split ARM assembly source into tokens, following LLVM's lexical rules:
/// `@` and `//` start a comment, `#` starts one only at the start of a line,
/// and `;` separates statements.
pub fn tokenize(input: &str) -> Result<Vec<Token>, AsmError> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut line = 1;

    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut at_line_start = true;

    let push_newline = |tokens: &mut Vec<Token>, line: usize| {
        if tokens.last().is_none_or(|t| t.kind != TokenKind::Newline) {
            tokens.push(Token {
                kind: TokenKind::Newline,
                line,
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
            push_newline(&mut tokens, line);
            line += 1;
            i += 1;
            at_line_start = true;
            continue;
        }

        // `;` separates statements on one line.
        if ch == ';' {
            push_newline(&mut tokens, line);
            i += 1;
            continue;
        }

        // Line comments: `@`, `//`, and `#` as the first character of a line.
        if ch == '@'
            || (ch == '/' && chars.get(i + 1) == Some(&'/'))
            || (ch == '#' && at_line_start)
        {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        at_line_start = false;

        if ch == '/' && chars.get(i + 1) == Some(&'*') {
            let start_line = line;
            i += 2;
            loop {
                if i + 1 >= chars.len() {
                    return Err(AsmError::new(start_line, "unterminated block comment"));
                }
                if chars[i] == '*' && chars[i + 1] == '/' {
                    i += 2;
                    break;
                }
                if chars[i] == '\n' {
                    line += 1;
                }
                i += 1;
            }
            continue;
        }

        if ch == '"' {
            let (bytes, next) = lex_string(&chars, i, line)?;
            tokens.push(Token {
                kind: TokenKind::StringLit(bytes),
                line,
            });
            i = next;
            continue;
        }

        if ch == '\'' {
            let (value, next) = lex_char(&chars, i, line)?;
            tokens.push(Token {
                kind: TokenKind::Number(value),
                line,
            });
            i = next;
            continue;
        }

        // A floating-point literal after `#` (a sign may come between).
        if (ch.is_ascii_digit() || ch == '.')
            && follows_hash(&tokens)
            && let Some((value, next)) = lex_float(&chars, i)
        {
            tokens.push(Token {
                kind: TokenKind::Float(value),
                line,
            });
            i = next;
            continue;
        }

        // Identifiers: [a-zA-Z_.$][a-zA-Z0-9_.$]*
        if ch.is_ascii_alphabetic() || ch == '_' || ch == '.' || ch == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric()
                    || chars[i] == '_'
                    || chars[i] == '.'
                    || chars[i] == '$')
            {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            tokens.push(Token {
                kind: TokenKind::Ident(s),
                line,
            });
            continue;
        }

        if ch.is_ascii_digit() {
            let (value, next) = lex_number(&chars, i, line)?;
            tokens.push(Token {
                kind: TokenKind::Number(value),
                line,
            });
            i = next;
            continue;
        }

        let two = chars.get(i + 1).copied();
        let double = match (ch, two) {
            ('<', Some('<')) => Some(TokenKind::ShiftLeft),
            ('>', Some('>')) => Some(TokenKind::ShiftRight),
            ('<', Some('=')) => Some(TokenKind::Le),
            ('>', Some('=')) => Some(TokenKind::Ge),
            ('<', Some('>')) => Some(TokenKind::NotEq),
            ('=', Some('=')) => Some(TokenKind::EqEq),
            ('!', Some('=')) => Some(TokenKind::NotEq),
            ('&', Some('&')) => Some(TokenKind::AndAnd),
            ('|', Some('|')) => Some(TokenKind::OrOr),
            _ => None,
        };
        if let Some(kind) = double {
            tokens.push(Token { kind, line });
            i += 2;
            continue;
        }

        let kind = match ch {
            ',' => TokenKind::Comma,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            '#' => TokenKind::Hash,
            ':' => TokenKind::Colon,
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '%' => TokenKind::Percent,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '!' => TokenKind::Bang,
            '~' => TokenKind::Tilde,
            '&' => TokenKind::Amp,
            '|' => TokenKind::Pipe,
            '^' => TokenKind::Caret,
            '<' => TokenKind::Lt,
            '>' => TokenKind::Gt,
            '=' => TokenKind::Eq,
            _ => return Err(AsmError::new(line, format!("unexpected character: '{ch}'"))),
        };
        tokens.push(Token { kind, line });
        i += 1;
    }

    push_newline(&mut tokens, line);
    tokens.push(Token {
        kind: TokenKind::Eof,
        line,
    });

    Ok(tokens)
}

/// Whether the last tokens are `#` or `#` and a sign.
fn follows_hash(tokens: &[Token]) -> bool {
    let kind = |back: usize| {
        tokens
            .len()
            .checked_sub(back)
            .and_then(|index| tokens.get(index))
            .map(|token| &token.kind)
    };
    match kind(1) {
        Some(TokenKind::Hash) => true,
        Some(TokenKind::Plus | TokenKind::Minus) => kind(2) == Some(&TokenKind::Hash),
        _ => false,
    }
}

/// A floating-point literal at `start`: decimal digits with a fraction or an
/// exponent (`1.5`, `.5`, `1e0`, `3.5e+0`; LLVM also takes an exponent with no
/// digits), or a hexadecimal one with a binary exponent (`0x1.8p1`).  `None`
/// for anything else, including a number followed by letters (`1.0f`).
fn lex_float(chars: &[char], start: usize) -> Option<(f64, usize)> {
    let at = |i: usize| chars.get(i).copied().unwrap_or('\0');
    let mut i = start;
    if at(i) == '0' && matches!(at(i + 1), 'x' | 'X') {
        i += 2;
        let mut mantissa = 0.0f64;
        let mut scale = 0i32;
        let mut digits = 0;
        let mut fraction = false;
        loop {
            match at(i) {
                c if c.is_ascii_hexdigit() => {
                    mantissa = mantissa * 16.0 + f64::from(c.to_digit(16)?);
                    if fraction {
                        scale -= 4;
                    }
                    digits += 1;
                }
                '.' if !fraction => fraction = true,
                _ => break,
            }
            i += 1;
        }
        if digits == 0 || !matches!(at(i), 'p' | 'P') {
            return None;
        }
        i += 1;
        let negative = at(i) == '-';
        if matches!(at(i), '+' | '-') {
            i += 1;
        }
        let exponent_start = i;
        let mut exponent = 0i32;
        while at(i).is_ascii_digit() {
            exponent = exponent
                .saturating_mul(10)
                .saturating_add(at(i).to_digit(10)? as i32);
            i += 1;
        }
        if i == exponent_start || at(i).is_ascii_alphanumeric() || at(i) == '_' {
            return None;
        }
        let exponent = if negative { -exponent } else { exponent };
        return Some((mantissa * 2f64.powi(exponent.saturating_add(scale)), i));
    }
    let mut text = String::new();
    let mut is_float = false;
    while at(i).is_ascii_digit() {
        text.push(at(i));
        i += 1;
    }
    if at(i) == '.' {
        is_float = true;
        text.push('.');
        i += 1;
        while at(i).is_ascii_digit() {
            text.push(at(i));
            i += 1;
        }
    }
    if text.is_empty() || text == "." {
        return None;
    }
    // LLVM rejects a leading zero before more digits (`01.5`).
    if text.len() > 1 && text.starts_with('0') && text.as_bytes()[1].is_ascii_digit() {
        return None;
    }
    if matches!(at(i), 'e' | 'E') {
        is_float = true;
        i += 1;
        let mut exponent = String::from("e");
        if matches!(at(i), '+' | '-') {
            exponent.push(at(i));
            i += 1;
        }
        let digits_start = i;
        while at(i).is_ascii_digit() {
            exponent.push(at(i));
            i += 1;
        }
        // An exponent with no digits counts as none.
        if i > digits_start {
            text.push_str(&exponent);
        }
    }
    if !is_float || at(i).is_ascii_alphanumeric() || at(i) == '_' || at(i) == '.' {
        return None;
    }
    text.parse().ok().map(|value| (value, i))
}

/// Integer literal: decimal, `0x` hex, `0b` binary, or octal with a leading
/// `0`.  Values up to 2^64 - 1 are accepted and stored as their 64-bit
/// two's-complement pattern, as LLVM does.
fn lex_number(chars: &[char], start: usize, line: usize) -> Result<(i64, usize), AsmError> {
    let mut i = start;
    let next = chars.get(i + 1).map(|c| c.to_ascii_lowercase());
    let (radix, digits_start) = if chars[i] == '0' && next == Some('x') {
        (16, i + 2)
    } else if chars[i] == '0'
        && next == Some('b')
        && chars.get(i + 2).is_some_and(|c| *c == '0' || *c == '1')
    {
        // `0b` alone is a backward reference to local label 0.
        (2, i + 2)
    } else if chars[i] == '0' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        (8, i + 1)
    } else {
        (10, i)
    };
    i = digits_start;
    while i < chars.len() && chars[i].is_ascii_alphanumeric() {
        // A decimal literal followed by `f`/`b` is a local label reference;
        // leave the suffix for the parser.
        if radix == 10 && matches!(chars[i], 'f' | 'b') {
            let after = chars.get(i + 1);
            if after.is_none_or(|c| !(c.is_ascii_alphanumeric() || *c == '_')) {
                break;
            }
        }
        i += 1;
    }
    let text: String = chars[start..i].iter().collect();
    let digits: String = chars[digits_start..i].iter().collect();
    let value = u64::from_str_radix(&digits, radix)
        .map_err(|_| AsmError::new(line, format!("invalid numeric literal: {text}")))?;
    Ok((value as i64, i))
}

/// Character literal, following LLVM: `\\n`, `\\t`, `\\r`, `\\b`, `\\f` and `\\'` are
/// escapes; any other escaped character stands for itself.
fn lex_char(chars: &[char], start: usize, line: usize) -> Result<(i64, usize), AsmError> {
    let mut i = start + 1;
    let value = match chars.get(i) {
        Some('\\') => {
            i += 1;
            let c = *chars
                .get(i)
                .ok_or_else(|| AsmError::new(line, "unterminated character literal"))?;
            match c {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'b' => '\u{8}',
                'f' => '\u{c}',
                other => other,
            }
        }
        Some(c) if *c != '\n' => *c,
        _ => return Err(AsmError::new(line, "unterminated character literal")),
    };
    i += 1;
    if chars.get(i) != Some(&'\'') {
        return Err(AsmError::new(
            line,
            "character literal must contain exactly one character",
        ));
    }
    Ok((value as i64, i + 1))
}

/// String literal with LLVM's escapes: `\\b \\f \\n \\r \\t \\" \\\\`, up to three
/// octal digits, or `\\x` followed by hex digits.
fn lex_string(chars: &[char], start: usize, line: usize) -> Result<(Vec<u8>, usize), AsmError> {
    let mut i = start + 1;
    let mut bytes = Vec::new();
    loop {
        let c = match chars.get(i) {
            Some('"') => return Ok((bytes, i + 1)),
            Some('\n') | None => return Err(AsmError::new(line, "unterminated string literal")),
            Some(c) => *c,
        };
        if c != '\\' {
            let mut buf = [0; 4];
            bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            i += 1;
            continue;
        }
        i += 1;
        let escape = *chars
            .get(i)
            .ok_or_else(|| AsmError::new(line, "unterminated string literal"))?;
        i += 1;
        let byte = match escape {
            'b' => 0x08,
            'f' => 0x0c,
            'n' => b'\n',
            'r' => b'\r',
            't' => b'\t',
            '"' => b'"',
            '\\' => b'\\',
            '0'..='7' => {
                let mut value = escape.to_digit(8).unwrap();
                let mut count = 1;
                while count < 3 && chars.get(i).is_some_and(|c| ('0'..='7').contains(c)) {
                    value = value * 8 + chars[i].to_digit(8).unwrap();
                    i += 1;
                    count += 1;
                }
                value as u8
            }
            'x' | 'X' => {
                let mut value = 0u32;
                let mut count = 0;
                while let Some(digit) = chars.get(i).and_then(|c| c.to_digit(16)) {
                    value = (value << 4 | digit) & 0xff;
                    i += 1;
                    count += 1;
                }
                if count == 0 {
                    return Err(AsmError::new(line, "invalid \\x escape in string literal"));
                }
                value as u8
            }
            other => {
                return Err(AsmError::new(
                    line,
                    format!("invalid escape sequence \\{other} in string literal"),
                ));
            }
        };
        bytes.push(byte);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind> {
        tokenize(source)
            .unwrap()
            .into_iter()
            .map(|t| t.kind)
            .collect()
    }

    #[test]
    fn numbers_follow_llvm() {
        assert_eq!(kinds("010")[0], TokenKind::Number(8));
        assert_eq!(kinds("0x10")[0], TokenKind::Number(16));
        assert_eq!(kinds("0b101")[0], TokenKind::Number(5));
        assert_eq!(kinds("0xffffffffffffffff")[0], TokenKind::Number(-1));
        assert!(tokenize("08").is_err());
        assert_eq!(
            kinds("1f")[..2],
            [TokenKind::Number(1), TokenKind::Ident("f".into())]
        );
        assert_eq!(
            kinds("0b")[..2],
            [TokenKind::Number(0), TokenKind::Ident("b".into())]
        );
    }

    #[test]
    fn character_literals_follow_llvm() {
        assert_eq!(kinds("'A'")[0], TokenKind::Number(65));
        assert_eq!(kinds("'\\n'")[0], TokenKind::Number(10));
        assert_eq!(kinds("'\\0'")[0], TokenKind::Number(0x30));
        assert_eq!(kinds("'\\''")[0], TokenKind::Number(39));
        assert!(tokenize("'ab'").is_err());
    }

    #[test]
    fn separators_and_comments() {
        assert_eq!(
            kinds("nop ; nop @ comment\n# line comment\nnop"),
            [
                TokenKind::Ident("nop".into()),
                TokenKind::Newline,
                TokenKind::Ident("nop".into()),
                TokenKind::Newline,
                TokenKind::Ident("nop".into()),
                TokenKind::Newline,
                TokenKind::Eof,
            ]
        );
        assert!(tokenize("/* open").is_err());
        assert!(tokenize("\"open").is_err());
    }
}

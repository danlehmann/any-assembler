//! Tokenizer for the AArch64 assembler front end.
//!
//! The source is processed line by line (a `;` also separates statements).
//! Comments are `//` to the end of the line, `/* ... */` within a line, and a
//! `#` as the first character of a line.

use crate::AsmError;

/// A token kind.
#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// An identifier; may contain `.`, `$` and digits (`v0.4s`, `b.eq`).
    Ident(String),
    Int(i128),
    /// A floating point literal.
    Float(f64),
    Str(Vec<u8>),
    /// `1b` / `1f` numeric local label reference.
    LocalRef(u32, bool),
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    EqEq,
    Ne,
    Le,
    Ge,
    AndAnd,
    OrOr,
    Punct(char),
}

/// A token with its 1-based column.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub col: usize,
    /// For integer tokens spelled in hexadecimal or binary, which spelling.
    pub radix: Option<Radix>,
}

/// How a non-decimal integer literal was spelled (LLVM treats them differently in `fmov`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Radix {
    /// `0x...` (lower-case prefix).
    Hex,
    /// `0X...`, `0b...` or `0B...`.
    Other,
    /// A leading-zero literal (octal).
    Octal,
}

fn radix_of(tok: &Tok, text: &str) -> Option<Radix> {
    if !matches!(tok, Tok::Int(_)) || text.len() < 2 {
        return None;
    }
    match &text[..2] {
        "0x" => Some(Radix::Hex),
        "0X" | "0b" | "0B" => Some(Radix::Other),
        t if t.starts_with('0') && t.as_bytes()[1].is_ascii_digit() => Some(Radix::Octal),
        _ => None,
    }
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c == b'.' || c == b'$'
}

fn is_ident_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || c == b'$' || c == b'@'
}

/// Split a source line into statements' token lists (separated by `;`).
pub fn tokenize_line(line: &str, lineno: usize) -> Result<Vec<Vec<Token>>, AsmError> {
    let b = line.as_bytes();
    let mut out: Vec<Vec<Token>> = vec![Vec::new()];
    let mut i = 0;
    let first_nonspace = b.iter().position(|c| !c.is_ascii_whitespace());
    if first_nonspace.map(|p| b[p]) == Some(b'#') {
        return Ok(Vec::new());
    }
    while i < b.len() {
        let c = b[i];
        let col = i + 1;
        let err = |m: &str| AsmError::at(lineno, col, m.to_string());
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            break;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            match line[i + 2..].find("*/") {
                Some(p) => {
                    i += p + 4;
                    continue;
                }
                None => return Err(err("unterminated comment")),
            }
        }
        let cur = out.last_mut().unwrap();
        if c == b';' {
            out.push(Vec::new());
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            let (tok, len) = lex_number(&line[i..]).map_err(|m| err(&m))?;
            let radix = radix_of(&tok, &line[i..]);
            cur.push(Token { tok, col, radix });
            i += len;
            continue;
        }
        if c == b'.'
            && !(cur.is_empty() || matches!(cur.last().map(|t| &t.tok), Some(Tok::Punct(':'))))
            && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())
        {
            // `.5` style floating point literal.
            let (tok, len) = lex_number(&line[i..]).map_err(|m| err(&m))?;
            let radix = radix_of(&tok, &line[i..]);
            cur.push(Token { tok, col, radix });
            i += len;
            continue;
        }
        if is_ident_start(c) {
            let mut j = i + 1;
            while j < b.len() && is_ident_char(b[j]) {
                j += 1;
            }
            cur.push(Token {
                tok: Tok::Ident(line[i..j].to_string()),
                col,
                radix: None,
            });
            i = j;
            continue;
        }
        if c == b'"' {
            let (s, len) = lex_string(&line[i..]).map_err(|m| err(&m))?;
            cur.push(Token {
                tok: Tok::Str(s),
                col,
                radix: None,
            });
            i += len;
            continue;
        }
        if c == b'\'' {
            // Character literal.
            let (v, len) = lex_char(&line[i..]).map_err(|m| err(&m))?;
            cur.push(Token {
                tok: Tok::Int(v),
                col,
                radix: None,
            });
            i += len;
            continue;
        }
        let two = |a: u8, bb: u8| c == a && b.get(i + 1) == Some(&bb);
        let (tok, len) = if two(b'<', b'<') {
            (Tok::Shl, 2)
        } else if two(b'>', b'>') {
            (Tok::Shr, 2)
        } else if two(b'=', b'=') {
            (Tok::EqEq, 2)
        } else if two(b'!', b'=') || two(b'<', b'>') {
            (Tok::Ne, 2)
        } else if two(b'<', b'=') {
            (Tok::Le, 2)
        } else if two(b'>', b'=') {
            (Tok::Ge, 2)
        } else if two(b'&', b'&') {
            (Tok::AndAnd, 2)
        } else if two(b'|', b'|') {
            (Tok::OrOr, 2)
        } else if b"#,[]!{}:=+-*/%&|^~()<>".contains(&c) {
            (Tok::Punct(c as char), 1)
        } else {
            return Err(err(&format!("unexpected character `{}`", c as char)));
        };
        cur.push(Token {
            tok,
            col,
            radix: None,
        });
        i += len;
    }
    out.retain(|s| !s.is_empty());
    Ok(out)
}

fn lex_number(s: &str) -> Result<(Tok, usize), String> {
    let b = s.as_bytes();
    let radix_prefix = |p: &str| s.len() > 2 && s[..2].eq_ignore_ascii_case(p);
    if radix_prefix("0x") {
        let mut j = 2;
        while j < b.len() && b[j].is_ascii_hexdigit() {
            j += 1;
        }
        if j == 2 {
            return Err("invalid hexadecimal literal".into());
        }
        let v = u128::from_str_radix(&s[2..j], 16).map_err(|_| "integer literal too large")?;
        return Ok((
            Tok::Int(i128::from(
                u64::try_from(v).map_err(|_| "literal value out of range")?,
            )),
            j,
        ));
    }
    if radix_prefix("0b") && b[2] != b'f' && b[2] != b'b' && (b[2] == b'0' || b[2] == b'1') {
        let mut j = 2;
        while j < b.len() && (b[j] == b'0' || b[j] == b'1') {
            j += 1;
        }
        let v = u128::from_str_radix(&s[2..j], 2).map_err(|_| "integer literal too large")?;
        return Ok((
            Tok::Int(i128::from(
                u64::try_from(v).map_err(|_| "literal value out of range")?,
            )),
            j,
        ));
    }
    let mut j = 0;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    let int_end = j;
    let mut is_float = false;
    if j < b.len()
        && b[j] == b'.'
        && !b
            .get(j + 1)
            .is_some_and(|c| is_ident_start(*c) && *c != b'.')
    {
        is_float = true;
        j += 1;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
    }
    if j < b.len() && (b[j] == b'e' || b[j] == b'E') {
        let mut k = j + 1;
        if k < b.len() && (b[k] == b'+' || b[k] == b'-') {
            k += 1;
        }
        if k < b.len() && b[k].is_ascii_digit() && (is_float || int_end > 0) {
            while k < b.len() && b[k].is_ascii_digit() {
                k += 1;
            }
            is_float = true;
            j = k;
        }
    }
    if is_float {
        let v: f64 = s[..j]
            .parse()
            .map_err(|_| "invalid floating point literal")?;
        return Ok((Tok::Float(v), j));
    }
    // Local label reference `1b` / `1f`.
    if j < b.len()
        && (b[j] == b'b' || b[j] == b'f')
        && !b.get(j + 1).is_some_and(|c| is_ident_char(*c))
    {
        let n: u32 = s[..j].parse().map_err(|_| "invalid local label")?;
        return Ok((Tok::LocalRef(n, b[j] == b'f'), j + 1));
    }
    let text = &s[..j];
    let v = if text.len() > 1 && text.starts_with('0') {
        u128::from_str_radix(text, 8).map_err(|_| "invalid octal literal")?
    } else {
        text.parse::<u128>()
            .map_err(|_| "integer literal too large")?
    };
    Ok((
        Tok::Int(i128::from(
            u64::try_from(v).map_err(|_| "literal value out of range")?,
        )),
        j,
    ))
}

fn lex_escape(b: &[u8], i: &mut usize) -> Result<u8, String> {
    // `b[*i]` is the character after the backslash.
    let c = *b.get(*i).ok_or("unterminated escape")?;
    *i += 1;
    Ok(match c {
        b'n' => b'\n',
        b't' => b'\t',
        b'r' => b'\r',
        b'b' => 8,
        b'f' => 12,
        b'a' => 7,
        b'v' => 11,
        b'0'..=b'7' => {
            let mut v = (c - b'0') as u32;
            let mut n = 1;
            while n < 3 && b.get(*i).is_some_and(|d| (b'0'..=b'7').contains(d)) {
                v = v * 8 + (b[*i] - b'0') as u32;
                *i += 1;
                n += 1;
            }
            if v > 255 {
                return Err("invalid octal escape sequence (out of range)".into());
            }
            v as u8
        }
        b'x' => {
            let mut v = 0u32;
            let mut n = 0;
            while b.get(*i).is_some_and(|d| d.is_ascii_hexdigit()) {
                v = v.wrapping_mul(16) + (b[*i] as char).to_digit(16).unwrap();
                *i += 1;
                n += 1;
            }
            if n == 0 {
                return Err("invalid hex escape".into());
            }
            v as u8
        }
        other => other,
    })
}

fn lex_string(s: &str) -> Result<(Vec<u8>, usize), String> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 1;
    while i < b.len() {
        match b[i] {
            b'"' => return Ok((out, i + 1)),
            b'\\' => {
                i += 1;
                out.push(lex_escape(b, &mut i)?);
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    Err("unterminated string".into())
}

fn lex_char(s: &str) -> Result<(i128, usize), String> {
    let b = s.as_bytes();
    let mut i = 1;
    let v = match b.get(i) {
        Some(b'\\') => {
            i += 1;
            lex_escape(b, &mut i)?
        }
        Some(c) => {
            i += 1;
            *c
        }
        None => return Err("unterminated character literal".into()),
    };
    if b.get(i) != Some(&b'\'') {
        return Err("unterminated character literal".into());
    }
    i += 1;
    Ok((v as i128, i))
}

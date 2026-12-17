//! Parser for AT&T and Intel x86-64 assembly syntax.

use super::ast::*;
use super::regs::{Reg, RegClass, parse_reg};
use crate::AsmError;

type Result<T> = std::result::Result<T, AsmError>;

/// Upper bound on statements produced by `.rept` expansion.
const MAX_EXPANDED_LINES: usize = 1 << 20;

/// Blank out `/* ... */` comments (keeping line structure and columns).
fn strip_block_comments(code: &str) -> Result<String> {
    if !code.contains("/*") {
        return Ok(code.to_string());
    }
    let mut out = String::with_capacity(code.len());
    let bytes = code.as_bytes();
    let (mut i, mut line) = (0, 1);
    let mut in_comment = false;
    let mut quote: Option<u8> = None;
    let mut line_comment = false;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            quote = None;
            line_comment = false;
            out.push('\n');
            i += 1;
            continue;
        }
        if in_comment {
            if b == b'*' && bytes.get(i + 1) == Some(&b'/') {
                in_comment = false;
                out.push_str("  ");
                i += 2;
            } else {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if !line_comment {
            match quote {
                Some(q) => {
                    if b == b'\\' {
                        out.push(b as char);
                        i += 1;
                        if let Some(&n) = bytes.get(i)
                            && n != b'\n'
                        {
                            out.push(n as char);
                            i += 1;
                        }
                        continue;
                    } else if b == q {
                        quote = None;
                    }
                }
                None => {
                    if b == b'"' {
                        quote = Some(b);
                    } else if b == b'#' || (b == b'/' && bytes.get(i + 1) == Some(&b'/')) {
                        line_comment = true;
                    } else if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
                        in_comment = true;
                        out.push_str("  ");
                        i += 2;
                        continue;
                    }
                }
            }
        }
        // Copy one (possibly multi-byte) character.
        let ch = code[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    if in_comment {
        return Err(AsmError::new(line, "unterminated comment"));
    }
    Ok(out)
}

pub fn parse(code: &str) -> Result<Vec<Stmt>> {
    let stripped = strip_block_comments(code)?;
    let code = stripped.as_str();
    let mut lines: Vec<(usize, String)> = Vec::new();
    for (i, l) in code.lines().enumerate() {
        lines.push((i + 1, l.to_string()));
    }
    let lines = expand_rept(lines)?;
    let mut p = State {
        intel: false,
        noprefix: false,
    };
    let mut out = Vec::new();
    for (line, text) in &lines {
        for (col, piece) in split_statements(text) {
            parse_statement(&mut p, piece, *line, col, &mut out)?;
        }
    }
    Ok(out)
}

struct State {
    intel: bool,
    noprefix: bool,
}

/// Remove comments and split a physical line into `;`-separated statements.
fn split_statements(text: &str) -> Vec<(usize, &str)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == b'\\' {
                    i += 1;
                } else if b == q {
                    quote = None;
                }
            }
            None => match b {
                b'"' => quote = Some(b'"'),
                b'\'' => {
                    // A character literal like 'a; only when closed.
                    if i + 2 < bytes.len() && bytes[i + 2] == b'\'' {
                        i += 2;
                    }
                }
                b'#' => {
                    out.push((start + 1, &text[start..i]));
                    return out;
                }
                b'/' if bytes.get(i + 1) == Some(&b'/') => {
                    out.push((start + 1, &text[start..i]));
                    return out;
                }
                b';' => {
                    out.push((start + 1, &text[start..i]));
                    start = i + 1;
                }
                _ => {}
            },
        }
        i += 1;
    }
    out.push((start + 1, &text[start..]));
    out
}

fn expand_rept(lines: Vec<(usize, String)>) -> Result<Vec<(usize, String)>> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let (ln, text) = &lines[i];
        let stmt = text.trim();
        if let Some(rest) = stmt.strip_prefix(".rept")
            && (rest.is_empty() || rest.starts_with(char::is_whitespace))
        {
            let mut depth = 1;
            let mut j = i + 1;
            while j < lines.len() {
                let t = lines[j].1.trim();
                if t.starts_with(".rept") {
                    depth += 1;
                } else if t == ".endr" {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                j += 1;
            }
            if j >= lines.len() {
                return Err(AsmError::new(*ln, "unmatched .rept"));
            }
            let mut cur = Cur::new(rest, *ln, 1, false);
            let count = cur
                .expr()?
                .constant()
                .ok_or_else(|| AsmError::new(*ln, ".rept count must be a constant"))?;
            let body = expand_rept(lines[i + 1..j].to_vec())?;
            if count < 0 || (count as u128) * (body.len() as u128 + 1) > MAX_EXPANDED_LINES as u128
            {
                return Err(AsmError::new(*ln, ".rept count is too large"));
            }
            for _ in 0..count {
                out.extend(body.iter().cloned());
            }
            i = j + 1;
            continue;
        }
        if stmt == ".endr" {
            return Err(AsmError::new(*ln, "unmatched .endr"));
        }
        out.push(lines[i].clone());
        i += 1;
    }
    Ok(out)
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'.' || b == b'$'
}

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'$'
}

/// Limits on expression size (nesting depth and number of binary operators).
const MAX_EXPR_DEPTH: usize = 200;
const MAX_EXPR_OPS: usize = 5000;

struct Cur<'a> {
    s: &'a str,
    pos: usize,
    line: usize,
    col: usize,
    intel: bool,
    /// Expression nesting depth and operator count, bounded to keep the
    /// recursive evaluator and destructor within the stack.
    depth: usize,
    ops: usize,
    /// Allow literals wider than 64 bits (`.octa`).
    wide: bool,
    /// Parsing a directive: expressions follow GNU rules even in Intel mode.
    directive: bool,
}

impl<'a> Cur<'a> {
    fn new(s: &'a str, line: usize, col: usize, intel: bool) -> Self {
        Self {
            s,
            pos: 0,
            line,
            col,
            intel,
            depth: 0,
            ops: 0,
            wide: false,
            directive: false,
        }
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T> {
        Err(AsmError::at(self.line, self.col + self.pos, msg))
    }

    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.pos).copied()
    }

    fn peek_at(&self, n: usize) -> Option<u8> {
        self.s.as_bytes().get(self.pos + n).copied()
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r')) {
            self.pos += 1;
        }
    }

    fn at_end(&mut self) -> bool {
        self.ws();
        self.pos >= self.s.len()
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn ident(&mut self) -> Option<&'a str> {
        self.ws();
        let start = self.pos;
        if !self.peek().is_some_and(is_ident_start) {
            return None;
        }
        while self.peek().is_some_and(is_ident) {
            self.pos += 1;
        }
        Some(&self.s[start..self.pos])
    }

    // ---- expressions ----

    fn expr(&mut self) -> Result<Expr> {
        if self.depth == 0 {
            self.ops = 0;
        }
        if self.depth >= MAX_EXPR_DEPTH {
            return self.err("expression is nested too deeply");
        }
        self.depth += 1;
        let r = self.binary(1);
        self.depth -= 1;
        r
    }

    fn binop(&mut self) -> Option<(BinOp, usize, usize)> {
        self.ws();
        let rest = &self.s[self.pos..];
        if self.intel && !self.directive {
            // Intel operator keywords and precedences.
            for (kw, op, prec) in [
                ("shl", BinOp::Shl, 4),
                ("shr", BinOp::Sar, 4),
                ("and", BinOp::And, 3),
                ("xor", BinOp::Xor, 2),
                ("or", BinOp::Or, 1),
                ("mod", BinOp::Mod, 6),
            ] {
                if rest.len() >= kw.len()
                    && rest.as_bytes()[..kw.len()].eq_ignore_ascii_case(kw.as_bytes())
                    && !rest.as_bytes().get(kw.len()).is_some_and(|b| is_ident(*b))
                {
                    return Some((op, prec, kw.len()));
                }
            }
            let sym = |op: BinOp, prec: usize, len: usize| Some((op, prec, len));
            return match rest.as_bytes().first() {
                Some(b'*') => sym(BinOp::Mul, 6, 1),
                Some(b'/') => sym(BinOp::Div, 6, 1),
                Some(b'%') => sym(BinOp::Mod, 6, 1),
                Some(b'+') => sym(BinOp::Add, 5, 1),
                Some(b'-') => sym(BinOp::Sub, 5, 1),
                Some(b'&') if !rest.starts_with("&&") => sym(BinOp::And, 3, 1),
                Some(b'|') if !rest.starts_with("||") => sym(BinOp::Or, 1, 1),
                Some(b'^') => sym(BinOp::Xor, 2, 1),
                Some(b'<') if rest.starts_with("<<") => sym(BinOp::Shl, 4, 2),
                Some(b'>') if rest.starts_with(">>") => sym(BinOp::Sar, 4, 2),
                _ => None,
            };
        }
        let two = |t: &str| rest.starts_with(t);
        Some(if two("||") {
            (BinOp::LOr, 1, 2)
        } else if two("&&") {
            (BinOp::LAnd, 2, 2)
        } else if two("==") {
            (BinOp::Eq, 3, 2)
        } else if two("!=") || two("<>") {
            (BinOp::Ne, 3, 2)
        } else if two("<<") {
            (BinOp::Shl, 6, 2)
        } else if two(">>") {
            (BinOp::Shr, 6, 2)
        } else if two("<=") {
            (BinOp::Le, 3, 2)
        } else if two(">=") {
            (BinOp::Ge, 3, 2)
        } else if two("<") {
            (BinOp::Lt, 3, 1)
        } else if two(">") {
            (BinOp::Gt, 3, 1)
        } else if two("|") {
            (BinOp::Or, 5, 1)
        } else if two("^") {
            (BinOp::Xor, 5, 1)
        } else if two("&") {
            (BinOp::And, 5, 1)
        } else if two("+") {
            (BinOp::Add, 4, 1)
        } else if two("-") {
            (BinOp::Sub, 4, 1)
        } else if two("*") {
            (BinOp::Mul, 6, 1)
        } else if two("/") {
            (BinOp::Div, 6, 1)
        } else if two("%") && (!self.intel || self.directive) {
            (BinOp::Mod, 6, 1)
        } else {
            return None;
        })
    }

    fn binary(&mut self, min: usize) -> Result<Expr> {
        let mut lhs = self.unary()?;
        loop {
            let save = self.pos;
            let Some((op, prec, len)) = self.binop() else {
                break;
            };
            if prec < min {
                self.pos = save;
                break;
            }
            self.pos += len;
            self.ops += 1;
            if self.ops > MAX_EXPR_OPS {
                return self.err("expression is too long");
            }
            let rhs = self.binary(prec + 1)?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr> {
        if self.depth >= MAX_EXPR_DEPTH {
            return self.err("expression is nested too deeply");
        }
        self.depth += 1;
        let r = self.unary_inner();
        self.depth -= 1;
        r
    }

    fn unary_inner(&mut self) -> Result<Expr> {
        self.ws();
        match self.peek() {
            Some(b'-') => {
                self.pos += 1;
                Ok(Expr::Neg(Box::new(self.unary()?)))
            }
            Some(b'+') => {
                self.pos += 1;
                self.unary()
            }
            Some(b'~') => {
                self.pos += 1;
                Ok(Expr::Not(Box::new(self.unary()?)))
            }
            Some(b'!') => {
                self.pos += 1;
                Ok(Expr::LNot(Box::new(self.unary()?)))
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<Expr> {
        self.ws();
        match self.peek() {
            Some(b'(') => {
                self.pos += 1;
                let e = self.expr()?;
                if !self.eat(b')') {
                    return self.err("expected `)`");
                }
                Ok(e)
            }
            Some(b'\'') => {
                self.pos += 1;
                let Some(c) = self.peek() else {
                    return self.err("bad character literal");
                };
                if !c.is_ascii() {
                    return self.err("single quote way too long");
                }
                self.pos += 1;
                let mut v = c as i128;
                if c == b'\\' {
                    let Some(e) = self.peek() else {
                        return self.err("bad character literal");
                    };
                    if !e.is_ascii() {
                        return self.err("single quote way too long");
                    }
                    self.pos += 1;
                    v = match e {
                        b'n' => 10,
                        b't' => 9,
                        b'r' => 13,
                        b'b' => 8,
                        b'f' => 12,
                        b'0' => 0,
                        other => other as i128,
                    };
                }
                if self.peek() != Some(b'\'') {
                    return self.err("single quote way too long");
                }
                self.pos += 1;
                Ok(Expr::Num(v))
            }
            Some(b) if b.is_ascii_digit() => self.number(),
            Some(b'.') if !self.peek_at(1).is_some_and(is_ident) => {
                self.pos += 1;
                Ok(Expr::Dot)
            }
            Some(b) if is_ident_start(b) => {
                let name = self.ident().unwrap_or("");
                if self.peek() == Some(b'@') {
                    return self.err("relocation specifiers are not supported");
                }
                Ok(Expr::Sym(name.to_string()))
            }
            _ => self.err("expected an expression"),
        }
    }

    fn number(&mut self) -> Result<Expr> {
        let start = self.pos;
        let bytes = self.s.as_bytes();
        let mut end = start;
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
            end += 1;
        }
        let tok = &self.s[start..end];
        self.pos = end;
        let lower = tok.to_ascii_lowercase();
        let wide = self.wide;
        let parse_radix = |digits: &str, radix: u32| -> Option<i128> {
            if digits.is_empty() {
                return None;
            }
            // Values wrap to 64 bits, as in LLVM; wider literals are rejected.
            let v = u128::from_str_radix(digits, radix).ok()?;
            if wide {
                return Some(v as i128);
            }
            u64::try_from(v).ok().map(|v| v as i64 as i128)
        };
        // Numeric local label references: `1f` / `1b`.
        let digits_len = lower.bytes().take_while(u8::is_ascii_digit).count();
        if digits_len + 1 == lower.len() && digits_len > 0 {
            let dir = lower.as_bytes()[digits_len];
            let digits = &lower[..digits_len];
            let binary_literal = self.intel
                && !self.directive
                && dir == b'b'
                && digits.len() > 1
                && digits.bytes().all(|d| d == b'0' || d == b'1');
            if (dir == b'f' || dir == b'b')
                && !binary_literal
                && let Ok(n) = digits.parse::<u32>()
            {
                return Ok(Expr::Local(n, dir == b'f'));
            }
        }
        let v = if let Some(h) = lower.strip_prefix("0x") {
            parse_radix(h, 16)
        } else if let Some(b) = lower.strip_prefix("0b") {
            parse_radix(b, 2)
        } else if self.intel && !self.directive && lower.ends_with('h') && lower.len() > 1 {
            parse_radix(&lower[..lower.len() - 1], 16)
        } else if self.intel && !self.directive && lower.ends_with('b') && lower.len() > 1 {
            parse_radix(&lower[..lower.len() - 1], 2)
        } else if self.intel && !self.directive && lower.ends_with('o') && lower.len() > 1 {
            parse_radix(&lower[..lower.len() - 1], 8)
        } else if lower.len() > 1 && lower.starts_with('0') {
            parse_radix(&lower[1..], 8)
        } else {
            parse_radix(&lower, 10)
        };
        match v {
            Some(v) => Ok(Expr::Num(v)),
            None => self.err(format!(
                "invalid number or literal value out of range `{tok}`"
            )),
        }
    }

    // ---- operands ----

    fn register(&mut self, state: &State) -> Option<Reg> {
        self.ws();
        let save = self.pos;
        let percent = self.peek() == Some(b'%');
        if percent {
            self.pos += 1;
        } else if !(self.intel || state.noprefix) {
            return None;
        }
        let start = self.pos;
        while self.peek().is_some_and(|b| b.is_ascii_alphanumeric()) {
            self.pos += 1;
        }
        let name = self.s[start..self.pos].to_ascii_lowercase();
        let mut reg = parse_reg(&name);
        if let Some(r) = &mut reg
            && r.class == RegClass::St
            && self.peek() == Some(b'(')
        {
            let s2 = self.pos;
            self.pos += 1;
            let mut ok = false;
            if let Some(d) = self.peek()
                && (b'0'..=b'7').contains(&d)
            {
                self.pos += 1;
                if self.peek() == Some(b')') {
                    self.pos += 1;
                    r.num = d - b'0';
                    ok = true;
                }
            }
            if !ok {
                self.pos = s2;
            }
        }
        if reg.is_none() {
            self.pos = save;
        }
        reg
    }

    fn decorations(&mut self, state: &State, op: &mut Operand) -> Result<()> {
        loop {
            self.ws();
            if self.peek() != Some(b'{') {
                return Ok(());
            }
            self.pos += 1;
            self.ws();
            let start = self.pos;
            while self.peek().is_some_and(|b| b != b'}') {
                self.pos += 1;
            }
            let text = self.s[start..self.pos].trim().to_ascii_lowercase();
            if !self.eat(b'}') {
                return self.err("expected `}`");
            }
            apply_decor(&mut op.decor, &text, state).or_else(|m| self.err(m))?;
        }
    }

    fn att_operand(&mut self, state: &State) -> Result<Operand> {
        self.ws();
        let kind;
        let mut star = false;
        if self.peek() == Some(b'*') {
            self.pos += 1;
            star = true;
        }
        self.ws();
        if self.peek() == Some(b'{') {
            let mut op = Operand::new(OpKind::Imm(Expr::Num(0)));
            op.deco_only = true;
            self.decorations(state, &mut op)?;
            return Ok(op);
        }
        if self.peek() == Some(b'$') {
            self.pos += 1;
            kind = OpKind::Imm(self.expr()?);
        } else {
            let mut seg = None;
            let mut reg = self.register(state);
            if let Some(r) = reg
                && r.class == RegClass::Seg
                && self.peek() == Some(b':')
            {
                self.pos += 1;
                seg = Some(r.num);
                reg = self.register(state);
            }
            if let Some(r) = reg {
                if seg.is_some() {
                    return self.err("segment override needs a memory operand");
                }
                kind = OpKind::Reg(r);
            } else {
                kind = OpKind::Mem(self.att_mem(state, seg, star)?);
            }
        }
        let mut op = Operand::new(kind);
        op.indirect = star;
        self.decorations(state, &mut op)?;
        Ok(op)
    }

    fn att_mem(&mut self, state: &State, seg: Option<u8>, star: bool) -> Result<Mem> {
        self.ws();
        let mut mem = Mem {
            seg,
            base: None,
            index: None,
            scale: 1,
            scaled: false,
            disp: Expr::Num(0),
            has_disp: false,
            size: None,
            bare: false,
        };
        // A leading `(` followed by a register or `,` starts the register part.
        let paren_regs = |c: &Cur| {
            let rest = &c.s.as_bytes()[c.pos..];
            rest.first() == Some(&b'(') && {
                let mut i = 1;
                while rest.get(i) == Some(&b' ') {
                    i += 1;
                }
                matches!(rest.get(i), Some(b'%') | Some(b','))
                    || (state.noprefix && rest.get(i).is_some_and(|b| b.is_ascii_alphabetic()))
            }
        };
        if !paren_regs(self) {
            mem.disp = self.expr()?;
            mem.has_disp = true;
            self.ws();
        }
        if paren_regs(self) {
            self.pos += 1;
            self.ws();
            if self.peek() != Some(b',') {
                match self.register(state) {
                    Some(r) => mem.base = Some(r),
                    None => return self.err("expected a base register"),
                }
            }
            if self.eat(b',') {
                self.ws();
                if self.peek() != Some(b')') {
                    if self.peek() == Some(b',') {
                        // `(base,,scale)`
                    } else {
                        match self.register(state) {
                            Some(r) => mem.index = Some(r),
                            None => return self.err("expected an index register"),
                        }
                    }
                    if self.eat(b',') {
                        match self.expr()?.constant() {
                            Some(s @ (1 | 2 | 4 | 8)) => mem.scale = s as u8,
                            _ => return self.err("scale factor must be 1, 2, 4 or 8"),
                        }
                    }
                }
            }
            if !self.eat(b')') {
                return self.err("expected `)`");
            }
        } else {
            mem.bare = !star && seg.is_none();
        }
        Ok(mem)
    }

    fn intel_operand(&mut self, state: &State) -> Result<Operand> {
        self.ws();
        if self.peek() == Some(b'{') {
            let mut op = Operand::new(OpKind::Imm(Expr::Num(0)));
            op.deco_only = true;
            self.decorations(state, &mut op)?;
            return Ok(op);
        }
        // Size annotation.
        let save = self.pos;
        let mut size = None;
        if let Some(word) = self.ident() {
            let w = word.to_ascii_lowercase();
            let sz = match w.as_str() {
                "byte" => Some(1),
                "word" => Some(2),
                "dword" => Some(4),
                "qword" => Some(8),
                "tbyte" => Some(10),
                "fword" => Some(6),
                "xmmword" => Some(16),
                "ymmword" => Some(32),
                "zmmword" => Some(64),
                _ => None,
            };
            if let Some(sz) = sz {
                let s2 = self.pos;
                match self.ident() {
                    Some(p) if p.eq_ignore_ascii_case("ptr") => size = Some(sz),
                    _ => self.pos = s2,
                }
                if size.is_none() {
                    // `dword [rax]` without `ptr` is accepted too.
                    size = Some(sz);
                }
            } else if w == "offset" {
                let e = self.expr()?;
                let mut op = Operand::new(OpKind::Imm(e));
                self.decorations(state, &mut op)?;
                return Ok(op);
            } else if (w == "short" || w == "near" || w == "far") && {
                let s2 = self.pos;
                let r = self.ident().is_some_and(|p| p.eq_ignore_ascii_case("ptr"));
                if !r {
                    self.pos = s2;
                }
                true
            } {
                // Branch hints are accepted and ignored.
                if w == "far" {
                    return self.err("far branches are not supported");
                }
                return self.intel_operand(state);
            } else {
                self.pos = save;
            }
        }
        self.ws();
        let mut seg = None;
        let reg = self.register(state);
        let mut result_reg = reg;
        if let Some(r) = reg
            && r.class == RegClass::Seg
            && self.peek() == Some(b':')
        {
            self.pos += 1;
            seg = Some(r.num);
            result_reg = None;
        }
        let mut op;
        if let Some(r) = result_reg {
            op = Operand::new(OpKind::Reg(r));
        } else {
            self.ws();
            let mut mem = Mem {
                seg,
                base: None,
                index: None,
                scale: 1,
                scaled: false,
                disp: Expr::Num(0),
                has_disp: false,
                size,
                bare: false,
            };
            if self.peek() == Some(b'[') {
                self.intel_bracket(state, &mut mem)?;
            } else {
                let e = self.expr()?;
                self.ws();
                let has_sym = e.constant().is_none();
                mem.disp = e.clone();
                mem.has_disp = true;
                if self.peek() == Some(b'[') {
                    self.intel_bracket(state, &mut mem)?;
                } else if seg.is_none() && size.is_none() && !has_sym {
                    let mut op = Operand::new(OpKind::Imm(e));
                    self.decorations(state, &mut op)?;
                    return Ok(op);
                } else {
                    mem.bare = seg.is_none();
                }
            }
            op = Operand::new(OpKind::Mem(mem));
        }
        self.decorations(state, &mut op)?;
        Ok(op)
    }

    fn intel_bracket(&mut self, state: &State, mem: &mut Mem) -> Result<()> {
        self.eat(b'[');
        let mut disp: Option<Expr> = if mem.has_disp {
            Some(mem.disp.clone())
        } else {
            None
        };
        let mut first = true;
        loop {
            self.ws();
            let mut neg = false;
            if self.peek() == Some(b'+') {
                self.pos += 1;
            } else if self.peek() == Some(b'-') {
                self.pos += 1;
                neg = true;
            } else if !first {
                break;
            }
            first = false;
            // Term: factors joined by `*`.
            let mut regs: Vec<Reg> = Vec::new();
            let mut nums: Option<Expr> = None;
            loop {
                self.ws();
                if let Some(r) = self.register(state) {
                    if neg {
                        return self.err("a register cannot be negated");
                    }
                    regs.push(r);
                } else {
                    let f = self.unary()?;
                    nums = Some(match nums {
                        None => f,
                        Some(prev) => Expr::Bin(BinOp::Mul, Box::new(prev), Box::new(f)),
                    });
                }
                self.ws();
                if self.peek() == Some(b'*') {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            match (regs.len(), nums) {
                (0, Some(n)) => {
                    let term = if neg { Expr::Neg(Box::new(n)) } else { n };
                    disp = Some(match disp {
                        None => term,
                        Some(d) => Expr::Bin(BinOp::Add, Box::new(d), Box::new(term)),
                    });
                }
                (1, None) => {
                    if mem.base.is_none() {
                        mem.base = Some(regs[0]);
                    } else if mem.index.is_none() {
                        mem.index = Some(regs[0]);
                    } else {
                        return self.err("too many registers in memory operand");
                    }
                }
                (1, Some(n)) => {
                    let scale = match n.constant() {
                        Some(s @ (1 | 2 | 4 | 8)) => s as u8,
                        _ => return self.err("scale factor must be 1, 2, 4 or 8"),
                    };
                    if mem.index.is_some() {
                        return self.err("too many index registers in memory operand");
                    }
                    mem.index = Some(regs[0]);
                    mem.scale = scale;
                    mem.scaled = true;
                }
                (2, None) => {
                    if mem.base.is_some() || mem.index.is_some() {
                        return self.err("too many registers in memory operand");
                    }
                    mem.base = Some(regs[0]);
                    mem.index = Some(regs[1]);
                }
                _ => return self.err("invalid memory operand"),
            }
        }
        if !self.eat(b']') {
            return self.err("expected `]`");
        }
        // `[base + 4*index]` was parsed with the first register as base; a scaled
        // single register with no other base is the index.
        if let Some(d) = disp {
            mem.disp = d;
            mem.has_disp = true;
        }
        // `[rax*2]`: a lone register with a scale was stored as the index already.
        Ok(())
    }
}

fn apply_decor(d: &mut Decor, text: &str, _state: &State) -> std::result::Result<(), String> {
    let dup = match text {
        "z" => d.zero,
        t if t.starts_with("%k") || (t.starts_with('k') && t.len() == 2) => d.mask.is_some(),
        t if t.starts_with("1to") => d.bcst.is_some(),
        _ => d.rc.is_some(),
    };
    if dup {
        return Err(format!("duplicate operand decoration `{{{text}}}`"));
    }
    if text == "z" {
        d.zero = true;
    } else if let Some(k) = text.strip_prefix("%k").or_else(|| text.strip_prefix('k')) {
        match k.parse::<u8>() {
            Ok(n) if n < 8 => d.mask = Some(n),
            _ => return Err(format!("invalid mask register `{text}`")),
        }
    } else if let Some(n) = text.strip_prefix("1to") {
        match n.parse::<u8>() {
            Ok(n @ (2 | 4 | 8 | 16 | 32)) => d.bcst = Some(n),
            _ => return Err(format!("invalid broadcast `{text}`")),
        }
    } else {
        d.rc = Some(match text {
            "rn-sae" => 0,
            "rd-sae" => 1,
            "ru-sae" => 2,
            "rz-sae" => 3,
            "sae" => 4,
            _ => return Err(format!("unknown operand decoration `{{{text}}}`")),
        });
    }
    Ok(())
}

fn prefix_of(name: &str) -> Option<Prefix> {
    Some(match name {
        "lock" => Prefix::Lock,
        "rep" | "repe" | "repz" => Prefix::Rep,
        "repne" | "repnz" => Prefix::Repne,
        "data16" => Prefix::Data16,
        "addr32" => Prefix::Addr32,
        "rex64" => Prefix::Rex(0x48),
        "notrack" => Prefix::Notrack,
        "xacquire" => Prefix::Xacquire,
        "xrelease" => Prefix::Xrelease,
        "es" => Prefix::Seg(0),
        "cs" => Prefix::Seg(1),
        "ss" => Prefix::Seg(2),
        "ds" => Prefix::Seg(3),
        "fs" => Prefix::Seg(4),
        "gs" => Prefix::Seg(5),
        _ => return None,
    })
}

/// The byte of a prefix written on a line of its own.
fn prefix_byte(p: Prefix) -> Option<u8> {
    Some(match p {
        Prefix::Lock => 0xf0,
        Prefix::Rep => 0xf3,
        Prefix::Repne => 0xf2,
        Prefix::Data16 => 0x66,
        Prefix::Addr32 => 0x67,
        Prefix::Rex(b) => b,
        Prefix::Xacquire => 0xf2,
        Prefix::Xrelease => 0xf3,
        Prefix::Seg(s) => [0x26, 0x2e, 0x36, 0x3e, 0x64, 0x65][s as usize],
        _ => return None,
    })
}

fn parse_statement(
    state: &mut State,
    text: &str,
    line: usize,
    col: usize,
    out: &mut Vec<Stmt>,
) -> Result<()> {
    let mut cur = Cur::new(text, line, col, state.intel);
    loop {
        cur.ws();
        let start = cur.pos;
        let column = col + start;
        if cur.at_end() {
            return Ok(());
        }
        // Labels.
        let save = cur.pos;
        let b = cur.peek().unwrap_or(0);
        if b.is_ascii_digit() {
            let s = cur.pos;
            while cur.peek().is_some_and(|b| b.is_ascii_digit()) {
                cur.pos += 1;
            }
            if cur.peek() == Some(b':') {
                let n = text[s..cur.pos]
                    .parse::<u32>()
                    .map_err(|_| AsmError::at(line, column, "invalid numeric label"))?;
                cur.pos += 1;
                out.push(Stmt {
                    kind: StmtKind::LocalLabel(n),
                    line,
                    column,
                });
                continue;
            }
            cur.pos = save;
        } else if is_ident_start(b) || b == b'"' {
            let name = if b == b'"' {
                cur.pos += 1;
                let s = cur.pos;
                while cur.peek().is_some_and(|b| b != b'"') {
                    cur.pos += 1;
                }
                let n = &text[s..cur.pos];
                cur.pos += 1;
                Some(n)
            } else {
                cur.ident()
            };
            if let Some(name) = name
                && cur.peek() == Some(b':')
            {
                cur.pos += 1;
                out.push(Stmt {
                    kind: StmtKind::Label(name.to_string()),
                    line,
                    column,
                });
                continue;
            }
            cur.pos = save;
        }
        break;
    }
    cur.ws();
    let column = col + cur.pos;
    // `symbol = expression` is `.set`.
    {
        let save = cur.pos;
        if let Some(name) = cur.ident() {
            cur.ws();
            if cur.peek() == Some(b'=') && !text[cur.pos..].starts_with("==") {
                cur.pos += 1;
                cur.directive = true;
                let value = cur.expr()?;
                out.push(Stmt {
                    kind: StmtKind::Directive(Directive::Equ {
                        name: name.to_string(),
                        value,
                        redefinable: true,
                    }),
                    line,
                    column,
                });
                return Ok(());
            }
        }
        cur.pos = save;
    }
    if cur.peek() == Some(b'.') {
        let save = cur.pos;
        if let Some(name) = cur.ident() {
            let lname = name.to_ascii_lowercase();
            if let Some(d) = parse_directive(state, &mut cur, &lname, line, column)? {
                if !matches!(d, Directive::Ignored) || lname.starts_with(".") {
                    out.push(Stmt {
                        kind: StmtKind::Directive(d),
                        line,
                        column,
                    });
                }
                return Ok(());
            }
        }
        cur.pos = save;
        return cur.err(format!("unknown directive `{}`", text.trim()));
    }
    // Instruction.
    let mut prefixes: Vec<Prefix> = Vec::new();
    let mut lead: Vec<u8> = Vec::new();
    let mut pending: Vec<Pseudo> = Vec::new();
    let mut flagged = false;
    let mut seq: Vec<u8> = Vec::new();
    let mnemonic;
    loop {
        cur.ws();
        if cur.peek() == Some(b'{') {
            let s = cur.pos + 1;
            let Some(len) = text[s..].find('}') else {
                return cur.err("expected `}`");
            };
            let name = text[s..s + len].trim().to_ascii_lowercase();
            let p = match name.as_str() {
                "vex" => Pseudo::Vex,
                "vex2" => Pseudo::Vex2,
                "vex3" => Pseudo::Vex3,
                "evex" => Pseudo::Evex,
                "rex" => Pseudo::Rex,
                "rex2" => Pseudo::Rex2,
                "nf" => Pseudo::Nf,
                "disp8" => Pseudo::Disp8,
                "disp32" => Pseudo::Disp32,
                _ => return cur.err(format!("unknown pseudo prefix `{{{name}}}`")),
            };
            if flagged {
                // LLVM rejects a pseudo prefix after `lock`, `rep*` and `notrack`.
                return cur.err("unexpected token: a pseudo prefix must precede other prefixes");
            }
            cur.pos = s + len + 1;
            pending.push(p);
            continue;
        }
        let save = cur.pos;
        let Some(word) = cur.ident() else {
            return cur.err("expected an instruction mnemonic");
        };
        let w = word.to_ascii_lowercase();
        if let Some(p) = prefix_of(&w) {
            let before_end = cur.pos;
            let standalone = !matches!(
                p,
                Prefix::Lock | Prefix::Rep | Prefix::Repne | Prefix::Notrack
            );
            // A standalone prefix is an instruction of its own: it takes the pseudo prefixes
            // written before it ({rex} and {rex2} become its leading bytes, the encoding ones
            // are errors, the displacement ones are dropped).
            let own_bytes = |pending: &[Pseudo]| -> Option<Vec<u8>> {
                let mut v = Vec::new();
                if pending.contains(&Pseudo::Nf) {
                    return None;
                }
                match pending
                    .iter()
                    .rev()
                    .find(|q| !matches!(q, Pseudo::Disp8 | Pseudo::Disp32))
                {
                    None => {}
                    Some(Pseudo::Rex) => v.push(0x40),
                    Some(Pseudo::Rex2) => v.extend([0xd5, 0x00]),
                    Some(_) => return None,
                }
                v.push(prefix_byte(p).unwrap_or(0));
                Some(v)
            };
            // Prefixes alone on a line are emitted as their bytes in written order (LLVM does
            // the same).
            if cur.at_end() {
                let mut bytes = seq.clone();
                if p == Prefix::Notrack || (!seq.is_empty() && (flagged || !standalone)) {
                    // LLVM's byte sequences for several prefixes with `lock`/`rep` flags among
                    // them are not modelled.
                    return cur.err("unsupported instruction");
                }
                if standalone {
                    match own_bytes(&pending) {
                        Some(b) => bytes.extend(b),
                        None => return cur.err("unsupported instruction"),
                    }
                } else if pending.is_empty() {
                    bytes.push(prefix_byte(p).unwrap_or(0));
                } else {
                    return cur.err("unsupported instruction");
                }
                out.push(Stmt {
                    kind: StmtKind::Directive(Directive::Data {
                        size: 1,
                        values: bytes.iter().map(|b| Expr::Num(*b as i128)).collect(),
                    }),
                    line,
                    column,
                });
                return Ok(());
            }
            if !matches!(cur.peek(), Some(b':')) {
                if !standalone {
                    if !flagged {
                        // The pseudo prefixes written so far stay with the instruction.
                        prefixes.extend(pending.drain(..).map(Prefix::Pseudo));
                    }
                    flagged = true;
                    prefixes.push(p);
                    seq.push(prefix_byte(p).unwrap_or(0));
                } else {
                    if flagged {
                        return cur.err("unexpected token: this prefix must precede lock and rep");
                    }
                    let Some(b) = own_bytes(&pending) else {
                        return cur.err("unsupported instruction");
                    };
                    pending.clear();
                    lead.extend(&b);
                    seq.extend(b);
                }
                continue;
            }
            cur.pos = before_end;
        }
        let _ = save;
        mnemonic = w;
        break;
    }
    prefixes.extend(pending.drain(..).map(Prefix::Pseudo));
    // APX conditional compares take `{dfv=of,sf,zf,cf}` as their first operand.
    let mut dfv = None;
    cur.ws();
    if cur.peek() == Some(b'{') {
        let s = cur.pos + 1;
        if let Some(len) = text[s..].find('}') {
            let body: String = text[s..s + len]
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .to_ascii_lowercase();
            if let Some(list) = body.strip_prefix("dfv=") {
                let mut v = 0u8;
                for name in list.split(',').filter(|n| !n.is_empty()) {
                    let bit = match name {
                        "of" => 8,
                        "sf" => 4,
                        "zf" => 2,
                        "cf" => 1,
                        _ => return cur.err("invalid conditional flags"),
                    };
                    if v & bit != 0 {
                        return cur.err("duplicated conditional flag");
                    }
                    v |= bit;
                }
                dfv = Some(v);
                cur.pos = s + len + 1;
                cur.ws();
            }
        }
    }
    let mut ops = Vec::new();
    if !cur.at_end() {
        loop {
            let op = if state.intel {
                cur.intel_operand(state)?
            } else {
                cur.att_operand(state)?
            };
            ops.push(op);
            if !cur.eat(b',') {
                break;
            }
        }
        if !cur.at_end() {
            return cur.err("unexpected characters at end of operands");
        }
    }
    if !state.intel && mnemonic != "enter" {
        ops.reverse();
    }
    out.push(Stmt {
        kind: StmtKind::Instr(Instr {
            prefixes,
            lead,
            mnemonic,
            ops,
            intel: state.intel,
            dfv,
        }),
        line,
        column,
    });
    Ok(())
}

fn default_flags(name: &str) -> &'static str {
    let is = |p: &str| name == p || name.starts_with(&format!("{p}."));
    if is(".text") || is(".init") || is(".fini") {
        "ax"
    } else if is(".data") || is(".bss") || is(".tdata") || is(".tbss") {
        "aw"
    } else if is(".rodata") {
        "a"
    } else {
        ""
    }
}

fn parse_string(cur: &mut Cur) -> Result<Vec<u8>> {
    cur.ws();
    if cur.peek() != Some(b'"') {
        return cur.err("expected a string");
    }
    cur.pos += 1;
    let mut out = Vec::new();
    loop {
        let Some(b) = cur.peek() else {
            return cur.err("unterminated string");
        };
        cur.pos += 1;
        match b {
            b'"' => return Ok(out),
            b'\\' => {
                let Some(e) = cur.peek() else {
                    return cur.err("unterminated string");
                };
                cur.pos += 1;
                match e {
                    b'n' => out.push(b'\n'),
                    b't' => out.push(b'\t'),
                    b'r' => out.push(b'\r'),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'x' => {
                        let mut v = 0u32;
                        let mut n = 0;
                        while let Some(d) = cur.peek().and_then(|c| (c as char).to_digit(16)) {
                            v = (v << 4) | d;
                            cur.pos += 1;
                            n += 1;
                        }
                        if n == 0 {
                            return cur.err("invalid hex escape");
                        }
                        out.push(v as u8);
                    }
                    b'0'..=b'7' => {
                        let mut v = (e - b'0') as u32;
                        for _ in 0..2 {
                            match cur.peek() {
                                Some(d @ b'0'..=b'7') => {
                                    v = v * 8 + (d - b'0') as u32;
                                    cur.pos += 1;
                                }
                                _ => break,
                            }
                        }
                        out.push(v as u8);
                    }
                    other => out.push(other),
                }
            }
            other => out.push(other),
        }
    }
}

fn expr_list(cur: &mut Cur) -> Result<Vec<Expr>> {
    let mut v = Vec::new();
    if cur.at_end() {
        return Ok(v);
    }
    loop {
        v.push(cur.expr()?);
        if !cur.eat(b',') {
            break;
        }
    }
    Ok(v)
}

fn opt_expr(cur: &mut Cur) -> Result<Option<Expr>> {
    cur.ws();
    if cur.at_end() || cur.peek() == Some(b',') {
        return Ok(None);
    }
    Ok(Some(cur.expr()?))
}

fn parse_directive(
    state: &mut State,
    cur: &mut Cur,
    name: &str,
    line: usize,
    column: usize,
) -> Result<Option<Directive>> {
    cur.directive = true;
    let r = parse_directive_inner(state, cur, name, line, column);
    cur.directive = false;
    r
}

fn parse_directive_inner(
    state: &mut State,
    cur: &mut Cur,
    name: &str,
    line: usize,
    _column: usize,
) -> Result<Option<Directive>> {
    let section = |name: &str, flags: &str| Directive::Section {
        name: name.to_string(),
        flags: flags.to_string(),
    };
    let d = match name {
        ".text" => section(".text", "ax"),
        ".data" => section(".data", "aw"),
        ".bss" => section(".bss", "aw"),
        ".rodata" => section(".rodata", "a"),
        ".section" | ".pushsection" => {
            cur.ws();
            let n = if cur.peek() == Some(b'"') {
                String::from_utf8_lossy(&parse_string(cur)?).into_owned()
            } else {
                let start = cur.pos;
                while cur
                    .peek()
                    .is_some_and(|b| b != b',' && !b.is_ascii_whitespace())
                {
                    cur.pos += 1;
                }
                cur.s[start..cur.pos].to_string()
            };
            let mut flags = default_flags(&n).to_string();
            if cur.eat(b',') {
                let f = parse_string(cur)?;
                flags = String::from_utf8_lossy(&f).into_owned();
            }
            Directive::Section { name: n, flags }
        }
        ".intel_syntax" => {
            state.intel = true;
            cur.intel = true;
            let word = cur.ident();
            if word == Some("prefix") {
                return cur.err(
                    "'.intel_syntax prefix' is not supported: registers must not have a '%' prefix in .intel_syntax",
                );
            }
            state.noprefix = word == Some("noprefix");
            Directive::Ignored
        }
        ".att_syntax" => {
            state.intel = false;
            cur.intel = false;
            let word = cur.ident();
            if word == Some("noprefix") {
                return cur.err(
                    "'.att_syntax noprefix' is not supported: registers must have a '%' prefix in .att_syntax",
                );
            }
            state.noprefix = false;
            Directive::Ignored
        }
        ".code64" => Directive::Ignored,
        ".code32" | ".code16" | ".code" => {
            return Err(AsmError::new(
                line,
                "only 64-bit mode is supported (`.code32`/`.code16` are not)",
            ));
        }
        ".byte" => Directive::Data {
            size: 1,
            values: expr_list(cur)?,
        },
        ".word" | ".short" | ".value" | ".2byte" | ".hword" => Directive::Data {
            size: 2,
            values: expr_list(cur)?,
        },
        ".long" | ".int" | ".4byte" | ".long_" => Directive::Data {
            size: 4,
            values: expr_list(cur)?,
        },
        ".quad" | ".8byte" => Directive::Data {
            size: 8,
            values: expr_list(cur)?,
        },
        ".octa" | ".16byte" => {
            cur.wide = true;
            let values = expr_list(cur);
            cur.wide = false;
            Directive::Data {
                size: 16,
                values: values?,
            }
        }
        ".uleb128" => Directive::Uleb(expr_list(cur)?),
        ".sleb128" => Directive::Sleb(expr_list(cur)?),
        ".float" | ".single" | ".double" => {
            let mut values = Vec::new();
            loop {
                cur.ws();
                let start = cur.pos;
                while cur
                    .peek()
                    .is_some_and(|b| b != b',' && !b.is_ascii_whitespace())
                {
                    cur.pos += 1;
                }
                let t = &cur.s[start..cur.pos];
                match parse_float(t) {
                    Some(v) => values.push(v),
                    None => return cur.err(format!("invalid floating-point value `{t}`")),
                }
                if !cur.eat(b',') {
                    break;
                }
            }
            Directive::Float {
                double: name == ".double",
                values,
            }
        }
        ".ascii" | ".asciz" | ".string" => {
            let mut strings = Vec::new();
            loop {
                strings.push(parse_string(cur)?);
                if !cur.eat(b',') {
                    break;
                }
            }
            Directive::Ascii {
                strings,
                zero: name != ".ascii",
            }
        }
        ".align" | ".p2align" | ".balign" | ".balignw" | ".balignl" | ".p2alignw" | ".p2alignl" => {
            let pow2 = name.starts_with(".p2");
            let align = cur.expr()?;
            let fill = if cur.eat(b',') { opt_expr(cur)? } else { None };
            let max = if cur.eat(b',') { opt_expr(cur)? } else { None };
            let fill_size = match name.as_bytes()[name.len() - 1] {
                b'w' => 2,
                b'l' => 4,
                _ => 1,
            };
            Directive::Align {
                align,
                fill,
                max,
                fill_size,
                pow2,
            }
        }
        ".nops" => {
            let size = cur.expr()?;
            let control = if cur.eat(b',') {
                Some(cur.expr()?)
            } else {
                None
            };
            Directive::Nops { size, control }
        }
        ".space" | ".skip" | ".zero" => {
            let size = cur.expr()?;
            let fill = if cur.eat(b',') {
                Some(cur.expr()?)
            } else {
                None
            };
            Directive::Space {
                size,
                fill: if name == ".zero" { None } else { fill },
            }
        }
        ".fill" => {
            let count = cur.expr()?;
            let size = if cur.eat(b',') { opt_expr(cur)? } else { None };
            let value = if cur.eat(b',') { opt_expr(cur)? } else { None };
            Directive::Fill { count, size, value }
        }
        ".org" => {
            let offset = cur.expr()?;
            let fill = if cur.eat(b',') {
                Some(cur.expr()?)
            } else {
                None
            };
            Directive::Org { offset, fill }
        }
        ".equ" | ".set" | ".equiv" | ".eqv" => {
            let Some(n) = cur.ident() else {
                return cur.err("expected a symbol name");
            };
            let n = n.to_string();
            if !cur.eat(b',') {
                return cur.err("expected `,`");
            }
            Directive::Equ {
                name: n,
                value: cur.expr()?,
                redefinable: name == ".set" || name == ".equ",
            }
        }
        ".global" | ".globl" | ".weak" | ".local" | ".hidden" | ".protected" | ".internal" => {
            let mut names = Vec::new();
            while let Some(n) = cur.ident() {
                names.push(n.to_string());
                if !cur.eat(b',') {
                    break;
                }
            }
            if name == ".global" || name == ".globl" {
                Directive::Global(names)
            } else {
                Directive::Ignored
            }
        }
        ".type"
        | ".size"
        | ".ident"
        | ".file"
        | ".loc"
        | ".arch"
        | ".att_mnemonic"
        | ".intel_mnemonic"
        | ".popsection"
        | ".previous"
        | ".cfi_startproc"
        | ".cfi_endproc"
        | ".cfi_def_cfa_offset"
        | ".cfi_offset"
        | ".cfi_def_cfa_register"
        | ".cfi_def_cfa"
        | ".cfi_adjust_cfa_offset"
        | ".cfi_remember_state"
        | ".cfi_restore_state"
        | ".cfi_restore"
        | ".cfi_endproc_"
        | ".addrsig"
        | ".addrsig_sym"
        | ".build_version"
        | ".subsections_via_symbols"
        | ".end"
        | ".nop_" => {
            // Consume the arguments.
            cur.pos = cur.s.len();
            if name == ".popsection" || name == ".previous" {
                return Err(AsmError::new(line, format!("`{name}` is not supported")));
            }
            Directive::Ignored
        }
        _ => return Ok(None),
    };
    if !cur.at_end() && !matches!(d, Directive::Ignored) {
        return cur.err("unexpected characters at end of directive");
    }
    Ok(Some(d))
}

/// Parse a floating-point literal: decimal, `inf`, `nan` (any case, optionally
/// signed) and hexadecimal (`0x1.8p3`).
fn parse_float(t: &str) -> Option<f64> {
    let (neg, body) = match t.as_bytes().first()? {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t),
    };
    let lower = body.to_ascii_lowercase();
    let v = if let Some(h) = lower.strip_prefix("0x") {
        let (mant, exp) = match h.split_once('p') {
            Some((m, e)) => (m, e.parse::<i32>().ok()?),
            None => (h, 0),
        };
        let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
        if int.is_empty() && frac.is_empty() {
            return None;
        }
        let mut v = 0f64;
        for c in int.chars() {
            v = v * 16.0 + f64::from(c.to_digit(16)?);
        }
        let mut scale = 1.0 / 16.0;
        for c in frac.chars() {
            v += f64::from(c.to_digit(16)?) * scale;
            scale /= 16.0;
        }
        v * 2f64.powi(exp)
    } else if lower == "nan" {
        f64::NAN
    } else if lower == "inf" || lower == "infinity" {
        f64::INFINITY
    } else {
        lower.parse::<f64>().ok()?
    };
    Some(if neg { -v } else { v })
}

//! Parser: source text to statements (labels, directives, instructions).

use super::lexer::{Radix, Tok, Token, tokenize_line};
use crate::AsmError;

/// A source expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Const(i128),
    /// A hexadecimal or binary literal (distinguished only for `fmov`'s raw `imm8` form).
    Lit(i128, Radix),
    /// `.`: the address of the current statement.
    Dot,
    Symbol(String),
    /// A `.` captured by a symbol definition: an address that moves with the load address.
    Addr(u64),
    Local(u32, bool),
    Unary(char, Box<Expr>),
    Binary(Bin, Box<Expr>, Box<Expr>),
    /// `:lo12:expr` and friends.
    Reloc(String, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bin {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Shl,
    Shr,
    And,
    Or,
    Xor,
    OrNot,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    LAnd,
    LOr,
}

impl Expr {
    /// True when the expression has no symbol, `.` or local label.
    pub fn is_constant(&self) -> bool {
        match self {
            Expr::Const(_) | Expr::Lit(..) => true,
            Expr::Dot | Expr::Symbol(_) | Expr::Addr(_) | Expr::Local(..) => false,
            Expr::Unary(_, e) | Expr::Reloc(_, e) => e.is_constant(),
            Expr::Binary(_, a, b) => a.is_constant() && b.is_constant(),
        }
    }

    /// The name, when the expression is a single bare symbol.
    pub fn as_name(&self) -> Option<&str> {
        match self {
            Expr::Symbol(s) => Some(s),
            _ => None,
        }
    }
}

/// General purpose register operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gpr {
    pub num: u8,
    /// `w` register (32-bit view).
    pub wide: bool,
    /// Written as `sp`/`wsp` (number 31).
    pub sp: bool,
    /// Written as `xzr`/`wzr` (number 31).
    pub zr: bool,
}

/// Vector arrangement specifier (the `.4s` of `v0.4s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arr {
    B8,
    B16,
    H2,
    H4,
    H8,
    S2,
    S4,
    D1,
    D2,
    Q1,
    /// Element specifier without a count: `.b`, `.h`, `.s`, `.d`.
    /// `.4b` element group of the dot-product by-element forms.
    E4B,
    EB,
    EH,
    ES,
    ED,
}

impl Arr {
    /// Element size as log2 of bytes (b=0, h=1, s=2, d=3, q=4).
    pub fn esize(self) -> u32 {
        match self {
            Arr::B8 | Arr::B16 | Arr::EB => 0,
            Arr::H2 | Arr::H4 | Arr::H8 | Arr::EH => 1,
            Arr::S2 | Arr::S4 | Arr::ES | Arr::E4B => 2,
            Arr::D1 | Arr::D2 | Arr::ED => 3,
            Arr::Q1 => 4,
        }
    }

    /// Whether this is a full 128-bit arrangement (`Q` bit set).
    pub fn is_q(self) -> bool {
        matches!(self, Arr::B16 | Arr::H8 | Arr::S4 | Arr::D2 | Arr::Q1)
    }

    pub fn is_element(self) -> bool {
        matches!(self, Arr::E4B | Arr::EB | Arr::EH | Arr::ES | Arr::ED)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtKind {
    Lsl,
    Lsr,
    Asr,
    Ror,
    Msl,
    Uxtb,
    Uxth,
    Uxtw,
    Uxtx,
    Sxtb,
    Sxth,
    Sxtw,
    Sxtx,
}

impl ExtKind {
    pub fn from_name(n: &str) -> Option<Self> {
        Some(match n {
            "lsl" => Self::Lsl,
            "lsr" => Self::Lsr,
            "asr" => Self::Asr,
            "ror" => Self::Ror,
            "msl" => Self::Msl,
            "uxtb" => Self::Uxtb,
            "uxth" => Self::Uxth,
            "uxtw" => Self::Uxtw,
            "uxtx" => Self::Uxtx,
            "sxtb" => Self::Sxtb,
            "sxth" => Self::Sxth,
            "sxtw" => Self::Sxtw,
            "sxtx" => Self::Sxtx,
            _ => return None,
        })
    }

    pub fn is_extend(self) -> bool {
        !matches!(
            self,
            Self::Lsl | Self::Lsr | Self::Asr | Self::Ror | Self::Msl
        )
    }

    /// Option field (extend type) for `uxtb`..`sxtx`; `lsl` maps to `uxtx`.
    pub fn option(self) -> u32 {
        match self {
            Self::Uxtb => 0,
            Self::Uxth => 1,
            Self::Uxtw => 2,
            Self::Uxtx | Self::Lsl => 3,
            Self::Sxtb => 4,
            Self::Sxth => 5,
            Self::Sxtw => 6,
            Self::Sxtx => 7,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MemOff {
    None,
    Imm(Expr),
    Reg {
        rm: Gpr,
        ext: Option<(ExtKind, Option<Expr>)>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Gpr(Gpr),
    /// A register with write-back, `x2!` (the size operand of `cpyp` and `setp`).
    GprWb(Gpr),
    /// Scalar FP/SIMD register: `size` is log2 of bytes (b=0 .. q=4).
    Fpr {
        size: u8,
        num: u8,
    },
    /// Vector register with optional arrangement and lane.
    Vec {
        num: u8,
        arr: Option<Arr>,
        lane: Option<Expr>,
    },
    VList {
        regs: Vec<u8>,
        arr: Arr,
        lane: Option<Expr>,
    },
    Expr(Expr),
    Float(f64),
    /// A shift or extend modifier with its optional amount.
    Shift(ExtKind, Option<Expr>),
    Mem {
        base: Gpr,
        off: MemOff,
        pre: bool,
    },
    /// `=expr` literal pool operand.
    Literal(Expr),
    /// An SVE register (`z0`, `p0`): not supported.
    Sve(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Insn {
    pub mnemonic: String,
    pub ops: Vec<Operand>,
    /// The operand tokens, kept for mnemonics that also have SVE/SME forms.
    pub raw: Option<Vec<Token>>,
    /// Why the operands did not parse in the classic syntax (only set with `raw`).
    pub bad_ops: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Label(String),
    LocalLabel(u32),
    Directive(String, Vec<Token>),
    Insn(Insn),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: Kind,
    pub line: usize,
    pub col: usize,
}

/// A cursor over a statement's tokens.
pub struct Cursor<'a> {
    pub toks: &'a [Token],
    pub pos: usize,
    pub line: usize,
    depth: u32,
    nodes: u32,
}

const MAX_DEPTH: u32 = 200;
/// Most binary operators in one statement; keeps evaluation recursion shallow.
const MAX_NODES: u32 = 2000;

impl<'a> Cursor<'a> {
    pub fn new(toks: &'a [Token], line: usize) -> Self {
        Self {
            toks,
            pos: 0,
            line,
            depth: 0,
            nodes: 0,
        }
    }

    pub fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos).map(|t| &t.tok)
    }

    pub fn peek_at(&self, n: usize) -> Option<&Tok> {
        self.toks.get(self.pos + n).map(|t| &t.tok)
    }

    pub fn col(&self) -> usize {
        self.toks
            .get(self.pos)
            .or(self.toks.last())
            .map(|t| t.col)
            .unwrap_or(0)
    }

    pub fn err(&self, m: impl Into<String>) -> AsmError {
        AsmError::at(self.line, self.col(), m)
    }

    pub fn at_end(&self) -> bool {
        self.pos >= self.toks.len()
    }

    pub fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(&Tok::Punct(c)) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    pub fn expect(&mut self, c: char) -> Result<(), AsmError> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(self.err(format!("expected `{c}`")))
        }
    }

    pub fn expect_end(&self) -> Result<(), AsmError> {
        if self.at_end() {
            Ok(())
        } else {
            Err(self.err("unexpected token at end of statement"))
        }
    }

    // ---- expressions ----

    pub fn parse_expr(&mut self) -> Result<Expr, AsmError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return Err(self.err("expression nesting too deep"));
        }
        let r = self.parse_prec(0);
        self.depth -= 1;
        r
    }

    fn bin_op(&self) -> Option<(Bin, u8)> {
        Some(match self.peek()? {
            Tok::OrOr => (Bin::LOr, 1),
            Tok::AndAnd => (Bin::LAnd, 2),
            Tok::EqEq | Tok::Punct('=') => (Bin::Eq, 3),
            Tok::Ne => (Bin::Ne, 3),
            Tok::Punct('<') => (Bin::Lt, 3),
            Tok::Punct('>') => (Bin::Gt, 3),
            Tok::Le => (Bin::Le, 3),
            Tok::Ge => (Bin::Ge, 3),
            Tok::Punct('+') => (Bin::Add, 4),
            Tok::Punct('-') => (Bin::Sub, 4),
            Tok::Punct('&') => (Bin::And, 5),
            Tok::Punct('|') => (Bin::Or, 5),
            Tok::Punct('^') => (Bin::Xor, 5),
            Tok::Punct('!') => (Bin::OrNot, 5),
            Tok::Punct('*') => (Bin::Mul, 6),
            Tok::Punct('/') => (Bin::Div, 6),
            Tok::Punct('%') => (Bin::Mod, 6),
            Tok::Shl => (Bin::Shl, 6),
            Tok::Shr => (Bin::Shr, 6),
            _ => return None,
        })
    }

    fn parse_prec(&mut self, min: u8) -> Result<Expr, AsmError> {
        let mut lhs = self.parse_unary()?;
        while let Some((op, prec)) = self.bin_op() {
            if prec < min {
                break;
            }
            self.pos += 1;
            self.nodes += 1;
            if self.nodes > MAX_NODES {
                return Err(self.err("expression too complex"));
            }
            let rhs = self.parse_prec(prec + 1)?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, AsmError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return Err(self.err("expression nesting too deep"));
        }
        let r = self.parse_unary_inner();
        self.depth -= 1;
        r
    }

    fn parse_unary_inner(&mut self) -> Result<Expr, AsmError> {
        match self.peek().cloned() {
            Some(Tok::Punct(c @ ('+' | '-' | '~' | '!'))) => {
                self.pos += 1;
                let e = self.parse_unary()?;
                Ok(Expr::Unary(c, Box::new(e)))
            }
            Some(Tok::Int(v)) => {
                let radix = self.toks[self.pos].radix;
                self.pos += 1;
                Ok(radix.map_or(Expr::Const(v), |r| Expr::Lit(v, r)))
            }
            Some(Tok::LocalRef(n, f)) => {
                self.pos += 1;
                Ok(Expr::Local(n, f))
            }
            Some(Tok::Ident(name)) => {
                self.pos += 1;
                if name == "." {
                    Ok(Expr::Dot)
                } else {
                    Ok(Expr::Symbol(name))
                }
            }
            Some(Tok::Punct('(')) => {
                self.pos += 1;
                let e = self.parse_expr()?;
                self.expect(')')?;
                Ok(e)
            }
            Some(Tok::Punct(':')) => {
                // `:lo12:expr`
                self.pos += 1;
                let name = match self.peek().cloned() {
                    Some(Tok::Ident(n)) => n.to_ascii_lowercase(),
                    _ => return Err(self.err("expected relocation specifier after `:`")),
                };
                self.pos += 1;
                self.expect(':')?;
                let e = self.parse_unary_operand_after_reloc()?;
                Ok(Expr::Reloc(name, Box::new(e)))
            }
            Some(Tok::Float(_)) => Err(self.err("floating point value not allowed here")),
            _ => Err(self.err("expected expression")),
        }
    }

    /// The operand of `:reloc:` extends over the rest of the additive expression.
    fn parse_unary_operand_after_reloc(&mut self) -> Result<Expr, AsmError> {
        self.parse_prec(4)
    }
}

/// Parse a register name into an operand, if it is one.
pub fn parse_reg_name(name: &str) -> Option<Operand> {
    let l = name.to_ascii_lowercase();
    let gp = |num: u8, wide: bool, sp: bool, zr: bool| Operand::Gpr(Gpr { num, wide, sp, zr });
    match l.as_str() {
        "sp" => return Some(gp(31, false, true, false)),
        "wsp" => return Some(gp(31, true, true, false)),
        "xzr" => return Some(gp(31, false, false, true)),
        "wzr" => return Some(gp(31, true, false, true)),
        "fp" => return Some(gp(29, false, false, false)),
        "lr" => return Some(gp(30, false, false, false)),
        _ => {}
    }
    let (head, rest) = l.split_at(1);
    let (numpart, suffix) = match rest.find('.') {
        Some(p) => (&rest[..p], Some(&rest[p + 1..])),
        None => (rest, None),
    };
    if numpart.is_empty() || !numpart.bytes().all(|c| c.is_ascii_digit()) || numpart.len() > 2 {
        return None;
    }
    let n: u32 = numpart.parse().ok()?;
    if numpart.len() > 1 && numpart.starts_with('0') {
        return None;
    }
    if n > 31 {
        return None;
    }
    let n = n as u8;
    match head {
        "x" | "w" if suffix.is_none() && n == 31 => Some(gp(31, head == "w", false, true)),
        "x" | "w" if suffix.is_none() && n < 31 => Some(gp(n, head == "w", false, false)),
        "b" | "h" | "s" | "d" | "q" if suffix.is_none() => {
            let size = match head {
                "b" => 0,
                "h" => 1,
                "s" => 2,
                "d" => 3,
                _ => 4,
            };
            Some(Operand::Fpr { size, num: n })
        }
        "v" => {
            let arr = match suffix {
                None => None,
                Some(s) => Some(parse_arr(s)?),
            };
            Some(Operand::Vec {
                num: n,
                arr,
                lane: None,
            })
        }
        "z" | "p" => Some(Operand::Sve(l)),
        _ => None,
    }
}

fn parse_arr(s: &str) -> Option<Arr> {
    Some(match s {
        "8b" => Arr::B8,
        "16b" => Arr::B16,
        "2h" => Arr::H2,
        "4h" => Arr::H4,
        "8h" => Arr::H8,
        "2s" => Arr::S2,
        "4s" => Arr::S4,
        "1d" => Arr::D1,
        "2d" => Arr::D2,
        "1q" => Arr::Q1,
        "4b" => Arr::E4B,
        "b" => Arr::EB,
        "h" => Arr::EH,
        "s" => Arr::ES,
        "d" => Arr::ED,
        _ => return None,
    })
}

impl Cursor<'_> {
    fn operand_ends(&self) -> bool {
        matches!(self.peek(), None | Some(Tok::Punct(',')))
    }

    /// Parse a `#imm` / bare expression immediate (not a register).
    fn parse_imm_expr(&mut self) -> Result<Expr, AsmError> {
        self.eat('#');
        self.parse_expr()
    }

    pub fn parse_operand(&mut self) -> Result<Operand, AsmError> {
        match self.peek().cloned() {
            Some(Tok::Punct('{')) => self.parse_list(),
            Some(Tok::Punct('[')) => self.parse_mem(),
            Some(Tok::Punct('=')) => {
                self.pos += 1;
                Ok(Operand::Literal(self.parse_expr()?))
            }
            Some(Tok::Punct('#')) => {
                self.pos += 1;
                self.parse_after_hash()
            }
            Some(Tok::Float(f)) => {
                self.pos += 1;
                Ok(Operand::Float(f))
            }
            Some(Tok::Ident(name)) => {
                let lower = name.to_ascii_lowercase();
                if let Some(mut op) = parse_reg_name(&name) {
                    self.pos += 1;
                    if let Operand::Vec { lane, .. } = &mut op
                        && self.peek() == Some(&Tok::Punct('['))
                    {
                        self.pos += 1;
                        let e = self.parse_expr()?;
                        self.expect(']')?;
                        *lane = Some(e);
                    }
                    if let Operand::Gpr(g) = op
                        && self.peek() == Some(&Tok::Punct('!'))
                    {
                        self.pos += 1;
                        return Ok(Operand::GprWb(g));
                    }
                    return Ok(op);
                }
                if let Some(kind) = ExtKind::from_name(&lower) {
                    self.pos += 1;
                    let mut amt = None;
                    if !self.operand_ends() {
                        amt = Some(self.parse_imm_expr()?);
                    }
                    return Ok(Operand::Shift(kind, amt));
                }
                Ok(Operand::Expr(self.parse_expr()?))
            }
            _ => Ok(Operand::Expr(self.parse_expr()?)),
        }
    }

    fn parse_after_hash(&mut self) -> Result<Operand, AsmError> {
        match (self.peek().cloned(), self.peek_at(1).cloned()) {
            (Some(Tok::Float(f)), _) => {
                self.pos += 1;
                Ok(Operand::Float(f))
            }
            (Some(Tok::Punct(s @ ('-' | '+'))), Some(Tok::Float(f))) => {
                self.pos += 2;
                Ok(Operand::Float(if s == '-' { -f } else { f }))
            }
            _ => Ok(Operand::Expr(self.parse_expr()?)),
        }
    }

    fn parse_vreg_elem(&mut self) -> Result<(u8, Arr), AsmError> {
        match self.peek().cloned() {
            Some(Tok::Ident(n)) => match parse_reg_name(&n) {
                Some(Operand::Vec {
                    num,
                    arr: Some(arr),
                    ..
                }) => {
                    self.pos += 1;
                    Ok((num, arr))
                }
                _ => Err(self.err("expected vector register with arrangement")),
            },
            _ => Err(self.err("expected vector register")),
        }
    }

    fn parse_list(&mut self) -> Result<Operand, AsmError> {
        self.expect('{')?;
        let mut regs = Vec::new();
        let mut arr = None;
        loop {
            let (num, a) = self.parse_vreg_elem()?;
            if arr.is_some_and(|x| x != a) {
                return Err(self.err("mismatched vector arrangements in register list"));
            }
            arr = Some(a);
            if self.eat('-') {
                let (end, a2) = self.parse_vreg_elem()?;
                if a2 != a {
                    return Err(self.err("mismatched vector arrangements in register list"));
                }
                if end == num {
                    return Err(self.err("invalid register list: empty range"));
                }
                let count = (end + 32 - num) % 32 + 1;
                if count > 4 {
                    return Err(self.err("vector register list has too many registers"));
                }
                for k in 0..count {
                    regs.push((num + k) % 32);
                }
            } else {
                regs.push(num);
            }
            if !self.eat(',') {
                break;
            }
        }
        self.expect('}')?;
        if regs.len() > 4 {
            return Err(self.err("vector register list has too many registers"));
        }
        for w in regs.windows(2) {
            if (w[0] + 1) % 32 != w[1] {
                return Err(self.err("vector registers in a list must be consecutive"));
            }
        }
        let mut lane = None;
        if self.eat('[') {
            lane = Some(self.parse_expr()?);
            self.expect(']')?;
        }
        Ok(Operand::VList {
            regs,
            arr: arr.unwrap(),
            lane,
        })
    }

    fn parse_gpr_base(&mut self) -> Result<Gpr, AsmError> {
        if let Some(Tok::Ident(n)) = self.peek().cloned()
            && let Some(Operand::Gpr(g)) = parse_reg_name(&n)
        {
            self.pos += 1;
            return Ok(g);
        }
        Err(self.err("expected general purpose register"))
    }

    fn parse_mem(&mut self) -> Result<Operand, AsmError> {
        self.expect('[')?;
        let base = self.parse_gpr_base()?;
        let mut off = MemOff::None;
        if self.eat(',') {
            let is_reg = matches!(self.peek(), Some(Tok::Ident(n)) if matches!(parse_reg_name(n), Some(Operand::Gpr(_))));
            if is_reg {
                let rm = self.parse_gpr_base()?;
                let mut ext = None;
                if self.eat(',') {
                    let kind = match self.peek().cloned() {
                        Some(Tok::Ident(n)) => ExtKind::from_name(&n.to_ascii_lowercase()),
                        _ => None,
                    };
                    let Some(kind) = kind else {
                        return Err(self.err("expected extend or shift specifier"));
                    };
                    self.pos += 1;
                    let amt = if self.peek() == Some(&Tok::Punct(']')) {
                        None
                    } else {
                        Some(self.parse_imm_expr()?)
                    };
                    ext = Some((kind, amt));
                }
                off = MemOff::Reg { rm, ext };
            } else {
                off = MemOff::Imm(self.parse_imm_expr()?);
            }
        }
        self.expect(']')?;
        let pre = self.eat('!');
        Ok(Operand::Mem { base, off, pre })
    }
}

/// Parse a whole source into statements.
pub fn parse(source: &str) -> Result<Vec<Stmt>, AsmError> {
    let mut out = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let lineno = idx + 1;
        for toks in tokenize_line(line, lineno)? {
            parse_statement(&toks, lineno, &mut out)?;
        }
    }
    Ok(out)
}

fn parse_statement(toks: &[Token], line: usize, out: &mut Vec<Stmt>) -> Result<(), AsmError> {
    let mut pos = 0;
    // Leading labels.
    while let (Some(a), Some(b)) = (toks.get(pos), toks.get(pos + 1)) {
        if b.tok != Tok::Punct(':') {
            break;
        }
        match &a.tok {
            Tok::Ident(name) if !name.starts_with('.') || name.len() > 1 => {
                out.push(Stmt {
                    kind: Kind::Label(name.clone()),
                    line,
                    col: a.col,
                });
            }
            Tok::Int(n) if *n >= 0 && *n <= u32::MAX as i128 => {
                out.push(Stmt {
                    kind: Kind::LocalLabel(*n as u32),
                    line,
                    col: a.col,
                });
            }
            _ => break,
        }
        pos += 2;
    }
    let rest = &toks[pos..];
    let Some(first) = rest.first() else {
        return Ok(());
    };
    let Tok::Ident(name) = &first.tok else {
        return Err(AsmError::at(
            line,
            first.col,
            "expected instruction or directive",
        ));
    };
    if rest.get(1).is_some_and(|t| t.tok == Tok::Punct('=')) && !name.starts_with('.') {
        // `sym = expr` is `.set sym, expr`.
        let mut toks = vec![
            first.clone(),
            Token {
                tok: Tok::Punct(','),
                col: rest[1].col,
                radix: None,
            },
        ];
        toks.extend_from_slice(&rest[2..]);
        out.push(Stmt {
            kind: Kind::Directive(".set".into(), toks),
            line,
            col: first.col,
        });
        return Ok(());
    }
    if name.starts_with('.') && name.len() > 1 && !name.contains('$') {
        // A directive (as opposed to an instruction mnemonic like `b.eq`).
        out.push(Stmt {
            kind: Kind::Directive(name.to_ascii_lowercase(), rest[1..].to_vec()),
            line,
            col: first.col,
        });
        return Ok(());
    }
    let mut cur = Cursor::new(&rest[1..], line);
    let mut ops = Vec::new();
    let mnemonic = name.to_ascii_lowercase();
    let sve = crate::aarch64::encode::sve::mnemonic_known(&mnemonic);
    let mut bad_ops = None;
    if !cur.at_end() {
        let parsed: Result<(), AsmError> = (|| {
            loop {
                ops.push(cur.parse_operand()?);
                if cur.eat(',') {
                    continue;
                }
                break;
            }
            cur.expect_end()
        })();
        if let Err(e) = parsed {
            if !sve {
                return Err(e);
            }
            ops.clear();
            bad_ops = Some(e.message);
        }
    }
    out.push(Stmt {
        kind: Kind::Insn(Insn {
            mnemonic,
            ops,
            raw: sve.then(|| rest[1..].to_vec()),
            bad_ops,
        }),
        line,
        col: first.col,
    });
    Ok(())
}

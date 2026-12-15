//! Syntax-independent representation of parsed x86-64 assembly.
//!
//! Both AT&T and Intel input are parsed into these types.  Instruction
//! operands are always stored in Intel order (destination first).

use super::regs::Reg;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Num(i128),
    Sym(String),
    /// `.`: the address of the current statement.
    Dot,
    /// Numeric local label reference (`1b`, `1f`).
    Local(u32, bool),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    LNot(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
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
    /// The value if the expression has no symbol references at all.
    pub fn constant(&self) -> Option<i128> {
        match self {
            Expr::Num(n) => Some(*n),
            Expr::Sym(_) | Expr::Dot | Expr::Local(..) => None,
            Expr::Neg(e) => Some(e.constant()?.wrapping_neg()),
            Expr::Not(e) => Some(!e.constant()?),
            Expr::LNot(e) => Some((e.constant()? == 0) as i128),
            Expr::Bin(op, a, b) => bin_op(*op, a.constant()?, b.constant()?),
        }
    }
}

pub fn bin_op(op: BinOp, a: i128, b: i128) -> Option<i128> {
    Some(match op {
        BinOp::Add => a.wrapping_add(b),
        BinOp::Sub => a.wrapping_sub(b),
        BinOp::Mul => a.wrapping_mul(b),
        BinOp::Div => a.checked_div(b)?,
        BinOp::Mod => a.checked_rem(b)?,
        BinOp::Shl => {
            if !(0..127).contains(&b) {
                return None;
            }
            a.wrapping_shl(b as u32)
        }
        BinOp::Shr => {
            if !(0..127).contains(&b) {
                return None;
            }
            a >> b
        }
        BinOp::And => a & b,
        BinOp::Or => a | b,
        BinOp::Xor => a ^ b,
        BinOp::Eq => -((a == b) as i128),
        BinOp::Ne => -((a != b) as i128),
        BinOp::Lt => -((a < b) as i128),
        BinOp::Gt => -((a > b) as i128),
        BinOp::Le => -((a <= b) as i128),
        BinOp::Ge => -((a >= b) as i128),
        BinOp::LAnd => -((a != 0 && b != 0) as i128),
        BinOp::LOr => -((a != 0 || b != 0) as i128),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mem {
    /// Segment override (index into es, cs, ss, ds, fs, gs).
    pub seg: Option<u8>,
    pub base: Option<Reg>,
    pub index: Option<Reg>,
    pub scale: u8,
    pub disp: Expr,
    /// Whether any displacement was written (`0(%rax)` forces a disp8).
    pub has_disp: bool,
    /// Access size in bytes from a `ptr` annotation.
    pub size: Option<u16>,
    /// A plain symbol or number operand (usable as a branch target).
    pub bare: bool,
}

/// An AVX-512 decoration on an operand (`{%k1}`, `{z}`, `{1to8}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Decor {
    pub mask: Option<u8>,
    pub zero: bool,
    /// Broadcast element count from `{1toN}`.
    pub bcst: Option<u8>,
    /// Rounding / SAE control `{rn-sae}` etc: 0..3 rounding, 4 = `{sae}`.
    pub rc: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpKind {
    Reg(Reg),
    Imm(Expr),
    Mem(Mem),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operand {
    pub kind: OpKind,
    pub decor: Decor,
    /// AT&T `*` (indirect branch operand).
    pub indirect: bool,
}

impl Operand {
    pub fn new(kind: OpKind) -> Self {
        Self {
            kind,
            decor: Decor::default(),
            indirect: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    Lock,
    Rep,
    Repne,
    Data16,
    Addr32,
    Notrack,
    Xacquire,
    Xrelease,
    Bnd,
    /// Segment override prefix written as an instruction prefix (`cs`, `ds`...).
    Seg(u8),
    /// `{vex}`, `{vex2}`, `{vex3}`, `{evex}`, `{load}`, `{store}`, `{disp8}`, `{disp32}`.
    Pseudo(Pseudo),
    /// `rex64` / `rex` style prefixes with their raw bits.
    Rex(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pseudo {
    Vex,
    Vex2,
    Vex3,
    Evex,
    Load,
    Store,
    Disp8,
    Disp32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    pub prefixes: Vec<Prefix>,
    pub mnemonic: String,
    pub ops: Vec<Operand>,
    /// Parsed in Intel syntax (no size suffixes).
    pub intel: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Directive {
    Section {
        name: String,
        flags: String,
    },
    Data {
        size: u8,
        values: Vec<Expr>,
    },
    Float {
        double: bool,
        values: Vec<f64>,
    },
    Ascii {
        strings: Vec<Vec<u8>>,
        zero: bool,
    },
    Align {
        /// Alignment in bytes.
        align: Expr,
        fill: Option<Expr>,
        max: Option<Expr>,
        /// Size of the fill value (`.balignw` = 2, `.balignl` = 4).
        fill_size: u8,
        pow2: bool,
    },
    Space {
        size: Expr,
        fill: Option<Expr>,
    },
    Fill {
        count: Expr,
        size: Option<Expr>,
        value: Option<Expr>,
    },
    Org {
        offset: Expr,
        fill: Option<Expr>,
    },
    Equ {
        name: String,
        value: Expr,
        redefinable: bool,
    },
    Global(Vec<String>),
    Uleb(Vec<Expr>),
    Sleb(Vec<Expr>),
    Ignored,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Label(String),
    LocalLabel(u32),
    Directive(Directive),
    Instr(Instr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub line: usize,
    pub column: usize,
}

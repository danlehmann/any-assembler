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
    /// Arithmetic right shift (Intel-syntax operands).
    Sar,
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
    /// Number of symbol references (labels, `.`, numeric label references).
    pub fn sym_count(&self) -> usize {
        match self {
            Expr::Num(_) => 0,
            Expr::Sym(_) | Expr::Dot | Expr::Local(..) => 1,
            Expr::Neg(e) | Expr::Not(e) | Expr::LNot(e) => e.sym_count(),
            Expr::Bin(_, a, b) => a.sym_count() + b.sym_count(),
        }
    }

    /// The value if the expression has no symbol references at all.
    pub fn constant(&self) -> Option<i128> {
        match self {
            Expr::Num(n) => Some(*n),
            Expr::Sym(_) | Expr::Dot | Expr::Local(..) => None,
            Expr::Neg(e) => Some((e.constant()? as i64).wrapping_neg() as i128),
            Expr::Not(e) => Some(!(e.constant()? as i64) as i128),
            Expr::LNot(e) => Some((e.constant()? == 0) as i128),
            Expr::Bin(op, a, b) => bin_op(*op, a.constant()?, b.constant()?),
        }
    }
}

/// Evaluate a binary operator with LLVM's semantics: 64-bit two's complement
/// wrapping, signed `/` and `%`, logical `>>`, comparisons giving -1 and
/// `&&`/`||` giving 1.
pub fn bin_op(op: BinOp, a: i128, b: i128) -> Option<i128> {
    let (x, y) = (a as i64, b as i64);
    let t = |c: bool| -(c as i128);
    Some(match op {
        BinOp::Add => x.wrapping_add(y) as i128,
        BinOp::Sub => x.wrapping_sub(y) as i128,
        BinOp::Mul => x.wrapping_mul(y) as i128,
        BinOp::Div => x.checked_div(y).or((y == -1).then_some(x))? as i128,
        BinOp::Mod => x.checked_rem(y).or((y == -1).then_some(0))? as i128,
        BinOp::Shl => x.wrapping_shl((y & 63) as u32) as i128,
        BinOp::Shr => ((x as u64) >> (y & 63)) as i64 as i128,
        BinOp::Sar => (x >> (y & 63)) as i128,
        BinOp::And => (x & y) as i128,
        BinOp::Or => (x | y) as i128,
        BinOp::Xor => (x ^ y) as i128,
        BinOp::Eq => t(x == y),
        BinOp::Ne => t(x != y),
        BinOp::Lt => t(x < y),
        BinOp::Gt => t(x > y),
        BinOp::Le => t(x <= y),
        BinOp::Ge => t(x >= y),
        BinOp::LAnd => (x != 0 && y != 0) as i128,
        BinOp::LOr => (x != 0 || y != 0) as i128,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mem {
    /// Segment override (index into es, cs, ss, ds, fs, gs).
    pub seg: Option<u8>,
    pub base: Option<Reg>,
    pub index: Option<Reg>,
    pub scale: u8,
    /// An Intel `reg*scale` term was written (even `*1`).
    pub scaled: bool,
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
    /// A standalone `{rn-sae}` / `{sae}` pseudo-operand (not a real operand).
    pub deco_only: bool,
}

impl Operand {
    pub fn new(kind: OpKind) -> Self {
        Self {
            kind,
            decor: Decor::default(),
            indirect: false,
            deco_only: false,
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
    /// `{rex}`: always emit a REX prefix.
    Rex,
    /// `{rex2}`: use the REX2 prefix (APX).
    Rex2,
    /// `{nf}`: suppress status flag updates (APX).
    Nf,
    Disp8,
    Disp32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instr {
    /// Pseudo prefixes that apply to the instruction and the `lock`/`rep`/`repne`/`notrack` flags.
    pub prefixes: Vec<Prefix>,
    /// The bytes of the standalone prefixes (`data16`, `addr32`, `rex64`, segment, `xacquire`,
    /// `xrelease`) in written order.  LLVM emits each as an instruction of its own, so a pseudo
    /// prefix written before one of them applies to it, not to the instruction.
    pub lead: Vec<u8>,
    pub mnemonic: String,
    pub ops: Vec<Operand>,
    /// Parsed in Intel syntax (no size suffixes).
    pub intel: bool,
    /// The `{dfv=...}` operand of a conditional compare, as the EVEX.vvvv bits (OF, SF, ZF, CF).
    pub dfv: Option<u8>,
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
    /// `.nops size[, max-nop-length]`.
    Nops {
        size: Expr,
        control: Option<Expr>,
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

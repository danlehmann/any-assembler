//! Abstract syntax tree for the RISC-V assembler front end.
//!
//! The tree deliberately stays close to the source syntax.  Instruction
//! pseudo-expansion happens later, during layout/encoding, because several
//! pseudo-instructions (notably `li` and `la`) do not have a fixed size.

use crate::target::{Extensions, Xlen};

/// A source expression.
///
/// Values are kept as `i128` while parsing so that operations do not overflow
/// prematurely.  The encoder narrows them to the target XLEN at the point where
/// an instruction or data directive is emitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Const(i128),
    /// `.` evaluates to the current address in the active section.
    CurrentLocation,
    Symbol(String),
    /// Numeric local label reference, e.g. `1f` (`forward == true`) or `1b`.
    Local {
        number: u64,
        forward: bool,
    },
    Unary {
        op: UnaryOp,
        value: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// A RISC-V relocation-style function: `%hi`, `%lo`, `%pcrel_hi`, or
    /// `%pcrel_lo`.
    Reloc {
        kind: RelocKind,
        value: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Plus,
    Neg,
    Not,
    LogicalNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Shl,
    Shr,
    And,
    Or,
    /// `a ! b`: `a | ~b`.
    OrNot,
    Xor,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    LogicalAnd,
    LogicalOr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocKind {
    Hi,
    Lo,
    PcrelHi,
    PcrelLo,
}

/// A register operand, stored as its numeric `x0`..`x31` index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reg(pub u8);

/// One instruction operand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    Reg(Reg),
    /// A floating-point register `f0`..`f31` (`ft0`, `fa0`, `fs0`, ...).
    FpReg(Reg),
    /// A vector register `v0`..`v31`.
    VReg(Reg),
    /// The mask operand `v0.t`.
    VMask,
    /// A floating-point literal such as `1.0` or `-0x1p-16` (the bits of
    /// its `f64` value); only `fli.*` accepts one.
    Real(u64),
    Expr(Expr),
    /// `offset(base)`.  `offset` defaults to zero for `(base)`.
    Mem {
        base: Reg,
        offset: Expr,
    },
    /// `{ra, s0-s2}`: a Zcmp register list.  Each entry is a register or a
    /// `first-last` range; `numeric` is whether the registers were written as
    /// `x1`, `x8-x9` rather than by ABI name (the two cannot be mixed).
    RegList {
        items: Vec<(Reg, Option<Reg>)>,
        numeric: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    /// Lower-case mnemonic, including suffixes such as `.w` or `.aqrl`.
    pub mnemonic: String,
    pub operands: Vec<Operand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Label {
    Named(String),
    Local(u64),
}

/// A directive.  Directives that are accepted but do not affect this backend
/// (`.type`, `.option`, `.syntax`, ...) are represented by `Ignored`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    Section(String),
    Global(Vec<String>),
    /// `.option rvc` / `.option norvc`.
    OptionRvc(bool),
    /// `.option arch, +ext, -ext`: `(enable, extension)` pairs in source
    /// order.
    ///
    /// As in LLVM, removing an extension leaves the subsets it implied
    /// enabled: after `-c`, Zca still allows `c.*` mnemonics.  Use
    /// `.option norvc` to turn compressed instructions off.
    OptionArchModify(Vec<(bool, Extensions)>),
    /// A full ISA string in `.option arch`, replacing the enabled extensions.
    /// It carries its address width so the layout pass can reject an ISA for
    /// the wrong RV32/RV64 target.
    OptionArchSet {
        xlen: Xlen,
        extensions: Extensions,
    },
    OptionPush,
    OptionPop,
    /// `.align`/`.p2align`: alignment is `1 << power` bytes.
    Align {
        power: Expr,
        fill: Option<Expr>,
        max_skip: Option<Expr>,
    },
    /// `.balign`: alignment is the expression's value in bytes.
    Balign {
        alignment: Expr,
        fill: Option<Expr>,
        max_skip: Option<Expr>,
    },
    Byte(Vec<Expr>),
    Short(Vec<Expr>),
    Word(Vec<Expr>),
    Dword(Vec<Expr>),
    Space {
        size: Expr,
        fill: Option<Expr>,
    },
    Fill {
        count: Expr,
        size: Option<Expr>,
        value: Option<Expr>,
    },
    Ascii(Vec<Vec<u8>>),
    Asciz(Vec<Vec<u8>>),
    Equ {
        name: String,
        value: Expr,
    },
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatementKind {
    Label(Label),
    Directive(Directive),
    Instruction(Instruction),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub kind: StatementKind,
    pub line: usize,
    /// 1-based source column of the statement, when known.
    pub column: usize,
}

impl std::fmt::Display for Operand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Reg(reg) => write!(f, "integer register x{}", reg.0),
            Self::FpReg(reg) => write!(f, "floating-point register f{}", reg.0),
            Self::VReg(reg) => write!(f, "vector register v{}", reg.0),
            Self::VMask => write!(f, "the mask operand `v0.t`"),
            Self::Real(_) => write!(f, "a floating-point constant"),
            Self::Expr(_) => write!(f, "an expression"),
            Self::Mem { .. } => write!(f, "a memory operand"),
            Self::RegList { .. } => write!(f, "a register list"),
        }
    }
}

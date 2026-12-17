//! Abstract syntax tree for the MIPS assembler front end.
//!
//! The tree stays close to the source syntax.  Macro expansion happens in the
//! encoder because the size of many pseudo-instructions depends on their
//! operands.

use super::MipsArch;

/// A source expression.  Values are `i128` so intermediate results never
/// overflow; the encoder narrows them where an instruction or directive needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Const(i128),
    /// A floating-point literal, as the bits of an `f64`.
    Float(u64),
    /// `.`: the address of the current statement.
    CurrentLocation,
    Symbol(String),
    /// Numeric local label reference, e.g. `1f` or `1b`.
    Local {
        number: u32,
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
    /// `%hi(x)`, `%lo(x)`, `%higher(x)` or `%highest(x)`.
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
    Higher,
    Highest,
}

/// The element index of an MSA lane operand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lane {
    Imm(Expr),
    Reg(u8),
}

/// One instruction operand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    /// `$0`..`$31` or a named general register.
    Gpr(u8),
    /// `$f0`..`$f31`.
    Fpr(u8),
    /// `$fcc0`..`$fcc7`.
    Fcc(u8),
    /// `$ac0`..`$ac3`.
    Acc(u8),
    /// `$w0`..`$w31`: an MSA vector register.
    Wreg(u8),
    /// `$w1[3]` or `$w1[$4]`: an MSA vector register with an element index.
    Wlane {
        reg: u8,
        lane: Lane,
    },
    /// An MSA control register: `$msair`, `$msacsr`, ... (numbers are plain registers).
    Msac(u8),
    Expr(Expr),
    /// `offset(base)`; `(base)` has offset zero.
    Mem {
        offset: Expr,
        base: u8,
    },
    /// `index(base)`, used by the indexed FP loads and stores.
    Index {
        index: u8,
        base: u8,
    },
    /// The register list of `lwm32`, `swm32`, `lwm16` and `swm16` (`$16, $17, $ra` or
    /// `$16-$17, $ra`).
    RegList(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    /// Lower-case mnemonic, including suffixes such as `.s`.
    pub mnemonic: String,
    pub operands: Vec<Operand>,
    /// Bit `i` is set when operand `i` was written as a plain `$N` register number.
    /// Coprocessor and hardware register operands accept nothing else.
    pub numeric: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Label {
    Named(String),
    Local(u32),
}

/// A `.set` option that changes assembler state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetOption {
    Reorder(bool),
    Macro(bool),
    /// `.set at`/`.set noat`/`.set at=$reg`: the register macros may use.
    At(Option<u8>),
    Arch(MipsArch),
    /// `.set arch=octeon` and `arch=octeon+`: MIPS64 release 2 with the Octeon instructions.
    Octeon {
        plus: bool,
    },
    /// `.set mips0`: back to the architecture of the command line.
    ResetArch,
    /// `.set fp=32|64|xx` and `.module fp=...`.
    Fp(FpMode),
    /// `.set dsp`, `.set nomsa`, ...: enable or disable an extension.
    Ext {
        on: bool,
        ext: super::MipsExt,
    },
    Push,
    Pop,
    /// Accepted and without effect on encoding.
    Ignored,
}

/// Floating-point register model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpMode {
    Fp32,
    Fpxx,
    Fp64,
}

/// A directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    /// `.rept count` ... `.endr`; expanded before assembly.
    Rept(Expr),
    Endr,
    Section(String),
    Global(Vec<String>),
    /// `.align`/`.p2align`: alignment is `1 << power` bytes.
    Align {
        power: Expr,
        fill: Option<Expr>,
        /// Skip the alignment when more padding than this is needed.
        max: Option<Expr>,
    },
    Balign {
        alignment: Expr,
        fill: Option<Expr>,
        max: Option<Expr>,
    },
    Byte(Vec<Expr>),
    Short(Vec<Expr>),
    Word(Vec<Expr>),
    Dword(Vec<Expr>),
    /// `.float`/`.single`.
    Float(Vec<Expr>),
    /// `.double`.
    Double(Vec<Expr>),
    Space {
        size: Expr,
        fill: Option<Expr>,
    },
    Fill {
        count: Expr,
        size: Option<Expr>,
        value: Option<Expr>,
    },
    /// `.insn`: the labels before it are code labels.
    Insn,
    /// `.org offset[, fill]`: advance to `offset` from the start of the section.
    Org {
        offset: Expr,
        fill: Option<Expr>,
    },
    Ascii(Vec<Vec<u8>>),
    Asciz(Vec<Vec<u8>>),
    Equ {
        name: String,
        value: Expr,
    },
    Set(SetOption),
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
    /// 1-based source column of the statement.
    pub column: usize,
}

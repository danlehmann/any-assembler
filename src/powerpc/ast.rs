//! Abstract syntax tree for the PowerPC assembler front end.

/// A source expression.  Values are kept as `i128` while parsing so that
/// operations do not overflow prematurely.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Const(i128),
    /// `.` evaluates to the current address in the active section.
    CurrentLocation,
    Symbol(String),
    /// Numeric local label reference, e.g. `1f` (`forward == true`) or `1b`.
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
    /// `(expr)@l`, `1+2@ha`, ...: a modifier after a number or group applies
    /// to the whole expression at that nesting level and ends it.
    Modifier {
        kind: Modifier,
        value: Box<Expr>,
    },
    /// `sym@l`, `sym@ha`, ...: a modifier on a symbol.  It applies to the
    /// value of the whole expression the symbol is part of (`sym@ha+4` is
    /// `ha(sym+4)`), because it stands for a relocation.
    Marked {
        kind: Modifier,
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

/// The `@l`/`@ha`/... operators of the ELF PowerPC assembly syntax.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    /// `@l`: bits 0..16.
    Lo,
    /// `@h`: bits 16..32.
    Hi,
    /// `@ha`: bits 16..32 of the value plus 0x8000.
    Ha,
    /// `@higher`: bits 32..48.
    Higher,
    /// `@highera`: bits 32..48 of the value plus 0x8000.
    HigherA,
    /// `@highest`: bits 48..64.
    Highest,
    /// `@highesta`: bits 48..64 of the value plus 0x8000.
    HighestA,
    /// `@pcrel`: the distance from the instruction to the target, for the
    /// 34-bit displacements of prefixed instructions.
    PcRel,
}

/// One instruction operand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    /// Register names and bare numbers alike are expressions, as in LLVM.
    Expr(Expr),
    /// `offset(base)`.
    Mem { offset: Expr, base: Expr },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    /// Lower-case mnemonic, including suffixes such as `.`, `+` and `-`.
    pub mnemonic: String,
    pub operands: Vec<Operand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Label {
    Named(String),
    Local(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    /// Switch section; `executable` is `Some` when flags were given.
    Section {
        name: String,
        executable: Option<bool>,
    },
    Global(Vec<String>),
    /// `.align`/`.p2align`: alignment is `1 << power` bytes.
    Align {
        power: Expr,
        fill: Option<Expr>,
        max: Option<Expr>,
    },
    /// `.balign`: alignment is the expression's value in bytes.
    Balign {
        alignment: Expr,
        fill: Option<Expr>,
        max: Option<Expr>,
    },
    /// Data of `size` bytes per value.
    Data {
        size: u8,
        values: Vec<Expr>,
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
    /// 1-based source column of the statement.
    pub column: usize,
}

//! Floating-point instruction tables for the RISC-V backend.
//!
//! This module is pure data and parsing helpers (register names, floating
//! point literals, instruction shapes); the encoder that turns a parsed
//! instruction into words lives in `fp_encode.rs`, as part of `encode`.
//!
//! Instructions are described by a [`Spec`]: the fixed bits of the word, the
//! register class of each operand, how the optional rounding-mode operand
//! behaves and which extensions (and XLEN) the instruction needs.  The
//! tables follow LLVM's `RISCVInstrInfoF/D/Q/Zfh/Zfa/Zfbfmin.td`:
//!
//! * `F`, `D`, `Q`, `Zfh` arithmetic, comparison, conversion and move
//!   instructions, with LLVM's rounding-mode defaults (`dyn`, except `rne` for
//!   the exact widening conversions such as `fcvt.d.s` and `fcvt.d.w`);
//! * `Zfhmin`/`Zhinxmin`, `Zfbfmin`, `Zfa` (`fli`, `fminm`, `fround`, ...);
//! * the `Zfinx` family, which uses the same mnemonics with integer
//!   registers (even/odd register pairs for `Zdinx` on RV32);
//! * floating-point loads and stores, including the `flw rd, symbol, tmp`
//!   pseudo-instructions, and the `fcsr`/`frm`/`fflags` pseudo-instructions.

use crate::target::{Extensions, Xlen};

/// A floating-point format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fmt {
    S,
    D,
    H,
    Q,
}

impl Fmt {
    /// The `fmt` field of the encoding.
    pub const fn bits(self) -> u32 {
        match self {
            Self::S => 0,
            Self::D => 1,
            Self::H => 2,
            Self::Q => 3,
        }
    }

    fn from_suffix(suffix: &str) -> Option<Self> {
        match suffix {
            "s" => Some(Self::S),
            "d" => Some(Self::D),
            "h" => Some(Self::H),
            "q" => Some(Self::Q),
            _ => None,
        }
    }

    /// The extension a plain instruction of this format needs.
    const fn need(self) -> Need {
        match self {
            Self::S => Need::S,
            Self::D => Need::D,
            Self::H => Need::H,
            Self::Q => Need::Q,
        }
    }
}

/// What kind of register an operand is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// An integer register.
    Gpr,
    /// A value of this format: a floating-point register, or with `Zfinx` an
    /// integer register (a pair of them for `D` on RV32).
    Fp(Fmt),
}

/// How an instruction's rounding-mode operand behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rm {
    /// No rounding-mode operand; `funct3` is part of the fixed bits.
    None,
    /// Optional, defaulting to `dyn`.
    Dyn,
    /// Optional, defaulting to `rne` (exact conversions).
    Rne,
    /// Mandatory, and only `rtz` is accepted (`fcvtmod.w.d`).
    Rtz,
}

/// The extensions an instruction needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// `F` or `Zfinx`.
    S,
    /// `D` or `Zdinx`.
    D,
    /// `Zfh` or `Zhinx`.
    H,
    /// `Q`.
    Q,
    /// `F` (floating-point registers only).
    F,
    /// `D` (floating-point registers only).
    Df,
    /// `Zfhmin` or `Zfbfmin` (half-precision loads, stores and moves).
    HalfMove,
    /// `Zfhmin` or `Zhinxmin`.
    Hmin,
    /// `Zfhmin` with `D`, or `Zhinxmin` with `Zdinx`.
    HminD,
    /// `Zfbfmin`.
    Bf16,
    /// `Zfa` (single precision).
    ZfaS,
    /// `Zfa` with `D`.
    ZfaD,
    /// `Zfa` with `Zfh`.
    ZfaH,
    /// `Zfa` with `Q`.
    ZfaQ,
}

impl Need {
    pub fn satisfied(self, ext: Extensions) -> bool {
        match self {
            Self::S => ext.intersects(Extensions::F | Extensions::ZFINX),
            Self::D => ext.intersects(Extensions::D | Extensions::ZDINX),
            Self::H => ext.intersects(Extensions::ZFH | Extensions::ZHINX),
            Self::Q => ext.contains(Extensions::Q),
            Self::F => ext.contains(Extensions::F),
            Self::Df => ext.contains(Extensions::D),
            Self::HalfMove => ext.intersects(Extensions::ZFHMIN | Extensions::ZFBFMIN),
            Self::Hmin => ext.intersects(Extensions::ZFHMIN | Extensions::ZHINXMIN),
            Self::HminD => {
                (ext.contains(Extensions::ZFHMIN) && ext.contains(Extensions::D))
                    || (ext.contains(Extensions::ZHINXMIN) && ext.contains(Extensions::ZDINX))
            }
            Self::Bf16 => ext.contains(Extensions::ZFBFMIN),
            Self::ZfaS => ext.contains(Extensions::ZFA),
            Self::ZfaD => ext.contains(Extensions::ZFA | Extensions::D),
            Self::ZfaH => ext.contains(Extensions::ZFA | Extensions::ZFH),
            Self::ZfaQ => ext.contains(Extensions::ZFA | Extensions::Q),
        }
    }

    /// The requirement as shown in error messages.
    pub fn describe(self) -> &'static str {
        match self {
            Self::S => "F or Zfinx",
            Self::D => "D or Zdinx",
            Self::H => "Zfh or Zhinx",
            Self::Q => "Q",
            Self::F => "F",
            Self::Df => "D",
            Self::HalfMove => "Zfhmin or Zfbfmin",
            Self::Hmin => "Zfhmin or Zhinxmin",
            Self::HminD => "(Zfhmin and D) or (Zhinxmin and Zdinx)",
            Self::Bf16 => "Zfbfmin",
            Self::ZfaS => "Zfa",
            Self::ZfaD => "Zfa and D",
            Self::ZfaH => "Zfa and Zfh",
            Self::ZfaQ => "Zfa and Q",
        }
    }
}

/// What an instruction's last explicit operand is, beyond registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    None,
    /// `fli`: a constant from the Zfa table.
    Fli,
}

/// The shape of one floating-point instruction.
#[derive(Debug, Clone, Copy)]
pub struct Spec {
    /// Fixed bits: opcode, `funct7`, constant `rs2`, and `funct3` when the
    /// instruction has no rounding-mode operand.
    pub word: u32,
    pub rd: Option<Class>,
    pub rs1: Option<Class>,
    pub rs2: Option<Class>,
    pub rs3: Option<Class>,
    pub rm: Rm,
    pub need: Need,
    pub xlen: Option<Xlen>,
    /// A pseudo-instruction that repeats its source in `rs2` (`fmv.s`).
    pub dup_rs2: bool,
    /// A pseudo-instruction that swaps its sources (`fgt.s`).
    pub swap: bool,
    pub extra: Extra,
}

impl Spec {
    const fn new(word: u32, need: Need) -> Self {
        Self {
            word,
            rd: None,
            rs1: None,
            rs2: None,
            rs3: None,
            rm: Rm::None,
            need,
            xlen: None,
            dup_rs2: false,
            swap: false,
            extra: Extra::None,
        }
    }

    const fn regs(mut self, rd: Class, rs1: Class) -> Self {
        self.rd = Some(rd);
        self.rs1 = Some(rs1);
        self
    }

    const fn rs2(mut self, class: Class) -> Self {
        self.rs2 = Some(class);
        self
    }

    const fn rm(mut self, rm: Rm) -> Self {
        self.rm = rm;
        self
    }

    const fn only(mut self, xlen: Xlen) -> Self {
        self.xlen = Some(xlen);
        self
    }

    /// The number of register operands (and `fli` constant).
    pub fn operand_count(&self) -> usize {
        [self.rd, self.rs1, self.rs2, self.rs3]
            .iter()
            .filter(|class| class.is_some())
            .count()
            + usize::from(self.extra == Extra::Fli)
    }
}

const OP_FP: u32 = 0x53;

/// The fixed bits of an OP-FP instruction.
const fn op_fp(funct5: u32, fmt: u32, rs2: u32, funct3: u32) -> u32 {
    (funct5 << 27) | (fmt << 25) | (rs2 << 20) | (funct3 << 12) | OP_FP
}

/// Look up a floating-point instruction (not a load, store or CSR
/// pseudo-instruction) by lower-case mnemonic.
pub fn lookup(name: &str) -> Option<Spec> {
    if let Some(rest) = name.strip_prefix("fcvt.") {
        return lookup_convert(rest);
    }
    let gpr = Class::Gpr;
    match name {
        "fmv.x.w" | "fmv.x.s" => {
            return Some(Spec::new(op_fp(0x1c, 0, 0, 0), Need::F).regs(gpr, Class::Fp(Fmt::S)));
        }
        "fmv.w.x" | "fmv.s.x" => {
            return Some(Spec::new(op_fp(0x1e, 0, 0, 0), Need::F).regs(Class::Fp(Fmt::S), gpr));
        }
        "fmv.x.d" => {
            return Some(
                Spec::new(op_fp(0x1c, 1, 0, 0), Need::Df)
                    .regs(gpr, Class::Fp(Fmt::D))
                    .only(Xlen::X64),
            );
        }
        "fmv.d.x" => {
            return Some(
                Spec::new(op_fp(0x1e, 1, 0, 0), Need::Df)
                    .regs(Class::Fp(Fmt::D), gpr)
                    .only(Xlen::X64),
            );
        }
        "fmv.x.h" => {
            return Some(
                Spec::new(op_fp(0x1c, 2, 0, 0), Need::HalfMove).regs(gpr, Class::Fp(Fmt::H)),
            );
        }
        "fmv.h.x" => {
            return Some(
                Spec::new(op_fp(0x1e, 2, 0, 0), Need::HalfMove).regs(Class::Fp(Fmt::H), gpr),
            );
        }
        "fmvh.x.d" => {
            return Some(
                Spec::new(op_fp(0x1c, 1, 1, 0), Need::ZfaD)
                    .regs(gpr, Class::Fp(Fmt::D))
                    .only(Xlen::X32),
            );
        }
        "fmvp.d.x" => {
            return Some(
                Spec::new(op_fp(0x16, 1, 0, 0), Need::ZfaD)
                    .regs(Class::Fp(Fmt::D), gpr)
                    .rs2(gpr)
                    .only(Xlen::X32),
            );
        }
        "fmvh.x.q" => {
            return Some(
                Spec::new(op_fp(0x1c, 3, 1, 0), Need::ZfaQ)
                    .regs(gpr, Class::Fp(Fmt::Q))
                    .only(Xlen::X64),
            );
        }
        "fmvp.q.x" => {
            return Some(
                Spec::new(op_fp(0x16, 3, 0, 0), Need::ZfaQ)
                    .regs(Class::Fp(Fmt::Q), gpr)
                    .rs2(gpr)
                    .only(Xlen::X64),
            );
        }
        "fcvtmod.w.d" => {
            return Some(
                Spec::new(op_fp(0x18, 1, 8, 1), Need::ZfaD)
                    .regs(gpr, Class::Fp(Fmt::D))
                    .rm(Rm::Rtz),
            );
        }
        _ => {}
    }

    let (stem, suffix) = name.rsplit_once('.')?;
    let fmt = Fmt::from_suffix(suffix)?;
    let fp = Class::Fp(fmt);
    let need = fmt.need();
    let sign_inject = |funct3| Spec::new(op_fp(4, fmt.bits(), 0, funct3), need);
    let arith = |funct5| {
        Spec::new(op_fp(funct5, fmt.bits(), 0, 0), need)
            .regs(fp, fp)
            .rs2(fp)
            .rm(Rm::Dyn)
    };
    let binary = |funct5, funct3, need| {
        Spec::new(op_fp(funct5, fmt.bits(), 0, funct3), need)
            .regs(fp, fp)
            .rs2(fp)
    };
    let compare = |funct3, need| {
        Spec::new(op_fp(0x14, fmt.bits(), 0, funct3), need)
            .regs(gpr, fp)
            .rs2(fp)
    };
    let fused = |opcode| {
        let mut spec = Spec::new((fmt.bits() << 25) | opcode, need)
            .regs(fp, fp)
            .rs2(fp)
            .rm(Rm::Dyn);
        spec.rs3 = Some(fp);
        spec
    };
    let round = |rs2| {
        Spec::new(op_fp(8, fmt.bits(), rs2, 0), zfa_need(fmt))
            .regs(fp, fp)
            .rm(Rm::Dyn)
    };
    let spec = match stem {
        "fadd" => arith(0),
        "fsub" => arith(1),
        "fmul" => arith(2),
        "fdiv" => arith(3),
        "fsqrt" => Spec::new(op_fp(0x0b, fmt.bits(), 0, 0), need)
            .regs(fp, fp)
            .rm(Rm::Dyn),
        "fsgnj" => binary(4, 0, need),
        "fsgnjn" => binary(4, 1, need),
        "fsgnjx" => binary(4, 2, need),
        "fmin" => binary(5, 0, need),
        "fmax" => binary(5, 1, need),
        "fminm" => binary(5, 2, zfa_need(fmt)),
        "fmaxm" => binary(5, 3, zfa_need(fmt)),
        "feq" => compare(2, need),
        "flt" => compare(1, need),
        "fle" => compare(0, need),
        "fleq" => compare(4, zfa_need(fmt)),
        "fltq" => compare(5, zfa_need(fmt)),
        "fclass" => Spec::new(op_fp(0x1c, fmt.bits(), 0, 1), need).regs(gpr, fp),
        "fmadd" => fused(0x43),
        "fmsub" => fused(0x47),
        "fnmsub" => fused(0x4b),
        "fnmadd" => fused(0x4f),
        "fround" => round(4),
        "froundnx" => round(5),
        "fmv" | "fabs" | "fneg" => {
            let funct3 = match stem {
                "fmv" => 0,
                "fneg" => 1,
                _ => 2,
            };
            let mut spec = sign_inject(funct3).regs(fp, fp);
            spec.dup_rs2 = true;
            spec
        }
        "fgt" | "fge" => {
            let mut spec = compare(if stem == "fgt" { 1 } else { 0 }, need);
            spec.swap = true;
            spec
        }
        "fli" => {
            let mut spec = Spec::new(op_fp(0x1e, fmt.bits(), 1, 0), zfa_need(fmt));
            spec.rd = Some(fp);
            spec.extra = Extra::Fli;
            spec
        }
        _ => return None,
    };
    Some(spec)
}

const fn zfa_need(fmt: Fmt) -> Need {
    match fmt {
        Fmt::S => Need::ZfaS,
        Fmt::D => Need::ZfaD,
        Fmt::H => Need::ZfaH,
        Fmt::Q => Need::ZfaQ,
    }
}

/// A conversion operand type: an integer width or a floating-point format.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ty {
    /// `w`, `wu`, `l`, `lu`: the `rs2` value.
    Int(u32),
    Fp(Fmt),
    Bf16,
}

fn conversion_type(name: &str) -> Option<Ty> {
    match name {
        "w" => Some(Ty::Int(0)),
        "wu" => Some(Ty::Int(1)),
        "l" => Some(Ty::Int(2)),
        "lu" => Some(Ty::Int(3)),
        "bf16" => Some(Ty::Bf16),
        other => Fmt::from_suffix(other).map(Ty::Fp),
    }
}

/// `fcvt.<to>.<from>`, given the text after `fcvt.`.
fn lookup_convert(rest: &str) -> Option<Spec> {
    let gpr = Class::Gpr;
    let (to, from) = rest.split_once('.')?;
    let (to, from) = (conversion_type(to)?, conversion_type(from)?);
    match (to, from) {
        // Floating point to integer.
        (Ty::Int(kind), Ty::Fp(fmt)) => {
            let mut spec = Spec::new(op_fp(0x18, fmt.bits(), kind, 0), fmt.need())
                .regs(gpr, Class::Fp(fmt))
                .rm(Rm::Dyn);
            if kind >= 2 {
                spec = spec.only(Xlen::X64);
            }
            Some(spec)
        }
        // Integer to floating point.
        (Ty::Fp(fmt), Ty::Int(kind)) => {
            let exact = match fmt {
                Fmt::D => kind < 2,
                Fmt::Q => true,
                _ => false,
            };
            let mut spec = Spec::new(op_fp(0x1a, fmt.bits(), kind, 0), fmt.need())
                .regs(Class::Fp(fmt), gpr)
                .rm(if exact { Rm::Rne } else { Rm::Dyn });
            if kind >= 2 {
                spec = spec.only(Xlen::X64);
            }
            Some(spec)
        }
        (Ty::Fp(to), Ty::Fp(from)) => {
            let (rm, need) = match (to, from) {
                (Fmt::S, Fmt::D) => (Rm::Dyn, Need::D),
                (Fmt::S, Fmt::H) => (Rm::Rne, Need::Hmin),
                (Fmt::S, Fmt::Q) => (Rm::Dyn, Need::Q),
                (Fmt::D, Fmt::S) => (Rm::Rne, Need::D),
                (Fmt::D, Fmt::H) => (Rm::Rne, Need::HminD),
                (Fmt::D, Fmt::Q) => (Rm::Dyn, Need::Q),
                (Fmt::H, Fmt::S) => (Rm::Dyn, Need::Hmin),
                (Fmt::H, Fmt::D) => (Rm::Dyn, Need::HminD),
                (Fmt::Q, Fmt::S | Fmt::D) => (Rm::Rne, Need::Q),
                _ => return None,
            };
            Some(
                Spec::new(op_fp(8, to.bits(), from.bits(), 0), need)
                    .regs(Class::Fp(to), Class::Fp(from))
                    .rm(rm),
            )
        }
        (Ty::Bf16, Ty::Fp(Fmt::S)) => Some(
            Spec::new(op_fp(8, Fmt::H.bits(), 8, 0), Need::Bf16)
                .regs(Class::Fp(Fmt::H), Class::Fp(Fmt::S))
                .rm(Rm::Dyn),
        ),
        (Ty::Fp(Fmt::S), Ty::Bf16) => Some(
            Spec::new(op_fp(8, Fmt::S.bits(), 6, 0), Need::Bf16)
                .regs(Class::Fp(Fmt::S), Class::Fp(Fmt::H))
                .rm(Rm::Rne),
        ),
        _ => None,
    }
}

/// A floating-point load or store.
#[derive(Debug, Clone, Copy)]
pub struct MemOp {
    pub store: bool,
    pub funct3: u32,
    pub fmt: Fmt,
    pub need: Need,
}

/// `flw`, `fsw`, `fld`, `fsd`, `flh`, `fsh`, `flq`, `fsq`.
pub fn memory_op(name: &str) -> Option<MemOp> {
    let rest = name.strip_prefix('f')?;
    let (store, width) = match rest.as_bytes() {
        [b'l', width] => (false, *width),
        [b's', width] => (true, *width),
        _ => return None,
    };
    let (fmt, funct3, need) = match width {
        b'w' => (Fmt::S, 2, Need::F),
        b'd' => (Fmt::D, 3, Need::Df),
        b'h' => (Fmt::H, 1, Need::HalfMove),
        b'q' => (Fmt::Q, 4, Need::Q),
        _ => return None,
    };
    Some(MemOp {
        store,
        funct3,
        fmt,
        need,
    })
}

/// The `fcsr`/`frm`/`fflags` pseudo-instructions.
#[derive(Debug, Clone, Copy)]
pub struct CsrPseudo {
    /// The CSR number: `fflags` 1, `frm` 2, `fcsr` 3.
    pub csr: i32,
    pub kind: CsrKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsrKind {
    /// `frcsr rd`: read.
    Read,
    /// `fscsr [rd,] rs`: swap with a register.
    Swap,
    /// `fsrmi [rd,] imm`: swap with an immediate.
    SwapImm,
}

pub fn csr_pseudo(name: &str) -> Option<CsrPseudo> {
    let (csr, kind) = match name {
        "frflags" => (1, CsrKind::Read),
        "frrm" => (2, CsrKind::Read),
        "frcsr" | "frsr" => (3, CsrKind::Read),
        "fsflags" => (1, CsrKind::Swap),
        "fsrm" => (2, CsrKind::Swap),
        "fscsr" | "fssr" => (3, CsrKind::Swap),
        "fsflagsi" => (1, CsrKind::SwapImm),
        "fsrmi" => (2, CsrKind::SwapImm),
        _ => return None,
    };
    Some(CsrPseudo { csr, kind })
}

/// Whether `name` is any mnemonic this module encodes.
pub fn is_fp_mnemonic(name: &str) -> bool {
    lookup(name).is_some() || memory_op(name).is_some() || csr_pseudo(name).is_some()
}

/// Rounding-mode mnemonics (`rne`, `rtz`, ...) to their encoding.
pub fn rounding_mode(name: &str) -> Option<u32> {
    match name {
        "rne" => Some(0),
        "rtz" => Some(1),
        "rdn" => Some(2),
        "rup" => Some(3),
        "rmm" => Some(4),
        "dyn" => Some(7),
        _ => None,
    }
}

/// Map a floating-point register name to `f0`..`f31`.
///
/// As in LLVM these are matched case-sensitively, unlike the integer
/// register names.
pub fn parse_fp_register(name: &str) -> Option<u8> {
    let rest = name.strip_prefix('f')?;
    let numbered = |digits: &str, limit: u8| {
        if digits.is_empty() || digits.len() > 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        digits.parse::<u8>().ok().filter(|n| *n < limit)
    };
    if rest.starts_with(|c: char| c.is_ascii_digit()) {
        // No leading zeros: `f08` is not a register.
        return if rest.len() > 1 && rest.starts_with('0') {
            None
        } else {
            numbered(rest, 32)
        };
    }
    let (kind, digits) = rest.split_at(rest.find(|c: char| c.is_ascii_digit())?);
    // `ft0` is written without a leading zero.
    if digits.len() > 1 && digits.starts_with('0') {
        return None;
    }
    match kind {
        "t" => match numbered(digits, 12)? {
            n @ 0..=7 => Some(n),
            n => Some(n + 20),
        },
        "s" => match numbered(digits, 12)? {
            n @ 0..=1 => Some(n + 8),
            n => Some(n + 16),
        },
        "a" => numbered(digits, 8).map(|n| n + 10),
        _ => None,
    }
}

/// The values `fli` can load, indexed by its immediate; index 1 is the
/// minimum normal number, written `min`, and has no numeric value here.
const FLI_VALUES: [f64; 32] = [
    -1.0,
    f64::NAN,
    1.0 / 65536.0,
    1.0 / 32768.0,
    1.0 / 256.0,
    1.0 / 128.0,
    1.0 / 16.0,
    1.0 / 8.0,
    0.25,
    0.3125,
    0.375,
    0.4375,
    0.5,
    0.625,
    0.75,
    0.875,
    1.0,
    1.25,
    1.5,
    1.75,
    2.0,
    2.5,
    3.0,
    4.0,
    8.0,
    16.0,
    128.0,
    256.0,
    32768.0,
    65536.0,
    f64::INFINITY,
    f64::NAN,
];

/// The `fli` immediate for a literal such as `0.5`.
pub fn fli_index_of_value(bits: u64) -> Option<u32> {
    let value = f64::from_bits(bits);
    FLI_VALUES
        .iter()
        .position(|candidate| *candidate == value)
        .map(|index| index as u32)
}

/// The `fli` immediate for the names `min`, `inf` and `nan`.
pub fn fli_index_of_name(name: &str) -> Option<u32> {
    match name.to_ascii_lowercase().as_str() {
        "min" => Some(1),
        "inf" => Some(30),
        "nan" => Some(31),
        _ => None,
    }
}

/// Parse a floating-point literal (decimal, or hexadecimal with a binary
/// exponent) into the bits of its `f64` value.
pub fn parse_real_literal(text: &str) -> Option<u64> {
    let lower = text.to_ascii_lowercase();
    let value = if let Some(hex) = lower.strip_prefix("0x") {
        parse_hex_real(hex)?
    } else {
        if lower.bytes().any(|b| b == b'_') {
            return None;
        }
        // A bare exponent marker (`1e`, `1e+`) means exponent zero.
        let trimmed = match lower.split_once('e') {
            Some((mantissa, exponent)) if !exponent.bytes().any(|b| b.is_ascii_digit()) => mantissa,
            _ => lower.as_str(),
        };
        trimmed.parse::<f64>().ok()?
    };
    // `1e99999` overflows: only the name `inf` is infinity.
    value.is_finite().then(|| value.to_bits())
}

fn parse_hex_real(text: &str) -> Option<f64> {
    let (mantissa, exponent) = match text.split_once('p') {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
        None => (text, 0),
    };
    let (int_part, frac_part) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if int_part.is_empty() && frac_part.is_empty() {
        return None;
    }
    let mut value = 0f64;
    for digit in int_part.chars() {
        value = value * 16.0 + f64::from(digit.to_digit(16)?);
    }
    let mut scale = 1.0 / 16.0;
    for digit in frac_part.chars() {
        value += f64::from(digit.to_digit(16)?) * scale;
        scale /= 16.0;
    }
    Some(value * 2f64.powi(exponent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fp_register_names() {
        assert_eq!(parse_fp_register("f0"), Some(0));
        assert_eq!(parse_fp_register("f31"), Some(31));
        assert_eq!(parse_fp_register("f32"), None);
        assert_eq!(parse_fp_register("ft0"), Some(0));
        assert_eq!(parse_fp_register("ft7"), Some(7));
        assert_eq!(parse_fp_register("fs0"), Some(8));
        assert_eq!(parse_fp_register("fs1"), Some(9));
        assert_eq!(parse_fp_register("fa0"), Some(10));
        assert_eq!(parse_fp_register("fa7"), Some(17));
        assert_eq!(parse_fp_register("fs2"), Some(18));
        assert_eq!(parse_fp_register("fs11"), Some(27));
        assert_eq!(parse_fp_register("ft8"), Some(28));
        assert_eq!(parse_fp_register("ft11"), Some(31));
        assert_eq!(parse_fp_register("FT11"), None);
        assert_eq!(parse_fp_register("ft12"), None);
        assert_eq!(parse_fp_register("fa8"), None);
        assert_eq!(parse_fp_register("fs12"), None);
        assert_eq!(parse_fp_register("fp"), None);
        assert_eq!(parse_fp_register("f"), None);
        assert_eq!(parse_fp_register("ft"), None);
        assert_eq!(parse_fp_register("f08"), None);
    }

    #[test]
    fn real_literals() {
        let value = |text| parse_real_literal(text).map(f64::from_bits);
        assert_eq!(value("1.5"), Some(1.5));
        assert_eq!(value(".5"), Some(0.5));
        assert_eq!(value("1e3"), Some(1000.0));
        assert_eq!(value("0x1p-4"), Some(0.0625));
        assert_eq!(value("0x1.8p1"), Some(3.0));
        assert_eq!(value("0x.8"), Some(0.5));
        assert_eq!(value("1."), Some(1.0));
        assert_eq!(value("1e+"), Some(1.0));
        assert_eq!(value("0.5e"), Some(0.5));
        assert_eq!(value("1e99999"), None);
        assert_eq!(value("0x1p99999"), None);
    }

    #[test]
    fn fli_table() {
        assert_eq!(fli_index_of_value(1.0f64.to_bits()), Some(16));
        assert_eq!(fli_index_of_value((-1.0f64).to_bits()), Some(0));
        assert_eq!(fli_index_of_value(0.0f64.to_bits()), None);
        assert_eq!(fli_index_of_value(f64::NAN.to_bits()), None);
        assert_eq!(fli_index_of_name("MIN"), Some(1));
    }

    #[test]
    fn lookups() {
        assert!(lookup("fadd.s").is_some());
        assert!(lookup("fcvt.d.w").is_some());
        assert!(lookup("fcvt.q.h").is_none());
        assert!(lookup("fadd").is_none());
        assert!(lookup("add").is_none());
        assert!(memory_op("flw").is_some());
        assert!(memory_op("fsq").is_some());
        assert!(memory_op("fsx").is_none());
        assert!(memory_op("fsub.s").is_none());
    }
}

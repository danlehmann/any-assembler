//! Vector instruction tables for the RISC-V backend.
//!
//! This module is pure data and parsing helpers (register names, `vtype`
//! operands, instruction shapes); the encoder that turns a parsed instruction
//! into words lives in `vector_encode.rs`, as part of `encode`.
//!
//! Instructions are described by a [`Spec`]: the fixed bits of the word, the
//! operands as written, how the mask operand behaves, the register-overlap
//! constraints LLVM enforces and the extensions the instruction needs.  The
//! tables follow LLVM's `RISCVInstrInfoV.td`, `RISCVInstrInfoZvk.td` and
//! `RISCVInstrInfoZvfbf.td`, and cover:
//!
//! * the integer, fixed-point, floating-point, reduction, mask and
//!   permutation instructions of `V` (and the `Zve*` subsets);
//! * vector loads and stores (unit-stride, strided, indexed, segment,
//!   fault-only-first, whole-register and mask loads);
//! * the `vsetvli`/`vsetivli`/`vsetvl` configuration instructions;
//! * `Zvbb`, `Zvbc`, `Zvkb`, `Zvkg`, `Zvkned`, `Zvknha`/`Zvknhb`, `Zvksed`,
//!   `Zvksh`, `Zvfbfmin` and `Zvfbfwma`;
//! * LLVM's aliases (`vnot.v`, `vmmv.m`, `vmsgt.vv`, ...).

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::target::Extensions;

/// One operand of a vector instruction, in the order it is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Destination (or store data) vector register.
    Vd,
    Vs2,
    Vs1,
    /// Both `vs2` and `vs1` from one written register (`vmmv.m`, `vfneg.v`).
    VsBoth,
    /// All of `vd`, `vs2` and `vs1` from one written register (`vmclr.m`).
    VdAll,
    /// Destination integer register.
    Rd,
    Rs1,
    /// Stride register of a strided access (in the `vs2` field).
    Rs2,
    /// Destination floating-point register.
    Fd,
    Fs1,
    /// Signed 5-bit immediate in the `vs1` field.
    Simm5,
    /// Unsigned 5-bit immediate in the `vs1` field.
    Uimm5,
    /// Unsigned 6-bit immediate (`vror.vi`): low bits in `vs1`, bit 5 in bit 26.
    Uimm6,
    /// `(rs1)`, a memory operand with a zero offset.
    Mem,
}

/// How the mask operand of an instruction behaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mask {
    /// An optional trailing `v0.t`.
    Optional,
    /// No mask operand; `vm` is 1.
    None,
    /// A mandatory trailing `v0` (carry-in/merge); `vm` is 0.
    CarryIn,
}

/// The destination must differ from the `vs2` operand.
pub const VS2: u8 = 1;
/// The destination must differ from the `vs1` operand.
pub const VS1: u8 = 2;
/// The destination must not be `v0` when the instruction is masked.
pub const VM: u8 = 4;
/// The destination must never be `v0` (`vadc`, `vmerge`, ...).
pub const NOT_V0: u8 = 8;
/// An indexed segment load: the index register must not lie within the
/// destination register tuple (`vd..vd+nf`).
pub const SEG: u8 = 16;

/// The extensions an instruction needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Need {
    /// `V` or any `Zve*`.
    Base,
    /// Floating point vectors: `Zve32f` (or `Zve64f`, `Zve64d`, `V`).
    Float,
    /// 64-bit elements: `Zve64x` (or `Zve64f`, `Zve64d`, `V`).
    Elem64,
    Zvbb,
    Zvbc,
    Zvkb,
    Zvkg,
    Zvkned,
    /// `Zvknha` or `Zvknhb`.
    Zvknh,
    Zvksed,
    Zvksh,
    Zvfbfmin,
    Zvfbfwma,
}

impl Need {
    pub fn satisfied(self, ext: Extensions) -> bool {
        match self {
            Self::Base => ext.contains(Extensions::ZVE32X),
            Self::Float => ext.contains(Extensions::ZVE32F),
            Self::Elem64 => ext.contains(Extensions::ZVE64X),
            Self::Zvbb => ext.contains(Extensions::ZVBB),
            Self::Zvbc => ext.contains(Extensions::ZVBC),
            Self::Zvkb => ext.contains(Extensions::ZVKB),
            Self::Zvkg => ext.contains(Extensions::ZVKG),
            Self::Zvkned => ext.contains(Extensions::ZVKNED),
            Self::Zvknh => ext.intersects(Extensions::ZVKNHA | Extensions::ZVKNHB),
            Self::Zvksed => ext.contains(Extensions::ZVKSED),
            Self::Zvksh => ext.contains(Extensions::ZVKSH),
            Self::Zvfbfmin => ext.contains(Extensions::ZVFBFMIN),
            Self::Zvfbfwma => ext.contains(Extensions::ZVFBFWMA),
        }
    }

    /// The requirement as shown in error messages.
    pub fn describe(self) -> &'static str {
        match self {
            Self::Base => "V or Zve32x",
            Self::Float => "Zve32f",
            Self::Elem64 => "Zve64x",
            Self::Zvbb => "Zvbb",
            Self::Zvbc => "Zvbc",
            Self::Zvkb => "Zvkb",
            Self::Zvkg => "Zvkg",
            Self::Zvkned => "Zvkned",
            Self::Zvknh => "Zvknha or Zvknhb",
            Self::Zvksed => "Zvksed",
            Self::Zvksh => "Zvksh",
            Self::Zvfbfmin => "Zvfbfmin",
            Self::Zvfbfwma => "Zvfbfwma",
        }
    }
}

/// The shape of one vector instruction.
#[derive(Debug, Clone)]
pub struct Spec {
    /// Fixed bits: opcode, `funct3`, `funct6`, constant register fields and
    /// `vm` when the instruction has no mask operand.
    pub word: u32,
    pub ops: Vec<Op>,
    pub mask: Mask,
    /// Register-overlap constraints ([`VS2`], [`VS1`], [`VM`], [`NOT_V0`]).
    pub flags: u8,
    pub need: Need,
    /// Vector register operands must be a multiple of this (whole-register
    /// loads, stores and moves of 2, 4 or 8 registers).
    pub align: u8,
}

const OP_V: u32 = 0x57;
const LOAD_FP: u32 = 0x07;
const STORE_FP: u32 = 0x27;
const VM_BIT: u32 = 1 << 25;

/// The instruction class (`funct3` family) of an arithmetic group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    /// OPIVV/OPIVX/OPIVI.
    Int,
    /// OPMVV/OPMVX.
    Mul,
    /// OPFVV/OPFVF.
    Float,
}

/// Instructions whose `vs1`/`rs1`/`fs1` operand is written before `vs2`.
const FMA_STEMS: &[&str] = &[
    "vmadd",
    "vnmsub",
    "vmacc",
    "vnmsac",
    "vwmaccu",
    "vwmacc",
    "vwmaccus",
    "vwmaccsu",
    "vfmadd",
    "vfnmadd",
    "vfmsub",
    "vfnmsub",
    "vfmacc",
    "vfnmacc",
    "vfmsac",
    "vfnmsac",
    "vfwmacc",
    "vfwnmacc",
    "vfwmsac",
    "vfwnmsac",
    "vfwmaccbf16",
];

/// Widening instructions: `vd` is twice as wide as `vs2`/`vs1`.
const WIDENING_STEMS: &[&str] = &[
    "vwaddu",
    "vwadd",
    "vwsubu",
    "vwsub",
    "vwmulu",
    "vwmulsu",
    "vwmul",
    "vwmaccu",
    "vwmacc",
    "vwmaccus",
    "vwmaccsu",
    "vwsll",
    "vfwadd",
    "vfwsub",
    "vfwmul",
    "vfwmacc",
    "vfwnmacc",
    "vfwmsac",
    "vfwnmsac",
    "vfwmaccbf16",
];

/// Instructions with a 5-bit unsigned immediate.
const UIMM_STEMS: &[&str] = &[
    "vsll",
    "vsrl",
    "vsra",
    "vssrl",
    "vssra",
    "vnsrl",
    "vnsra",
    "vnclipu",
    "vnclip",
    "vslideup",
    "vslidedown",
    "vrgather",
    "vwsll",
];

struct Table {
    map: HashMap<String, Spec>,
}

impl Table {
    fn insert(&mut self, name: impl Into<String>, spec: Spec) {
        self.map.insert(name.into(), spec);
    }

    /// One arithmetic group: `forms` is a space-separated list of suffixes.
    fn group(&mut self, stem: &str, class: Class, funct6: u32, forms: &str, mask: Mask) {
        let need = if class == Class::Float {
            Need::Float
        } else {
            Need::Base
        };
        self.group_need(stem, class, funct6, forms, mask, need);
    }

    fn group_need(
        &mut self,
        stem: &str,
        class: Class,
        funct6: u32,
        forms: &str,
        mask: Mask,
        need: Need,
    ) {
        let fma = FMA_STEMS.contains(&stem);
        let widening = WIDENING_STEMS.contains(&stem);
        let exempt = stem.starts_with("vms")
            || (stem.starts_with("vmf") && stem != "vmfmerge")
            || stem.contains("red");
        for form in forms.split_whitespace() {
            let (funct3, ops) = form_shape(class, form, fma, stem);
            let mut flags = 0;
            if mask == Mask::Optional && !exempt {
                flags |= VM;
            }
            if mask == Mask::CarryIn && matches!(stem, "vadc" | "vsbc" | "vmerge" | "vfmerge") {
                flags |= NOT_V0;
            }
            flags |= overlap_flags(stem, form, widening);
            let mut word = OP_V | (funct3 << 12) | (funct6 << 26);
            if mask == Mask::None {
                word |= VM_BIT;
            }
            self.insert(
                format!("{stem}.{form}"),
                Spec {
                    word,
                    ops,
                    mask,
                    flags,
                    need,
                    align: 1,
                },
            );
        }
    }

    /// A single instruction with explicit fields.
    #[allow(clippy::too_many_arguments)]
    fn single(
        &mut self,
        name: &str,
        funct3: u32,
        funct6: u32,
        fixed: u32,
        ops: &[Op],
        mask: Mask,
        flags: u8,
        need: Need,
    ) {
        let mut word = OP_V | (funct3 << 12) | (funct6 << 26) | fixed;
        if mask == Mask::None {
            word |= VM_BIT;
        }
        self.insert(
            name,
            Spec {
                word,
                ops: ops.to_vec(),
                mask,
                flags,
                need,
                align: 1,
            },
        );
    }
}

/// `funct3` and the operand list of one form of a group.
fn form_shape(class: Class, form: &str, fma: bool, stem: &str) -> (u32, Vec<Op>) {
    let imm = if UIMM_STEMS.contains(&stem) {
        Op::Uimm5
    } else if stem == "vror" {
        Op::Uimm6
    } else {
        Op::Simm5
    };
    let (funct3, scalar) = match (class, form) {
        (Class::Int, "vv" | "wv" | "vvm" | "vs") => (0, Op::Vs1),
        (Class::Int, "vx" | "wx" | "vxm") => (4, Op::Rs1),
        (Class::Int, "vi" | "wi" | "vim") => (3, imm),
        (Class::Mul, "vv" | "wv" | "vs" | "mm" | "vm") => (2, Op::Vs1),
        (Class::Mul, "vx" | "wx") => (6, Op::Rs1),
        (Class::Float, "vv" | "wv" | "vs") => (1, Op::Vs1),
        (Class::Float, "vf" | "wf" | "vfm") => (5, Op::Fs1),
        _ => unreachable!("bad form {form} for {stem}"),
    };
    let ops = if fma {
        vec![Op::Vd, scalar, Op::Vs2]
    } else {
        vec![Op::Vd, Op::Vs2, scalar]
    };
    (funct3, ops)
}

/// The `vs2`/`vs1` overlap constraints of an arithmetic instruction.
fn overlap_flags(stem: &str, form: &str, widening: bool) -> u8 {
    if widening {
        return match form {
            "vv" => VS2 | VS1,
            "wv" => VS1,
            "wx" | "wf" => 0,
            _ => VS2,
        };
    }
    match (stem, form) {
        ("vrgather", "vv") | ("vrgatherei16", _) | ("vcompress", _) => VS2 | VS1,
        ("vrgather" | "vslideup" | "vslide1up" | "vfslide1up", _) => VS2,
        _ => 0,
    }
}

fn build() -> Table {
    let mut t = Table {
        map: HashMap::new(),
    };
    use Class::{Float, Int, Mul};
    use Mask::{CarryIn, None as Unmasked, Optional};

    for &(stem, f6, forms) in &[
        ("vadd", 0x00, "vv vx vi"),
        ("vsub", 0x02, "vv vx"),
        ("vrsub", 0x03, "vx vi"),
        ("vminu", 0x04, "vv vx"),
        ("vmin", 0x05, "vv vx"),
        ("vmaxu", 0x06, "vv vx"),
        ("vmax", 0x07, "vv vx"),
        ("vand", 0x09, "vv vx vi"),
        ("vor", 0x0a, "vv vx vi"),
        ("vxor", 0x0b, "vv vx vi"),
        ("vrgather", 0x0c, "vv vx vi"),
        ("vrgatherei16", 0x0e, "vv"),
        ("vslideup", 0x0e, "vx vi"),
        ("vslidedown", 0x0f, "vx vi"),
        ("vmseq", 0x18, "vv vx vi"),
        ("vmsne", 0x19, "vv vx vi"),
        ("vmsltu", 0x1a, "vv vx"),
        ("vmslt", 0x1b, "vv vx"),
        ("vmsleu", 0x1c, "vv vx vi"),
        ("vmsle", 0x1d, "vv vx vi"),
        ("vmsgtu", 0x1e, "vx vi"),
        ("vmsgt", 0x1f, "vx vi"),
        ("vsaddu", 0x20, "vv vx vi"),
        ("vsadd", 0x21, "vv vx vi"),
        ("vssubu", 0x22, "vv vx"),
        ("vssub", 0x23, "vv vx"),
        ("vsll", 0x25, "vv vx vi"),
        ("vsmul", 0x27, "vv vx"),
        ("vsrl", 0x28, "vv vx vi"),
        ("vsra", 0x29, "vv vx vi"),
        ("vssrl", 0x2a, "vv vx vi"),
        ("vssra", 0x2b, "vv vx vi"),
        ("vnsrl", 0x2c, "wv wx wi"),
        ("vnsra", 0x2d, "wv wx wi"),
        ("vnclipu", 0x2e, "wv wx wi"),
        ("vnclip", 0x2f, "wv wx wi"),
        ("vwredsumu", 0x30, "vs"),
        ("vwredsum", 0x31, "vs"),
    ] {
        t.group(stem, Int, f6, forms, Optional);
    }
    t.group("vadc", Int, 0x10, "vvm vxm vim", CarryIn);
    t.group("vmadc", Int, 0x11, "vvm vxm vim", CarryIn);
    t.group("vmadc", Int, 0x11, "vv vx vi", Unmasked);
    t.group("vsbc", Int, 0x12, "vvm vxm", CarryIn);
    t.group("vmsbc", Int, 0x13, "vvm vxm", CarryIn);
    t.group("vmsbc", Int, 0x13, "vv vx", Unmasked);
    t.group("vmerge", Int, 0x17, "vvm vxm vim", CarryIn);

    for &(stem, f6, forms) in &[
        ("vredsum", 0x00, "vs"),
        ("vredand", 0x01, "vs"),
        ("vredor", 0x02, "vs"),
        ("vredxor", 0x03, "vs"),
        ("vredminu", 0x04, "vs"),
        ("vredmin", 0x05, "vs"),
        ("vredmaxu", 0x06, "vs"),
        ("vredmax", 0x07, "vs"),
        ("vaaddu", 0x08, "vv vx"),
        ("vaadd", 0x09, "vv vx"),
        ("vasubu", 0x0a, "vv vx"),
        ("vasub", 0x0b, "vv vx"),
        ("vslide1up", 0x0e, "vx"),
        ("vslide1down", 0x0f, "vx"),
        ("vdivu", 0x20, "vv vx"),
        ("vdiv", 0x21, "vv vx"),
        ("vremu", 0x22, "vv vx"),
        ("vrem", 0x23, "vv vx"),
        ("vmulhu", 0x24, "vv vx"),
        ("vmul", 0x25, "vv vx"),
        ("vmulhsu", 0x26, "vv vx"),
        ("vmulh", 0x27, "vv vx"),
        ("vmadd", 0x29, "vv vx"),
        ("vnmsub", 0x2b, "vv vx"),
        ("vmacc", 0x2d, "vv vx"),
        ("vnmsac", 0x2f, "vv vx"),
        ("vwaddu", 0x30, "vv vx wv wx"),
        ("vwadd", 0x31, "vv vx wv wx"),
        ("vwsubu", 0x32, "vv vx wv wx"),
        ("vwsub", 0x33, "vv vx wv wx"),
        ("vwmulu", 0x38, "vv vx"),
        ("vwmulsu", 0x3a, "vv vx"),
        ("vwmul", 0x3b, "vv vx"),
        ("vwmaccu", 0x3c, "vv vx"),
        ("vwmacc", 0x3d, "vv vx"),
        ("vwmaccus", 0x3e, "vx"),
        ("vwmaccsu", 0x3f, "vv vx"),
    ] {
        t.group(stem, Mul, f6, forms, Optional);
    }
    // The `.w` forms of the widening add/subtract use funct6 0x34..0x37.
    for (stem, f6) in [
        ("vwaddu", 0x34),
        ("vwadd", 0x35),
        ("vwsubu", 0x36),
        ("vwsub", 0x37),
    ] {
        t.group(stem, Mul, f6, "wv wx", Optional);
    }
    for (stem, f6) in [
        ("vmandn", 0x18),
        ("vmand", 0x19),
        ("vmor", 0x1a),
        ("vmxor", 0x1b),
        ("vmorn", 0x1c),
        ("vmnand", 0x1d),
        ("vmnor", 0x1e),
        ("vmxnor", 0x1f),
    ] {
        t.group(stem, Mul, f6, "mm", Unmasked);
    }
    t.group("vcompress", Mul, 0x17, "vm", Unmasked);

    for &(stem, f6, forms) in &[
        ("vfadd", 0x00, "vv vf"),
        ("vfredusum", 0x01, "vs"),
        ("vfsub", 0x02, "vv vf"),
        ("vfredosum", 0x03, "vs"),
        ("vfmin", 0x04, "vv vf"),
        ("vfredmin", 0x05, "vs"),
        ("vfmax", 0x06, "vv vf"),
        ("vfredmax", 0x07, "vs"),
        ("vfsgnj", 0x08, "vv vf"),
        ("vfsgnjn", 0x09, "vv vf"),
        ("vfsgnjx", 0x0a, "vv vf"),
        ("vfslide1up", 0x0e, "vf"),
        ("vfslide1down", 0x0f, "vf"),
        ("vmfeq", 0x18, "vv vf"),
        ("vmfle", 0x19, "vv vf"),
        ("vmflt", 0x1b, "vv vf"),
        ("vmfne", 0x1c, "vv vf"),
        ("vmfgt", 0x1d, "vf"),
        ("vmfge", 0x1f, "vf"),
        ("vfdiv", 0x20, "vv vf"),
        ("vfrdiv", 0x21, "vf"),
        ("vfmul", 0x24, "vv vf"),
        ("vfrsub", 0x27, "vf"),
        ("vfmadd", 0x28, "vv vf"),
        ("vfnmadd", 0x29, "vv vf"),
        ("vfmsub", 0x2a, "vv vf"),
        ("vfnmsub", 0x2b, "vv vf"),
        ("vfmacc", 0x2c, "vv vf"),
        ("vfnmacc", 0x2d, "vv vf"),
        ("vfmsac", 0x2e, "vv vf"),
        ("vfnmsac", 0x2f, "vv vf"),
        ("vfwadd", 0x30, "vv vf"),
        ("vfwredusum", 0x31, "vs"),
        ("vfwsub", 0x32, "vv vf"),
        ("vfwredosum", 0x33, "vs"),
        ("vfwadd", 0x34, "wv wf"),
        ("vfwsub", 0x36, "wv wf"),
        ("vfwmul", 0x38, "vv vf"),
        ("vfwmacc", 0x3c, "vv vf"),
        ("vfwnmacc", 0x3d, "vv vf"),
        ("vfwmsac", 0x3e, "vv vf"),
        ("vfwnmsac", 0x3f, "vv vf"),
    ] {
        t.group(stem, Float, f6, forms, Optional);
    }
    t.group("vfmerge", Float, 0x17, "vfm", CarryIn);
    t.group_need(
        "vfwmaccbf16",
        Float,
        0x3b,
        "vv vf",
        Optional,
        Need::Zvfbfwma,
    );

    unary_groups(&mut t);
    scalar_moves(&mut t);
    extension_groups(&mut t);
    t
}

/// The unary instructions that select their operation with the `vs1` field.
fn unary_groups(t: &mut Table) {
    use Mask::{None as Unmasked, Optional};
    use Op::{Vd, Vs2};
    // (name, funct3, funct6, vs1 code, flags, need)
    let unary: &[(&str, u32, u32, u32, u8, Need)] = &[
        ("vfcvt.xu.f.v", 1, 0x12, 0x00, VM, Need::Float),
        ("vfcvt.x.f.v", 1, 0x12, 0x01, VM, Need::Float),
        ("vfcvt.f.xu.v", 1, 0x12, 0x02, VM, Need::Float),
        ("vfcvt.f.x.v", 1, 0x12, 0x03, VM, Need::Float),
        ("vfcvt.rtz.xu.f.v", 1, 0x12, 0x06, VM, Need::Float),
        ("vfcvt.rtz.x.f.v", 1, 0x12, 0x07, VM, Need::Float),
        ("vfwcvt.xu.f.v", 1, 0x12, 0x08, VM | VS2, Need::Float),
        ("vfwcvt.x.f.v", 1, 0x12, 0x09, VM | VS2, Need::Float),
        ("vfwcvt.f.xu.v", 1, 0x12, 0x0a, VM | VS2, Need::Float),
        ("vfwcvt.f.x.v", 1, 0x12, 0x0b, VM | VS2, Need::Float),
        ("vfwcvt.f.f.v", 1, 0x12, 0x0c, VM | VS2, Need::Float),
        ("vfwcvt.rtz.xu.f.v", 1, 0x12, 0x0e, VM | VS2, Need::Float),
        ("vfwcvt.rtz.x.f.v", 1, 0x12, 0x0f, VM | VS2, Need::Float),
        ("vfncvt.xu.f.w", 1, 0x12, 0x10, VM, Need::Float),
        ("vfncvt.x.f.w", 1, 0x12, 0x11, VM, Need::Float),
        ("vfncvt.f.xu.w", 1, 0x12, 0x12, VM, Need::Float),
        ("vfncvt.f.x.w", 1, 0x12, 0x13, VM, Need::Float),
        ("vfncvt.f.f.w", 1, 0x12, 0x14, VM, Need::Float),
        ("vfncvt.rod.f.f.w", 1, 0x12, 0x15, VM, Need::Float),
        ("vfncvt.rtz.xu.f.w", 1, 0x12, 0x16, VM, Need::Float),
        ("vfncvt.rtz.x.f.w", 1, 0x12, 0x17, VM, Need::Float),
        ("vfwcvtbf16.f.f.v", 1, 0x12, 0x0d, VM | VS2, Need::Zvfbfmin),
        ("vfncvtbf16.f.f.w", 1, 0x12, 0x1d, VM, Need::Zvfbfmin),
        ("vfsqrt.v", 1, 0x13, 0x00, VM, Need::Float),
        ("vfrsqrt7.v", 1, 0x13, 0x04, VM, Need::Float),
        ("vfrec7.v", 1, 0x13, 0x05, VM, Need::Float),
        ("vfclass.v", 1, 0x13, 0x10, VM, Need::Float),
        ("vzext.vf8", 2, 0x12, 0x02, VM, Need::Base),
        ("vsext.vf8", 2, 0x12, 0x03, VM, Need::Base),
        ("vzext.vf4", 2, 0x12, 0x04, VM, Need::Base),
        ("vsext.vf4", 2, 0x12, 0x05, VM, Need::Base),
        ("vzext.vf2", 2, 0x12, 0x06, VM, Need::Base),
        ("vsext.vf2", 2, 0x12, 0x07, VM, Need::Base),
        ("vmsbf.m", 2, 0x14, 0x01, VM | VS2, Need::Base),
        ("vmsof.m", 2, 0x14, 0x02, VM | VS2, Need::Base),
        ("vmsif.m", 2, 0x14, 0x03, VM | VS2, Need::Base),
        ("viota.m", 2, 0x14, 0x10, VM | VS2, Need::Base),
        // Zvbb and Zvkb.
        ("vbrev8.v", 2, 0x12, 0x08, VM, Need::Zvkb),
        ("vrev8.v", 2, 0x12, 0x09, VM, Need::Zvkb),
        ("vbrev.v", 2, 0x12, 0x0a, VM, Need::Zvbb),
        ("vclz.v", 2, 0x12, 0x0c, VM, Need::Zvbb),
        ("vctz.v", 2, 0x12, 0x0d, VM, Need::Zvbb),
        ("vcpop.v", 2, 0x12, 0x0e, VM, Need::Zvbb),
    ];
    for &(name, funct3, funct6, code, flags, need) in unary {
        t.single(
            name,
            funct3,
            funct6,
            code << 15,
            &[Vd, Vs2],
            Optional,
            flags,
            need,
        );
    }
    t.single(
        "vid.v",
        2,
        0x14,
        0x11 << 15,
        &[Vd],
        Optional,
        VM,
        Need::Base,
    );

    // Zvk* crypto instructions are all unmasked (`vm` is 1).
    // (name, funct3, funct6, fixed bits, operands, flags, need)
    type Row = (&'static str, u32, u32, u32, &'static [Op], u8, Need);
    let crypto: &[Row] = &[
        ("vghsh.vv", 2, 0x2c, 0, &[Vd, Vs2, Op::Vs1], 0, Need::Zvkg),
        ("vgmul.vv", 2, 0x28, 0x11 << 15, &[Vd, Vs2], 0, Need::Zvkg),
        ("vaesdm.vv", 2, 0x28, 0, &[Vd, Vs2], 0, Need::Zvkned),
        ("vaesdf.vv", 2, 0x28, 1 << 15, &[Vd, Vs2], 0, Need::Zvkned),
        ("vaesem.vv", 2, 0x28, 2 << 15, &[Vd, Vs2], 0, Need::Zvkned),
        ("vaesef.vv", 2, 0x28, 3 << 15, &[Vd, Vs2], 0, Need::Zvkned),
        ("vaesdm.vs", 2, 0x29, 0, &[Vd, Vs2], VS2, Need::Zvkned),
        ("vaesdf.vs", 2, 0x29, 1 << 15, &[Vd, Vs2], VS2, Need::Zvkned),
        ("vaesem.vs", 2, 0x29, 2 << 15, &[Vd, Vs2], VS2, Need::Zvkned),
        ("vaesef.vs", 2, 0x29, 3 << 15, &[Vd, Vs2], VS2, Need::Zvkned),
        ("vaesz.vs", 2, 0x29, 7 << 15, &[Vd, Vs2], VS2, Need::Zvkned),
        (
            "vaeskf1.vi",
            2,
            0x22,
            0,
            &[Vd, Vs2, Op::Uimm5],
            0,
            Need::Zvkned,
        ),
        (
            "vaeskf2.vi",
            2,
            0x2a,
            0,
            &[Vd, Vs2, Op::Uimm5],
            0,
            Need::Zvkned,
        ),
        (
            "vsha2ms.vv",
            2,
            0x2d,
            0,
            &[Vd, Vs2, Op::Vs1],
            VS2 | VS1,
            Need::Zvknh,
        ),
        (
            "vsha2ch.vv",
            2,
            0x2e,
            0,
            &[Vd, Vs2, Op::Vs1],
            VS2 | VS1,
            Need::Zvknh,
        ),
        (
            "vsha2cl.vv",
            2,
            0x2f,
            0,
            &[Vd, Vs2, Op::Vs1],
            VS2 | VS1,
            Need::Zvknh,
        ),
        (
            "vsm4k.vi",
            2,
            0x21,
            0,
            &[Vd, Vs2, Op::Uimm5],
            0,
            Need::Zvksed,
        ),
        ("vsm4r.vv", 2, 0x28, 0x10 << 15, &[Vd, Vs2], 0, Need::Zvksed),
        (
            "vsm4r.vs",
            2,
            0x29,
            0x10 << 15,
            &[Vd, Vs2],
            VS2,
            Need::Zvksed,
        ),
        (
            "vsm3me.vv",
            2,
            0x20,
            0,
            &[Vd, Vs2, Op::Vs1],
            VS2,
            Need::Zvksh,
        ),
        (
            "vsm3c.vi",
            2,
            0x2b,
            0,
            &[Vd, Vs2, Op::Uimm5],
            VS2,
            Need::Zvksh,
        ),
    ];
    for &(name, funct3, funct6, fixed, ops, flags, need) in crypto {
        // The crypto instructions use the OP-VE major opcode (0x77).
        t.single(
            name,
            funct3,
            funct6,
            fixed | 0x20,
            ops,
            Unmasked,
            flags,
            need,
        );
    }
}

/// Moves between scalar and vector registers, and whole-register moves.
fn scalar_moves(t: &mut Table) {
    use Mask::{None as Unmasked, Optional};
    use Op::{Fd, Fs1, Rd, Rs1, Vd, Vs1, Vs2};
    let base = Need::Base;
    t.single("vmv.x.s", 2, 0x10, 0, &[Rd, Vs2], Unmasked, 0, base);
    t.single(
        "vcpop.m",
        2,
        0x10,
        0x10 << 15,
        &[Rd, Vs2],
        Optional,
        0,
        base,
    );
    t.single(
        "vfirst.m",
        2,
        0x10,
        0x11 << 15,
        &[Rd, Vs2],
        Optional,
        0,
        base,
    );
    t.single("vmv.s.x", 6, 0x10, 0, &[Vd, Rs1], Unmasked, 0, base);
    t.single("vfmv.f.s", 1, 0x10, 0, &[Fd, Vs2], Unmasked, 0, Need::Float);
    t.single("vfmv.s.f", 5, 0x10, 0, &[Vd, Fs1], Unmasked, 0, Need::Float);
    t.single("vmv.v.v", 0, 0x17, 0, &[Vd, Vs1], Unmasked, 0, base);
    t.single("vmv.v.x", 4, 0x17, 0, &[Vd, Rs1], Unmasked, 0, base);
    t.single("vmv.v.i", 3, 0x17, 0, &[Vd, Op::Simm5], Unmasked, 0, base);
    t.single("vfmv.v.f", 5, 0x17, 0, &[Vd, Fs1], Unmasked, 0, Need::Float);
    for (name, regs) in [
        ("vmv1r.v", 1),
        ("vmv2r.v", 2),
        ("vmv4r.v", 4),
        ("vmv8r.v", 8),
    ] {
        t.single(
            name,
            3,
            0x27,
            (regs - 1) << 15,
            &[Vd, Vs2],
            Unmasked,
            0,
            base,
        );
        if let Some(spec) = t.map.get_mut(name) {
            spec.align = regs as u8;
        }
    }
}

/// `Zvbb`/`Zvkb`/`Zvbc` binary instructions.
fn extension_groups(t: &mut Table) {
    use Class::{Int, Mul};
    use Mask::Optional;
    t.group_need("vandn", Int, 0x01, "vv vx", Optional, Need::Zvkb);
    t.group_need("vrol", Int, 0x15, "vv vx", Optional, Need::Zvkb);
    t.group_need("vror", Int, 0x14, "vv vx vi", Optional, Need::Zvkb);
    t.group_need("vwsll", Int, 0x35, "vv vx vi", Optional, Need::Zvbb);
    t.group_need("vclmul", Mul, 0x0c, "vv vx", Optional, Need::Zvbc);
    t.group_need("vclmulh", Mul, 0x0d, "vv vx", Optional, Need::Zvbc);
}

fn table() -> &'static HashMap<String, Spec> {
    static TABLE: OnceLock<HashMap<String, Spec>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = build();
        aliases(&mut table);
        table.map
    })
}

/// LLVM's pseudo-instructions that map onto one instruction.
fn aliases(t: &mut Table) {
    use Op::{Vd, VdAll, Vs1, Vs2, VsBoth};
    let from = |t: &Table, name: &str| t.map[name].clone();
    // Renamed instructions.
    for (alias, name) in [
        ("vfredsum.vs", "vfredusum.vs"),
        ("vfwredsum.vs", "vfwredusum.vs"),
        ("vmandnot.mm", "vmandn.mm"),
        ("vmornot.mm", "vmorn.mm"),
        ("vpopc.m", "vcpop.m"),
    ] {
        let spec = from(t, name);
        t.insert(alias, spec);
    }
    // A fixed `rs1`/immediate operand, with the written operands `vd, vs2`.
    for (alias, name, fixed) in [
        ("vnot.v", "vxor.vi", 31 << 15),
        ("vneg.v", "vrsub.vx", 0),
        ("vwcvt.x.x.v", "vwadd.vx", 0),
        ("vwcvtu.x.x.v", "vwaddu.vx", 0),
        ("vncvt.x.x.w", "vnsrl.wx", 0),
    ] {
        let mut spec = from(t, name);
        spec.ops = vec![Vd, Vs2];
        spec.word |= fixed;
        t.insert(alias, spec);
    }
    // One source repeated in `vs2` and `vs1`.
    for (alias, name) in [
        ("vmmv.m", "vmand.mm"),
        ("vmnot.m", "vmnand.mm"),
        ("vfneg.v", "vfsgnjn.vv"),
        ("vfabs.v", "vfsgnjx.vv"),
    ] {
        let mut spec = from(t, name);
        spec.ops = vec![Vd, VsBoth];
        t.insert(alias, spec);
    }
    for (alias, name) in [("vmclr.m", "vmxor.mm"), ("vmset.m", "vmxnor.mm")] {
        let mut spec = from(t, name);
        spec.ops = vec![VdAll];
        t.insert(alias, spec);
    }
    // Comparisons with swapped sources.
    for (alias, name) in [
        ("vmsgt.vv", "vmslt.vv"),
        ("vmsgtu.vv", "vmsltu.vv"),
        ("vmsge.vv", "vmsle.vv"),
        ("vmsgeu.vv", "vmsleu.vv"),
        ("vmfgt.vv", "vmflt.vv"),
        ("vmfge.vv", "vmfle.vv"),
    ] {
        let mut spec = from(t, name);
        spec.ops = vec![Vd, Vs1, Vs2];
        t.insert(alias, spec);
    }
}

/// Look up an arithmetic (non-memory, non-configuration) vector instruction.
pub fn lookup(name: &str) -> Option<Spec> {
    table().get(name).cloned()
}

/// Whether `name` is any vector mnemonic this module encodes.
pub fn is_vector_mnemonic(name: &str) -> bool {
    if !name.starts_with('v') {
        return false;
    }
    matches!(name, "vsetvli" | "vsetivli" | "vsetvl")
        || is_compare_alias(name)
        || is_vmsge_vx(name)
        || table().contains_key(name)
        || memory_spec(name).is_some()
}

/// `vmslt.vi`, `vmsltu.vi`, `vmsge.vi` and `vmsgeu.vi`, which LLVM rewrites
/// into the `vmsle`/`vmsgt` forms with the immediate decremented.
pub fn is_compare_alias(name: &str) -> bool {
    matches!(name, "vmslt.vi" | "vmsltu.vi" | "vmsge.vi" | "vmsgeu.vi")
}

/// The `vmsge.vx` and `vmsgeu.vx` macros, which expand to several words.
pub fn is_vmsge_vx(name: &str) -> bool {
    matches!(name, "vmsge.vx" | "vmsgeu.vx")
}

/// The element width codes of loads and stores.
fn width_code(eew: u32) -> Option<u32> {
    match eew {
        8 => Some(0),
        16 => Some(5),
        32 => Some(6),
        64 => Some(7),
        _ => None,
    }
}

/// A leading one- or two-digit number and the text after it.
fn digits(s: &str) -> Option<(u32, &str)> {
    let len = s.bytes().take_while(u8::is_ascii_digit).count();
    if len == 0 || len > 2 {
        return None;
    }
    Some((s[..len].parse().ok()?, &s[len..]))
}

/// Parse a vector load or store mnemonic.
pub fn memory_spec(name: &str) -> Option<Spec> {
    use Mask::{None as Unmasked, Optional};
    let stem = name.strip_suffix(".v")?;
    let load = match stem.get(..2)? {
        "vl" => true,
        "vs" => false,
        _ => return None,
    };
    let opcode = if load { LOAD_FP } else { STORE_FP };
    let rest = &stem[2..];
    let base = if load { VM } else { 0 };
    let make = |funct3: u32, fixed: u32, ops: &[Op], mask: Mask, flags: u8, need: Need| {
        let mut word = opcode | (funct3 << 12) | fixed;
        if mask == Mask::None {
            word |= VM_BIT;
        }
        Some(Spec {
            word,
            ops: ops.to_vec(),
            mask,
            flags,
            need,
            align: 1,
        })
    };
    // Mask loads and stores (and their old names), whole-register moves.
    match rest {
        "m" | "e1" => {
            return make(
                0,
                0b01011 << 20,
                &[Op::Vd, Op::Mem],
                Unmasked,
                0,
                Need::Base,
            );
        }
        _ => {}
    }
    // Whole-register loads and stores: `vl2re16.v`, `vl2r.v`, `vs4r.v`.
    if let Some((regs, tail)) = digits(rest)
        && matches!(regs, 1 | 2 | 4 | 8)
    {
        let nf = (regs - 1) << 29;
        let fixed = nf | (0b01000 << 20);
        let aligned = |spec: Option<Spec>| {
            spec.map(|mut spec| {
                spec.align = regs as u8;
                spec
            })
        };
        if tail == "r" {
            return aligned(make(0, fixed, &[Op::Vd, Op::Mem], Unmasked, 0, Need::Base));
        }
        if load && let Some(eew) = tail.strip_prefix("re") {
            let eew: u32 = eew.parse().ok()?;
            let need = if eew == 64 { Need::Elem64 } else { Need::Base };
            return aligned(make(
                width_code(eew)?,
                fixed,
                &[Op::Vd, Op::Mem],
                Unmasked,
                0,
                need,
            ));
        }
        return None;
    }
    // The access kind.
    let (mop, rest) = if let Some(r) = rest.strip_prefix("ux") {
        (0b01, r)
    } else if let Some(r) = rest.strip_prefix("ox") {
        (0b11, r)
    } else if rest.starts_with("seg") {
        (0b00, rest)
    } else if rest.starts_with("sseg") || rest.starts_with("se") {
        (0b10, &rest[1..])
    } else if rest.starts_with('e') {
        (0b00, rest)
    } else {
        return None;
    };
    let indexed = mop & 1 == 1;
    let (nf, rest) = match rest.strip_prefix("seg") {
        Some(r) => {
            let (nf, tail) = digits(r)?;
            if !(2..=8).contains(&nf) {
                return None;
            }
            (nf, tail)
        }
        None => (1, rest),
    };
    let rest = if indexed {
        rest.strip_prefix("ei")?
    } else {
        rest.strip_prefix('e')?
    };
    let (eew, tail) = digits(rest)?;
    let fault_first = match tail {
        "" => false,
        "ff" if mop == 0b00 && load => true,
        _ => return None,
    };
    let width = width_code(eew)?;
    let need = if eew == 64 { Need::Elem64 } else { Need::Base };
    let mut fixed = ((nf - 1) << 29) | (mop << 26);
    if fault_first {
        fixed |= 0b10000 << 20;
    }
    let (extra, flags) = match mop {
        0b00 => (None, base),
        0b10 => (Some(Op::Rs2), base),
        _ => (
            Some(Op::Vs2),
            if load && nf > 1 { base | SEG } else { base },
        ),
    };
    let mut ops = vec![Op::Vd, Op::Mem];
    ops.extend(extra);
    make(width, fixed, &ops, Optional, flags, need)
}

/// Map a vector register name to `v0`..`v31` (matched case-sensitively).
pub fn parse_vector_register(name: &str) -> Option<u8> {
    let digits = name.strip_prefix('v')?;
    if digits.is_empty()
        || digits.len() > 2
        || !digits.bytes().all(|b| b.is_ascii_digit())
        || (digits.len() == 2 && digits.starts_with('0'))
    {
        return None;
    }
    digits.parse::<u8>().ok().filter(|n| *n < 32)
}

/// Whether `name` is the `v0.t` mask operand.
pub fn is_mask_operand(name: &str) -> bool {
    name == "v0.t"
}

/// The pieces of a `vtype` operand written as names (`e8, m1, ta, ma`).
///
/// Returns the 11-bit `vtype` value, or `None` if the names are not a valid
/// `vtype` in LLVM's order: an optional element width (e8 by default), then an optional register group
/// multiplier, then an optional tail policy, then an optional mask policy.
pub fn parse_vtype(names: &[&str]) -> Option<u32> {
    let mut rest = names;
    let (sew, alt) = match rest.first().copied() {
        Some("e8") => (0, false),
        Some("e16") => (1, false),
        Some("e32") => (2, false),
        Some("e64") => (3, false),
        Some("e8alt") => (0, true),
        Some("e16alt") => (1, true),
        // The element width defaults to e8.
        _ => (0, false),
    };
    if matches!(
        rest.first().copied(),
        Some("e8" | "e16" | "e32" | "e64" | "e8alt" | "e16alt")
    ) {
        rest = &rest[1..];
    }
    let mut vtype = (sew << 3) | (u32::from(alt) << 8);
    let lmul = |name: &str| match name {
        "m1" => Some(0),
        "m2" => Some(1),
        "m4" => Some(2),
        "m8" => Some(3),
        "mf8" => Some(5),
        "mf4" => Some(6),
        "mf2" => Some(7),
        _ => None,
    };
    if let Some((name, tail)) = rest.split_first()
        && let Some(value) = lmul(name)
    {
        vtype |= value;
        rest = tail;
    }
    if let Some((name, tail)) = rest.split_first() {
        match *name {
            "ta" => {
                vtype |= 1 << 6;
                rest = tail;
            }
            "tu" => rest = tail,
            _ => {}
        }
    }
    if let Some((name, tail)) = rest.split_first() {
        match *name {
            "ma" => {
                vtype |= 1 << 7;
                rest = tail;
            }
            "mu" => rest = tail,
            _ => {}
        }
    }
    rest.is_empty().then_some(vtype)
}

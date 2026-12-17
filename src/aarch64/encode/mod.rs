//! Instruction encoders.
//!
//! [`encode`] dispatches on the mnemonic to the encoder families in the
//! submodules.  Operands come pre-parsed; expressions are evaluated on demand
//! through [`Ctx::ev`] so keyword operands (condition codes, barrier options,
//! system register names) can share the expression syntax.

mod ext;
mod fp;
mod int;
mod ldst;
mod mte;
mod simd;
mod simd2;
pub mod sve;
mod system;

use super::features::Features;
use super::parser::{Expr, Gpr, Insn, Operand};

/// An evaluated immediate: value plus an optional `:reloc:` specifier.
#[derive(Debug, Clone)]
pub struct Val {
    pub v: i128,
    pub reloc: Option<String>,
    /// The value is an address: it moves with the load address (no relocation specifier).
    pub addr: bool,
    /// The value is not absolute at parse time (a difference of labels or of an address).
    pub sym: bool,
    /// `sym`, and the expression is one `.equ`/`.set` symbol: LLVM does not see through it.
    pub symref: bool,
}

/// Encoding context for one instruction.
pub struct Ctx<'a> {
    /// Address of the instruction.
    pub pc: u64,
    pub feats: Features,
    /// Evaluates an absolute value; an address or a label difference is an error.
    pub ev: &'a dyn Fn(&Expr) -> Result<Val, String>,
    /// Evaluates a value that may be a label difference (`add`, `mov` and scaled address
    /// offsets, which LLVM resolves after layout) but not an address.
    pub ev_sym: &'a dyn Fn(&Expr) -> Result<Val, String>,
    /// Evaluates a value that may be an address (branch, `adr`, and literal targets).
    pub ev_pc: &'a dyn Fn(&Expr) -> Result<Val, String>,
}

pub type R = Result<u32, String>;

/// A symbol whose value is a difference of labels is not a constant for LLVM's `add`.
pub const SYMREF_ERR: &str =
    "expected a symbol or an expression, not a symbol defined as a difference of labels";

/// Operand accessors for one instruction.
pub struct Args<'a> {
    pub m: &'a str,
    pub ops: &'a [Operand],
    pub cx: &'a Ctx<'a>,
}

pub fn encode(insn: &Insn, cx: &Ctx) -> R {
    let a = Args {
        m: &insn.mnemonic,
        ops: &insn.ops,
        cx,
    };
    if let Some(raw) = &insn.raw
        && let Some(r) = sve::encode(&insn.mnemonic, raw, cx)
    {
        return r;
    }
    if let Some(e) = &insn.bad_ops {
        return Err(e.clone());
    }
    for op in a.ops {
        if let Operand::Sve(r) = op {
            return Err(format!("SVE/SME register `{r}` is not supported"));
        }
    }
    let m = a.m;
    let r = int::encode(m, &a)
        .or_else(|| ext::encode(m, &a))
        .or_else(|| ldst::encode(m, &a))
        .or_else(|| system::encode(m, &a))
        .or_else(|| fp::encode(m, &a))
        .or_else(|| simd::encode(m, &a));
    match r {
        Some(r) => r,
        None => match &insn.raw {
            Some(raw) => sve::encode_forced(m, raw, cx)
                .unwrap_or_else(|| Err("unrecognized instruction mnemonic".into())),
            None => Err("unrecognized instruction mnemonic".into()),
        },
    }
}

pub const ERR_OPS: &str = "invalid operand for instruction";

pub fn range_err(lo: i128, hi: i128) -> String {
    format!("immediate must be an integer in range [{lo}, {hi}]")
}

impl Args<'_> {
    pub fn len(&self) -> usize {
        self.ops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// Require exactly `n` operands.
    pub fn exact(&self, n: usize) -> Result<(), String> {
        if self.ops.len() == n {
            Ok(())
        } else {
            Err(ERR_OPS.into())
        }
    }

    pub fn between(&self, lo: usize, hi: usize) -> Result<(), String> {
        if (lo..=hi).contains(&self.ops.len()) {
            Ok(())
        } else {
            Err(ERR_OPS.into())
        }
    }

    pub fn need_feat(&self, f: Features) -> Result<(), String> {
        if self.cx.feats.contains(f) {
            Ok(())
        } else {
            Err(format!("instruction requires: {}", f.name()))
        }
    }

    fn op(&self, i: usize) -> Result<&Operand, String> {
        self.ops.get(i).ok_or_else(|| ERR_OPS.to_string())
    }

    pub fn is_gpr(&self, i: usize) -> bool {
        matches!(self.ops.get(i), Some(Operand::Gpr(_)))
    }

    pub fn is_expr(&self, i: usize) -> bool {
        matches!(self.ops.get(i), Some(Operand::Expr(_)))
    }

    pub fn gpr(&self, i: usize) -> Result<Gpr, String> {
        match self.op(i)? {
            Operand::Gpr(g) => Ok(*g),
            _ => Err(format!(
                "invalid operand {}: expected general purpose register",
                i + 1
            )),
        }
    }

    /// A register in a field where 31 means the zero register.
    pub fn reg_zr(&self, i: usize) -> Result<Gpr, String> {
        let g = self.gpr(i)?;
        if g.sp {
            return Err(format!("operand {}: `sp` is not allowed here", i + 1));
        }
        Ok(g)
    }

    /// A register in a field where 31 means the stack pointer.
    pub fn reg_sp(&self, i: usize) -> Result<Gpr, String> {
        let g = self.gpr(i)?;
        if g.zr {
            return Err(format!(
                "operand {}: the zero register is not allowed here",
                i + 1
            ));
        }
        Ok(g)
    }

    /// A 64-bit register (zero-register flavour).
    pub fn x_zr(&self, i: usize) -> Result<u32, String> {
        let g = self.reg_zr(i)?;
        if g.wide {
            return Err(format!("operand {}: expected a 64-bit register", i + 1));
        }
        Ok(g.num as u32)
    }

    pub fn w_zr(&self, i: usize) -> Result<u32, String> {
        let g = self.reg_zr(i)?;
        if !g.wide {
            return Err(format!("operand {}: expected a 32-bit register", i + 1));
        }
        Ok(g.num as u32)
    }

    pub fn x_sp(&self, i: usize) -> Result<u32, String> {
        let g = self.reg_sp(i)?;
        if g.wide {
            return Err(format!("operand {}: expected a 64-bit register", i + 1));
        }
        Ok(g.num as u32)
    }

    /// The expression of operand `i`.
    pub fn expr(&self, i: usize) -> Result<&Expr, String> {
        match self.op(i)? {
            Operand::Expr(e) => Ok(e),
            _ => Err(format!("invalid operand {}: expected immediate", i + 1)),
        }
    }

    /// Like `val`, but the value may be an address.
    pub fn val_pc(&self, i: usize) -> Result<Val, String> {
        let e = self.expr(i)?;
        (self.cx.ev_pc)(e)
    }

    /// Like `val`, but the value may be a difference of labels.
    pub fn val_sym(&self, i: usize) -> Result<Val, String> {
        let e = self.expr(i)?;
        (self.cx.ev_sym)(e)
    }

    /// Like `val_sym`, but a symbol defined as such a difference is not taken (`add`, offsets).
    pub fn val_fixup(&self, i: usize) -> Result<Val, String> {
        let v = self.val_sym(i)?;
        if v.symref {
            return Err(SYMREF_ERR.into());
        }
        Ok(v)
    }

    pub fn val(&self, i: usize) -> Result<Val, String> {
        let e = self.expr(i)?;
        (self.cx.ev)(e)
    }

    /// A plain integer immediate (no relocation specifier).
    pub fn imm(&self, i: usize) -> Result<i128, String> {
        let v = self.val(i)?;
        if v.reloc.is_some() {
            return Err(format!(
                "operand {}: relocation specifier not allowed here",
                i + 1
            ));
        }
        Ok(v.v)
    }

    /// An immediate in `lo..=hi`.
    pub fn imm_in(&self, i: usize, lo: i128, hi: i128) -> Result<i128, String> {
        let v = self.imm(i)?;
        if v < lo || v > hi {
            return Err(range_err(lo, hi));
        }
        Ok(v)
    }

    /// The identifier of operand `i` (a keyword such as a condition code).
    pub fn name(&self, i: usize) -> Result<String, String> {
        match self.op(i)? {
            Operand::Expr(Expr::Symbol(s)) => Ok(s.to_ascii_lowercase()),
            _ => Err(format!("invalid operand {}", i + 1)),
        }
    }

    pub fn cond(&self, i: usize) -> Result<u32, String> {
        let n = self.name(i)?;
        cond_code(&n).ok_or_else(|| format!("invalid condition code `{n}`"))
    }

    /// PC-relative branch target: a constant is a raw byte offset, anything
    /// else an address.  Checks alignment and `bits`-wide signed word range.
    pub fn branch(&self, i: usize, bits: u32) -> Result<u32, String> {
        let e = self.expr(i)?;
        let v = (self.cx.ev_pc)(e)?;
        if v.reloc.is_some() {
            return Err("unsupported relocation specifier in branch target".into());
        }
        let off = if e.is_constant() {
            v.v
        } else {
            // Addresses wrap at 64 bits.
            (v.v - self.cx.pc as i128) as i64 as i128
        };
        if off % 4 != 0 {
            return Err("fixup value must be 4-byte aligned".into());
        }
        let w = off / 4;
        let lim = 1i128 << (bits - 1);
        if w < -lim || w >= lim {
            return Err("branch target out of range".into());
        }
        Ok((w as u32) & ((1u32 << bits) - 1))
    }

    /// Keyword operand parsed as a register number `c0`..`c15`.
    pub fn creg(&self, i: usize) -> Result<u32, String> {
        let n = self.name(i)?;
        n.strip_prefix('c')
            .and_then(|d| d.parse::<u32>().ok())
            .filter(|v| *v < 16)
            .ok_or_else(|| format!("invalid operand {}: expected c0..c15", i + 1))
    }
}

pub fn cond_code(n: &str) -> Option<u32> {
    Some(match n {
        "eq" => 0,
        "ne" => 1,
        "cs" | "hs" => 2,
        "cc" | "lo" => 3,
        "mi" => 4,
        "pl" => 5,
        "vs" => 6,
        "vc" => 7,
        "hi" => 8,
        "ls" => 9,
        "ge" => 10,
        "lt" => 11,
        "gt" => 12,
        "le" => 13,
        "al" => 14,
        "nv" => 15,
        _ => return None,
    })
}

/// Register-number fields.
pub fn rd(n: u32) -> u32 {
    n
}
pub fn rn(n: u32) -> u32 {
    n << 5
}
pub fn rm(n: u32) -> u32 {
    n << 16
}
pub fn ra(n: u32) -> u32 {
    n << 10
}

/// Encode a logical (bitmask) immediate; returns (N, immr, imms).
pub fn logical_imm(value: u64, regsize: u32) -> Option<(u32, u32, u32)> {
    let mask = if regsize == 32 {
        0xffff_ffffu64
    } else {
        u64::MAX
    };
    let value = value & mask;
    if value == 0 || value == mask {
        return None;
    }
    let mut esize = 2u32;
    while esize <= regsize {
        let emask = if esize == 64 {
            u64::MAX
        } else {
            (1u64 << esize) - 1
        };
        let elem = value & emask;
        let mut rep = 0u64;
        let mut s = 0;
        while s < regsize {
            rep |= elem << s;
            s += esize;
        }
        if rep & mask == value {
            let ones = elem.count_ones();
            if ones == 0 || ones == esize {
                return None;
            }
            let welem = if ones == 64 {
                u64::MAX
            } else {
                (1u64 << ones) - 1
            };
            for r in 0..esize {
                let rot = if r == 0 {
                    welem
                } else {
                    ((welem >> r) | (welem << (esize - r))) & emask
                };
                if rot == elem {
                    let nimms = ((!(esize as i64 - 1)) << 1) | (ones as i64 - 1);
                    let n = (((nimms >> 6) & 1) ^ 1) as u32;
                    return Some((n, r, (nimms & 0x3f) as u32));
                }
            }
            return None;
        }
        esize *= 2;
    }
    None
}

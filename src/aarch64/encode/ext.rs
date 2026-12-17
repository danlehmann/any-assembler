//! Armv8.x/9.x additions with operand forms of their own: WFxT, MOPS, HBC, CPA, CSSC, the
//! `nXS` barriers, `rprfm` and `chkfeat`.

use super::{Args, ERR_OPS, R, ra, rd, rm, rn};
use crate::aarch64::features::Features;
use crate::aarch64::parser::{ExtKind, Gpr, MemOff, Operand};

pub fn encode(m: &str, a: &Args) -> Option<R> {
    Some(match m {
        "wfet" => wfxt(a, 0xd5031000),
        "wfit" => wfxt(a, 0xd5031020),
        "chkfeat" => chkfeat(a),
        "rprfm" => rprfm(a),
        "addpt" => ptr_add(a, 0x9a002000),
        "subpt" => ptr_add(a, 0xda002000),
        "maddpt" => ptr_madd(a, 0x9b600000),
        "msubpt" => ptr_madd(a, 0x9b608000),
        "abs" if gpr_only(a) => cssc1(a, 0x5ac02000),
        "cnt" if gpr_only(a) => cssc1(a, 0x5ac01c00),
        "ctz" if gpr_only(a) => cssc1(a, 0x5ac01800),
        "smax" if gpr_only(a) => cssc2(a, 0x1ac06000, 0x11c00000, true),
        "umax" if gpr_only(a) => cssc2(a, 0x1ac06400, 0x11c40000, false),
        "smin" if gpr_only(a) => cssc2(a, 0x1ac06800, 0x11c80000, true),
        "umin" if gpr_only(a) => cssc2(a, 0x1ac06c00, 0x11cc0000, false),
        _ if is_mops(m) => mops(m, a),
        _ => return None,
    })
}

/// Operands that are general purpose registers or immediates only (the scalar CSSC forms,
/// as opposed to the vector and SVE instructions of the same name).
fn gpr_only(a: &Args) -> bool {
    !a.ops.is_empty()
        && a.ops
            .iter()
            .all(|o| matches!(o, Operand::Gpr(_) | Operand::Expr(_)))
        && matches!(a.ops[0], Operand::Gpr(_))
}

fn xreg(g: Gpr) -> bool {
    !g.wide
}

fn wfxt(a: &Args, base: u32) -> R {
    a.need_feat(Features::WFXT)?;
    a.exact(1)?;
    Ok(base | a.x_zr(0)?)
}

/// `chkfeat x16` is a hint, assembled without a feature.
fn chkfeat(a: &Args) -> R {
    a.exact(1)?;
    match a.ops[0] {
        Operand::Gpr(g) if xreg(g) && g.num == 16 && !g.sp && !g.zr => Ok(0xd503251f),
        _ => Err(ERR_OPS.into()),
    }
}

/// `rprfm <op|#imm6>, Xm, [Xn]`: the range prefetch memory hint.
fn rprfm(a: &Args) -> R {
    a.exact(3)?;
    let op = if a.expr(0).is_ok_and(|e| e.as_name().is_some()) {
        match a.name(0)?.as_str() {
            "pldkeep" => 0,
            "pstkeep" => 1,
            "pldstrm" => 4,
            "pststrm" => 5,
            _ => return Err("invalid prefetch operation specifier".into()),
        }
    } else {
        a.imm_in(0, 0, 63)? as u32
    };
    let m = a.x_zr(1)?;
    let base = match &a.ops[2] {
        Operand::Mem {
            base,
            off: MemOff::None,
            pre: false,
        } if xreg(*base) && !base.zr => base.num as u32,
        _ => return Err(ERR_OPS.into()),
    };
    Ok(0xf8a04818
        | (op & 7)
        | (((op >> 3) & 1) << 12)
        | (((op >> 4) & 1) << 13)
        | (((op >> 5) & 1) << 15)
        | rm(m)
        | rn(base))
}

/// `addpt`/`subpt Xd|SP, Xn|SP, Xm{, lsl #0-7}` (FEAT_CPA).
fn ptr_add(a: &Args, base: u32) -> R {
    a.need_feat(Features::CPA)?;
    a.between(3, 4)?;
    let d = a.x_sp(0)?;
    let n = a.x_sp(1)?;
    let m = a.x_zr(2)?;
    let mut amount = 0;
    if a.len() == 4 {
        match &a.ops[3] {
            Operand::Shift(ExtKind::Lsl, Some(e)) => {
                let v = (a.cx.ev)(e)?.v;
                if !(0..=7).contains(&v) {
                    return Err(super::range_err(0, 7));
                }
                amount = v as u32;
            }
            _ => return Err(ERR_OPS.into()),
        }
    }
    Ok(base | rm(m) | (amount << 10) | rn(n) | rd(d))
}

/// `maddpt`/`msubpt Xd, Xn, Xm, Xa` (FEAT_CPA).
fn ptr_madd(a: &Args, base: u32) -> R {
    a.need_feat(Features::CPA)?;
    a.exact(4)?;
    Ok(base | rm(a.x_zr(2)?) | ra(a.x_zr(3)?) | rn(a.x_zr(1)?) | rd(a.x_zr(0)?))
}

fn cssc1(a: &Args, base: u32) -> R {
    a.need_feat(Features::CSSC)?;
    a.exact(2)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    if d.wide != n.wide {
        return Err("mismatched register widths".into());
    }
    Ok(base | ((!d.wide as u32) << 31) | rn(n.num as u32) | rd(d.num as u32))
}

/// `smax`/`smin`/`umax`/`umin` with a register or an 8-bit immediate (FEAT_CSSC).
fn cssc2(a: &Args, reg_base: u32, imm_base: u32, signed: bool) -> R {
    a.need_feat(Features::CSSC)?;
    a.exact(3)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    if d.wide != n.wide {
        return Err("mismatched register widths".into());
    }
    let sf = (!d.wide as u32) << 31;
    if a.is_expr(2) {
        let imm = if signed {
            a.imm_in(2, -128, 127)? as u32 & 0xff
        } else {
            a.imm_in(2, 0, 255)? as u32
        };
        return Ok(imm_base | sf | (imm << 10) | rn(n.num as u32) | rd(d.num as u32));
    }
    let m = a.reg_zr(2)?;
    if m.wide != d.wide {
        return Err("mismatched register widths".into());
    }
    Ok(reg_base | sf | rm(m.num as u32) | rn(n.num as u32) | rd(d.num as u32))
}

// ---------------------------------------------------------------------------
// MOPS
// ---------------------------------------------------------------------------

/// Which MOPS family a mnemonic belongs to.
#[derive(Clone, Copy, PartialEq)]
enum Mops {
    /// `cpyf*`
    CpyF,
    /// `cpy*`
    Cpy,
    /// `set*`
    Set,
    /// `setg*` (needs MTE)
    SetG,
    /// `setgo*` (no source register, needs MOPS-GO)
    SetGo,
}

/// Split a MOPS mnemonic into family, stage (`p`, `m`, `e`) and option suffix.
fn mops_parts(m: &str) -> Option<(Mops, u32, &str)> {
    let (fam, rest) = if let Some(r) = m.strip_prefix("cpyf") {
        (Mops::CpyF, r)
    } else if let Some(r) = m.strip_prefix("cpy") {
        (Mops::Cpy, r)
    } else if let Some(r) = m.strip_prefix("setgo") {
        (Mops::SetGo, r)
    } else if let Some(r) = m.strip_prefix("setg") {
        (Mops::SetG, r)
    } else if let Some(r) = m.strip_prefix("set") {
        (Mops::Set, r)
    } else {
        return None;
    };
    let stage = match rest.as_bytes().first()? {
        b'p' => 0,
        b'm' => 1,
        b'e' => 2,
        _ => return None,
    };
    Some((fam, stage, &rest[1..]))
}

/// The option bits of a MOPS mnemonic suffix, or None when the suffix is not valid.
fn mops_options(fam: Mops, sfx: &str) -> Option<u32> {
    if matches!(fam, Mops::CpyF | Mops::Cpy) {
        // [wt|rt|t] then [n|rn|wn]
        let (read_write, rest) = if let Some(r) = sfx.strip_prefix("wt") {
            (1, r)
        } else if let Some(r) = sfx.strip_prefix("rt") {
            (2, r)
        } else if let Some(r) = sfx.strip_prefix('t') {
            (3, r)
        } else {
            (0, sfx)
        };
        let non_temporal = match rest {
            "" => 0,
            "wn" => 1,
            "rn" => 2,
            "n" => 3,
            _ => return None,
        };
        Some((read_write << 12) | (non_temporal << 14))
    } else {
        match sfx {
            "" => Some(0),
            "t" => Some(1 << 12),
            "n" => Some(2 << 12),
            "tn" => Some(3 << 12),
            _ => None,
        }
    }
}

fn is_mops(m: &str) -> bool {
    mops_parts(m).is_some_and(|(fam, _, sfx)| mops_options(fam, sfx).is_some())
}

fn mops_reg(op: &Operand) -> Option<Gpr> {
    match op {
        Operand::Mem {
            base,
            off: MemOff::None,
            pre: true,
        } if xreg(*base) && !base.sp && !base.zr => Some(*base),
        _ => None,
    }
}

fn mops(m: &str, a: &Args) -> R {
    let (fam, stage, sfx) = mops_parts(m).ok_or_else(|| ERR_OPS.to_string())?;
    let opts = mops_options(fam, sfx).ok_or_else(|| ERR_OPS.to_string())?;
    a.need_feat(Features::MOPS)?;
    match fam {
        Mops::SetG => a.need_feat(Features::MTE)?,
        Mops::SetGo => {
            a.need_feat(Features::MOPS_GO)?;
            a.need_feat(Features::MTE)?;
        }
        _ => {}
    }
    match fam {
        Mops::CpyF | Mops::Cpy => {
            a.exact(3)?;
            let (Some(d), Some(s), Operand::GprWb(n)) =
                (mops_reg(&a.ops[0]), mops_reg(&a.ops[1]), &a.ops[2])
            else {
                return Err(ERR_OPS.into());
            };
            if !xreg(*n) || n.sp {
                return Err(ERR_OPS.into());
            }
            if d.num == s.num {
                return Err(
                    "invalid CPY instruction, destination and source registers are the same".into(),
                );
            }
            if d.num == n.num {
                return Err(
                    "invalid CPY instruction, destination and size registers are the same".into(),
                );
            }
            if s.num == n.num {
                return Err(
                    "invalid CPY instruction, source and size registers are the same".into(),
                );
            }
            let base = if fam == Mops::CpyF {
                0x19000400
            } else {
                0x1d000400
            };
            Ok(
                base | (stage << 22)
                    | opts
                    | rm(s.num as u32)
                    | rn(n.num as u32)
                    | rd(d.num as u32),
            )
        }
        Mops::Set | Mops::SetG | Mops::SetGo => {
            let go = fam == Mops::SetGo;
            a.exact(if go { 2 } else { 3 })?;
            let (Some(d), Operand::GprWb(n)) = (mops_reg(&a.ops[0]), &a.ops[1]) else {
                return Err(ERR_OPS.into());
            };
            if !xreg(*n) || n.sp {
                return Err(ERR_OPS.into());
            }
            if d.num == n.num {
                return Err(
                    "invalid SET instruction, destination and size registers are the same".into(),
                );
            }
            let s = if go {
                31
            } else {
                let s = a.x_zr(2)?;
                if s == d.num as u32 {
                    return Err(
                        "invalid SET instruction, destination and source registers are the same"
                            .into(),
                    );
                }
                if s == n.num as u32 {
                    return Err(
                        "invalid SET instruction, source and size registers are the same".into(),
                    );
                }
                s
            };
            let base = match fam {
                Mops::Set => 0x19c00400,
                Mops::SetG => 0x1dc00400,
                _ => 0x1dc00000,
            };
            Ok(base | (stage << 14) | opts | rm(s) | rn(n.num as u32) | rd(d.num as u32))
        }
    }
}

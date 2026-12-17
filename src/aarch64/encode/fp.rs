//! Scalar floating point (single, double and half precision).

use super::{Args, ERR_OPS, R, ra, rd, rm, rn};
use crate::aarch64::features::Features;
use crate::aarch64::lexer::Radix;
use crate::aarch64::parser::{Expr, Operand};

/// Whether the first operand is a vector register (handled by the SIMD encoders).
fn vector_form(a: &Args) -> bool {
    a.ops
        .iter()
        .any(|o| matches!(o, Operand::Vec { .. } | Operand::VList { .. }))
}

fn fpr_kinds(a: &Args) -> bool {
    !a.ops.is_empty() && a.ops.iter().all(|o| matches!(o, Operand::Fpr { .. }))
}

pub fn encode(m: &str, a: &Args) -> Option<R> {
    let r = dispatch(m, a)?;
    Some(match r {
        Ok(w) => a.need_feat(Features::FP).map(|()| w),
        e => e,
    })
}

fn dispatch(m: &str, a: &Args) -> Option<R> {
    let one = |base: u32| Some(one_src(a, base));
    let two = |base: u32| Some(two_src(a, base));
    match m {
        "fmov" => {
            let elem_to_gpr = matches!(a.ops.first(), Some(Operand::Gpr(_)));
            let gpr_to_elem = matches!(a.ops.get(1), Some(Operand::Gpr(_)))
                && matches!(a.ops.first(), Some(Operand::Vec { lane: Some(_), .. }));
            if vector_form(a) && !elem_to_gpr && !gpr_to_elem {
                return None;
            }
            if let (Some(Operand::Gpr(_)), Some(Operand::Vec { .. })) =
                (a.ops.first(), a.ops.get(1))
            {
                return Some(fmov_elem(a));
            }
            if let (Some(Operand::Vec { .. }), Some(Operand::Gpr(_))) =
                (a.ops.first(), a.ops.get(1))
            {
                return Some(fmov_to_elem(a));
            }
            Some(fmov(a))
        }
        "fabs" if !vector_form(a) => one(0x1e20c000),
        "fneg" if !vector_form(a) => one(0x1e214000),
        "fsqrt" if !vector_form(a) => one(0x1e21c000),
        "frintn" if fpr_kinds(a) => one(0x1e244000),
        "frintp" if fpr_kinds(a) => one(0x1e24c000),
        "frintm" if fpr_kinds(a) => one(0x1e254000),
        "frintz" if fpr_kinds(a) => one(0x1e25c000),
        "frinta" if fpr_kinds(a) => one(0x1e264000),
        "frintx" if fpr_kinds(a) => one(0x1e274000),
        "frinti" if fpr_kinds(a) => one(0x1e27c000),
        "fcvt" => Some(fcvt(a)),
        "fmul" if fpr_kinds(a) => two(0x1e200800),
        "fdiv" if fpr_kinds(a) => two(0x1e201800),
        "fadd" if fpr_kinds(a) => two(0x1e202800),
        "fsub" if fpr_kinds(a) => two(0x1e203800),
        "fmax" if fpr_kinds(a) => two(0x1e204800),
        "fmin" if fpr_kinds(a) => two(0x1e205800),
        "fmaxnm" if fpr_kinds(a) => two(0x1e206800),
        "fminnm" if fpr_kinds(a) => two(0x1e207800),
        "fnmul" => two(0x1e208800).filter(|_| !vector_form(a)),
        "fmadd" => Some(three_src(a, 0x1f000000)),
        "fmsub" => Some(three_src(a, 0x1f008000)),
        "fnmadd" => Some(three_src(a, 0x1f200000)),
        "fnmsub" => Some(three_src(a, 0x1f208000)),
        "fcmp" => Some(fcmp(a, 0)),
        "fcmpe" => Some(fcmp(a, 0x10)),
        "fccmp" => Some(fccmp(a, 0)),
        "fccmpe" => Some(fccmp(a, 0x10)),
        "fcsel" => Some(fcsel(a)),
        "fjcvtzs" => Some(fjcvtzs(a)),
        "fcvtns" | "fcvtnu" | "fcvtms" | "fcvtmu" | "fcvtas" | "fcvtau" | "fcvtps" | "fcvtpu"
        | "fcvtzs" | "fcvtzu" => {
            if matches!(a.ops.first(), Some(Operand::Gpr(_))) {
                Some(fcvt_int(a, m))
            } else {
                None
            }
        }
        "scvtf" | "ucvtf" => {
            if matches!(a.ops.get(1), Some(Operand::Gpr(_))) {
                Some(int_to_fp(a, m == "ucvtf"))
            } else {
                None
            }
        }
        "frint32z" | "frint32x" | "frint64z" | "frint64x" if fpr_kinds(a) => Some(frint_ts(a, m)),
        "bfcvt" => Some(bfcvt(a)),
        _ => None,
    }
}

/// FP type field (`ftype`) and register number of an FP scalar operand.
fn freg(a: &Args, i: usize) -> Result<(u32, u32), String> {
    let r = freg_raw(a, i)?;
    if r.0 == 3 {
        a.need_feat(Features::FP16)?;
    }
    Ok(r)
}

/// Like `freg`, without requiring FEAT_FP16 for half precision (`fcvt`).
fn freg_raw(a: &Args, i: usize) -> Result<(u32, u32), String> {
    match a.ops.get(i) {
        Some(Operand::Fpr { size, num }) => {
            let ty = match size {
                1 => 3,
                2 => 0,
                3 => 1,
                _ => {
                    return Err(format!(
                        "invalid operand {}: expected h, s or d register",
                        i + 1
                    ));
                }
            };
            Ok((ty, *num as u32))
        }
        _ => Err(format!(
            "invalid operand {}: expected floating-point register",
            i + 1
        )),
    }
}

fn same_ty(a: &Args, idx: &[usize]) -> Result<(u32, Vec<u32>), String> {
    let mut ty = None;
    let mut regs = Vec::new();
    for &i in idx {
        let (t, n) = freg(a, i)?;
        if ty.is_some_and(|x| x != t) {
            return Err("mismatched floating-point register types".into());
        }
        ty = Some(t);
        regs.push(n);
    }
    Ok((ty.unwrap_or(0), regs))
}

fn one_src(a: &Args, base: u32) -> R {
    a.exact(2)?;
    let (ty, r) = same_ty(a, &[0, 1])?;
    Ok(base | (ty << 22) | rn(r[1]) | rd(r[0]))
}

fn two_src(a: &Args, base: u32) -> R {
    a.exact(3)?;
    let (ty, r) = same_ty(a, &[0, 1, 2])?;
    Ok(base | (ty << 22) | rm(r[2]) | rn(r[1]) | rd(r[0]))
}

fn three_src(a: &Args, base: u32) -> R {
    a.exact(4)?;
    let (ty, r) = same_ty(a, &[0, 1, 2, 3])?;
    Ok(base | (ty << 22) | rm(r[2]) | ra(r[3]) | rn(r[1]) | rd(r[0]))
}

fn fcvt(a: &Args) -> R {
    a.exact(2)?;
    if !fpr_kinds(a) {
        return Err(ERR_OPS.into());
    }
    let (dt, d) = freg_raw(a, 0)?;
    let (st, s) = freg_raw(a, 1)?;
    if dt == st {
        return Err("fcvt requires different source and destination types".into());
    }
    Ok(0x1e224000 | (st << 22) | (dt << 15) | rn(s) | rd(d))
}

/// `bfcvt Hd, Sn` (FEAT_BF16).
fn bfcvt(a: &Args) -> R {
    a.need_feat(Features::BF16)?;
    a.exact(2)?;
    match (a.ops.first(), a.ops.get(1)) {
        (Some(Operand::Fpr { size: 1, num: d }), Some(Operand::Fpr { size: 2, num: n })) => {
            Ok(0x1e634000 | rn(*n as u32) | rd(*d as u32))
        }
        _ => Err(ERR_OPS.into()),
    }
}

fn frint_ts(a: &Args, m: &str) -> R {
    a.need_feat(Features::FRINTTS)?;
    let base = match m {
        "frint32z" => 0x1e284000,
        "frint32x" => 0x1e28c000,
        "frint64z" => 0x1e294000,
        _ => 0x1e29c000,
    };
    a.exact(2)?;
    let (ty, r) = same_ty(a, &[0, 1])?;
    if ty > 1 {
        return Err("expected s or d registers".into());
    }
    Ok(base | (ty << 22) | rn(r[1]) | rd(r[0]))
}

/// The 8-bit FP immediate for `value`, if representable.
pub fn fp_imm8(value: f64) -> Option<u32> {
    (0..256u32).find(|&imm| {
        let sign = if imm & 0x80 != 0 { -1.0 } else { 1.0 };
        let exp = ((imm >> 4) & 7) as i32;
        let frac = (imm & 15) as f64;
        // VFPExpandImm: exponent field 0..3 => 1..4, 4..7 => -3..0.
        let e = if exp < 4 { exp + 1 } else { exp - 7 };
        sign * (16.0 + frac) / 16.0 * (2.0f64).powi(e) == value
    })
}

/// FP immediate operand value (a float literal, or an integer treated as one).
pub fn fp_operand(a: &Args, i: usize) -> Result<f64, String> {
    match a.ops.get(i) {
        Some(Operand::Float(f)) => Ok(*f),
        Some(Operand::Expr(_)) => Ok(a.imm(i)? as f64),
        _ => Err(ERR_OPS.into()),
    }
}

fn dec_value(e: &Expr) -> Option<u64> {
    let v = match e {
        Expr::Const(v) => u64::try_from(*v).ok()?,
        // LLVM reads leading-zero literals as decimal values.
        Expr::Lit(v, Radix::Octal) => format!("{v:o}").parse().ok()?,
        _ => return None,
    };
    (v <= 1 << 63).then_some(v)
}

/// The immediate of `fmov Fd, #imm`: LLVM reads a lower-case hexadecimal integer literal as the
/// raw 8-bit encoding, and any other integer or float literal as a value.
pub fn fmov_imm8(a: &Args, i: usize) -> Result<Option<u32>, String> {
    const BAD: &str = "expected compatible register or floating-point constant";
    let f = match a.ops.get(i) {
        Some(Operand::Float(f)) => *f,
        Some(Operand::Expr(e)) => match e {
            Expr::Lit(v, Radix::Hex) => {
                let v = *v as u64;
                if v >> 63 != 0 {
                    return Ok(Some((v & 0xff) as u32));
                }
                if v > 255 {
                    return Err("encoded floating point value out of range".into());
                }
                return Ok(Some(v as u32));
            }
            Expr::Lit(_, Radix::Other) => {
                return Err("invalid floating point representation".into());
            }
            Expr::Unary('-', x) => match dec_value(x) {
                Some(v) if v > 0 => -(v as f64),
                _ => return Err(BAD.into()),
            },
            e => match dec_value(e) {
                Some(v) => v as f64,
                None => return Err(BAD.into()),
            },
        },
        _ => return Err(ERR_OPS.into()),
    };
    if f == 0.0 && f.is_sign_negative() {
        return Err(BAD.into());
    }
    Ok(fp_imm8(f).or(if f == 0.0 { Some(u32::MAX) } else { None }))
}

fn fmov(a: &Args) -> R {
    a.exact(2)?;
    match (&a.ops[0], &a.ops[1]) {
        (Operand::Fpr { .. }, Operand::Fpr { .. }) => {
            let (ty, r) = same_ty(a, &[0, 1])?;
            Ok(0x1e204000 | (ty << 22) | rn(r[1]) | rd(r[0]))
        }
        (Operand::Fpr { .. }, Operand::Float(_) | Operand::Expr(_)) => {
            let (ty, d) = freg(a, 0)?;
            let imm = fmov_imm8(a, 1)?;
            if imm == Some(u32::MAX) {
                // fmov Fd, #0.0 is an alias of fmov Fd, wzr/xzr.
                let sf = (ty == 1) as u32;
                let op = if ty == 3 {
                    0x1ee70000
                } else if ty == 1 {
                    0x1e670000
                } else {
                    0x1e270000
                };
                return Ok(op | (sf << 31) | rn(31) | rd(d));
            }
            let imm = imm.ok_or("expected compatible register or floating-point constant")?;
            Ok(0x1e201000 | (ty << 22) | (imm << 13) | rd(d))
        }
        (Operand::Gpr(g), Operand::Fpr { .. }) => {
            let (ty, s) = freg(a, 1)?;
            fmov_gpr(g.wide, ty, true, g.num as u32, s)
        }
        (Operand::Fpr { .. }, Operand::Gpr(g)) => {
            let (ty, d) = freg(a, 0)?;
            fmov_gpr(g.wide, ty, false, d, g.num as u32)
        }
        _ => Err(ERR_OPS.into()),
    }
}

/// `fmov Rd, Fn` (to_gpr) or `fmov Fd, Rn`: `dst`/`src` are register numbers.
fn fmov_gpr(wide: bool, ty: u32, to_gpr: bool, dst: u32, src: u32) -> R {
    // Valid combinations: W<->S, X<->D, W/X<->H.
    let ok = matches!((ty, wide), (0, true) | (1, false) | (3, _));
    if !ok {
        return Err("invalid register size combination".into());
    }
    let sf = (!wide) as u32;
    let opcode = if to_gpr { 0b110 } else { 0b111 };
    Ok(0x1e200000 | (sf << 31) | (ty << 22) | (opcode << 16) | rn(src) | rd(dst))
}

fn fmov_elem(a: &Args) -> R {
    // fmov Xd, Vn.d[1]
    a.exact(2)?;
    let d = a.x_zr(0)?;
    match &a.ops[1] {
        Operand::Vec {
            num,
            arr: Some(crate::aarch64::parser::Arr::ED),
            lane: Some(l),
        } => {
            let lane = (a.cx.ev)(l)?.v;
            if lane != 1 {
                return Err("lane index must be 1".into());
            }
            Ok(0x9eae0000 | rn(*num as u32) | rd(d))
        }
        _ => Err(ERR_OPS.into()),
    }
}

fn fmov_to_elem(a: &Args) -> R {
    // fmov Vd.d[1], Xn
    a.exact(2)?;
    let n = a.x_zr(1)?;
    match &a.ops[0] {
        Operand::Vec {
            num,
            arr: Some(crate::aarch64::parser::Arr::ED),
            lane: Some(l),
        } => {
            let lane = (a.cx.ev)(l)?.v;
            if lane != 1 {
                return Err("lane index must be 1".into());
            }
            Ok(0x9eaf0000 | rn(n) | rd(*num as u32))
        }
        _ => Err(ERR_OPS.into()),
    }
}

fn fcmp(a: &Args, e: u32) -> R {
    a.exact(2)?;
    let (ty, n) = freg(a, 0)?;
    if matches!(a.ops[1], Operand::Fpr { .. }) {
        let (ty2, m) = freg(a, 1)?;
        if ty != ty2 {
            return Err("mismatched floating-point register types".into());
        }
        return Ok(0x1e202000 | (ty << 22) | rm(m) | rn(n) | e);
    }
    let f = fp_operand(a, 1)?;
    if f != 0.0 || !matches!(a.ops[1], Operand::Float(_)) {
        return Err("only the immediate #0.0 is allowed".into());
    }
    Ok(0x1e202008 | (ty << 22) | rn(n) | e)
}

fn fccmp(a: &Args, e: u32) -> R {
    a.exact(4)?;
    let (ty, r) = same_ty(a, &[0, 1])?;
    let nzcv = a.imm_in(2, 0, 15)? as u32;
    let c = a.cond(3)?;
    Ok(0x1e200400 | (ty << 22) | rm(r[1]) | (c << 12) | rn(r[0]) | e | nzcv)
}

fn fcsel(a: &Args) -> R {
    a.exact(4)?;
    let (ty, r) = same_ty(a, &[0, 1, 2])?;
    let c = a.cond(3)?;
    Ok(0x1e200c00 | (ty << 22) | rm(r[2]) | (c << 12) | rn(r[1]) | rd(r[0]))
}

fn fjcvtzs(a: &Args) -> R {
    a.need_feat(Features::JSCVT)?;
    a.exact(2)?;
    let d = a.w_zr(0)?;
    let (ty, n) = freg(a, 1)?;
    if ty != 1 {
        return Err("expected a d register".into());
    }
    Ok(0x1e7e0000 | rn(n) | rd(d))
}

fn fcvt_int(a: &Args, m: &str) -> R {
    a.between(2, 3)?;
    let g = a.reg_zr(0)?;
    let (ty, n) = freg(a, 1)?;
    let (rmode, opcode) = match m {
        "fcvtns" => (0, 0),
        "fcvtnu" => (0, 1),
        "fcvtas" => (0, 4),
        "fcvtau" => (0, 5),
        "fcvtps" => (1, 0),
        "fcvtpu" => (1, 1),
        "fcvtms" => (2, 0),
        "fcvtmu" => (2, 1),
        "fcvtzs" => (3, 0),
        _ => (3, 1),
    };
    let sf = (!g.wide) as u32;
    if a.len() == 3 {
        if rmode != 3 {
            return Err(ERR_OPS.into());
        }
        let max = if g.wide { 32 } else { 64 };
        let fbits = a.imm_in(2, 1, max)? as u32;
        return Ok(0x1e180000
            | (sf << 31)
            | (ty << 22)
            | (opcode << 16)
            | ((64 - fbits) << 10)
            | rn(n)
            | rd(g.num as u32));
    }
    Ok(0x1e200000
        | (sf << 31)
        | (ty << 22)
        | (rmode << 19)
        | (opcode << 16)
        | rn(n)
        | rd(g.num as u32))
}

fn int_to_fp(a: &Args, unsigned: bool) -> R {
    a.between(2, 3)?;
    let (ty, d) = freg(a, 0)?;
    let g = a.reg_zr(1)?;
    let sf = (!g.wide) as u32;
    let opcode = if unsigned { 3 } else { 2 };
    if a.len() == 3 {
        // LLVM does not range-check the fixed-point operand of `scvtf`/`ucvtf`: the
        // scale field is `64 - fbits` modulo 64 (modulo 32, with bit 5 set, for a W
        // source), so `#0` and `#33` assemble as `#32` and `#1`.
        let fbits = a.imm(2)? as u64;
        let mut scale = 64u64.wrapping_sub(fbits) as u32 & 0x3f;
        if g.wide {
            scale = (scale & 0x1f) | 0x20;
        }
        return Ok(0x1e000000
            | (sf << 31)
            | (ty << 22)
            | (opcode << 16)
            | (scale << 10)
            | rn(g.num as u32)
            | rd(d));
    }
    Ok(0x1e200000 | (sf << 31) | (ty << 22) | (opcode << 16) | rn(g.num as u32) | rd(d))
}

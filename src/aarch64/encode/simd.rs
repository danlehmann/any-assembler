//! Advanced SIMD (NEON): vector and scalar forms.

use super::fp::fp_operand;
use super::{Args, ERR_OPS, R, range_err, rd, rm, rn};
use crate::aarch64::features::Features;
use crate::aarch64::parser::{Arr, Operand};

pub fn encode(m: &str, a: &Args) -> Option<R> {
    let r = dispatch(m, a)?;
    Some(match r {
        Ok(w) => {
            if a.cx.feats.contains(Features::NEON) {
                Ok(w)
            } else {
                Err("instruction requires: neon".into())
            }
        }
        e => e,
    })
}

// ---------------------------------------------------------------------------
// Operand helpers
// ---------------------------------------------------------------------------

/// Vector register with a full arrangement (`v0.4s`): (number, arrangement).
pub fn vv(a: &Args, i: usize) -> Result<(u32, Arr), String> {
    match a.ops.get(i) {
        Some(Operand::Vec {
            num,
            arr: Some(arr),
            lane: None,
        }) if !arr.is_element() => Ok((*num as u32, *arr)),
        _ => Err(format!(
            "invalid operand {}: expected vector register with arrangement",
            i + 1
        )),
    }
}

/// Vector register element (`v0.s[1]`): (number, element arrangement, index).
pub fn ve(a: &Args, i: usize) -> Result<(u32, Arr, u32), String> {
    match a.ops.get(i) {
        Some(Operand::Vec {
            num,
            arr: Some(arr),
            lane: Some(l),
        }) if arr.is_element() => {
            let idx = (a.cx.ev)(l)?.v;
            if !(0..16).contains(&idx) {
                return Err(range_err(0, 15));
            }
            Ok((*num as u32, *arr, idx as u32))
        }
        _ => Err(format!(
            "invalid operand {}: expected vector element",
            i + 1
        )),
    }
}

/// Scalar FP/SIMD register: (log2 size, number).
pub fn vs(a: &Args, i: usize) -> Result<(u32, u32), String> {
    match a.ops.get(i) {
        Some(Operand::Fpr { size, num }) => Ok((*size as u32, *num as u32)),
        _ => Err(format!(
            "invalid operand {}: expected scalar FP/SIMD register",
            i + 1
        )),
    }
}

pub fn is_vec(a: &Args, i: usize) -> bool {
    matches!(a.ops.get(i), Some(Operand::Vec { arr: Some(x), lane: None, .. }) if !x.is_element())
}

pub fn is_elem(a: &Args, i: usize) -> bool {
    matches!(a.ops.get(i), Some(Operand::Vec { lane: Some(_), .. }))
}

pub fn is_fpr(a: &Args, i: usize) -> bool {
    matches!(a.ops.get(i), Some(Operand::Fpr { .. }))
}

pub fn q_size(arr: Arr) -> Result<(u32, u32), String> {
    Ok(match arr {
        Arr::B8 => (0, 0),
        Arr::B16 => (1, 0),
        Arr::H4 => (0, 1),
        Arr::H8 => (1, 1),
        Arr::S2 => (0, 2),
        Arr::S4 => (1, 2),
        Arr::D1 => (0, 3),
        Arr::D2 => (1, 3),
        _ => return Err("invalid vector arrangement".into()),
    })
}

fn bad_arr<T>() -> Result<T, String> {
    Err("invalid vector arrangement".into())
}

// ---------------------------------------------------------------------------
// Tables
// ---------------------------------------------------------------------------

/// (name, U, opcode, vector size mask, scalar size mask) with b=1, h=2, s=4, d=8.
const THREE_SAME: &[(&str, u32, u32, u32, u32)] = &[
    ("shadd", 0, 0, 7, 0),
    ("uhadd", 1, 0, 7, 0),
    ("sqadd", 0, 1, 15, 15),
    ("uqadd", 1, 1, 15, 15),
    ("srhadd", 0, 2, 7, 0),
    ("urhadd", 1, 2, 7, 0),
    ("shsub", 0, 4, 7, 0),
    ("uhsub", 1, 4, 7, 0),
    ("sqsub", 0, 5, 15, 15),
    ("uqsub", 1, 5, 15, 15),
    ("cmgt", 0, 6, 15, 8),
    ("cmhi", 1, 6, 15, 8),
    ("cmge", 0, 7, 15, 8),
    ("cmhs", 1, 7, 15, 8),
    ("sshl", 0, 8, 15, 8),
    ("ushl", 1, 8, 15, 8),
    ("sqshl", 0, 9, 15, 15),
    ("uqshl", 1, 9, 15, 15),
    ("srshl", 0, 10, 15, 8),
    ("urshl", 1, 10, 15, 8),
    ("sqrshl", 0, 11, 15, 15),
    ("uqrshl", 1, 11, 15, 15),
    ("smax", 0, 12, 7, 0),
    ("umax", 1, 12, 7, 0),
    ("smin", 0, 13, 7, 0),
    ("umin", 1, 13, 7, 0),
    ("sabd", 0, 14, 7, 0),
    ("uabd", 1, 14, 7, 0),
    ("saba", 0, 15, 7, 0),
    ("uaba", 1, 15, 7, 0),
    ("add", 0, 16, 15, 8),
    ("sub", 1, 16, 15, 8),
    ("cmtst", 0, 17, 15, 8),
    ("cmeq", 1, 17, 15, 8),
    ("mla", 0, 18, 7, 0),
    ("mls", 1, 18, 7, 0),
    ("mul", 0, 19, 7, 0),
    ("pmul", 1, 19, 1, 0),
    ("smaxp", 0, 20, 7, 0),
    ("umaxp", 1, 20, 7, 0),
    ("sminp", 0, 21, 7, 0),
    ("uminp", 1, 21, 7, 0),
    ("sqdmulh", 0, 22, 6, 6),
    ("sqrdmulh", 1, 22, 6, 6),
    ("addp", 0, 23, 15, 0),
];

/// (name, U, opcode, a) FP three-same; scalar-capable flag in the last field.
const FP_THREE: &[(&str, u32, u32, u32, bool)] = &[
    ("fmaxnm", 0, 24, 0, false),
    ("fmla", 0, 25, 0, false),
    ("fadd", 0, 26, 0, false),
    ("fmulx", 0, 27, 0, true),
    ("fcmeq", 0, 28, 0, true),
    ("fmax", 0, 30, 0, false),
    ("frecps", 0, 31, 0, true),
    ("fminnm", 0, 24, 1, false),
    ("fmls", 0, 25, 1, false),
    ("fsub", 0, 26, 1, false),
    ("fmin", 0, 30, 1, false),
    ("frsqrts", 0, 31, 1, true),
    ("fmaxnmp", 1, 24, 0, false),
    ("faddp", 1, 26, 0, false),
    ("fmul", 1, 27, 0, false),
    ("fcmge", 1, 28, 0, true),
    ("facge", 1, 29, 0, true),
    ("fmaxp", 1, 30, 0, false),
    ("fdiv", 1, 31, 0, false),
    ("fminnmp", 1, 24, 1, false),
    ("fabd", 1, 26, 1, true),
    ("fcmgt", 1, 28, 1, true),
    ("facgt", 1, 29, 1, true),
    ("fminp", 1, 30, 1, false),
];

/// Two-register miscellaneous, integer: (name, U, opcode, size mask, scalar mask, kind).
/// kind: 0 normal, 1 compare-with-zero (`#0`).
const TWO_MISC: &[(&str, u32, u32, u32, u32, u32)] = &[
    ("rev64", 0, 0, 7, 0, 0),
    ("rev32", 1, 0, 3, 0, 0),
    ("rev16", 0, 1, 1, 0, 0),
    ("suqadd", 0, 3, 15, 15, 0),
    ("usqadd", 1, 3, 15, 15, 0),
    ("cls", 0, 4, 7, 0, 0),
    ("clz", 1, 4, 7, 0, 0),
    ("cnt", 0, 5, 1, 0, 0),
    ("sqabs", 0, 7, 15, 15, 0),
    ("sqneg", 1, 7, 15, 15, 0),
    ("cmgt", 0, 8, 15, 8, 1),
    ("cmge", 1, 8, 15, 8, 1),
    ("cmeq", 0, 9, 15, 8, 1),
    ("cmle", 1, 9, 15, 8, 1),
    ("cmlt", 0, 10, 15, 8, 1),
    ("abs", 0, 11, 15, 8, 0),
    ("neg", 1, 11, 15, 8, 0),
];

/// FP two-register misc: (name, U, opcode, a bit, scalar-capable, kind) kind 1 = compare with zero.
const FP_MISC: &[(&str, u32, u32, u32, bool, u32)] = &[
    ("frintn", 0, 24, 0, false, 0),
    ("frintm", 0, 25, 0, false, 0),
    ("fcvtns", 0, 26, 0, true, 0),
    ("fcvtms", 0, 27, 0, true, 0),
    ("fcvtas", 0, 28, 0, true, 0),
    ("scvtf", 0, 29, 0, true, 0),
    ("frintp", 0, 24, 1, false, 0),
    ("frintz", 0, 25, 1, false, 0),
    ("fcvtps", 0, 26, 1, true, 0),
    ("fcvtzs", 0, 27, 1, true, 0),
    ("frecpe", 0, 29, 1, true, 0),
    ("frinta", 1, 24, 0, false, 0),
    ("frintx", 1, 25, 0, false, 0),
    ("fcvtnu", 1, 26, 0, true, 0),
    ("fcvtmu", 1, 27, 0, true, 0),
    ("fcvtau", 1, 28, 0, true, 0),
    ("ucvtf", 1, 29, 0, true, 0),
    ("frinti", 1, 25, 1, false, 0),
    ("fcvtpu", 1, 26, 1, true, 0),
    ("fcvtzu", 1, 27, 1, true, 0),
    ("frsqrte", 1, 29, 1, true, 0),
    ("fsqrt", 1, 31, 1, false, 0),
    ("fabs", 0, 15, 1, false, 0),
    ("fneg", 1, 15, 1, false, 0),
    ("fcmgt", 0, 12, 1, true, 1),
    ("fcmge", 1, 12, 1, true, 1),
    ("fcmeq", 0, 13, 1, true, 1),
    ("fcmle", 1, 13, 1, true, 1),
    ("fcmlt", 0, 14, 1, true, 1),
];

fn dispatch(m: &str, a: &Args) -> Option<R> {
    // `cmle Vd, Vn, Vm` and friends are `cmge Vd, Vm, Vn`.
    let swapped = match m {
        "cmle" => Some("cmge"),
        "cmlt" => Some("cmgt"),
        "cmlo" => Some("cmhi"),
        "cmls" => Some("cmhs"),
        "fcmle" => Some("fcmge"),
        "fcmlt" => Some("fcmgt"),
        "facle" => Some("facge"),
        "faclt" => Some("facgt"),
        _ => None,
    };
    if let Some(real) = swapped
        && a.len() == 3
        && a.ops[1..3]
            .iter()
            .all(|o| matches!(o, Operand::Vec { .. } | Operand::Fpr { .. }))
    {
        if matches!(a.ops[0], Operand::Fpr { size: 1, .. }) {
            return Some(Err(ERR_OPS.into()));
        }
        let ops = vec![a.ops[0].clone(), a.ops[2].clone(), a.ops[1].clone()];
        let b = Args {
            m: real,
            ops: &ops,
            cx: a.cx,
        };
        return dispatch(real, &b);
    }
    // Integer three-same, by-element and modified-immediate overlaps first.
    let imm_third =
        a.len() == 3 && matches!(a.ops.get(2), Some(Operand::Expr(_) | Operand::Float(_)));
    if imm_third {
        if let Some(t) = TWO_MISC.iter().find(|t| t.0 == m && t.5 == 1) {
            return Some(two_misc(a, t));
        }
        if let Some(t) = FP_MISC.iter().find(|t| t.0 == m && t.5 == 1) {
            return Some(fp_misc(a, t));
        }
    }
    if matches!(a.ops.get(2), Some(Operand::Expr(_)))
        && a.len() == 3
        && let Some(r) = super::simd2::shift_imm(m, a)
    {
        return Some(r);
    }
    if let Some(t) = THREE_SAME.iter().find(|t| t.0 == m) {
        if m == "addp" && is_fpr(a, 0) {
            return Some(scalar_pairwise(a, m));
        }
        if is_elem(a, 2) {
            return super::simd2::by_element(m, a);
        }
        if is_fpr(a, 0) {
            return Some(scalar_three_same(a, t.1, t.2, t.4));
        }
        return Some(three_same(a, t.1, t.2, t.3));
    }
    if let Some(t) = FP_THREE.iter().find(|t| t.0 == m) {
        if matches!(m, "faddp" | "fmaxp" | "fminp" | "fmaxnmp" | "fminnmp") && is_fpr(a, 0) {
            return Some(scalar_pairwise(a, m));
        }
        if is_elem(a, 2) {
            return super::simd2::by_element(m, a);
        }
        if is_fpr(a, 0) {
            return Some(if t.4 {
                scalar_fp_three(a, t.1, t.2, t.3)
            } else {
                Err(ERR_OPS.into())
            });
        }
        return Some(fp_three_same(a, t.1, t.2, t.3));
    }
    if let Some(t) = TWO_MISC.iter().find(|t| t.0 == m) {
        return Some(two_misc(a, t));
    }
    if let Some(t) = FP_MISC.iter().find(|t| t.0 == m) {
        // scvtf/ucvtf/fcvtz*: with three operands it is the fixed-point shift form.
        if matches!(m, "scvtf" | "ucvtf" | "fcvtzs" | "fcvtzu") && a.len() == 3 {
            return super::simd2::shift_imm(m, a);
        }
        return Some(fp_misc(a, t));
    }
    super::simd2::dispatch2(m, a).or_else(|| dispatch_misc(m, a))
}

// ---------------------------------------------------------------------------
// Three same
// ---------------------------------------------------------------------------

fn three_same(a: &Args, u: u32, opc: u32, mask: u32) -> R {
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != an || ad != am {
        return bad_arr();
    }
    let (q, size) = q_size(ad)?;
    if mask & (1 << size) == 0 || ad == Arr::D1 {
        return bad_arr();
    }
    Ok(0x0e200400 | (q << 30) | (u << 29) | (size << 22) | rm(m) | (opc << 11) | rn(n) | rd(d))
}

fn scalar_three_same(a: &Args, u: u32, opc: u32, mask: u32) -> R {
    a.exact(3)?;
    let (sd, d) = vs(a, 0)?;
    let (sn, n) = vs(a, 1)?;
    let (sm, m) = vs(a, 2)?;
    if sd != sn || sd != sm || mask & (1 << sd) == 0 {
        return Err(ERR_OPS.into());
    }
    Ok(0x5e200400 | (u << 29) | (sd << 22) | rm(m) | (opc << 11) | rn(n) | rd(d))
}

fn fp_three_same(a: &Args, u: u32, opc: u32, abit: u32) -> R {
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != an || ad != am {
        return bad_arr();
    }
    match ad {
        Arr::H4 | Arr::H8 => {
            a.need_feat(Features::FP16)?;
            let q = (ad == Arr::H8) as u32;
            Ok(0x0e400400
                | (q << 30)
                | (u << 29)
                | (abit << 23)
                | rm(m)
                | ((opc & 7) << 11)
                | rn(n)
                | rd(d))
        }
        Arr::S2 | Arr::S4 | Arr::D2 => {
            let (q, size) = q_size(ad)?;
            let sz = size & 1;
            Ok(0x0e200400
                | (q << 30)
                | (u << 29)
                | (abit << 23)
                | (sz << 22)
                | rm(m)
                | (opc << 11)
                | rn(n)
                | rd(d))
        }
        _ => bad_arr(),
    }
}

fn scalar_fp_three(a: &Args, u: u32, opc: u32, abit: u32) -> R {
    a.exact(3)?;
    let (sd, d) = vs(a, 0)?;
    let (sn, n) = vs(a, 1)?;
    let (sm, m) = vs(a, 2)?;
    if sd != sn || sd != sm {
        return Err(ERR_OPS.into());
    }
    match sd {
        1 => {
            a.need_feat(Features::FP16)?;
            Ok(0x5e400400 | (u << 29) | (abit << 23) | rm(m) | ((opc & 7) << 11) | rn(n) | rd(d))
        }
        2 | 3 => Ok(0x5e200400
            | (u << 29)
            | (abit << 23)
            | ((sd & 1) << 22)
            | rm(m)
            | (opc << 11)
            | rn(n)
            | rd(d)),
        _ => Err(ERR_OPS.into()),
    }
}

// ---------------------------------------------------------------------------
// Two-register miscellaneous
// ---------------------------------------------------------------------------

fn zero_operand(a: &Args, i: usize, float: bool) -> Result<(), String> {
    if float {
        let f = fp_operand(a, i)?;
        if f != 0.0 {
            return Err("only #0.0 is allowed".into());
        }
        Ok(())
    } else if a.imm(i)? == 0 {
        Ok(())
    } else {
        Err("only #0 is allowed".into())
    }
}

fn two_misc(a: &Args, t: &(&str, u32, u32, u32, u32, u32)) -> R {
    let (_, u, opc, vmask, smask, kind) = *t;
    let n_ops = if kind == 1 { 3 } else { 2 };
    a.exact(n_ops)?;
    if kind == 1 {
        zero_operand(a, 2, false)?;
    }
    if is_fpr(a, 0) {
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        if sd != sn || smask & (1 << sd) == 0 {
            return Err(ERR_OPS.into());
        }
        return Ok(0x5e200800 | (u << 29) | (sd << 22) | (opc << 12) | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an {
        return bad_arr();
    }
    let (q, size) = q_size(ad)?;
    if vmask & (1 << size) == 0 || (ad == Arr::D1) {
        return bad_arr();
    }
    Ok(0x0e200800 | (q << 30) | (u << 29) | (size << 22) | (opc << 12) | rn(n) | rd(d))
}

fn fp_misc(a: &Args, t: &(&str, u32, u32, u32, bool, u32)) -> R {
    let (_, u, opc, abit, scalar_ok, kind) = *t;
    a.exact(if kind == 1 { 3 } else { 2 })?;
    if kind == 1 {
        zero_operand(a, 2, true)?;
    }
    if is_fpr(a, 0) {
        if !scalar_ok {
            return Err(ERR_OPS.into());
        }
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        if sd != sn {
            return Err(ERR_OPS.into());
        }
        return match sd {
            1 => {
                a.need_feat(Features::FP16)?;
                Ok(0x5e780800 | (u << 29) | (abit << 23) | (opc_h(opc) << 12) | rn(n) | rd(d))
            }
            2 | 3 => Ok(0x5e200800
                | (u << 29)
                | (abit << 23)
                | ((sd & 1) << 22)
                | (opc << 12)
                | rn(n)
                | rd(d)),
            _ => Err(ERR_OPS.into()),
        };
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an {
        return bad_arr();
    }
    match ad {
        Arr::H4 | Arr::H8 => {
            a.need_feat(Features::FP16)?;
            let q = (ad == Arr::H8) as u32;
            Ok(0x0e780800
                | (q << 30)
                | (u << 29)
                | (abit << 23)
                | (opc_h(opc) << 12)
                | rn(n)
                | rd(d))
        }
        Arr::S2 | Arr::S4 | Arr::D2 => {
            let (q, size) = q_size(ad)?;
            Ok(0x0e200800
                | (q << 30)
                | (u << 29)
                | (abit << 23)
                | ((size & 1) << 22)
                | (opc << 12)
                | rn(n)
                | rd(d))
        }
        _ => bad_arr(),
    }
}

/// FP16 two-reg misc opcodes are the FP32 opcodes minus the size-dependent top bit.
fn opc_h(opc: u32) -> u32 {
    match opc {
        24..=31 => opc,
        _ => opc,
    }
}

// ---------------------------------------------------------------------------
// Scalar pairwise and across lanes
// ---------------------------------------------------------------------------

fn scalar_pairwise(a: &Args, m: &str) -> R {
    a.exact(2)?;
    let (sd, d) = vs(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if m == "addp" {
        if sd == 3 && an == Arr::D2 {
            return Ok(0x5ef1b800 | rn(n) | rd(d));
        }
        return Err(ERR_OPS.into());
    }
    let (opc, abit) = match m {
        "faddp" => (0b01101, 0),
        "fmaxp" => (0b01111, 0),
        "fminp" => (0b01111, 1),
        "fmaxnmp" => (0b01100, 0),
        _ => (0b01100, 1),
    };
    match (sd, an) {
        (1, Arr::H2) => {
            a.need_feat(Features::FP16)?;
            Ok(0x5e300800 | (abit << 23) | (opc << 12) | rn(n) | rd(d))
        }
        (2, Arr::S2) => Ok(0x7e300800 | (abit << 23) | (opc << 12) | rn(n) | rd(d)),
        (3, Arr::D2) => Ok(0x7e300800 | (abit << 23) | (1 << 22) | (opc << 12) | rn(n) | rd(d)),
        _ => Err(ERR_OPS.into()),
    }
}

fn across(a: &Args, m: &str) -> R {
    a.exact(2)?;
    let (sd, d) = vs(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (q, size) = q_size(an)?;
    if matches!(m, "fmaxv" | "fminv" | "fmaxnmv" | "fminnmv") {
        let (opc, abit) = match m {
            "fmaxnmv" => (0b01100, 0),
            "fmaxv" => (0b01111, 0),
            "fminnmv" => (0b01100, 1),
            _ => (0b01111, 1),
        };
        return match (sd, an) {
            (1, Arr::H4 | Arr::H8) => {
                a.need_feat(Features::FP16)?;
                Ok(0x0e300800 | (q << 30) | (abit << 23) | (opc << 12) | rn(n) | rd(d))
            }
            (2, Arr::S4) => Ok(0x2e300800 | (1 << 30) | (abit << 23) | (opc << 12) | rn(n) | rd(d)),
            _ => Err(ERR_OPS.into()),
        };
    }
    let (u, opc, long) = match m {
        "saddlv" => (0, 0b00011, true),
        "uaddlv" => (1, 0b00011, true),
        "smaxv" => (0, 0b01010, false),
        "umaxv" => (1, 0b01010, false),
        "sminv" => (0, 0b11010, false),
        "uminv" => (1, 0b11010, false),
        _ => (0, 0b11011, false),
    };
    if an == Arr::D1 || an == Arr::D2 || (an == Arr::S2 && m != "addv" && false) {
        return bad_arr();
    }
    if an == Arr::S2 {
        return bad_arr();
    }
    let expect = if long { size + 1 } else { size };
    if sd != expect {
        return Err("destination register size does not match the arrangement".into());
    }
    Ok(0x0e300800 | (q << 30) | (u << 29) | (size << 22) | (opc << 12) | rn(n) | rd(d))
}

// ---------------------------------------------------------------------------
// Miscellaneous families
// ---------------------------------------------------------------------------

fn dispatch_misc(m: &str, a: &Args) -> Option<R> {
    Some(match m {
        "and" => logic(a, 0, 0),
        "bic" => logic(a, 0, 1),
        "orr" => logic(a, 0, 2),
        "orn" => logic(a, 0, 3),
        "eor" => logic(a, 1, 0),
        "bsl" => logic(a, 1, 1),
        "bit" => logic(a, 1, 2),
        "bif" => logic(a, 1, 3),
        "not" | "mvn" => not(a),
        "rbit" => rbit(a),
        "saddlv" | "uaddlv" | "smaxv" | "umaxv" | "sminv" | "uminv" | "addv" | "fmaxv"
        | "fminv" | "fmaxnmv" | "fminnmv" => across(a, m),
        "uzp1" => permute(a, 1),
        "trn1" => permute(a, 2),
        "zip1" => permute(a, 3),
        "uzp2" => permute(a, 5),
        "trn2" => permute(a, 6),
        "zip2" => permute(a, 7),
        "ext" => ext(a),
        "tbl" => tbl(a, 0),
        "tbx" => tbl(a, 1),
        "dup" => dup(a),
        "ins" => ins(a),
        "mov" => mov(a),
        "umov" => umov(a, true),
        "smov" => smov(a),
        _ => return long_narrow(m, a),
    })
}

fn logic(a: &Args, u: u32, size: u32) -> R {
    if is_vec(a, 0)
        && a.len() >= 2
        && matches!(a.ops.get(1), Some(Operand::Expr(_)))
        && matches!(a.m, "orr" | "bic")
    {
        return super::simd2::mod_imm_logic(a, a.m == "bic");
    }
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != an || ad != am || !matches!(ad, Arr::B8 | Arr::B16) {
        return bad_arr();
    }
    let q = (ad == Arr::B16) as u32;
    Ok(0x0e201c00 | (q << 30) | (u << 29) | (size << 22) | rm(m) | rn(n) | rd(d))
}

fn not(a: &Args) -> R {
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an || !matches!(ad, Arr::B8 | Arr::B16) {
        return bad_arr();
    }
    let q = (ad == Arr::B16) as u32;
    Ok(0x2e205800 | (q << 30) | rn(n) | rd(d))
}

fn rbit(a: &Args) -> R {
    if !is_vec(a, 0) {
        return Err(ERR_OPS.into());
    }
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an || !matches!(ad, Arr::B8 | Arr::B16) {
        return bad_arr();
    }
    let q = (ad == Arr::B16) as u32;
    Ok(0x2e605800 | (q << 30) | rn(n) | rd(d))
}

fn permute(a: &Args, opc: u32) -> R {
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != an || ad != am || ad == Arr::D1 {
        return bad_arr();
    }
    let (q, size) = q_size(ad)?;
    Ok(0x0e000800 | (q << 30) | (size << 22) | rm(m) | (opc << 12) | rn(n) | rd(d))
}

fn ext(a: &Args) -> R {
    a.exact(4)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != an || ad != am || !matches!(ad, Arr::B8 | Arr::B16) {
        return bad_arr();
    }
    let q = (ad == Arr::B16) as u32;
    // LLVM takes the low bits of any immediate (4 for 16b, 3 for 8b).
    let idx = a.imm_sym_in(3, i128::MIN, i128::MAX)? as u32 & if q == 1 { 15 } else { 7 };
    Ok(0x2e000000 | (q << 30) | rm(m) | (idx << 11) | rn(n) | rd(d))
}

fn tbl(a: &Args, op: u32) -> R {
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (regs, al) = match a.ops.get(1) {
        Some(Operand::VList {
            regs,
            arr,
            lane: None,
        }) => (regs, *arr),
        _ => return Err(ERR_OPS.into()),
    };
    let (m, am) = vv(a, 2)?;
    if !matches!(ad, Arr::B8 | Arr::B16) || ad != am || al != Arr::B16 {
        return bad_arr();
    }
    let q = (ad == Arr::B16) as u32;
    let len = regs.len() as u32 - 1;
    Ok(0x0e000000 | (q << 30) | rm(m) | (len << 13) | (op << 12) | rn(regs[0] as u32) | rd(d))
}

/// imm5 for an element of size `arr` at `idx`; checks the index range.
pub fn imm5(arr: Arr, idx: u32) -> Result<u32, String> {
    let (max, shift) = match arr {
        Arr::EB => (15, 0),
        Arr::EH => (7, 1),
        Arr::ES => (3, 2),
        Arr::ED => (1, 3),
        _ => return Err(ERR_OPS.into()),
    };
    if idx > max {
        return Err(range_err(0, max as i128));
    }
    Ok((idx << (shift + 1)) | (1 << shift))
}

fn dup(a: &Args) -> R {
    a.exact(2)?;
    if is_fpr(a, 0) {
        // dup Sd, Vn.s[i]
        let (sd, d) = vs(a, 0)?;
        let (n, arr, idx) = ve(a, 1)?;
        if arr.esize() != sd {
            return Err(ERR_OPS.into());
        }
        return Ok(0x5e000400 | (imm5(arr, idx)? << 16) | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (q, size) = q_size(ad)?;
    if ad == Arr::D1 {
        return bad_arr();
    }
    if is_elem(a, 1) {
        let (n, arr, idx) = ve(a, 1)?;
        if arr.esize() != size {
            return Err("element size does not match the arrangement".into());
        }
        return Ok(0x0e000400 | (q << 30) | (imm5(arr, idx)? << 16) | rn(n) | rd(d));
    }
    let g = a.reg_zr(1)?;
    let ok = if size == 3 { !g.wide } else { g.wide };
    if !ok {
        return Err("invalid general purpose register size for this arrangement".into());
    }
    let imm = 1u32 << size;
    Ok(0x0e000c00 | (q << 30) | (imm << 16) | rn(g.num as u32) | rd(d))
}

fn ins(a: &Args) -> R {
    a.exact(2)?;
    let (d, arr, idx) = ve(a, 0)?;
    if is_elem(a, 1) {
        let (n, arr2, idx2) = ve(a, 1)?;
        if arr != arr2 {
            return Err("element sizes must match".into());
        }
        let imm5 = imm5(arr, idx)?;
        let shift = arr.esize();
        let max = 15 >> shift;
        if idx2 > max {
            return Err(range_err(0, max as i128));
        }
        return Ok(0x6e000400 | (imm5 << 16) | (idx2 << (11 + shift)) | rn(n) | rd(d));
    }
    let g = a.reg_zr(1)?;
    let ok = if arr == Arr::ED { !g.wide } else { g.wide };
    if !ok {
        return Err("invalid general purpose register size".into());
    }
    Ok(0x4e001c00 | (imm5(arr, idx)? << 16) | rn(g.num as u32) | rd(d))
}

fn umov(a: &Args, _strict: bool) -> R {
    a.exact(2)?;
    let g = a.reg_zr(0)?;
    let (n, arr, idx) = ve(a, 1)?;
    let ok = match arr {
        Arr::ED => !g.wide,
        _ => g.wide,
    };
    if !ok {
        return Err("invalid general purpose register size for this element".into());
    }
    let q = (arr == Arr::ED) as u32;
    Ok(0x0e003c00 | (q << 30) | (imm5(arr, idx)? << 16) | rn(n) | rd(g.num as u32))
}

fn smov(a: &Args) -> R {
    a.exact(2)?;
    let g = a.reg_zr(0)?;
    let (n, arr, idx) = ve(a, 1)?;
    if arr == Arr::ED || (arr == Arr::ES && g.wide) {
        return Err("invalid element size for smov".into());
    }
    let q = (!g.wide) as u32;
    Ok(0x0e002c00 | (q << 30) | (imm5(arr, idx)? << 16) | rn(n) | rd(g.num as u32))
}

fn mov(a: &Args) -> R {
    a.exact(2)?;
    // mov Vd.T, Vn.T  (orr)
    if is_vec(a, 0) && is_vec(a, 1) {
        let (d, ad) = vv(a, 0)?;
        let (n, an) = vv(a, 1)?;
        if ad != an || ad.is_element() || matches!(ad, Arr::H2 | Arr::Q1) {
            return bad_arr();
        }
        let q = ad.is_q() as u32;
        return Ok(0x0ea01c00 | (q << 30) | rm(n) | rn(n) | rd(d));
    }
    if is_elem(a, 0) {
        return ins(a);
    }
    if matches!(a.ops.first(), Some(Operand::Gpr(_))) && is_elem(a, 1) {
        // mov Wd, Vn.s[i] / mov Xd, Vn.d[i] = umov
        let g = a.reg_zr(0)?;
        let (_, arr, _) = ve(a, 1)?;
        if !((arr == Arr::ES && g.wide) || (arr == Arr::ED && !g.wide)) {
            return Err("invalid element size for mov".into());
        }
        return umov(a, true);
    }
    if is_fpr(a, 0) && is_elem(a, 1) {
        return dup(a);
    }
    Err(ERR_OPS.into())
}

/// Narrowing/widening families (3-different, xtn, shll, ...).
fn long_narrow(m: &str, a: &Args) -> Option<R> {
    super::simd2::long_narrow(m, a)
}

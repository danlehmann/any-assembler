//! Advanced SIMD (continued): by-element, shifts, long/narrow forms,
//! modified immediates and extension instructions.

use super::fp::fmov_imm8;
use super::simd::{imm5 as _imm5, is_elem, is_fpr, is_vec, q_size, ve, vs, vv};
use super::{Args, ERR_OPS, R, range_err, rd, rm, rn};
use crate::aarch64::features::Features;
use crate::aarch64::parser::{Arr, ExtKind, Operand};

fn bad_arr<T>() -> Result<T, String> {
    Err("invalid vector arrangement".into())
}

// ---------------------------------------------------------------------------
// By element
// ---------------------------------------------------------------------------

/// Index and register bits for an element operand `Vm.<T>[idx]`.
fn elem_bits(arr: Arr, idx: u32, num: u32) -> Result<u32, String> {
    match arr {
        Arr::EH => {
            if num > 15 {
                return Err(
                    "register must be in the range v0-v15 for half-precision elements".into(),
                );
            }
            if idx > 7 {
                return Err(range_err(0, 7));
            }
            Ok((((idx >> 1) & 1) << 21) | ((idx & 1) << 20) | (num << 16) | ((idx >> 2) << 11))
        }
        Arr::ES => {
            if idx > 3 {
                return Err(range_err(0, 3));
            }
            Ok(((idx & 1) << 21) | (num << 16) | ((idx >> 1) << 11))
        }
        Arr::ED => {
            if idx > 1 {
                return Err(range_err(0, 1));
            }
            Ok((num << 16) | (idx << 11))
        }
        _ => Err("invalid element size".into()),
    }
}

pub fn by_element(m: &str, a: &Args) -> Option<R> {
    Some(by_element_inner(m, a))
}

fn by_element_inner(m: &str, a: &Args) -> R {
    a.exact(3)?;
    let (un, um, ua) = ve(a, 2)?;
    let ebits = elem_bits(um, ua, un)?;
    // (U, opcode4, floating point?)
    let (u, opc, fp) = match m {
        "mul" => (0, 0b1000, false),
        "mla" => (1, 0b0000, false),
        "mls" => (1, 0b0100, false),
        "sqdmulh" => (0, 0b1100, false),
        "sqrdmulh" => (0, 0b1101, false),
        "sqrdmlah" => (1, 0b1101, false),
        "sqrdmlsh" => (1, 0b1111, false),
        "fmla" => (0, 0b0001, true),
        "fmls" => (0, 0b0101, true),
        "fmul" => (0, 0b1001, true),
        "fmulx" => (1, 0b1001, true),
        _ => return Err(ERR_OPS.into()),
    };
    if matches!(m, "sqrdmlah" | "sqrdmlsh") {
        a.need_feat(Features::RDM)?;
    }
    if is_fpr(a, 0) {
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        if sd != sn || sd != um.esize() {
            return Err(ERR_OPS.into());
        }
        if fp {
            return match sd {
                1 => {
                    a.need_feat(Features::FP16)?;
                    Ok(0x5f000000 | (u << 29) | ebits | (opc << 12) | rn(n) | rd(d))
                }
                2 | 3 => Ok(0x5f000000
                    | (u << 29)
                    | ((2 | (sd & 1)) << 22)
                    | ebits
                    | (opc << 12)
                    | rn(n)
                    | rd(d)),
                _ => Err(ERR_OPS.into()),
            };
        }
        if !(sd == 1 || sd == 2) || !matches!(m, "sqdmulh" | "sqrdmulh" | "sqrdmlah" | "sqrdmlsh") {
            return Err(ERR_OPS.into());
        }
        return Ok(0x5f000000 | (u << 29) | (sd << 22) | ebits | (opc << 12) | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an {
        return bad_arr();
    }
    let (q, size) = q_size(ad)?;
    if size != um.esize() {
        return Err("element size does not match the arrangement".into());
    }
    if fp {
        return match ad {
            Arr::H4 | Arr::H8 => {
                a.need_feat(Features::FP16)?;
                Ok(0x0f000000 | (q << 30) | (u << 29) | ebits | (opc << 12) | rn(n) | rd(d))
            }
            Arr::S2 | Arr::S4 | Arr::D2 => Ok(0x0f000000
                | (q << 30)
                | (u << 29)
                | ((2 | (size & 1)) << 22)
                | ebits
                | (opc << 12)
                | rn(n)
                | rd(d)),
            _ => bad_arr(),
        };
    }
    if !(size == 1 || size == 2) || ad == Arr::D1 {
        return bad_arr();
    }
    Ok(0x0f000000 | (q << 30) | (u << 29) | (size << 22) | ebits | (opc << 12) | rn(n) | rd(d))
}

// ---------------------------------------------------------------------------
// Shifts by immediate
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Sk {
    Right,
    Left,
    Narrow,
    Long,
    Fixed,
}

const SHIFTS: &[(&str, u32, u32, Sk)] = &[
    ("sshr", 0, 0b00000, Sk::Right),
    ("ssra", 0, 0b00010, Sk::Right),
    ("srshr", 0, 0b00100, Sk::Right),
    ("srsra", 0, 0b00110, Sk::Right),
    ("shl", 0, 0b01010, Sk::Left),
    ("sqshl", 0, 0b01110, Sk::Left),
    ("ushr", 1, 0b00000, Sk::Right),
    ("usra", 1, 0b00010, Sk::Right),
    ("urshr", 1, 0b00100, Sk::Right),
    ("ursra", 1, 0b00110, Sk::Right),
    ("sri", 1, 0b01000, Sk::Right),
    ("sli", 1, 0b01010, Sk::Left),
    ("sqshlu", 1, 0b01100, Sk::Left),
    ("uqshl", 1, 0b01110, Sk::Left),
    ("shrn", 0, 0b10000, Sk::Narrow),
    ("rshrn", 0, 0b10001, Sk::Narrow),
    ("sqshrn", 0, 0b10010, Sk::Narrow),
    ("sqrshrn", 0, 0b10011, Sk::Narrow),
    ("sqshrun", 1, 0b10000, Sk::Narrow),
    ("sqrshrun", 1, 0b10001, Sk::Narrow),
    ("uqshrn", 1, 0b10010, Sk::Narrow),
    ("uqrshrn", 1, 0b10011, Sk::Narrow),
    ("sshll", 0, 0b10100, Sk::Long),
    ("ushll", 1, 0b10100, Sk::Long),
    ("scvtf", 0, 0b11100, Sk::Fixed),
    ("ucvtf", 1, 0b11100, Sk::Fixed),
    ("fcvtzs", 0, 0b11111, Sk::Fixed),
    ("fcvtzu", 1, 0b11111, Sk::Fixed),
];

/// Find a shift mnemonic, with the optional `2` (upper half) suffix.
type ShiftEntry = (&'static str, u32, u32, Sk);

fn find_shift(m: &str) -> Option<(&'static ShiftEntry, bool)> {
    if let Some(t) = SHIFTS.iter().find(|t| t.0 == m) {
        return Some((t, false));
    }
    let base = m.strip_suffix('2')?;
    let t = SHIFTS.iter().find(|t| t.0 == base)?;
    if matches!(t.3, Sk::Narrow | Sk::Long) {
        Some((t, true))
    } else {
        None
    }
}

pub fn shift_imm(m: &str, a: &Args) -> Option<R> {
    let (t, hi) = find_shift(m)?;
    Some(shift_inner(a, t, hi))
}

fn shift_inner(a: &Args, t: &(&str, u32, u32, Sk), hi: bool) -> R {
    let (_, u, opc, kind) = *t;
    a.exact(3)?;
    let shift = a.imm(2)?;
    if is_fpr(a, 0) {
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        let (esize, ok) = match kind {
            Sk::Right | Sk::Left => {
                let ok = if opc == 0b01110 || opc == 0b01100 {
                    true
                } else {
                    sd == 3
                };
                (8u32 << sd, ok && sd == sn)
            }
            Sk::Narrow => (
                8u32 << sd,
                sn == sd + 1 && sd < 3 && !(u == 0 && opc <= 0b10001),
            ),
            Sk::Fixed => (8u32 << sd, sd == sn && (sd == 2 || sd == 3 || sd == 1)),
            Sk::Long => return Err(ERR_OPS.into()),
        };
        if !ok {
            return Err(ERR_OPS.into());
        }
        if sd == 1 && kind == Sk::Fixed {
            a.need_feat(Features::FP16)?;
        }
        let imm = shift_field(
            if kind == Sk::Narrow { Sk::Right } else { kind },
            esize,
            shift,
        )?;
        return Ok(0x5f000400 | (u << 29) | (imm << 16) | (opc << 11) | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    match kind {
        Sk::Right | Sk::Left | Sk::Fixed => {
            if ad != an || ad == Arr::D1 {
                return bad_arr();
            }
            if kind == Sk::Fixed && !matches!(ad, Arr::S2 | Arr::S4 | Arr::D2 | Arr::H4 | Arr::H8) {
                return bad_arr();
            }
            if matches!(ad, Arr::H4 | Arr::H8) && kind == Sk::Fixed {
                a.need_feat(Features::FP16)?;
            }
            let (q, size) = q_size(ad)?;
            let imm = shift_field(kind, 8 << size, shift)?;
            Ok(0x0f000400 | (q << 30) | (u << 29) | (imm << 16) | (opc << 11) | rn(n) | rd(d))
        }
        Sk::Narrow => {
            let (q, sized) = q_size(ad)?;
            let (_, sizen) = q_size(an)?;
            if q != hi as u32 || sizen != sized + 1 || sized > 2 || !an.is_q() {
                return bad_arr();
            }
            let imm = shift_field(Sk::Right, 8 << sized, shift)?;
            Ok(0x0f000400 | (q << 30) | (u << 29) | (imm << 16) | (opc << 11) | rn(n) | rd(d))
        }
        Sk::Long => {
            let (q, sizen) = q_size(an)?;
            let (_, sized) = q_size(ad)?;
            if q != hi as u32 || sized != sizen + 1 || sizen > 2 || !ad.is_q() {
                return bad_arr();
            }
            let imm = shift_field(Sk::Left, 8 << sizen, shift)?;
            Ok(0x0f000400 | (q << 30) | (u << 29) | (imm << 16) | (opc << 11) | rn(n) | rd(d))
        }
    }
}

/// `immh:immb` for a shift of `shift` with element size `esize` bits.
fn shift_field(kind: Sk, esize: u32, shift: i128) -> Result<u32, String> {
    let e = esize as i128;
    match kind {
        Sk::Right | Sk::Fixed => {
            if shift < 1 || shift > e {
                return Err(range_err(1, e));
            }
            Ok((2 * e - shift) as u32)
        }
        _ => {
            if shift < 0 || shift >= e {
                return Err(range_err(0, e - 1));
            }
            Ok((e + shift) as u32)
        }
    }
}

// ---------------------------------------------------------------------------
// Long / wide / narrow three-different and narrowing two-register forms
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Dk {
    Long,
    Wide,
    Narrow,
}

const THREE_DIFF: &[(&str, u32, u32, Dk)] = &[
    ("saddl", 0, 0, Dk::Long),
    ("saddw", 0, 1, Dk::Wide),
    ("ssubl", 0, 2, Dk::Long),
    ("ssubw", 0, 3, Dk::Wide),
    ("addhn", 0, 4, Dk::Narrow),
    ("sabal", 0, 5, Dk::Long),
    ("subhn", 0, 6, Dk::Narrow),
    ("sabdl", 0, 7, Dk::Long),
    ("smlal", 0, 8, Dk::Long),
    ("sqdmlal", 0, 9, Dk::Long),
    ("smlsl", 0, 10, Dk::Long),
    ("sqdmlsl", 0, 11, Dk::Long),
    ("smull", 0, 12, Dk::Long),
    ("sqdmull", 0, 13, Dk::Long),
    ("pmull", 0, 14, Dk::Long),
    ("uaddl", 1, 0, Dk::Long),
    ("uaddw", 1, 1, Dk::Wide),
    ("usubl", 1, 2, Dk::Long),
    ("usubw", 1, 3, Dk::Wide),
    ("raddhn", 1, 4, Dk::Narrow),
    ("uabal", 1, 5, Dk::Long),
    ("rsubhn", 1, 6, Dk::Narrow),
    ("uabdl", 1, 7, Dk::Long),
    ("umlal", 1, 8, Dk::Long),
    ("umlsl", 1, 10, Dk::Long),
    ("umull", 1, 12, Dk::Long),
];

pub fn long_narrow(m: &str, a: &Args) -> Option<R> {
    let (name, hi) = match m.strip_suffix('2') {
        Some(b) if THREE_DIFF.iter().any(|t| t.0 == b) => (b, true),
        _ => (m, false),
    };
    if let Some(t) = THREE_DIFF.iter().find(|t| t.0 == name) {
        // by-element form
        if is_elem(a, 2) {
            return Some(long_by_element(a, t, hi));
        }
        return Some(three_diff(a, t, hi));
    }
    two_narrow(m, a)
}

fn three_diff(a: &Args, t: &(&str, u32, u32, Dk), hi: bool) -> R {
    let (name, u, opc, kind) = *t;
    a.exact(3)?;
    if is_fpr(a, 0) {
        // Scalar sqdmlal/sqdmlsl/sqdmull.
        if !matches!(name, "sqdmlal" | "sqdmlsl" | "sqdmull") || hi {
            return Err(ERR_OPS.into());
        }
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        let (sm, m) = vs(a, 2)?;
        if sn != sm || !(sn == 1 || sn == 2) || sd != sn + 1 {
            return Err(ERR_OPS.into());
        }
        return Ok(0x5e200000 | (sn << 22) | rm(m) | (opc << 12) | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if name == "pmull" {
        let (size, ok) = match (ad, an, am, hi) {
            (Arr::H8, Arr::B8, Arr::B8, false) | (Arr::H8, Arr::B16, Arr::B16, true) => (0, true),
            (Arr::Q1, Arr::D1, Arr::D1, false) | (Arr::Q1, Arr::D2, Arr::D2, true) => (3, true),
            _ => (0, false),
        };
        if !ok {
            return bad_arr();
        }
        if size == 3 {
            a.need_feat(Features::AES)?;
        }
        return Ok(0x0e200000
            | ((hi as u32) << 30)
            | (u << 29)
            | (size << 22)
            | rm(m)
            | (opc << 12)
            | rn(n)
            | rd(d));
    }
    let (_, sd) = q_size(ad)?;
    let (qn, sn) = q_size(an)?;
    let (_, sm) = q_size(am)?;
    let q = hi as u32;
    let (size, ok) = match kind {
        Dk::Long => (
            sn,
            sn == sm && an == am && qn == q && sd == sn + 1 && ad.is_q() && sn < 3,
        ),
        Dk::Wide => (
            sm,
            an == ad && sd == sm + 1 && ad.is_q() && qn == 1 && sm < 3 && {
                let (qm, _) = q_size(am)?;
                qm == q
            },
        ),
        Dk::Narrow => {
            let (qd, _) = q_size(ad)?;
            (
                sd,
                an == am && qd == q && sn == sd + 1 && an.is_q() && sd < 3 && sn > 0,
            )
        }
    };
    if !ok {
        return bad_arr();
    }
    if matches!(name, "sqdmlal" | "sqdmlsl" | "sqdmull") && size == 0 {
        return bad_arr();
    }
    Ok(0x0e200000 | (q << 30) | (u << 29) | (size << 22) | rm(m) | (opc << 12) | rn(n) | rd(d))
}

fn long_by_element(a: &Args, t: &(&str, u32, u32, Dk), hi: bool) -> R {
    let (name, u, opc, kind) = *t;
    if kind != Dk::Long
        || name == "pmull"
        || !matches!(
            name,
            "smlal"
                | "smlsl"
                | "smull"
                | "umlal"
                | "umlsl"
                | "umull"
                | "sqdmlal"
                | "sqdmlsl"
                | "sqdmull"
        )
    {
        return Err(ERR_OPS.into());
    }
    a.exact(3)?;
    let (un, um, ua) = ve(a, 2)?;
    let ebits = elem_bits(um, ua, un)?;
    let opc4 = match opc {
        8 => 0b0010,
        10 => 0b0110,
        12 => 0b1010,
        9 => 0b0011,
        11 => 0b0111,
        _ => 0b1011,
    };
    if is_fpr(a, 0) {
        if hi || !name.starts_with("sq") {
            return Err(ERR_OPS.into());
        }
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        if sn != um.esize() || sd != sn + 1 || !(sn == 1 || sn == 2) {
            return Err(ERR_OPS.into());
        }
        return Ok(0x5f000000 | (sn << 22) | ebits | (opc4 << 12) | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (qn, sn) = q_size(an)?;
    let (_, sd) = q_size(ad)?;
    if sn != um.esize() || sd != sn + 1 || !(sn == 1 || sn == 2) || qn != hi as u32 || !ad.is_q() {
        return bad_arr();
    }
    Ok(0x0f000000
        | ((hi as u32) << 30)
        | (u << 29)
        | (sn << 22)
        | ebits
        | (opc4 << 12)
        | rn(n)
        | rd(d))
}

fn two_narrow(m: &str, a: &Args) -> Option<R> {
    let (name, hi) = match m.strip_suffix('2') {
        Some(b)
            if matches!(
                b,
                "xtn" | "sqxtn" | "uqxtn" | "sqxtun" | "fcvtn" | "fcvtl" | "fcvtxn" | "shll"
            ) =>
        {
            (b, true)
        }
        _ => (m, false),
    };
    Some(match name {
        "xtn" => narrow2(a, 0, 0b10010, hi),
        "sqxtn" => narrow2(a, 0, 0b10100, hi),
        "uqxtn" => narrow2(a, 1, 0b10100, hi),
        "sqxtun" => narrow2(a, 1, 0b10010, hi),
        "fcvtn" => fcvtn(a, 0, hi),
        "fcvtxn" => fcvtn(a, 1, hi),
        "fcvtl" => fcvtl(a, hi),
        "shll" => shll(a, hi),
        "sxtl" => return Some(xtl(a, 0, false)),
        "uxtl" => return Some(xtl(a, 1, false)),
        "sxtl2" => return Some(xtl(a, 0, true)),
        "uxtl2" => return Some(xtl(a, 1, true)),
        "saddlp" => pairwise_long(a, 0, 0b00010),
        "uaddlp" => pairwise_long(a, 1, 0b00010),
        "sadalp" => pairwise_long(a, 0, 0b00110),
        "uadalp" => pairwise_long(a, 1, 0b00110),
        _ => return None,
    })
}

fn narrow2(a: &Args, u: u32, opc: u32, hi: bool) -> R {
    a.exact(2)?;
    if is_fpr(a, 0) {
        if hi || opc == 0b10010 && u == 0 {
            return Err(ERR_OPS.into());
        }
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        if sn != sd + 1 || sd > 2 {
            return Err(ERR_OPS.into());
        }
        return Ok(0x5e200800 | (u << 29) | (sd << 22) | (opc << 12) | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (qd, sd) = q_size(ad)?;
    let (_, sn) = q_size(an)?;
    if qd != hi as u32 || sn != sd + 1 || sd > 2 || !an.is_q() {
        return bad_arr();
    }
    Ok(0x0e200800 | (qd << 30) | (u << 29) | (sd << 22) | (opc << 12) | rn(n) | rd(d))
}

fn fcvtn(a: &Args, u: u32, hi: bool) -> R {
    a.exact(2)?;
    if is_fpr(a, 0) {
        // fcvtxn Sd, Dn
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        if u != 1 || sd != 2 || sn != 3 {
            return Err(ERR_OPS.into());
        }
        return Ok(0x7e616800 | rn(n) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (qd, sd) = q_size(ad)?;
    let (sz, ok) = match (ad, an) {
        (Arr::H4 | Arr::H8, Arr::S4) if u == 0 => (0, true),
        (Arr::S2 | Arr::S4, Arr::D2) => (1, true),
        _ => (0, false),
    };
    if !ok || qd != hi as u32 || sd == 0 {
        return bad_arr();
    }
    Ok(0x0e216800 | (qd << 30) | (u << 29) | (sz << 22) | rn(n) | rd(d))
}

fn fcvtl(a: &Args, hi: bool) -> R {
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (qn, _) = q_size(an)?;
    let (sz, ok) = match (ad, an) {
        (Arr::S4, Arr::H4 | Arr::H8) => (0, true),
        (Arr::D2, Arr::S2 | Arr::S4) => (1, true),
        _ => (0, false),
    };
    if !ok || qn != hi as u32 {
        return bad_arr();
    }
    Ok(0x0e217800 | (qn << 30) | (sz << 22) | rn(n) | rd(d))
}

fn shll(a: &Args, hi: bool) -> R {
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (qn, sn) = q_size(an)?;
    let (_, sd) = q_size(ad)?;
    if qn != hi as u32 || sd != sn + 1 || sn > 2 || !ad.is_q() {
        return bad_arr();
    }
    if a.imm(2)? != 8 << sn {
        return Err(format!("shift amount must be {}", 8 << sn));
    }
    Ok(0x2e213800 | (qn << 30) | (sn << 22) | rn(n) | rd(d))
}

fn xtl(a: &Args, u: u32, hi: bool) -> R {
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (qn, sn) = q_size(an)?;
    let (_, sd) = q_size(ad)?;
    if qn != hi as u32 || sd != sn + 1 || sn > 2 || !ad.is_q() {
        return bad_arr();
    }
    let immh = 1u32 << sn;
    Ok(0x0f000400 | (qn << 30) | (u << 29) | ((immh << 3) << 16) | (0b10100 << 11) | rn(n) | rd(d))
}

fn pairwise_long(a: &Args, u: u32, opc: u32) -> R {
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (q, sn) = q_size(an)?;
    let (qd, sd) = q_size(ad)?;
    if q != qd || sd != sn + 1 || sn > 2 {
        return bad_arr();
    }
    Ok(0x0e200800 | (q << 30) | (u << 29) | (sn << 22) | (opc << 12) | rn(n) | rd(d))
}

// ---------------------------------------------------------------------------
// Modified immediate
// ---------------------------------------------------------------------------

fn imm8_fields(imm8: u32) -> u32 {
    ((imm8 >> 5) << 16) | ((imm8 & 31) << 5)
}

/// `orr`/`bic` (vector, immediate).
pub fn mod_imm_logic(a: &Args, is_bic: bool) -> R {
    a.between(2, 3)?;
    let (d, ad) = vv(a, 0)?;
    let imm = a.imm_in(1, 0, 255)? as u32;
    let (q, size) = q_size(ad)?;
    let shift = shift_amount(a, 2, ExtKind::Lsl)?;
    let cmode = match size {
        2 => {
            if shift % 8 != 0 || shift > 24 {
                return Err("shift must be 0, 8, 16 or 24".into());
            }
            (shift / 8) << 1 | 1
        }
        1 => {
            if shift != 0 && shift != 8 {
                return Err("shift must be 0 or 8".into());
            }
            0b1001 | ((shift / 8) << 1)
        }
        _ => return bad_arr(),
    };
    if ad == Arr::D1 || ad == Arr::D2 {
        return bad_arr();
    }
    Ok(0x0f000400 | (q << 30) | ((is_bic as u32) << 29) | imm8_fields(imm) | (cmode << 12) | rd(d))
}

/// Shift amount operand at `i` of the given kind (default 0).
fn shift_amount(a: &Args, i: usize, kind: ExtKind) -> Result<u32, String> {
    match a.ops.get(i) {
        None => Ok(0),
        Some(Operand::Shift(k, Some(e))) if *k == kind => {
            let v = (a.cx.ev)(e)?.v;
            if !(0..=64).contains(&v) {
                return Err(range_err(0, 64));
            }
            Ok(v as u32)
        }
        _ => Err(format!(
            "invalid shift operand (expected {})",
            if kind == ExtKind::Lsl { "lsl" } else { "msl" }
        )),
    }
}

fn movi(a: &Args, mvni: bool) -> R {
    a.between(2, 3)?;
    if is_fpr(a, 0) {
        // movi Dd, #imm64
        let (sd, d) = vs(a, 0)?;
        if sd != 3 || mvni || a.len() != 2 {
            return Err(ERR_OPS.into());
        }
        let imm = byte_mask(a.imm(1)?)?;
        return Ok(0x2f00e400 | imm8_fields(imm) | rd(d));
    }
    let (d, ad) = vv(a, 0)?;
    let (q, size) = q_size(ad)?;
    let v = a.val(1)?.v;
    match ad {
        Arr::D2 | Arr::D1 => {
            if mvni || ad == Arr::D1 || a.len() != 2 {
                return bad_arr();
            }
            let imm = byte_mask(v)?;
            return Ok(0x6f00e400 | imm8_fields(imm) | rd(d));
        }
        Arr::B8 | Arr::B16 => {
            if mvni || a.len() != 2 {
                return bad_arr();
            }
            if !(0..=255).contains(&v) {
                return Err(range_err(0, 255));
            }
            return Ok(0x0f00e400 | (q << 30) | imm8_fields(v as u32) | rd(d));
        }
        _ => {}
    }
    if !(0..=255).contains(&v) {
        return Err(range_err(0, 255));
    }
    let imm = v as u32;
    let op = mvni as u32;
    let (kind, shift) = match a.ops.get(2) {
        None => (ExtKind::Lsl, 0),
        Some(Operand::Shift(k, Some(_))) => (*k, shift_amount(a, 2, *k)?),
        _ => return Err(ERR_OPS.into()),
    };
    let cmode = match (size, kind) {
        (2, ExtKind::Lsl) => {
            if shift % 8 != 0 || shift > 24 {
                return Err("shift must be 0, 8, 16 or 24".into());
            }
            (shift / 8) << 1
        }
        (2, ExtKind::Msl) => match shift {
            8 => 0b1100,
            16 => 0b1101,
            _ => return Err("shift must be 8 or 16".into()),
        },
        (1, ExtKind::Lsl) => {
            if shift != 0 && shift != 8 {
                return Err("shift must be 0 or 8".into());
            }
            0b1000 | ((shift / 8) << 1)
        }
        _ => return bad_arr(),
    };
    Ok(0x0f000400 | (q << 30) | (op << 29) | imm8_fields(imm) | (cmode << 12) | rd(d))
}

/// 64-bit byte-mask immediate to the 8-bit field.
fn byte_mask(v: i128) -> Result<u32, String> {
    if !(-(1i128 << 63)..(1i128 << 64)).contains(&v) {
        return Err("immediate out of range".into());
    }
    let v = v as u64;
    let mut imm = 0;
    for i in 0..8 {
        match (v >> (8 * i)) & 0xff {
            0xff => imm |= 1 << i,
            0 => {}
            _ => return Err("immediate must be a byte mask (each byte 0x00 or 0xff)".into()),
        }
    }
    Ok(imm)
}

fn fmov_vec(a: &Args) -> R {
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let imm = match fmov_imm8(a, 1)? {
        Some(i) if i != u32::MAX => i,
        _ => return Err("expected compatible register or floating-point constant".into()),
    };
    let (q, size) = q_size(ad)?;
    match ad {
        Arr::H4 | Arr::H8 => {
            a.need_feat(Features::FP16)?;
            Ok(0x0f00fc00 | (q << 30) | imm8_fields(imm) | rd(d))
        }
        Arr::S2 | Arr::S4 => Ok(0x0f00f400 | (q << 30) | imm8_fields(imm) | rd(d)),
        Arr::D2 => Ok(0x6f00f400 | imm8_fields(imm) | rd(d)),
        _ => {
            let _ = size;
            bad_arr()
        }
    }
}

// ---------------------------------------------------------------------------
// Dispatch for the remaining families
// ---------------------------------------------------------------------------

pub fn dispatch2(m: &str, a: &Args) -> Option<R> {
    if let Some((t, hi)) = find_shift(m) {
        return Some(shift_inner(a, t, hi));
    }
    Some(match m {
        "movi" => movi(a, false),
        "mvni" => movi(a, true),
        "fmov" => fmov_vec(a),
        "ld1" | "ld2" | "ld3" | "ld4" | "st1" | "st2" | "st3" | "st4" | "ld1r" | "ld2r"
        | "ld3r" | "ld4r" => structure_ldst(m, a),
        "aese" => crypto2(a, Features::AES, 0x4e284800),
        "aesd" => crypto2(a, Features::AES, 0x4e285800),
        "aesmc" => crypto2(a, Features::AES, 0x4e286800),
        "aesimc" => crypto2(a, Features::AES, 0x4e287800),
        "sha1c" => sha_qsv(a, 0x5e000000),
        "sha1p" => sha_qsv(a, 0x5e001000),
        "sha1m" => sha_qsv(a, 0x5e002000),
        "sha1h" => sha1h(a),
        "sha1su0" => crypto3(a, Features::SHA2, 0x5e003000),
        "sha256su1" => crypto3(a, Features::SHA2, 0x5e006000),
        "sha1su1" => crypto2(a, Features::SHA2, 0x5e281800),
        "sha256su0" => crypto2(a, Features::SHA2, 0x5e282800),
        "sha256h" => sha_qqv(a, Features::SHA2, 0x5e004000),
        "sha256h2" => sha_qqv(a, Features::SHA2, 0x5e005000),
        "sha512h" => sha_qqv2d(a, 0xce608000),
        "sha512h2" => sha_qqv2d(a, 0xce608400),
        "sha512su0" => sha512su0(a),
        "sha512su1" => crypto3_2d(a, 0xce608800),
        "rax1" => crypto3_2d(a, 0xce608c00),
        "eor3" => crypto4(a, 0xce000000),
        "bcax" => crypto4(a, 0xce200000),
        "xar" => xar(a),
        "sm3ss1" => sm3_4(a, 0xce400000),
        "sm3partw1" => crypto3_s4(a, Features::SM4, 0xce60c000),
        "sm3partw2" => crypto3_s4(a, Features::SM4, 0xce60c400),
        "sm4ekey" => crypto3_s4(a, Features::SM4, 0xce60c800),
        "sm4e" => crypto2_s4(a, Features::SM4, 0xcec08400),
        "sm3tt1a" => sm3tt(a, 0xce408000),
        "sm3tt1b" => sm3tt(a, 0xce408400),
        "sm3tt2a" => sm3tt(a, 0xce408800),
        "sm3tt2b" => sm3tt(a, 0xce408c00),
        "sdot" => dot(a, 0),
        "udot" => dot(a, 1),
        "bfdot" => bfdot(a),
        "bfmmla" => mmla(a, Features::BF16, 0x6e40ec00, Arr::H8),
        "smmla" => mmla(a, Features::I8MM, 0x4e80a400, Arr::B16),
        "ummla" => mmla(a, Features::I8MM, 0x6e80a400, Arr::B16),
        "usmmla" => mmla(a, Features::I8MM, 0x4e80ac00, Arr::B16),
        "bfmlalb" => bfmlal(a, 0),
        "bfmlalt" => bfmlal(a, 1),
        "usdot" => usdot(a, 0x0e809c00, 0x0f80f000),
        "sudot" => usdot_elem_only(a),
        "bfcvtn" | "bfcvtn2" => bfcvtn(a),
        "frint32z" | "frint32x" | "frint64z" | "frint64x" => frint_ts_vec(a),
        "sqrdmlah" => rdm_vec(a, 0x2e008400),
        "sqrdmlsh" => rdm_vec(a, 0x2e008c00),
        "fcmla" => fcmla(a),
        "fcadd" => fcadd(a),
        "fmlal" => fhm(a, 0, 0b0000, 0b1101),
        "fmlsl" => fhm(a, 0, 0b0100, 0b1101),
        "fmlal2" => fhm(a, 1, 0b1000, 0b1100),
        "fmlsl2" => fhm(a, 1, 0b1100, 0b1100),
        "frecpx" => frecpx(a),
        "urecpe" => two_misc_s(a, 0, 0b11100, 1),
        "ursqrte" => two_misc_s(a, 1, 0b11100, 1),
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Structure loads and stores
// ---------------------------------------------------------------------------

fn structure_ldst(m: &str, a: &Args) -> R {
    let load = m.starts_with("ld");
    let replicate = m.ends_with('r') && m.len() == 4;
    let n = (m.as_bytes()[2] - b'0') as u32;
    a.between(2, 3)?;
    let (regs, arr, lane) = match a.ops.first() {
        Some(Operand::VList { regs, arr, lane }) => (regs, *arr, lane),
        _ => return Err(ERR_OPS.into()),
    };
    if replicate && lane.is_some() {
        return Err(ERR_OPS.into());
    }
    let count = regs.len() as u32;
    if m.len() == 3 && n != 1 && count != n {
        return Err(format!("expected a list of {n} registers"));
    }
    if replicate && count != n {
        return Err(format!("expected a list of {n} registers"));
    }
    // Memory operand: [Xn] then optional post-index.
    let (base, post) = match a.ops.get(1) {
        Some(Operand::Mem {
            base,
            off: crate::aarch64::parser::MemOff::None,
            pre: false,
        }) => {
            if base.wide || base.zr {
                return Err("base register must be a 64-bit register or sp".into());
            }
            (base.num as u32, a.ops.get(2))
        }
        _ => return Err(ERR_OPS.into()),
    };
    let reg0 = regs[0] as u32;
    let rt = reg0;
    let post_bits = |bytes: u32| -> Result<u32, String> {
        match post {
            None => Ok(0),
            Some(Operand::Expr(_)) => {
                let v = a.imm(2)?;
                if v != bytes as i128 {
                    return Err(format!("post-increment must be #{bytes}"));
                }
                Ok(0x00800000 | rm(31))
            }
            Some(Operand::Gpr(g)) => {
                if g.sp || g.wide {
                    return Err("post-index register must be a 64-bit general register".into());
                }
                Ok(0x00800000 | rm(g.num as u32))
            }
            _ => Err(ERR_OPS.into()),
        }
    };
    let l = load as u32;
    if replicate {
        if arr.is_element() {
            return bad_arr();
        }
        let (q, size) = q_size(arr)?;
        let bytes = count * (1 << size);
        let opc = match n {
            1 => 0b110,
            2 => 0b110,
            3 => 0b111,
            _ => 0b111,
        };
        let r = (n == 2 || n == 4) as u32;
        return Ok(0x0d400000
            | (q << 30)
            | (r << 21)
            | (opc << 13)
            | (size << 10)
            | post_bits(bytes)?
            | (base << 5)
            | rt);
    }
    if let Some(le) = lane {
        // Single structure to/from one lane: arrangement is element-only.
        if !arr.is_element() {
            return bad_arr();
        }
        if count != n {
            return Err(format!("expected a list of {n} registers"));
        }
        let idx = (a.cx.ev)(le)?.v;
        let esize = arr.esize();
        let max = (16 >> esize) - 1;
        if idx < 0 || idx > max as i128 {
            return Err(range_err(0, max as i128));
        }
        let idx = idx as u32;
        let (opc, s, size, q) = match esize {
            0 => (0b000, (idx >> 2) & 1, idx & 3, idx >> 3),
            1 => (0b010, (idx >> 1) & 1, (idx & 1) << 1, idx >> 2),
            2 => (0b100, idx & 1, 0, idx >> 1),
            _ => (0b100, 0, 1, idx),
        };
        let opc = if n >= 3 { opc | 1 } else { opc };
        let r = (n == 2 || n == 4) as u32;
        let bytes = n * (1 << esize);
        return Ok(0x0d000000
            | (q << 30)
            | (l << 22)
            | (r << 21)
            | (opc << 13)
            | (s << 12)
            | (size << 10)
            | post_bits(bytes)?
            | (base << 5)
            | rt);
    }
    if arr.is_element() {
        return bad_arr();
    }
    let (q, size) = q_size(arr)?;
    if arr == Arr::D1 && n != 1 {
        return Err("invalid arrangement: 1d is only valid for ld1/st1".into());
    }
    let opcode = match (n, count) {
        (1, 1) => 0b0111,
        (1, 2) => 0b1010,
        (1, 3) => 0b0110,
        (1, 4) => 0b0010,
        (2, _) => 0b1000,
        (3, _) => 0b0100,
        _ => 0b0000,
    };
    let bytes = count * if q == 1 { 16 } else { 8 };
    Ok(0x0c000000
        | (q << 30)
        | (l << 22)
        | (opcode << 12)
        | (size << 10)
        | post_bits(bytes)?
        | (base << 5)
        | rt)
}

// ---------------------------------------------------------------------------
// Crypto
// ---------------------------------------------------------------------------

fn v4s(a: &Args, i: usize) -> Result<u32, String> {
    let (n, arr) = vv(a, i)?;
    if arr != Arr::S4 {
        return bad_arr();
    }
    Ok(n)
}

fn v2d(a: &Args, i: usize) -> Result<u32, String> {
    let (n, arr) = vv(a, i)?;
    if arr != Arr::D2 {
        return bad_arr();
    }
    Ok(n)
}

fn v16b(a: &Args, i: usize) -> Result<u32, String> {
    let (n, arr) = vv(a, i)?;
    if arr != Arr::B16 {
        return bad_arr();
    }
    Ok(n)
}

fn crypto2(a: &Args, f: Features, base: u32) -> R {
    a.need_feat(f)?;
    a.exact(2)?;
    let (d, n) = if f == Features::AES {
        (v16b(a, 0)?, v16b(a, 1)?)
    } else {
        (v4s(a, 0)?, v4s(a, 1)?)
    };
    Ok(base | rn(n) | rd(d))
}

fn crypto2_s4(a: &Args, f: Features, base: u32) -> R {
    a.need_feat(f)?;
    a.exact(2)?;
    Ok(base | rn(v4s(a, 1)?) | rd(v4s(a, 0)?))
}

fn crypto3(a: &Args, f: Features, base: u32) -> R {
    a.need_feat(f)?;
    a.exact(3)?;
    Ok(base | rm(v4s(a, 2)?) | rn(v4s(a, 1)?) | rd(v4s(a, 0)?))
}

fn crypto3_s4(a: &Args, f: Features, base: u32) -> R {
    crypto3(a, f, base)
}

fn crypto3_2d(a: &Args, base: u32) -> R {
    a.need_feat(Features::SHA3)?;
    a.exact(3)?;
    Ok(base | rm(v2d(a, 2)?) | rn(v2d(a, 1)?) | rd(v2d(a, 0)?))
}

fn sha512su0(a: &Args) -> R {
    a.need_feat(Features::SHA3)?;
    a.exact(2)?;
    Ok(0xcec08000 | rn(v2d(a, 1)?) | rd(v2d(a, 0)?))
}

fn sha_qsv(a: &Args, base: u32) -> R {
    a.need_feat(Features::SHA2)?;
    a.exact(3)?;
    let (sq, d) = vs(a, 0)?;
    let (ss, n) = vs(a, 1)?;
    if sq != 4 || ss != 2 {
        return Err(ERR_OPS.into());
    }
    Ok(base | rm(v4s(a, 2)?) | rn(n) | rd(d))
}

fn sha_qqv(a: &Args, f: Features, base: u32) -> R {
    a.need_feat(f)?;
    a.exact(3)?;
    let (s0, d) = vs(a, 0)?;
    let (s1, n) = vs(a, 1)?;
    if s0 != 4 || s1 != 4 {
        return Err(ERR_OPS.into());
    }
    Ok(base | rm(v4s(a, 2)?) | rn(n) | rd(d))
}

fn sha_qqv2d(a: &Args, base: u32) -> R {
    a.need_feat(Features::SHA3)?;
    a.exact(3)?;
    let (s0, d) = vs(a, 0)?;
    let (s1, n) = vs(a, 1)?;
    if s0 != 4 || s1 != 4 {
        return Err(ERR_OPS.into());
    }
    Ok(base | rm(v2d(a, 2)?) | rn(n) | rd(d))
}

fn sha1h(a: &Args) -> R {
    a.need_feat(Features::SHA2)?;
    a.exact(2)?;
    let (s0, d) = vs(a, 0)?;
    let (s1, n) = vs(a, 1)?;
    if s0 != 2 || s1 != 2 {
        return Err(ERR_OPS.into());
    }
    Ok(0x5e280800 | rn(n) | rd(d))
}

fn crypto4(a: &Args, base: u32) -> R {
    a.need_feat(Features::SHA3)?;
    a.exact(4)?;
    Ok(base | rm(v16b(a, 2)?) | (v16b(a, 3)? << 10) | rn(v16b(a, 1)?) | rd(v16b(a, 0)?))
}

fn xar(a: &Args) -> R {
    a.need_feat(Features::SHA3)?;
    a.exact(4)?;
    let imm = a.imm_in(3, 0, 63)? as u32;
    Ok(0xce800000 | rm(v2d(a, 2)?) | (imm << 10) | rn(v2d(a, 1)?) | rd(v2d(a, 0)?))
}

fn sm3_4(a: &Args, base: u32) -> R {
    a.need_feat(Features::SM4)?;
    a.exact(4)?;
    Ok(base | rm(v4s(a, 2)?) | (v4s(a, 3)? << 10) | rn(v4s(a, 1)?) | rd(v4s(a, 0)?))
}

fn sm3tt(a: &Args, base: u32) -> R {
    a.need_feat(Features::SM4)?;
    a.exact(3)?;
    let (m, arr, idx) = ve(a, 2)?;
    if arr != Arr::ES || idx > 3 {
        return Err(ERR_OPS.into());
    }
    Ok(base | rm(m) | (idx << 12) | rn(v4s(a, 1)?) | rd(v4s(a, 0)?))
}

// ---------------------------------------------------------------------------
// Dot product, RDM, FCMA, FHM, misc
// ---------------------------------------------------------------------------

fn dot(a: &Args, u: u32) -> R {
    a.need_feat(Features::DOTPROD)?;
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let q = (ad == Arr::S4) as u32;
    if !matches!(ad, Arr::S2 | Arr::S4) || an != if q == 1 { Arr::B16 } else { Arr::B8 } {
        return bad_arr();
    }
    if is_elem(a, 2) {
        let (m, arr, idx) = ve(a, 2)?;
        if arr != Arr::E4B {
            return bad_arr();
        }
        let ebits = elem_bits(Arr::ES, idx, m)?;
        return Ok(0x0f00e000 | (q << 30) | (u << 29) | (2 << 22) | ebits | rn(n) | rd(d));
    }
    let (m, am) = vv(a, 2)?;
    if am != an {
        return bad_arr();
    }
    Ok(0x0e809400 | (q << 30) | (u << 29) | rm(m) | rn(n) | rd(d))
}

/// `smmla`/`ummla`/`usmmla`/`bfmmla Vd.4S, Vn.<T>, Vm.<T>` (always 128-bit).
fn mmla(a: &Args, feat: Features, base: u32, arr: Arr) -> R {
    a.need_feat(feat)?;
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != Arr::S4 || an != arr || am != arr {
        return bad_arr();
    }
    Ok(base | rm(m) | rn(n) | rd(d))
}

/// A `Vm.2H[idx]` element operand: (register, index).
fn h2_elem(a: &Args, i: usize) -> Result<(u32, u32), String> {
    match a.ops.get(i) {
        Some(Operand::Vec {
            num,
            arr: Some(Arr::H2),
            lane: Some(l),
        }) => {
            let idx = (a.cx.ev)(l)?.v;
            if !(0..=3).contains(&idx) {
                return Err(range_err(0, 3));
            }
            Ok((*num as u32, idx as u32))
        }
        _ => Err(ERR_OPS.into()),
    }
}

fn bfdot(a: &Args) -> R {
    a.need_feat(Features::BF16)?;
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let q = (ad == Arr::S4) as u32;
    if !matches!(ad, Arr::S2 | Arr::S4) || an != if q == 1 { Arr::H8 } else { Arr::H4 } {
        return bad_arr();
    }
    if is_elem(a, 2) {
        let (m, idx) = h2_elem(a, 2)?;
        let ebits = elem_bits(Arr::ES, idx, m)?;
        return Ok(0x0f40f000 | (q << 30) | ebits | rn(n) | rd(d));
    }
    let (m, am) = vv(a, 2)?;
    if am != an {
        return bad_arr();
    }
    Ok(0x2e40fc00 | (q << 30) | rm(m) | rn(n) | rd(d))
}

/// `bfmlalb`/`bfmlalt Vd.4S, Vn.8H, Vm.8H` or `Vm.H[idx]`.
fn bfmlal(a: &Args, top: u32) -> R {
    a.need_feat(Features::BF16)?;
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != Arr::S4 || an != Arr::H8 {
        return bad_arr();
    }
    if is_elem(a, 2) {
        let (m, arr, idx) = ve(a, 2)?;
        if arr != Arr::EH {
            return bad_arr();
        }
        let ebits = elem_bits(Arr::EH, idx, m)?;
        return Ok(0x0fc0f000 | (top << 30) | ebits | rn(n) | rd(d));
    }
    let (m, am) = vv(a, 2)?;
    if am != Arr::H8 {
        return bad_arr();
    }
    Ok(0x2ec0fc00 | (top << 30) | rm(m) | rn(n) | rd(d))
}

/// `usdot Vd.<2S|4S>, Vn.<8B|16B>, Vm.<8B|16B>` or `Vm.4B[idx]` (FEAT_I8MM).
fn usdot(a: &Args, vec_base: u32, elem_base: u32) -> R {
    a.need_feat(Features::I8MM)?;
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let q = (ad == Arr::S4) as u32;
    if !matches!(ad, Arr::S2 | Arr::S4) || an != if q == 1 { Arr::B16 } else { Arr::B8 } {
        return bad_arr();
    }
    if is_elem(a, 2) {
        let (m, arr, idx) = ve(a, 2)?;
        if arr != Arr::E4B {
            return bad_arr();
        }
        let ebits = elem_bits(Arr::ES, idx, m)?;
        return Ok(elem_base | (q << 30) | ebits | rn(n) | rd(d));
    }
    if vec_base == 0 {
        return Err(ERR_OPS.into());
    }
    let (m, am) = vv(a, 2)?;
    if am != an {
        return bad_arr();
    }
    Ok(vec_base | (q << 30) | rm(m) | rn(n) | rd(d))
}

/// `sudot` has only the by-element form.
fn usdot_elem_only(a: &Args) -> R {
    usdot(a, 0, 0x0f00f000)
}

/// `bfcvtn Vd.4H, Vn.4S` and `bfcvtn2 Vd.8H, Vn.4S`.
fn bfcvtn(a: &Args) -> R {
    a.need_feat(Features::BF16)?;
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let q = (a.m == "bfcvtn2") as u32;
    if an != Arr::S4 || ad != if q == 1 { Arr::H8 } else { Arr::H4 } {
        return bad_arr();
    }
    Ok(0x0ea16800 | (q << 30) | rn(n) | rd(d))
}

/// Vector `frint32z`/`frint32x`/`frint64z`/`frint64x` (FEAT_FRINTTS).
fn frint_ts_vec(a: &Args) -> R {
    a.need_feat(Features::FRINTTS)?;
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an {
        return bad_arr();
    }
    let (q, sz) = match ad {
        Arr::S2 => (0, 0),
        Arr::S4 => (1, 0),
        Arr::D2 => (1, 1),
        _ => return bad_arr(),
    };
    let (u, op) = match a.m {
        "frint32z" => (0, 0x0000),
        "frint32x" => (1, 0x0000),
        "frint64z" => (0, 0x1000),
        _ => (1, 0x1000),
    };
    Ok(0x0e21e800 | (q << 30) | (u << 29) | (sz << 22) | op | rn(n) | rd(d))
}

fn rdm_vec(a: &Args, base: u32) -> R {
    a.need_feat(Features::RDM)?;
    if is_elem(a, 2) {
        return by_element_inner(a.m, a);
    }
    if is_fpr(a, 0) {
        a.exact(3)?;
        let (sd, d) = vs(a, 0)?;
        let (sn, n) = vs(a, 1)?;
        let (sm, m) = vs(a, 2)?;
        if sd != sn || sd != sm || !(sd == 1 || sd == 2) {
            return Err(ERR_OPS.into());
        }
        let opc = if base & 0x800 != 0 { 0b10001 } else { 0b10000 };
        return Ok(0x7e008400 | (sd << 22) | rm(m) | ((opc & 1) << 11) | rn(n) | rd(d));
    }
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != an || ad != am {
        return bad_arr();
    }
    let (q, size) = q_size(ad)?;
    if !(size == 1 || size == 2) {
        return bad_arr();
    }
    Ok(base | (q << 30) | (size << 22) | rm(m) | rn(n) | rd(d))
}

fn fcmla(a: &Args) -> R {
    a.need_feat(Features::FCMA)?;
    a.exact(4)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an {
        return bad_arr();
    }
    let rot = match a.imm(3)? {
        0 => 0,
        90 => 1,
        180 => 2,
        270 => 3,
        _ => return Err("rotation must be 0, 90, 180 or 270".into()),
    };
    let (q, size) = q_size(ad)?;
    if is_elem(a, 2) {
        let (m, arr, idx) = ve(a, 2)?;
        let ebits = match (ad, arr) {
            (Arr::H4 | Arr::H8, Arr::EH) => {
                a.need_feat(Features::FP16)?;
                if idx > 3 {
                    return Err(range_err(0, 3));
                }
                ((idx & 1) << 21) | ((idx >> 1) << 11) | (m << 16)
            }
            (Arr::S4, Arr::ES) => {
                if idx > 1 {
                    return Err(range_err(0, 1));
                }
                (m << 16) | (idx << 11)
            }
            _ => return bad_arr(),
        };
        return Ok(0x2f000000
            | (q << 30)
            | (size << 22)
            | ebits
            | (rot << 13)
            | (1 << 12)
            | rn(n)
            | rd(d));
    }
    let (m, am) = vv(a, 2)?;
    if am != ad || size == 0 {
        return bad_arr();
    }
    if ad == Arr::D1 {
        return bad_arr();
    }
    if matches!(ad, Arr::H4 | Arr::H8) {
        a.need_feat(Features::FP16)?;
    }
    Ok(0x2e00c400 | (q << 30) | (size << 22) | rm(m) | (rot << 11) | rn(n) | rd(d))
}

fn fcadd(a: &Args) -> R {
    a.need_feat(Features::FCMA)?;
    a.exact(4)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (m, am) = vv(a, 2)?;
    if ad != an || ad != am {
        return bad_arr();
    }
    let rot = match a.imm(3)? {
        90 => 0,
        270 => 1,
        _ => return Err("rotation must be 90 or 270".into()),
    };
    let (q, size) = q_size(ad)?;
    if size == 0 || ad == Arr::D1 {
        return bad_arr();
    }
    if matches!(ad, Arr::H4 | Arr::H8) {
        a.need_feat(Features::FP16)?;
    }
    Ok(0x2e00e400 | (q << 30) | (size << 22) | rm(m) | (rot << 12) | rn(n) | rd(d))
}

fn fhm(a: &Args, u: u32, opc_elem: u32, _opc_vec: u32) -> R {
    a.need_feat(Features::FP16FML)?;
    a.exact(3)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    let (q, wide) = match (ad, an) {
        (Arr::S2, Arr::H2) => (0, false),
        (Arr::S4, Arr::H4) => (1, true),
        _ => return bad_arr(),
    };
    let _ = wide;
    if is_elem(a, 2) {
        let (m, arr, idx) = ve(a, 2)?;
        if arr != Arr::EH {
            return bad_arr();
        }
        let ebits = elem_bits(arr, idx, m)?;
        return Ok(0x0f800000 | (q << 30) | (u << 29) | ebits | (opc_elem << 12) | rn(n) | rd(d));
    }
    let (m, am) = vv(a, 2)?;
    if am != an {
        return bad_arr();
    }
    // fmlal/fmlsl vector: sz bit 22 = (fmlsl), U for the "2" forms.
    let sub = (opc_elem >> 2) & 1;
    let hi = (opc_elem >> 3) & 1;
    Ok((0x0e20ec00 - (hi << 13)) | (q << 30) | (hi << 29) | (sub << 23) | rm(m) | rn(n) | rd(d))
}

fn frecpx(a: &Args) -> R {
    a.exact(2)?;
    let (sd, d) = vs(a, 0)?;
    let (sn, n) = vs(a, 1)?;
    if sd != sn {
        return Err(ERR_OPS.into());
    }
    match sd {
        1 => {
            a.need_feat(Features::FP16)?;
            Ok(0x5ef9f800 | rn(n) | rd(d))
        }
        2 | 3 => Ok(0x5ea1f800 | ((sd & 1) << 22) | rn(n) | rd(d)),
        _ => Err(ERR_OPS.into()),
    }
}

/// urecpe/ursqrte (single-precision integer reciprocal estimates).
fn two_misc_s(a: &Args, u: u32, opc: u32, abit: u32) -> R {
    a.exact(2)?;
    let (d, ad) = vv(a, 0)?;
    let (n, an) = vv(a, 1)?;
    if ad != an || !matches!(ad, Arr::S2 | Arr::S4) {
        return bad_arr();
    }
    let (q, _) = q_size(ad)?;
    Ok(0x0ea00800 | (q << 30) | (u << 29) | (abit << 23) | (opc << 12) | rn(n) | rd(d))
}

#[allow(dead_code)]
fn unused(a: &Args) -> bool {
    let _ = _imm5;
    is_vec(a, 0)
}

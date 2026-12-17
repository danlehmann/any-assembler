//! Integer data-processing, branches and PC-relative instructions.

use super::{Args, ERR_OPS, R, cond_code, logical_imm, ra, range_err, rd, rm, rn};
use crate::aarch64::features::Features;
use crate::aarch64::parser::{ExtKind, Gpr, Operand};

pub fn encode(m: &str, a: &Args) -> Option<R> {
    // Vector and scalar FP/SIMD operands belong to the FP and SIMD encoders.
    if a.ops.iter().any(|o| {
        matches!(
            o,
            Operand::Vec { .. } | Operand::VList { .. } | Operand::Fpr { .. }
        )
    }) {
        return None;
    }
    Some(match m {
        "add" => addsub(a, 0, false, false, false),
        "adds" => addsub(a, 0, true, false, false),
        "sub" => addsub(a, 1, false, false, false),
        "subs" => addsub(a, 1, true, false, false),
        "cmn" => addsub(a, 0, true, true, false),
        "cmp" => addsub(a, 1, true, true, false),
        "neg" => addsub(a, 1, false, false, true),
        "negs" => addsub(a, 1, true, false, true),
        "and" => logical(a, 0, false),
        "orr" => logical(a, 1, false),
        "eor" => logical(a, 2, false),
        "ands" => logical(a, 3, false),
        "bic" => logical(a, 0, true),
        "orn" => logical(a, 1, true),
        "eon" => logical(a, 2, true),
        "bics" => logical(a, 3, true),
        "tst" => tst(a),
        "mvn" => mvn(a),
        "mov" => mov(a),
        "movz" => movwide(a, 2),
        "movn" => movwide(a, 0),
        "movk" => movwide(a, 3),
        "adr" => adr(a, false),
        "adrp" => adr(a, true),
        "sbfm" => bfm_raw(a, 0),
        "bfm" => bfm_raw(a, 1),
        "ubfm" => bfm_raw(a, 2),
        "sbfx" => bf_extract(a, 0),
        "ubfx" => bf_extract(a, 2),
        "bfxil" => bf_extract(a, 1),
        "sbfiz" => bf_insert(a, 0),
        "ubfiz" => bf_insert(a, 2),
        "bfi" => bf_insert(a, 1),
        "bfc" => bfc(a),
        "lsl" | "lsr" | "asr" | "ror" => shift(a, m),
        "lslv" | "lsrv" | "asrv" | "rorv" => dp2(a, shift_op(&m[..3])),
        "sxtb" | "sxth" | "sxtw" | "uxtb" | "uxth" | "uxtw" => extend(a, m),
        "extr" => extr(a),
        "csel" => condsel(a, 0, 0),
        "csinc" => condsel(a, 0, 1),
        "csinv" => condsel(a, 1, 0),
        "csneg" => condsel(a, 1, 1),
        "cset" => cset(a, 0, 1),
        "csetm" => cset(a, 1, 0),
        "cinc" => cinc(a, 0, 1),
        "cinv" => cinc(a, 1, 0),
        "cneg" => cinc(a, 1, 1),
        "ccmp" => ccmp(a, 1),
        "ccmn" => ccmp(a, 0),
        "adc" => adc(a, 0, 0),
        "adcs" => adc(a, 0, 1),
        "sbc" => adc(a, 1, 0),
        "sbcs" => adc(a, 1, 1),
        "ngc" => ngc(a, 0),
        "ngcs" => ngc(a, 1),
        "udiv" => dp2(a, 0b000010),
        "sdiv" => dp2(a, 0b000011),
        "rbit" => dp1(a, 0, 0),
        "rev16" => dp1(a, 1, 1),
        "rev" => rev(a),
        "rev32" => rev32(a),
        "rev64" => rev(a),
        "clz" => dp1(a, 4, 4),
        "cls" => dp1(a, 5, 5),
        "madd" => dp3(a, 0x1b000000, false),
        "msub" => dp3(a, 0x1b008000, false),
        "mul" => mul_alias(a, 0x1b000000),
        "mneg" => mul_alias(a, 0x1b008000),
        "smaddl" => dp3_long(a, 0x9b200000, false),
        "smsubl" => dp3_long(a, 0x9b208000, false),
        "umaddl" => dp3_long(a, 0x9ba00000, false),
        "umsubl" => dp3_long(a, 0x9ba08000, false),
        "smull" => dp3_long(a, 0x9b200000, true),
        "smnegl" => dp3_long(a, 0x9b208000, true),
        "umull" => dp3_long(a, 0x9ba00000, true),
        "umnegl" => dp3_long(a, 0x9ba08000, true),
        "smulh" => mulh(a, 0x9b407c00),
        "umulh" => mulh(a, 0x9bc07c00),
        "crc32b" | "crc32h" | "crc32w" | "crc32x" | "crc32cb" | "crc32ch" | "crc32cw"
        | "crc32cx" => crc32(a, m),
        "b" => uncond(a, 0x14000000),
        "bl" => uncond(a, 0x94000000),
        "br" => reg_branch(a, 0xd61f0000),
        "blr" => reg_branch(a, 0xd63f0000),
        "ret" => ret(a),
        "eret" => no_ops(a, 0xd69f03e0),
        "drps" => no_ops(a, 0xd6bf03e0),
        "cbz" => cbz(a, 0x34000000),
        "cbnz" => cbz(a, 0x35000000),
        "tbz" => tbz(a, 0x36000000),
        "tbnz" => tbz(a, 0x37000000),
        _ if m.starts_with("b.") => bcond(a, &m[2..], false),
        _ if m.starts_with("bc.") => bcond(a, &m[3..], true),
        _ if m.len() == 3 && m.starts_with('b') && cond_code(&m[1..]).is_some() => {
            bcond(a, &m[1..], false)
        }
        _ => return None,
    })
}

fn no_ops(a: &Args, word: u32) -> R {
    a.exact(0)?;
    Ok(word)
}

fn sf(g: Gpr) -> u32 {
    (!g.wide) as u32
}

/// Registers `a` and `b` must have the same width.
fn same_width(a: Gpr, b: Gpr) -> Result<(), String> {
    if a.wide != b.wide {
        Err("mismatched register widths".into())
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// add / sub
// ---------------------------------------------------------------------------

fn addsub(a: &Args, sub: u32, s: bool, cmp: bool, neg: bool) -> R {
    let o = (cmp || neg) as usize;
    a.between(3 - o, 4 - o)?;
    let rn_g;
    let rd_g;
    if cmp {
        rn_g = a.gpr(0)?;
        rd_g = Gpr {
            num: 31,
            wide: rn_g.wide,
            sp: false,
            zr: true,
        };
    } else if neg {
        if a.is_expr(1) {
            return Err(ERR_OPS.into());
        }
        let d = a.reg_zr(0)?;
        rd_g = d;
        rn_g = Gpr {
            num: 31,
            wide: d.wide,
            sp: false,
            zr: true,
        };
    } else {
        rd_g = if s { a.reg_zr(0)? } else { a.gpr(0)? };
        rn_g = a.gpr(1)?;
    }
    same_width(rd_g, rn_g)?;
    addsub_core(a, sub, s, rd_g, rn_g, 2 - o)
}

fn addsub_core(a: &Args, mut sub: u32, s: bool, rd_g: Gpr, rn_g: Gpr, op2: usize) -> R {
    let sfb = sf(rn_g) << 31;
    let sbit = (s as u32) << 29;
    let modifier = a.ops.get(op2 + 1);
    if a.is_expr(op2) {
        // Immediate: Rd and Rn are SP-capable, not the zero register.
        if rn_g.zr || (rd_g.zr && !s) {
            return Err(ERR_OPS.into());
        }
        let (mut sh, explicit) = match modifier {
            None => (0u32, false),
            Some(Operand::Shift(ExtKind::Lsl, Some(e))) => {
                let v = (a.cx.ev)(e)?.v;
                match v {
                    0 => (0, true),
                    12 => (1, true),
                    _ => return Err("expected 'lsl' with immediate #0 or #12".into()),
                }
            }
            _ => return Err("expected 'lsl' with immediate #0 or #12".into()),
        };
        let val = a.val_fixup(op2)?;
        if val.sym && (val.v < 0 || (!explicit && val.v > 0xfff)) {
            return Err(
                "expected an absolute expression (a difference of labels must fit 12 bits)".into(),
            );
        }
        let mut imm = val.v;
        if let Some(r) = &val.reloc {
            if r != "lo12" || explicit || sub != 0 || s {
                return Err(format!("unsupported relocation specifier `:{r}:` here"));
            }
            imm &= 0xfff;
        } else if explicit {
            if (-0xfff..0).contains(&imm) {
                imm = -imm;
                sub ^= 1;
            } else if !(0..=0xfff).contains(&imm) {
                return Err(range_err(0, 4095));
            }
        } else {
            let fit = |v: i128| -> Option<(i128, u32)> {
                if (0..=0xfff).contains(&v) {
                    Some((v, 0))
                } else if v > 0 && v & 0xfff == 0 && (v >> 12) <= 0xfff {
                    Some((v >> 12, 1))
                } else {
                    None
                }
            };
            if let Some((v, h)) = fit(imm) {
                imm = v;
                sh = h;
            } else if let Some((v, h)) = fit(-imm).filter(|_| imm < 0) {
                imm = v;
                sh = h;
                sub ^= 1;
            } else {
                return Err(
                    "immediate must be an integer in range [0, 4095] or a multiple of 4096 in range [0, 16773120]"
                        .into(),
                );
            }
        }
        return Ok(0x11000000
            | sfb
            | (sub << 30)
            | sbit
            | (sh << 22)
            | ((imm as u32) << 10)
            | rn(rn_g.num as u32)
            | rd(rd_g.num as u32));
    }
    let rm_g = a.reg_zr(op2)?;
    let has_sp = rd_g.sp || rn_g.sp;
    let ext = match modifier {
        Some(Operand::Shift(k, amt)) => Some((*k, amt.clone())),
        Some(_) => return Err(ERR_OPS.into()),
        None => None,
    };
    let is_ext = match &ext {
        // LLVM reads `adds x0, x1, w2, lsl #n` as an extended register (`uxtw`).
        Some((k, _)) => {
            // With SP only `lsl` and the extends exist (a shift would encode register 31 as
            // the zero register).
            k.is_extend() || has_sp || (*k == ExtKind::Lsl && s && !rn_g.wide && rm_g.wide)
        }
        None => has_sp,
    };
    if is_ext {
        if rn_g.zr || (rd_g.zr && !s) {
            return Err(ERR_OPS.into());
        }
        let explicit = ext.is_some();
        let (kind, amt) = match ext {
            Some((k, amt)) => (k, amt),
            None => (ExtKind::Lsl, None),
        };
        if kind == ExtKind::Lsl && amt.is_none() && explicit {
            return Err("expected #imm after shift specifier".into());
        }
        let opt = if kind == ExtKind::Lsl {
            // `adds x0, x1, w2, lsl #n` is `uxtw` (an explicit `lsl` only).
            if rn_g.wide || (explicit && s && rm_g.wide) {
                2
            } else {
                3
            }
        } else if matches!(
            kind,
            ExtKind::Lsr | ExtKind::Asr | ExtKind::Ror | ExtKind::Msl
        ) {
            return Err(
                "expected 'sxtx' 'uxtx' or 'lsl' with optional integer in range [0, 4]".into(),
            );
        } else {
            kind.option()
        };
        let amount = match &amt {
            Some(e) => {
                let v = (a.cx.ev)(e)?.v;
                if !(0..=4).contains(&v) {
                    return Err(range_err(0, 4));
                }
                v as u32
            }
            None => 0,
        };
        // With a W destination the index is always a W register, also for the
        // `uxtx`/`sxtx` extends (LLVM encodes those).
        let x_type = opt & 3 == 3;
        if rn_g.wide {
            if !rm_g.wide {
                return Err("expected a 32-bit register for this extend".into());
            }
        } else if x_type && rm_g.wide && !(s && explicit) {
            // The flag-setting forms take a W index with `uxtx`/`sxtx` too.
            return Err("expected a 64-bit register for this extend".into());
        } else if !x_type && !rm_g.wide {
            return Err("expected a 32-bit register for this extend".into());
        }
        return Ok(0x0b200000
            | sfb
            | (sub << 30)
            | sbit
            | rm(rm_g.num as u32)
            | (opt << 13)
            | (amount << 10)
            | rn(rn_g.num as u32)
            | rd(rd_g.num as u32));
    }
    same_width(rm_g, rn_g)?;
    let (st, amt) = shift_parts(a, ext.as_ref().map(|(k, e)| (*k, e.as_ref())), rn_g, false)?;
    Ok(0x0b000000
        | sfb
        | (sub << 30)
        | sbit
        | (st << 22)
        | rm(rm_g.num as u32)
        | (amt << 10)
        | rn(rn_g.num as u32)
        | rd(rd_g.num as u32))
}

/// Shift type and amount of a shifted-register operand.
fn shift_parts(
    a: &Args,
    m: Option<(ExtKind, Option<&crate::aarch64::parser::Expr>)>,
    reg: Gpr,
    allow_ror: bool,
) -> Result<(u32, u32), String> {
    let Some((kind, amt)) = m else {
        return Ok((0, 0));
    };
    let st = match kind {
        ExtKind::Lsl => 0,
        ExtKind::Lsr => 1,
        ExtKind::Asr => 2,
        ExtKind::Ror if allow_ror => 3,
        _ => {
            return Err(if allow_ror {
                "expected shift operator 'lsl', 'lsr', 'asr' or 'ror'".to_string()
            } else {
                "expected shift operator 'lsl', 'lsr' or 'asr'".to_string()
            });
        }
    };
    let max = if reg.wide { 31 } else { 63 };
    let amount = match amt {
        Some(e) => {
            let v = (a.cx.ev)(e)?.v;
            if !(0..=max).contains(&v) {
                return Err(range_err(0, max));
            }
            v as u32
        }
        None => return Err("expected #imm after shift specifier".into()),
    };
    Ok((st, amount))
}

// ---------------------------------------------------------------------------
// Logical
// ---------------------------------------------------------------------------

fn logical(a: &Args, opc: u32, invert: bool) -> R {
    a.between(3, 4)?;
    let rn_g = a.reg_zr(1)?;
    logical_core(a, opc, invert, a.gpr(0)?, rn_g, 2)
}

fn logical_core(a: &Args, opc: u32, invert: bool, rd_g: Gpr, rn_g: Gpr, op2: usize) -> R {
    same_width(rd_g, rn_g)?;
    let sfb = sf(rn_g) << 31;
    if a.is_expr(op2) {
        if a.ops.len() > op2 + 1 {
            return Err(ERR_OPS.into());
        }
        let rd_g = if opc == 3 { a.reg_zr(0)? } else { a.reg_sp(0)? };
        same_width(rd_g, rn_g)?;
        let v = a.imm(op2)?;
        let size = if rn_g.wide { 32 } else { 64 };
        if !(-(1i128 << 63)..(1i128 << 64)).contains(&v) || (size == 32 && !fits_w(v)) {
            return Err("immediate out of range".into());
        }
        let mut val = v as u64;
        if invert {
            val = !val;
        }
        let (n, immr, imms) = logical_imm(val, size).ok_or("invalid logical immediate")?;
        return Ok(0x12000000
            | sfb
            | (opc << 29)
            | (n << 22)
            | (immr << 16)
            | (imms << 10)
            | rn(rn_g.num as u32)
            | rd(rd_g.num as u32));
    }
    let rd_g = a.reg_zr_of(rd_g)?;
    let rm_g = a.reg_zr(op2)?;
    same_width(rm_g, rn_g)?;
    let m = match a.ops.get(op2 + 1) {
        Some(Operand::Shift(k, e)) => Some((*k, e.as_ref())),
        Some(_) => return Err(ERR_OPS.into()),
        None => None,
    };
    let (st, amt) = shift_parts(a, m, rn_g, true)?;
    Ok(0x0a000000
        | sfb
        | (opc << 29)
        | (st << 22)
        | ((invert as u32) << 21)
        | rm(rm_g.num as u32)
        | (amt << 10)
        | rn(rn_g.num as u32)
        | rd(rd_g.num as u32))
}

impl Args<'_> {
    fn reg_zr_of(&self, g: Gpr) -> Result<Gpr, String> {
        if g.sp {
            return Err("`sp` is not allowed here".into());
        }
        Ok(g)
    }
}

fn zr_like(g: Gpr) -> Gpr {
    Gpr {
        num: 31,
        wide: g.wide,
        sp: false,
        zr: true,
    }
}

fn tst(a: &Args) -> R {
    a.between(2, 3)?;
    let rn_g = a.reg_zr(0)?;
    if a.is_expr(1) {
        if a.len() > 2 {
            return Err(ERR_OPS.into());
        }
        let z = zr_like(rn_g);
        // Immediate form: the destination is the zero register.
        let v = a.imm(1)?;
        let size = if rn_g.wide { 32 } else { 64 };
        if !(-(1i128 << 63)..(1i128 << 64)).contains(&v) || (size == 32 && !fits_w(v)) {
            return Err("immediate out of range".into());
        }
        let (n, immr, imms) = logical_imm(v as u64, size).ok_or("invalid logical immediate")?;
        return Ok(0x12000000
            | (sf(rn_g) << 31)
            | (3 << 29)
            | (n << 22)
            | (immr << 16)
            | (imms << 10)
            | rn(rn_g.num as u32)
            | rd(z.num as u32));
    }
    logical_core(a, 3, false, zr_like(rn_g), rn_g, 1)
}

fn mvn(a: &Args) -> R {
    a.between(2, 3)?;
    if a.is_expr(1) {
        return Err(ERR_OPS.into());
    }
    let d = a.reg_zr(0)?;
    logical_core(a, 1, true, d, zr_like(d), 1)
}

// ---------------------------------------------------------------------------
// mov and move-wide
// ---------------------------------------------------------------------------

fn mov(a: &Args) -> R {
    a.exact(2)?;
    if a.is_gpr(1) {
        let d = a.gpr(0)?;
        let s = a.gpr(1)?;
        same_width(d, s)?;
        if d.sp || s.sp {
            let d = a.reg_sp(0)?;
            let s = a.reg_sp(1)?;
            return Ok(0x11000000 | (sf(d) << 31) | rn(s.num as u32) | rd(d.num as u32));
        }
        return Ok(0x2a0003e0 | (sf(d) << 31) | rm(s.num as u32) | rd(d.num as u32));
    }
    if matches!(a.ops.get(1), Some(Operand::Expr(_))) {
        let d = a.gpr(0)?;
        let val = a.val_sym(1)?;
        if val.reloc.is_some() {
            return Err("relocation specifiers are not allowed in `mov`".into());
        }
        if val.sym && (d.sp || !(-0xffff..=0xffff).contains(&val.v)) {
            return Err(
                "expected an absolute expression (a label difference must fit 16 bits)".into(),
            );
        }
        return mov_imm(d, val.v);
    }
    // Vector/FP forms are handled by the SIMD encoders.
    Err(ERR_OPS.into())
}

/// A 32-bit register takes a value whose upper half is all zeros or all ones.
fn fits_w(v: i128) -> bool {
    let top = (v as u64) >> 32;
    top == 0 || top == 0xffff_ffff
}

/// `mov Rd, #imm`: movz, movn or orr (bitmask immediate), in that order.
pub fn mov_imm(d: Gpr, v: i128) -> R {
    let size = if d.wide { 32 } else { 64 };
    if !(-(1i128 << 64) + 1..(1i128 << 64)).contains(&v) {
        return Err("immediate out of range".into());
    }
    let mask = if d.wide { 0xffff_ffffu64 } else { u64::MAX };
    let value = (v as u64) & mask;
    let sfb = sf(d) << 31;
    let chunk = |val: u64| -> Option<(u32, u32)> {
        let mut sh = 0;
        while sh < size {
            if val & !(0xffffu64 << sh) == 0 && (val != 0 || sh == 0) {
                return Some((((val >> sh) & 0xffff) as u32, sh / 16));
            }
            sh += 16;
        }
        None
    };
    if !d.sp {
        if let Some((imm, hw)) = chunk(value) {
            return Ok(0x52800000 | sfb | (hw << 21) | (imm << 5) | d.num as u32);
        }
        // MOVZ takes precedence over MOVN even for chunks above bit 31.
        let movz_any = (0..4).any(|s| value & !(0xffffu64 << (s * 16)) == 0);
        if !movz_any && let Some((imm, hw)) = chunk(!value & mask) {
            return Ok(0x12800000 | sfb | (hw << 21) | (imm << 5) | d.num as u32);
        }
    }
    if (size == 64 || fits_w(v))
        && let Some((n, immr, imms)) = logical_imm(value, size)
    {
        return Ok(0x32000000
            | sfb
            | (n << 22)
            | (immr << 16)
            | (imms << 10)
            | (31 << 5)
            | d.num as u32);
    }
    Err("immediate cannot be encoded by `mov` (use a movz/movk sequence)".into())
}

fn movwide(a: &Args, opc: u32) -> R {
    a.between(2, 3)?;
    let d = a.reg_zr(0)?;
    let sfb = sf(d) << 31;
    let val = a.val(1)?;
    let max_shift = if d.wide { 16 } else { 48 };
    let explicit = match a.ops.get(2) {
        None => None,
        Some(Operand::Shift(ExtKind::Lsl, Some(e))) => {
            let v = (a.cx.ev)(e)?.v;
            if v % 16 != 0 || !(0..=max_shift).contains(&v) {
                return Err(if d.wide {
                    "expected 'lsl' with immediate #0 or #16".into()
                } else {
                    "expected 'lsl' with immediate #0, #16, #32 or #48".to_string()
                });
            }
            Some(v as u32)
        }
        Some(_) => return Err("expected 'lsl' with an immediate shift amount".into()),
    };
    let mut opc = opc;
    let (imm, shift) = match &val.reloc {
        None => {
            if !(0..=0xffff).contains(&val.v) {
                return Err(range_err(0, 65535));
            }
            (val.v as u32, explicit.unwrap_or(0))
        }
        Some(r) => {
            let (g, signed, nc) = parse_abs_g(r)?;
            let shift = 16 * g;
            if explicit.is_some_and(|s| s != shift) {
                return Err("shift does not match the relocation specifier".into());
            }
            if shift > max_shift as u32 {
                return Err(format!(
                    "relocation `:{r}:` is invalid for this register width"
                ));
            }
            if signed {
                if opc == 3 {
                    return Err(format!("`:{r}:` is not valid for movk"));
                }
                let lim = 1i128 << (shift + 16);
                if val.v < -lim || val.v >= lim {
                    return Err(format!("relocation `:{r}:` out of range"));
                }
                if val.v < 0 {
                    opc = 0;
                    (((!val.v >> shift) & 0xffff) as u32, shift)
                } else {
                    opc = 2;
                    (((val.v >> shift) & 0xffff) as u32, shift)
                }
            } else {
                if !nc && g < 3 && (val.v < 0 || val.v >= (1i128 << (shift + 16))) {
                    return Err(format!("relocation `:{r}:` out of range"));
                }
                if val.v < -(1i128 << 63) || val.v >= (1i128 << 64) {
                    return Err(format!("relocation `:{r}:` out of range"));
                }
                (((val.v >> shift) & 0xffff) as u32, shift)
            }
        }
    };
    Ok(0x12800000 | sfb | (opc << 29) | ((shift / 16) << 21) | (imm << 5) | d.num as u32)
}

/// `abs_g0`, `abs_g1_nc`, `abs_g2_s`... -> (group, signed, no-check).
fn parse_abs_g(r: &str) -> Result<(u32, bool, bool), String> {
    let rest = r
        .strip_prefix("abs_g")
        .ok_or_else(|| format!("unsupported relocation specifier `:{r}:`"))?;
    let g = rest
        .as_bytes()
        .first()
        .and_then(|c| (*c as char).to_digit(10));
    let (Some(g), true) = (g, !rest.is_empty()) else {
        return Err(format!("unsupported relocation specifier `:{r}:`"));
    };
    if g > 3 {
        return Err(format!("unsupported relocation specifier `:{r}:`"));
    }
    match &rest[1..] {
        "" => Ok((g, false, false)),
        "_nc" => Ok((g, false, true)),
        "_s" => Ok((g, true, false)),
        _ => Err(format!("unsupported relocation specifier `:{r}:`")),
    }
}

// ---------------------------------------------------------------------------
// PC-relative
// ---------------------------------------------------------------------------

fn adr(a: &Args, page: bool) -> R {
    a.exact(2)?;
    let d = a.x_zr(0)?;
    let e = a.expr(1)?;
    let val = a.val_pc(1)?;
    if let Some(r) = &val.reloc {
        return Err(format!(
            "unsupported relocation specifier `:{r}:` in adr/adrp"
        ));
    }
    let imm: i128;
    if page {
        if e.is_constant() {
            if val.v % 4096 != 0 {
                return Err("expected label or encodable integer pc offset".into());
            }
            imm = val.v >> 12;
        } else {
            // Page numbers are 52 bits and wrap.
            let pages = ((val.v as u64) >> 12).wrapping_sub(a.cx.pc >> 12);
            imm = (((pages << 12) as i64) >> 12) as i128;
        }
        if !(-(1 << 20)..(1 << 20)).contains(&imm) {
            return Err("fixup value out of range".into());
        }
    } else {
        imm = if e.is_constant() {
            val.v
        } else {
            (val.v - a.cx.pc as i128) as i64 as i128
        };
        if !(-(1 << 20)..(1 << 20)).contains(&imm) {
            return Err("fixup value out of range".into());
        }
    }
    let imm = (imm as u32) & 0x1f_ffff;
    Ok(((page as u32) << 31) | ((imm & 3) << 29) | 0x10000000 | ((imm >> 2) << 5) | d)
}

// ---------------------------------------------------------------------------
// Bitfield and shifts
// ---------------------------------------------------------------------------

fn bf_word(sfb: u32, opc: u32, immr: u32, imms: u32, rn_n: u32, rd_n: u32) -> u32 {
    0x13000000
        | (sfb << 31)
        | (opc << 29)
        | (sfb << 22)
        | (immr << 16)
        | (imms << 10)
        | rn(rn_n)
        | rd_n
}

fn bfm_raw(a: &Args, opc: u32) -> R {
    a.exact(4)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    same_width(d, n)?;
    let max = if d.wide { 31 } else { 63 };
    let immr = a.imm_in(2, 0, max)? as u32;
    let imms = a.imm_in(3, 0, max)? as u32;
    Ok(bf_word(sf(d), opc, immr, imms, n.num as u32, d.num as u32))
}

fn bf_extract(a: &Args, opc: u32) -> R {
    a.exact(4)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    same_width(d, n)?;
    let size = if d.wide { 32 } else { 64 };
    let lsb = a.imm_in(2, 0, size - 1)? as u32;
    let width = a.imm_in(3, 1, size - lsb as i128)? as u32;
    Ok(bf_word(
        sf(d),
        opc,
        lsb,
        lsb + width - 1,
        n.num as u32,
        d.num as u32,
    ))
}

fn bf_insert(a: &Args, opc: u32) -> R {
    a.exact(4)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    same_width(d, n)?;
    let size = if d.wide { 32 } else { 64 };
    let lsb = a.imm_in(2, 0, size - 1)? as u32;
    let width = a.imm_in(3, 1, size - lsb as i128)? as u32;
    Ok(bf_word(
        sf(d),
        opc,
        (size as u32 - lsb) % size as u32,
        width - 1,
        n.num as u32,
        d.num as u32,
    ))
}

fn bfc(a: &Args) -> R {
    a.exact(3)?;
    let d = a.reg_zr(0)?;
    let size = if d.wide { 32 } else { 64 };
    let lsb = a.imm_in(1, 0, size - 1)? as u32;
    let width = a.imm_in(2, 1, size - lsb as i128)? as u32;
    Ok(bf_word(
        sf(d),
        1,
        (size as u32 - lsb) % size as u32,
        width - 1,
        31,
        d.num as u32,
    ))
}

fn shift_op(name: &str) -> u32 {
    match name {
        "lsl" => 0b001000,
        "lsr" => 0b001001,
        "asr" => 0b001010,
        _ => 0b001011,
    }
}

fn shift(a: &Args, m: &str) -> R {
    a.exact(3)?;
    if a.is_gpr(2) {
        return dp2(a, shift_op(m));
    }
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    same_width(d, n)?;
    let size = if d.wide { 32u32 } else { 64 };
    let sh = a.imm_in(2, 0, size as i128 - 1)? as u32;
    let (n_, d_) = (n.num as u32, d.num as u32);
    Ok(match m {
        "lsl" => bf_word(sf(d), 2, (size - sh) % size, size - 1 - sh, n_, d_),
        "lsr" => bf_word(sf(d), 2, sh, size - 1, n_, d_),
        "asr" => bf_word(sf(d), 0, sh, size - 1, n_, d_),
        _ => {
            // ror #imm = extr Rd, Rn, Rn, #imm
            0x13800000 | (sf(d) << 31) | (sf(d) << 22) | rm(n_) | (sh << 10) | rn(n_) | d_
        }
    })
}

fn extend(a: &Args, m: &str) -> R {
    a.exact(2)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    let signed = m.starts_with('s');
    // `sxt*`/`uxtw` accept an X source for an X destination (only the low
    // bits are used); `uxtb`/`uxth` always take a W source.
    let src_ok = n.wide || (!d.wide && m != "uxtb" && m != "uxth");
    if !src_ok || (m == "uxtw" || m == "sxtw") && d.wide {
        return Err(ERR_OPS.into());
    }
    let imms = match &m[3..] {
        "b" => 7,
        "h" => 15,
        _ => 31,
    };
    let sf_bit = if signed || m == "uxtw" { sf(d) } else { 0 };
    Ok(bf_word(
        sf_bit,
        if signed { 0 } else { 2 },
        0,
        imms,
        n.num as u32,
        d.num as u32,
    ))
}

fn extr(a: &Args) -> R {
    a.exact(4)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    let m = a.reg_zr(2)?;
    same_width(d, n)?;
    same_width(d, m)?;
    let max = if d.wide { 31 } else { 63 };
    let lsb = a.imm_in(3, 0, max)? as u32;
    Ok(0x13800000
        | (sf(d) << 31)
        | (sf(d) << 22)
        | rm(m.num as u32)
        | (lsb << 10)
        | rn(n.num as u32)
        | d.num as u32)
}

// ---------------------------------------------------------------------------
// Conditional select / compare, add-with-carry
// ---------------------------------------------------------------------------

fn condsel(a: &Args, op: u32, o2: u32) -> R {
    a.exact(4)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    let m = a.reg_zr(2)?;
    same_width(d, n)?;
    same_width(d, m)?;
    let c = a.cond(3)?;
    Ok(0x1a800000
        | (sf(d) << 31)
        | (op << 30)
        | rm(m.num as u32)
        | (c << 12)
        | (o2 << 10)
        | rn(n.num as u32)
        | d.num as u32)
}

fn inv_cond(a: &Args, i: usize) -> Result<u32, String> {
    let c = a.cond(i)?;
    if c >= 14 {
        return Err("condition codes AL and NV are not allowed here".into());
    }
    Ok(c ^ 1)
}

fn cset(a: &Args, op: u32, o2: u32) -> R {
    a.exact(2)?;
    let d = a.reg_zr(0)?;
    let c = inv_cond(a, 1)?;
    Ok(0x1a800000
        | (sf(d) << 31)
        | (op << 30)
        | rm(31)
        | (c << 12)
        | (o2 << 10)
        | rn(31)
        | d.num as u32)
}

fn cinc(a: &Args, op: u32, o2: u32) -> R {
    a.exact(3)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    same_width(d, n)?;
    let c = inv_cond(a, 2)?;
    Ok(0x1a800000
        | (sf(d) << 31)
        | (op << 30)
        | rm(n.num as u32)
        | (c << 12)
        | (o2 << 10)
        | rn(n.num as u32)
        | d.num as u32)
}

fn ccmp(a: &Args, op: u32) -> R {
    a.exact(4)?;
    let n = a.reg_zr(0)?;
    let nzcv = a.imm_in(2, 0, 15)? as u32;
    let c = a.cond(3)?;
    let base = 0x3a400000 | (sf(n) << 31) | (op << 30) | (c << 12) | rn(n.num as u32) | nzcv;
    if a.is_expr(1) {
        let imm = a.imm_in(1, 0, 31)? as u32;
        Ok(base | (imm << 16) | (1 << 11))
    } else {
        let m = a.reg_zr(1)?;
        same_width(n, m)?;
        Ok(base | rm(m.num as u32))
    }
}

fn adc(a: &Args, op: u32, s: u32) -> R {
    a.exact(3)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    let m = a.reg_zr(2)?;
    same_width(d, n)?;
    same_width(d, m)?;
    Ok(0x1a000000
        | (sf(d) << 31)
        | (op << 30)
        | (s << 29)
        | rm(m.num as u32)
        | rn(n.num as u32)
        | d.num as u32)
}

fn ngc(a: &Args, s: u32) -> R {
    a.exact(2)?;
    let d = a.reg_zr(0)?;
    let m = a.reg_zr(1)?;
    same_width(d, m)?;
    Ok(0x5a000000 | (sf(d) << 31) | (s << 29) | rm(m.num as u32) | rn(31) | d.num as u32)
}

// ---------------------------------------------------------------------------
// Data processing (1, 2, 3 sources)
// ---------------------------------------------------------------------------

pub fn dp2(a: &Args, opcode: u32) -> R {
    a.exact(3)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    let m = a.reg_zr(2)?;
    same_width(d, n)?;
    same_width(d, m)?;
    Ok(0x1ac00000
        | (sf(d) << 31)
        | rm(m.num as u32)
        | (opcode << 10)
        | rn(n.num as u32)
        | d.num as u32)
}

fn dp1(a: &Args, w_opcode: u32, x_opcode: u32) -> R {
    a.exact(2)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    same_width(d, n)?;
    let opc = if d.wide { w_opcode } else { x_opcode };
    Ok(0x5ac00000 | (sf(d) << 31) | (opc << 10) | rn(n.num as u32) | d.num as u32)
}

fn rev(a: &Args) -> R {
    // rev Wd,Wn = opcode 2; rev Xd,Xn = opcode 3.
    dp1(a, 2, 3)
}

fn rev32(a: &Args) -> R {
    a.exact(2)?;
    a.x_zr(0)?;
    a.x_zr(1)?;
    dp1(a, 2, 2)
}

fn dp3(a: &Args, base: u32, _long: bool) -> R {
    a.exact(4)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    let m = a.reg_zr(2)?;
    let r = a.reg_zr(3)?;
    same_width(d, n)?;
    same_width(d, m)?;
    same_width(d, r)?;
    Ok(
        base | (sf(d) << 31)
            | rm(m.num as u32)
            | ra(r.num as u32)
            | rn(n.num as u32)
            | d.num as u32,
    )
}

fn mul_alias(a: &Args, base: u32) -> R {
    a.exact(3)?;
    let d = a.reg_zr(0)?;
    let n = a.reg_zr(1)?;
    let m = a.reg_zr(2)?;
    same_width(d, n)?;
    same_width(d, m)?;
    Ok(base | (sf(d) << 31) | rm(m.num as u32) | ra(31) | rn(n.num as u32) | d.num as u32)
}

fn dp3_long(a: &Args, base: u32, alias: bool) -> R {
    if alias {
        a.exact(3)?;
    } else {
        a.exact(4)?;
    }
    let d = a.x_zr(0)?;
    let n = a.w_zr(1)?;
    let m = a.w_zr(2)?;
    let r = if alias { 31 } else { a.x_zr(3)? };
    Ok(base | rm(m) | ra(r) | rn(n) | d)
}

fn mulh(a: &Args, base: u32) -> R {
    a.exact(3)?;
    let d = a.x_zr(0)?;
    let n = a.x_zr(1)?;
    let m = a.x_zr(2)?;
    Ok(base | rm(m) | rn(n) | d)
}

// ---------------------------------------------------------------------------
// Branches
// ---------------------------------------------------------------------------

fn uncond(a: &Args, base: u32) -> R {
    a.exact(1)?;
    Ok(base | a.branch(0, 26)?)
}

/// `b.cond`, or `bc.cond` (FEAT_HBC, a branch the processor may treat as consistent).
fn bcond(a: &Args, cond: &str, consistent: bool) -> R {
    if consistent {
        a.need_feat(Features::HBC)?;
    }
    a.exact(1)?;
    let c = cond_code(cond).ok_or_else(|| format!("invalid condition code `{cond}`"))?;
    Ok(0x54000000 | (a.branch(0, 19)? << 5) | ((consistent as u32) << 4) | c)
}

fn cbz(a: &Args, base: u32) -> R {
    a.exact(2)?;
    let t = a.reg_zr(0)?;
    Ok(base | (sf(t) << 31) | (a.branch(1, 19)? << 5) | t.num as u32)
}

fn tbz(a: &Args, base: u32) -> R {
    a.exact(3)?;
    let t = a.reg_zr(0)?;
    let max = if t.wide { 31 } else { 63 };
    let bit = a.imm_in(1, 0, max)? as u32;
    Ok(base | ((bit >> 5) << 31) | ((bit & 31) << 19) | (a.branch(2, 14)? << 5) | t.num as u32)
}

fn reg_branch(a: &Args, base: u32) -> R {
    // br/blr Xn, plus the pointer-authentication forms.
    let key_fns: Option<(&str, u32)> = None;
    let _ = key_fns;
    a.exact(1)?;
    let n = a.x_zr(0)?;
    Ok(base | rn(n))
}

fn ret(a: &Args) -> R {
    a.between(0, 1)?;
    let n = if a.len() == 1 { a.x_zr(0)? } else { 30 };
    Ok(0xd65f0000 | rn(n))
}

#[allow(dead_code)]
pub fn need_pauth(a: &Args) -> Result<(), String> {
    a.need_feat(Features::PAUTH)
}

fn crc32(a: &Args, m: &str) -> R {
    a.need_feat(Features::CRC)?;
    a.exact(3)?;
    let d = a.w_zr(0)?;
    let n = a.w_zr(1)?;
    let c = m.contains('c') as u32 & (m.starts_with("crc32c") as u32);
    let sz = match m.as_bytes()[m.len() - 1] {
        b'b' => 0,
        b'h' => 1,
        b'w' => 2,
        _ => 3,
    };
    let rm_n = if sz == 3 { a.x_zr(2)? } else { a.w_zr(2)? };
    Ok(0x1ac04000 | (((sz == 3) as u32) << 31) | rm(rm_n) | (((c << 2) | sz) << 10) | rn(n) | d)
}

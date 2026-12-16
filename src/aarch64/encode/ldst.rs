//! Loads and stores: single register, pairs, exclusives, acquire/release,
//! LSE atomics, RCpc and pointer-authenticated loads.

use super::{Args, ERR_OPS, R, range_err};
use crate::aarch64::features::Features;
use crate::aarch64::parser::{ExtKind, Gpr, MemOff, Operand};

pub fn encode(m: &str, a: &Args) -> Option<R> {
    let r = dispatch(m, a)?;
    if r.is_ok() && a.ops.iter().any(|o| matches!(o, Operand::Fpr { .. })) {
        return Some(a.need_feat(Features::FP).and(r));
    }
    Some(r)
}

fn dispatch(m: &str, a: &Args) -> Option<R> {
    if let Some(r) = single_family(m, a) {
        return Some(r);
    }
    Some(match m {
        "prfm" => prfm(a, false),
        "prfum" => prfm(a, true),
        "ldp" => pair(a, true, PairKind::Normal),
        "stp" => pair(a, false, PairKind::Normal),
        "ldpsw" => pair(a, true, PairKind::Sw),
        "ldnp" => pair(a, true, PairKind::NoAlloc),
        "stnp" => pair(a, false, PairKind::NoAlloc),
        "ldraa" => ldra(a, false),
        "ldrab" => ldra(a, true),
        "ldapr" | "ldaprb" | "ldaprh" => ldapr(a, m),
        "ldapur" | "ldapurb" | "ldapurh" | "ldapursb" | "ldapursh" | "ldapursw" | "stlur"
        | "stlurb" | "stlurh" => rcpc_imm(a, m),
        "irg" | "gmi" | "addg" | "subg" | "subp" | "subps" | "cmpp" | "stg" | "stzg" | "st2g"
        | "stz2g" | "ldg" | "stgp" | "ldgm" | "stgm" | "stzgm" => super::mte::encode(a, m),
        _ => return excl_family(m, a),
    })
}

// ---------------------------------------------------------------------------
// Address operand
// ---------------------------------------------------------------------------

pub(super) struct Addr<'a> {
    pub base: Gpr,
    pub off: &'a MemOff,
    pub pre: bool,
    /// Post-index operand (index of the operand after the memory operand).
    pub post: Option<usize>,
}

pub(super) fn mem_operand<'a>(a: &'a Args, i: usize) -> Result<Addr<'a>, String> {
    match a.ops.get(i) {
        Some(Operand::Mem { base, off, pre }) => {
            if base.wide || base.zr {
                return Err("base register must be a 64-bit register or sp".into());
            }
            let post = if a.ops.len() > i + 1 {
                Some(i + 1)
            } else {
                None
            };
            if post.is_some() && (*pre || !matches!(off, MemOff::None)) {
                return Err(ERR_OPS.into());
            }
            Ok(Addr {
                base: *base,
                off,
                pre: *pre,
                post,
            })
        }
        _ => Err(format!(
            "invalid operand {}: expected memory operand",
            i + 1
        )),
    }
}

pub(super) fn sext(v: i128, bits: u32) -> bool {
    v >= -(1i128 << (bits - 1)) && v < (1i128 << (bits - 1))
}

enum Form {
    /// Scaled unsigned offset: imm12.
    Unsigned(u32),
    /// imm9: unscaled, pre- or post-index (bits 11:10 select).
    Imm9(u32, u32),
    Reg(u32),
}

/// Pick the addressing form for a load/store with access size `scale` (log2).
fn single_form(
    a: &Args,
    addr: &Addr,
    scale: u32,
    allow_unscaled_fallback: bool,
    force_unscaled: bool,
    bytes_op: bool,
) -> Result<Form, String> {
    if let Some(p) = addr.post {
        if force_unscaled {
            return Err(ERR_OPS.into());
        }
        let v = a.imm(p)?;
        if !sext(v, 9) {
            return Err("index must be an integer in range [-256, 255]".into());
        }
        return Ok(Form::Imm9((v as u32) & 0x1ff, 1));
    }
    match addr.off {
        MemOff::None => {
            if addr.pre {
                return Err(ERR_OPS.into());
            }
            if force_unscaled {
                return Ok(Form::Imm9(0, 0));
            }
            Ok(Form::Unsigned(0))
        }
        MemOff::Imm(e) => {
            let val = (a.cx.ev_sym)(e)?;
            if val.symref {
                return Err(super::SYMREF_ERR.into());
            }
            if val.sym {
                // Resolved after layout: only the scaled unsigned-offset form can take it.
                let size = 1i128 << scale;
                if addr.pre
                    || force_unscaled
                    || val.v < 0
                    || val.v % size != 0
                    || val.v / size > 4095
                {
                    return Err(ERR_OPS.into());
                }
                return Ok(Form::Unsigned((val.v / size) as u32));
            }
            if let Some(r) = &val.reloc {
                if r != "lo12" || addr.pre || force_unscaled {
                    return Err(format!("unsupported relocation specifier `:{r}:` here"));
                }
                let low = (val.v & 0xfff) as u32;
                if low & ((1 << scale) - 1) != 0 {
                    return Err("improper alignment for relocation".into());
                }
                return Ok(Form::Unsigned(low >> scale));
            }
            let v = val.v;
            if addr.pre {
                if force_unscaled {
                    return Err(ERR_OPS.into());
                }
                if !sext(v, 9) {
                    return Err("index must be an integer in range [-256, 255]".into());
                }
                return Ok(Form::Imm9((v as u32) & 0x1ff, 3));
            }
            let size = 1i128 << scale;
            if !force_unscaled && v >= 0 && v % size == 0 && v / size <= 4095 {
                return Ok(Form::Unsigned((v / size) as u32));
            }
            if (force_unscaled || allow_unscaled_fallback) && sext(v, 9) {
                return Ok(Form::Imm9((v as u32) & 0x1ff, 0));
            }
            if force_unscaled {
                return Err("index must be an integer in range [-256, 255]".into());
            }
            if v < 0 || v % size != 0 {
                if sext(v, 9) || allow_unscaled_fallback {
                    return Err("index must be an integer in range [-256, 255]".into());
                }
                return Err(format!(
                    "index must be a multiple of {size} in range [0, {}]",
                    4095 * size
                ));
            }
            Err(format!(
                "index must be a multiple of {size} in range [0, {}]",
                4095 * size
            ))
        }
        MemOff::Reg { rm, ext } => {
            if addr.pre || force_unscaled {
                return Err(ERR_OPS.into());
            }
            let (kind, amt) = match ext {
                None => (ExtKind::Lsl, None),
                Some((k, e)) => (*k, e.as_ref()),
            };
            let opt = match (kind, rm.wide) {
                (ExtKind::Lsl, false) if amt.is_some() => 3,
                (ExtKind::Lsl, false) if ext.is_none() => 3,
                (ExtKind::Sxtx, false) => 7,
                (ExtKind::Uxtw, true) => 2,
                (ExtKind::Sxtw, true) => 6,
                _ => return Err("invalid extend or register width in memory offset".into()),
            };
            if rm.sp {
                return Err(ERR_OPS.into());
            }
            let s = match amt {
                None => 0,
                Some(e) => {
                    let n = (a.cx.ev)(e)?.v;
                    if bytes_op {
                        if n != 0 {
                            return Err("expected #0".into());
                        }
                        1
                    } else if n == 0 {
                        0
                    } else if n == scale as i128 {
                        1
                    } else {
                        return Err(format!("expected #0 or #{scale}"));
                    }
                }
            };
            Ok(Form::Reg(
                0x00200800 | ((rm.num as u32) << 16) | (opt << 13) | (s << 12),
            ))
        }
    }
}

fn apply_form(base: u32, f: Form, n: u32, t: u32) -> u32 {
    let rn = n << 5;
    match f {
        Form::Unsigned(imm) => base | 0x01000000 | (imm << 10) | rn | t,
        Form::Imm9(imm, ix) => base | (imm << 12) | (ix << 10) | rn | t,
        Form::Reg(bits) => base | bits | rn | t,
    }
}

// ---------------------------------------------------------------------------
// Single register
// ---------------------------------------------------------------------------

fn single_family(m: &str, a: &Args) -> Option<R> {
    let (load, rest) = match m.strip_prefix("ld") {
        Some(r) => (true, r),
        None => (false, m.strip_prefix("st")?),
    };
    let (mode, suffix) = if let Some(s) = rest.strip_prefix("ur") {
        (1, s)
    } else if let Some(s) = rest.strip_prefix("tr") {
        (2, s)
    } else {
        (0, rest.strip_prefix('r')?)
    };
    let kind = match suffix {
        "" => 0,
        "b" => 1,
        "h" => 2,
        "sb" if load => 3,
        "sh" if load => 4,
        "sw" if load => 5,
        _ => return None,
    };
    Some(single(a, load, kind, mode))
}

/// `kind`: 0 auto, 1 byte, 2 half, 3 signed byte, 4 signed half, 5 signed word.
/// `mode`: 0 normal, 1 unscaled (ldur), 2 unprivileged (ldtr).
fn single(a: &Args, load: bool, kind: u32, mode: u32) -> R {
    a.between(2, 3)?;
    let rt = match a.ops.first() {
        Some(Operand::Gpr(g)) => *g,
        Some(Operand::Fpr { size, num }) => {
            if kind != 0 {
                return Err(ERR_OPS.into());
            }
            return single_fp(a, load, *size as u32, *num as u32, mode);
        }
        _ => return Err(ERR_OPS.into()),
    };
    if rt.sp {
        return Err("`sp` is not allowed as a load/store data register".into());
    }
    let t = rt.num as u32;
    // (size, opc)
    let (size, opc) = match kind {
        0 => (if rt.wide { 2 } else { 3 }, load as u32),
        1 | 2 => {
            if !rt.wide {
                return Err("expected a 32-bit register".into());
            }
            (kind - 1, load as u32)
        }
        3 | 4 => (kind - 3, if rt.wide { 3 } else { 2 }),
        _ => {
            if rt.wide {
                return Err("expected a 64-bit register".into());
            }
            (2, 2)
        }
    };
    let base = 0x38000000 | (size << 30) | (opc << 22);
    // Literal form.
    if a.is_expr(1) {
        if mode != 0 || !(kind == 0 || kind == 5) || a.len() != 2 {
            return Err(ERR_OPS.into());
        }
        let lit = if kind == 5 {
            0x98000000
        } else if rt.wide {
            0x18000000
        } else {
            0x58000000
        };
        return Ok(lit | (a.branch(1, 19)? << 5) | t);
    }
    let addr = mem_operand(a, 1)?;
    let bytes_op = size == 0;
    let form = single_form(a, &addr, size, mode == 0, mode != 0, bytes_op)?;
    if mode == 2 && !matches!(form, Form::Imm9(_, 0)) {
        return Err(ERR_OPS.into());
    }
    let writeback = matches!(form, Form::Imm9(_, 1 | 3));
    if writeback && t == addr.base.num as u32 && t != 31 {
        return Err(format!(
            "unpredictable {} instruction, writeback base is also a {}",
            if load { "LDR" } else { "STR" },
            if load { "destination" } else { "source" }
        ));
    }
    let mut w = apply_form(base, form, addr.base.num as u32, t);
    if mode == 2 {
        // ldtr/sttr: bits 11:10 = 10.
        w |= 0x800;
    }
    Ok(w)
}

fn single_fp(a: &Args, load: bool, fsize: u32, t: u32, mode: u32) -> R {
    let (size, opc) = if fsize == 4 {
        (0, if load { 3 } else { 2 })
    } else {
        (fsize, load as u32)
    };
    let scale = fsize;
    let base = 0x3c000000 | (size << 30) | (opc << 22);
    if a.is_expr(1) {
        if mode != 0 || a.len() != 2 || fsize < 2 {
            return Err(ERR_OPS.into());
        }
        let lit = match fsize {
            2 => 0x1c000000,
            3 => 0x5c000000,
            _ => 0x9c000000,
        };
        if !load {
            return Err(ERR_OPS.into());
        }
        return Ok(lit | (a.branch(1, 19)? << 5) | t);
    }
    if mode == 2 {
        return Err(ERR_OPS.into());
    }
    let addr = mem_operand(a, 1)?;
    let form = single_form(a, &addr, scale, mode == 0, mode == 1, fsize == 0)?;
    Ok(apply_form(base, form, addr.base.num as u32, t))
}

// ---------------------------------------------------------------------------
// Prefetch
// ---------------------------------------------------------------------------

fn prefetch_op(n: &str) -> Option<u32> {
    let (ty, rest) = if let Some(r) = n.strip_prefix("pld") {
        (0, r)
    } else if let Some(r) = n.strip_prefix("pli") {
        (1, r)
    } else {
        (2, n.strip_prefix("pst")?)
    };
    let (target, pol) = match rest {
        "l1keep" => (0, 0),
        "l1strm" => (0, 1),
        "l2keep" => (1, 0),
        "l2strm" => (1, 1),
        "l3keep" => (2, 0),
        "l3strm" => (2, 1),
        "slckeep" => (3, 0),
        "slcstrm" => (3, 1),
        _ => return None,
    };
    Some((ty << 3) | (target << 1) | pol)
}

fn prfm(a: &Args, unscaled: bool) -> R {
    a.exact(2)?;
    let op = if a.expr(0).is_ok_and(|e| e.as_name().is_some()) {
        let n = a.name(0)?;
        prefetch_op(&n).ok_or_else(|| "invalid prefetch operation specifier".to_string())?
    } else {
        a.imm_in(0, 0, 31)? as u32
    };
    if a.is_expr(1) {
        if unscaled {
            return Err(ERR_OPS.into());
        }
        return Ok(0xd8000000 | (a.branch(1, 19)? << 5) | op);
    }
    let addr = mem_operand(a, 1)?;
    if addr.post.is_some() || addr.pre {
        return Err(ERR_OPS.into());
    }
    let form = single_form(a, &addr, 3, !unscaled, unscaled, false)?;
    Ok(apply_form(0xf8800000, form, addr.base.num as u32, op))
}

// ---------------------------------------------------------------------------
// Pairs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum PairKind {
    Normal,
    Sw,
    NoAlloc,
}

fn pair(a: &Args, load: bool, kind: PairKind) -> R {
    a.between(3, 4)?;
    let (opc, v, scale) = match (a.ops.first(), a.ops.get(1)) {
        (Some(Operand::Gpr(t1)), Some(Operand::Gpr(t2))) => {
            if t1.wide != t2.wide || t1.sp || t2.sp {
                return Err("mismatched or invalid register operands".into());
            }
            if kind == PairKind::Sw {
                if t1.wide {
                    return Err("expected 64-bit registers".into());
                }
                (1, 0, 2)
            } else if t1.wide {
                (0, 0, 2)
            } else {
                (2, 0, 3)
            }
        }
        (Some(Operand::Fpr { size: s1, .. }), Some(Operand::Fpr { size: s2, .. })) => {
            if s1 != s2 || !(2..=4).contains(s1) || kind == PairKind::Sw {
                return Err("invalid FP/SIMD register operands".into());
            }
            ((*s1 as u32) - 2, 1, *s1 as u32)
        }
        _ => return Err(ERR_OPS.into()),
    };
    let reg_num = |i: usize| match &a.ops[i] {
        Operand::Gpr(g) => g.num as u32,
        Operand::Fpr { num, .. } => *num as u32,
        _ => 0,
    };
    let addr = mem_operand(a, 2)?;
    let size = 1i128 << scale;
    let (imm, mode) = if let Some(p) = addr.post {
        (a.imm(p)?, 1)
    } else {
        match addr.off {
            MemOff::None if addr.pre => return Err(ERR_OPS.into()),
            MemOff::None => (0, 2),
            MemOff::Imm(e) => {
                let val = (a.cx.ev)(e)?;
                if val.reloc.is_some() {
                    return Err("relocation specifier not allowed here".into());
                }
                (val.v, if addr.pre { 3 } else { 2 })
            }
            MemOff::Reg { .. } => return Err(ERR_OPS.into()),
        }
    };
    if kind == PairKind::NoAlloc && mode != 2 {
        return Err(ERR_OPS.into());
    }
    let n = addr.base.num as u32;
    let (t1, t2) = (reg_num(0), reg_num(1));
    if kind != PairKind::NoAlloc
        && t1 == t2
        && load
        && (v == 1 || mode == 2 || (kind == PairKind::Sw && mode != 3))
    {
        return Err("unpredictable LDP instruction, Rt2==Rt".into());
    }
    if mode != 2 && v == 0 && n != 31 {
        let hit = if kind == PairKind::Sw {
            (t1 == n || t2 == n) && load && mode == 3
        } else {
            t1 == n || t2 == n
        };
        if hit {
            return Err(format!(
                "unpredictable {} instruction, writeback base is also a {}",
                if load { "LDP" } else { "STP" },
                if load { "destination" } else { "source" }
            ));
        }
    }
    if imm % size != 0 || !sext(imm / size, 7) {
        return Err(format!(
            "index must be a multiple of {size} in range [{}, {}]",
            -64 * size,
            63 * size
        ));
    }
    let imm7 = ((imm / size) as u32) & 0x7f;
    let mut w = 0x28000000 | (opc << 30) | (v << 26) | ((load as u32) << 22) | (imm7 << 15);
    w |= (reg_num(1) << 10) | ((addr.base.num as u32) << 5) | reg_num(0);
    w |= match (kind, mode) {
        (PairKind::NoAlloc, _) => 0,
        (_, 1) => 0x00800000,
        (_, 2) => 0x01000000,
        _ => 0x01800000,
    };
    Ok(w)
}

// ---------------------------------------------------------------------------
// Exclusives, acquire/release, LSE
// ---------------------------------------------------------------------------

/// `[Xn]` or `[Xn, #0]`; returns the base register number.
fn base_only(a: &Args, i: usize) -> Result<u32, String> {
    let addr = mem_operand(a, i)?;
    if addr.post.is_some() || addr.pre {
        return Err(ERR_OPS.into());
    }
    match addr.off {
        MemOff::None => {}
        MemOff::Imm(e) => {
            if (a.cx.ev)(e)?.v != 0 {
                return Err("expected `[Xn]` or `[Xn, #0]`".into());
            }
        }
        MemOff::Reg { .. } => return Err(ERR_OPS.into()),
    }
    Ok(addr.base.num as u32)
}

/// Data register for a sized load/store: returns (size field, number).
fn data_reg(a: &Args, i: usize, suffix: &str) -> Result<(u32, u32), String> {
    let g = a.reg_zr(i)?;
    match suffix {
        "b" | "h" => {
            if !g.wide {
                return Err("expected a 32-bit register".into());
            }
            Ok((if suffix == "b" { 0 } else { 1 }, g.num as u32))
        }
        _ => Ok((if g.wide { 2 } else { 3 }, g.num as u32)),
    }
}

fn excl_family(m: &str, a: &Args) -> Option<R> {
    // Split a trailing b/h size suffix where the base is a known mnemonic.
    let (base, suffix) = {
        let known = [
            "ldxr", "ldaxr", "stxr", "stlxr", "ldar", "stlr", "ldlar", "stllr", "cas", "casa",
            "casal", "casl", "swp", "swpa", "swpal", "swpl",
        ];
        let split = |s: &str| -> Option<(String, String)> {
            if known.contains(&s) || lse_op(s).is_some() {
                return Some((s.to_string(), String::new()));
            }
            for suf in ["b", "h"] {
                if let Some(b) = s.strip_suffix(suf)
                    && (known.contains(&b) || lse_op(b).is_some())
                {
                    return Some((b.to_string(), suf.to_string()));
                }
            }
            None
        };
        match m {
            "ldxp" | "ldaxp" | "stxp" | "stlxp" | "casp" | "caspa" | "caspal" | "caspl" => {
                (m.to_string(), String::new())
            }
            _ => split(m)?,
        }
    };
    let (base, suffix) = (base.as_str(), suffix.as_str());
    Some(match base {
        "ldxr" => excl_load(a, suffix, 0, 0, 0),
        "ldaxr" => excl_load(a, suffix, 0, 0, 1),
        "ldar" => excl_load(a, suffix, 1, 0, 1),
        "ldlar" => lor(a, suffix, true),
        "stllr" => lor(a, suffix, false),
        "stlr" => excl_store_rel(a, suffix),
        "stxr" => excl_store(a, suffix, 0),
        "stlxr" => excl_store(a, suffix, 1),
        "ldxp" => excl_pair_load(a, 0),
        "ldaxp" => excl_pair_load(a, 1),
        "stxp" => excl_pair_store(a, 0),
        "stlxp" => excl_pair_store(a, 1),
        "cas" => cas(a, suffix, false, false),
        "casa" => cas(a, suffix, true, false),
        "casl" => cas(a, suffix, false, true),
        "casal" => cas(a, suffix, true, true),
        "casp" => casp(a, false, false),
        "caspa" => casp(a, true, false),
        "caspl" => casp(a, false, true),
        "caspal" => casp(a, true, true),
        "swp" => atomic(a, suffix, true, false, false, 1, 0),
        "swpa" => atomic(a, suffix, true, true, false, 1, 0),
        "swpl" => atomic(a, suffix, true, false, true, 1, 0),
        "swpal" => atomic(a, suffix, true, true, true, 1, 0),
        _ => lse_family(base, suffix, a)?,
    })
}

fn excl_load(a: &Args, suffix: &str, o2: u32, o1: u32, o0: u32) -> R {
    a.exact(2)?;
    let (size, t) = data_reg(a, 0, suffix)?;
    let n = base_only(a, 1)?;
    Ok(0x08400000
        | (size << 30)
        | (o2 << 23)
        | (o1 << 21)
        | (31 << 16)
        | (o0 << 15)
        | (31 << 10)
        | (n << 5)
        | t)
}

fn lor(a: &Args, suffix: &str, load: bool) -> R {
    a.need_feat(Features::LOR)?;
    a.exact(2)?;
    let (size, t) = data_reg(a, 0, suffix)?;
    let n = base_only(a, 1)?;
    Ok(0x08800000 | ((load as u32) << 22) | (size << 30) | (31 << 16) | (31 << 10) | (n << 5) | t)
}

fn excl_store_rel(a: &Args, suffix: &str) -> R {
    a.exact(2)?;
    let (size, t) = data_reg(a, 0, suffix)?;
    let n = base_only(a, 1)?;
    Ok(0x08800000 | (size << 30) | (31 << 16) | (1 << 15) | (31 << 10) | (n << 5) | t)
}

fn excl_store(a: &Args, suffix: &str, o0: u32) -> R {
    a.exact(3)?;
    let s = a.w_zr(0)?;
    let (size, t) = data_reg(a, 1, suffix)?;
    let n = base_only(a, 2)?;
    if s == t || (s == n && n != 31) {
        return Err("unpredictable STXR instruction, status is also a source".into());
    }
    Ok(0x08000000 | (size << 30) | (s << 16) | (o0 << 15) | (31 << 10) | (n << 5) | t)
}

fn pair_regs(a: &Args, i: usize, j: usize) -> Result<(u32, u32, u32), String> {
    let t1 = a.reg_zr(i)?;
    let t2 = a.reg_zr(j)?;
    if t1.wide != t2.wide {
        return Err("mismatched register widths".into());
    }
    Ok((if t1.wide { 2 } else { 3 }, t1.num as u32, t2.num as u32))
}

fn excl_pair_load(a: &Args, o0: u32) -> R {
    a.exact(3)?;
    let (size, t1, t2) = pair_regs(a, 0, 1)?;
    let n = base_only(a, 2)?;
    Ok(0x887f0000 | ((size - 2) << 30) | (o0 << 15) | (t2 << 10) | (n << 5) | t1)
}

fn excl_pair_store(a: &Args, o0: u32) -> R {
    a.exact(4)?;
    let s = a.w_zr(0)?;
    let (size, t1, t2) = pair_regs(a, 1, 2)?;
    let n = base_only(a, 3)?;
    if s == t1 || s == t2 || (s == n && n != 31) {
        return Err("unpredictable STXP instruction, status is also a source".into());
    }
    Ok(0x88200000 | ((size - 2) << 30) | (s << 16) | (o0 << 15) | (t2 << 10) | (n << 5) | t1)
}

fn cas(a: &Args, suffix: &str, acq: bool, rel: bool) -> R {
    a.need_feat(Features::LSE)?;
    a.exact(3)?;
    let (size, s) = data_reg(a, 0, suffix)?;
    let (size2, t) = data_reg(a, 1, suffix)?;
    if size != size2 {
        return Err("mismatched register widths".into());
    }
    let n = base_only(a, 2)?;
    Ok(0x08a07c00
        | (size << 30)
        | ((acq as u32) << 22)
        | ((rel as u32) << 15)
        | (s << 16)
        | (n << 5)
        | t)
}

fn even_pair(a: &Args, i: usize) -> Result<(bool, u32), String> {
    let r1 = a.reg_zr(i)?;
    let r2 = a.reg_zr(i + 1)?;
    if (r1.wide != r2.wide || r1.num % 2 != 0 || (r2.num != r1.num + 1 && !(r1.num == 30 && r2.zr)))
        && !(r1.num == 30 && r2.zr && r1.wide == r2.wide)
    {
        return Err("expected an even-numbered register followed by the next register".into());
    }
    if r1.num == 30 && !r2.zr {
        return Err("invalid register pair".into());
    }
    Ok((r1.wide, r1.num as u32))
}

fn casp(a: &Args, acq: bool, rel: bool) -> R {
    a.need_feat(Features::LSE)?;
    a.exact(5)?;
    let (w1, s) = even_pair(a, 0)?;
    let (w2, t) = even_pair(a, 2)?;
    if w1 != w2 {
        return Err("mismatched register widths".into());
    }
    let n = base_only(a, 4)?;
    let sz = (!w1) as u32;
    Ok(0x08207c00
        | (sz << 30)
        | ((acq as u32) << 22)
        | ((rel as u32) << 15)
        | (s << 16)
        | (n << 5)
        | t)
}

/// LSE operation name (without ordering/size suffix) to opc.
fn lse_op(s: &str) -> Option<u32> {
    let (op, _) = lse_split(s)?;
    Some(op)
}

/// `ldadd`/`ldaddal`/`staddl`... -> (opc, kind) where kind = (is_store_alias, acq, rel).
fn lse_split(s: &str) -> Option<(u32, (bool, bool, bool))> {
    const OPS: [&str; 8] = ["add", "clr", "eor", "set", "smax", "smin", "umax", "umin"];
    for (opc, op) in OPS.iter().enumerate() {
        for (prefix, store) in [("ld", false), ("st", true)] {
            if let Some(rest) = s.strip_prefix(prefix).and_then(|r| r.strip_prefix(op)) {
                let ord = match (rest, store) {
                    ("", _) => (false, false),
                    ("a", false) => (true, false),
                    ("al", false) => (true, true),
                    ("l", _) => (false, true),
                    _ => continue,
                };
                return Some((opc as u32, (store, ord.0, ord.1)));
            }
        }
    }
    None
}

fn lse_family(base: &str, suffix: &str, a: &Args) -> Option<R> {
    let (opc, (store, acq, rel)) = lse_split(base)?;
    Some(if store {
        st_alias(a, suffix, opc, rel)
    } else {
        atomic(a, suffix, false, acq, rel, 0, opc)
    })
}

fn atomic(a: &Args, suffix: &str, swp: bool, acq: bool, rel: bool, _o3: u32, opc: u32) -> R {
    a.need_feat(Features::LSE)?;
    a.exact(3)?;
    let (size, s) = data_reg(a, 0, suffix)?;
    let (size2, t) = data_reg(a, 1, suffix)?;
    if size != size2 {
        return Err("mismatched register widths".into());
    }
    let n = base_only(a, 2)?;
    let (o3, opc) = if swp { (1, 0) } else { (0, opc) };
    Ok(0x38200000
        | (size << 30)
        | ((acq as u32) << 23)
        | ((rel as u32) << 22)
        | (s << 16)
        | (o3 << 15)
        | (opc << 12)
        | (n << 5)
        | t)
}

fn st_alias(a: &Args, suffix: &str, opc: u32, rel: bool) -> R {
    a.need_feat(Features::LSE)?;
    a.exact(2)?;
    let (size, s) = data_reg(a, 0, suffix)?;
    let n = base_only(a, 1)?;
    Ok(0x38200000 | (size << 30) | ((rel as u32) << 22) | (s << 16) | (opc << 12) | (n << 5) | 31)
}

// ---------------------------------------------------------------------------
// RCpc and PAuth loads
// ---------------------------------------------------------------------------

fn ldapr(a: &Args, m: &str) -> R {
    a.need_feat(Features::RCPC)?;
    a.exact(2)?;
    let suffix = &m[5..];
    let (size, t) = data_reg(a, 0, suffix)?;
    let n = base_only(a, 1)?;
    Ok(0x38bfc000 | (size << 30) | (n << 5) | t)
}

/// `ldapur`/`stlur` family (FEAT_LRCPC2).
fn rcpc_imm(a: &Args, m: &str) -> R {
    a.need_feat(Features::RCPC_IMMO)?;
    a.exact(2)?;
    let t = a.gpr(0)?;
    if t.sp {
        return Err(ERR_OPS.into());
    }
    let (base, wide_ok): (u32, bool) = match m {
        "ldapur" => (if t.wide { 0x99400000 } else { 0xd9400000 }, true),
        "stlur" => (if t.wide { 0x99000000 } else { 0xd9000000 }, true),
        "ldapurb" => (0x19400000, false),
        "stlurb" => (0x19000000, false),
        "ldapurh" => (0x59400000, false),
        "stlurh" => (0x59000000, false),
        "ldapursb" => (if t.wide { 0x19c00000 } else { 0x19800000 }, true),
        "ldapursh" => (if t.wide { 0x59c00000 } else { 0x59800000 }, true),
        _ => (0x99800000, true),
    };
    if !wide_ok && !t.wide {
        return Err("expected a 32-bit register".into());
    }
    if m == "ldapursw" && t.wide {
        return Err("expected a 64-bit register".into());
    }
    let addr = mem_operand(a, 1)?;
    if addr.post.is_some() || addr.pre {
        return Err(ERR_OPS.into());
    }
    let off = match addr.off {
        MemOff::None => 0,
        MemOff::Imm(e) => {
            let v = (a.cx.ev)(e)?;
            if v.reloc.is_some() {
                return Err("relocation specifier not allowed here".into());
            }
            v.v
        }
        MemOff::Reg { .. } => return Err(ERR_OPS.into()),
    };
    if !sext(off, 9) {
        return Err("index must be an integer in range [-256, 255]".into());
    }
    Ok(base | (((off as u32) & 0x1ff) << 12) | ((addr.base.num as u32) << 5) | t.num as u32)
}

fn ldra(a: &Args, b: bool) -> R {
    a.need_feat(Features::PAUTH)?;
    a.exact(2)?;
    let t = a.x_zr(0)?;
    let addr = mem_operand(a, 1)?;
    if addr.post.is_some() {
        return Err(ERR_OPS.into());
    }
    let off = match addr.off {
        MemOff::None => 0,
        MemOff::Imm(e) => (a.cx.ev)(e)?.v,
        MemOff::Reg { .. } => return Err(ERR_OPS.into()),
    };
    if off % 8 != 0 || !sext(off / 8, 10) {
        return Err("index must be a multiple of 8 in range [-4096, 4088]".into());
    }
    if addr.pre && t == addr.base.num as u32 && t != 31 {
        return Err("unpredictable LDRA instruction, writeback base is also a destination".into());
    }
    let imm = ((off / 8) as u32) & 0x3ff;
    let s = imm >> 9;
    let imm9 = imm & 0x1ff;
    Ok(0xf8200400
        | ((b as u32) << 23)
        | (s << 22)
        | (imm9 << 12)
        | ((addr.pre as u32) << 11)
        | ((addr.base.num as u32) << 5)
        | t)
}

#[allow(dead_code)]
fn unused() -> String {
    range_err(0, 0)
}

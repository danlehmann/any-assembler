//! System instructions, hints, barriers and pointer authentication.

use super::{Args, ERR_OPS, R, rd, rm, rn};
use crate::aarch64::features::Features;
use crate::aarch64::parser::Operand;
use crate::aarch64::sysregs;

pub fn encode(m: &str, a: &Args) -> Option<R> {
    let hint = |n: u32| -> R {
        a.exact(0)?;
        Ok(0xd503201f | (n << 5))
    };
    Some(match m {
        "nop" => hint(0),
        "yield" => hint(1),
        "wfe" => hint(2),
        "wfi" => hint(3),
        "sev" => hint(4),
        "sevl" => hint(5),
        "dgh" => hint(6),
        "xpaclri" => hint(7),
        "pacia1716" => hint(8),
        "pacib1716" => hint(10),
        "autia1716" => hint(12),
        "autib1716" => hint(14),
        "esb" => a.need_feat(Features::RAS).and_then(|_| hint(16)),
        "csdb" => hint(20),
        "clrbhb" => hint(22),
        "paciaz" => hint(24),
        "paciasp" => hint(25),
        "pacibz" => hint(26),
        "pacibsp" => hint(27),
        "autiaz" => hint(28),
        "autiasp" => hint(29),
        "autibz" => hint(30),
        "autibsp" => hint(31),
        "hint" => hint_imm(a),
        "bti" => bti(a),
        "psb" => csync(a, Features::SPE, 17),
        "tsb" => csync(a, Features::TRACE, 18),
        "sb" => a.need_feat(Features::SB).and_then(|_| {
            a.exact(0)?;
            Ok(0xd50330ff)
        }),
        "ssbb" => a.exact(0).map(|_| 0xd503309f),
        "pssbb" => a.exact(0).map(|_| 0xd503349f),
        "clrex" => clrex(a),
        "dmb" => barrier(a, 0xd50330bf),
        "dsb" => dsb(a),
        "isb" => isb(a),
        "svc" => exception(a, 0xd4000001, true),
        "hvc" => exception(a, 0xd4000002, true),
        "smc" => a
            .need_feat(Features::EL3)
            .and_then(|_| exception(a, 0xd4000003, true)),
        "brk" => exception(a, 0xd4200000, true),
        "udf" => exception_udf(a),
        "hlt" => exception(a, 0xd4400000, true),
        "dcps1" => exception(a, 0xd4a00001, false),
        "dcps2" => exception(a, 0xd4a00002, false),
        "dcps3" => exception(a, 0xd4a00003, false),
        "smstart" => smstart(a, 1),
        "smstop" => smstart(a, 0),
        "mrs" => mrs(a),
        "msr" => msr(a),
        "sys" => sys(a),
        "sysl" => sysl(a),
        "dc" | "ic" | "at" | "tlbi" | "cfp" | "dvp" | "cpp" | "gic" | "gsb" => sys_alias(a, m),
        "cfinv" => flagm0(a, 0xd500401f),
        "xaflag" => flagm0(a, 0xd500403f),
        "axflag" => flagm0(a, 0xd500405f),
        "setf8" => setf(a, 0x3a00080d),
        "setf16" => setf(a, 0x3a00480d),
        "rmif" => rmif(a),
        "retaa" => pauth0(a, 0xd65f0bff),
        "retab" => pauth0(a, 0xd65f0fff),
        "eretaa" => pauth0(a, 0xd69f0bff),
        "eretab" => pauth0(a, 0xd69f0fff),
        "braaz" => pauth_z(a, 0xd61f081f),
        "brabz" => pauth_z(a, 0xd61f0c1f),
        "blraaz" => pauth_z(a, 0xd63f081f),
        "blrabz" => pauth_z(a, 0xd63f0c1f),
        "braa" => pauth_br(a, 0xd71f0800),
        "brab" => pauth_br(a, 0xd71f0c00),
        "blraa" => pauth_br(a, 0xd73f0800),
        "blrab" => pauth_br(a, 0xd73f0c00),
        "pacia" => pauth_dp(a, 0xdac10000),
        "pacib" => pauth_dp(a, 0xdac10400),
        "pacda" => pauth_dp(a, 0xdac10800),
        "pacdb" => pauth_dp(a, 0xdac10c00),
        "autia" => pauth_dp(a, 0xdac11000),
        "autib" => pauth_dp(a, 0xdac11400),
        "autda" => pauth_dp(a, 0xdac11800),
        "autdb" => pauth_dp(a, 0xdac11c00),
        "paciza" => pauth_dz(a, 0xdac123e0),
        "pacizb" => pauth_dz(a, 0xdac127e0),
        "pacdza" => pauth_dz(a, 0xdac12be0),
        "pacdzb" => pauth_dz(a, 0xdac12fe0),
        "autiza" => pauth_dz(a, 0xdac133e0),
        "autizb" => pauth_dz(a, 0xdac137e0),
        "autdza" => pauth_dz(a, 0xdac13be0),
        "autdzb" => pauth_dz(a, 0xdac13fe0),
        "xpaci" => pauth_dz(a, 0xdac143e0),
        "xpacd" => pauth_dz(a, 0xdac147e0),
        "pacga" => pacga(a),
        _ => return None,
    })
}

fn hint_imm(a: &Args) -> R {
    a.exact(1)?;
    let n = a.imm_in(0, 0, 127)? as u32;
    Ok(0xd503201f | (n << 5))
}

fn bti(a: &Args) -> R {
    a.between(0, 1)?;
    let n = if a.is_empty() {
        32
    } else {
        match a.name(0)?.as_str() {
            "c" => 34,
            "j" => 36,
            "jc" => 38,
            _ => return Err("invalid BTI target (expected c, j or jc)".into()),
        }
    };
    Ok(0xd503201f | (n << 5))
}

fn csync(a: &Args, feat: Features, n: u32) -> R {
    a.need_feat(feat)?;
    a.exact(1)?;
    if a.name(0)? != "csync" {
        return Err("expected `csync`".into());
    }
    Ok(0xd503201f | (n << 5))
}

fn clrex(a: &Args) -> R {
    a.between(0, 1)?;
    let crm = if a.len() == 1 {
        a.imm_in(0, 0, 15)? as u32
    } else {
        15
    };
    Ok(0xd503305f | (crm << 8))
}

fn barrier_crm(a: &Args, i: usize) -> Result<u32, String> {
    if a.is_expr(i) && a.expr(i)?.as_name().is_none() {
        return Ok(a.imm_in(i, 0, 15)? as u32);
    }
    let n = a.name(i)?;
    sysregs::barrier(&n).ok_or_else(|| "invalid barrier option name".to_string())
}

/// `dsb`: the plain barriers plus the `nXS` variants (FEAT_XS).
fn dsb(a: &Args) -> R {
    a.exact(1)?;
    let nxs = if a.is_expr(0) && a.expr(0)?.as_name().is_none() {
        let v = a.imm(0)?;
        matches!(v, 16 | 20 | 24 | 28).then_some(v as u32)
    } else {
        match a.name(0)?.as_str() {
            "oshnxs" => Some(16),
            "nshnxs" => Some(20),
            "ishnxs" => Some(24),
            "synxs" => Some(28),
            _ => None,
        }
    };
    match nxs {
        Some(v) => {
            a.need_feat(Features::XS)?;
            Ok(0xd503323f | (((v - 16) / 4) << 10))
        }
        None => barrier(a, 0xd503309f),
    }
}

fn barrier(a: &Args, base: u32) -> R {
    a.exact(1)?;
    Ok(base | (barrier_crm(a, 0)? << 8))
}

fn isb(a: &Args) -> R {
    a.between(0, 1)?;
    let crm = if a.is_empty()
        || a.expr(0)?
            .as_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("sy"))
    {
        15
    } else if a.expr(0)?.as_name().is_some() {
        return Err("'sy' or #imm operand expected".into());
    } else {
        a.imm_in(0, 0, 15)? as u32
    };
    Ok(0xd50330df | (crm << 8))
}

/// `udf #imm16`: a permanently undefined instruction.
fn exception_udf(a: &Args) -> R {
    a.exact(1)?;
    Ok(a.imm_in(0, 0, 65535)? as u32)
}

fn exception(a: &Args, base: u32, required: bool) -> R {
    a.between(required as usize, 1)?;
    let imm = if a.len() == 1 {
        a.imm_in(0, 0, 65535)? as u32
    } else {
        0
    };
    Ok(base | (imm << 5))
}

fn mrs(a: &Args) -> R {
    a.exact(2)?;
    let t = a.x_zr(0)?;
    let name = a
        .name(1)
        .map_err(|_| "expected readable system register".to_string())?;
    let (enc, access, feat) =
        sysregs::sysreg(&name).ok_or_else(|| "expected readable system register".to_string())?;
    if access & 1 == 0 {
        return Err("expected readable system register".into());
    }
    sysregs::feature_ok(a.cx.feats, feat)?;
    Ok(0xd5300000 | (enc << 5) | t)
}

/// CRm (without the value bit) of the SME PSTATE fields.
fn svcr_crm(name: &str) -> Option<u32> {
    match name {
        "svcrsm" => Some(2),
        "svcrza" => Some(4),
        "svcrsmza" => Some(6),
        _ => None,
    }
}

/// `smstart`/`smstop [sm|za]`: `msr svcr{sm,za,smza}, #value`.
fn smstart(a: &Args, value: u32) -> R {
    a.between(0, 1)?;
    let crm = if a.is_empty() {
        6
    } else {
        match a.name(0)?.to_ascii_lowercase().as_str() {
            "sm" => 2,
            "za" => 4,
            _ => return Err("expected 'sm' or 'za'".into()),
        }
    };
    Ok(0xd503403f | (3 << 16) | ((crm | value) << 8) | (3 << 5))
}

fn msr(a: &Args) -> R {
    a.exact(2)?;
    let name = a
        .name(0)
        .map_err(|_| "expected writable system register or pstate".to_string())?;
    if a.is_expr(1) {
        // msr pstatefield, #imm
        if let Some(crm) = svcr_crm(&name) {
            a.need_feat(Features::SME)?;
            let imm = a.imm_in(1, 0, 1)? as u32;
            return Ok(0xd503403f | (3 << 16) | ((crm | imm) << 8) | (3 << 5));
        }
        let (op1, op2, max, feat) = sysregs::pstate(&name)
            .ok_or_else(|| "expected writable system register or pstate".to_string())?;
        sysregs::feature_ok(a.cx.feats, feat)?;
        let imm = a.imm_in(1, 0, max as i128)? as u32;
        return Ok(0xd500401f | (op1 << 16) | (imm << 8) | (op2 << 5));
    }
    let t = a.x_zr(1)?;
    let (enc, access, feat) = sysregs::sysreg(&name)
        .ok_or_else(|| "expected writable system register or pstate".to_string())?;
    if access & 2 == 0 {
        return Err("expected writable system register or pstate".into());
    }
    sysregs::feature_ok(a.cx.feats, feat)?;
    Ok(0xd5100000 | (enc << 5) | t)
}

fn sys(a: &Args) -> R {
    a.between(4, 5)?;
    let op1 = a.imm_in(0, 0, 7)? as u32;
    let crn = a.creg(1)?;
    let crm = a.creg(2)?;
    let op2 = a.imm_in(3, 0, 7)? as u32;
    let t = if a.len() == 5 { a.x_zr(4)? } else { 31 };
    Ok(0xd5080000 | (op1 << 16) | (crn << 12) | (crm << 8) | (op2 << 5) | t)
}

fn sysl(a: &Args) -> R {
    a.exact(5)?;
    let t = a.x_zr(0)?;
    let op1 = a.imm_in(1, 0, 7)? as u32;
    let crn = a.creg(2)?;
    let crm = a.creg(3)?;
    let op2 = a.imm_in(4, 0, 7)? as u32;
    Ok(0xd5280000 | (op1 << 16) | (crn << 12) | (crm << 8) | (op2 << 5) | t)
}

fn sys_alias(a: &Args, inst: &str) -> R {
    a.between(1, 2)?;
    let name = a.name(0)?;
    let (op1, crn, crm, op2, takes_reg, feat) = sysregs::sysop(inst, &name)
        .ok_or_else(|| format!("invalid operand for {} instruction", inst.to_uppercase()))?;
    sysregs::feature_ok(a.cx.feats, feat)?;
    // With FEAT_TLBID the broadcast invalidations take an optional register.
    let optional_reg = inst == "tlbi" && a.cx.feats.contains(Features::TLBID) && {
        let base = name.strip_suffix("nxs").unwrap_or(&name);
        (base.ends_with("is") || base.ends_with("os")) && !base.starts_with("paall")
    };
    let t = if a.len() == 2 {
        if !takes_reg && !optional_reg {
            return Err(format!("specified {inst} op does not use a register"));
        }
        a.x_zr(1)?
    } else {
        if takes_reg {
            return Err(format!("specified {inst} op requires a register"));
        }
        31
    };
    Ok(0xd5080000 | (op1 << 16) | (crn << 12) | (crm << 8) | (op2 << 5) | t)
}

fn flagm0(a: &Args, w: u32) -> R {
    a.need_feat(Features::FLAGM)?;
    a.exact(0)?;
    Ok(w)
}

fn setf(a: &Args, base: u32) -> R {
    a.need_feat(Features::FLAGM)?;
    a.exact(1)?;
    Ok(base | rn(a.w_zr(0)?))
}

fn rmif(a: &Args) -> R {
    a.need_feat(Features::FLAGM)?;
    a.exact(3)?;
    let n = a.x_zr(0)?;
    let sh = a.imm_in(1, 0, 63)? as u32;
    let mask = a.imm_in(2, 0, 15)? as u32;
    Ok(0xba000400 | (sh << 15) | rn(n) | mask)
}

fn pauth0(a: &Args, w: u32) -> R {
    a.need_feat(Features::PAUTH)?;
    a.exact(0)?;
    Ok(w)
}

fn pauth_z(a: &Args, base: u32) -> R {
    a.need_feat(Features::PAUTH)?;
    a.exact(1)?;
    Ok(base | rn(a.x_zr(0)?))
}

fn pauth_br(a: &Args, base: u32) -> R {
    a.need_feat(Features::PAUTH)?;
    a.exact(2)?;
    let n = a.x_zr(0)?;
    let m = a.x_sp(1)?;
    Ok(base | rn(n) | m)
}

fn pauth_dp(a: &Args, base: u32) -> R {
    a.need_feat(Features::PAUTH)?;
    a.exact(2)?;
    let d = a.x_zr(0)?;
    let n = a.x_sp(1)?;
    Ok(base | rn(n) | rd(d))
}

fn pauth_dz(a: &Args, base: u32) -> R {
    a.need_feat(Features::PAUTH)?;
    a.exact(1)?;
    Ok(base | rd(a.x_zr(0)?))
}

fn pacga(a: &Args) -> R {
    a.need_feat(Features::PAUTH)?;
    a.exact(3)?;
    let d = a.x_zr(0)?;
    let n = a.x_zr(1)?;
    let m = a.x_sp(2)?;
    Ok(0x9ac03000 | rm(m) | rn(n) | rd(d))
}

#[allow(dead_code)]
fn unused(_: &Operand) -> &'static str {
    ERR_OPS
}

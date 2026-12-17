//! System register, SYS-alias operand and barrier-option tables.

use super::features::Features;

mod table {
    include!("sysregs_table.rs");
}
#[allow(clippy::type_complexity)]
mod ops {
    include!("sysops_table.rs");
}

/// Whether the feature named in a generated table (`""` for none) is enabled.
pub fn feature_ok(feats: Features, name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Ok(());
    }
    // `a+b` requires both, `a|b` either.
    let ok = name.split('|').any(|alt| {
        alt.split('+')
            .all(|n| Features::lookup(n).is_ok_and(|f| feats.contains(f)))
    });
    if ok {
        Ok(())
    } else {
        Err(format!(
            "instruction requires: {}",
            name.replace('+', ", ").replace('|', " or ")
        ))
    }
}

/// System register by name: (encoding bits [19:5], access bits, feature).
pub fn sysreg(name: &str) -> Option<(u32, u8, &'static str)> {
    let lower = name.to_ascii_lowercase();
    if let Some(r) = table::SYSREGS.iter().find(|r| r.0 == lower) {
        return Some((r.1 as u32, r.2, r.3));
    }
    // Generic form: s<op0>_<op1>_c<n>_c<m>_<op2>.
    let rest = lower.strip_prefix('s')?;
    let parts: Vec<&str> = rest.split('_').collect();
    if parts.len() != 5 {
        return None;
    }
    let num = |s: &str, max: u32| s.parse::<u32>().ok().filter(|v| *v <= max);
    let op0 = num(parts[0], 3)?;
    let op1 = num(parts[1], 7)?;
    let crn = num(parts[2].strip_prefix('c')?, 15)?;
    let crm = num(parts[3].strip_prefix('c')?, 15)?;
    let op2 = num(parts[4], 7)?;
    if op0 < 2 {
        return None;
    }
    Some((
        ((op0 - 2) << 14) | (op1 << 11) | (crn << 7) | (crm << 3) | op2,
        3,
        "",
    ))
}

/// A `dc`/`ic`/`at`/`tlbi`/... operand: (op1, CRn, CRm, op2, takes register, feature).
pub fn sysop(inst: &str, name: &str) -> Option<(u32, u32, u32, u32, bool, &'static str)> {
    let lower = name.to_ascii_lowercase();
    ops::SYSOPS
        .iter()
        .find(|o| o.0 == inst && o.1 == lower)
        .map(|o| (o.2 as u32, o.3 as u32, o.4 as u32, o.5 as u32, o.6, o.7))
}

/// Barrier option name to CRm value.
pub fn barrier(name: &str) -> Option<u32> {
    Some(match name {
        "oshld" => 1,
        "oshst" => 2,
        "osh" => 3,
        "nshld" => 5,
        "nshst" => 6,
        "nsh" => 7,
        "ishld" => 9,
        "ishst" => 10,
        "ish" => 11,
        "ld" => 13,
        "st" => 14,
        "sy" => 15,
        _ => return None,
    })
}

/// PSTATE field: (op1, op2, max immediate, feature).
pub fn pstate(name: &str) -> Option<(u32, u32, u32, &'static str)> {
    Some(match name {
        "uao" => (0, 3, 15, "uaops"),
        "pan" => (0, 4, 15, "pan"),
        "spsel" => (0, 5, 15, ""),
        "allint" => (1, 0, 1, "nmi"),
        "ssbs" => (3, 1, 15, "ssbs"),
        "dit" => (3, 2, 15, "dit"),
        "tco" => (3, 4, 15, "mte"),
        "daifset" => (3, 6, 15, ""),
        "daifclr" => (3, 7, 15, ""),
        _ => return None,
    })
}

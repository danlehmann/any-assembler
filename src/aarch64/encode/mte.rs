//! Memory Tagging Extension (FEAT_MTE) instructions.

use super::ldst::{mem_operand, sext};
use super::{Args, ERR_OPS, R, rd, rm, rn};
use crate::aarch64::features::Features;
use crate::aarch64::parser::MemOff;

pub(super) fn encode(a: &Args, m: &str) -> R {
    a.need_feat(Features::MTE)?;
    match m {
        "irg" => {
            a.between(2, 3)?;
            let d = a.x_sp(0)?;
            let n = a.x_sp(1)?;
            let k = if a.len() == 3 { a.x_zr(2)? } else { 31 };
            Ok(0x9ac01000 | rm(k) | rn(n) | rd(d))
        }
        "gmi" => {
            a.exact(3)?;
            Ok(0x9ac01400 | rm(a.x_zr(2)?) | rn(a.x_sp(1)?) | rd(a.x_zr(0)?))
        }
        "addg" | "subg" => {
            a.exact(4)?;
            let d = a.x_sp(0)?;
            let n = a.x_sp(1)?;
            let off = a.imm(2)?;
            if off % 16 != 0 || !(0..=1008).contains(&off) {
                return Err("offset must be a multiple of 16 in range [0, 1008]".into());
            }
            let tag = a.imm_in(3, 0, 15)? as u32;
            let base = if m == "addg" { 0x91800000 } else { 0xd1800000 };
            Ok(base | (((off / 16) as u32) << 16) | (tag << 10) | rn(n) | rd(d))
        }
        "subp" | "subps" => {
            a.exact(3)?;
            let base = if m == "subp" { 0x9ac00000 } else { 0xbac00000 };
            Ok(base | rm(a.x_sp(2)?) | rn(a.x_sp(1)?) | rd(a.x_zr(0)?))
        }
        "cmpp" => {
            a.exact(2)?;
            Ok(0xbac0001f | rm(a.x_sp(1)?) | rn(a.x_sp(0)?))
        }
        "stg" | "stzg" | "st2g" | "stz2g" | "ldg" => single(a, m),
        "stgp" => stgp(a),
        _ => {
            // ldgm / stgm / stzgm: [Xn|sp] only.
            a.exact(2)?;
            let t = a.x_zr(0)?;
            let addr = mem_operand(a, 1)?;
            if addr.post.is_some() || addr.pre || !matches!(addr.off, MemOff::None) {
                return Err(ERR_OPS.into());
            }
            let base = match m {
                "ldgm" => 0xd9e00000,
                "stgm" => 0xd9a00000,
                _ => 0xd9200000,
            };
            Ok(base | rn(addr.base.num as u32) | rd(t))
        }
    }
}

/// Offset of a memory operand scaled by 16: `(imm, mode)` with mode 0 =
/// signed offset, 1 = post-index, 3 = pre-index.
fn tag_offset(
    a: &Args,
    addr: &crate::aarch64::encode::ldst::Addr,
    bits: u32,
) -> Result<(u32, u32), String> {
    let (v, mode) = if let Some(p) = addr.post {
        (a.imm(p)?, 1)
    } else {
        let v = match addr.off {
            MemOff::None => 0,
            MemOff::Imm(e) => {
                let val = (a.cx.ev)(e)?;
                if val.reloc.is_some() {
                    return Err("relocation specifier not allowed here".into());
                }
                val.v
            }
            MemOff::Reg { .. } => return Err(ERR_OPS.into()),
        };
        (v, if addr.pre { 3 } else { 0 })
    };
    if v % 16 != 0 || !sext(v / 16, bits) {
        let half = 16i128 << (bits - 1);
        return Err(format!(
            "index must be a multiple of 16 in range [{}, {}]",
            -half,
            half - 16
        ));
    }
    Ok((((v / 16) as u32) & ((1 << bits) - 1), mode))
}

fn single(a: &Args, m: &str) -> R {
    a.exact(if a.ops.len() == 3 { 3 } else { 2 })?;
    let t = a.x_sp(0)?;
    let addr = mem_operand(a, 1)?;
    let (imm, mode) = tag_offset(a, &addr, 9)?;
    let n = addr.base.num as u32;
    if m == "ldg" {
        if mode != 0 {
            return Err(ERR_OPS.into());
        }
        return Ok(0xd9600000 | (imm << 12) | rn(n) | rd(t));
    }
    let op = match m {
        "stg" => 0xd9200000,
        "stzg" => 0xd9600000,
        "st2g" => 0xd9a00000,
        _ => 0xd9e00000,
    };
    let mode_bits = match mode {
        1 => 0x400,
        3 => 0xc00,
        _ => 0x800,
    };
    Ok(op | mode_bits | (imm << 12) | rn(n) | rd(t))
}

fn stgp(a: &Args) -> R {
    a.between(3, 4)?;
    let t1 = a.x_zr(0)?;
    let t2 = a.x_zr(1)?;
    let addr = mem_operand(a, 2)?;
    let (imm, mode) = tag_offset(a, &addr, 7)?;
    let base = match mode {
        1 => 0x68800000,
        3 => 0x69800000,
        _ => 0x69000000,
    };
    Ok(base | (imm << 15) | (t2 << 10) | rn(addr.base.num as u32) | rd(t1))
}

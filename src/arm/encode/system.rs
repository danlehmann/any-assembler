//! System and exception-handling instructions, shared by ARM and Thumb state:
//! CPS, RFE, SRS, HVC, SMC, ERET, BXJ and the speculation barriers SSBB,
//! PSSBB and CSDB.  The encodings follow LLVM's assembler (checked against
//! `llc` for every operand form); which CPUs have each instruction is
//! decided in [`super::arch`].

use super::EncodedInst;
use crate::arm::ast::*;
use crate::error::AsmError;

/// Whether this module encodes `m`.
pub(super) fn is_system(m: Mnemonic) -> bool {
    use Mnemonic::*;
    matches!(
        m,
        Cps | Cpsie
            | Cpsid
            | Setend
            | Rfe
            | Rfeia
            | Rfeib
            | Rfeda
            | Rfedb
            | Srs
            | Srsia
            | Srsib
            | Srsda
            | Srsdb
            | Hvc
            | Smc
            | Eret
            | Bxj
            | Ssbb
            | Pssbb
            | Csdb
    )
}

/// Encodes a system instruction for `isa`.
pub(super) fn encode(inst: &Instruction, isa: Isa) -> Result<EncodedInst, AsmError> {
    use Mnemonic::*;
    let line = inst.line;
    let cond = u32::from(inst.condition.unwrap_or(Condition::Al).bits()) << 28;
    let thumb = isa == Isa::Thumb;
    // These have no `.w` spelling in Thumb (it is their only encoding).
    if thumb
        && inst.wide
        && matches!(
            inst.mnemonic,
            Eret | Rfe | Rfeia | Rfeib | Rfeda | Rfedb | Srs | Srsia | Srsib | Srsda | Srsdb
        )
    {
        return Err(AsmError::new(line, "no .w spelling of this instruction"));
    }
    let wide = |hw1: u32, hw2: u32| EncodedInst::W32(hw2 << 16 | hw1);
    match inst.mnemonic {
        Cps | Cpsie | Cpsid => encode_cps(inst, isa),
        Setend => match inst.operands.as_slice() {
            [Operand::Expr(Expr::Symbol(s))] if s.eq_ignore_ascii_case("be") => {
                Ok(EncodedInst::W16(0xB658))
            }
            [Operand::Expr(Expr::Symbol(s))] if s.eq_ignore_ascii_case("le") => {
                Ok(EncodedInst::W16(0xB650))
            }
            _ => Err(AsmError::new(line, "SETEND: need BE or LE")),
        },
        Ssbb => Ok(if thumb {
            wide(0xF3BF, 0x8F40)
        } else {
            EncodedInst::W32(0xF57F_F040)
        }),
        Pssbb => Ok(if thumb {
            wide(0xF3BF, 0x8F44)
        } else {
            EncodedInst::W32(0xF57F_F044)
        }),
        Csdb => Ok(if thumb {
            wide(0xF3AF, 0x8014)
        } else {
            EncodedInst::W32(cond | 0x0320_F014)
        }),
        Eret => Ok(if thumb {
            wide(0xF3DE, 0x8F00)
        } else {
            EncodedInst::W32(cond | 0x0160_006E)
        }),
        Bxj => match inst.operands.as_slice() {
            [Operand::Reg(rm)] if !(thumb && matches!(rm, 13 | 15)) => Ok(if thumb {
                wide(0xF3C0 | u32::from(*rm), 0x8F00)
            } else {
                EncodedInst::W32(cond | 0x012F_FF20 | u32::from(*rm))
            }),
            _ => Err(AsmError::new(line, "BXJ: need a register")),
        },
        Hvc => match inst.operands.as_slice() {
            [Operand::Imm(imm)] if (0..=0xFFFF).contains(imm) => {
                let imm = *imm as u32;
                Ok(if thumb {
                    wide(0xF7E0 | (imm >> 12), 0x8000 | (imm & 0xFFF))
                } else {
                    EncodedInst::W32(0xE140_0070 | ((imm >> 4) << 8) | (imm & 0xF))
                })
            }
            _ => Err(AsmError::new(line, "HVC: need an immediate 0..65535")),
        },
        Smc => match inst.operands.as_slice() {
            [Operand::Imm(imm)] if (0..=15).contains(imm) => {
                let imm = *imm as u32;
                Ok(if thumb {
                    wide(0xF7F0 | imm, 0x8000)
                } else {
                    EncodedInst::W32(cond | 0x0160_0070 | imm)
                })
            }
            _ => Err(AsmError::new(line, "SMC: need an immediate 0..15")),
        },
        Rfe | Rfeia | Rfeib | Rfeda | Rfedb => {
            let [Operand::Reg(rn)] = inst.operands.as_slice() else {
                return Err(AsmError::new(line, "RFE: need a base register"));
            };
            let (before, up) = match inst.mnemonic {
                Rfeib => (true, true),
                Rfeda => (false, false),
                Rfedb => (true, false),
                _ => (false, true),
            };
            let w = u32::from(inst.writeback);
            Ok(if thumb {
                let base = if up { 0xE990 } else { 0xE810 };
                wide(base | (w << 5) | u32::from(*rn), 0xC000)
            } else {
                EncodedInst::W32(
                    0xF810_0A00
                        | (u32::from(before) << 24)
                        | (u32::from(up) << 23)
                        | (w << 21)
                        | (u32::from(*rn) << 16),
                )
            })
        }
        Srs | Srsia | Srsib | Srsda | Srsdb => {
            let [Operand::Imm(mode)] = inst.operands.as_slice() else {
                return Err(AsmError::new(line, "SRS: need a mode number"));
            };
            if !(0..=31).contains(mode) {
                return Err(AsmError::new(line, "SRS: mode must be 0..31"));
            }
            let mode = *mode as u32;
            let (before, up) = match inst.mnemonic {
                Srsib => (true, true),
                Srsda => (false, false),
                Srsdb => (true, false),
                _ => (false, true),
            };
            let w = u32::from(inst.writeback);
            Ok(if thumb {
                let base = if up { 0xE98D } else { 0xE80D };
                wide(base | (w << 5), 0xC000 | mode)
            } else {
                EncodedInst::W32(
                    0xF84D_0500
                        | (u32::from(before) << 24)
                        | (u32::from(up) << 23)
                        | (w << 21)
                        | mode,
                )
            })
        }
        _ => Err(AsmError::new(line, "not a system instruction")),
    }
}

/// CPS, CPSIE and CPSID: `cps #mode`, `cpsie iaf`, `cpsid iaf, #mode`.  A
/// bare `cpsie` or `cpsid` is, as in LLVM, `cps #2` and `cps #3`.
pub(super) fn encode_cps(inst: &Instruction, isa: Isa) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (flags, mode) = match inst.operands.as_slice() {
        // `cpsie.w` and `cpsid.w` need their flags: the bare spelling is
        // an alias that exists only without a width.
        [] if inst.mnemonic != Mnemonic::Cps && !(isa == Isa::Thumb && inst.wide) => (
            None,
            Some(if inst.mnemonic == Mnemonic::Cpsie {
                2
            } else {
                3
            }),
        ),
        [Operand::Imm(mode)] if inst.mnemonic == Mnemonic::Cps => (None, Some(*mode)),
        [Operand::Expr(Expr::Symbol(flags))] => (Some(flags.as_str()), None),
        [Operand::Expr(Expr::Symbol(flags)), Operand::Imm(mode)] => {
            (Some(flags.as_str()), Some(*mode))
        }
        _ => {
            return Err(AsmError::new(
                line,
                "CPS: need interrupt flags and/or a mode",
            ));
        }
    };
    let imod = match inst.mnemonic {
        Mnemonic::Cpsie => 2u32,
        Mnemonic::Cpsid => 3,
        _ => 0,
    };
    // Flags are a, i and f, each at most once, and the interrupt-enable
    // forms need some; a bare `cps` takes a mode alone.
    let mut aif = 0u32;
    if let Some(flags) = flags {
        if flags.is_empty() {
            return Err(AsmError::new(line, "CPS: need interrupt flags"));
        }
        for ch in flags.chars() {
            let bit = match ch.to_ascii_lowercase() {
                'a' => 4,
                'i' => 2,
                'f' => 1,
                _ => return Err(AsmError::new(line, format!("CPS: unknown flag '{ch}'"))),
            };
            if aif & bit != 0 {
                return Err(AsmError::new(line, "CPS: repeated flag"));
            }
            aif |= bit;
        }
    } else if inst.mnemonic == Mnemonic::Cps && mode.is_none() {
        return Err(AsmError::new(line, "CPS: need a mode"));
    }
    if inst.mnemonic == Mnemonic::Cps && flags.is_some() {
        return Err(AsmError::new(line, "CPS: takes only a mode"));
    }
    if let Some(mode) = mode
        && !(0..=31).contains(&mode)
    {
        // LLVM masks the mode of `cpsie i, #mode` in Thumb state to five
        // bits without a diagnostic; this rejects it as the A32 form does.
        return Err(AsmError::new(line, "CPS: mode must be 0..31"));
    }
    let has_mode = mode.is_some();
    let imod = if has_mode && flags.is_none() { 0 } else { imod };
    match isa {
        Isa::Thumb => {
            // The 16-bit form has flags only.
            if !inst.wide && !has_mode && imod != 0 {
                let im = u16::from(imod == 3);
                return Ok(EncodedInst::W16(0xB660 | (im << 4) | aif as u16));
            }
            let mode = mode.unwrap_or(0) as u32 & 0x1F;
            let hw2 = 0x8000 | (imod << 9) | (u32::from(has_mode) << 8) | (aif << 5) | mode;
            Ok(EncodedInst::W32(hw2 << 16 | 0xF3AF))
        }
        Isa::A32 => {
            let mode = mode.unwrap_or(0) as u32;
            Ok(EncodedInst::W32(
                0xF100_0000 | (imod << 18) | (u32::from(has_mode) << 17) | (aif << 6) | mode,
            ))
        }
    }
}

/// The option of DMB, DSB and ISB: a name or `#0..15`, defaulting to `sy`.
/// As in LLVM, ISB takes only `sy` among the names, and the `ld` options
/// (which are newer than this LLVM's assembler) do not exist.
pub(super) fn barrier_option(inst: &Instruction) -> Result<u32, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [] => Ok(0xF),
        [Operand::Expr(Expr::Symbol(name))] => {
            let upper = name.to_ascii_uppercase();
            let option = match upper.as_str() {
                "SY" => 0xF,
                _ if inst.mnemonic == Mnemonic::Isb => {
                    return Err(AsmError::new(line, "ISB: the option must be SY or #0..15"));
                }
                "ST" => 0xE,
                "ISH" | "SH" => 0xB,
                "ISHST" | "SHST" => 0xA,
                "NSH" | "UN" => 0x7,
                "NSHST" | "UNST" => 0x6,
                "OSH" => 0x3,
                "OSHST" => 0x2,
                _ => {
                    return Err(AsmError::new(
                        line,
                        format!("unknown barrier option: {name}"),
                    ));
                }
            };
            Ok(option)
        }
        [Operand::Imm(n)] if (0..=15).contains(n) => Ok(*n as u32),
        [Operand::Imm(_)] => Err(AsmError::new(line, "barrier option must be 0..15")),
        _ => Err(AsmError::new(line, "barrier: need an option")),
    }
}

/// The option of DBG: `#0..15`.
pub(super) fn dbg_option(inst: &Instruction) -> Result<u32, AsmError> {
    match inst.operands.as_slice() {
        [Operand::Imm(n)] if (0..=15).contains(n) => Ok(*n as u32),
        [Operand::Imm(_)] => Err(AsmError::new(inst.line, "DBG: the option must be 0..15")),
        _ => Err(AsmError::new(inst.line, "DBG: need #option")),
    }
}

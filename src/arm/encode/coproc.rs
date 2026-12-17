//! Coprocessor instructions: MCR, MRC, MCRR, MRRC, CDP, LDC and STC and
//! their `2` forms.  They are the same words in ARM and Thumb state (with
//! the condition field fixed at "always" in Thumb); LLVM takes them on every
//! supported CPU except the ARMv4T Thumb one.

use super::EncodedInst;
use super::bits::split_offset;
use crate::arm::ast::*;
use crate::error::AsmError;

/// Whether this module encodes `m`.
pub(super) fn is_coprocessor(m: Mnemonic) -> bool {
    use Mnemonic::*;
    matches!(
        m,
        Mcr | Mcr2
            | Mrc
            | Mrc2
            | Mcrr
            | Mcrr2
            | Mrrc
            | Mrrc2
            | Cdp
            | Cdp2
            | Ldc
            | Ldcl
            | Ldc2
            | Ldc2l
            | Stc
            | Stcl
            | Stc2
            | Stc2l
    )
}

/// Whether the instruction is one of the unconditional `2` forms.
fn is_unconditional_form(m: Mnemonic) -> bool {
    use Mnemonic::*;
    matches!(
        m,
        Mcr2 | Mrc2 | Mcrr2 | Mrrc2 | Cdp2 | Ldc2 | Ldc2l | Stc2 | Stc2l
    )
}

/// A number in `0..=max` from an immediate operand.
fn field(operand: &Operand, max: i64, what: &str, line: usize) -> Result<u32, AsmError> {
    match operand {
        Operand::Imm(n) if (0..=max).contains(n) => Ok(*n as u32),
        _ => Err(AsmError::new(
            line,
            format!("{what} must be a number 0..{max}"),
        )),
    }
}

fn register(operand: &Operand, line: usize) -> Result<u32, AsmError> {
    match operand {
        Operand::Reg(r) => Ok(u32::from(*r)),
        _ => Err(AsmError::new(line, "expected a register")),
    }
}

/// Encodes a coprocessor instruction for `isa`.
pub(super) fn encode(inst: &Instruction, isa: Isa) -> Result<EncodedInst, AsmError> {
    use Mnemonic::*;
    let line = inst.line;
    let two = is_unconditional_form(inst.mnemonic);
    // The condition of an `.2` form is fixed; Thumb has none to give.
    let cond: u32 = match (isa, two) {
        (_, true) => 0xF,
        (Isa::Thumb, false) => 0xE,
        (Isa::A32, false) => u32::from(inst.condition.unwrap_or(Condition::Al).bits()),
    };
    let ops = inst.operands.as_slice();
    let word = match inst.mnemonic {
        Mcr | Mcr2 | Mrc | Mrc2 => {
            let (cp, opc1, rt, crn, crm, opc2) = match ops {
                [cp, opc1, rt, crn, crm] => (cp, opc1, rt, crn, crm, None),
                [cp, opc1, rt, crn, crm, opc2] => (cp, opc1, rt, crn, crm, Some(opc2)),
                _ => {
                    return Err(AsmError::new(
                        line,
                        "need coprocessor, opcode, register, CRn, CRm[, opcode]",
                    ));
                }
            };
            let load = matches!(inst.mnemonic, Mrc | Mrc2);
            // MRC to APSR_nzcv is a load to R15, and the only way to name it.
            let rt = match (rt, load) {
                (Operand::ApsrNzcv, true) => 15,
                (Operand::Reg(15), true) => {
                    return Err(AsmError::new(
                        line,
                        "use APSR_nzcv, not PC, as the destination",
                    ));
                }
                _ => register(rt, line)?,
            };
            let opc2 = match opc2 {
                Some(operand) => field(operand, 7, "opcode", line)?,
                None => 0,
            };
            (cond << 28)
                | (0xE << 24)
                | (field(opc1, 7, "opcode", line)? << 21)
                | (u32::from(load) << 20)
                | (field(crn, 15, "register", line)? << 16)
                | (rt << 12)
                | (field(cp, 15, "coprocessor", line)? << 8)
                | (opc2 << 5)
                | (1 << 4)
                | field(crm, 15, "register", line)?
        }
        Mcrr | Mcrr2 | Mrrc | Mrrc2 => {
            let [cp, opc1, rt, rt2, crm] = ops else {
                return Err(AsmError::new(
                    line,
                    "need coprocessor, opcode, Rt, Rt2, CRm",
                ));
            };
            if isa == Isa::A32 && (*rt == Operand::Reg(15) || *rt2 == Operand::Reg(15)) {
                return Err(AsmError::new(line, "PC is not a valid register here"));
            }
            let load = matches!(inst.mnemonic, Mrrc | Mrrc2);
            (cond << 28)
                | (0xC4 << 20)
                | (u32::from(load) << 20)
                | (register(rt2, line)? << 16)
                | (register(rt, line)? << 12)
                | (field(cp, 15, "coprocessor", line)? << 8)
                | (field(opc1, 15, "opcode", line)? << 4)
                | field(crm, 15, "register", line)?
        }
        Cdp | Cdp2 => {
            let [cp, opc1, crd, crn, crm, opc2] = ops else {
                return Err(AsmError::new(
                    line,
                    "need coprocessor, opcode, CRd, CRn, CRm, opcode",
                ));
            };
            let opc2 = field(opc2, 7, "opcode", line)?;
            (cond << 28)
                | (0xE << 24)
                | (field(opc1, 15, "opcode", line)? << 20)
                | (field(crn, 15, "register", line)? << 16)
                | (field(crd, 15, "register", line)? << 12)
                | (field(cp, 15, "coprocessor", line)? << 8)
                | (opc2 << 5)
                | field(crm, 15, "register", line)?
        }
        _ => {
            let [
                cp,
                crd,
                Operand::Memory {
                    base,
                    offset: MemOffset::Imm(offset),
                    pre_index,
                    writeback,
                },
            ] = ops
            else {
                return Err(AsmError::new(line, "need coprocessor, CRd, [Rn, #offset]"));
            };
            let load = matches!(inst.mnemonic, Ldc | Ldcl | Ldc2 | Ldc2l);
            let long = matches!(inst.mnemonic, Ldcl | Ldc2l | Stcl | Stc2l);
            // `[Rn], {option}` is the unindexed form: U set, the option
            // in place of the offset.
            let (add, imm8) = if !*pre_index && !*writeback {
                (true, *offset as u32)
            } else {
                let (add, magnitude) = split_offset(*offset);
                if magnitude % 4 != 0 || magnitude / 4 > 255 {
                    return Err(AsmError::new(
                        line,
                        "the offset must be a multiple of 4 up to 1020",
                    ));
                }
                (add, magnitude / 4)
            };
            (cond << 28)
                | (0b110 << 25)
                | (u32::from(*pre_index) << 24)
                | (u32::from(add) << 23)
                | (u32::from(long) << 22)
                | (u32::from(*writeback) << 21)
                | (u32::from(load) << 20)
                | (u32::from(*base) << 16)
                | (field(crd, 15, "register", line)? << 12)
                | (field(cp, 15, "coprocessor", line)? << 8)
                | imm8
        }
    };
    Ok(match isa {
        Isa::A32 => EncodedInst::W32(word),
        Isa::Thumb => EncodedInst::W32((word & 0xFFFF) << 16 | word >> 16),
    })
}

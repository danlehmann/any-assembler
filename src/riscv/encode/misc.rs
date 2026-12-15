//! The remaining scalar extensions with 32-bit instructions: Zicond, Zicbom,
//! Zicbop, Zicboz, Zihintntl, Zawrs, Zacas, Zabha, Zimop, Zicfiss, Zicfilp,
//! Zalasr, H, Svinval and Smrnmi.

use super::ext::Arch::{Both, Rv64};
use super::ext::Shape::{FenceVma, Mem0, NoOperands, Prefetch, RdMem0, Rrr, Rs1Rs2, Rs2Mem0};
use super::ext::{Insn, i, insn, r};
use super::{AsmError, Encoder, Extensions as E, Instruction, amo_word};

/// `add x0, x0, rs2`: the non-temporal locality hints.  LLVM accepts the
/// `ntl.*` aliases without Zihintntl (they are plain `add`s), so they are
/// tied to the always-on base extension.
const fn ntl(rs2: u32) -> u32 {
    r(0x33, 0, 0) | (rs2 << 20)
}

/// A Zalasr instruction: an AMO-opcode load-acquire or store-release.
const fn lasr(funct3: u32, funct7: u32) -> u32 {
    r(0x2f, funct3, funct7)
}

pub(super) const TABLE: &[Insn] = &[
    insn("czero.eqz", E::ZICOND, Both, Rrr, r(0x33, 5, 0x07)),
    insn("czero.nez", E::ZICOND, Both, Rrr, r(0x33, 7, 0x07)),
    // Cache-block operations.
    insn("cbo.inval", E::ZICBOM, Both, Mem0, i(0x0f, 2, 0)),
    insn("cbo.clean", E::ZICBOM, Both, Mem0, i(0x0f, 2, 1)),
    insn("cbo.flush", E::ZICBOM, Both, Mem0, i(0x0f, 2, 2)),
    insn("cbo.zero", E::ZICBOZ, Both, Mem0, i(0x0f, 2, 4)),
    insn("prefetch.i", E::ZICBOP, Both, Prefetch, i(0x13, 6, 0)),
    insn("prefetch.r", E::ZICBOP, Both, Prefetch, i(0x13, 6, 1)),
    insn("prefetch.w", E::ZICBOP, Both, Prefetch, i(0x13, 6, 3)),
    // Non-temporal locality hints.
    insn("ntl.p1", E::I, Both, NoOperands, ntl(2)),
    insn("ntl.pall", E::I, Both, NoOperands, ntl(3)),
    insn("ntl.s1", E::I, Both, NoOperands, ntl(4)),
    insn("ntl.all", E::I, Both, NoOperands, ntl(5)),
    // Wait-on-reservation-set.
    insn("wrs.nto", E::ZAWRS, Both, NoOperands, 0x00d0_0073),
    insn("wrs.sto", E::ZAWRS, Both, NoOperands, 0x01d0_0073),
    // Smrnmi.
    insn("mnret", E::SMRNMI, Both, NoOperands, 0x7020_0073),
    // Svinval.
    insn("sinval.vma", E::SVINVAL, Both, Rs1Rs2, r(0x73, 0, 0x0b)),
    insn("hinval.vvma", E::SVINVAL, Both, Rs1Rs2, r(0x73, 0, 0x13)),
    insn("hinval.gvma", E::SVINVAL, Both, Rs1Rs2, r(0x73, 0, 0x33)),
    insn("sfence.w.inval", E::SVINVAL, Both, NoOperands, 0x1800_0073),
    insn("sfence.inval.ir", E::SVINVAL, Both, NoOperands, 0x1810_0073),
    // Hypervisor.
    insn("hfence.vvma", E::H, Both, FenceVma, r(0x73, 0, 0x11)),
    insn("hfence.gvma", E::H, Both, FenceVma, r(0x73, 0, 0x31)),
    insn("hlv.b", E::H, Both, RdMem0, i(0x73, 4, 0x600)),
    insn("hlv.bu", E::H, Both, RdMem0, i(0x73, 4, 0x601)),
    insn("hlv.h", E::H, Both, RdMem0, i(0x73, 4, 0x640)),
    insn("hlv.hu", E::H, Both, RdMem0, i(0x73, 4, 0x641)),
    insn("hlvx.hu", E::H, Both, RdMem0, i(0x73, 4, 0x643)),
    insn("hlv.w", E::H, Both, RdMem0, i(0x73, 4, 0x680)),
    insn("hlvx.wu", E::H, Both, RdMem0, i(0x73, 4, 0x683)),
    insn("hlv.wu", E::H, Rv64, RdMem0, i(0x73, 4, 0x681)),
    insn("hlv.d", E::H, Rv64, RdMem0, i(0x73, 4, 0x6c0)),
    insn("hsv.b", E::H, Both, Rs2Mem0, r(0x73, 4, 0x31)),
    insn("hsv.h", E::H, Both, Rs2Mem0, r(0x73, 4, 0x33)),
    insn("hsv.w", E::H, Both, Rs2Mem0, r(0x73, 4, 0x35)),
    insn("hsv.d", E::H, Rv64, Rs2Mem0, r(0x73, 4, 0x37)),
    // Zalasr: load-acquire and store-release.
    insn("lb.aq", E::ZALASR, Both, RdMem0, lasr(0, 0x1a)),
    insn("lh.aq", E::ZALASR, Both, RdMem0, lasr(1, 0x1a)),
    insn("lw.aq", E::ZALASR, Both, RdMem0, lasr(2, 0x1a)),
    insn("ld.aq", E::ZALASR, Rv64, RdMem0, lasr(3, 0x1a)),
    insn("lb.aqrl", E::ZALASR, Both, RdMem0, lasr(0, 0x1b)),
    insn("lh.aqrl", E::ZALASR, Both, RdMem0, lasr(1, 0x1b)),
    insn("lw.aqrl", E::ZALASR, Both, RdMem0, lasr(2, 0x1b)),
    insn("ld.aqrl", E::ZALASR, Rv64, RdMem0, lasr(3, 0x1b)),
    insn("sb.rl", E::ZALASR, Both, Rs2Mem0, lasr(0, 0x1d)),
    insn("sh.rl", E::ZALASR, Both, Rs2Mem0, lasr(1, 0x1d)),
    insn("sw.rl", E::ZALASR, Both, Rs2Mem0, lasr(2, 0x1d)),
    insn("sd.rl", E::ZALASR, Rv64, Rs2Mem0, lasr(3, 0x1d)),
    insn("sb.aqrl", E::ZALASR, Both, Rs2Mem0, lasr(0, 0x1f)),
    insn("sh.aqrl", E::ZALASR, Both, Rs2Mem0, lasr(1, 0x1f)),
    insn("sw.aqrl", E::ZALASR, Both, Rs2Mem0, lasr(2, 0x1f)),
    insn("sd.aqrl", E::ZALASR, Rv64, Rs2Mem0, lasr(3, 0x1f)),
];

/// Instructions whose mnemonic has a variable part, or that check more than
/// one extension.
pub(super) fn encode_special(
    encoder: &mut Encoder<'_>,
    instruction: &Instruction,
) -> Option<Result<u32, AsmError>> {
    let name = instruction.mnemonic.as_str();
    match name {
        "sspush" | "sspopchk" | "ssrdp" => Some(encode_shadow_stack(encoder, instruction)),
        "lpad" => Some(encode_lpad(encoder, instruction)),
        _ if name.starts_with("mop.") => encode_mop(encoder, instruction),
        _ if name.starts_with("ssamoswap.") => Some(encode_ssamoswap(encoder, instruction)),
        _ if name.starts_with("amocas.") => Some(encode_amocas(encoder, instruction)),
        _ => encode_zabha(encoder, instruction),
    }
}

/// `mop.r.N rd, rs1` and `mop.rr.N rd, rs1, rs2` (Zimop).
fn encode_mop(
    encoder: &mut Encoder<'_>,
    instruction: &Instruction,
) -> Option<Result<u32, AsmError>> {
    let name = instruction.mnemonic.as_str();
    let (two_source, number) = if let Some(number) = name.strip_prefix("mop.rr.") {
        (true, number)
    } else {
        (false, name.strip_prefix("mop.r.")?)
    };
    let value: u32 = number.parse().ok()?;
    // LLVM spells the number without leading zeros or signs.
    if value.to_string() != number {
        return None;
    }
    let number = value;
    Some((|| {
        encoder.require_any(E::ZIMOP)?;
        let limit = if two_source { 7 } else { 31 };
        if number > limit {
            return Err(encoder.err(format!("`{name}` is not a valid MOP number")));
        }
        let rd = u32::from(encoder.reg_operand(instruction, 0)?);
        let rs1 = u32::from(encoder.reg_operand(instruction, 1)?);
        if two_source {
            encoder.expect_operands(instruction, 3)?;
            let rs2 = u32::from(encoder.reg_operand(instruction, 2)?);
            let imm = 0x820 | rs2 | ((number & 3) << 6) | ((number >> 2) << 10);
            Ok(i(0x73, 4, imm) | rd << 7 | rs1 << 15)
        } else {
            encoder.expect_operands(instruction, 2)?;
            let imm = 0x81c | (number & 3) | (((number >> 2) & 3) << 6) | ((number >> 4) << 10);
            Ok(i(0x73, 4, imm) | rd << 7 | rs1 << 15)
        }
    })())
}

/// `sspush x1|x5`, `sspopchk x1|x5` and `ssrdp rd` (Zicfiss).
fn encode_shadow_stack(
    encoder: &mut Encoder<'_>,
    instruction: &Instruction,
) -> Result<u32, AsmError> {
    encoder.require_any(E::ZICFISS)?;
    encoder.expect_operands(instruction, 1)?;
    let reg = u32::from(encoder.reg_operand(instruction, 0)?);
    let link = |encoder: &Encoder<'_>| {
        if reg == 1 || reg == 5 {
            Ok(())
        } else {
            Err(encoder.err(format!("`{}` requires x1 or x5", instruction.mnemonic)))
        }
    };
    match instruction.mnemonic.as_str() {
        "sspush" => {
            link(encoder)?;
            Ok(0xce00_4073 | reg << 20)
        }
        "sspopchk" => {
            link(encoder)?;
            Ok(0xcdc0_4073 | reg << 15)
        }
        _ => {
            if reg == 0 {
                return Err(encoder.err("`ssrdp` destination must not be x0"));
            }
            Ok(0xcdc0_4073 | reg << 7)
        }
    }
}

/// `lpad imm20` (Zicfilp), an `auipc x0`.
fn encode_lpad(encoder: &mut Encoder<'_>, instruction: &Instruction) -> Result<u32, AsmError> {
    encoder.require_any(E::ZICFILP)?;
    encoder.expect_operands(instruction, 1)?;
    let value = encoder.small_immediate(instruction, 0, 0xfffff, "label")?;
    Ok(0x17 | value << 12)
}

/// Split an AMO mnemonic's trailing `.aq`/`.rl`/`.aqrl` ordering suffix.
fn ordering(parts: &[&str]) -> Option<(bool, bool)> {
    match parts {
        [] => Some((false, false)),
        ["aq"] => Some((true, false)),
        ["rl"] => Some((false, true)),
        ["aqrl"] => Some((true, true)),
        _ => None,
    }
}

/// `rd, rs2, (rs1)` of an AMO-format instruction.
fn amo_operands(
    encoder: &mut Encoder<'_>,
    instruction: &Instruction,
) -> Result<(u8, u8, u8), AsmError> {
    encoder.expect_operands(instruction, 3)?;
    let rd = encoder.reg_operand(instruction, 0)?;
    let rs2 = encoder.reg_operand(instruction, 1)?;
    let base = encoder.zero_mem_operand(instruction, 2)?;
    Ok((rd, rs2, base))
}

/// `ssamoswap.w|d` (Zicfiss).
fn encode_ssamoswap(encoder: &mut Encoder<'_>, instruction: &Instruction) -> Result<u32, AsmError> {
    let parts: Vec<&str> = instruction.mnemonic.split('.').collect();
    let (funct3, rest) = match parts.get(1) {
        Some(&"w") => (2, &parts[2..]),
        Some(&"d") => (3, &parts[2..]),
        _ => {
            return Err(encoder.err(format!(
                "unknown RISC-V instruction `{}`",
                instruction.mnemonic
            )));
        }
    };
    let Some((aq, rl)) = ordering(rest) else {
        return Err(encoder.err(format!(
            "unknown RISC-V instruction `{}`",
            instruction.mnemonic
        )));
    };
    encoder.require_any(E::ZICFISS)?;
    if funct3 == 3 {
        encoder.require_rv64(&instruction.mnemonic)?;
    }
    let (rd, rs2, base) = amo_operands(encoder, instruction)?;
    Ok(amo_word(0x09, aq, rl, funct3, rd, base, rs2))
}

/// `amocas.b|h|w|d|q` (Zacas, with Zabha for the narrow forms).
fn encode_amocas(encoder: &mut Encoder<'_>, instruction: &Instruction) -> Result<u32, AsmError> {
    let unknown = |encoder: &Encoder<'_>| {
        encoder.err(format!(
            "unknown RISC-V instruction `{}`",
            instruction.mnemonic
        ))
    };
    let parts: Vec<&str> = instruction.mnemonic.split('.').collect();
    let width = match parts.get(1) {
        Some(&"b") => 0,
        Some(&"h") => 1,
        Some(&"w") => 2,
        Some(&"d") => 3,
        Some(&"q") => 4,
        _ => return Err(unknown(encoder)),
    };
    let Some((aq, rl)) = ordering(&parts[2..]) else {
        return Err(unknown(encoder));
    };
    encoder.require_any(E::ZACAS)?;
    if width < 2 {
        encoder.require_any(E::ZABHA)?;
    }
    if width == 4 {
        encoder.require_rv64(&instruction.mnemonic)?;
    }
    let (rd, rs2, base) = amo_operands(encoder, instruction)?;
    // Double-width compare-and-swap names an even register pair.
    let pair = width == 4 || (width == 3 && encoder.target.xlen == super::Xlen::X32);
    if pair && (rd % 2 != 0 || rs2 % 2 != 0) {
        return Err(encoder.err(format!(
            "`{}` requires even-numbered register pairs",
            instruction.mnemonic
        )));
    }
    Ok(amo_word(0x05, aq, rl, width, rd, base, rs2))
}

/// The byte and halfword AMOs of Zabha (`amoadd.b`, `amomaxu.h.aq`, ...).
fn encode_zabha(
    encoder: &mut Encoder<'_>,
    instruction: &Instruction,
) -> Option<Result<u32, AsmError>> {
    let parts: Vec<&str> = instruction.mnemonic.split('.').collect();
    let funct5 = match *parts.first()? {
        "amoswap" => 0x01,
        "amoadd" => 0x00,
        "amoxor" => 0x04,
        "amoand" => 0x0c,
        "amoor" => 0x08,
        "amomin" => 0x10,
        "amomax" => 0x14,
        "amominu" => 0x18,
        "amomaxu" => 0x1c,
        _ => return None,
    };
    let funct3 = match *parts.get(1)? {
        "b" => 0,
        "h" => 1,
        _ => return None,
    };
    let (aq, rl) = ordering(&parts[2..])?;
    Some((|| {
        encoder.require_any(E::ZABHA)?;
        let (rd, rs2, base) = amo_operands(encoder, instruction)?;
        Ok(amo_word(funct5, aq, rl, funct3, rd, base, rs2))
    })())
}

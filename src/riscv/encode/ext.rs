//! Table-driven encoding of the scalar extensions' 32-bit instructions.
//!
//! Each extension module (`bitmanip`, `crypto`, `misc`) provides a table of
//! [`Insn`]s: a mnemonic, the extensions that enable it, the XLEN it exists
//! for, an operand [`Shape`] and the fixed bits of the encoding.  This module
//! looks a mnemonic up in those tables and fills in the operand fields.

use super::{AsmError, Encoder, Expr, Extensions, Instruction, Operand, Xlen};
use super::{bitmanip, crypto, misc};

/// The register width an instruction exists for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Arch {
    Both,
    Rv32,
    Rv64,
}

/// How an instruction's operands map onto its encoding.
#[derive(Clone, Copy)]
pub(super) enum Shape {
    /// `rd, rs1, rs2`.
    Rrr,
    /// `rd, rs1`; the `rs2` field is part of the fixed bits.
    Rr,
    /// `rd, rs1, shamt` with a shift amount of XLEN bits at bit 20.
    Shamt,
    /// `rd, rs1, shamt` with a 5-bit shift amount (the `*w` forms).
    Shamt5,
    /// `rd, rs1, rs2, bs` with a 2-bit byte select at bit 30.
    Bs,
    /// `rd, rs1, rnum` with a round number in `0..=10` at bit 20.
    Rnum,
    /// No operands.
    NoOperands,
    /// `(rs1)`, with an optional zero offset.
    Mem0,
    /// `rd, (rs1)`.
    RdMem0,
    /// `rs2, (rs1)`.
    Rs2Mem0,
    /// `offset(rs1)` with an offset that is a multiple of 32 (Zicbop).
    Prefetch,
    /// `rs1, rs2`.
    Rs1Rs2,
    /// `[rs1[, rs2]]`, both defaulting to `x0` (the `sfence.vma` family).
    FenceVma,
}

/// One instruction of an extension table.
pub(super) struct Insn {
    pub name: &'static str,
    /// Any one of these extensions enables the instruction.
    pub ext: Extensions,
    pub arch: Arch,
    pub shape: Shape,
    /// The encoding with every operand field zero.
    pub code: u32,
}

pub(super) const fn insn(
    name: &'static str,
    ext: Extensions,
    arch: Arch,
    shape: Shape,
    code: u32,
) -> Insn {
    Insn {
        name,
        ext,
        arch,
        shape,
        code,
    }
}

/// An R-type encoding.
pub(super) const fn r(opcode: u32, funct3: u32, funct7: u32) -> u32 {
    opcode | (funct3 << 12) | (funct7 << 25)
}

/// An I-type encoding with a fixed 12-bit immediate field.
pub(super) const fn i(opcode: u32, funct3: u32, imm12: u32) -> u32 {
    opcode | (funct3 << 12) | (imm12 << 20)
}

/// An I-type shift encoding with a fixed 6-bit function field.
pub(super) const fn sh(opcode: u32, funct3: u32, funct6: u32) -> u32 {
    opcode | (funct3 << 12) | (funct6 << 26)
}

const TABLES: &[&[Insn]] = &[bitmanip::TABLE, crypto::TABLE, misc::TABLE];

/// Mnemonics that have a (longer) base-ISA expansion when their extension
/// is off, so they fall through to the generic encoder instead of failing.
const SOFT: &[&str] = &["zext.h", "zext.w", "sext.b", "sext.h"];

/// Display names of the extensions in an "any of" requirement.
fn ext_names(ext: Extensions) -> String {
    const NAMES: &[(Extensions, &str)] = &[
        (Extensions::ZBA, "Zba"),
        (Extensions::ZBB, "Zbb"),
        (Extensions::ZBC, "Zbc"),
        (Extensions::ZBS, "Zbs"),
        (Extensions::ZBKB, "Zbkb"),
        (Extensions::ZBKC, "Zbkc"),
        (Extensions::ZBKX, "Zbkx"),
        (Extensions::ZKND, "Zknd"),
        (Extensions::ZKNE, "Zkne"),
        (Extensions::ZKNH, "Zknh"),
        (Extensions::ZKSED, "Zksed"),
        (Extensions::ZKSH, "Zksh"),
        (Extensions::ZICOND, "Zicond"),
        (Extensions::ZICBOM, "Zicbom"),
        (Extensions::ZICBOP, "Zicbop"),
        (Extensions::ZICBOZ, "Zicboz"),
        (Extensions::ZIHINTNTL, "Zihintntl"),
        (Extensions::ZAWRS, "Zawrs"),
        (Extensions::ZACAS, "Zacas"),
        (Extensions::ZABHA, "Zabha"),
        (Extensions::ZIMOP, "Zimop"),
        (Extensions::ZCMOP, "Zcmop"),
        (Extensions::ZCB, "Zcb"),
        (Extensions::ZCMP, "Zcmp"),
        (Extensions::ZCMT, "Zcmt"),
        (Extensions::ZICFISS, "Zicfiss"),
        (Extensions::ZICFILP, "Zicfilp"),
        (Extensions::H, "H"),
        (Extensions::SVINVAL, "Svinval"),
        (Extensions::SMRNMI, "Smrnmi"),
        (Extensions::ZILSD, "Zilsd"),
        (Extensions::ZCLSD, "Zclsd"),
        (Extensions::ZALASR, "Zalasr"),
    ];
    let names: Vec<String> = NAMES
        .iter()
        .filter(|(extension, _)| ext.contains(*extension))
        .map(|(_, name)| format!("`{name}`"))
        .collect();
    names.join(" or ")
}

impl Encoder<'_> {
    /// Require one of `ext` to be enabled.
    pub(super) fn require_any(&self, ext: Extensions) -> Result<(), AsmError> {
        if self.extensions.intersects(ext) {
            Ok(())
        } else {
            Err(self.err(format!(
                "instruction requires the {} extension (not enabled for this target)",
                ext_names(ext)
            )))
        }
    }

    /// Encode a 32-bit scalar-extension instruction, or `None` if the
    /// mnemonic is not one of them (or is a base-ISA fallback whose extension
    /// is off).
    pub(super) fn encode_ext(
        &mut self,
        instruction: &Instruction,
    ) -> Option<Result<u32, AsmError>> {
        let name = immediate_alias(instruction);
        let mut named = TABLES
            .iter()
            .flat_map(|table| table.iter())
            .filter(|entry| entry.name == name)
            .peekable();
        if named.peek().is_none() {
            return misc::encode_special(self, instruction);
        }
        let xlen = self.target.xlen;
        let entry = named.find(|entry| match entry.arch {
            Arch::Both => true,
            Arch::Rv32 => xlen == Xlen::X32,
            Arch::Rv64 => xlen == Xlen::X64,
        });
        let Some(entry) = entry else {
            let only = if xlen == Xlen::X64 { "RV32" } else { "RV64" };
            return Some(Err(
                self.err(format!("`{name}` is only available on {only}"))
            ));
        };
        if !self.extensions.intersects(entry.ext) {
            if SOFT.contains(&name) {
                return None;
            }
            return Some(self.require_any(entry.ext).map(|()| 0));
        }
        Some(self.encode_shape(entry, instruction))
    }

    fn encode_shape(&mut self, entry: &Insn, instruction: &Instruction) -> Result<u32, AsmError> {
        let rd = |this: &Self, index| this.reg_operand(instruction, index).map(u32::from);
        match entry.shape {
            Shape::Rrr => {
                self.expect_operands(instruction, 3)?;
                Ok(entry.code | rd(self, 0)? << 7 | rd(self, 1)? << 15 | rd(self, 2)? << 20)
            }
            Shape::Rr => {
                self.expect_operands(instruction, 2)?;
                Ok(entry.code | rd(self, 0)? << 7 | rd(self, 1)? << 15)
            }
            Shape::Shamt | Shape::Shamt5 => {
                self.expect_operands(instruction, 3)?;
                let limit = if matches!(entry.shape, Shape::Shamt5) {
                    31
                } else {
                    self.shamt_limit()
                };
                let shamt = self.small_immediate(instruction, 2, limit, "shift amount")?;
                Ok(entry.code | rd(self, 0)? << 7 | rd(self, 1)? << 15 | shamt << 20)
            }
            Shape::Bs => {
                self.expect_operands(instruction, 4)?;
                let bs = self.small_immediate(instruction, 3, 3, "byte select")?;
                Ok(entry.code
                    | rd(self, 0)? << 7
                    | rd(self, 1)? << 15
                    | rd(self, 2)? << 20
                    | bs << 30)
            }
            Shape::Rnum => {
                self.expect_operands(instruction, 3)?;
                let rnum = self.small_immediate(instruction, 2, 10, "round number")?;
                Ok(entry.code | rd(self, 0)? << 7 | rd(self, 1)? << 15 | rnum << 20)
            }
            Shape::NoOperands => {
                self.expect_operands(instruction, 0)?;
                Ok(entry.code)
            }
            Shape::Mem0 => {
                self.expect_operands(instruction, 1)?;
                Ok(entry.code | u32::from(self.zero_mem_operand(instruction, 0)?) << 15)
            }
            Shape::RdMem0 => {
                self.expect_operands(instruction, 2)?;
                Ok(entry.code
                    | rd(self, 0)? << 7
                    | u32::from(self.zero_mem_operand(instruction, 1)?) << 15)
            }
            Shape::Rs2Mem0 => {
                self.expect_operands(instruction, 2)?;
                Ok(entry.code
                    | rd(self, 0)? << 20
                    | u32::from(self.zero_mem_operand(instruction, 1)?) << 15)
            }
            Shape::Prefetch => {
                self.expect_operands(instruction, 1)?;
                let (offset, base) = self.mem_operand(instruction, 0)?;
                let value = self.eval(offset, self.pc)?;
                if !(-2048..=2016).contains(&value) || value % 32 != 0 {
                    return Err(self.err(format!(
                        "prefetch offset {value} must be a multiple of 32 in -2048..=2016"
                    )));
                }
                Ok(entry.code | u32::from(base) << 15 | ((value as u32) & 0xfe0) << 20)
            }
            Shape::Rs1Rs2 => {
                self.expect_operands(instruction, 2)?;
                Ok(entry.code | rd(self, 0)? << 15 | rd(self, 1)? << 20)
            }
            Shape::FenceVma => {
                if instruction.operands.len() > 2 {
                    return Err(self.err(format!(
                        "`{}` expects at most two operands",
                        instruction.mnemonic
                    )));
                }
                let rs1 = if instruction.operands.is_empty() {
                    0
                } else {
                    rd(self, 0)?
                };
                let rs2 = if instruction.operands.len() == 2 {
                    rd(self, 1)?
                } else {
                    0
                };
                Ok(entry.code | rs1 << 15 | rs2 << 20)
            }
        }
    }

    /// An operand that must be a constant in `0..=max`.
    /// An operand that must be a plain constant: LLVM rejects labels here.
    pub(super) fn constant_operand(
        &mut self,
        instruction: &Instruction,
        index: usize,
    ) -> Result<i128, AsmError> {
        let expr = self.expr_operand(instruction, index)?;
        if super::expr_location(expr, self.layout, self.order, &mut Vec::new())
            != super::ExprLocation::Constant
        {
            return Err(self.err(format!(
                "operand {} of `{}` must be a constant",
                index + 1,
                instruction.mnemonic
            )));
        }
        self.eval(expr, self.pc)
    }

    pub(super) fn small_immediate(
        &mut self,
        instruction: &Instruction,
        index: usize,
        max: u32,
        what: &str,
    ) -> Result<u32, AsmError> {
        let value = self.constant_operand(instruction, index)?;
        u32::try_from(value)
            .ok()
            .filter(|value| *value <= max)
            .ok_or_else(|| {
                self.err(format!(
                    "{what} for `{}` must be in 0..={max}",
                    instruction.mnemonic
                ))
            })
    }

    /// A `(rs1)` operand whose offset, if written, is zero.
    pub(super) fn zero_mem_operand(
        &mut self,
        instruction: &Instruction,
        index: usize,
    ) -> Result<u8, AsmError> {
        let (offset, base) = self.mem_operand(instruction, index)?;
        if !matches!(offset, Expr::Const(0)) && self.eval(offset, self.pc)? != 0 {
            return Err(self.err(format!(
                "`{}` memory operand must have zero offset",
                instruction.mnemonic
            )));
        }
        Ok(base)
    }
}

/// LLVM accepts `ror`, `rorw` and the single-bit operations with an
/// immediate as the third operand, as aliases of the immediate forms.
fn immediate_alias(instruction: &Instruction) -> &str {
    let immediate = matches!(instruction.operands.get(2), Some(Operand::Expr(_)));
    match (instruction.mnemonic.as_str(), immediate) {
        ("ror", true) => "rori",
        ("rorw", true) => "roriw",
        ("bset", true) => "bseti",
        ("bclr", true) => "bclri",
        ("binv", true) => "binvi",
        ("bext", true) => "bexti",
        (other, _) => other,
    }
}

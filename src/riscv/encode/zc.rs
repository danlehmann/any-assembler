//! Compressed-extension additions: Zcb, Zcmp, Zcmt, Zcmop, `c.ntl.*` and the
//! compressed shadow-stack operations, plus the patterns that compress
//! ordinary instructions into Zcb forms.

use super::{AsmError, Encoder, Extensions, Instruction, Operand, Reg, Xlen, compressed_reg};

/// The `s0`..`s7` registers of `cm.mva01s`/`cm.mvsa01` as a 3-bit field.
fn sreg_field(reg: u8) -> Option<u16> {
    match reg {
        8 | 9 => Some(u16::from(reg - 8)),
        18..=23 => Some(u16::from(reg - 16)),
        _ => None,
    }
}

impl Encoder<'_> {
    /// `ld`/`sd` on RV32 need Zilsd and an even register (a register pair).
    pub(super) fn require_rv64_or_zilsd(&self, mnemonic: &str, reg: u8) -> Result<(), AsmError> {
        self.require_pair(mnemonic, reg, Extensions::ZILSD)
    }

    /// `c.ld`/`c.sd`/`c.ldsp`/`c.sdsp` on RV32 need Zclsd and an even register.
    pub(super) fn require_rv64_or_pair(&self, mnemonic: &str, reg: u8) -> Result<(), AsmError> {
        self.require_pair(mnemonic, reg, Extensions::ZCLSD)
    }

    fn require_pair(&self, mnemonic: &str, reg: u8, ext: Extensions) -> Result<(), AsmError> {
        if self.target.xlen == Xlen::X64 {
            return Ok(());
        }
        if !self.extensions.contains(ext) {
            return Err(self.err(format!(
                "`{mnemonic}` is only available on RV64 (or RV32 with Zilsd/Zclsd)"
            )));
        }
        if !reg.is_multiple_of(2) {
            return Err(self.err(format!(
                "`{mnemonic}` requires an even-numbered register pair"
            )));
        }
        Ok(())
    }

    /// Encode a Zc* instruction by name, or `None` if it is not one.
    pub(super) fn encode_zc(&mut self, instruction: &Instruction) -> Option<Result<u16, AsmError>> {
        let name = instruction.mnemonic.as_str();
        let result = match name {
            "c.lbu" | "c.lhu" | "c.lh" | "c.sb" | "c.sh" => self.encode_zcb_memory(instruction),
            "c.zext.b" | "c.sext.b" | "c.zext.h" | "c.sext.h" | "c.zext.w" | "c.not" | "c.mul" => {
                self.encode_zcb_unary(instruction)
            }
            "c.ntl.p1" | "c.ntl.pall" | "c.ntl.s1" | "c.ntl.all" => self
                .require_any(Extensions::ZIHINTNTL)
                .and_then(|()| self.expect_operands(instruction, 0))
                .map(|()| {
                    let rs2 = match name {
                        "c.ntl.p1" => 2,
                        "c.ntl.pall" => 3,
                        "c.ntl.s1" => 4,
                        _ => 5,
                    };
                    0x9002 | rs2 << 2
                }),
            "c.sspush" | "c.sspopchk" => self.encode_compressed_shadow_stack(instruction),
            _ if name.starts_with("c.mop.") => self.encode_c_mop(instruction)?,
            "cm.push" | "cm.pop" | "cm.popret" | "cm.popretz" => self.encode_cm_stack(instruction),
            "cm.mva01s" | "cm.mvsa01" => self.encode_cm_move(instruction),
            "cm.jt" | "cm.jalt" => self.encode_cm_jump(instruction),
            _ => return None,
        };
        Some(result)
    }

    fn encode_zcb_memory(&mut self, instruction: &Instruction) -> Result<u16, AsmError> {
        self.require_any(Extensions::ZCB)?;
        self.expect_operands(instruction, 2)?;
        let name = instruction.mnemonic.as_str();
        let reg = self.compressed_reg_operand(instruction, 0)?;
        let base_raw = self.mem_operand(instruction, 1)?.1;
        let base = compressed_reg(base_raw)
            .ok_or_else(|| self.err("memory base must be a compressed register (x8..x15)"))?;
        let halfword = matches!(name, "c.lhu" | "c.lh" | "c.sh");
        let max = if halfword { 2 } else { 3 };
        let imm =
            self.c_mem_immediate(instruction, 1, 0, max, if halfword { 2 } else { 1 })? as u16;
        let (funct6, extra) = match name {
            "c.lbu" => (0b100_000, (imm & 1) << 6 | (imm >> 1) << 5),
            "c.lhu" => (0b100_001, (imm >> 1) << 5),
            "c.lh" => (0b100_001, 1 << 6 | (imm >> 1) << 5),
            "c.sb" => (0b100_010, (imm & 1) << 6 | (imm >> 1) << 5),
            _ => (0b100_011, (imm >> 1) << 5),
        };
        Ok(funct6 << 10 | u16::from(base) << 7 | extra | u16::from(reg) << 2)
    }

    fn encode_zcb_unary(&mut self, instruction: &Instruction) -> Result<u16, AsmError> {
        self.require_any(Extensions::ZCB)?;
        let name = instruction.mnemonic.as_str();
        match name {
            "c.sext.b" | "c.sext.h" | "c.zext.h" => self.require_any(Extensions::ZBB)?,
            "c.zext.w" => {
                self.require_rv64(name)?;
                self.require_any(Extensions::ZBA)?;
            }
            "c.mul" => self.require_multiply()?,
            _ => {}
        }
        if name == "c.mul" {
            self.expect_operands(instruction, 2)?;
            let rd = self.compressed_reg_operand(instruction, 0)?;
            let rs2 = self.compressed_reg_operand(instruction, 1)?;
            return Ok(0b100_111 << 10 | u16::from(rd) << 7 | 0b10 << 5 | u16::from(rs2) << 2 | 1);
        }
        self.expect_operands(instruction, 1)?;
        let rd = self.compressed_reg_operand(instruction, 0)?;
        let sub: u16 = match name {
            "c.zext.b" => 0,
            "c.sext.b" => 1,
            "c.zext.h" => 2,
            "c.sext.h" => 3,
            "c.zext.w" => 4,
            _ => 5,
        };
        Ok(0b100_111 << 10 | u16::from(rd) << 7 | 0b11 << 5 | sub << 2 | 1)
    }

    /// `c.mop.N` for odd `N` in `1..=15` (Zcmop).
    fn encode_c_mop(&mut self, instruction: &Instruction) -> Option<Result<u16, AsmError>> {
        let text = instruction.mnemonic.strip_prefix("c.mop.")?;
        let number: u16 = text.parse().ok()?;
        if number.to_string() != text {
            return None;
        }
        Some((|| {
            self.require_any(Extensions::ZCMOP)?;
            if number.is_multiple_of(2) || number > 15 {
                return Err(self.err(format!("`{}` is not a valid c.mop", instruction.mnemonic)));
            }
            self.expect_operands(instruction, 0)?;
            Ok(0x6081 | ((number - 1) / 2) << 8)
        })())
    }

    /// `c.sspush ra` and `c.sspopchk t0`.
    fn encode_compressed_shadow_stack(
        &mut self,
        instruction: &Instruction,
    ) -> Result<u16, AsmError> {
        self.require_all_of(&[Extensions::ZICFISS, Extensions::ZCMOP])?;
        self.expect_operands(instruction, 1)?;
        let reg = self.reg_operand(instruction, 0)?;
        let (wanted, word) = if instruction.mnemonic == "c.sspush" {
            (1, 0x6081)
        } else {
            (5, 0x6281)
        };
        if reg != wanted {
            return Err(self.err(format!("`{}` requires x{wanted}", instruction.mnemonic)));
        }
        Ok(word)
    }

    fn require_all_of(&self, exts: &[Extensions]) -> Result<(), AsmError> {
        exts.iter().try_for_each(|ext| self.require_any(*ext))
    }

    /// `cm.push`, `cm.pop`, `cm.popret` and `cm.popretz`.
    fn encode_cm_stack(&mut self, instruction: &Instruction) -> Result<u16, AsmError> {
        self.require_any(Extensions::ZCMP)?;
        self.expect_operands(instruction, 2)?;
        let name = instruction.mnemonic.as_str();
        let Some(Operand::RegList { items, numeric }) = instruction.operands.first() else {
            return Err(self.err(format!(
                "`{name}` expects a register list such as `{{ra, s0-s2}}`"
            )));
        };
        let rlist = self.register_list(items, *numeric)?;
        let registers: u32 = if rlist == 15 {
            13
        } else {
            u32::from(rlist) - 3
        };
        let base = (registers * u32::from(self.target.xlen.bytes())).div_ceil(16) * 16;
        let expr = self.expr_operand(instruction, 1)?;
        let adjustment = strict_integer(expr)
            .ok_or_else(|| self.err("stack adjustment must be an integer literal"))?;
        let adjustment = if name == "cm.push" {
            adjustment.checked_neg()
        } else {
            Some(adjustment)
        };
        let spimm = adjustment
            .and_then(|value| value.checked_sub(i128::from(base)))
            .filter(|extra| (0..=48).contains(extra) && extra % 16 == 0)
            .ok_or_else(|| {
                self.err(format!(
                    "invalid stack adjustment for `{name}` with this register list \
                     ({} to {} bytes in steps of 16)",
                    base,
                    base + 48
                ))
            })? as u16
            / 16;
        let funct = match name {
            "cm.push" => 0b11000,
            "cm.pop" => 0b11010,
            "cm.popretz" => 0b11100,
            _ => 0b11110,
        };
        Ok(0b101 << 13 | funct << 8 | rlist << 4 | spimm << 2 | 0b10)
    }

    /// Validate a register list and return its 4-bit `rlist` value.
    ///
    /// ABI names give `{ra}`, `{ra, s0}` or `{ra, s0-sN}`; numeric names give
    /// `{x1}`, `{x1, x8}`, `{x1, x8-x9}` or `{x1, x8-x9, x18[-xN]}`.  The
    /// list ends at `s1`..`s9` or `s11`.
    fn register_list(&self, items: &[(Reg, Option<Reg>)], numeric: bool) -> Result<u16, AsmError> {
        let bad = |what: &str| self.err(format!("invalid register list: {what}"));
        let mut rest = items.iter();
        match rest.next() {
            Some((ra, None)) if ra.0 == 1 => {}
            _ => return Err(bad("it must start with `ra`")),
        }
        let Some(&(start, end)) = rest.next() else {
            return Ok(4);
        };
        if start.0 != 8 {
            return Err(bad("it must continue with `s0`"));
        }
        // The number of s-registers named: s0 up to s(count - 1).
        let mut count = 1;
        let mut third = None;
        match end {
            None => {}
            Some(end) if numeric => {
                if end.0 != 9 {
                    return Err(bad("the first range must be `x8-x9`"));
                }
                count = 2;
                third = rest.next();
            }
            Some(end) => match s_index(end.0).filter(|index| *index >= 1) {
                Some(index) => count = index + 1,
                None => return Err(bad("invalid register range")),
            },
        }
        if let Some(&(start, end)) = third {
            if start.0 != 18 {
                return Err(bad("the second range must start at `x18`"));
            }
            match s_index(end.map_or(18, |end| end.0)).filter(|index| *index >= 2) {
                Some(index) => count = index + 1,
                None => return Err(bad("invalid register range")),
            }
        }
        if rest.next().is_some() {
            return Err(bad("too many registers"));
        }
        match count {
            1..=10 => Ok(4 + count),
            12 => Ok(15),
            _ => Err(bad("the list must end at `s9` or `s11`")),
        }
    }

    /// `cm.mva01s` and `cm.mvsa01`.
    fn encode_cm_move(&mut self, instruction: &Instruction) -> Result<u16, AsmError> {
        self.require_any(Extensions::ZCMP)?;
        self.expect_operands(instruction, 2)?;
        let name = instruction.mnemonic.as_str();
        let field = |this: &Self, index| -> Result<u16, AsmError> {
            let reg = this.reg_operand(instruction, index)?;
            sreg_field(reg).ok_or_else(|| {
                this.err(format!(
                    "operand {} of `{name}` must be one of s0..s7",
                    index + 1
                ))
            })
        };
        let (first, second) = (field(self, 0)?, field(self, 1)?);
        if name == "cm.mvsa01" && first == second {
            return Err(self.err("the registers of `cm.mvsa01` must differ"));
        }
        let sub = if name == "cm.mva01s" { 0b11 } else { 0b01 };
        Ok(0b101_011 << 10 | first << 7 | sub << 5 | second << 2 | 0b10)
    }

    /// `cm.jt index` and `cm.jalt index`.
    fn encode_cm_jump(&mut self, instruction: &Instruction) -> Result<u16, AsmError> {
        self.require_any(Extensions::ZCMT)?;
        self.expect_operands(instruction, 1)?;
        let (low, high) = if instruction.mnemonic == "cm.jt" {
            (0, 31)
        } else {
            (32, 255)
        };
        let value = self.constant_operand(instruction, 0)?;
        if !(low..=high).contains(&value) {
            return Err(self.err(format!(
                "table index for `{}` must be in {low}..={high}",
                instruction.mnemonic
            )));
        }
        Ok(0b101 << 13 | (value as u16) << 2 | 0b10)
    }

    /// The Zcb (and Zcmop-adjacent) compressed form LLVM picks for a 32-bit
    /// instruction word, if any.
    pub(super) fn zcb_candidate(&self, word: u32) -> Option<Instruction> {
        if !self.extensions.contains(Extensions::ZCB) {
            return None;
        }
        let opcode = word & 0x7f;
        let rd = ((word >> 7) & 31) as u8;
        let funct3 = (word >> 12) & 7;
        let rs1 = ((word >> 15) & 31) as u8;
        let rs2 = ((word >> 20) & 31) as u8;
        let funct7 = word >> 25;
        let imm_i = i128::from((word as i32) >> 20);
        let imm_s = i128::from((((word & 0xfe00_0000) as i32) >> 20) | ((word >> 7) & 31) as i32);
        let c = |r: u8| (8..=15).contains(&r);
        let reg = |r: u8| Operand::Reg(Reg(r));
        let mem = |base: u8, offset: i128| Operand::Mem {
            base: Reg(base),
            offset: super::Expr::Const(offset),
        };
        let rv64 = self.target.xlen == Xlen::X64;
        let (mnemonic, operands) = match (opcode, funct3) {
            (0x03, 4) if c(rd) && c(rs1) && (0..=3).contains(&imm_i) => {
                ("c.lbu", vec![reg(rd), mem(rs1, imm_i)])
            }
            (0x03, 5) if c(rd) && c(rs1) && matches!(imm_i, 0 | 2) => {
                ("c.lhu", vec![reg(rd), mem(rs1, imm_i)])
            }
            (0x03, 1) if c(rd) && c(rs1) && matches!(imm_i, 0 | 2) => {
                ("c.lh", vec![reg(rd), mem(rs1, imm_i)])
            }
            (0x23, 0) if c(rs2) && c(rs1) && (0..=3).contains(&imm_s) => {
                ("c.sb", vec![reg(rs2), mem(rs1, imm_s)])
            }
            (0x23, 1) if c(rs2) && c(rs1) && matches!(imm_s, 0 | 2) => {
                ("c.sh", vec![reg(rs2), mem(rs1, imm_s)])
            }
            (0x13, 7) if c(rd) && rd == rs1 && imm_i == 255 => ("c.zext.b", vec![reg(rd)]),
            (0x13, 4) if c(rd) && rd == rs1 && imm_i == -1 => ("c.not", vec![reg(rd)]),
            (0x13, 1) if c(rd) && rd == rs1 && word >> 20 == 0x604 => ("c.sext.b", vec![reg(rd)]),
            (0x13, 1) if c(rd) && rd == rs1 && word >> 20 == 0x605 => ("c.sext.h", vec![reg(rd)]),
            (0x3b, 0) if rv64 && c(rd) && rd == rs1 && rs2 == 0 && funct7 == 0x04 => {
                ("c.zext.w", vec![reg(rd)])
            }
            (0x33, 0) if funct7 == 1 && c(rd) && c(rs1) && c(rs2) => {
                if rd == rs1 {
                    ("c.mul", vec![reg(rd), reg(rs2)])
                } else if rd == rs2 {
                    ("c.mul", vec![reg(rd), reg(rs1)])
                } else {
                    return None;
                }
            }
            _ => return None,
        };
        // The patterns are guarded by the extension each one needs.
        let needed = match mnemonic {
            "c.sext.b" | "c.sext.h" => Extensions::ZBB,
            "c.zext.w" => Extensions::ZBA,
            "c.mul" => Extensions::M | Extensions::ZMMUL,
            _ => Extensions::ZCB,
        };
        if !self.extensions.intersects(needed) {
            return None;
        }
        Some(Instruction {
            mnemonic: mnemonic.to_string(),
            operands,
        })
    }

    /// Compress the word an instruction encoded to, the way LLVM compresses
    /// that instruction.  A few patterns depend on the mnemonic: `zext.h`
    /// (but not `pack` with `zero`) and `sspush`/`sspopchk` (but not the
    /// MOPs they share an encoding with).
    pub(super) fn compress_instruction_word(
        &mut self,
        instruction: &Instruction,
        word: u32,
    ) -> Option<u16> {
        let candidate = match instruction.mnemonic.as_str() {
            // `packw rd, rs, zero` (RV32: `pack`) is the same instruction as
            // `zext.h`; the other `pack`s with `zero` are not.
            name if name == "zext.h"
                || (name == "packw" && self.target.xlen == Xlen::X64)
                || (name == "pack" && self.target.xlen == Xlen::X32) =>
            {
                let rd = ((word >> 7) & 31) as u8;
                let rs1 = ((word >> 15) & 31) as u8;
                let zero_rs2 = (word >> 20) & 31 == 0;
                let candidate = (self.extensions.contains(Extensions::ZCB | Extensions::ZBB)
                    && zero_rs2
                    && (8..=15).contains(&rd)
                    && rd == rs1)
                    .then(|| Instruction {
                        mnemonic: "c.zext.h".to_string(),
                        operands: vec![Operand::Reg(Reg(rd))],
                    });
                // Without Zbb `zext.h` is the `slli`/`srli` expansion, whose
                // words compress like any others.
                if candidate.is_none() {
                    return self.compress_word(word);
                }
                candidate
            }
            "sspush" | "sspopchk" if self.extensions.contains(Extensions::ZCMOP) => match word {
                0xce10_4073 => Some("c.sspush"),
                0xcdc2_c073 => Some("c.sspopchk"),
                _ => None,
            }
            .map(|mnemonic| Instruction {
                mnemonic: mnemonic.to_string(),
                operands: vec![Operand::Reg(Reg(if mnemonic == "c.sspush" {
                    1
                } else {
                    5
                }))],
            }),
            "sspush" | "sspopchk" | "ssrdp" => None,
            _ => return self.compress_word(word),
        };
        let candidate = candidate?;
        self.encode_compressed(&candidate, self.pc).ok()
    }
}

/// An integer literal, optionally negated: LLVM accepts nothing fancier as a
/// stack adjustment.
fn strict_integer(expr: &super::Expr) -> Option<i128> {
    match expr {
        super::Expr::Const(value) => Some(*value),
        super::Expr::Unary {
            op: super::UnaryOp::Neg,
            value,
        } => match **value {
            super::Expr::Const(value) => Some(-value),
            _ => None,
        },
        _ => None,
    }
}

/// The index `n` of `sN` for a register number (`s0`..`s11`).
fn s_index(reg: u8) -> Option<u16> {
    match reg {
        8 | 9 => Some(u16::from(reg - 8)),
        18..=27 => Some(u16::from(reg - 16)),
        _ => None,
    }
}

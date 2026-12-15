//! Encoding of floating-point instructions.
//!
//! This is a child module of `encode` so that it can extend [`Encoder`]; the
//! instruction tables and literal parsing are in `fp.rs`.

use super::fp::{
    self, Class, CsrKind, CsrPseudo, Extra, Fmt, MemOp, Need, Rm, Spec, csr_pseudo, memory_op,
};
use super::*;

/// Opcodes of the floating-point loads and stores.
const LOAD_FP: u32 = 0x07;
const STORE_FP: u32 = 0x27;

/// Whether an instruction is a floating-point load or store written with a
/// symbol (`flw rd, symbol, tmp`), which expands to two words.
pub(super) fn is_symbolic_fp_memory(instruction: &Instruction) -> bool {
    memory_op(&instruction.mnemonic).is_some()
        && instruction.operands.len() == 3
        && matches!(instruction.operands[1], Operand::Expr(_))
}

impl Encoder<'_> {
    /// Encode a floating-point instruction or pseudo-instruction.
    pub(super) fn encode_fp(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        let name = instruction.mnemonic.as_str();
        if let Some(op) = memory_op(name) {
            return self.encode_fp_memory(instruction, op);
        }
        if let Some(pseudo) = csr_pseudo(name) {
            return self.encode_fp_csr(instruction, pseudo);
        }
        let Some(spec) = fp::lookup(name) else {
            return Err(self.err(format!("unknown instruction `{name}`")));
        };
        self.require_fp(spec.need, name)?;
        if let Some(xlen) = spec.xlen
            && xlen != self.target.xlen
        {
            return Err(self.err(format!("`{name}` is only available on RV{}", xlen.bits())));
        }
        Ok(vec![self.encode_fp_spec(instruction, &spec)?])
    }

    fn require_fp(&self, need: Need, name: &str) -> Result<(), AsmError> {
        if need.satisfied(self.extensions) {
            Ok(())
        } else {
            Err(self.err(format!(
                "`{name}` requires the `{}` extension (not enabled for this target)",
                need.describe()
            )))
        }
    }

    fn encode_fp_spec(&mut self, instruction: &Instruction, spec: &Spec) -> Result<u32, AsmError> {
        let name = instruction.mnemonic.as_str();
        let base = spec.operand_count();
        let count = instruction.operands.len();
        let (low, high) = match spec.rm {
            Rm::None => (base, base),
            Rm::Dyn | Rm::Rne => (base, base + 1),
            Rm::Rtz => (base + 1, base + 1),
        };
        if count < low || count > high {
            let expected = if low == high {
                format!("{low}")
            } else {
                format!("{low} or {high}")
            };
            return Err(self.err(format!(
                "`{name}` expects {expected} operand(s), got {count}"
            )));
        }

        let mut regs = [0u32; 4];
        let mut index = 0;
        for (slot, class) in [spec.rd, spec.rs1, spec.rs2, spec.rs3]
            .into_iter()
            .enumerate()
        {
            if let Some(class) = class {
                regs[slot] = u32::from(self.fp_register(instruction, index, class)?);
                index += 1;
            }
        }
        if spec.extra == Extra::Fli {
            regs[1] = self.fli_immediate(instruction, index)?;
        }
        if spec.dup_rs2 {
            regs[2] = regs[1];
        }
        if spec.swap {
            regs.swap(1, 2);
        }

        let rm = if count == base + 1 {
            self.rounding_mode_operand(instruction, base, spec.rm == Rm::Rtz)?
        } else {
            match spec.rm {
                Rm::Dyn => 7,
                _ => 0,
            }
        };
        Ok(spec.word
            | (regs[0] << 7)
            | (rm << 12)
            | (regs[1] << 15)
            | (regs[2] << 20)
            | (regs[3] << 27))
    }

    /// A register operand of the given class.  With `Zfinx` a floating-point
    /// value lives in an integer register, and a double on RV32 in an
    /// even-numbered pair of them.
    fn fp_register(
        &self,
        instruction: &Instruction,
        index: usize,
        class: Class,
    ) -> Result<u8, AsmError> {
        let name = &instruction.mnemonic;
        let position = index + 1;
        let operand = instruction
            .operands
            .get(index)
            .ok_or_else(|| self.err(format!("`{name}` is missing operand {position}")))?;
        match (class, operand) {
            (Class::Gpr, Operand::Reg(reg)) => Ok(reg.0),
            (Class::Gpr, Operand::FpReg(_)) => Err(self.err(format!(
                "operand {position} of `{name}` must be an integer register"
            ))),
            (Class::Fp(fmt), Operand::Reg(reg)) if self.extensions.contains(Extensions::ZFINX) => {
                if fmt == Fmt::D && self.target.xlen == Xlen::X32 && reg.0 % 2 != 0 {
                    return Err(self.err(format!(
                        "operand {position} of `{name}` is a double-precision value on RV32 \
                         and must use an even-numbered register"
                    )));
                }
                Ok(reg.0)
            }
            (Class::Fp(_), Operand::FpReg(reg)) if !self.extensions.contains(Extensions::ZFINX) => {
                Ok(reg.0)
            }
            (Class::Fp(_), Operand::Reg(_)) => Err(self.err(format!(
                "operand {position} of `{name}` must be a floating-point register"
            ))),
            (Class::Fp(_), Operand::FpReg(_)) => Err(self.err(format!(
                "operand {position} of `{name}` must be an integer register (Zfinx)"
            ))),
            (_, other) => Err(self.err(format!(
                "operand {position} of `{name}` must be a register, got {other:?}"
            ))),
        }
    }

    /// The rounding-mode operand at `index`; `rtz_only` for `fcvtmod.w.d`.
    fn rounding_mode_operand(
        &self,
        instruction: &Instruction,
        index: usize,
        rtz_only: bool,
    ) -> Result<u32, AsmError> {
        let mode = match instruction.operands.get(index) {
            Some(Operand::Expr(Expr::Symbol(name))) => fp::rounding_mode(name),
            _ => None,
        };
        match mode {
            Some(mode) if !rtz_only || mode == 1 => Ok(mode),
            _ if rtz_only => Err(self.err(format!(
                "operand {} of `{}` must be `rtz`",
                index + 1,
                instruction.mnemonic
            ))),
            _ => Err(self.err(format!(
                "operand {} of `{}` must be a rounding mode (rne, rtz, rdn, rup, rmm or dyn)",
                index + 1,
                instruction.mnemonic
            ))),
        }
    }

    /// The `fli` immediate: `min`, `inf`, `nan`, or a constant in the table.
    fn fli_immediate(&self, instruction: &Instruction, index: usize) -> Result<u32, AsmError> {
        let found = match instruction.operands.get(index) {
            Some(Operand::Real(bits)) => fp::fli_index_of_value(*bits),
            Some(Operand::Expr(Expr::Symbol(name))) => fp::fli_index_of_name(name),
            _ => None,
        };
        found.ok_or_else(|| {
            self.err(format!(
                "operand {} of `{}` must be one of the constants the instruction can load \
                 (-1.0, min, 2^-16, 2^-15, 2^-8, 2^-7, 0.0625, 0.125, 0.25, 0.3125, 0.375, \
                 0.4375, 0.5, 0.625, 0.75, 0.875, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, \
                 8.0, 16.0, 128.0, 256.0, 2^15, 2^16, inf or nan)",
                index + 1,
                instruction.mnemonic
            ))
        })
    }

    /// `flw`/`fsw`/`fld`/`fsd`/`flh`/`fsh`/`flq`/`fsq`, in the `offset(base)`
    /// form and in the `rd, symbol, tmp` pseudo-instruction form.
    fn encode_fp_memory(
        &mut self,
        instruction: &Instruction,
        op: MemOp,
    ) -> Result<Vec<u32>, AsmError> {
        let name = instruction.mnemonic.as_str();
        self.require_fp(op.need, name)?;
        let data = self.fp_register(instruction, 0, Class::Fp(op.fmt))?;
        if is_symbolic_fp_memory(instruction) {
            let expr = self.expr_operand(instruction, 1)?;
            if matches!(expr, Expr::Reloc { .. })
                || !expr_has_address_provenance(expr, self.layout, self.order, &mut Vec::new())
            {
                return Err(self.err(format!(
                    "{} a symbol requires an address symbol",
                    if op.store { "store to" } else { "load from" }
                )));
            }
            let temp = self.reg_operand(instruction, 2)?;
            let (target, high, low) = self.pcrel_parts(expr, self.pc)?;
            self.record_pcrel(self.pc, target);
            let second = if op.store {
                enc_s(STORE_FP, op.funct3, data, temp, low)
            } else {
                enc_i(LOAD_FP, op.funct3, data, temp, low)
            };
            return Ok(vec![enc_u(0x17, temp, high), second]);
        }
        self.expect_operands(instruction, 2)?;
        let (offset, base) = self.mem_operand(instruction, 1)?;
        let immediate = self.i12_value(offset)?;
        Ok(vec![if op.store {
            enc_s(STORE_FP, op.funct3, data, base, immediate)
        } else {
            enc_i(LOAD_FP, op.funct3, data, base, immediate)
        }])
    }

    /// `frcsr`, `fscsr`, `frrm`, `fsrm`, `fsrmi`, `frflags`, `fsflags` and
    /// `fsflagsi`.
    fn encode_fp_csr(
        &mut self,
        instruction: &Instruction,
        pseudo: CsrPseudo,
    ) -> Result<Vec<u32>, AsmError> {
        self.require_fp(Need::S, &instruction.mnemonic)?;
        let csr = pseudo.csr;
        let word = match pseudo.kind {
            CsrKind::Read => {
                self.expect_operands(instruction, 1)?;
                enc_i(0x73, 2, self.reg_operand(instruction, 0)?, 0, csr)
            }
            CsrKind::Swap => match instruction.operands.len() {
                1 => enc_i(0x73, 1, 0, self.reg_operand(instruction, 0)?, csr),
                2 => enc_i(
                    0x73,
                    1,
                    self.reg_operand(instruction, 0)?,
                    self.reg_operand(instruction, 1)?,
                    csr,
                ),
                _ => {
                    return Err(self.err(format!(
                        "`{}` expects 1 or 2 operand(s), got {}",
                        instruction.mnemonic,
                        instruction.operands.len()
                    )));
                }
            },
            CsrKind::SwapImm => {
                let (rd, index) = match instruction.operands.len() {
                    1 => (0, 0),
                    2 => (self.reg_operand(instruction, 0)?, 1),
                    _ => {
                        return Err(self.err(format!(
                            "`{}` expects 1 or 2 operand(s), got {}",
                            instruction.mnemonic,
                            instruction.operands.len()
                        )));
                    }
                };
                self.expr_operand(instruction, index)?;
                enc_i(0x73, 5, rd, self.zimm_operand(instruction, index)?, csr)
            }
        };
        Ok(vec![word])
    }

    /// The 16-bit form LLVM gives a 32-bit `fld`, `fsd`, `flw` or `fsw`.
    pub(super) fn compress_fp_word(&mut self, word: u32) -> Option<u16> {
        let opcode = word & 0x7f;
        let funct3 = (word >> 12) & 7;
        let load = opcode == LOAD_FP;
        let double = funct3 == 3;
        if !(load || opcode == STORE_FP) || !(double || funct3 == 2) {
            return None;
        }
        let allowed = if double {
            self.extensions.has_compressed_double()
        } else {
            self.extensions.has_compressed_single() && self.target.xlen == Xlen::X32
        };
        if !allowed {
            return None;
        }
        let data = ((word >> if load { 7 } else { 20 }) & 31) as u8;
        let base = ((word >> 15) & 31) as u8;
        let imm = if load {
            i128::from((word as i32) >> 20)
        } else {
            i128::from((((word & 0xfe00_0000) as i32) >> 20) | ((word >> 7) & 31) as i32)
        };
        let (step, reg_max, sp_max) = if double { (8, 248, 504) } else { (4, 124, 252) };
        let fits = |max: i128| (0..=max).contains(&imm) && imm % step == 0;
        let compressed = |r: u8| (8..=15).contains(&r);
        let stem = match (load, double) {
            (true, true) => "c.fld",
            (true, false) => "c.flw",
            (false, true) => "c.fsd",
            (false, false) => "c.fsw",
        };
        let (mnemonic, base) = if compressed(data) && compressed(base) && fits(reg_max) {
            (stem.to_string(), base)
        } else if base == 2 && fits(sp_max) {
            (format!("{stem}sp"), 2)
        } else {
            return None;
        };
        let instruction = Instruction {
            mnemonic,
            operands: vec![
                Operand::FpReg(Reg(data)),
                Operand::Mem {
                    base: Reg(base),
                    offset: Expr::Const(imm),
                },
            ],
        };
        self.encode_compressed(&instruction, self.pc).ok()
    }

    /// `c.fld`, `c.fsd`, `c.fldsp`, `c.fsdsp` (`C` or `Zcd`, with `D`) and
    /// `c.flw`, `c.fsw`, `c.flwsp`, `c.fswsp` (RV32, `C` or `Zcf`, with `F`).
    pub(super) fn encode_compressed_fp(
        &mut self,
        instruction: &Instruction,
    ) -> Result<u16, AsmError> {
        let mnemonic = instruction.mnemonic.as_str();
        let double = mnemonic.contains('d');
        if double {
            if !self.extensions.has_compressed_double() {
                return Err(self.err(format!(
                    "`{mnemonic}` requires the `D` extension with `C` or `Zcd`"
                )));
            }
        } else {
            if self.target.xlen != Xlen::X32 {
                return Err(self.err(format!("`{mnemonic}` is only available on RV32")));
            }
            if !self.extensions.has_compressed_single() {
                return Err(self.err(format!(
                    "`{mnemonic}` requires the `F` extension with `C` or `Zcf`"
                )));
            }
        }
        self.expect_operands(instruction, 2)?;
        let reg = self.fp_register(instruction, 0, Class::Fp(Fmt::S))?;
        let stack = mnemonic.ends_with("sp");
        let store = mnemonic.starts_with("c.fs");
        let (max, step) = match (stack, double) {
            (false, false) => (124, 4),
            (false, true) => (248, 8),
            (true, false) => (252, 4),
            (true, true) => (504, 8),
        };
        let funct3: u16 = match (store, double) {
            (false, true) => 1,
            (false, false) => 3,
            (true, true) => 5,
            (true, false) => 7,
        };
        if stack {
            self.stack_base(instruction, 1)?;
        }
        let imm = self.c_mem_immediate(instruction, 1, 0, max, step)? as u32;
        let bits =
            |value: u32, hi: u32, lo: u32| ((value >> lo) & ((1 << (hi - lo + 1)) - 1)) as u16;
        if stack {
            let encoded = match (store, double) {
                // c.fldsp: imm[5] | rd | imm[4:3] | imm[8:6]
                (false, true) => {
                    (bits(imm, 5, 5) << 12)
                        | (u16::from(reg) << 7)
                        | (bits(imm, 4, 3) << 5)
                        | (bits(imm, 8, 6) << 2)
                }
                // c.flwsp: imm[5] | rd | imm[4:2] | imm[7:6]
                (false, false) => {
                    (bits(imm, 5, 5) << 12)
                        | (u16::from(reg) << 7)
                        | (bits(imm, 4, 2) << 4)
                        | (bits(imm, 7, 6) << 2)
                }
                // c.fsdsp: imm[5:3] | imm[8:6] | rs2
                (true, true) => {
                    (bits(imm, 5, 3) << 10) | (bits(imm, 8, 6) << 7) | (u16::from(reg) << 2)
                }
                // c.fswsp: imm[5:2] | imm[7:6] | rs2
                (true, false) => {
                    (bits(imm, 5, 2) << 9) | (bits(imm, 7, 6) << 7) | (u16::from(reg) << 2)
                }
            };
            return Ok((funct3 << 13) | encoded | 2);
        }
        let data = compressed_reg(reg).ok_or_else(|| {
            self.err(format!(
                "operand 1 of `{mnemonic}` must be a compressed register (f8..f15)"
            ))
        })?;
        let base_raw = self.mem_operand(instruction, 1)?.1;
        let base = compressed_reg(base_raw)
            .ok_or_else(|| self.err("memory base must be a compressed register (x8..x15)"))?;
        let offset_bits = if double {
            // imm[5:3] | rs1' | imm[7:6] | rd'
            (bits(imm, 5, 3) << 10) | (bits(imm, 7, 6) << 5)
        } else {
            // imm[5:3] | rs1' | imm[2] | imm[6] | rd'
            (bits(imm, 5, 3) << 10) | (bits(imm, 2, 2) << 6) | (bits(imm, 6, 6) << 5)
        };
        Ok((funct3 << 13) | offset_bits | (u16::from(base) << 7) | (u16::from(data) << 2))
    }
}

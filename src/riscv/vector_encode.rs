//! Encoding of vector instructions.
//!
//! This is a child module of `encode` so that it can extend [`Encoder`]; the
//! instruction tables and `vtype` parsing are in `vector.rs`.

use super::vector::{self, Mask, NOT_V0, Op, SEG, Spec, VM, VS1, VS2};
use super::*;

const VM_BIT: u32 = 1 << 25;
const OP_V: u32 = 0x57;

/// The number of words `vmsge.vx`/`vmsgeu.vx` expands to.
pub(super) fn vmsge_vx_words(instruction: &Instruction) -> u64 {
    match instruction.operands.as_slice() {
        [_, _, _, Operand::VMask, Operand::VReg(_)] => {
            if matches!(instruction.operands[0], Operand::VReg(Reg(0))) {
                2
            } else {
                4
            }
        }
        _ => 2,
    }
}

impl Encoder<'_> {
    /// Encode a vector instruction or pseudo-instruction.
    pub(super) fn encode_vector(
        &mut self,
        instruction: &Instruction,
    ) -> Result<Vec<u32>, AsmError> {
        let name = instruction.mnemonic.as_str();
        match name {
            "vsetvli" | "vsetivli" | "vsetvl" => {
                self.require_vector(vector::Need::Base, name)?;
                return Ok(vec![self.encode_vset(instruction)?]);
            }
            _ if vector::is_compare_alias(name) => return self.encode_compare_alias(instruction),
            _ if vector::is_vmsge_vx(name) => return self.encode_vmsge_vx(instruction),
            _ => {}
        }
        let spec = vector::lookup(name)
            .or_else(|| vector::memory_spec(name))
            .ok_or_else(|| self.err(format!("unknown instruction `{name}`")))?;
        self.require_vector(spec.need, name)?;
        // 64-bit index elements need an RV64 target.
        if name.contains("ei64") {
            self.require_rv64(name)?;
        }
        Ok(vec![self.encode_vector_spec(instruction, &spec)?])
    }

    fn require_vector(&self, need: vector::Need, name: &str) -> Result<(), AsmError> {
        if need.satisfied(self.extensions) {
            Ok(())
        } else {
            Err(self.err(format!(
                "`{name}` requires the `{}` extension (not enabled for this target)",
                need.describe()
            )))
        }
    }

    fn vector_reg(&self, instruction: &Instruction, index: usize) -> Result<u32, AsmError> {
        match instruction.operands.get(index) {
            Some(Operand::VReg(reg)) => Ok(u32::from(reg.0)),
            Some(_) => Err(self.err(format!(
                "operand {} of `{}` must be a vector register",
                index + 1,
                instruction.mnemonic
            ))),
            None => Err(self.err(format!(
                "`{}` is missing operand {}",
                instruction.mnemonic,
                index + 1
            ))),
        }
    }

    /// A constant operand within `min..=max`.
    fn vector_immediate(
        &mut self,
        instruction: &Instruction,
        index: usize,
        min: i128,
        max: i128,
    ) -> Result<i128, AsmError> {
        let expr = match instruction.operands.get(index) {
            Some(Operand::Expr(expr)) => expr,
            Some(_) => {
                return Err(self.err(format!(
                    "operand {} of `{}` must be an immediate",
                    index + 1,
                    instruction.mnemonic
                )));
            }
            None => {
                return Err(self.err(format!(
                    "`{}` is missing operand {}",
                    instruction.mnemonic,
                    index + 1
                )));
            }
        };
        let value = self.eval_operand_checked(
            expr,
            &[],
            "operand must be an integer constant",
        )?;
        let value = if min < 0 {
            self.signed_imm(value)
        } else {
            value
        };
        if !(min..=max).contains(&value) {
            return Err(self.err(format!(
                "immediate {value} is out of range for `{}` ({min}..={max})",
                instruction.mnemonic
            )));
        }
        Ok(value)
    }

    fn encode_vector_spec(
        &mut self,
        instruction: &Instruction,
        spec: &Spec,
    ) -> Result<u32, AsmError> {
        let name = instruction.mnemonic.as_str();
        let mut operands = instruction.operands.as_slice();
        let mut masked = false;
        match spec.mask {
            Mask::Optional => {
                if let Some((Operand::VMask, rest)) = operands.split_last() {
                    masked = true;
                    operands = rest;
                }
            }
            Mask::CarryIn => match operands.split_last() {
                Some((Operand::VReg(Reg(0)), rest)) => operands = rest,
                _ => {
                    return Err(self.err(format!("`{name}` requires `v0` as its last operand")));
                }
            },
            Mask::None => {}
        }
        if operands.len() != spec.ops.len() {
            return Err(self.err(format!(
                "`{name}` expects {} operand(s), got {}",
                spec.ops.len(),
                operands.len()
            )));
        }
        let inner = Instruction {
            mnemonic: instruction.mnemonic.clone(),
            operands: operands.to_vec(),
        };
        let mut word = spec.word;
        let (mut vd, mut vs2, mut vs1) = (None, None, None);
        for (index, op) in spec.ops.iter().enumerate() {
            match op {
                Op::Vd => {
                    let reg = self.vector_reg(&inner, index)?;
                    vd = Some(reg);
                    word |= reg << 7;
                }
                Op::Vs2 => {
                    let reg = self.vector_reg(&inner, index)?;
                    vs2 = Some(reg);
                    word |= reg << 20;
                }
                Op::Vs1 => {
                    let reg = self.vector_reg(&inner, index)?;
                    vs1 = Some(reg);
                    word |= reg << 15;
                }
                Op::VsBoth => {
                    let reg = self.vector_reg(&inner, index)?;
                    vs2 = Some(reg);
                    vs1 = Some(reg);
                    word |= (reg << 20) | (reg << 15);
                }
                Op::VdAll => {
                    let reg = self.vector_reg(&inner, index)?;
                    vd = Some(reg);
                    word |= (reg << 7) | (reg << 20) | (reg << 15);
                }
                Op::Rd | Op::Rs1 | Op::Rs2 => {
                    let reg = match operands[index] {
                        Operand::Reg(reg) => u32::from(reg.0),
                        _ => {
                            return Err(self.err(format!(
                                "operand {} of `{name}` must be an integer register",
                                index + 1
                            )));
                        }
                    };
                    word |= match op {
                        Op::Rd => reg << 7,
                        Op::Rs1 => reg << 15,
                        _ => reg << 20,
                    };
                }
                Op::Fd | Op::Fs1 => {
                    let reg = match operands[index] {
                        Operand::FpReg(reg) => u32::from(reg.0),
                        _ => {
                            return Err(self.err(format!(
                                "operand {} of `{name}` must be a floating-point register",
                                index + 1
                            )));
                        }
                    };
                    word |= if *op == Op::Fd { reg << 7 } else { reg << 15 };
                }
                Op::Simm5 => {
                    let value = self.vector_immediate(&inner, index, -16, 15)?;
                    word |= ((value as u32) & 0x1f) << 15;
                }
                Op::Uimm5 => {
                    let value = self.vector_immediate(&inner, index, 0, 31)?;
                    word |= (value as u32) << 15;
                }
                Op::Uimm6 => {
                    let value = self.vector_immediate(&inner, index, 0, 63)? as u32;
                    word |= ((value & 0x1f) << 15) | ((value >> 5) << 26);
                }
                Op::Mem => {
                    let Operand::Mem { base, offset } = &operands[index] else {
                        return Err(
                            self.err(format!("operand {} of `{name}` must be `(rs1)`", index + 1))
                        );
                    };
                    if !matches!(offset, Expr::Const(0)) {
                        return Err(self.err("optional integer offset must be 0"));
                    }
                    word |= u32::from(base.0) << 15;
                }
            }
        }
        if spec.mask == Mask::Optional && !masked {
            word |= VM_BIT;
        }
        if spec.align > 1 {
            let align = u32::from(spec.align);
            if [vd, vs2].into_iter().flatten().any(|reg| reg % align != 0) {
                return Err(self.err(format!(
                    "`{name}` operands must be vector registers aligned to {align}"
                )));
            }
        }
        if let Some(vd) = vd {
            if spec.flags & SEG != 0 {
                let nf = ((spec.word >> 29) & 7) + 1;
                if vs2.is_some_and(|vs2| vs2 >= vd && vs2 < vd + nf) {
                    return Err(self.err(
                        "the destination vector register group cannot overlap the source \
                         vector register group",
                    ));
                }
            }
            if spec.flags & VS2 != 0 && vs2 == Some(vd) || spec.flags & VS1 != 0 && vs1 == Some(vd)
            {
                return Err(self.err(
                    "the destination vector register group cannot overlap the source vector \
                     register group",
                ));
            }
            if spec.flags & NOT_V0 != 0 && vd == 0 {
                return Err(self.err("the destination vector register group cannot be V0"));
            }
            if spec.flags & VM != 0 && masked && vd == 0 {
                return Err(self.err(
                    "the destination vector register group cannot overlap the mask register",
                ));
            }
        }
        Ok(word)
    }

    /// `vsetvli`, `vsetivli` and `vsetvl`.
    fn encode_vset(&mut self, instruction: &Instruction) -> Result<u32, AsmError> {
        let name = instruction.mnemonic.as_str();
        let operands = &instruction.operands;
        if operands.len() < 3 {
            return Err(self.err(format!("`{name}` expects at least 3 operands")));
        }
        let rd = u32::from(self.reg_operand(instruction, 0)?);
        if name == "vsetvl" {
            self.expect_operands(instruction, 3)?;
            let rs1 = u32::from(self.reg_operand(instruction, 1)?);
            let rs2 = u32::from(self.reg_operand(instruction, 2)?);
            return Ok((1 << 31) | (rs2 << 20) | (rs1 << 15) | (7 << 12) | (rd << 7) | OP_V);
        }
        let vtype = self.vtype_operand(instruction, 2)?;
        if name == "vsetvli" {
            let rs1 = u32::from(self.reg_operand(instruction, 1)?);
            Ok((vtype << 20) | (rs1 << 15) | (7 << 12) | (rd << 7) | OP_V)
        } else {
            let uimm = self.vector_immediate(instruction, 1, 0, 31)? as u32;
            if vtype > 0x3ff {
                return Err(self.err("`vsetivli` vtype must fit in 10 bits"));
            }
            Ok((3 << 30) | (vtype << 20) | (uimm << 15) | (7 << 12) | (rd << 7) | OP_V)
        }
    }

    /// The `vtype` operands from `index`: names (`e8, m1, ta, ma`) or one
    /// constant.
    fn vtype_operand(&mut self, instruction: &Instruction, index: usize) -> Result<u32, AsmError> {
        let invalid = || {
            self.err("operand must be e[8|8alt|16|16alt|32|64],m[1|2|4|8|f2|f4|f8],[ta|tu],[ma|mu]")
        };
        let mut names = Vec::new();
        for operand in &instruction.operands[index..] {
            match operand {
                Operand::Expr(Expr::Symbol(name)) => names.push(name.as_str()),
                _ => {
                    names.clear();
                    break;
                }
            }
        }
        if !names.is_empty()
            && let Some(vtype) = vector::parse_vtype(&names)
        {
            return Ok(vtype);
        }
        if instruction.operands.len() == index + 1
            && let Operand::Expr(expr) = &instruction.operands[index]
            && let Ok(value) = self.eval_operand_checked(
                expr,
                &[],
                "operand must be an integer constant",
            )
            && (0..=2047).contains(&value)
        {
            return Ok(value as u32);
        }
        Err(invalid())
    }

    /// `vmslt.vi`, `vmsltu.vi`, `vmsge.vi` and `vmsgeu.vi`.
    fn encode_compare_alias(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        let name = instruction.mnemonic.as_str();
        let (target, zero_target) = match name {
            "vmslt.vi" => ("vmsle.vi", None),
            "vmsltu.vi" => ("vmsleu.vi", Some("vmsne.vv")),
            "vmsge.vi" => ("vmsgt.vi", None),
            _ => ("vmsgtu.vi", Some("vmseq.vv")),
        };
        let count = instruction.operands.len();
        if !(3..=4).contains(&count) {
            return Err(self.err(format!("`{name}` expects 3 or 4 operands, got {count}")));
        }
        self.vector_reg(instruction, 0)?;
        let source = self.vector_reg(instruction, 1)?;
        let value = self.vector_immediate(instruction, 2, -15, 16)?;
        let mut operands = instruction.operands[..2].to_vec();
        let mnemonic = match zero_target {
            Some(zero) if value == 0 => {
                operands.push(Operand::VReg(Reg(source as u8)));
                zero
            }
            _ => {
                operands.push(Operand::Expr(Expr::Const(value - 1)));
                target
            }
        };
        operands.extend(instruction.operands[3..].iter().cloned());
        self.encode_vector(&Instruction {
            mnemonic: mnemonic.to_string(),
            operands,
        })
    }

    /// The `vmsge.vx` and `vmsgeu.vx` macros.
    fn encode_vmsge_vx(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        let name = instruction.mnemonic.as_str();
        let unsigned = name == "vmsgeu.vx";
        let compare = if unsigned { "vmsltu.vx" } else { "vmslt.vx" };
        let ops = &instruction.operands;
        if !(3..=5).contains(&ops.len()) {
            return Err(self.err(format!(
                "`{name}` expects 3 to 5 operands, got {}",
                ops.len()
            )));
        }
        let vd = self.vector_reg(instruction, 0)?;
        self.vector_reg(instruction, 1)?;
        if !matches!(ops[2], Operand::Reg(_)) {
            return Err(self.err(format!("operand 3 of `{name}` must be an integer register")));
        }
        let make = |mnemonic: &str, operands: &[Operand]| Instruction {
            mnemonic: mnemonic.to_string(),
            operands: operands.to_vec(),
        };
        let reg = |number: u8| Operand::VReg(Reg(number));
        let vd_op = reg(vd as u8);
        let v0 = reg(0);
        let mut words = Vec::new();
        match ops.len() {
            3 => {
                words.extend(self.encode_vector(&make(compare, ops))?);
                words.extend(
                    self.encode_vector(&make("vmnand.mm", &[vd_op.clone(), vd_op.clone(), vd_op]))?,
                );
            }
            4 => {
                if !matches!(ops[3], Operand::VMask) {
                    return Err(self.err("expected '.t' suffix"));
                }
                if vd == 0 {
                    return Err(self.err(
                        "the destination vector register group cannot overlap the mask register",
                    ));
                }
                words.extend(self.encode_vector(&make(compare, ops))?);
                words.extend(self.encode_vector(&make("vmxor.mm", &[vd_op.clone(), vd_op, v0]))?);
            }
            _ => {
                if !matches!(ops[3], Operand::VMask) {
                    return Err(self.err("expected '.t' suffix"));
                }
                let vt = match &ops[4] {
                    Operand::VReg(Reg(vt)) if *vt != 0 => *vt,
                    _ => {
                        return Err(self.err(
                            "operand 5 of `vmsge.vx` must be a vector register other than v0",
                        ));
                    }
                };
                if u32::from(vt) == vd {
                    return Err(self.err(
                        "the temporary vector register cannot be the same as the destination register",
                    ));
                }
                let temp = reg(vt);
                let compare_ops = [ops[0].clone(), ops[1].clone(), ops[2].clone()];
                let mut to_temp = compare_ops.clone();
                to_temp[0] = temp.clone();
                words.extend(self.encode_vector(&make(compare, &to_temp))?);
                if vd == 0 {
                    words.extend(
                        self.encode_vector(&make("vmandn.mm", &[vd_op.clone(), vd_op, temp]))?,
                    );
                } else {
                    words.extend(self.encode_vector(&make(
                        "vmandn.mm",
                        &[temp.clone(), v0.clone(), temp.clone()],
                    ))?);
                    words.extend(
                        self.encode_vector(&make(
                            "vmandn.mm",
                            &[vd_op.clone(), vd_op.clone(), v0],
                        ))?,
                    );
                    words.extend(
                        self.encode_vector(&make("vmor.mm", &[vd_op.clone(), temp, vd_op]))?,
                    );
                }
            }
        }
        Ok(words)
    }
}

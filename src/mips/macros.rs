//! LLVM's assembler macros and aliases: everything that expands into more
//! than one instruction or maps an alias form onto a table entry.

use crate::AsmError;
use crate::target::Xlen;

use super::asm::Asm;
use super::ast::{Expr, FpMode, Operand, RelocKind};
use super::insn;
use super::matcher::Imm;

pub fn g(r: u8) -> Operand {
    Operand::Gpr(r)
}

pub fn c(v: i128) -> Operand {
    Operand::Expr(Expr::Const(v))
}

fn rel(kind: RelocKind, e: &Expr) -> Operand {
    Operand::Expr(Expr::Reloc {
        kind,
        value: Box::new(e.clone()),
    })
}

fn fits_i16(v: i128) -> bool {
    (-32768..=32767).contains(&v)
}

fn fits_u16(v: i128) -> bool {
    (0..=65535).contains(&v)
}

const MEM_OPS: &[&str] = &[
    "lb", "lbu", "lh", "lhu", "lw", "lwu", "ll", "lld", "ld", "sb", "sh", "sw", "sc", "scd", "sd",
    "lwc1", "swc1", "ldc1", "sdc1", "lwc2", "swc2", "ldc2", "sdc2", "lwc3", "swc3", "ldc3", "sdc3",
    "swl", "swr", "sdl", "sdr",
];

/// Mnemonics whose two-operand form means `op rd, rd, x`.
const TWO_OPERAND: &[&str] = &[
    "add", "addu", "sub", "subu", "and", "or", "xor", "nor", "sll", "srl", "sra", "mul", "mulo",
    "mulou", "rol", "ror", "dadd", "daddu", "dsub", "dsubu", "dsll", "dsrl", "dsra", "drol",
    "dror", "rem", "remu", "div", "divu", "ddiv", "ddivu", "drem", "dremu", "seq", "sne", "sge",
    "sgt", "sle", "sgeu", "sgtu", "sleu", "addi", "addiu", "andi", "ori", "xori", "daddi",
    "daddiu", "dmul", "dmulo", "dmulou", "rotr", "drotr", "drotr32", "dsll32", "dsrl32", "dsra32",
];

impl Asm<'_> {
    pub fn assemble_instruction(&mut self, m: &str, ops: &[Operand]) -> Result<(), AsmError> {
        if self.is_micro() && self.micro_unsupported(m, ops) {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        if self.is_micro()
            && let ("lwp" | "swp", [Operand::Gpr(rd), Operand::Mem { .. } | Operand::Expr(_)]) =
                (m, ops)
        {
            let base = match &ops[1] {
                Operand::Mem { base, .. } => base,
                _ => &0,
            };
            if *rd == 31 {
                return self.err("invalid operand for instruction");
            }
            if m == "lwp" && rd == base {
                return self.err("source and destination must be different");
            }
        }
        if self.forbidden_slot {
            self.forbidden_slot = false;
            if ends_basic_block(m) {
                self.emit(0, None)?;
            }
        }
        self.assemble_one(m, ops)?;
        // LLVM's microMIPS mode does not fill the forbidden slot.
        if self.opts.reorder && self.opts.arch.is_r6() && !self.is_micro() && has_forbidden_slot(m)
        {
            self.forbidden_slot = true;
        }
        Ok(())
    }

    fn assemble_one(&mut self, m: &str, ops: &[Operand]) -> Result<(), AsmError> {
        let mut ops = ops.to_vec();
        let two_operand = match ops.as_slice() {
            [Operand::Gpr(_), Operand::Gpr(_)] => {
                TWO_OPERAND.contains(&m)
                    && !(self.opts.arch.is_r6()
                        && !self.is_micro()
                        && matches!(m, "mul" | "ddiv" | "ddivu"))
                    && !matches!(
                        m,
                        "nor"
                            | "dmulo"
                            | "dmulou"
                            | "dmul"
                            | "dsra"
                            | "addi"
                            | "addiu"
                            | "andi"
                            | "ori"
                            | "xori"
                            | "daddi"
                            | "daddiu"
                    )
            }
            [Operand::Gpr(_), Operand::Expr(_)] => {
                (TWO_OPERAND.contains(&m) || matches!(m, "slt" | "sltu"))
                    && !matches!(m, "mul" | "mulo" | "mulou" | "dmul" | "dmulo" | "dmulou")
            }
            _ => false,
        };
        if let ([Operand::Gpr(r)], "neg" | "negu" | "not" | "dneg" | "dnegu" | "seb" | "seh") =
            (ops.as_slice(), m)
        {
            ops.push(Operand::Gpr(*r));
        }
        if two_operand {
            if matches!(m, "ddiv" | "ddivu") && ops[0] == Operand::Gpr(0) {
                // LLVM expands this form (with the zero check) instead of
                // taking the hardware instruction.
                if let Operand::Gpr(t) = ops[1] {
                    self.require_64()?;
                    return self.divrem(m, 0, 0, &Operand::Gpr(t));
                }
            }
            ops.insert(1, ops[0].clone());
        }
        if self.macros(m, &ops)? {
            return Ok(());
        }
        if self.emit_table(m, &ops)? {
            return Ok(());
        }
        if insn::table_for(self.is_micro()).contains_key(m) {
            self.err(format!("invalid operands for instruction `{m}`"))
        } else {
            self.err(format!("unknown instruction `{m}`"))
        }
    }

    /// Macros LLVM cannot expand in microMIPS mode: it reports a missing CPU feature.
    fn micro_unsupported(&self, m: &str, ops: &[Operand]) -> bool {
        use Operand::*;
        match (m, ops) {
            ("sle" | "sleu" | "sge" | "sgeu", _) => true,
            ("j", [Gpr(_)]) => self.opts.arch.is_r6(),
            ("sgt" | "sgtu", [_, _, Expr(_)] | [_, Expr(_)]) => true,
            // Release 6 `ll`/`sc` have a 9-bit offset and no expansion.
            ("ll" | "sc", [_, Mem { offset: e, .. } | Expr(e)]) if self.opts.arch.is_r6() => {
                matches!(self.const_value(e), Ok(Some(v)) if !(-256..=255).contains(&v))
            }
            ("addi" | "addiu", [_, _, Expr(e)]) => matches!(
                self.const_value(e),
                Ok(Some(v)) if !(-32768..=32767).contains(&v)
            ),
            // The byte loads have no expansion for a constant offset beyond 16 bits.
            ("lb" | "lbu", [_, Mem { offset: e, .. } | Expr(e)]) => matches!(
                self.const_value(e),
                Ok(Some(v)) if !(-32768..=32767).contains(&v)
            ),
            _ => false,
        }
    }

    /// The assembler temporary, or an error when `.set noat` is in effect.
    pub fn at(&self) -> Result<u8, AsmError> {
        match self.opts.at {
            Some(r) => Ok(r),
            None => self.err("pseudo-instruction requires $at, which is not available"),
        }
    }

    /// Emit a table instruction that must exist.
    pub fn op(&mut self, name: &str, ops: Vec<Operand>) -> Result<(), AsmError> {
        // Operands built by a macro have no source spelling.
        let numeric = std::mem::replace(&mut self.numeric, !0);
        let result = self.emit_table(name, &ops);
        self.numeric = numeric;
        if result? {
            Ok(())
        } else {
            // The expansion needs an instruction this CPU or mode does not have (`lld` and
            // `sdr` with an offset that needs an address computation in microMIPS, ...).
            self.err(format!(
                "instruction requires a CPU feature not currently enabled (`{name}` in the expansion)"
            ))
        }
    }

    /// Emit a table instruction without the `.set reorder` delay-slot `nop`.
    pub fn op_raw(&mut self, name: &str, ops: Vec<Operand>) -> Result<(), AsmError> {
        let saved = self.opts.reorder;
        self.opts.reorder = false;
        let result = self.op(name, ops);
        self.opts.reorder = saved;
        result
    }

    /// The pointer-width add used by address macros.
    fn ptr_addu(&self) -> &'static str {
        if self.target.xlen == Xlen::X64 {
            "daddu"
        } else {
            "addu"
        }
    }

    fn require_64(&self) -> Result<(), AsmError> {
        if self.is_64bit_gpr() {
            Ok(())
        } else {
            self.err("instruction requires a 64-bit architecture")
        }
    }

    fn macros(&mut self, m: &str, ops: &[Operand]) -> Result<bool, AsmError> {
        use Operand::*;
        if self.opts.ext.contains(super::MipsExt::CNMIPS) {
            match (m, ops) {
                // The Octeon instructions take the place of the macros of the same name; the
                // forms with a constant exist in neither.
                ("seq" | "sne", [Gpr(_), Gpr(_), Gpr(_)]) | ("dmul", [Gpr(_), Gpr(_), Gpr(_)]) => {
                    return Ok(false);
                }
                ("seq" | "sne", _) => return self.err("invalid operand for instruction"),
                ("saa" | "saad", [Gpr(t), Mem { offset, base }]) => {
                    return self.saa(m, *t, *base, offset);
                }
                ("saa" | "saad", [Gpr(t), Expr(e)]) => {
                    return self.saa(m, *t, 0, e);
                }
                _ => {}
            }
        }
        if matches!(m, "ld" | "sd") && !self.is_64bit_gpr() {
            return self.pair_access(m, ops);
        }
        if MEM_OPS.contains(&m) || matches!(m, "l.s" | "s.s" | "l.d" | "s.d") {
            if let [Gpr(_) | Fpr(_), Mem { .. } | Expr(_)] = ops {
                return self.mem_macro(m, ops);
            }
            return Ok(false);
        }
        match (m, ops) {
            ("beqc" | "bnec" | "bgec" | "bltc" | "bgeuc" | "bltuc", [Gpr(a), Gpr(b), target])
                if self.opts.arch.is_r6() =>
            {
                if a == b {
                    return self.err("registers must be different");
                }
                if *a == 0 || *b == 0 {
                    return self.err("invalid operand ($zero) for instruction");
                }
                if matches!(m, "bgec" | "bltc" | "bgeuc" | "bltuc") {
                    return Ok(false);
                }
                // The same opcode encodes two branches, told apart by the
                // register order; LLVM sorts the operands to pick one.
                let (lo, hi) = if a <= b { (*a, *b) } else { (*b, *a) };
                self.op(m, vec![g(lo), g(hi), target.clone()])?;
            }
            ("bovc" | "bnvc", [Gpr(a), Gpr(b), target]) if self.opts.arch.is_r6() => {
                let (lo, hi) = if a <= b { (*a, *b) } else { (*b, *a) };
                let regs = if self.is_micro() {
                    vec![g(lo), g(hi)]
                } else {
                    vec![g(hi), g(lo)]
                };
                self.op(m, vec![regs[0].clone(), regs[1].clone(), target.clone()])?;
            }
            (
                "ext" | "ins" | "dext" | "dextm" | "dextu" | "dins" | "dinsm" | "dinsu",
                [Gpr(t), Gpr(s), Expr(pos), Expr(size)],
            ) => {
                let pos = self.require_const(pos, "bit position")?;
                let size = self.require_const(size, "bit size")?;
                self.bitfield(m, *t, *s, pos, size)?;
            }
            ("nop", []) => {
                self.emit(0, None)?;
            }
            ("move", [Gpr(d), Gpr(s)]) if self.is_micro() => self.op("move", vec![g(*d), g(*s)])?,
            ("move", [Gpr(d), Gpr(s)]) => self.op("or", vec![g(*d), g(*s), g(0)])?,
            ("li", [Gpr(d), Expr(e)]) => self.li(*d, e, false)?,
            ("dli", [Gpr(d), Expr(e)]) => {
                self.require_64()?;
                self.li(*d, e, true)?
            }
            ("la" | "dla", [Gpr(d), rest]) => {
                if m == "dla" {
                    self.require_64()?;
                }
                match rest {
                    Expr(e) => self.la(*d, e, None)?,
                    Mem { offset, base } => self.la(*d, offset, Some(*base))?,
                    _ => return Ok(false),
                }
            }
            ("neg", [Gpr(d), Gpr(s)]) => self.op("sub", vec![g(*d), g(0), g(*s)])?,
            ("negu", [Gpr(d), Gpr(s)]) => self.op("subu", vec![g(*d), g(0), g(*s)])?,
            ("dneg", [Gpr(d), Gpr(s)]) => self.op("dsub", vec![g(*d), g(0), g(*s)])?,
            ("dnegu", [Gpr(d), Gpr(s)]) => self.op("dsubu", vec![g(*d), g(0), g(*s)])?,
            ("not", [Gpr(d), Gpr(s)]) => self.op("nor", vec![g(*d), g(*s), g(0)])?,
            ("abs", [Gpr(d), Gpr(s)]) => {
                // bgez s, +8; move d, s (in the delay slot); neg d, s
                if d == s {
                    self.op_raw("bgez", vec![g(*s), c(8)])?;
                    self.emit(0, None)?;
                } else {
                    self.op_raw("bgez", vec![g(*s), c(8)])?;
                    self.op("addu", vec![g(*d), g(*s), g(0)])?;
                }
                self.op("sub", vec![g(*d), g(0), g(*s)])?;
            }
            // microMIPS: a constant target in range selects the 16-bit `b16`.
            ("b", [Expr(e)])
                if self.is_micro()
                    && self
                        .const_value(e)?
                        .is_some_and(|v| (-1024..=1022).contains(&v)) =>
            {
                self.op("b", ops.to_vec())?
            }
            // Release 6 microMIPS: LLVM emits `beq $0,$0` and still fills a delay slot.
            ("b", [Expr(_)]) if self.is_micro() && self.opts.arch.is_r6() => {
                self.op("b#r6", ops.to_vec())?;
                self.delay_nop("b")?;
            }
            ("b", [Expr(_)]) => self.op("beq", vec![g(0), g(0), ops[0].clone()])?,
            ("bal", [Expr(_)]) => self.op("bal", vec![ops[0].clone()])?,
            ("beqz" | "bnez" | "beqzl" | "bnezl", [Gpr(s), Expr(_)]) => {
                let real = match m {
                    "beqz" => "beq",
                    "bnez" => "bne",
                    "beqzl" => "beql",
                    _ => "bnel",
                };
                self.op(real, vec![g(*s), g(0), ops[1].clone()])?
            }
            ("j", [Gpr(s)]) => {
                // Release 6 has no `jr` encoding of its own: LLVM links.
                let name = if self.opts.arch.is_r6() { "jalr" } else { "jr" };
                self.op(name, vec![g(*s)])?
            }
            ("jal", [Gpr(s)]) => self.op("jalr", vec![g(*s)])?,
            ("jal", [Gpr(d), Gpr(s)]) if self.is_micro() && self.opts.arch.is_r6() => {
                // `jalrc` has no delay slot; LLVM still appends the `nop`.
                self.op("jalrc", vec![g(*d), g(*s)])?;
                self.emit(0, None)?;
            }
            ("jal", [Gpr(d), Gpr(s)]) => self.op("jalr", vec![g(*d), g(*s)])?,
            ("beq" | "bne" | "beql" | "bnel", [Gpr(s), Expr(imm), Expr(_)]) => {
                let target = ops[2].clone();
                // LLVM fills the delay slot with a 32-bit nop here in microMIPS.
                self.long_delay_nop = true;
                let result = self.imm_branch(m, *s, imm, target);
                self.long_delay_nop = false;
                result?
            }
            (
                "bgt" | "bge" | "blt" | "ble" | "bgtu" | "bgeu" | "bltu" | "bleu" | "bgtl" | "bgel"
                | "bltl" | "blel" | "bgtul" | "bgeul" | "bltul" | "bleul",
                [Gpr(a), rhs @ (Gpr(_) | Expr(_)), Expr(_)],
            ) => self.compare_branch(m, *a, rhs, ops[2].clone())?,
            ("add" | "addu" | "dadd" | "daddu", [Gpr(d), Gpr(s), Expr(e)]) => {
                return self.add_imm(m, *d, *s, e);
            }
            ("sub" | "subu" | "dsub" | "dsubu", [Gpr(d), Gpr(s), Expr(e)]) => {
                return self.sub_imm(m, *d, *s, e);
            }
            ("and" | "or" | "xor" | "nor", [Gpr(d), Gpr(s), Expr(e)]) => {
                return self.logic_imm(m, *d, *s, e);
            }
            ("slt" | "sltu", [Gpr(d), Gpr(s), Expr(e)]) => {
                return self.slt_imm(m, *d, *s, e);
            }
            ("sll" | "srl" | "sra" | "dsll" | "dsrl" | "dsra", [Gpr(d), Gpr(t), Gpr(s)]) => {
                self.op(&format!("{m}v"), vec![g(*d), g(*t), g(*s)])?
            }
            ("dsll" | "dsrl" | "dsra" | "drotr", [Gpr(d), Gpr(t), Expr(e)]) => {
                let v = self.require_const(e, "shift amount")?;
                if (32..=63).contains(&v) {
                    self.op(&format!("{m}32"), vec![g(*d), g(*t), c(v - 32)])?
                } else {
                    return Ok(false);
                }
            }
            ("rol" | "ror" | "drol" | "dror", [Gpr(d), Gpr(s), rhs]) => {
                self.rotate(m, *d, *s, rhs)?
            }
            ("trunc.w.s" | "trunc.w.d", [Fpr(fd), Fpr(fs), Gpr(t)])
                if self.opts.arch == super::MipsArch::Mips1 =>
            {
                // MIPS I has no `trunc.w`: round toward zero through the FCSR.
                let at = self.at()?;
                if *t == 0 || *t == 1 || *t == at {
                    // The saved FCSR would be lost (or written back as zero).
                    return self.err("the scratch register of trunc.w cannot be $zero or $at");
                }
                let fcsr = Operand::Gpr(31);
                self.op("cfc1", vec![g(*t), fcsr.clone()])?;
                self.op("cfc1", vec![g(*t), fcsr.clone()])?;
                self.nop_filler()?;
                self.op("ori", vec![g(at), g(*t), c(3)])?;
                self.op("xori", vec![g(at), g(at), c(2)])?;
                self.op("ctc1", vec![g(at), fcsr.clone()])?;
                self.nop_filler()?;
                let cvt = if m == "trunc.w.s" {
                    "cvt.w.s"
                } else {
                    "cvt.w.d"
                };
                self.op(cvt, vec![Fpr(*fd), Fpr(*fs)])?;
                self.op("ctc1", vec![g(*t), fcsr])?;
                self.nop_filler()?;
            }
            ("dsubi", [Gpr(d), Expr(e)]) if self.opts.arch.is_64bit() => {
                // `dsubi rd, imm` is `daddi rd, rd, -imm`.
                let v = self.require_imm(e, "immediate")?;
                self.op("daddi", vec![g(*d), g(*d), c(-v)])?
            }
            ("dmul", [Gpr(d), Gpr(s), Gpr(t)]) if !self.opts.arch.is_r6() => {
                self.require_64()?;
                self.op("dmultu", vec![g(*s), g(*t)])?;
                self.op("mflo", vec![g(*d)])?;
            }
            ("dmul", [Gpr(d), Gpr(s), Expr(e)]) if !self.opts.arch.is_r6() => {
                self.require_64()?;
                let at = self.at()?;
                let v = self.require_imm32(e, "multiplier")?;
                self.load_li32(at, v, None)?;
                self.op("dmult", vec![g(*s), g(at)])?;
                self.op("mflo", vec![g(*d)])?;
            }
            ("mul", [Gpr(d), Gpr(s), Expr(e)]) => {
                let at = self.at()?;
                let v = self.require_imm32(e, "multiplier")?;
                self.load_li32(at, v, None)?;
                self.op("mult", vec![g(*s), g(at)])?;
                self.op("mflo", vec![g(*d)])?;
            }
            ("mulo" | "mulou", [Gpr(d), Gpr(s), Gpr(t)]) => self.mulo(m, *d, *s, *t)?,
            ("dmulo" | "dmulou", [Gpr(d), Gpr(s), Gpr(t)]) if !self.opts.arch.is_r6() => {
                self.require_64()?;
                self.mulo(m, *d, *s, *t)?
            }
            (
                "div" | "divu" | "ddiv" | "ddivu" | "rem" | "remu" | "drem" | "dremu",
                [Gpr(d), Gpr(s), rhs @ (Gpr(_) | Expr(_))],
            ) => {
                if self.opts.arch.is_r6() {
                    if matches!(m, "div" | "divu" | "ddiv" | "ddivu") {
                        return Ok(false);
                    }
                    return self.err("instruction requires a CPU feature not currently enabled");
                }
                if *d == 0
                    && matches!(rhs, Gpr(t) if *t != 0 || matches!(m, "div" | "divu" | "ddiv" | "ddivu"))
                {
                    // Writing the result to $zero leaves only the division.
                    if matches!(m, "div" | "divu" | "ddiv" | "ddivu") {
                        return Ok(false);
                    }
                    let hw = match m {
                        "rem" => "div",
                        "remu" => "divu",
                        "drem" => "ddiv",
                        _ => "ddivu",
                    };
                    if m.starts_with("drem") {
                        self.require_64()?;
                    }
                    self.op(hw, vec![g(0), g(*s), ops[2].clone()])?;
                    return Ok(true);
                }
                if matches!(rhs, Gpr(0)) {
                    if m.starts_with("ddiv") || m.starts_with("drem") {
                        self.require_64()?;
                    }
                    self.op("break", vec![c(7)])?;
                    return Ok(true);
                }
                self.divrem(m, *d, *s, rhs)?
            }
            (
                "seq" | "sne" | "sge" | "sgt" | "sle" | "sgeu" | "sgtu" | "sleu",
                [Gpr(d), Gpr(s), rhs @ (Gpr(_) | Expr(_))],
            ) => self.set_compare(m, *d, *s, rhs)?,
            ("ulh" | "ulhu" | "ush", _) if self.opts.arch.is_r6() => {
                return self.err("instruction requires a CPU feature not currently enabled");
            }
            ("ulw" | "usw" | "ulh" | "ulhu" | "ush", [Gpr(rt), Mem { offset, base }]) => {
                self.unaligned(m, *rt, offset, *base)?
            }
            ("ulw" | "usw" | "ulh" | "ulhu" | "ush", [Gpr(rt), Expr(offset)]) => {
                self.unaligned(m, *rt, offset, 0)?
            }
            ("li.s" | "li.d", [Fpr(_) | Gpr(_), Expr(e)]) => self.li_fp(m, &ops[0], e)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

// Immediate loads and address materialisation.
impl Asm<'_> {
    /// `li` (`is64 == false`, a 32-bit immediate) and `dli`.
    fn li(&mut self, rd: u8, e: &Expr, is64: bool) -> Result<(), AsmError> {
        let Some(v) = self.const_value(e)? else {
            return self.err("`li` needs a constant; use `la` for symbols");
        };
        if is64 {
            if !(-(1i128 << 63)..(1i128 << 64)).contains(&v) {
                return self.err("expected 64-bit immediate");
            }
            self.load_imm(rd, v as i64, false, false, None)
        } else {
            self.load_li32(rd, v, None)
        }
    }

    /// A constant macro operand.  Where the operation is 32 bits wide (or the
    /// register file is), LLVM accepts values from -2^32 up to 2^33 and keeps
    /// the low 32 bits as a signed number.
    fn require_imm(&self, e: &Expr, what: &str) -> Result<i128, AsmError> {
        if self.is_64bit_gpr() {
            self.require_const(e, what)
        } else {
            self.require_imm32(e, what)
        }
    }

    /// Like `require_imm`, for the operations where LLVM only takes values
    /// that fit 32 bits signed or unsigned.
    fn require_imm_strict(&self, e: &Expr, what: &str) -> Result<i128, AsmError> {
        let v = self.require_const(e, what)?;
        if self.is_64bit_gpr() {
            return Ok(v);
        }
        if !(-(1i128 << 31)..(1i128 << 32)).contains(&v) {
            return self.err("expected 32-bit immediate");
        }
        Ok(i128::from(v as u32 as i32))
    }

    /// The immediate of an operation that LLVM expands with a 32-bit load.
    fn require_imm32(&self, e: &Expr, what: &str) -> Result<i128, AsmError> {
        let v = self.require_const(e, what)?;
        // LLVM also accepts -2^32..2^33 and silently drops the upper bits; that is an error here.
        if !(-(1i128 << 31)..(1i128 << 32)).contains(&v) {
            return self.err("expected 32-bit immediate");
        }
        Ok(i128::from(v as u32 as i32))
    }

    /// Load a macro immediate: 32 bits, or the full 64 bits on a 64-bit
    /// register file when the value does not fit a sign-extended 32-bit one.
    pub fn load_imm32(&mut self, rd: u8, v: i128, src: Option<u8>) -> Result<(), AsmError> {
        if self.is_64bit_gpr() && !(-(1i128 << 31)..(1i128 << 31)).contains(&v) {
            if !(-(1i128 << 63)..(1i128 << 64)).contains(&v) {
                return self.err("expected 64-bit immediate");
            }
            return self.load_imm(rd, v as i64, false, false, src);
        }
        self.load_li32(rd, v, src)
    }

    /// The 32-bit immediate form of `li`.
    pub fn load_li32(&mut self, rd: u8, v: i128, src: Option<u8>) -> Result<(), AsmError> {
        if !(-(1i128 << 31)..(1i128 << 32)).contains(&v) {
            return self.err("expected 32-bit immediate");
        }
        self.load_imm(rd, v as i32 as i64, true, false, src)
    }

    /// `loadImmediate` for an address-like constant: 32-bit on 32-bit CPUs
    /// and full width (with `daddiu` for small values) on 64-bit ones.
    fn load_addr_imm(&mut self, rd: u8, v: i128) -> Result<(), AsmError> {
        if self.is_64bit_gpr() {
            if !(-(1i128 << 63)..(1i128 << 64)).contains(&v) {
                return self.err("expected 64-bit immediate");
            }
            self.load_imm(rd, v as i64, false, true, None)
        } else {
            self.load_imm32(rd, v, None)
        }
    }

    fn load_addr_imm_base(&mut self, rd: u8, v: i128, src: Option<u8>) -> Result<(), AsmError> {
        if self.is_64bit_gpr() {
            self.load_imm(rd, v as i64, false, true, src)
        } else {
            self.load_imm32(rd, v, src)
        }
    }

    /// LLVM's `loadImmediate`.
    pub fn load_imm(
        &mut self,
        rd: u8,
        v: i64,
        is32: bool,
        is_addr: bool,
        src: Option<u8>,
    ) -> Result<(), AsmError> {
        if !is32 {
            self.require_64()?;
        }
        let mut tmp = rd;
        if src == Some(rd) {
            tmp = self.at()?;
        }
        let finish = |this: &mut Self| -> Result<(), AsmError> {
            if let Some(src) = src {
                let add = this.ptr_addu();
                this.op(add, vec![g(rd), g(tmp), g(src)])?;
            }
            Ok(())
        };
        if (-32768..=32767).contains(&v) {
            let name = if is_addr && !is32 && self.is_64bit_gpr() {
                "daddiu"
            } else {
                "addiu"
            };
            return self.op(name, vec![g(rd), g(src.unwrap_or(0)), c(v as i128)]);
        }
        if (0..=65535).contains(&v) {
            self.op("ori", vec![g(tmp), g(0), c(v as i128)])?;
            return finish(self);
        }
        if v == 0xffff_ffff {
            self.op("lui", vec![g(tmp), c(0xffff)])?;
            self.op("dsrl32", vec![g(tmp), g(tmp), c(0)])?;
            return finish(self);
        }
        if i32::try_from(v).is_ok() {
            self.op("lui", vec![g(tmp), c(((v >> 16) & 0xffff) as i128)])?;
            if v & 0xffff != 0 {
                self.op("ori", vec![g(tmp), g(tmp), c((v & 0xffff) as i128)])?;
            }
            return finish(self);
        }
        // A single run of at most 16 significant bits: `ori` and one shift.
        let bits = v as u64;
        let (lz, tz) = (bits.leading_zeros(), bits.trailing_zeros());
        if 64 - lz - tz <= 16 {
            let shift = 48 - lz;
            self.op(
                "ori",
                vec![g(tmp), g(0), c(((bits >> shift) & 0xffff) as i128)],
            )?;
            self.shift_left(tmp, shift)?;
            return finish(self);
        }
        let top = (v >> 32) as i32 as i64;
        let chunks = [(bits >> 16) & 0xffff, bits & 0xffff];
        let mut zeros = 0u32;
        let mut started = false;
        if top != 0 {
            if (-32768..=32767).contains(&top) {
                self.op("addiu", vec![g(tmp), g(0), c(top as i128)])?;
            } else if (0..=65535).contains(&top) {
                self.op("ori", vec![g(tmp), g(0), c(top as i128)])?;
            } else {
                self.op("lui", vec![g(tmp), c(((top >> 16) & 0xffff) as i128)])?;
                if top & 0xffff != 0 {
                    self.op("ori", vec![g(tmp), g(tmp), c((top & 0xffff) as i128)])?;
                }
            }
            started = true;
        }
        for chunk in chunks {
            if chunk == 0 {
                zeros += 1;
                continue;
            }
            if started {
                self.shift_left(tmp, 16 * (zeros + 1))?;
                self.op("ori", vec![g(tmp), g(tmp), c(chunk as i128)])?;
            } else {
                self.op("ori", vec![g(tmp), g(0), c(chunk as i128)])?;
                started = true;
            }
            zeros = 0;
        }
        if zeros > 0 {
            self.shift_left(tmp, 16 * zeros)?;
        }
        finish(self)
    }

    fn shift_left(&mut self, reg: u8, amount: u32) -> Result<(), AsmError> {
        if amount >= 32 {
            self.op("dsll32", vec![g(reg), g(reg), c((amount - 32) as i128)])
        } else {
            self.op("dsll", vec![g(reg), g(reg), c(amount as i128)])
        }
    }

    /// `la`/`dla`: load an address or a constant, optionally adding a base.
    fn la(&mut self, rd: u8, e: &Expr, base: Option<u8>) -> Result<(), AsmError> {
        if let Some(v) = self.const_value(e)? {
            if !(-(1i128 << 63)..(1i128 << 64)).contains(&v) {
                return self.err("expected 64-bit immediate");
            }
            let base = base.filter(|b| *b != 0);
            if !self.is_64bit_gpr() {
                if !(-(1i128 << 31)..(1i128 << 32)).contains(&v) {
                    return self.err("expected 32-bit immediate");
                }
                return self.load_imm(rd, v as i32 as i64, true, true, base);
            }
            return self.load_imm(rd, v as i64, false, true, base);
        }
        let e = self.target_of(e);
        let at_needed = base == Some(rd);
        let tmp = if at_needed { self.at()? } else { rd };
        if self.target.xlen == Xlen::X64 {
            let at = self.at()?;
            self.op("lui", vec![g(tmp), rel(RelocKind::Highest, &e)])?;
            self.op("lui", vec![g(at), rel(RelocKind::Hi, &e)])?;
            self.op("daddiu", vec![g(tmp), g(tmp), rel(RelocKind::Higher, &e)])?;
            self.op("daddiu", vec![g(at), g(at), rel(RelocKind::Lo, &e)])?;
            self.op("dsll32", vec![g(tmp), g(tmp), c(0)])?;
            self.op("daddu", vec![g(tmp), g(tmp), g(at)])?;
        } else {
            self.op("lui", vec![g(tmp), rel(RelocKind::Hi, &e)])?;
            self.op("addiu", vec![g(tmp), g(tmp), rel(RelocKind::Lo, &e)])?;
        }
        if let Some(base) = base.filter(|b| *b != 0) {
            let add = self.ptr_addu();
            self.op(add, vec![g(rd), g(tmp), g(base)])?;
        } else if tmp != rd {
            self.op("or", vec![g(rd), g(tmp), g(0)])?;
        }
        Ok(())
    }

    /// Loads and stores whose offset is out of range or symbolic.
    fn mem_macro(&mut self, m: &str, ops: &[Operand]) -> Result<bool, AsmError> {
        let (real, is_fp_alias) = match m {
            "l.s" => ("lwc1", true),
            "s.s" => ("swc1", true),
            "l.d" => ("ldc1", true),
            "s.d" => ("sdc1", true),
            other => (other, false),
        };
        if is_fp_alias && self.opts.arch == super::MipsArch::Mips1 {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        let rt = ops[0].clone();
        let (offset, base) = match &ops[1] {
            Operand::Mem { offset, base } => (offset.clone(), *base),
            Operand::Expr(e) => (e.clone(), 0),
            _ => return Ok(false),
        };
        let direct = |this: &mut Self, mem: Operand| this.op(real, vec![rt.clone(), mem]);
        let is_load = matches!(
            real,
            "lb" | "lbu" | "lh" | "lhu" | "lw" | "lwu" | "ll" | "lld" | "ld"
        );
        let rt_reg = match rt {
            Operand::Gpr(r) => Some(r),
            _ => None,
        };
        let no_expand = matches!(real, "lwl" | "lwr" | "ldl" | "ldr");
        let _ = no_expand;
        match self.imm_of(&offset) {
            Ok(Imm::Const(v))
                if self.opts.arch.is_r6() && matches!(real, "ll" | "sc" | "lld" | "scd") =>
            {
                if (-256..256).contains(&v) {
                    return Ok(false);
                }
                let limit = if self.is_64bit_gpr() {
                    1i128 << 63
                } else {
                    1i128 << 31
                };
                if !(-limit..limit).contains(&v) {
                    return self.err("memory offset is out of range");
                }
                let tmp = self.mem_temp(is_load, rt_reg, base)?;
                self.load_addr_imm_base(tmp, v, Some(base).filter(|b| *b != 0))?;
                direct(
                    self,
                    Operand::Mem {
                        offset: Expr::Const(0),
                        base: tmp,
                    },
                )?;
                Ok(true)
            }
            Ok(Imm::Const(v)) => {
                if fits_i16(v) {
                    if is_fp_alias {
                        direct(
                            self,
                            Operand::Mem {
                                offset: Expr::Const(v),
                                base,
                            },
                        )?;
                        return Ok(true);
                    }
                    return Ok(false);
                }
                if is_fp_alias || real.ends_with("c1") || real.ends_with("c2") {
                    return self.err("expected memory with 16-bit signed offset");
                }
                let limit = if self.is_64bit_gpr() {
                    1i128 << 63
                } else {
                    1i128 << 31
                };
                if !(-limit..limit).contains(&v) {
                    return self.err("memory offset is out of range");
                }
                let tmp = self.mem_temp(is_load, rt_reg, base)?;
                let lo = (v & 0xffff) as u16 as i16 as i128;
                self.load_addr_imm_base(tmp, v - lo, Some(base).filter(|b| *b != 0))?;
                direct(
                    self,
                    Operand::Mem {
                        offset: Expr::Const(lo),
                        base: tmp,
                    },
                )?;
                Ok(true)
            }
            Ok(Imm::Fix(kind, inner)) => {
                if is_fp_alias {
                    let offset = Expr::Reloc {
                        kind: match kind {
                            super::asm::FixKind::Lo16 => RelocKind::Lo,
                            super::asm::FixKind::Hi16 => RelocKind::Hi,
                            super::asm::FixKind::Higher16 => RelocKind::Higher,
                            _ => RelocKind::Highest,
                        },
                        value: Box::new(inner),
                    };
                    direct(self, Operand::Mem { offset, base })?;
                    return Ok(true);
                }
                Ok(false)
            }
            Err(_) => {
                let e = self.target_of(&offset);
                let tmp = self.mem_temp(is_load, rt_reg, base)?;
                if self.target.xlen == Xlen::X64 {
                    self.op("lui", vec![g(tmp), rel(RelocKind::Highest, &e)])?;
                    self.op("daddiu", vec![g(tmp), g(tmp), rel(RelocKind::Higher, &e)])?;
                    self.op("dsll", vec![g(tmp), g(tmp), c(16)])?;
                    self.op("daddiu", vec![g(tmp), g(tmp), rel(RelocKind::Hi, &e)])?;
                    self.op("dsll", vec![g(tmp), g(tmp), c(16)])?;
                } else {
                    self.op("lui", vec![g(tmp), rel(RelocKind::Hi, &e)])?;
                }
                if base != 0 {
                    let add = self.ptr_addu();
                    self.op(add, vec![g(tmp), g(tmp), g(base)])?;
                }
                direct(
                    self,
                    Operand::Mem {
                        offset: Expr::Reloc {
                            kind: RelocKind::Lo,
                            value: Box::new(e),
                        },
                        base: tmp,
                    },
                )?;
                Ok(true)
            }
        }
    }

    /// The temporary for a memory macro: the loaded register when that is
    /// safe, `$at` otherwise.
    fn mem_temp(&self, is_load: bool, rt: Option<u8>, base: u8) -> Result<u8, AsmError> {
        match rt {
            Some(r) if is_load && r != base && r != 0 => Ok(r),
            _ => self.at(),
        }
    }

    fn tmp_for(&self, d: u8, s: u8) -> Result<u8, AsmError> {
        if d == s { self.at() } else { Ok(d) }
    }

    /// The temporary for a trapping `add`/`sub` family macro.  LLVM uses the destination even
    /// when it is `$zero`, so the constant is lost and the overflow trap checks `rs + 0`;
    /// `$at` is used here so the trap is kept.
    fn tmp_for_trap(&self, d: u8, s: u8) -> Result<u8, AsmError> {
        if d == s || d == 0 { self.at() } else { Ok(d) }
    }

    fn add_imm(&mut self, m: &str, d: u8, s: u8, e: &Expr) -> Result<bool, AsmError> {
        let v = if matches!(m, "add" | "addu") {
            self.require_imm32(e, "immediate")?
        } else {
            self.require_imm(e, "immediate")?
        };
        self.add_value(m, d, s, v)
    }

    fn add_value(&mut self, m: &str, d: u8, s: u8, v: i128) -> Result<bool, AsmError> {
        let imm_name = match m {
            "add" => "addi",
            "addu" => "addiu",
            "dadd" => "daddi",
            _ => "daddiu",
        };
        // Release 6 has no `addi`: microMIPS release 6 expands `add` with a constant through a
        // temporary (LLVM emits a release 2 word that means `aui` here, except for the
        // 0x8000..0xffff range where it does the same).
        let r6_micro_add = self.is_micro() && self.opts.arch.is_r6() && m == "add";
        if fits_i16(v) && !r6_micro_add {
            self.op(imm_name, vec![g(d), g(s), c(v)])?;
            return Ok(true);
        }
        // LLVM's release 6 microMIPS expands `add` with an `ori` when the constant fits 16
        // unsigned bits (a correct sequence); larger ones come out with base-ISA words.
        let micro_ori = r6_micro_add;
        if self.opts.arch.is_r6() && matches!(m, "add" | "dadd") && !micro_ori {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        if matches!(m, "dadd" | "daddu") {
            return self.err("immediate does not fit in 16 bits");
        }
        let tmp = if matches!(m, "add" | "dadd") {
            self.tmp_for_trap(d, s)?
        } else {
            self.tmp_for(d, s)?
        };
        self.load_li32(tmp, v, None)?;
        if tmp == d {
            self.op(m, vec![g(d), g(tmp), g(s)])?;
        } else {
            self.op(m, vec![g(d), g(s), g(tmp)])?;
        }
        Ok(true)
    }

    fn sub_imm(&mut self, m: &str, d: u8, s: u8, e: &Expr) -> Result<bool, AsmError> {
        let v = self.require_const(e, "immediate")?;
        if matches!(m, "sub" | "subu")
            && !self.is_64bit_gpr()
            && !(-(1i128 << 31)..(1i128 << 32)).contains(&-v)
        {
            return self.err("expected 32-bit immediate");
        }
        if m == "sub" && v == -(1i128 << 31) && !self.opts.arch.is_r6() {
            // LLVM adds 0x80000000 instead, which tests the opposite overflow (and is not a
            // sign-extended operand on 64-bit CPUs); subtract the constant itself.
            let tmp = self.tmp_for_trap(d, s)?;
            self.load_imm32(tmp, v, None)?;
            self.op("sub", vec![g(d), g(s), g(tmp)])?;
            return Ok(true);
        }
        // LLVM negates the immediate and emits the matching add.
        let add = match m {
            "sub" => "add",
            "subu" => "addu",
            "dsub" => "dadd",
            _ => "daddu",
        };
        if self.is_64bit_gpr() && matches!(m, "sub" | "subu") && !fits_i16(-v) {
            // LLVM negates at full width and loads the result without
            // narrowing it.
            if self.opts.arch.is_r6() && m == "sub" {
                return self.err("instruction requires a CPU feature not currently enabled");
            }
            let tmp = if matches!(add, "add" | "dadd") {
                self.tmp_for_trap(d, s)?
            } else {
                self.tmp_for(d, s)?
            };
            self.load_imm32(tmp, -v, None)?;
            if tmp == d {
                self.op(add, vec![g(d), g(tmp), g(s)])?;
            } else {
                self.op(add, vec![g(d), g(s), g(tmp)])?;
            }
            return Ok(true);
        }
        if matches!(m, "sub" | "subu") && !self.is_64bit_gpr() {
            let narrowed = i128::from((-v) as u32 as i32);
            if !fits_i16(-v) {
                // LLVM tests the 16-bit form before narrowing to 32 bits.
                if self.opts.arch.is_r6() && m == "sub" {
                    return self.err("instruction requires a CPU feature not currently enabled");
                }
                let tmp = if matches!(add, "add" | "dadd") {
                    self.tmp_for_trap(d, s)?
                } else {
                    self.tmp_for(d, s)?
                };
                self.load_li32(tmp, narrowed, None)?;
                if tmp == d {
                    self.op(add, vec![g(d), g(tmp), g(s)])?;
                } else {
                    self.op(add, vec![g(d), g(s), g(tmp)])?;
                }
                return Ok(true);
            }
            return self.add_value(add, d, s, narrowed);
        }
        self.add_value(add, d, s, -v)
    }

    fn logic_imm(&mut self, m: &str, d: u8, s: u8, e: &Expr) -> Result<bool, AsmError> {
        let v = self.require_imm(e, "immediate")?;
        if fits_u16(v) && m != "nor" {
            self.op(&format!("{m}i"), vec![g(d), g(s), c(v)])?;
            return Ok(true);
        }
        let tmp = self.tmp_for(d, s)?;
        self.load_imm32(tmp, v, None)?;
        if tmp == d {
            self.op(m, vec![g(d), g(tmp), g(s)])?;
        } else {
            self.op(m, vec![g(d), g(s), g(tmp)])?;
        }
        Ok(true)
    }

    fn slt_imm(&mut self, m: &str, d: u8, s: u8, e: &Expr) -> Result<bool, AsmError> {
        let v = self.require_imm(e, "immediate")?;
        if fits_i16(v) {
            self.op(
                if m == "slt" { "slti" } else { "sltiu" },
                vec![g(d), g(s), c(v)],
            )?;
            return Ok(true);
        }
        if d != s {
            // LLVM builds `slt d, tmp, s` with the constant in `d`, which
            // computes `imm < s`; refuse rather than reproduce that.
            return self.err("immediate does not fit in 16 bits; LLVM miscompiles this form");
        }
        let at = self.at()?;
        self.load_imm32(at, v, None)?;
        self.op(m, vec![g(d), g(s), g(at)])?;
        Ok(true)
    }

    fn rotate(&mut self, m: &str, d: u8, s: u8, rhs: &Operand) -> Result<(), AsmError> {
        let dword = m.starts_with('d');
        if !self.opts.arch.has_r2() {
            return self.rotate_without_rotr(m, d, s, rhs);
        }
        let left = m.ends_with("ol");
        match rhs {
            Operand::Expr(e) => {
                let v = self.rotate_amount(e, dword)?;
                let width = if dword { 64 } else { 32 };
                let amount = if left { (width - v) % width } else { v };
                if dword {
                    if amount < 32 {
                        self.op("drotr", vec![g(d), g(s), c(amount)])
                    } else {
                        self.op("drotr32", vec![g(d), g(s), c(amount - 32)])
                    }
                } else {
                    self.op("rotr", vec![g(d), g(s), c(amount)])
                }
            }
            Operand::Gpr(t) => {
                let var = if dword { "drotrv" } else { "rotrv" };
                if left {
                    let tmp = if d == s { self.at()? } else { d };
                    let neg = if dword { "dsubu" } else { "subu" };
                    self.op(neg, vec![g(tmp), g(0), g(*t)])?;
                    self.op(var, vec![g(d), g(s), g(tmp)])
                } else {
                    self.op(var, vec![g(d), g(s), g(*t)])
                }
            }
            _ => self.err("invalid operand for rotate"),
        }
    }

    /// `beq`/`bne` of a register against an immediate.
    fn imm_branch(&mut self, m: &str, s: u8, imm: &Expr, target: Operand) -> Result<(), AsmError> {
        match self.const_value(imm)? {
            Some(0) => self.op(m, vec![g(s), g(0), target])?,
            Some(v) => {
                let at = self.at()?;
                self.load_addr_imm(at, v)?;
                self.op(m, vec![g(s), g(at), target])?
            }
            None => return self.err("branch comparison value must be a constant"),
        }
        Ok(())
    }

    /// Octeon+ `saa`/`saad`: the address is `($base)` only; an offset is added to the base in
    /// `$at` first, the way LLVM does.
    fn saa(&mut self, m: &str, t: u8, base: u8, offset: &Expr) -> Result<bool, AsmError> {
        if !self.opts.ext.contains(super::MipsExt::CNMIPSP) {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        let word = if m == "saa" { 0x7000_0018 } else { 0x7000_0019 };
        let Some(v) = self.const_value(offset)? else {
            return self.err("saa needs a constant offset");
        };
        // With 32-bit registers an offset above 0x7fffffff wraps around.
        let v = if self.target.xlen != Xlen::X64 && (0x8000_0000..=0xffff_ffff).contains(&v) {
            v - (1 << 32)
        } else {
            v
        };
        let mut base = base;
        if v != 0 {
            let at = self.at()?;
            if fits_i16(v) {
                let add = if self.target.xlen == Xlen::X64 {
                    "daddiu"
                } else {
                    "addiu"
                };
                self.op(add, vec![g(at), g(base), c(v)])?;
            } else {
                self.load_imm32(at, v, None)?;
                self.op(self.ptr_addu(), vec![g(at), g(at), g(base)])?;
            }
            base = at;
        }
        self.emit(word | (u32::from(base) << 21) | (u32::from(t) << 16), None)?;
        Ok(true)
    }

    fn mulo(&mut self, m: &str, d: u8, s: u8, t: u8) -> Result<(), AsmError> {
        let at = self.at()?;
        let dword = m.starts_with('d');
        let (mult, multu) = if dword {
            ("dmult", "dmultu")
        } else {
            ("mult", "multu")
        };
        // Skip over the `break`: one instruction, or two with a delay slot.
        let skip = match (self.opts.reorder, self.is_micro()) {
            (true, true) => 6,
            (true, false) => 8,
            (false, _) => 4,
        };
        let signed = m.ends_with("mulo");
        if signed && d == 0 {
            // LLVM compares the high word with the sign of `$zero`, which makes the overflow
            // trap fire on the wrong products; there is no second temporary to do better.
            return self.err("signed multiply with overflow check cannot write to $zero");
        }
        if signed {
            self.op(mult, vec![g(s), g(t)])?;
            self.op("mflo", vec![g(d)])?;
            if dword {
                self.op("dsra32", vec![g(d), g(d), c(31)])?;
            } else {
                self.op("sra", vec![g(d), g(d), c(31)])?;
            }
            self.op("mfhi", vec![g(at)])?;
            self.op("beq", vec![g(d), g(at), c(skip)])?;
        } else {
            self.op(multu, vec![g(s), g(t)])?;
            self.op("mfhi", vec![g(at)])?;
            self.op("mflo", vec![g(d)])?;
            self.op("beq", vec![g(at), g(0), c(skip)])?;
        }
        self.op("break", vec![c(6)])?;
        if signed {
            self.op("mflo", vec![g(d)])?;
        }
        Ok(())
    }

    fn divrem(&mut self, m: &str, d: u8, s: u8, rhs: &Operand) -> Result<(), AsmError> {
        let dword = m.starts_with("ddiv") || m.starts_with("drem");
        if dword {
            self.require_64()?;
        }
        let unsigned = m.ends_with('u');
        let is_rem = m.contains("rem");
        let hw = format!(
            "{}div{}",
            if dword { "d" } else { "" },
            if unsigned { "u" } else { "" }
        );
        let t = match rhs {
            Operand::Gpr(t) => *t,
            Operand::Expr(e) => {
                let raw = self.require_const(e, "divisor")?;
                if !is_rem && !dword && (1i128 << 31..1i128 << 33).contains(&raw) {
                    return self.err("expected a 32-bit signed divisor");
                }
                let v = if dword && matches!(m, "ddiv" | "ddivu") {
                    self.require_imm(e, "divisor")?
                } else if is_rem {
                    self.require_imm32(e, "divisor")?
                } else {
                    self.require_imm_strict(e, "divisor")?
                };
                match v {
                    0 => return self.op("break", vec![c(7)]),
                    1 if !is_rem => return self.op("or", vec![g(d), g(s), g(0)]),
                    1 => return self.op("or", vec![g(d), g(0), g(0)]),
                    -1 if !unsigned && is_rem => {
                        return self.op("or", vec![g(d), g(0), g(0)]);
                    }
                    -1 if !unsigned => {
                        let neg = if dword { "dsub" } else { "sub" };
                        return self.op(neg, vec![g(d), g(0), g(s)]);
                    }
                    _ => {}
                }
                let at = self.at()?;
                if matches!(m, "ddiv" | "ddivu") {
                    self.load_imm32(at, v, None)?;
                } else {
                    self.load_li32(at, v, None)?;
                }
                at
            }
            _ => return self.err("invalid operand for division"),
        };
        self.op(&hw, vec![g(0), g(s), g(t)])?;
        if matches!(rhs, Operand::Gpr(_)) {
            // Skip the delay-slot `nop` and the `break`.
            let skip = if self.is_micro() { 6 } else { 8 };
            self.op_raw("bne", vec![g(t), g(0), c(skip)])?;
            self.nop_after("bne")?;
            self.op("break", vec![c(7)])?;
        }
        self.op(if is_rem { "mfhi" } else { "mflo" }, vec![g(d)])
    }

    fn set_compare(&mut self, m: &str, d: u8, s: u8, rhs: &Operand) -> Result<(), AsmError> {
        let unsigned = m.ends_with('u');
        let slt = if unsigned { "sltu" } else { "slt" };
        let kind = m.trim_end_matches('u');
        let t = match rhs {
            Operand::Gpr(t) => Some(*t),
            _ => None,
        };
        let imm = match rhs {
            Operand::Expr(e) if matches!(kind, "seq" | "sne") => {
                Some(self.require_imm32(e, "immediate")?)
            }
            Operand::Expr(e) => Some(self.require_imm_strict(e, "immediate")?),
            _ => None,
        };
        match kind {
            "seq" | "sne" => {
                // Comparing with $zero needs no `xor`.
                let (t, imm, s) = match t {
                    Some(0) => (None, Some(0), s),
                    Some(t) if s == 0 => (None, Some(0), t),
                    _ => (t, imm, s),
                };
                if let (None, Some(v), 0) = (t, imm, s)
                    && v != 0
                {
                    // $zero compared with a non-zero constant is known.
                    return if kind == "seq" {
                        let add = self.ptr_addu();
                        self.op(add, vec![g(d), g(0), g(0)])
                    } else {
                        self.op("addiu", vec![g(d), g(0), c(1)])
                    };
                }
                match (t, imm) {
                    (Some(t), _) => self.op("xor", vec![g(d), g(s), g(t)])?,
                    (None, Some(0)) => {
                        return if kind == "seq" {
                            self.op("sltiu", vec![g(d), g(s), c(1)])
                        } else {
                            self.op("sltu", vec![g(d), g(0), g(s)])
                        };
                    }
                    (None, Some(v)) if fits_u16(v) => self.op("xori", vec![g(d), g(s), c(v)])?,
                    (None, Some(v)) if fits_i16(-v) => {
                        let add = if self.is_64bit_gpr() {
                            "daddiu"
                        } else {
                            "addiu"
                        };
                        self.op(add, vec![g(d), g(s), c(-v)])?
                    }
                    (None, Some(v)) => {
                        let at = self.at()?;
                        self.load_li32(at, v, None)?;
                        self.op("xor", vec![g(d), g(s), g(at)])?;
                    }
                    _ => return self.err("invalid operand"),
                }
                if kind == "seq" {
                    self.op("sltiu", vec![g(d), g(d), c(1)])
                } else {
                    self.op("sltu", vec![g(d), g(0), g(d)])
                }
            }
            "sge" | "sle" | "sgt" => {
                if let Operand::Expr(e) = rhs
                    && !unsigned
                    && !self.is_64bit_gpr()
                    && (1i128 << 31..1i128 << 32).contains(&self.require_const(e, "immediate")?)
                {
                    return self.err("expected a 32-bit signed immediate");
                }
                // sge: s >= t == !(s < t); sgt: s > t == t < s; sle: !(t < s).
                let swap = kind != "sge";
                match (t, imm) {
                    (Some(t), _) => {
                        if swap {
                            self.op(slt, vec![g(d), g(t), g(s)])?
                        } else {
                            self.op(slt, vec![g(d), g(s), g(t)])?
                        }
                    }
                    (None, Some(v)) if unsigned && v < 0 && !self.is_64bit_gpr() => {
                        return self.err("unsigned comparison with a negative immediate");
                    }
                    (None, Some(v)) if !swap && fits_i16(v) => self.op(
                        if unsigned { "sltiu" } else { "slti" },
                        vec![g(d), g(s), c(v)],
                    )?,
                    (None, Some(v)) => {
                        // LLVM materialises the constant in the destination
                        // when that does not clobber the source.
                        let tmp = if d != s { d } else { self.at()? };
                        self.load_imm32(tmp, v, None)?;
                        if swap {
                            self.op(slt, vec![g(d), g(tmp), g(s)])?
                        } else {
                            self.op(slt, vec![g(d), g(s), g(tmp)])?
                        }
                    }
                    _ => return self.err("invalid operand"),
                }
                if kind == "sgt" {
                    Ok(())
                } else {
                    self.op("xori", vec![g(d), g(d), c(1)])
                }
            }
            _ => self.err("invalid operand"),
        }
    }

    fn compare_branch(
        &mut self,
        m: &str,
        a: u8,
        rhs: &Operand,
        target: Operand,
    ) -> Result<(), AsmError> {
        let unsigned = m.contains('u');
        let slt = if unsigned { "sltu" } else { "slt" };
        let kind = m.trim_end_matches('l').replace('u', "");
        let likely = m.len() > 3 && m.ends_with('l') && !m.ends_with("ul") || m.ends_with("ul");
        if likely && (self.opts.arch.is_r6() || self.opts.arch == super::MipsArch::Mips1) {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        let at = self.at()?;
        let (b, is_imm) = match rhs {
            Operand::Gpr(b) => (*b, false),
            Operand::Expr(e) => {
                let v = self.require_imm_strict(e, "comparison value")?;
                self.load_imm32(at, v, None)?;
                (at, true)
            }
            _ => return self.err("invalid operand"),
        };
        let l = if likely { "l" } else { "" };
        // Comparisons against $zero need no `slt`.  LLVM's choices are kept
        // as they are, including that the "likely" forms use ordinary
        // branches here.
        if (!is_imm && (a == 0 || b == 0)) || (is_imm && a == 0) {
            #[derive(Clone, Copy)]
            enum Z {
                Nop,
                Always,
                Br(&'static str),
                NeZero,
                EqZero,
            }
            // 0: `reg OP $zero`, 1: `$zero OP reg`, 2: both are $zero.
            let case = if a == 0 && b == 0 {
                2
            } else if b == 0 {
                0
            } else {
                1
            };
            let reg = if b == 0 { a } else { b };
            use Z::*;
            let plain = if likely { 'l' } else { ' ' };
            let action = match (kind.as_str(), unsigned) {
                ("bgt", false) => [
                    Br("bgtz"),
                    Br("bltz"),
                    if likely { Nop } else { Br("bgtz") },
                ][case],
                ("bge", false) => [
                    Br("bgez"),
                    Br("blez"),
                    if likely { Always } else { Br("bgez") },
                ][case],
                ("blt", false) => [
                    Br("bltz"),
                    Br("bgtz"),
                    if likely { Nop } else { Br("bltz") },
                ][case],
                ("ble", false) => [
                    Br("blez"),
                    Br("bgez"),
                    if likely { Always } else { Br("blez") },
                ][case],
                ("bgt", true) if plain == ' ' => [NeZero, Nop, NeZero][case],
                ("bge", true) if plain == ' ' => [Always, EqZero, Always][case],
                ("blt", true) if plain == ' ' => [Nop, NeZero, Nop][case],
                ("ble", true) if plain == ' ' => [EqZero, Always, Always][case],
                ("bgt", true) => [NeZero, NeZero, Nop][case],
                ("bge", true) => [EqZero, EqZero, Always][case],
                ("blt", true) => [NeZero, NeZero, Nop][case],
                ("ble", true) => [EqZero, EqZero, Always][case],
                _ => return self.err("invalid operand"),
            };
            // With a constant the delay slot is left to the caller's constant
            // load, as in LLVM.
            let branch = |this: &mut Self, name: &str, ops: Vec<Operand>| {
                if is_imm {
                    this.op_raw(name, ops)
                } else {
                    this.long_delay_nop = true;
                    let result = this.op(name, ops);
                    this.long_delay_nop = false;
                    result
                }
            };
            return match action {
                Nop if is_imm => Ok(()),
                Nop => self.emit(0, None),
                Always => branch(self, "beq", vec![g(0), g(0), target]),
                NeZero => {
                    let r = if case == 2 { 0 } else { reg };
                    branch(self, "bne", vec![g(r), g(0), target])
                }
                EqZero => branch(self, "beq", vec![g(reg), g(0), target]),
                Br(name) => {
                    let r = if case == 2 { 0 } else { reg };
                    branch(self, name, vec![g(r), target])
                }
            };
        }
        // blt/bge compare a < b; bgt/ble compare b < a.
        if matches!(kind.as_str(), "blt" | "bge") {
            self.op(slt, vec![g(at), g(a), g(b)])?;
        } else {
            self.op(slt, vec![g(at), g(b), g(a)])?;
        }
        let branch = format!(
            "{}{l}",
            if matches!(kind.as_str(), "blt" | "bgt") {
                "bne"
            } else {
                "beq"
            }
        );
        if is_imm {
            self.op_raw(&branch, vec![g(at), g(0), target])
        } else {
            self.long_delay_nop = true;
            let result = self.op(&branch, vec![g(at), g(0), target]);
            self.long_delay_nop = false;
            result
        }
    }

    fn unaligned(&mut self, m: &str, rt: u8, offset: &Expr, base: u8) -> Result<(), AsmError> {
        let Some(off) = self.const_value(offset)? else {
            return self.err("unaligned access macros need a constant offset");
        };
        let big = self.target.endian == crate::target::Endian::Big;
        let wide = matches!(m, "ulw" | "usw");
        let span = if wide { 3 } else { 1 };
        let at_reg = self.opts.at;
        let (base, off, rebased) = if fits_i16(off) && fits_i16(off + span) {
            (base, off, false)
        } else {
            let at = self.at()?;
            // LLVM adds the base even when it is `$zero` (or missing).
            let src = Some(base);
            if self.is_64bit_gpr() {
                self.load_imm(at, off as i64, false, true, src)?;
            } else {
                self.load_imm32(at, off, src)?;
            }
            (at, 0, true)
        };
        let mem = |o: i128, b: u8| Operand::Mem {
            offset: Expr::Const(o),
            base: b,
        };
        match m {
            "ulw" | "usw" => {
                let (first, second) = if m == "ulw" {
                    ("lwl", "lwr")
                } else {
                    ("swl", "swr")
                };
                let (o1, o2) = if big { (off, off + 3) } else { (off + 3, off) };
                let swap = m == "ulw" && !rebased && base == rt && !self.is_64bit_gpr();
                let dest = if swap { self.at()? } else { rt };
                self.op(first, vec![g(dest), mem(o1, base)])?;
                self.op(second, vec![g(dest), mem(o2, base)])?;
                if swap {
                    self.op("or", vec![g(rt), g(dest), g(0)])?;
                }
                Ok(())
            }
            "ulh" | "ulhu" => {
                let at = self.at()?;
                let (hi, lo) = if big { (off, off + 1) } else { (off + 1, off) };
                let (first, second) = if rebased && Some(base) == at_reg {
                    (rt, at)
                } else {
                    (at, rt)
                };
                self.op(
                    if m == "ulh" { "lb" } else { "lbu" },
                    vec![g(first), mem(hi, base)],
                )?;
                self.op("lbu", vec![g(second), mem(lo, base)])?;
                self.op("sll", vec![g(first), g(first), c(8)])?;
                self.op("or", vec![g(rt), g(rt), g(at)])
            }
            _ => {
                let at = self.at()?;
                let (hi, lo) = if big { (off, off + 1) } else { (off + 1, off) };
                if rebased {
                    self.op("sb", vec![g(rt), mem(lo, base)])?;
                    self.op("srl", vec![g(rt), g(rt), c(8)])?;
                    self.op("sb", vec![g(rt), mem(hi, base)])?;
                    self.op("lbu", vec![g(at), mem(0, base)])?;
                    self.op("sll", vec![g(rt), g(rt), c(8)])?;
                    self.op("or", vec![g(rt), g(rt), g(at)])
                } else {
                    self.op("sb", vec![g(rt), mem(lo, base)])?;
                    self.op("srl", vec![g(at), g(rt), c(8)])?;
                    self.op("sb", vec![g(at), mem(hi, base)])
                }
            }
        }
    }
}

impl Asm<'_> {
    /// `ld`/`sd` on a 32-bit register file: two word accesses.
    fn pair_access(&mut self, m: &str, ops: &[Operand]) -> Result<bool, AsmError> {
        let [Operand::Gpr(rt), mem] = ops else {
            return Ok(false);
        };
        let (offset, base) = match mem {
            Operand::Mem { offset, base } => (offset.clone(), *base),
            Operand::Expr(e) => (e.clone(), 0),
            _ => return Ok(false),
        };
        let Some(off) = self.const_value(&offset)? else {
            return self.err("instruction requires a CPU feature not currently enabled");
        };
        if !(fits_i16(off) && fits_i16(off + 4)) {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        let (name, second) = if m == "ld" {
            ("lw", (*rt + 1) % 32)
        } else {
            ("sw", (*rt + 1) % 32)
        };
        let mem = |o: i128| Operand::Mem {
            offset: Expr::Const(o),
            base,
        };
        if m == "ld" && base == *rt {
            self.op(name, vec![g(second), mem(off + 4)])?;
            self.op(name, vec![g(*rt), mem(off)])?;
        } else {
            self.op(name, vec![g(*rt), mem(off)])?;
            self.op(name, vec![g(second), mem(off + 4)])?;
        }
        Ok(true)
    }
}

impl Asm<'_> {
    /// `rol`/`ror` on MIPS32 release 1, built from shifts.
    /// A constant rotate amount.  LLVM masks it to the register width but only
    /// takes 16-bit values (and, for the 64-bit forms, no negative ones).
    fn rotate_amount(&self, e: &Expr, dword: bool) -> Result<i128, AsmError> {
        let v = self.require_const(e, "rotate amount")?;
        // LLVM crashes on negative doubleword amounts unless they mask to zero (or to 32
        // with a native rotate).
        let ok = if dword {
            (0..=32767).contains(&v)
                || ((-32768..0).contains(&v)
                    && (v & 63 == 0 || (v & 63 == 32 && self.opts.arch.has_r2())))
        } else {
            (-32768..=32767).contains(&v)
        };
        if !ok {
            return self.err("rotate amount out of range");
        }
        Ok(v & if dword { 63 } else { 31 })
    }

    fn rotate_without_rotr(
        &mut self,
        m: &str,
        d: u8,
        s: u8,
        rhs: &Operand,
    ) -> Result<(), AsmError> {
        let dword = m.starts_with('d');
        // LLVM silently drops the instruction before MIPS32 (and the 64-bit
        // forms before MIPS64); refuse instead.
        let min = if dword {
            super::MipsArch::Mips64
        } else {
            super::MipsArch::Mips32
        };
        if self.opts.arch < min {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        let at = self.at()?;
        let left = m.ends_with("ol");
        match rhs {
            Operand::Expr(e) => {
                let v = self.rotate_amount(e, dword)?;
                // LLVM only short-cuts a literal zero for the 32-bit forms.
                let raw_zero = self.require_const(e, "rotate amount")? == 0;
                if !dword {
                    if raw_zero {
                        return self.op("srl", vec![g(d), g(s), c(0)]);
                    }
                    let (first, second) = if left { ("sll", "srl") } else { ("srl", "sll") };
                    self.op(first, vec![g(at), g(s), c(v)])?;
                    self.op(second, vec![g(d), g(s), c((32 - v) % 32)])?;
                } else {
                    if v == 0 {
                        return self.op("dsrl", vec![g(d), g(s), c(0)]);
                    }
                    // Shifts of 32 or more use the `32` encodings.
                    let shift = |this: &mut Self, name: &str, to: u8, amount: i128| {
                        if amount >= 32 {
                            this.op(&format!("{name}32"), vec![g(to), g(s), c(amount - 32)])
                        } else {
                            this.op(name, vec![g(to), g(s), c(amount)])
                        }
                    };
                    let (first, second) = if left {
                        ("dsll", "dsrl")
                    } else {
                        ("dsrl", "dsll")
                    };
                    shift(self, first, at, v)?;
                    shift(self, second, d, 64 - v)?;
                }
            }
            Operand::Gpr(t) => {
                let (first, second) = match (dword, left) {
                    (false, true) => ("srlv", "sllv"),
                    (false, false) => ("sllv", "srlv"),
                    (true, true) => ("dsrlv", "dsllv"),
                    (true, false) => ("dsllv", "dsrlv"),
                };
                let neg = if dword { "dsubu" } else { "subu" };
                self.op(neg, vec![g(at), g(0), g(*t)])?;
                self.op(first, vec![g(at), g(s), g(at)])?;
                self.op(second, vec![g(d), g(s), g(*t)])?;
            }
            _ => return self.err("invalid operand for rotate"),
        }
        self.op("or", vec![g(d), g(d), g(at)])
    }
}

impl Asm<'_> {
    /// `li.s`/`li.d` for values LLVM builds without a constant pool.
    fn li_fp(&mut self, m: &str, dst: &Operand, e: &Expr) -> Result<(), AsmError> {
        let pool = "this floating-point constant needs a literal pool, which is not supported";
        let (fd, to_gpr) = match dst {
            Operand::Fpr(r) => (*r, false),
            Operand::Gpr(r) => (*r, true),
            _ => return self.err("invalid operand"),
        };
        let value = match self.float_value(e)? {
            Some(v) => v,
            // LLVM converts a non-negative integer to the float; negative ones
            // (and symbols) go through a literal pool.
            None => match self.const_value(e)? {
                // LLVM misreads integers from 2^52 up as raw bits.
                Some(v) if (0..1 << 52).contains(&v) => v as f64,
                // 2^63 (read as -2^63 by the parser) is the one large integer LLVM converts to a float instead of reading
                // it as raw bits.
                Some(v) if v == -(1 << 63) => 2f64.powi(63),
                // For a general register LLVM reinterprets the 64 bits of a negative integer
                // as a double and narrows that to a float.
                Some(v) if m == "li.s" && to_gpr && (-(1 << 62)..0).contains(&v) => {
                    let double = f64::from_bits(v as i64 as u64);
                    let bits = if double.is_nan() {
                        let mantissa = (v as u64 & ((1 << 52) - 1)) >> 29;
                        0xffc0_0000 | mantissa as u32
                    } else {
                        (double as f32).to_bits()
                    };
                    return self.load_li32(fd, i128::from(bits), None);
                }
                _ => return self.err(pool),
            },
        };
        let fpr = |r: u8| Operand::Fpr(r);
        if m == "li.s" {
            let single = value as f32;
            if (to_gpr && single.is_infinite() && value < 0.0)
                || (!to_gpr && f64::from(single) != value && !value.is_nan())
            {
                return self.err(pool);
            }
            let bits = single.to_bits();
            if to_gpr {
                return self.load_li32(fd, i128::from(bits), None);
            }
            if bits == 0 {
                return self.op("mtc1", vec![g(0), fpr(fd)]);
            }
            if bits >> 16 == 0 {
                return self.err(pool);
            }
            let at = self.at()?;
            self.op("lui", vec![g(at), c((bits >> 16) as i128)])?;
            if bits & 0xffff != 0 {
                self.op("ori", vec![g(at), g(at), c((bits & 0xffff) as i128)])?;
            }
            return self.op("mtc1", vec![g(at), fpr(fd)]);
        }
        let bits = value.to_bits();
        if to_gpr {
            // LLVM loads a double into a register pair from the literal pool
            // unless the low word is zero.
            if bits & 0xffff_ffff != 0 {
                return self.err(pool);
            }
            if self.is_64bit_gpr() {
                return self.load_imm(fd, bits as i64, false, false, None);
            }
            if fd >= 31 {
                return self.err("invalid register pair for a double");
            }
            let (hi, lo) = (i128::from(bits >> 32), i128::from(bits & 0xffff_ffff));
            self.load_li32(fd, hi, None)?;
            return self.load_li32(fd + 1, lo, None);
        }
        if self.opts.fp == FpMode::Fp64 && self.is_64bit_gpr() {
            if bits == 0 {
                return self.op("dmtc1", vec![g(0), fpr(fd)]);
            }
            let (lz, tz) = (bits.leading_zeros(), bits.trailing_zeros());
            if 64 - lz - tz > 16 {
                return self.err(pool);
            }
            let at = self.at()?;
            self.load_imm(at, bits as i64, false, false, None)?;
            return self.op("dmtc1", vec![g(at), fpr(fd)]);
        }
        if bits & 0xffff_ffff != 0 || (bits >> 32) & 0xffff != 0 {
            return self.err(pool);
        }
        let fd = if self.opts.fp == FpMode::Fp64 {
            fd
        } else {
            fd & !1
        };
        let hi_reg = (bits >> 48) as i128;
        if self.opts.arch.has_r2() {
            if bits == 0 {
                self.op("mtc1", vec![g(0), fpr(fd)])?;
                return self.op("mthc1", vec![g(0), fpr(fd)]);
            }
            let at = self.at()?;
            self.op("lui", vec![g(at), c(hi_reg)])?;
            self.op("mtc1", vec![g(0), fpr(fd)])?;
            self.op("mthc1", vec![g(at), fpr(fd)])
        } else {
            // No `mthc1`: the pair is written as two single registers.
            if bits == 0 {
                self.op("mtc1", vec![g(0), fpr(fd + 1)])?;
                return self.op("mtc1", vec![g(0), fpr(fd)]);
            }
            let at = self.at()?;
            self.op("lui", vec![g(at), c(hi_reg)])?;
            self.op("mtc1", vec![g(at), fpr(fd + 1)])?;
            self.op("mtc1", vec![g(0), fpr(fd)])
        }
    }
}

impl Asm<'_> {
    /// The value of a floating-point literal or constant expression.
    pub fn float_value(&self, e: &Expr) -> Result<Option<f64>, AsmError> {
        Ok(match self.subst(e) {
            Expr::Float(bits) => Some(f64::from_bits(bits)),
            Expr::Unary { op, value }
                if matches!(op, super::ast::UnaryOp::Neg | super::ast::UnaryOp::Plus) =>
            {
                self.float_value(&value)?.map(|v| {
                    if op == super::ast::UnaryOp::Neg {
                        -v
                    } else {
                        v
                    }
                })
            }
            _ => None,
        })
    }
}

impl Asm<'_> {
    /// `ext`/`ins` and the 64-bit `dext*`/`dins*` family; the plain `dext` and
    /// `dins` pick the `m`/`u` variant from the operands, like LLVM.
    fn bitfield(&mut self, m: &str, t: u8, s: u8, pos: i128, size: i128) -> Result<(), AsmError> {
        // LLVM enables the release 2 instructions in microMIPS even for `mips32`.
        let micro32 = self.is_micro() && self.opts.arch == super::MipsArch::Mips32;
        if !self.opts.arch.has_r2() && !micro32 {
            return self.err("instruction requires a CPU feature not currently enabled");
        }
        let double = m.starts_with('d');
        if double {
            self.require_64()?;
        }
        let limit: i128 = if double { 64 } else { 32 };
        if !(0..limit).contains(&pos) {
            return self.err(format!("expected a position in 0..{}", limit - 1));
        }
        if size < 1 || size > limit || pos + size > limit {
            return self.err(format!(
                "expected a size in 1..{} that fits the position",
                limit
            ));
        }
        let extract = m.contains("ext");
        if self.is_micro() {
            // microMIPS: `ext` and `ins` have their own funct codes in the 0x00 major opcode.
            let (funct, msb) = if extract {
                (0x2c, size - 1)
            } else {
                (0x0c, pos + size - 1)
            };
            let word = (u32::from(t) << 21)
                | (u32::from(s) << 16)
                | ((msb as u32) << 11)
                | ((pos as u32) << 6)
                | funct;
            return self.emit(word, None);
        }
        // (opcode funct, msb/size field, lsb field)
        let (funct, msb, lsb) = if !double {
            (
                if extract { 0x00 } else { 0x04 },
                if extract { size - 1 } else { pos + size - 1 },
                pos,
            )
        } else if extract {
            let kind = match m {
                "dextm" => 1,
                "dextu" => 2,
                "dext" if pos < 32 && size <= 32 => 0,
                "dext" if pos < 32 => 1,
                "dext" => 2,
                _ => 0,
            };
            match kind {
                0 if pos < 32 && size <= 32 && m != "dextm" && m != "dextu" => {
                    (0x03, size - 1, pos)
                }
                1 if pos < 32 && size > 32 => (0x01, size - 33, pos),
                2 if pos >= 32 && size <= 32 => (0x02, size - 1, pos - 32),
                _ => return self.err("operands out of range for this instruction"),
            }
        } else {
            let end = pos + size - 1;
            let kind = match m {
                "dinsm" => 1,
                "dinsu" => 2,
                "dins" if pos < 32 && end < 32 => 0,
                "dins" if pos < 32 => 1,
                "dins" => 2,
                _ => 0,
            };
            match kind {
                0 if end < 32 && m == "dins" => (0x07, end, pos),
                1 if pos < 32 && end >= 32 => (0x05, end - 32, pos),
                2 if pos >= 32 => (0x06, end - 32, pos - 32),
                _ => return self.err("operands out of range for this instruction"),
            }
        };
        let word = 0x7c00_0000
            | (u32::from(s) << 21)
            | (u32::from(t) << 16)
            | ((msb as u32) << 11)
            | ((lsb as u32) << 6)
            | funct;
        self.emit(word, None)
    }
}

/// Conditional compact branches (Release 6): the next instruction must not
/// be a control transfer.
fn has_forbidden_slot(m: &str) -> bool {
    matches!(
        m,
        "beqzc"
            | "bnezc"
            | "blezalc"
            | "bgezalc"
            | "bgtzalc"
            | "bltzalc"
            | "blezc"
            | "bgezc"
            | "bgtzc"
            | "bltzc"
            | "beqzalc"
            | "bnezalc"
            | "bgec"
            | "bltc"
            | "bgeuc"
            | "bltuc"
            | "beqc"
            | "bnec"
            | "bovc"
            | "bnvc"
    )
}

/// Instructions that LLVM keeps out of a compact branch's forbidden slot.
fn ends_basic_block(m: &str) -> bool {
    (m.starts_with('b') && !matches!(m, "bitswap"))
        || m.starts_with('j')
        || matches!(m, "teq" | "tne" | "tge" | "tgeu" | "tlt" | "tltu")
        || matches!(
            m,
            "eret" | "eretnc" | "deret" | "syscall" | "sdbbp" | "nal" | "wait"
        )
}

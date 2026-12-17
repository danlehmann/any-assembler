//! Matching of parsed operands against the instruction table.

use crate::AsmError;

use super::asm::{Asm, Fix, FixKind};
use super::ast::{Expr, Lane, Operand, RelocKind};
use super::insn::{self, Insn};

/// An immediate operand: a constant or a value patched in the second pass.
#[derive(Debug, Clone)]
pub enum Imm {
    Const(i128),
    Fix(FixKind, Expr),
}

pub enum Mismatch {
    /// The operands have the wrong shape for this table entry.
    Shape,
    /// The shape fits but a value is out of range (an error if nothing else matches).
    Range(String),
}

fn fix_kind(kind: RelocKind) -> FixKind {
    match kind {
        RelocKind::Hi => FixKind::Hi16,
        RelocKind::Lo => FixKind::Lo16,
        RelocKind::Higher => FixKind::Higher16,
        RelocKind::Highest => FixKind::Highest16,
    }
}

impl Asm<'_> {
    /// Classify an immediate expression: a constant (including a `%hi`/`%lo`
    /// of a constant) or a relocation operator applied to a symbolic value.
    pub fn imm_of(&self, expr: &Expr) -> Result<Imm, String> {
        let expr = self.subst(expr);
        // A relocation operator stays a fixup even when its operand is a
        // constant: the result is a 16-bit pattern that suits both signed and
        // unsigned immediate fields.
        if let Expr::Reloc { kind, value } = expr {
            if super::asm::contains_reloc(&value) {
                return Err("nested relocation operators are not supported".to_string());
            }
            return Ok(Imm::Fix(fix_kind(kind), *value));
        }
        let constant = self.const_value(&expr).map_err(|e| e.message)?;
        if let Some(value) = constant {
            return Ok(Imm::Const(value));
        }
        Err("unsupported relocation type".to_string())
    }

    /// A relocation-free expression for PC-relative/absolute fixups.
    pub fn target_of(&self, expr: &Expr) -> Expr {
        self.subst(expr)
    }

    /// Whether `ops` can be encoded by the table and, if so, emit it.
    /// `Ok(false)` means no entry matched the operand shapes.
    pub fn emit_table(&mut self, name: &str, ops: &[Operand]) -> Result<bool, AsmError> {
        let Some(entries) = insn::table_for(self.is_micro()).get(name) else {
            return Ok(false);
        };
        let mut range_error: Option<String> = None;
        let mut unavailable = false;
        for entry in entries {
            if !insn::allowed(self.opts.arch, self.opts.fp, self.opts.ext, entry.caps) {
                unavailable = true;
                continue;
            }
            match self.try_entry(entry, name, ops) {
                Ok((word, fix)) => {
                    self.emit_sized(word, entry.size, fix)?;
                    if has_delay_slot(name)
                        && !(self.is_micro()
                            && (is_compact_micro(name, self.opts.arch.is_r6())
                                || (entry.size == 2
                                    && matches!(name, "jalr" | "b")
                                    && self.opts.arch.is_r6())))
                    {
                        self.delay_nop(name)?;
                    }
                    return Ok(true);
                }
                Err(Mismatch::Shape) => {}
                Err(Mismatch::Range(message)) => {
                    range_error.get_or_insert(message);
                }
            }
        }
        if let Some(message) = range_error {
            return self.err(message);
        }
        if unavailable {
            let shape_ok = entries.iter().any(|e| self.shape_matches(e, ops));
            if shape_ok
                || entries
                    .iter()
                    .all(|e| !insn::allowed(self.opts.arch, self.opts.fp, self.opts.ext, e.caps))
            {
                return self.err("instruction requires a CPU feature not currently enabled");
            }
        }
        Ok(false)
    }

    fn shape_matches(&self, entry: &Insn, ops: &[Operand]) -> bool {
        let wanted = if entry.fmt.is_empty() {
            0
        } else {
            entry.fmt.split(',').count()
        };
        wanted == ops.len()
    }

    fn try_entry(
        &self,
        entry: &Insn,
        name: &str,
        ops: &[Operand],
    ) -> Result<(u32, Option<Fix>), Mismatch> {
        let letters: Vec<&str> = if entry.fmt.is_empty() {
            Vec::new()
        } else {
            entry.fmt.split(',').collect()
        };
        if letters.len() != ops.len() {
            return Err(Mismatch::Shape);
        }
        let mut word = entry.word;
        let mut fix = None;
        for (idx, (letter, op)) in letters.iter().zip(ops).enumerate() {
            let numeric = idx >= 32 || self.numeric >> idx & 1 == 1;
            if let Some(spec) = letter.strip_prefix('@') {
                self.place_field(spec, op, numeric, name, &mut word, &mut fix)?;
            } else {
                self.place(letter.as_bytes()[0], op, numeric, name, &mut word, &mut fix)?;
            }
        }
        Ok((word, fix))
    }

    /// Place an operand described by a generic field token (`@G11`, `@U6:5`, ...).
    /// `G`/`F`/`W`/`A`: a GPR, FPR, MSA register or DSP accumulator at a bit position;
    /// `U`/`S`: an unsigned or signed immediate of a given width at a position (`@U6:5`);
    /// `M`: `offset(base)` as `@M<base shift>/<offset shift>:<width>:<scale>`;
    /// `X`: `index(base)` as `@X<index shift>/<base shift>`.
    fn place_field(
        &self,
        spec: &str,
        op: &Operand,
        numeric: bool,
        name: &str,
        word: &mut u32,
        fix: &mut Option<Fix>,
    ) -> Result<(), Mismatch> {
        let kind = spec.as_bytes()[0];
        if matches!(kind, b'O' | b'Z' | b'm') {
            return self.place_mapped(spec, op, word);
        }
        // A trailing letter (`@F11:D`) names the base-table operand class of an FPR.
        let class = spec
            .as_bytes()
            .last()
            .copied()
            .filter(u8::is_ascii_alphabetic);
        let nums: Vec<u32> = spec[1..]
            .split(['/', ':'])
            .filter(|n| !n.is_empty() && n.as_bytes()[0].is_ascii_digit())
            .map(|n| n.parse().expect("bad field token in the MIPS table"))
            .collect();
        let range = |message: String| Mismatch::Range(message);
        match kind {
            b'G' | b'C' | b'F' | b'W' | b'A' | b'K' => {
                let value = match (kind, op) {
                    (b'G', Operand::Gpr(r)) => *r,
                    (b'C', Operand::Gpr(r)) if numeric => *r,
                    (b'F', Operand::Fpr(r)) => *r,
                    (b'F', Operand::Gpr(r)) if numeric => *r,
                    (b'W', Operand::Wreg(r)) => *r,
                    (b'W', Operand::Gpr(r)) if numeric => *r,
                    (b'K', Operand::Msac(r)) => *r,
                    (b'K', Operand::Gpr(r)) if numeric => *r,
                    (b'A', Operand::Acc(r)) => *r,
                    _ => return Err(Mismatch::Shape),
                };
                if kind == b'K' && value >= 8 {
                    return Err(range("invalid MSA control register".into()));
                }
                if let (b'F', Some(class)) = (kind, class)
                    && self.opts.fp != super::FpMode::Fp64
                    && fpr_is_pair(name, class)
                    && value & 1 != 0
                {
                    return Err(range(
                        "odd-numbered FP register used for a double with 32-bit FPRs".into(),
                    ));
                }
                if let (b'F', Some(class)) = (kind, class)
                    && self.odd_single_rejected(name, class, value)
                {
                    return Err(range("odd-numbered FP register with `nooddspreg`".into()));
                }
                *word |= u32::from(value) << nums[0];
            }
            b'U' | b'S' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let (shift, width) = (nums[0], nums[1]);
                let scale = nums.get(2).copied().unwrap_or(0);
                let v = match self.imm_of(expr) {
                    Ok(Imm::Const(v)) => v,
                    Ok(Imm::Fix(..)) => {
                        return Err(range(format!("expected {width}-bit immediate")));
                    }
                    Err(message) => return Err(Mismatch::Range(message)),
                };
                if v & ((1i128 << scale) - 1) != 0 {
                    return Err(range(format!("expected a multiple of {}", 1u32 << scale)));
                }
                let v = v >> scale;
                let ok = if kind == b'U' {
                    (0..1i128 << width).contains(&v)
                } else {
                    (-(1i128 << (width - 1))..1i128 << (width - 1)).contains(&v)
                };
                if !ok {
                    return Err(range(format!(
                        "expected {width}-bit {} immediate",
                        if kind == b'U' { "unsigned" } else { "signed" }
                    )));
                }
                *word |= ((v as u32) & ((1u32 << width) - 1)) << shift;
            }
            // `@x`: a general register that is accepted and not encoded.
            b'x' => match op {
                Operand::Gpr(_) => {}
                _ => return Err(Mismatch::Shape),
            },
            // `@u<shift>`: a constant 32..63, stored minus 32 (the Octeon `bbit0` and `bbit1`
            // choose their `32` opcodes by it).
            b'u' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                match self.imm_of(expr) {
                    Ok(Imm::Const(v)) if (32..64).contains(&v) => {
                        *word |= ((v - 32) as u32) << nums[0];
                    }
                    Ok(Imm::Const(_)) => {
                        return Err(range("expected 6-bit unsigned immediate".into()));
                    }
                    Ok(Imm::Fix(..)) => {
                        return Err(range("expected 6-bit unsigned immediate".into()));
                    }
                    Err(message) => return Err(Mismatch::Range(message)),
                }
            }
            b'M' => {
                let (offset, base) = match op {
                    Operand::Mem { offset, base } => (offset, *base),
                    Operand::Expr(offset) => (offset, 0),
                    _ => return Err(Mismatch::Shape),
                };
                let (base_shift, shift, width, scale) = (nums[0], nums[1], nums[2], nums[3]);
                match self.imm_of(offset) {
                    Ok(Imm::Const(v)) => {
                        let units = v >> scale;
                        let limit = 1i128 << (width - 1);
                        if v & ((1i128 << scale) - 1) != 0 || !(-limit..limit).contains(&units) {
                            return Err(range(format!(
                                "expected memory with {width}-bit signed offset"
                            )));
                        }
                        *word |= u32::from(base) << base_shift;
                        *word |= ((units as u32) & ((1u32 << width) - 1)) << shift;
                    }
                    Ok(Imm::Fix(..)) => {
                        return Err(range(format!(
                            "expected memory with {width}-bit signed offset"
                        )));
                    }
                    Err(message) => return Err(Mismatch::Range(message)),
                }
            }
            b'X' => match op {
                Operand::Index { index, base } => {
                    *word |= (u32::from(*index) << nums[0]) | (u32::from(*base) << nums[1]);
                }
                _ => return Err(Mismatch::Shape),
            },
            // A register list (`lwm32` & co): `@r<shift>:<mode>`.  Mode 0 is the 32-bit form:
            // `$16`..`$23`, then `$30`, then `$ra`, or `$ra` alone; the field is the register
            // count plus 16 for `$ra`.  Mode 1 is the 16-bit form: one to four registers from
            // `$16` and a mandatory `$ra`; the field is the count minus one.
            b'r' => {
                let Operand::RegList(regs) = op else {
                    return Err(Mismatch::Shape);
                };
                let bad = || range("invalid register list".into());
                let ra = regs.last() == Some(&31);
                let body = &regs[..regs.len() - usize::from(ra)];
                let fp = body.last() == Some(&30);
                let saved = &body[..body.len() - usize::from(fp)];
                let consecutive = saved
                    .iter()
                    .enumerate()
                    .all(|(i, r)| usize::from(*r) == 16 + i);
                let value = if nums[1] == 0 {
                    if regs.is_empty() || !consecutive || saved.len() > 8 {
                        return Err(bad());
                    }
                    (u32::from(ra) << 4) | (saved.len() + usize::from(fp)) as u32
                } else {
                    if !ra || fp || !consecutive || !(1..=4).contains(&saved.len()) {
                        return Err(bad());
                    }
                    saved.len() as u32 - 1
                };
                *word |= value << nums[0];
            }
            // `$w1[3]`: register at <reg shift>, unsigned lane index of <width> bits at <index shift>.
            b'L' => match op {
                Operand::Wlane {
                    reg,
                    lane: Lane::Imm(expr),
                } => {
                    let width = nums[2];
                    match self.imm_of(expr) {
                        Ok(Imm::Const(v)) if (0..1i128 << width).contains(&v) => {
                            *word |= (u32::from(*reg) << nums[0]) | ((v as u32) << nums[1]);
                        }
                        Ok(_) => {
                            return Err(range(format!("expected {width}-bit unsigned immediate")));
                        }
                        Err(message) => return Err(Mismatch::Range(message)),
                    }
                }
                _ => return Err(Mismatch::Shape),
            },
            // `$w1[$4]`: register at <reg shift>, general register index at <gpr shift>.
            b'R' => match op {
                Operand::Wlane {
                    reg,
                    lane: Lane::Reg(gpr),
                } => {
                    *word |= (u32::from(*reg) << nums[0]) | (u32::from(*gpr) << nums[1]);
                }
                _ => return Err(Mismatch::Shape),
            },
            // MSA branches: a constant target is a raw byte displacement that LLVM shifts
            // and truncates without any range or alignment check.
            b'J' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                match self.const_value(expr) {
                    Ok(Some(v)) => *word |= ((v >> 2) as u32) & 0xffff,
                    Ok(None) => {
                        *fix = Some(Fix {
                            kind: FixKind::Branch16,
                            expr: self.target_of(expr),
                        })
                    }
                    Err(e) => return Err(Mismatch::Range(e.message)),
                }
            }
            // `@e`: a constant that must be zero and is not encoded (the `rdhwr` selector).
            b'e' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                match self.imm_of(expr) {
                    Ok(Imm::Const(0)) => {}
                    Ok(_) => return Err(range("expected a zero selector".into())),
                    Err(message) => return Err(Mismatch::Range(message)),
                }
            }
            // A register that must equal the one already placed at this position.
            b'E' => match op {
                Operand::Gpr(r) if u32::from(*r) == (*word >> nums[0]) & 0x1f => {}
                Operand::Gpr(_) => return Err(range("source and destination must match".into())),
                _ => return Err(Mismatch::Shape),
            },
            // microMIPS field tokens.
            b'N' => match op {
                Operand::Gpr(0) => {
                    return Err(range("invalid operand ($zero) for instruction".into()));
                }
                Operand::Gpr(r) => *word |= u32::from(*r) << nums[0],
                _ => return Err(Mismatch::Shape),
            },
            b'V' | b'H' => match op {
                Operand::Gpr(0) if kind == b'H' => {
                    return Err(range("invalid operand ($zero) for instruction".into()));
                }
                Operand::Gpr(r) => {
                    *word |= (u32::from(*r) << nums[0]) | (u32::from(*r) << nums[1]);
                }
                _ => return Err(Mismatch::Shape),
            },
            b'z' => match op {
                Operand::Gpr(0) => {}
                Operand::Gpr(_) if numeric => {
                    return Err(range("invalid operand for instruction".into()));
                }
                _ => return Err(Mismatch::Shape),
            },
            b'D' => match op {
                Operand::Fcc(n) => *word |= u32::from(*n) << nums[0],
                // LLVM also takes a number below 8 written as a general register.
                Operand::Gpr(n) if *n < 8 => *word |= u32::from(*n) << nums[0],
                _ => return Err(Mismatch::Shape),
            },
            // 16-bit immediates at bit 0: like the base letters `i`, `j` and `u`.
            b'I' => return self.place(b'i', op, numeric, name, word, fix),
            b'P' => return self.place(b'j', op, numeric, name, word, fix),
            b'Y' => return self.place(b'u', op, numeric, name, word, fix),
            b'Q' => {
                let (offset, base) = match op {
                    Operand::Mem { offset, base } => (offset, *base),
                    Operand::Expr(offset) => (offset, 0),
                    _ => return Err(Mismatch::Shape),
                };
                *word |= u32::from(base) << nums[0];
                // `@Q16/0:12`: LLVM keeps only the low 12 bits of any constant (`lwl` & co).
                if let Some(&width) = nums.get(2) {
                    return match self.imm_of(offset) {
                        // A fourth number asks for a signed range check: that many bits, or
                        // 16 for `1`.
                        Ok(Imm::Const(v))
                            if nums.get(3).is_some_and(|&bits| {
                                let bits = if bits == 1 { 16 } else { bits };
                                !(-(1i128 << (bits - 1))..1i128 << (bits - 1)).contains(&v)
                            }) =>
                        {
                            let bits = nums.get(3).map_or(16, |&b| if b == 1 { 16 } else { b });
                            Err(range(format!(
                                "expected memory with {bits}-bit signed offset"
                            )))
                        }
                        Ok(Imm::Const(v)) => {
                            *word |= (v as u32) & ((1 << width) - 1);
                            Ok(())
                        }
                        Ok(Imm::Fix(..)) => Err(range("unsupported relocation type".into())),
                        Err(message) => Err(Mismatch::Range(message)),
                    };
                }
                match self.imm_of(offset) {
                    Ok(Imm::Const(v)) if (-32768..=32767).contains(&v) => {
                        *word |= (v as u32) & 0xffff;
                    }
                    Ok(Imm::Const(_)) => {
                        return Err(range("expected memory with 16-bit signed offset".into()));
                    }
                    Ok(Imm::Fix(kind, inner)) => *fix = Some(Fix { kind, expr: inner }),
                    Err(message) => return Err(Mismatch::Range(message)),
                }
            }
            // A PC-relative branch: `@B<shift>:<width>:<unit>[:<adjust>[:<mode>]]`.  Constants
            // are byte displacements.  Mode 0 checks alignment and range; modes 3, 4 and 5 (R6
            // compact branches, where LLVM rounds a misaligned label offset down) check it
            // for constants only, resp. not at all; mode 1 (`b16`)
            // keeps the low `width` bits of any constant; mode 2 (the `b` alias of `b16`)
            // accepts only constants, as mode 1 but with a range check.
            b'B' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let (shift, width, unit) = (nums[0], nums[1], nums[2]);
                let adjust = nums.get(3).copied().unwrap_or(4);
                let mode = nums.get(4).copied().unwrap_or(0);
                match self.const_value(expr) {
                    Ok(Some(v)) if mode == 5 => {
                        // `beqzc`/`bnezc`: the offset counts halfwords, as the architecture
                        // says (LLVM counts constants in words, which lands on another target).
                        if v & 1 != 0 {
                            return Err(range("branch offset is not aligned".into()));
                        }
                        let limit = 1i128 << (width - 1);
                        if !(-limit..limit).contains(&(v >> 1)) {
                            return Err(range("branch offset is out of range".into()));
                        }
                        *word |= (((v >> 1) as u32) & ((1u32 << width) - 1)) << shift;
                    }
                    Ok(Some(v)) => {
                        let units = v >> unit;
                        let limit = 1i128 << (width - 1);
                        if mode != 1 && !(-limit..limit).contains(&units) {
                            return Err(range("branch offset is out of range".into()));
                        }
                        if matches!(mode, 0 | 3 | 6) && v & ((1 << unit) - 1) != 0 {
                            return Err(range("branch offset is not aligned".into()));
                        }
                        *word |= ((units as u32) & ((1u32 << width) - 1)) << shift;
                    }
                    Ok(None) if mode == 2 => return Err(Mismatch::Shape),
                    Ok(None) => {
                        *fix = Some(Fix {
                            kind: FixKind::Micro {
                                shift: shift as u8,
                                width: width as u8,
                                unit: unit as u8,
                                adj: adjust as u8,
                                floor: mode >= 3,
                            },
                            expr: self.target_of(expr),
                        })
                    }
                    Err(e) => return Err(Mismatch::Range(e.message)),
                }
            }
            // `@n<shift>:<width>`: any constant, truncated to `width` bits (LLVM's release 6
            // microMIPS `sll16`/`srl16` do not check the shift amount).
            b'n' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                match self.const_value(expr) {
                    // An optional third number limits the accepted range to that many bits.
                    Ok(Some(v)) if nums.get(2).is_some_and(|b| !(0..1i128 << b).contains(&v)) => {
                        return Err(range("expected an unsigned immediate in range".into()));
                    }
                    Ok(Some(v)) => *word |= ((v as u32) & ((1 << nums[1]) - 1)) << nums[0],
                    Ok(None) => return Err(Mismatch::Range("expected a constant".into())),
                    Err(e) => return Err(Mismatch::Range(e.message)),
                }
            }
            // A microMIPS jump target (`@T<unit>`): constants are not checked.
            b'T' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                match self.const_value(expr) {
                    Ok(Some(v)) => *word |= ((v >> nums[0]) as u32) & 0x03ff_ffff,
                    Ok(None) => {
                        *fix = Some(Fix {
                            kind: FixKind::MicroJump,
                            expr: self.target_of(expr),
                        })
                    }
                    Err(e) => return Err(Mismatch::Range(e.message)),
                }
            }
            other => panic!("bad field token `{}` in the MIPS table", other as char),
        }
        Ok(())
    }

    /// Tokens with value lists (`@O`, `@Z`, `@m`): the 16-bit microMIPS operands whose
    /// encodings are table lookups.  `@O<shift>:r0.r1...` a register by code,
    /// `@Z<shift>:<width>:v0.v1...` a constant by code, and
    /// `@m<base shift>:<regs>/<offset shift>:<width>:<scale | s<scale> | z<values>>` a memory
    /// operand (a one-element register list is a fixed base without a field).
    fn place_mapped(&self, spec: &str, op: &Operand, word: &mut u32) -> Result<(), Mismatch> {
        let bad = || Mismatch::Range("invalid operand for instruction".to_string());
        let number = |t: &str| t.parse::<u32>().expect("bad field token in the MIPS table");
        let list = |t: &str| -> Vec<i128> {
            t.split('.')
                .map(|n| n.parse().expect("bad field token in the MIPS table"))
                .collect()
        };
        let kind = spec.as_bytes()[0];
        let body = &spec[1..];
        // A register by code.
        let reg = |op: &Operand, regs: &[i128]| -> Result<usize, Mismatch> {
            match op {
                Operand::Gpr(r) => regs
                    .iter()
                    .position(|x| *x == i128::from(*r))
                    .ok_or_else(bad),
                _ => Err(Mismatch::Shape),
            }
        };
        // A constant by code.
        let constant = |expr: &Expr, values: &[i128]| -> Result<usize, Mismatch> {
            match self.imm_of(expr) {
                Ok(Imm::Const(v)) => values.iter().position(|x| *x == v).ok_or_else(bad),
                Ok(Imm::Fix(..)) => Err(bad()),
                Err(message) => Err(Mismatch::Range(message)),
            }
        };
        match kind {
            b'O' => {
                let (shift, regs) = body.split_once(':').expect("bad field token");
                let code = reg(op, &list(regs))?;
                *word |= (code as u32) << number(shift);
            }
            b'Z' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let mut parts = body.splitn(3, ':');
                let (shift, _width, values) = (
                    number(parts.next().expect("bad field token")),
                    parts.next(),
                    parts.next().expect("bad field token"),
                );
                let code = constant(expr, &list(values))?;
                *word |= (code as u32) << shift;
            }
            _ => {
                let (offset, base) = match op {
                    Operand::Mem { offset, base } => (offset, *base),
                    Operand::Expr(offset) => (offset, 0),
                    _ => return Err(Mismatch::Shape),
                };
                let (base_spec, off_spec) = body.split_once('/').expect("bad field token");
                let (base_shift, regs) = base_spec.split_once(':').expect("bad field token");
                let regs = list(regs);
                if regs.len() == 1 {
                    if i128::from(base) != regs[0] {
                        return Err(bad());
                    }
                } else {
                    let code = reg(&Operand::Gpr(base), &regs)?;
                    *word |= (code as u32) << number(base_shift);
                }
                let mut parts = off_spec.splitn(3, ':');
                let (shift, width, how) = (
                    number(parts.next().expect("bad field token")),
                    number(parts.next().expect("bad field token")),
                    parts.next().expect("bad field token"),
                );
                let Imm::Const(v) = self.imm_of(offset).map_err(Mismatch::Range)? else {
                    return Err(bad());
                };
                let code = if let Some(values) = how.strip_prefix('z') {
                    constant(offset, &list(values))? as u32
                } else {
                    let (signed, scale) = match how.strip_prefix('s') {
                        Some(scale) => (true, number(scale)),
                        None => (false, number(how.trim_start_matches('t'))),
                    };
                    // `t<scale>`: LLVM silently drops the low bits of a misaligned offset.
                    if !how.starts_with('t') && v & ((1i128 << scale) - 1) != 0 {
                        return Err(bad());
                    }
                    let units = v >> scale;
                    let limit = 1i128 << width;
                    let ok = if signed {
                        (-limit / 2..limit / 2).contains(&units)
                    } else {
                        (0..limit).contains(&units)
                    };
                    if !ok {
                        return Err(bad());
                    }
                    (units as u32) & ((1u32 << width) - 1)
                };
                *word |= code << shift;
            }
        }
        Ok(())
    }

    /// `.set nooddspreg`: a 32-bit FP operand in an odd-numbered register.
    fn odd_single_rejected(&self, name: &str, letter: u8, register: u8) -> bool {
        // LLVM treats the source of microMIPS `cvt.s.l` as a 32-bit operand (the other
        // encodings and `cvt.d.l` accept odd registers).
        let micro_cvt_s_l = self.is_micro() && name == "cvt.s.l" && letter == b'S';
        register & 1 != 0
            && self.opts.ext.contains(super::MipsExt::NOODDSPREG)
            && (fpr_is_single(name, letter) || micro_cvt_s_l)
    }

    fn place(
        &self,
        letter: u8,
        op: &Operand,
        numeric: bool,
        name: &str,
        word: &mut u32,
        fix: &mut Option<Fix>,
    ) -> Result<(), Mismatch> {
        let range = |message: &str| Mismatch::Range(message.to_string());
        if letter == b'@' {
            return Err(Mismatch::Shape);
        }
        let gpr = |shift: u32, word: &mut u32| match op {
            Operand::Gpr(r) => {
                *word |= u32::from(*r) << shift;
                Ok(())
            }
            _ => Err(Mismatch::Shape),
        };
        let fpr = |shift: u32, letter: u8, word: &mut u32| match op {
            Operand::Gpr(_) if !numeric => Err(Mismatch::Shape),
            Operand::Fpr(r) | Operand::Gpr(r) => {
                let r = *r;
                // Without 64-bit FPRs a double lives in an even/odd pair named
                // by its even register.
                if self.opts.fp != super::FpMode::Fp64 && fpr_is_pair(name, letter) && r & 1 != 0 {
                    return Err(Mismatch::Range(
                        "odd-numbered FP register used for a double with 32-bit FPRs".to_string(),
                    ));
                }
                if self.odd_single_rejected(name, letter, r) {
                    return Err(Mismatch::Range(
                        "odd-numbered FP register with `nooddspreg`".to_string(),
                    ));
                }
                *word |= u32::from(r) << shift;
                Ok(())
            }
            _ => Err(Mismatch::Shape),
        };
        // Immediates that must be constants.
        let constant = |expr: &Expr, what: &str| -> Result<i128, Mismatch> {
            match self.imm_of(expr) {
                Ok(Imm::Const(v)) => Ok(v),
                Ok(Imm::Fix(..)) | Err(_) => Err(Mismatch::Range(format!("expected {what}"))),
            }
        };
        match letter {
            b'z' => match op {
                Operand::Gpr(0) => {}
                _ => return Err(Mismatch::Shape),
            },
            b'v' => {
                gpr(11, word)?;
                gpr(16, word)?
            }
            b'd' => gpr(11, word)?,
            b's' => gpr(21, word)?,
            b't' => gpr(16, word)?,
            b'h' | b'C' if !numeric => return Err(Mismatch::Shape),
            b'K' if !numeric => return Err(Mismatch::Shape),
            b'h' | b'C' => gpr(11, word)?,
            b'K' => gpr(16, word)?,
            b'D' => fpr(6, letter, word)?,
            b'S' => fpr(11, letter, word)?,
            b'T' => fpr(16, letter, word)?,
            b'R' => fpr(21, letter, word)?,
            b'y' => match op {
                Operand::Gpr(r) if numeric => *word |= u32::from(*r) << 11,
                _ => return Err(Mismatch::Shape),
            },
            b'i' | b'j' | b'u' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                match self.imm_of(expr) {
                    Ok(Imm::Const(v)) => {
                        let (ok, what) = match letter {
                            b'i' => ((-32768..=65535).contains(&v), "16-bit signed immediate"),
                            b'j' => ((-32768..=32767).contains(&v), "16-bit signed immediate"),
                            _ => ((0..=65535).contains(&v), "16-bit unsigned immediate"),
                        };
                        if !ok {
                            return Err(Mismatch::Range(format!("expected {what}")));
                        }
                        *word |= (v as u32) & 0xffff;
                    }
                    Ok(Imm::Fix(kind, inner)) => *fix = Some(Fix { kind, expr: inner }),
                    Err(message) => return Err(Mismatch::Range(message)),
                }
            }
            b'M' => {
                // R6 COP2 loads and stores: 11-bit offset, base in bits 15:11.
                let (offset, base) = match op {
                    Operand::Mem { offset, base } => (offset, *base),
                    Operand::Expr(offset) => (offset, 0),
                    _ => return Err(Mismatch::Shape),
                };
                match self.imm_of(offset) {
                    Ok(Imm::Const(v)) if (-1024..1024).contains(&v) => {
                        *word |= (u32::from(base) << 11) | ((v as u32) & 0x7ff);
                    }
                    Ok(Imm::Const(_)) | Ok(Imm::Fix(..)) => {
                        return Err(range("expected memory with 11-bit signed offset"));
                    }
                    Err(message) => return Err(Mismatch::Range(message)),
                }
            }
            b'm' | b'n' => {
                let (offset, base) = match op {
                    Operand::Mem { offset, base } => (offset, *base),
                    Operand::Expr(offset) => (offset, 0),
                    _ => return Err(Mismatch::Shape),
                };
                *word |= u32::from(base) << 21;
                match self.imm_of(offset) {
                    Ok(Imm::Const(v)) => {
                        if letter == b'm' {
                            if !(-32768..=32767).contains(&v) {
                                return Err(range("expected memory with 16-bit signed offset"));
                            }
                            *word |= (v as u32) & 0xffff;
                        } else {
                            if !(-256..=255).contains(&v) {
                                return Err(range("expected memory with 9-bit signed offset"));
                            }
                            *word |= ((v as u32) & 0x1ff) << 7;
                        }
                    }
                    Ok(Imm::Fix(kind, inner)) if letter == b'm' => {
                        *fix = Some(Fix { kind, expr: inner })
                    }
                    Ok(Imm::Fix(..)) => {
                        return Err(range("expected memory with 9-bit signed offset"));
                    }
                    Err(message) => return Err(Mismatch::Range(message)),
                }
            }
            b'X' => match op {
                Operand::Index { index, base } => {
                    *word |= (u32::from(*index) << 16) | (u32::from(*base) << 21);
                }
                _ => return Err(Mismatch::Shape),
            },
            b'b' | b'a' | b'A' | b'l' | b'L' | b'B' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let kind = match letter {
                    b'b' => FixKind::Branch16,
                    b'a' => FixKind::Pc21,
                    b'A' => FixKind::Pc26,
                    b'l' => FixKind::Pc19,
                    b'L' => FixKind::Pc18,
                    _ => FixKind::Jump26,
                };
                match self.const_value(expr) {
                    Ok(Some(v)) if letter == b'B' => {
                        if v % 4 != 0 || !(0..1 << 32).contains(&v) {
                            return Err(range("jump target must be a word-aligned address"));
                        }
                        if v >> 28 != (self.here() as i128 + 4) >> 28 {
                            return Err(range(
                                "jump target is outside the 256 MiB region of the jump",
                            ));
                        }
                        *word |= ((v >> 2) as u32) & 0x03ff_ffff;
                    }
                    Ok(Some(v)) => {
                        let (units_shift, bits) = match letter {
                            b'b' => (2, 16),
                            b'a' => (2, 21),
                            b'A' => (2, 26),
                            b'l' => (2, 19),
                            _ => (3, 18),
                        };
                        if v & ((1 << units_shift) - 1) != 0 {
                            return Err(range("branch offset is not aligned"));
                        }
                        let units = v >> units_shift;
                        let limit = 1i128 << (bits - 1);
                        if !(-limit..limit).contains(&units) {
                            return Err(range("branch offset is out of range"));
                        }
                        *word |= (units as u32) & ((1u32 << bits) - 1);
                    }
                    Ok(None) => {
                        *fix = Some(Fix {
                            kind,
                            expr: self.target_of(expr),
                        })
                    }
                    Err(e) => return Err(Mismatch::Range(e.message)),
                }
            }
            b'<' | b'>' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let v = constant(expr, "5-bit unsigned immediate")?;
                let (low, high) = if letter == b'<' { (0, 31) } else { (32, 63) };
                if !(low..=high).contains(&v) {
                    return Err(range("expected 5-bit unsigned immediate"));
                }
                *word |= ((v - low) as u32) << 6;
            }
            b'c' | b'q' | b'Q' | b'e' | b'p' | b'o' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let (bits, shift, what) = match letter {
                    b'c' => (20, 6, "20-bit unsigned immediate"),
                    b'q' => (10, 6, "10-bit unsigned immediate"),
                    b'Q' => (10, 16, "10-bit unsigned immediate"),
                    b'e' => (3, 0, "3-bit unsigned immediate"),
                    b'p' => (5, 6, "5-bit unsigned immediate"),
                    _ => (5, 16, "5-bit unsigned immediate"),
                };
                let v = constant(expr, what)?;
                if !(0..(1 << bits)).contains(&v) {
                    return Err(Mismatch::Range(format!("expected {what}")));
                }
                if letter == b'q' && !name.starts_with("break") {
                    // `teq rs, rt, code`: the code is in bits 15:6.
                }
                *word |= (v as u32) << shift;
            }
            b'f' | b'g' => match op {
                // LLVM also takes a number below 8 written as a general register (`$4`).
                Operand::Fcc(n) | Operand::Gpr(n) if matches!(op, Operand::Fcc(_)) || *n < 8 => {
                    *word |= u32::from(*n) << if letter == b'f' { 18 } else { 8 };
                }
                _ => return Err(Mismatch::Shape),
            },
            b'E' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                if constant(expr, "select")? != 0 {
                    return Err(range(
                        "instruction requires a CPU feature not currently enabled",
                    ));
                }
            }
            b'Y' => match op {
                Operand::Gpr(r) if u32::from(*r) == (*word >> 21) & 0x1f => {}
                Operand::Gpr(_) => return Err(range("source and destination must match")),
                _ => return Err(Mismatch::Shape),
            },
            b'W' | b'Z' | b'x' => match op {
                Operand::Gpr(0) => {
                    return Err(Mismatch::Range(
                        "invalid operand ($zero) for instruction".into(),
                    ));
                }
                Operand::Gpr(r) => {
                    let r = u32::from(*r);
                    *word |= match letter {
                        b'W' => r << 21,
                        b'Z' => r << 16,
                        _ => (r << 21) | (r << 16),
                    };
                }
                _ => return Err(Mismatch::Shape),
            },
            b'V' => match op {
                Operand::Gpr(r) => *word |= (u32::from(*r) << 21) | (u32::from(*r) << 16),
                _ => return Err(Mismatch::Shape),
            },
            b'P' | b'N' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let max = if letter == b'P' { 3 } else { 7 };
                let v = constant(expr, "byte position")?;
                if !(0..=max).contains(&v) {
                    return Err(range("byte position is out of range"));
                }
                *word |= (v as u32) << 6;
            }
            b'k' => {
                let Operand::Expr(expr) = op else {
                    return Err(Mismatch::Shape);
                };
                let v = constant(expr, "scale in 1..4")?;
                if !(1..=4).contains(&v) {
                    return Err(range("expected scale in 1..4"));
                }
                *word |= ((v - 1) as u32) << 6;
            }
            other => panic!("bad format letter `{}`", other as char),
        }
        Ok(())
    }
}

/// microMIPS branches that LLVM follows with a 16-bit `nop` in `.set reorder` mode.
pub fn has_short_delay_slot(name: &str, arch: super::MipsArch) -> bool {
    match name {
        "j" => !arch.is_r6(),
        "b" | "beq" | "bne" | "bgez" | "bltz" | "blez" | "bgtz" | "bgezals" | "bltzals"
        | "jalrs" | "jalrs16" | "jals" | "beqz" | "bnez" => true,
        _ => false,
    }
}

/// Release 6 microMIPS compact branches and jumps have no delay slot.
fn is_compact_micro(name: &str, r6: bool) -> bool {
    // The 16-bit branches and jumps of release 6 are compact: no delay slot.
    r6 && matches!(
        name,
        "jal" | "b16" | "beqz16" | "bnez16" | "jr16" | "jalr16" | "jalrs16"
    )
}

/// Whether the instruction has a branch delay slot (so `.set reorder` adds a
/// `nop` after it).
pub fn has_delay_slot(name: &str) -> bool {
    matches!(
        name,
        "jals"
            | "jalrs"
            | "jalrs16"
            | "jalx"
            | "jr16"
            | "b16"
            | "beqz16"
            | "bnez16"
            | "bgezals"
            | "bltzals"
            | "jalr16"
            | "jr"
            | "jalr"
            | "jr.hb"
            | "jalr.hb"
            | "j"
            | "jal"
            | "b"
            | "bal"
            | "beq"
            | "bne"
            | "bbit0"
            | "bbit1"
            | "bbit032"
            | "bbit132"
            | "blez"
            | "bgtz"
            | "bltz"
            | "bgez"
            | "bltzal"
            | "bgezal"
            | "beql"
            | "bnel"
            | "blezl"
            | "bgtzl"
            | "bltzl"
            | "bgezl"
            | "bltzall"
            | "bgezall"
            | "bc1f"
            | "bc1t"
            | "bc1fl"
            | "bc1tl"
            | "bc2f"
            | "bc2t"
            | "bc2fl"
            | "bc2tl"
            | "bc1eqz"
            | "bc1nez"
            | "bposge32"
            | "bz.b"
            | "bz.h"
            | "bz.w"
            | "bz.d"
            | "bz.v"
            | "bnz.b"
            | "bnz.h"
            | "bnz.w"
            | "bnz.d"
            | "bnz.v"
            | "bc2eqz"
            | "bc2nez"
            | "nal"
    )
}

/// Whether the FP operand `letter` of `name` is a 32-bit (single or word) value, which
/// `.set nooddspreg` keeps out of odd registers.  Operands of 64-bit class (`dmtc1`,
/// `cvt.l.*` results, the release 6 coprocessor condition branches) are not affected.
fn fpr_is_single(name: &str, letter: u8) -> bool {
    if matches!(
        name,
        "dmtc1" | "dmfc1" | "bc1eqz" | "bc1nez" | "bc1eqzc" | "bc1nezc"
    ) || fpr_is_pair(name, letter)
    {
        return false;
    }
    let parts: Vec<&str> = name.split('.').collect();
    let single = |fmt: &str| matches!(fmt, "s" | "w");
    match parts.as_slice() {
        [op, dst, src] if matches!(*op, "cvt" | "round" | "trunc" | "ceil" | "floor") => {
            single(if letter == b'D' { dst } else { src })
        }
        [.., last] if parts.len() > 1 => single(last),
        _ => true,
    }
}

/// Whether the FP operand `letter` of `name` is a double-width value (held
/// in a register pair when FPRs are 32 bits wide).
fn fpr_is_pair(name: &str, letter: u8) -> bool {
    if matches!(
        name,
        "ldc1" | "sdc1" | "ldxc1" | "sdxc1" | "luxc1" | "suxc1" | "mthc1" | "mfhc1"
    ) {
        return true;
    }
    if name.starts_with("cvt.l.") {
        return false;
    }
    let parts: Vec<&str> = name.split('.').collect();
    let wide = |fmt: &str| matches!(fmt, "d" | "l" | "ps" | "pl" | "pu");
    match parts.as_slice() {
        [op, dst, src] if matches!(*op, "cvt" | "round" | "trunc" | "ceil" | "floor") => {
            wide(if letter == b'D' { dst } else { src })
        }
        [.., last] if parts.len() > 1 => wide(last),
        _ => false,
    }
}

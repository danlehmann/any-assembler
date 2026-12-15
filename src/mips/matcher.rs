//! Matching of parsed operands against the instruction table.

use crate::AsmError;

use super::asm::{Asm, Fix, FixKind};
use super::ast::{Expr, Operand, RelocKind};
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
        let Some(entries) = insn::table().get(name) else {
            return Ok(false);
        };
        let mut range_error: Option<String> = None;
        let mut unavailable = false;
        for entry in entries {
            if !insn::allowed(self.opts.arch, self.opts.fp, entry.caps) {
                unavailable = true;
                continue;
            }
            match self.try_entry(entry, name, ops) {
                Ok((word, fix)) => {
                    self.emit(word, fix)?;
                    if has_delay_slot(name) {
                        self.delay_nop()?;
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
                    .all(|e| !insn::allowed(self.opts.arch, self.opts.fp, e.caps))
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
        for (letter, op) in letters.iter().zip(ops) {
            self.place(letter.as_bytes()[0], op, name, &mut word, &mut fix)?;
        }
        Ok((word, fix))
    }

    fn place(
        &self,
        letter: u8,
        op: &Operand,
        name: &str,
        word: &mut u32,
        fix: &mut Option<Fix>,
    ) -> Result<(), Mismatch> {
        let range = |message: &str| Mismatch::Range(message.to_string());
        let gpr = |shift: u32, word: &mut u32| match op {
            Operand::Gpr(r) => {
                *word |= u32::from(*r) << shift;
                Ok(())
            }
            _ => Err(Mismatch::Shape),
        };
        let fpr = |shift: u32, letter: u8, word: &mut u32| match op {
            Operand::Fpr(r) | Operand::Gpr(r) => {
                let r = *r;
                // Without 64-bit FPRs a double lives in an even/odd pair named
                // by its even register.
                if self.opts.fp != super::FpMode::Fp64 && fpr_is_pair(name, letter) && r & 1 != 0 {
                    return Err(Mismatch::Range(
                        "odd-numbered FP register used for a double with 32-bit FPRs".to_string(),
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
            b'h' => gpr(11, word)?,
            b'D' => fpr(6, letter, word)?,
            b'S' => fpr(11, letter, word)?,
            b'T' => fpr(16, letter, word)?,
            b'R' => fpr(21, letter, word)?,
            b'y' => match op {
                Operand::Gpr(r) => *word |= u32::from(*r) << 11,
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
                Operand::Fcc(n) => {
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

/// Whether the instruction has a branch delay slot (so `.set reorder` adds a
/// `nop` after it).
pub fn has_delay_slot(name: &str) -> bool {
    matches!(
        name,
        "jr" | "jalr"
            | "jr.hb"
            | "jalr.hb"
            | "j"
            | "jal"
            | "b"
            | "bal"
            | "beq"
            | "bne"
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
            | "bc2eqz"
            | "bc2nez"
            | "nal"
    )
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

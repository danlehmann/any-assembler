//! Layout, expression evaluation, directives and the instruction driver.

use std::collections::{HashMap, HashSet};

use super::ast::{
    BinaryOp, Directive, Expr, Instruction, Label, Modifier, Operand, Statement, StatementKind,
    UnaryOp,
};
use super::ext;
use std::cell::RefCell;

use super::isa::{self, Slot};
use super::{Endian, PowerPcTarget, Xlen};
use crate::{AsmConfig, AsmError, AsmOutput, MAX_SECTION_SIZE, Section, Symbol};

/// An evaluated expression.
#[derive(Debug, Clone, Copy)]
pub struct Val {
    pub v: i128,
    /// The section whose address the value is relative to, for label-based
    /// values.  `None` for plain constants.
    pub section: Option<usize>,
    /// Set when an `@l`/`@ha`/... operator was applied: the value is a 16-bit
    /// slice and is exempt from range checks.
    pub sliced: bool,
    /// A `sym@pcrel` distance, valid only as the displacement of a
    /// prefixed instruction.
    pub pcrel: bool,
    /// The value came from a condition-register name (`cr1`, `lt`, ...),
    /// which is only meaningful in a CR operand.
    pub crname: bool,
    /// A `sym@mod` slice of an address: needs a relocation in LLVM.
    pub reloc: bool,
}

impl Val {
    fn abs(v: i128) -> Self {
        Self {
            v,
            section: None,
            sliced: false,
            pcrel: false,
            crname: false,
            reloc: false,
        }
    }
}

#[derive(Debug)]
struct SectionState {
    name: String,
    base: u64,
    executable: bool,
    data: Vec<u8>,
}

/// Position of the statement being processed.
#[derive(Debug, Clone, Copy)]
pub struct Pos {
    order: usize,
    section: usize,
    offset: u64,
}

struct LabelInfo {
    section: usize,
    offset: u64,
}

pub struct Assembler<'a> {
    target: PowerPcTarget,
    config: &'a AsmConfig,
    statements: &'a [Statement],
    sections: Vec<SectionState>,
    /// Base address of every section found by the first pass, so labels in
    /// sections the second pass has not reached yet resolve correctly.
    bases: Vec<u64>,
    current: usize,
    labels: HashMap<String, LabelInfo>,
    label_order: Vec<String>,
    locals: HashMap<u32, Vec<(usize, usize, u64)>>,
    equs: HashMap<String, Vec<(usize, Expr)>>,
    /// Where each `.equ` statement (by order) sits, for `.` in its value.
    equ_at: HashMap<usize, (usize, u64)>,
    /// Modifiers met while evaluating the current expression.
    marks: RefCell<Vec<Modifier>>,
    globals: HashSet<String>,
}

pub fn assemble(
    statements: &[Statement],
    target: PowerPcTarget,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    let mut asm = Assembler {
        target,
        config,
        statements,
        sections: Vec::new(),
        bases: Vec::new(),
        current: 0,
        labels: HashMap::new(),
        label_order: Vec::new(),
        locals: HashMap::new(),
        equs: HashMap::new(),
        equ_at: HashMap::new(),
        marks: RefCell::new(Vec::new()),
        globals: HashSet::new(),
    };
    for (order, statement) in statements.iter().enumerate() {
        if let StatementKind::Directive(Directive::Equ { name, value }) = &statement.kind {
            asm.equs
                .entry(name.clone())
                .or_default()
                .push((order, value.clone()));
        }
    }
    asm.walk(false)?;
    asm.bases = asm.sections.iter().map(|s| s.base).collect();
    asm.walk(true)?;
    let sections: Vec<Section> = asm
        .sections
        .iter()
        .map(|s| Section {
            name: s.name.clone(),
            base_address: s.base,
            data: s.data.clone(),
        })
        .collect();
    let symbols = asm
        .label_order
        .iter()
        .filter_map(|name| {
            let info = asm.labels.get(name)?;
            Some(Symbol {
                name: name.clone(),
                section_index: info.section,
                offset: info.offset,
                global: asm.globals.contains(name),
            })
        })
        .collect();
    Ok(AsmOutput { sections, symbols })
}

fn err_at(statement: &Statement, message: impl Into<String>) -> AsmError {
    AsmError::at(statement.line, statement.column, message)
}

impl Assembler<'_> {
    fn reset(&mut self) {
        self.sections.clear();
        self.current = 0;
        self.switch_section(".text", Some(true));
    }

    fn switch_section(&mut self, name: &str, executable: Option<bool>) {
        let index = match self.sections.iter().position(|s| s.name == name) {
            Some(index) => index,
            None => {
                self.sections.push(SectionState {
                    name: name.to_string(),
                    base: self.config.section_base(name),
                    executable: executable.unwrap_or(name.starts_with(".text")),
                    data: Vec::new(),
                });
                self.sections.len() - 1
            }
        };
        self.current = index;
    }

    fn offset(&self) -> u64 {
        self.sections[self.current].data.len() as u64
    }

    fn grow(&mut self, statement: &Statement, bytes: u64) -> Result<(), AsmError> {
        if self.offset().saturating_add(bytes) > MAX_SECTION_SIZE {
            return Err(err_at(
                statement,
                format!("section exceeds the maximum size of {MAX_SECTION_SIZE} bytes"),
            ));
        }
        Ok(())
    }

    fn put(&mut self, statement: &Statement, bytes: &[u8]) -> Result<(), AsmError> {
        self.grow(statement, bytes.len() as u64)?;
        self.sections[self.current].data.extend_from_slice(bytes);
        Ok(())
    }

    fn put_repeat(&mut self, statement: &Statement, byte: u8, count: u64) -> Result<(), AsmError> {
        self.grow(statement, count)?;
        let len = self.sections[self.current].data.len() + count as usize;
        self.sections[self.current].data.resize(len, byte);
        Ok(())
    }

    fn word_bytes(&self, value: u64, size: usize) -> Vec<u8> {
        let be = value.to_be_bytes();
        let mut bytes = be[8 - size..].to_vec();
        if self.target.endian == Endian::Little {
            bytes.reverse();
        }
        bytes
    }

    /// One pass over the statements.  The first pass only assigns label
    /// addresses; the second also encodes.  Instruction sizes never depend
    /// on operand values, so the layouts of both passes agree.
    fn walk(&mut self, emit: bool) -> Result<(), AsmError> {
        self.reset();
        let statements = self.statements;
        for (order, statement) in statements.iter().enumerate() {
            let pos = Pos {
                order,
                section: self.current,
                offset: self.offset(),
            };
            match &statement.kind {
                StatementKind::Label(label) => {
                    if emit {
                        continue;
                    }
                    match label {
                        Label::Named(name) => {
                            if self.labels.contains_key(name) {
                                return Err(err_at(
                                    statement,
                                    format!("symbol `{name}` is already defined"),
                                ));
                            }
                            self.labels.insert(
                                name.clone(),
                                LabelInfo {
                                    section: pos.section,
                                    offset: pos.offset,
                                },
                            );
                            self.label_order.push(name.clone());
                        }
                        Label::Local(number) => self.locals.entry(*number).or_default().push((
                            order,
                            pos.section,
                            pos.offset,
                        )),
                    }
                }
                StatementKind::Directive(directive) => {
                    self.directive(statement, directive, pos, emit)?;
                }
                StatementKind::Instruction(insn) => {
                    let size = ext::size_of(insn).map_err(|m| err_at(statement, m))?;
                    let mut pos = pos;
                    // A prefixed instruction must not cross a 64-byte boundary:
                    // LLVM aligns it to 64 bytes when at most 4 bytes of padding
                    // do (a `nop` for four, zero bytes for fewer).
                    if size == 2 {
                        let pad = pos.offset.wrapping_neg() & 63;
                        if (1..=4).contains(&pad) {
                            if pad == 4 {
                                let nop = self.word_bytes(0x6000_0000, 4);
                                self.put(statement, &nop)?;
                            } else {
                                self.put_repeat(statement, 0, pad)?;
                            }
                            pos.offset += pad;
                        }
                    }
                    let words = if emit {
                        let words = self.instruction(statement, insn, pos)?;
                        if words.len() != size {
                            return Err(err_at(statement, "internal error: instruction size"));
                        }
                        words
                    } else {
                        vec![0; size]
                    };
                    let mut bytes = Vec::with_capacity(words.len() * 4);
                    for word in words {
                        bytes.extend(self.word_bytes(u64::from(word), 4));
                    }
                    self.put(statement, &bytes)?;
                }
            }
        }
        Ok(())
    }

    fn const_value(
        &self,
        statement: &Statement,
        expr: &Expr,
        pos: Pos,
        what: &str,
    ) -> Result<i128, AsmError> {
        let val = self.eval(expr, pos).map_err(|m| err_at(statement, m))?;
        if val.section.is_some() {
            return Err(err_at(statement, format!("{what} must be a constant")));
        }
        Ok(val.v)
    }

    fn directive(
        &mut self,
        statement: &Statement,
        directive: &Directive,
        pos: Pos,
        emit: bool,
    ) -> Result<(), AsmError> {
        match directive {
            Directive::Section { name, executable } => self.switch_section(name, *executable),
            Directive::Global(names) => {
                self.globals.extend(names.iter().cloned());
            }
            Directive::Ignored => {}
            Directive::Equ { .. } => {
                if !emit {
                    self.equ_at.insert(pos.order, (pos.section, pos.offset));
                }
            }
            Directive::Align { power, fill, max } => {
                let p = self.const_value(statement, power, pos, "alignment")?;
                if !(0..=30).contains(&p) {
                    return Err(err_at(statement, "alignment power out of range"));
                }
                self.align(statement, 1u64 << p, fill.as_ref(), max.as_ref(), pos)?;
            }
            Directive::Balign {
                alignment,
                fill,
                max,
            } => {
                let a = self.const_value(statement, alignment, pos, "alignment")?;
                if a <= 0 || a > (1 << 30) || (a & (a - 1)) != 0 {
                    return Err(err_at(statement, "alignment must be a power of two"));
                }
                self.align(statement, a as u64, fill.as_ref(), max.as_ref(), pos)?;
            }
            Directive::Data { size, values } => {
                let size = usize::from(*size);
                for (n, expr) in values.iter().enumerate() {
                    if !emit {
                        self.grow(statement, size as u64)?;
                        let len = self.sections[self.current].data.len() + size;
                        self.sections[self.current].data.resize(len, 0);
                        continue;
                    }
                    // `.` is the address of the value being emitted.
                    let at = Pos {
                        offset: pos.offset + (n * size) as u64,
                        ..pos
                    };
                    let val = self
                        .eval_data(expr, at, size)
                        .map_err(|m| err_at(statement, m))?;
                    let (min, max) = match size {
                        1 => (-128i128, 255i128),
                        2 => (-32768, 65535),
                        4 => (-(1 << 31), (1 << 32) - 1),
                        _ => (i128::from(i64::MIN), i128::from(i64::MAX)),
                    };
                    if val.v < min || val.v > max {
                        return Err(err_at(
                            statement,
                            format!("out of range literal value {}", val.v),
                        ));
                    }
                    let bytes = self.word_bytes(val.v as u64, size);
                    self.put(statement, &bytes)?;
                }
            }
            Directive::Space { size, fill } => {
                let n = self.const_value(statement, size, pos, "size")?;
                if n < 0 {
                    return Err(err_at(statement, "size must not be negative"));
                }
                let byte = match fill {
                    Some(f) => self.const_value(statement, f, pos, "fill value")? as u8,
                    None => 0,
                };
                self.put_repeat(statement, byte, u64::try_from(n).unwrap_or(u64::MAX))?;
            }
            Directive::Fill { count, size, value } => {
                let n = self.const_value(statement, count, pos, "count")?;
                let size = match size {
                    Some(s) => self.const_value(statement, s, pos, "size")?,
                    None => 1,
                };
                let value = match value {
                    Some(v) => self.const_value(statement, v, pos, "fill value")?,
                    None => 0,
                };
                if n < 0 {
                    return Err(err_at(statement, "invalid .fill count"));
                }
                // LLVM truncates a size above 8 to 8 and ignores a negative one.
                let size = size.clamp(0, 8);
                let n = u64::try_from(n).unwrap_or(u64::MAX);
                self.grow(statement, n.saturating_mul(size as u64))?;
                if size > 0 {
                    let bytes = self.word_bytes(value as u64, size as usize);
                    for _ in 0..n {
                        self.put(statement, &bytes)?;
                    }
                }
            }
            Directive::Ascii(strings) => {
                for s in strings {
                    self.put(statement, s)?;
                }
            }
            Directive::Asciz(strings) => {
                for s in strings {
                    self.put(statement, s)?;
                    self.put(statement, &[0])?;
                }
            }
        }
        Ok(())
    }

    fn align(
        &mut self,
        statement: &Statement,
        alignment: u64,
        fill: Option<&Expr>,
        max: Option<&Expr>,
        pos: Pos,
    ) -> Result<(), AsmError> {
        let offset = self.offset();
        let pad = offset.wrapping_neg() & (alignment - 1);
        if let Some(max) = max {
            let max = self.const_value(statement, max, pos, "maximum padding")?;
            if pad as i128 > max {
                return Ok(());
            }
        }
        match fill {
            Some(f) => {
                let byte = self.const_value(statement, f, pos, "fill value")? as u8;
                self.put_repeat(statement, byte, pad)
            }
            None if self.sections[self.current].executable => {
                // LLVM pads code with `nop`s and zero-fills any tail.
                let nops = (pad / 4) as usize;
                let nop = self.word_bytes(0x6000_0000, 4);
                for _ in 0..nops {
                    self.put(statement, &nop)?;
                }
                self.put_repeat(statement, 0, pad % 4)
            }
            None => self.put_repeat(statement, 0, pad),
        }
    }

    // -- expressions --------------------------------------------------------

    fn section_address(&self, section: usize, offset: u64) -> i128 {
        i128::from(
            self.bases
                .get(section)
                .copied()
                .unwrap_or_else(|| self.sections.get(section).map_or(0, |s| s.base)),
        ) + i128::from(offset)
    }

    /// Evaluate `expr` as seen from `pos`.  A `sym@mod` anywhere in the
    /// expression applies to the value of the whole expression.
    pub fn eval(&self, expr: &Expr, pos: Pos) -> Result<Val, String> {
        let (val, mark) = self.eval_marked(expr, pos)?;
        match mark {
            Some(kind) => self.apply_modifier(kind, val, pos),
            None => Ok(val),
        }
    }

    /// Evaluate `expr`, returning the pending `sym@mod` modifier if any.
    pub fn eval_marked(&self, expr: &Expr, pos: Pos) -> Result<(Val, Option<Modifier>), String> {
        self.marks.borrow_mut().clear();
        let val = self.eval_depth(expr, pos, 0)?;
        let marks = std::mem::take(&mut *self.marks.borrow_mut());
        if marks.len() > 1 {
            return Err("an expression cannot contain more than one relocation specifier".into());
        }
        Ok((val, marks.first().copied()))
    }

    /// Evaluate a value of a data directive.  A `sym@mod` there stands for a
    /// relocation: LLVM resolves it to the full address in a 4-byte value and
    /// has no relocation for the other sizes, which are rejected.
    fn eval_data(&self, expr: &Expr, pos: Pos, size: usize) -> Result<Val, String> {
        let (val, mark) = self.eval_marked(expr, pos)?;
        match mark {
            None => Ok(val),
            Some(_) if size == 4 && val.section.is_some() => Ok(val),
            Some(_) => Err(format!(
                "a relocation modifier needs an address in a 4-byte value, not {size} bytes"
            )),
        }
    }

    fn apply_modifier(&self, kind: Modifier, a: Val, pos: Pos) -> Result<Val, String> {
        if kind == Modifier::PcRel {
            if a.section.is_none() {
                return Err("`@pcrel` needs a label".into());
            }
            let distance = a.v - self.section_address(pos.section, pos.offset);
            if !(-(1i128 << 33)..(1i128 << 33)).contains(&distance) {
                return Err("`@pcrel` distance out of range".into());
            }
            return Ok(Val {
                v: distance,
                section: None,
                sliced: true,
                pcrel: true,
                crname: false,
                reloc: false,
            });
        }
        if a.section.is_some() && a.v < 0 {
            return Err("negative address".into());
        }
        let v = a.v as i64 as u64;
        let sliced = match kind {
            Modifier::Lo => v & 0xffff,
            Modifier::Hi => (v >> 16) & 0xffff,
            Modifier::Ha => (v.wrapping_add(0x8000) >> 16) & 0xffff,
            Modifier::Higher => (v >> 32) & 0xffff,
            Modifier::HigherA => (v.wrapping_add(0x8000) >> 32) & 0xffff,
            Modifier::Highest => (v >> 48) & 0xffff,
            Modifier::HighestA => (v.wrapping_add(0x8000) >> 48) & 0xffff,
            Modifier::PcRel => unreachable!("handled above"),
        };
        Ok(Val {
            v: i128::from(sliced),
            section: None,
            sliced: true,
            pcrel: false,
            crname: false,
            reloc: a.section.is_some(),
        })
    }

    fn eval_depth(&self, expr: &Expr, pos: Pos, depth: usize) -> Result<Val, String> {
        if depth > 64 {
            return Err("expression is too deeply nested or recursive".into());
        }
        let ev = |e: &Expr| self.eval_depth(e, pos, depth + 1);
        match expr {
            Expr::Const(v) => {
                if *v > i128::from(u64::MAX) {
                    return Err("number is too large".into());
                }
                Ok(Val::abs(i128::from(*v as u64 as i64)))
            }
            Expr::CurrentLocation => Ok(Val {
                v: self.section_address(pos.section, pos.offset),
                section: Some(pos.section),
                sliced: false,
                pcrel: false,
                crname: false,
                reloc: false,
            }),
            Expr::Symbol(name) => self.symbol(name, pos, depth),
            Expr::Local { number, forward } => {
                let defs = self.locals.get(number);
                let found = defs.and_then(|defs| {
                    if *forward {
                        defs.iter().find(|d| d.0 > pos.order)
                    } else {
                        defs.iter().rev().find(|d| d.0 < pos.order)
                    }
                });
                match found {
                    Some(&(_, section, offset)) => Ok(Val {
                        v: self.section_address(section, offset),
                        section: Some(section),
                        sliced: false,
                        pcrel: false,
                        crname: false,
                        reloc: false,
                    }),
                    None => Err(format!(
                        "undefined local label `{number}{}`",
                        if *forward { 'f' } else { 'b' }
                    )),
                }
            }
            Expr::Unary { op, value } => {
                let a = ev(value)?;
                match op {
                    UnaryOp::Plus => Ok(a),
                    UnaryOp::Neg | UnaryOp::Not | UnaryOp::LogicalNot if a.section.is_some() => {
                        Err("invalid operation on a relocatable value".into())
                    }
                    UnaryOp::Neg => Ok(Val::abs(i128::from((a.v as i64).wrapping_neg()))),
                    UnaryOp::Not => Ok(Val::abs(i128::from(!(a.v as i64)))),
                    UnaryOp::LogicalNot => Ok(Val::abs(i128::from(a.v == 0))),
                }
            }
            Expr::Binary { op, lhs, rhs } => {
                let a = ev(lhs)?;
                let b = ev(rhs)?;
                self.binary(*op, a, b)
            }
            Expr::Modifier { kind, value } => {
                if *kind == Modifier::PcRel {
                    return Err("invalid modifier `pcrel` (no symbols present)".into());
                }
                // The inner expression's own `sym@mod` would be stacked.
                let before = self.marks.borrow().len();
                let a = ev(value)?;
                if self.marks.borrow().len() != before {
                    return Err("only one `@` modifier is allowed".into());
                }
                if a.section.is_some() {
                    // An address needs a relocation: the modifier applies to
                    // the whole expression, like `sym@mod`.
                    self.marks.borrow_mut().push(*kind);
                    return Ok(a);
                }
                self.apply_modifier(*kind, a, pos)
            }
            Expr::Marked { kind, value } => {
                self.marks.borrow_mut().push(*kind);
                ev(value)
            }
        }
    }

    fn binary(&self, op: BinaryOp, a: Val, b: Val) -> Result<Val, String> {
        let mut result = self.binary_values(op, a, b)?;
        result.crname = a.crname || b.crname;
        Ok(result)
    }

    fn binary_values(&self, op: BinaryOp, a: Val, b: Val) -> Result<Val, String> {
        use BinaryOp::*;
        match (op, a.section, b.section) {
            (Add, Some(s), None) | (Add, None, Some(s)) => {
                return Ok(Val {
                    v: i128::from((a.v as i64).wrapping_add(b.v as i64)),
                    section: Some(s),
                    sliced: false,
                    pcrel: false,
                    crname: false,
                    reloc: false,
                });
            }
            (Sub, Some(s), None) => {
                return Ok(Val {
                    v: i128::from((a.v as i64).wrapping_sub(b.v as i64)),
                    section: Some(s),
                    sliced: false,
                    pcrel: false,
                    crname: false,
                    reloc: false,
                });
            }
            (Sub, Some(s), Some(t)) if s == t => {
                return Ok(Val::abs(i128::from((a.v as i64).wrapping_sub(b.v as i64))));
            }
            (Sub, Some(_), Some(_)) => {
                return Err("difference of labels in different sections".into());
            }
            (_, None, None) => {}
            _ => return Err("invalid operation on a relocatable value".into()),
        }
        let (x, y) = (a.v as i64, b.v as i64);
        let truth = |t: bool| if t { -1 } else { 0 };
        let v = match op {
            Add => x.wrapping_add(y),
            Sub => x.wrapping_sub(y),
            Mul => x.wrapping_mul(y),
            Div | Mod if y == 0 => return Err("division by zero".into()),
            Div => x.wrapping_div(y),
            Mod => x.wrapping_rem(y),
            // Shifts act on 64-bit values, `>>` as a logical shift, as in LLVM.
            Shl => x.wrapping_shl(y as u32),
            Shr => ((x as u64).wrapping_shr(y as u32)) as i64,
            And => x & y,
            Or => x | y,
            OrNot => x | !y,
            Xor => x ^ y,
            Eq => truth(x == y),
            Ne => truth(x != y),
            Lt => truth(x < y),
            Gt => truth(x > y),
            Le => truth(x <= y),
            Ge => truth(x >= y),
            LogicalAnd => i64::from(x != 0 && y != 0),
            LogicalOr => i64::from(x != 0 || y != 0),
        };
        let v = i128::from(v);
        Ok(Val::abs(v))
    }

    fn symbol(&self, name: &str, pos: Pos, depth: usize) -> Result<Val, String> {
        if let Some(defs) = self.equs.get(name) {
            let def = defs
                .iter()
                .rev()
                .find(|(order, _)| *order < pos.order)
                .or_else(|| defs.first());
            if let Some((order, expr)) = def {
                // `.` in the value is the address of the definition.
                let (section, offset) = self
                    .equ_at
                    .get(order)
                    .copied()
                    .unwrap_or((pos.section, pos.offset));
                let inner = Pos {
                    order: *order,
                    section,
                    offset,
                };
                return self.eval_depth(expr, inner, depth + 1);
            }
        }
        match self.labels.get(name) {
            Some(info) => Ok(Val {
                v: self.section_address(info.section, info.offset),
                section: Some(info.section),
                sliced: false,
                pcrel: false,
                crname: false,
                reloc: false,
            }),
            None => match cr_name(name) {
                Some(v) => Ok(Val {
                    crname: true,
                    reloc: false,
                    ..Val::abs(v)
                }),
                None => Err(format!("undefined symbol `{name}`")),
            },
        }
    }

    // -- instructions -------------------------------------------------------

    fn instruction(
        &self,
        statement: &Statement,
        insn: &Instruction,
        pos: Pos,
    ) -> Result<Vec<u32>, AsmError> {
        let ctx = InsnCtx {
            asm: self,
            pos,
            xlen: self.target.xlen,
        };
        ext::encode(&ctx, insn).map_err(|m| err_at(statement, m))
    }
}

/// What the instruction encoders need to know about where they are.
pub struct InsnCtx<'a> {
    asm: &'a Assembler<'a>,
    pos: Pos,
    #[allow(dead_code)]
    pub xlen: Xlen,
}

/// An evaluated operand.
#[derive(Debug, Clone, Copy)]
pub enum Opd {
    Val(Val),
    Mem { disp: Val, base: Val },
}

impl InsnCtx<'_> {
    pub fn eval_operand(&self, operand: &Operand) -> Result<Opd, String> {
        Ok(match operand {
            Operand::Expr(e) => Opd::Val(self.value(e)?),
            Operand::Mem { offset, base } => Opd::Mem {
                disp: self.value(offset)?,
                base: self.value(base)?,
            },
        })
    }

    fn value(&self, expr: &Expr) -> Result<Val, String> {
        self.asm.eval(expr, self.pos)
    }

    /// Address of the instruction being encoded.
    /// Whether the target is little endian.
    pub fn little_endian(&self) -> bool {
        self.asm.target.endian == Endian::Little
    }

    pub fn pc(&self) -> i128 {
        self.asm.section_address(self.pos.section, self.pos.offset)
    }
}

/// Encode one table instruction from evaluated operands; `pc` is the
/// address of the instruction, for PC-relative prefixed forms.
pub fn encode_table(
    name: &str,
    entry: &isa::Entry,
    ops: &[Opd],
    at: (i128, bool),
) -> Result<u64, String> {
    let (pc, little_endian) = at;
    let resolved_label = std::cell::Cell::new(false);
    let prefixed = isa::is_prefixed(entry);
    // The value of the trailing `R` operand decides how a label is read.
    let mut r_set = false;
    {
        let mut index = 0;
        for op in ops {
            let Some(spec) = entry.operands.get(index) else {
                break;
            };
            if spec.is_r_bit() {
                r_set = matches!(op, Opd::Val(v) if v.section.is_none() && v.v == 1);
            }
            index += if matches!(op, Opd::Mem { .. }) { 2 } else { 1 };
        }
    }
    let mut word = entry.opcode;
    let mut spec_index = 0;
    let mut given = 0;
    for op in ops {
        let Some(spec) = entry.operands.get(spec_index) else {
            return Err(format!("too many operands for `{name}`"));
        };
        let place = |spec: &isa::OperandSpec, val: &Val, n: usize| -> Result<u64, String> {
            if val.crname && !spec.cr {
                return Err(format!(
                    "operand {n} of `{name}` is not valid: a condition register name is only \
                     accepted in a CR operand"
                ));
            }
            let wide = prefixed && spec.hi >= (1 << 32);
            let mut val = *val;
            if val.pcrel && !(wide && r_set) {
                return Err(format!(
                    "operand {n} of `{name}`: `@pcrel` is only valid in the displacement of a \
                     prefixed instruction with R=1"
                ));
            }
            if val.reloc && wide {
                return Err(format!(
                    "operand {n} of `{name}`: unsupported relocation in a prefixed instruction"
                ));
            }
            if val.section.is_some() && prefixed {
                // A label is the distance from the instruction when PC-relative
                // and a relocation otherwise, which cannot be resolved here.
                if wide && r_set {
                    val.v -= pc;
                    resolved_label.set(true);
                } else {
                    return Err(format!(
                        "operand {n} of `{name}`: a label needs R=1 in a prefixed instruction"
                    ));
                }
            }
            let Ok(v) = i64::try_from(val.v) else {
                return Err(format!("operand {n} of `{name}` is out of range"));
            };
            // `@l` and friends yield a slice of an address: no range check, but
            // the value must still fit the field's alignment.
            if !val.sliced && (v < spec.lo || v > spec.hi) {
                return Err(format!(
                    "operand {n} of `{name}` is out of range ({} to {})",
                    spec.lo, spec.hi
                ));
            }
            if v % spec.step != 0 {
                return Err(format!(
                    "operand {n} of `{name}` must be a multiple of {}",
                    spec.step
                ));
            }
            Ok(spec.place(v))
        };
        match (op, spec.slot) {
            (Opd::Val(v), Slot::Plain) => {
                word |= place(spec, v, given + 1)?;
                spec_index += 1;
            }
            (Opd::Mem { disp, base }, Slot::Disp) => {
                word |= place(spec, disp, given + 1)?;
                let base_spec = &entry.operands[spec_index + 1];
                word |= place(base_spec, base, given + 1)?;
                spec_index += 2;
            }
            _ => return Err(format!("invalid operand {} for `{name}`", given + 1)),
        }
        given += 1;
    }
    if given < entry.required {
        return Err(format!("too few operands for `{name}`"));
    }
    // Operands left out take the value LLVM gives them.
    for spec in &entry.operands[spec_index..] {
        word |= spec.place(spec.default);
    }
    // PC-relative forms have no base register.
    if prefixed
        && entry.operands.iter().any(isa::OperandSpec::is_r_bit)
        && word & (1 << 52) != 0
        && word & (0x1f << 16) != 0
    {
        return Err(format!("`{name}` with R=1 requires a zero base register"));
    }
    if resolved_label.get() && little_endian {
        // LLVM resolves a PC-relative label itself and, on little-endian
        // targets, stores the two halves of the 34-bit distance swapped (the
        // low 16 bits OR-ed into the prefix word, the high 18 into the
        // suffix).  The output is reproduced as is.
        let high = (word >> 32) & 0x3_ffff;
        let low = word & 0xffff;
        word &= !((0x3_ffff << 32) | 0xffff);
        word |= (low << 32) | high;
    }
    Ok(word)
}

/// The condition-register names LLVM knows without a definition: fields
/// `cr0`-`cr7` and bits `lt`, `gt`, `eq`, `so`/`un`.
fn cr_name(name: &str) -> Option<i128> {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "lt" => Some(0),
        "gt" => Some(1),
        "eq" => Some(2),
        "so" | "un" => Some(3),
        _ => lower
            .strip_prefix("cr")
            .filter(|d| d.len() == 1 && (b'0'..b'8').contains(&d.as_bytes()[0]))
            .and_then(|d| d.parse().ok()),
    }
}

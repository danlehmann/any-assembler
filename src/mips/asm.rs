//! Assembly driver: sections, labels, expression evaluation, directives and
//! the final fixup pass.
//!
//! Assembly runs in two passes.  The first walks the statements, expanding
//! macros into machine instructions whose size is already fixed (MIPS
//! expansions depend only on operand shapes, never on label distances) and
//! recording labels.  The second resolves expressions against the finished
//! symbol table and applies fixups.

use std::collections::{HashMap, HashSet};

use crate::target::{Endian, Xlen};
use crate::{AsmConfig, AsmError, AsmOutput, MAX_SECTION_SIZE, Section, Symbol};

use super::ast::{
    BinaryOp, Directive, Expr, FpMode, Instruction, Label, RelocKind, SetOption, Statement,
    StatementKind, UnaryOp,
};
use super::{MipsArch, MipsTarget};

/// Source location of a statement; `order` is the statement index.
#[derive(Debug, Clone, Copy)]
pub struct Loc {
    pub line: usize,
    pub col: usize,
    pub order: usize,
}

impl Loc {
    pub fn err(&self, message: impl Into<String>) -> AsmError {
        AsmError::at(self.line, self.col, message)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixKind {
    Lo16,
    Hi16,
    Higher16,
    Highest16,
    /// 16-bit PC-relative word offset (conditional branches).
    Branch16,
    /// 26-bit absolute word index (`j`/`jal`).
    Jump26,
    /// R6 21-bit PC-relative word offset.
    Pc21,
    /// R6 26-bit PC-relative word offset.
    Pc26,
    /// R6 19-bit PC-relative word offset (`addiupc`, `lwpc`).
    Pc19,
    /// R6 18-bit PC-relative doubleword offset (`ldpc`).
    Pc18,
    /// microMIPS PC-relative branch: `width` bits at `shift` counting units of `1 << unit`
    /// bytes from the end of the instruction (`adj` bytes after its address).
    Micro {
        shift: u8,
        width: u8,
        unit: u8,
        adj: u8,
        /// Round a misaligned offset down instead of rejecting it (LLVM does for some R6 branches).
        floor: bool,
    },
    /// microMIPS 26-bit absolute jump to a halfword within a 128 MiB region.
    MicroJump,
}

impl FixKind {
    /// Whether the fixup's target is a code address, whose microMIPS mode bit is dropped.
    fn is_code_target(self) -> bool {
        matches!(
            self,
            FixKind::Branch16
                | FixKind::Jump26
                | FixKind::Pc21
                | FixKind::Pc26
                | FixKind::Micro { .. }
                | FixKind::MicroJump
        )
    }
}

#[derive(Debug, Clone)]
pub struct Fix {
    pub kind: FixKind,
    pub expr: Expr,
}

#[derive(Debug)]
enum Item {
    Insn {
        word: u32,
        /// Bytes: 4, or 2 for a 16-bit microMIPS instruction.
        size: u8,
        /// A microMIPS 32-bit instruction is stored as two halfwords.
        micro: bool,
        fix: Option<Fix>,
        loc: Loc,
    },
    Data {
        size: u8,
        expr: Expr,
        loc: Loc,
    },
    Bytes(Vec<u8>),
}

#[derive(Debug)]
struct Sec {
    name: String,
    base: u64,
    size: u64,
    items: Vec<Item>,
}

/// Assembler options changed by `.set`.
#[derive(Debug, Clone, Copy)]
pub struct Opts {
    pub arch: MipsArch,
    pub fp: FpMode,
    /// Enabled extensions.
    pub ext: super::MipsExt,
    /// `.set micromips` is in effect: labels defined before microMIPS code are marked as
    /// microMIPS code (LLVM does not do that for `-mattr=+micromips` alone).
    pub micro_labels: bool,
    pub reorder: bool,
    pub macros: bool,
    /// The register macros may use as a temporary (`$at` by default).
    pub at: Option<u8>,
}

pub struct Asm<'a> {
    pub target: MipsTarget,
    config: &'a AsmConfig,
    pub opts: Opts,
    /// Operands of the current source instruction written as `$N` (see `Instruction`).
    pub numeric: u32,
    stack: Vec<Opts>,
    sections: Vec<Sec>,
    cur: usize,
    labels: HashMap<String, u64>,
    label_order: Vec<(String, usize, u64)>,
    /// Labels defined in microMIPS mode: used as values they carry the ISA bit.
    micro_labels: HashSet<String>,
    /// Labels defined since the last instruction or data: an instruction in microMIPS mode
    /// right after them marks them as microMIPS labels, data does not.
    pending_labels: Vec<String>,
    aligning: bool,
    /// The compare-and-branch macros fill microMIPS delay slots with a 32-bit `nop`.
    pub long_delay_nop: bool,
    local_labels: HashMap<u32, Vec<(usize, u64)>>,
    pub equs: HashMap<String, Expr>,
    /// First definition of each symbol: forward references resolve to it.
    equ_first: HashMap<String, Expr>,
    globals: HashSet<String>,
    pub loc: Loc,
    /// A conditional compact branch was just assembled in `.set reorder` mode
    /// (Release 6): a following branch or jump needs a `nop` in between.
    pub forbidden_slot: bool,
}

/// A symbol lookup performed while evaluating an expression.
pub enum Sym<'s> {
    Name(&'s str),
    Local { number: u32, forward: bool },
    Dot,
}

const MAX_EQU_DEPTH: usize = 64;

/// Evaluate `expr`; the resolver supplies symbol values (`None` when a symbol
/// has no value yet).  Returns `Ok(None)` when any symbol is unresolved.
pub fn eval_expr(
    expr: &Expr,
    resolve: &mut dyn FnMut(Sym) -> Result<Option<i128>, String>,
) -> Result<Option<i128>, String> {
    // Like LLVM, arithmetic wraps at 64 bits (`>>` is logical); literals in
    // `2^63..2^64` are the corresponding negative numbers.
    Ok(eval_raw(expr, resolve)?.map(wrap64))
}

fn wrap64(v: i128) -> i128 {
    i128::from(v as i64)
}

fn eval_raw(
    expr: &Expr,
    resolve: &mut dyn FnMut(Sym) -> Result<Option<i128>, String>,
) -> Result<Option<i128>, String> {
    Ok(Some(match expr {
        Expr::Const(v) => {
            if !(i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(v) {
                return Err("integer literal does not fit in 64 bits".into());
            }
            wrap64(*v)
        }
        Expr::Float(_) => return Err("a floating-point value cannot be used here".into()),
        Expr::CurrentLocation => return resolve(Sym::Dot),
        Expr::Symbol(name) => return resolve(Sym::Name(name)),
        Expr::Local { number, forward } => {
            return resolve(Sym::Local {
                number: *number,
                forward: *forward,
            });
        }
        Expr::Unary { op, value } => {
            let Some(v) = eval_expr(value, resolve)? else {
                return Ok(None);
            };
            match op {
                UnaryOp::Plus => v,
                UnaryOp::Neg => v.wrapping_neg(),
                UnaryOp::Not => !v,
                UnaryOp::LogicalNot => (v == 0) as i128,
            }
        }
        Expr::Binary { op, lhs, rhs } => {
            let (Some(a), Some(b)) = (eval_expr(lhs, resolve)?, eval_expr(rhs, resolve)?) else {
                return Ok(None);
            };
            match op {
                BinaryOp::Add => a.wrapping_add(b),
                BinaryOp::Sub => a.wrapping_sub(b),
                BinaryOp::Mul => a.wrapping_mul(b),
                BinaryOp::Div | BinaryOp::Mod => {
                    if b == 0 {
                        return Err("division by zero".into());
                    }
                    if *op == BinaryOp::Div {
                        a.wrapping_div(b)
                    } else {
                        a.wrapping_rem(b)
                    }
                }
                BinaryOp::Shl | BinaryOp::Shr => {
                    let amount = u32::try_from(b).ok().filter(|n| *n < 64);
                    match (op, amount) {
                        (BinaryOp::Shl, Some(n)) => i128::from((a as i64) << n),
                        (_, Some(n)) => i128::from(((a as i64 as u64) >> n) as i64),
                        (_, None) => 0,
                    }
                }
                BinaryOp::And => a & b,
                BinaryOp::Or => a | b,
                BinaryOp::OrNot => a | !b,
                BinaryOp::Xor => a ^ b,
                BinaryOp::Eq => -((a == b) as i128),
                BinaryOp::Ne => -((a != b) as i128),
                BinaryOp::Lt => -((a < b) as i128),
                BinaryOp::Gt => -((a > b) as i128),
                BinaryOp::Le => -((a <= b) as i128),
                BinaryOp::Ge => -((a >= b) as i128),
                BinaryOp::LogicalAnd => (a != 0 && b != 0) as i128,
                BinaryOp::LogicalOr => (a != 0 || b != 0) as i128,
            }
        }
        Expr::Reloc { kind, value } => {
            let Some(v) = eval_expr(value, resolve)? else {
                return Ok(None);
            };
            reloc_value(*kind, v)
        }
    }))
}

/// The value of `%hi`/`%lo`/`%higher`/`%highest` applied to `v`.
pub fn reloc_value(kind: RelocKind, v: i128) -> i128 {
    match kind {
        RelocKind::Hi => ((v + 0x8000) >> 16) & 0xffff,
        RelocKind::Lo => (v & 0xffff) as u16 as i16 as i128,
        RelocKind::Higher => ((v + 0x8000_8000) >> 32) & 0xffff,
        RelocKind::Highest => ((v + 0x8000_8000_8000) >> 48) & 0xffff,
    }
}

impl<'a> Asm<'a> {
    fn new(target: MipsTarget, config: &'a AsmConfig) -> Result<Self, AsmError> {
        let mut asm = Asm {
            target,
            config,
            numeric: !0,
            opts: Opts {
                arch: target.arch,
                fp: target.fp,
                ext: target.ext,
                micro_labels: false,
                reorder: true,
                macros: true,
                at: Some(1),
            },
            stack: Vec::new(),
            sections: Vec::new(),
            cur: 0,
            labels: HashMap::new(),
            label_order: Vec::new(),
            micro_labels: HashSet::new(),
            pending_labels: Vec::new(),
            aligning: false,
            long_delay_nop: false,
            local_labels: HashMap::new(),
            equs: HashMap::new(),
            equ_first: HashMap::new(),
            globals: HashSet::new(),
            loc: Loc {
                line: 0,
                col: 0,
                order: 0,
            },
            forbidden_slot: false,
        };
        asm.switch_section(".text")?;
        Ok(asm)
    }

    pub fn err<T>(&self, message: impl Into<String>) -> Result<T, AsmError> {
        Err(self.loc.err(message))
    }

    pub fn is_64bit_gpr(&self) -> bool {
        self.opts.arch.is_64bit()
    }

    fn max_address(&self) -> u64 {
        match self.target.xlen {
            Xlen::X32 => u32::MAX as u64,
            Xlen::X64 => u64::MAX,
        }
    }

    fn switch_section(&mut self, name: &str) -> Result<(), AsmError> {
        if let Some(index) = self.sections.iter().position(|s| s.name == name) {
            self.cur = index;
            return Ok(());
        }
        let base = if name == ".text" {
            self.config.base_address
        } else if let Some(base) = self.config.section_bases.get(name) {
            *base
        } else {
            return self.err(format!(
                "section `{name}` requires a configured base address; \
                 use `AsmConfig::with_section_base`"
            ));
        };
        if base > self.max_address() {
            return self.err(format!(
                "section `{name}` base {base:#x} exceeds the address space"
            ));
        }
        self.sections.push(Sec {
            name: name.to_string(),
            base,
            size: 0,
            items: Vec::new(),
        });
        self.cur = self.sections.len() - 1;
        Ok(())
    }

    /// Address of the next byte in the current section.
    pub fn here(&self) -> u64 {
        let section = &self.sections[self.cur];
        section.base.wrapping_add(section.size)
    }

    fn grow(&mut self, amount: u64) -> Result<(), AsmError> {
        let section = &mut self.sections[self.cur];
        let size = section.size.saturating_add(amount);
        if size > MAX_SECTION_SIZE {
            return Err(self.loc.err(format!(
                "section `{}` exceeds the maximum size",
                section.name
            )));
        }
        section.size = size;
        Ok(())
    }

    fn push_item(&mut self, item: Item, size: u64) -> Result<(), AsmError> {
        match item {
            Item::Insn { micro, .. } => {
                if micro && self.opts.micro_labels {
                    self.micro_labels.extend(self.pending_labels.drain(..));
                }
                self.pending_labels.clear();
            }
            // Alignment padding leaves the labels pending.
            Item::Bytes(_) if self.aligning => {}
            _ => {
                self.pending_labels.clear();
            }
        }
        self.grow(size)?;
        self.sections[self.cur].items.push(item);
        Ok(())
    }

    /// Emit one machine instruction word, optionally with a fixup.
    pub fn emit(&mut self, word: u32, fix: Option<Fix>) -> Result<(), AsmError> {
        self.emit_sized(word, 4, fix)
    }

    /// Emit an instruction of `size` bytes (2 only in microMIPS mode).
    pub fn emit_sized(&mut self, word: u32, size: u8, fix: Option<Fix>) -> Result<(), AsmError> {
        let loc = self.loc;
        let micro = self.is_micro();
        self.push_item(
            Item::Insn {
                word,
                size,
                micro,
                fix,
                loc,
            },
            u64::from(size),
        )
    }

    /// Whether instructions are currently assembled as microMIPS.
    pub fn is_micro(&self) -> bool {
        self.opts.ext.contains(super::MipsExt::MICROMIPS)
    }

    /// The delay-slot `nop` LLVM adds after branch `name` in `.set reorder` mode: microMIPS
    /// uses a 16-bit one after the branches that have a short delay slot.
    pub fn delay_nop(&mut self, name: &str) -> Result<(), AsmError> {
        if self.opts.reorder {
            self.nop_after(name)?;
        }
        Ok(())
    }

    /// A `nop` between the instructions of a macro (16-bit in microMIPS).
    pub fn nop_filler(&mut self) -> Result<(), AsmError> {
        if self.is_micro() {
            self.emit_sized(0x0c00, 2, None)
        } else {
            self.emit(0, None)
        }
    }

    /// The `nop` that fills the delay slot of branch `name` (16-bit after the branches of
    /// microMIPS that have a short delay slot, unless a macro asked for a full one).
    pub fn nop_after(&mut self, name: &str) -> Result<(), AsmError> {
        if self.is_micro()
            && !self.long_delay_nop
            && super::matcher::has_short_delay_slot(name, self.opts.arch)
        {
            self.emit_sized(0x0c00, 2, None)
        } else {
            self.emit(0, None)
        }
    }

    // -- expressions --------------------------------------------------------

    /// Replace symbols that have known `.equ`/`.set` values.
    fn pin_dot(&mut self, expr: Expr) -> Expr {
        match expr {
            Expr::CurrentLocation => {
                let name = format!(".Ldot{}", self.labels.len());
                let address = self.here();
                self.labels.insert(name.clone(), address);
                Expr::Symbol(name)
            }
            Expr::Unary { op, value } => Expr::Unary {
                op,
                value: Box::new(self.pin_dot(*value)),
            },
            Expr::Binary { op, lhs, rhs } => {
                let lhs = self.pin_dot(*lhs);
                let rhs = self.pin_dot(*rhs);
                Expr::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                }
            }
            Expr::Reloc { kind, value } => Expr::Reloc {
                kind,
                value: Box::new(self.pin_dot(*value)),
            },
            other => other,
        }
    }

    pub fn subst(&self, expr: &Expr) -> Expr {
        self.subst_depth(expr, 0)
    }

    fn subst_depth(&self, expr: &Expr, depth: usize) -> Expr {
        match expr {
            Expr::Symbol(name) if depth < MAX_EQU_DEPTH => match self.equs.get(name) {
                Some(value) => self.subst_depth(value, depth + 1),
                None => expr.clone(),
            },
            Expr::Unary { op, value } => Expr::Unary {
                op: *op,
                value: Box::new(self.subst_depth(value, depth)),
            },
            Expr::Binary { op, lhs, rhs } => Expr::Binary {
                op: *op,
                lhs: Box::new(self.subst_depth(lhs, depth)),
                rhs: Box::new(self.subst_depth(rhs, depth)),
            },
            Expr::Reloc { kind, value } => Expr::Reloc {
                kind: *kind,
                value: Box::new(self.subst_depth(value, depth)),
            },
            _ => expr.clone(),
        }
    }

    /// The value of `expr` if it is a constant at this point of the source
    /// (only literals and already-defined absolute symbols).
    pub fn const_value(&self, expr: &Expr) -> Result<Option<i128>, AsmError> {
        let substituted = self.subst(expr);
        if let Some(v) = eval_expr(&substituted, &mut |_| Ok(None)).map_err(|m| self.loc.err(m))? {
            return Ok(Some(v));
        }
        // Differences of labels (`. - start`) are constant even though the
        // labels are not: they do not change when every label moves.
        let evaluate = |shift: i128| {
            eval_expr(&substituted, &mut |symbol| {
                Ok(match symbol {
                    Sym::Name(name) => self.labels.get(name).map(|a| i128::from(*a) + shift),
                    Sym::Dot => Some(i128::from(self.here()) + shift),
                    Sym::Local { .. } => None,
                })
            })
        };
        let a = evaluate(0).map_err(|m| self.loc.err(m))?;
        let b = evaluate(0x1000).map_err(|m| self.loc.err(m))?;
        Ok(match (a, b) {
            (Some(a), Some(b)) if a == b => Some(a),
            _ => None,
        })
    }

    /// The section offset named by an `.org` operand: a constant, or an expression over the
    /// labels already defined (`.org start + 16`, `.org . + 8`), which counts from the start of
    /// the current section.
    fn org_offset(&self, expr: &Expr) -> Result<i128, AsmError> {
        let substituted = self.subst(expr);
        let foreign = std::cell::Cell::new(false);
        let evaluate = |shift: i128| {
            eval_expr(&substituted, &mut |symbol| {
                Ok(match symbol {
                    Sym::Name(name) => {
                        let in_section = self
                            .label_order
                            .iter()
                            .any(|(n, section, _)| n == name && *section == self.cur);
                        let known = self.labels.contains_key(name);
                        if known && !in_section {
                            foreign.set(true);
                        }
                        self.labels.get(name).map(|a| i128::from(*a) + shift)
                    }
                    Sym::Dot => Some(i128::from(self.here()) + shift),
                    Sym::Local { .. } => None,
                })
            })
        };
        let a = evaluate(0).map_err(|m| self.loc.err(m))?;
        let b = evaluate(0x1000).map_err(|m| self.loc.err(m))?;
        if foreign.get() {
            return self.err(".org offset refers to a label in another section");
        }
        match (a, b) {
            // No label involved.
            (Some(a), Some(b)) if a == b => Ok(a),
            // One label (or `.`) counted once: an address in this section.
            (Some(a), Some(b)) if b - a == 0x1000 => {
                Ok(a - i128::from(self.sections[self.cur].base))
            }
            _ => self.err("expected an absolute expression"),
        }
    }

    /// Constant value or an error naming `what`.
    pub fn require_const(&self, expr: &Expr, what: &str) -> Result<i128, AsmError> {
        match self.const_value(expr)? {
            Some(v) => Ok(v),
            None => self.err(format!("{what} must be an absolute constant")),
        }
    }

    // -- statements ----------------------------------------------------------

    fn statement(&mut self, statement: &Statement, order: usize) -> Result<(), AsmError> {
        self.loc = Loc {
            line: statement.line,
            col: statement.column,
            order,
        };
        match &statement.kind {
            StatementKind::Label(label) => self.define_label(label),
            StatementKind::Instruction(insn) => self.instruction(insn),
            StatementKind::Directive(directive) => self.directive(directive),
        }
    }

    fn define_label(&mut self, label: &Label) -> Result<(), AsmError> {
        let section = self.cur;
        let offset = self.sections[section].size;
        match label {
            Label::Named(name) => {
                if self.labels.contains_key(name) || self.equs.contains_key(name) {
                    return self.err(format!("symbol `{name}` is already defined"));
                }
                let address = self.here();
                self.labels.insert(name.clone(), address);
                self.pending_labels.push(name.clone());
                self.label_order.push((name.clone(), section, offset));
            }
            Label::Local(number) => {
                let entry = (self.loc.order, self.here());
                self.local_labels.entry(*number).or_default().push(entry);
            }
        }
        Ok(())
    }

    fn instruction(&mut self, insn: &Instruction) -> Result<(), AsmError> {
        let address = self.here();
        let (align, what) = if self.is_micro() {
            (2, "halfword")
        } else {
            (4, "word")
        };
        if !address.is_multiple_of(align) {
            // LLVM emits unaligned instructions without complaint, but they
            // can never run on MIPS.
            return self.err(format!(
                "instruction at address {address:#x} is not {what} aligned"
            ));
        }
        self.numeric = insn.numeric;
        let result = self.assemble_instruction(&insn.mnemonic, &insn.operands);
        self.numeric = !0;
        result
    }

    fn directive(&mut self, directive: &Directive) -> Result<(), AsmError> {
        match directive {
            Directive::Rept(_) | Directive::Endr => {}
            Directive::Section(name) => self.switch_section(name)?,
            Directive::Global(names) => self.globals.extend(names.iter().cloned()),
            Directive::Ignored => {}
            Directive::Equ { name, value } => {
                if self.labels.contains_key(name) {
                    return self.err(format!("symbol `{name}` is already defined"));
                }
                // A `.` in the value means the position of the directive, not
                // of wherever the symbol is used later: pin it to a hidden label.
                let value = self.pin_dot(self.subst(value));
                self.equ_first
                    .entry(name.clone())
                    .or_insert_with(|| value.clone());
                self.equs.insert(name.clone(), value);
            }
            Directive::Set(option) => self.set_option(option)?,
            Directive::Align { power, fill, max } => {
                let power = self.require_const(power, ".align power")?;
                let power = u32::try_from(power)
                    .ok()
                    .filter(|p| *p < 32)
                    .ok_or_else(|| self.loc.err(".align power must be in 0..31"))?;
                self.align(1u64 << power, fill.as_ref(), max.as_ref())?;
            }
            Directive::Balign {
                alignment,
                fill,
                max,
            } => {
                let value = self.require_const(alignment, ".balign alignment")?;
                let value = u64::try_from(value)
                    .ok()
                    .filter(|a| a.is_power_of_two() && *a <= 1 << 31)
                    .ok_or_else(|| self.loc.err(".balign alignment must be a power of two"))?;
                self.align(value, fill.as_ref(), max.as_ref())?;
            }
            Directive::Byte(values) => self.data(values, 1)?,
            Directive::Short(values) => self.data(values, 2)?,
            Directive::Word(values) => self.data(values, 4)?,
            Directive::Dword(values) => self.data(values, 8)?,
            Directive::Float(values) => self.float_data(values, false)?,
            Directive::Double(values) => self.float_data(values, true)?,
            Directive::Space { size, fill } => {
                let size = self.require_const(size, ".space size")?;
                let fill = match fill {
                    Some(fill) => self.require_const(fill, ".space fill")? as u8,
                    None => 0,
                };
                let size = u64::try_from(size)
                    .ok()
                    .filter(|s| *s <= MAX_SECTION_SIZE)
                    .ok_or_else(|| self.loc.err(".space size is out of range"))?;
                // Like LLVM, fill fragments leave pending labels alone.
                self.grow(size)?;
                self.sections[self.cur]
                    .items
                    .push(Item::Bytes(vec![fill; size as usize]));
            }
            Directive::Org { offset, fill } => {
                let target = self.org_offset(offset)?;
                let fill = match fill {
                    Some(fill) => self.require_const(fill, ".org fill")? as u8,
                    None => 0,
                };
                let current = self.sections[self.cur].size;
                let target = u64::try_from(target)
                    .ok()
                    .filter(|t| *t >= current)
                    .ok_or_else(|| self.loc.err(format!("invalid .org offset `{target}`")))?;
                if target > MAX_SECTION_SIZE {
                    return self.err(".org offset is out of range");
                }
                let padding = target - current;
                if padding > 0 {
                    self.grow(padding)?;
                    self.sections[self.cur]
                        .items
                        .push(Item::Bytes(vec![fill; padding as usize]));
                }
            }
            Directive::Fill { count, size, value } => {
                let count = self.require_const(count, ".fill count")?;
                let size = match size {
                    Some(size) => self.require_const(size, ".fill size")?,
                    None => 1,
                };
                let value = match value {
                    Some(value) => self.require_const(value, ".fill value")?,
                    None => 0,
                };
                let size = usize::try_from(size)
                    .ok()
                    .filter(|s| (1..=8).contains(s))
                    .ok_or_else(|| self.loc.err(".fill size must be 1..8"))?;
                let count = u64::try_from(count)
                    .ok()
                    .filter(|c| c.saturating_mul(size as u64) <= MAX_SECTION_SIZE)
                    .ok_or_else(|| self.loc.err(".fill count is out of range"))?;
                let bytes = self.int_bytes(value as u64, 8);
                let unit: Vec<u8> = match self.target.endian {
                    Endian::Little => bytes[..size].to_vec(),
                    Endian::Big => bytes[8 - size..].to_vec(),
                };
                self.grow(count * size as u64)?;
                let mut data = Vec::with_capacity(count as usize * size);
                for _ in 0..count {
                    data.extend_from_slice(&unit);
                }
                self.sections[self.cur].items.push(Item::Bytes(data));
            }
            Directive::Ascii(strings) | Directive::Asciz(strings) => {
                let terminate = matches!(directive, Directive::Asciz(_));
                for string in strings {
                    let mut bytes = string.clone();
                    if terminate {
                        bytes.push(0);
                    }
                    let len = bytes.len() as u64;
                    // Strings leave pending labels alone, like in LLVM.
                    let keep = self.pending_labels.clone();
                    self.push_item(Item::Bytes(bytes), len)?;
                    self.pending_labels = keep;
                }
            }
            Directive::Insn => {
                // `.insn` marks the labels before it as code, so they carry the ISA mode bit.
                if self.opts.micro_labels {
                    self.micro_labels.extend(self.pending_labels.drain(..));
                }
                self.pending_labels.clear();
            }
        }
        Ok(())
    }

    fn int_bytes(&self, value: u64, size: usize) -> Vec<u8> {
        let le = value.to_le_bytes();
        match self.target.endian {
            Endian::Little => le[..size].to_vec(),
            Endian::Big => le[..size].iter().rev().copied().collect(),
        }
    }

    fn align(
        &mut self,
        alignment: u64,
        fill: Option<&Expr>,
        max: Option<&Expr>,
    ) -> Result<(), AsmError> {
        let fill = match fill {
            Some(fill) => self.require_const(fill, ".align fill")? as u8,
            None => 0,
        };
        let offset = self.sections[self.cur].size;
        let padding = offset.next_multiple_of(alignment) - offset;
        if let Some(max) = max {
            let max = self.require_const(max, ".align maximum skip")?;
            if i128::from(padding) > max {
                return Ok(());
            }
        }
        if padding > 0 {
            self.aligning = true;
            let result = self.push_item(Item::Bytes(vec![fill; padding as usize]), padding);
            self.aligning = false;
            result?;
        }
        Ok(())
    }

    fn data(&mut self, values: &[Expr], size: u8) -> Result<(), AsmError> {
        for value in values {
            let expr = self.subst(value);
            if contains_reloc(&expr) {
                return self.err("relocation operators are not supported in data directives");
            }
            let loc = self.loc;
            self.push_item(Item::Data { size, expr, loc }, size as u64)?;
        }
        Ok(())
    }

    fn float_data(&mut self, values: &[Expr], double: bool) -> Result<(), AsmError> {
        for value in values {
            let Some(number) = self.float_value(value)? else {
                return self.err("floating-point directive needs a constant");
            };
            let (bits, size) = if double {
                (number.to_bits(), 8)
            } else {
                ((number as f32).to_bits() as u64, 4)
            };
            let bytes = self.int_bytes(bits, size);
            self.push_item(Item::Bytes(bytes), size as u64)?;
        }
        Ok(())
    }

    fn set_option(&mut self, option: &SetOption) -> Result<(), AsmError> {
        match option {
            SetOption::Reorder(on) => self.opts.reorder = *on,
            SetOption::Macro(on) => {
                if !*on && self.opts.reorder {
                    return self.err("`noreorder' must be set before `nomacro'");
                }
                self.opts.macros = *on;
            }
            SetOption::At(reg) => self.opts.at = *reg,
            SetOption::ResetArch => {
                self.opts.arch = self.target.arch;
                self.opts.fp = self.target.fp;
                self.opts.ext = self.target.ext;
            }
            SetOption::Arch(arch) => {
                if self.target.xlen == Xlen::X64 && !arch.is_64bit() {
                    return self.err("the N64 ABI cannot switch to a 32-bit instruction set");
                }
                self.opts.arch = *arch;
                self.opts.fp = match arch {
                    a if a.is_64bit() || a.is_r6() => FpMode::Fp64,
                    _ => self.opts.fp,
                };
                // Selecting a revision drops the Octeon instructions, like in LLVM.
                self.opts.ext = self
                    .opts
                    .ext
                    .without(super::MipsExt::CNMIPS.with(super::MipsExt::CNMIPSP));
            }
            SetOption::Octeon { plus } => {
                self.opts.arch = MipsArch::Mips64r2;
                self.opts.fp = FpMode::Fp64;
                let cn = super::MipsExt::CNMIPS;
                let all = cn.with(super::MipsExt::CNMIPSP);
                self.opts.ext = self
                    .opts
                    .ext
                    .without(all)
                    .with(if *plus { all } else { cn });
            }
            SetOption::Fp(mode) => {
                if self.target.xlen == Xlen::X64 && *mode != FpMode::Fp64 {
                    return self.err("the N64 ABI requires 64-bit floating-point registers");
                }
                self.opts.fp = *mode
            }
            SetOption::Ext { on, ext } => {
                if ext.contains(super::MipsExt::MICROMIPS) {
                    if *on && self.target.xlen == Xlen::X64 {
                        return self.err("microMIPS 64-bit is not supported");
                    }
                    self.opts.micro_labels = *on;
                }
                self.opts.ext = if *on {
                    self.opts.ext.with(*ext)
                } else {
                    self.opts.ext.without(*ext)
                };
            }
            SetOption::Push => self.stack.push(self.opts),
            SetOption::Pop => match self.stack.pop() {
                Some(opts) => self.opts = opts,
                None => return self.err("`.set pop` without a matching `.set push`"),
            },
            SetOption::Ignored => {}
        }
        Ok(())
    }

    // -- second pass ----------------------------------------------------------

    fn resolve_local(&self, number: u32, forward: bool, order: usize) -> Result<i128, String> {
        let entries = self.local_labels.get(&number).ok_or_else(|| {
            format!(
                "undefined local label `{number}{}`",
                if forward { "f" } else { "b" }
            )
        })?;
        let found = if forward {
            entries.iter().find(|(o, _)| *o > order)
        } else {
            entries.iter().rev().find(|(o, _)| *o < order)
        };
        found.map(|(_, address)| *address as i128).ok_or_else(|| {
            format!(
                "undefined local label `{number}{}`",
                if forward { "f" } else { "b" }
            )
        })
    }

    /// Evaluate with the final symbol table; `pc` is the value of `.`.
    pub fn eval_final(&self, expr: &Expr, loc: &Loc, pc: u64) -> Result<i128, AsmError> {
        self.eval_isa(expr, loc, pc, true)
    }

    /// Like `eval_final`; `isa` says whether labels defined in microMIPS mode carry the
    /// mode bit (they do as values, but not as branch and jump targets).
    fn eval_isa(&self, expr: &Expr, loc: &Loc, pc: u64, isa: bool) -> Result<i128, AsmError> {
        let folded;
        let expr = if isa && !self.micro_labels.is_empty() {
            folded = self.fold_label_differences(expr, loc, pc);
            &folded
        } else {
            expr
        };
        let mut resolve = |sym: Sym| -> Result<Option<i128>, String> {
            match sym {
                Sym::Dot => Ok(Some(pc as i128)),
                Sym::Local { number, forward } => {
                    self.resolve_local(number, forward, loc.order).map(Some)
                }
                Sym::Name(name) => self.resolve_name(name, 0, isa).map(Some),
            }
        };
        match eval_expr(expr, &mut resolve) {
            Ok(Some(v)) => Ok(v),
            Ok(None) => Err(loc.err("expression could not be evaluated")),
            Err(message) => Err(loc.err(message)),
        }
    }

    /// Replace each difference of two label expressions by its value without the ISA bit: like
    /// LLVM, `.word micro_label - base_label` is plain distance (the mode bit only belongs to
    /// the address of a label).
    fn fold_label_differences(&self, expr: &Expr, loc: &Loc, pc: u64) -> Expr {
        fn has_label(expr: &Expr) -> bool {
            match expr {
                Expr::Symbol(_) | Expr::Local { .. } | Expr::CurrentLocation => true,
                Expr::Unary { value, .. } | Expr::Reloc { value, .. } => has_label(value),
                Expr::Binary { lhs, rhs, .. } => has_label(lhs) || has_label(rhs),
                _ => false,
            }
        }
        match expr {
            Expr::Binary {
                op: BinaryOp::Sub,
                lhs,
                rhs,
            } if has_label(lhs) && has_label(rhs) => {
                match (
                    self.eval_isa(lhs, loc, pc, false),
                    self.eval_isa(rhs, loc, pc, false),
                ) {
                    (Ok(l), Ok(r)) => Expr::Const(l - r),
                    _ => expr.clone(),
                }
            }
            Expr::Binary { op, lhs, rhs } => Expr::Binary {
                op: *op,
                lhs: Box::new(self.fold_label_differences(lhs, loc, pc)),
                rhs: Box::new(self.fold_label_differences(rhs, loc, pc)),
            },
            Expr::Unary { op, value } => Expr::Unary {
                op: *op,
                value: Box::new(self.fold_label_differences(value, loc, pc)),
            },
            Expr::Reloc { kind, value } => Expr::Reloc {
                kind: *kind,
                value: Box::new(self.fold_label_differences(value, loc, pc)),
            },
            _ => expr.clone(),
        }
    }

    fn resolve_name(&self, name: &str, depth: usize, isa: bool) -> Result<i128, String> {
        if let Some(address) = self.labels.get(name) {
            let bit = u64::from(isa && self.micro_labels.contains(name));
            return Ok((*address | bit) as i128);
        }
        if let Some(value) = self.equ_first.get(name) {
            if depth > MAX_EQU_DEPTH {
                return Err(format!("symbol `{name}` is defined recursively"));
            }
            let mut resolve = |sym: Sym| -> Result<Option<i128>, String> {
                match sym {
                    Sym::Name(inner) => self.resolve_name(inner, depth + 1, isa).map(Some),
                    _ => Err(format!("symbol `{name}` depends on a location")),
                }
            };
            return match eval_expr(value, &mut resolve)? {
                Some(v) => Ok(v),
                None => Err(format!("symbol `{name}` has no value")),
            };
        }
        Err(format!("undefined symbol `{name}`"))
    }

    fn finish(self) -> Result<AsmOutput, AsmError> {
        let big = self.target.endian == Endian::Big;
        let mut sections = Vec::new();
        for section in &self.sections {
            let end = section.base.checked_add(section.size);
            if end.is_none_or(|end| {
                end > self.max_address().saturating_add(1) && self.target.xlen == Xlen::X32
            }) {
                return Err(AsmError::new(
                    0,
                    format!("section `{}` extends past the address space", section.name),
                ));
            }
            let mut data = Vec::with_capacity(section.size as usize);
            for item in &section.items {
                let pc = section.base + data.len() as u64;
                match item {
                    Item::Bytes(bytes) => data.extend_from_slice(bytes),
                    Item::Data { size, expr, loc } => {
                        let value = self.eval_final(expr, loc, pc)?;
                        let bits = u32::from(*size) * 8;
                        let min = -(1i128 << (bits - 1));
                        let max = (1i128 << bits) - 1;
                        if !(min..=max).contains(&value) {
                            return Err(
                                loc.err(format!("value {value} does not fit in {size} byte(s)"))
                            );
                        }
                        let bytes = (value as u64).to_le_bytes();
                        let n = *size as usize;
                        if big {
                            data.extend(bytes[..n].iter().rev());
                        } else {
                            data.extend_from_slice(&bytes[..n]);
                        }
                    }
                    Item::Insn {
                        word,
                        size,
                        micro,
                        fix,
                        loc,
                    } => {
                        let word = match fix {
                            Some(fix) => self.apply_fix(*word, fix, loc, pc)?,
                            None => *word,
                        };
                        let half = |h: u16, data: &mut Vec<u8>| {
                            data.extend_from_slice(&if big {
                                h.to_be_bytes()
                            } else {
                                h.to_le_bytes()
                            })
                        };
                        if *size == 2 {
                            half(word as u16, &mut data);
                        } else if *micro {
                            half((word >> 16) as u16, &mut data);
                            half(word as u16, &mut data);
                        } else {
                            data.extend_from_slice(&if big {
                                word.to_be_bytes()
                            } else {
                                word.to_le_bytes()
                            });
                        }
                    }
                }
            }
            sections.push(Section {
                name: section.name.clone(),
                base_address: section.base,
                data,
            });
        }
        let symbols = self
            .label_order
            .iter()
            .map(|(name, section, offset)| Symbol {
                name: name.clone(),
                section_index: *section,
                offset: *offset,
                global: self.globals.contains(name),
            })
            .collect();
        Ok(AsmOutput { sections, symbols })
    }

    /// Whether `expr` refers to a label defined in microMIPS mode (`.` counts as a label of
    /// the mode flagged by `.set micromips`); `None` when it names no label.
    fn target_is_micro(&self, expr: &Expr) -> Option<bool> {
        match expr {
            Expr::CurrentLocation => Some(self.opts.micro_labels),
            Expr::Symbol(name) => self
                .labels
                .contains_key(name)
                .then(|| self.micro_labels.contains(name)),
            Expr::Unary { value, .. } | Expr::Reloc { value, .. } => self.target_is_micro(value),
            Expr::Binary { lhs, rhs, .. } => self
                .target_is_micro(lhs)
                .or_else(|| self.target_is_micro(rhs)),
            _ => None,
        }
    }

    /// A jump to a label of the other ISA mode: from microMIPS `jal` is rewritten as `jalx`
    /// (whose target counts words), `jalx` stays, other jumps cannot cross; base code jumps
    /// into microMIPS code unchanged.
    fn exchange_jump(
        &self,
        word: u32,
        value: i128,
        loc: &Loc,
        pc: u64,
        from_micro: bool,
        to_micro: bool,
    ) -> Result<u32, AsmError> {
        let (jal, jalx) = if from_micro {
            (0xf400_0000u32, 0xf000_0000u32)
        } else {
            (0x0c00_0000, 0x7400_0000)
        };
        if from_micro == to_micro {
            if word == jalx {
                return Ok(jalx | (((value >> 2) as u32) & 0x03ff_ffff));
            }
            let (unit, region_bits) = if from_micro { (1, 27) } else { (2, 28) };
            return self.plain_jump(word, value, loc, pc, unit, region_bits);
        }
        if !from_micro && to_micro && (word == jal || word == 0x0800_0000) {
            // Base code jumping into microMIPS code: the linker keeps the instruction.
            if value < 0 || value >> 28 != (pc as i128 + 4) >> 28 {
                return Err(loc.err("jump target is outside the 256 MiB region of the jump"));
            }
            return Ok(word | (((value >> 2) as u32) & 0x03ff_ffff));
        }
        if word != jal && word != jalx {
            return Err(loc.err("unsupported jump instruction between ISA modes"));
        }
        if value < 0 || value >> 28 != (pc as i128 + 4) >> 28 {
            return Err(loc.err("jump target is outside the 256 MiB region of the jump"));
        }
        // The linker does not check the alignment of a converted jump.
        Ok(jalx | (((value >> 2) as u32) & 0x03ff_ffff))
    }

    fn plain_jump(
        &self,
        word: u32,
        value: i128,
        loc: &Loc,
        pc: u64,
        unit: u32,
        region_bits: u32,
    ) -> Result<u32, AsmError> {
        if value % (1 << unit) != 0 {
            return Err(loc.err("jump target is not aligned"));
        }
        if value < 0 || value >> region_bits != (pc as i128 + 4) >> region_bits {
            return Err(loc.err("jump target is outside the region of the jump"));
        }
        Ok(word | (((value >> unit) as u32) & 0x03ff_ffff))
    }

    fn apply_fix(&self, word: u32, fix: &Fix, loc: &Loc, pc: u64) -> Result<u32, AsmError> {
        let value = self.eval_isa(&fix.expr, loc, pc, !fix.kind.is_code_target())?;
        let pc_rel = |align: i128, bits: u32| -> Result<u32, AsmError> {
            let delta = value - (pc as i128 + 4);
            if delta % align != 0 {
                return Err(loc.err(format!("branch target is not {align}-byte aligned")));
            }
            let units = delta / align;
            let limit = 1i128 << (bits - 1);
            if !(-limit..limit).contains(&units) {
                return Err(loc.err("branch target is out of range"));
            }
            Ok((units as u32) & ((1u32 << bits) - 1))
        };
        let field = match fix.kind {
            FixKind::Lo16 => reloc_value(RelocKind::Lo, value) as u32 & 0xffff,
            FixKind::Hi16 => reloc_value(RelocKind::Hi, value) as u32,
            FixKind::Higher16 => reloc_value(RelocKind::Higher, value) as u32,
            FixKind::Highest16 => reloc_value(RelocKind::Highest, value) as u32,
            FixKind::Micro {
                shift,
                width,
                unit,
                adj,
                floor,
            } => {
                let delta = value - (pc as i128 + i128::from(adj));
                let align = 1i128 << unit;
                if !floor && delta % align != 0 {
                    return Err(loc.err(format!("branch target is not {align}-byte aligned")));
                }
                let units = delta / align;
                let limit = 1i128 << (width - 1);
                if !(-limit..limit).contains(&units) {
                    return Err(loc.err("branch target is out of range"));
                }
                ((units as u32) & ((1u32 << width) - 1)) << shift
            }
            FixKind::MicroJump => {
                // A jump to code of the other ISA mode becomes `jalx`, which counts words.
                if let Some(micro_target) = self.target_is_micro(&fix.expr) {
                    return self.exchange_jump(word, value, loc, pc, true, micro_target);
                }
                if value % 2 != 0 {
                    return Err(loc.err("jump target is not halfword aligned"));
                }
                let region = |a: i128| a >> 27;
                if value < 0 || region(value) != region(pc as i128 + 4) {
                    return Err(loc.err("jump target is outside the 128 MiB region of the jump"));
                }
                ((value >> 1) as u32) & 0x03ff_ffff
            }
            FixKind::Branch16 => pc_rel(4, 16)?,
            FixKind::Pc21 => pc_rel(4, 21)?,
            FixKind::Pc26 => pc_rel(4, 26)?,
            FixKind::Jump26 => {
                if self.target_is_micro(&fix.expr) == Some(true) {
                    return self.exchange_jump(word, value, loc, pc, false, true);
                }
                if value % 4 != 0 {
                    return Err(loc.err("jump target is not word aligned"));
                }
                let region = |a: i128| a >> 28;
                if value < 0 || region(value) != region(pc as i128 + 4) {
                    return Err(loc.err("jump target is outside the 256 MiB region of the jump"));
                }
                ((value >> 2) as u32) & 0x03ff_ffff
            }
            // PC-relative loads count from the instruction itself.
            FixKind::Pc19 | FixKind::Pc18 => {
                // `ldpc` counts from the doubleword containing the instruction.
                let base = if fix.kind == FixKind::Pc18 {
                    (pc & !7) as i128
                } else {
                    pc as i128
                };
                let delta = value - base;
                let (align, bits) = if fix.kind == FixKind::Pc19 {
                    (4, 19)
                } else {
                    (8, 18)
                };
                if delta % align != 0 {
                    return Err(loc.err(format!("target is not {align}-byte aligned")));
                }
                let units = delta / align;
                let limit = 1i128 << (bits - 1);
                if !(-limit..limit).contains(&units) {
                    return Err(loc.err("PC-relative target is out of range"));
                }
                (units as u32) & ((1u32 << bits) - 1)
            }
        };
        Ok(word | field)
    }
}

pub fn assemble(
    statements: &[Statement],
    target: MipsTarget,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    let mut asm = Asm::new(target, config)?;
    let statements = expand_rept(statements)?;
    for (order, statement) in statements.iter().enumerate() {
        asm.statement(statement, order)?;
    }
    if asm.forbidden_slot {
        asm.forbidden_slot = false;
        asm.emit(0, None)?;
    }
    asm.finish()
}

/// The most statements a `.rept` expansion may produce.
const MAX_EXPANDED_STATEMENTS: usize = 1 << 20;

/// Expand `.rept`/`.endr` blocks (which may nest); counts must be literal.
fn expand_rept(statements: &[Statement]) -> Result<Vec<Statement>, AsmError> {
    fn block(
        statements: &[Statement],
        pos: &mut usize,
        out: &mut Vec<Statement>,
        nested: bool,
    ) -> Result<(), AsmError> {
        while *pos < statements.len() {
            let statement = &statements[*pos];
            *pos += 1;
            match &statement.kind {
                StatementKind::Directive(Directive::Rept(count)) => {
                    let fail =
                        |message: &str| AsmError::at(statement.line, statement.column, message);
                    let count = eval_expr(count, &mut |_| Ok(None))
                        .map_err(|e| fail(&e))?
                        .ok_or_else(|| fail("`.rept` needs a constant count"))?;
                    if count < 0 {
                        return Err(fail("`.rept` count is negative"));
                    }
                    let mut body = Vec::new();
                    block(statements, pos, &mut body, true)?;
                    for _ in 0..count {
                        if out.len() + body.len() > MAX_EXPANDED_STATEMENTS {
                            return Err(fail("`.rept` expansion is too large"));
                        }
                        out.extend(body.iter().cloned());
                    }
                }
                StatementKind::Directive(Directive::Endr) => {
                    if nested {
                        return Ok(());
                    }
                    return Err(AsmError::at(
                        statement.line,
                        statement.column,
                        "`.endr` without `.rept`",
                    ));
                }
                _ => out.push(statement.clone()),
            }
        }
        if nested {
            let line = statements.last().map_or(0, |s| s.line);
            return Err(AsmError::new(line, "`.rept` without `.endr`"));
        }
        Ok(())
    }
    let mut out = Vec::new();
    let mut pos = 0;
    block(statements, &mut pos, &mut out, false)?;
    Ok(out)
}

pub fn contains_reloc(expr: &Expr) -> bool {
    match expr {
        Expr::Reloc { .. } => true,
        Expr::Unary { value, .. } => contains_reloc(value),
        Expr::Binary { lhs, rhs, .. } => contains_reloc(lhs) || contains_reloc(rhs),
        _ => false,
    }
}

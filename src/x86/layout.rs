//! Sections, symbols, relaxation and output generation.

use std::cell::Cell;
use std::collections::HashMap;

use super::ast::*;
use super::encode::{self, Ctx, EncErr, Env};
use super::features::X86Features;
use crate::{AsmConfig, AsmError, AsmOutput, MAX_SECTION_SIZE, Section, Symbol};

type Result<T> = std::result::Result<T, AsmError>;

enum ItemKind {
    Instr {
        instr: Instr,
        long: bool,
        wide: bool,
        relaxable: bool,
    },
    Label(usize),
    Dir(Directive),
}

struct Item {
    kind: ItemKind,
    line: usize,
    col: usize,
    /// Position of the statement in source order.
    seq: usize,
    size: u64,
    offset: u64,
}

struct SectionData {
    name: String,
    code: bool,
    items: Vec<Item>,
    size: u64,
}

struct Label {
    name: String,
    section: usize,
    offset: Cell<u64>,
    /// Offset as of the last visit by the layout (without relaxation growth).
    visit: Cell<u64>,
    global: bool,
    local: bool,
}

struct EquDef {
    expr: Expr,
    seq: usize,
}

struct Symbols {
    labels: Vec<Label>,
    by_name: HashMap<String, usize>,
    equs: HashMap<String, Vec<EquDef>>,
    /// Numeric labels: number -> (seq, label id).
    locals: HashMap<u32, Vec<(usize, usize)>>,
}

struct LayoutEnv<'a> {
    syms: &'a Symbols,
    bases: &'a [u64],
    strict: bool,
    seq: Cell<usize>,
    section: Cell<usize>,
    addr: Cell<u64>,
    nodelta: Cell<bool>,
}

impl LayoutEnv<'_> {
    fn label_addr(&self, id: usize) -> i128 {
        let l = &self.syms.labels[id];
        let off = if self.nodelta.get() {
            l.visit.get()
        } else {
            l.offset.get()
        };
        self.bases[l.section] as i128 + off as i128
    }

    fn equ_for(&self, name: &str) -> Option<&Expr> {
        let defs = self.syms.equs.get(name)?;
        let seq = self.seq.get();
        defs.iter()
            .rev()
            .find(|d| d.seq < seq)
            .or_else(|| defs.first())
            .map(|d| &d.expr)
    }

    fn local(&self, n: u32, fwd: bool) -> Option<usize> {
        let list = self.syms.locals.get(&n)?;
        let seq = self.seq.get();
        if fwd {
            list.iter().find(|(s, _)| *s > seq).map(|(_, id)| *id)
        } else {
            list.iter().rev().find(|(s, _)| *s < seq).map(|(_, id)| *id)
        }
    }

    fn eval_depth(&self, e: &Expr, depth: u32) -> std::result::Result<i128, String> {
        if depth > 64 {
            return Err("symbol definition is circular".into());
        }
        Ok(match e {
            Expr::Num(n) => *n,
            Expr::Dot => self.addr.get() as i128,
            Expr::Sym(name) => {
                if let Some(eq) = self.equ_for(name) {
                    self.eval_depth(eq, depth + 1)?
                } else if let Some(&id) = self.syms.by_name.get(name) {
                    self.label_addr(id)
                } else if self.strict {
                    return Err(format!("undefined symbol `{name}`"));
                } else {
                    0
                }
            }
            Expr::Local(n, fwd) => match self.local(*n, *fwd) {
                Some(id) => self.label_addr(id),
                None if self.strict => {
                    return Err(format!(
                        "undefined local label `{n}{}`",
                        if *fwd { 'f' } else { 'b' }
                    ));
                }
                None => 0,
            },
            Expr::Neg(a) => (self.eval_depth(a, depth)? as i64).wrapping_neg() as i128,
            Expr::Not(a) => !(self.eval_depth(a, depth)? as i64) as i128,
            Expr::LNot(a) => (self.eval_depth(a, depth)? == 0) as i128,
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.eval_depth(a, depth)?, self.eval_depth(b, depth)?);
                match bin_op(*op, x, y) {
                    Some(v) => v,
                    None => {
                        if matches!(op, BinOp::Div | BinOp::Mod) && y == 0 {
                            return Err("division by zero".into());
                        }
                        return Err("expression is out of range".into());
                    }
                }
            }
        })
    }

    /// Value of an expression made only of numbers and absolute `.equ` symbols.
    fn parse_val(&self, e: &Expr, depth: u32) -> Option<i128> {
        if depth > 64 {
            return None;
        }
        Some(match e {
            Expr::Num(n) => *n,
            Expr::Dot | Expr::Local(..) => return None,
            Expr::Sym(name) => {
                let defs = self.syms.equs.get(name)?;
                if defs.iter().all(|d| d.seq >= self.seq.get()) {
                    return None;
                }
                self.parse_val(self.equ_for(name)?, depth + 1)?
            }
            Expr::Neg(a) => (self.parse_val(a, depth)? as i64).wrapping_neg() as i128,
            Expr::Not(a) => !(self.parse_val(a, depth)? as i64) as i128,
            Expr::LNot(a) => (self.parse_val(a, depth)? == 0) as i128,
            Expr::Bin(op, a, b) => {
                bin_op(*op, self.parse_val(a, depth)?, self.parse_val(b, depth)?)?
            }
        })
    }

    /// Section coefficients of an expression: it is absolute when they all cancel.
    fn coefficients(
        &self,
        e: &Expr,
        sign: i128,
        out: &mut HashMap<usize, i128>,
        depth: u32,
    ) -> bool {
        if depth > 64 {
            return false;
        }
        match e {
            Expr::Num(_) => true,
            Expr::Dot => {
                *out.entry(self.section.get()).or_default() += sign;
                true
            }
            Expr::Sym(name) => {
                if let Some(eq) = self.equ_for(name) {
                    self.coefficients(eq, sign, out, depth + 1)
                } else if let Some(&id) = self.syms.by_name.get(name) {
                    *out.entry(self.syms.labels[id].section).or_default() += sign;
                    true
                } else {
                    true
                }
            }
            Expr::Local(n, fwd) => {
                if let Some(id) = self.local(*n, *fwd) {
                    *out.entry(self.syms.labels[id].section).or_default() += sign;
                }
                true
            }
            Expr::Neg(a) => self.coefficients(a, -sign, out, depth),
            Expr::Bin(BinOp::Add, a, b) => {
                self.coefficients(a, sign, out, depth) && self.coefficients(b, sign, out, depth)
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                self.coefficients(a, sign, out, depth) && self.coefficients(b, -sign, out, depth)
            }
            other => {
                // Any other operator needs absolute operands.
                let mut tmp = HashMap::new();
                let mut ok = true;
                match other {
                    Expr::Not(a) | Expr::LNot(a) => ok = self.coefficients(a, 1, &mut tmp, depth),
                    Expr::Bin(_, a, b) => {
                        ok = self.coefficients(a, 1, &mut tmp, depth)
                            && self.coefficients(b, 1, &mut tmp, depth)
                    }
                    _ => {}
                }
                ok && tmp.values().all(|c| *c == 0)
            }
        }
    }

    fn symbols_in_section(&self, e: &Expr, depth: u32) -> bool {
        if depth > 64 {
            return false;
        }
        let cur = self.section.get();
        match e {
            Expr::Num(_) => true,
            Expr::Dot => true,
            Expr::Sym(name) => {
                if let Some(eq) = self.equ_for(name) {
                    self.symbols_in_section(eq, depth + 1)
                } else if let Some(&id) = self.syms.by_name.get(name) {
                    self.syms.labels[id].section == cur
                } else {
                    false
                }
            }
            Expr::Local(n, fwd) => self
                .local(*n, *fwd)
                .is_some_and(|id| self.syms.labels[id].section == cur),
            Expr::Neg(a) | Expr::Not(a) | Expr::LNot(a) => self.symbols_in_section(a, depth),
            Expr::Bin(_, a, b) => {
                self.symbols_in_section(a, depth) && self.symbols_in_section(b, depth)
            }
        }
    }
}

impl Env for LayoutEnv<'_> {
    fn eval(&self, e: &Expr) -> std::result::Result<i128, String> {
        self.eval_depth(e, 0)
    }

    fn const_value(&self, e: &Expr) -> Option<i128> {
        self.parse_val(e, 0)
    }

    fn strict(&self) -> bool {
        self.strict
    }

    fn is_absolute(&self, e: &Expr) -> bool {
        let mut m = HashMap::new();
        self.coefficients(e, 1, &mut m, 0) && m.values().all(|c| *c == 0)
    }

    fn short_branch_ok(&self, e: &Expr) -> bool {
        // A numeric (or equated-constant) target is always a rel32 branch.
        e.sym_count() > 0 && self.parse_val(e, 0).is_none() && self.symbols_in_section(e, 0)
    }
}

struct Builder {
    sections: Vec<SectionData>,
    current: usize,
    syms: Symbols,
    seq: usize,
    frag: usize,
    globals: Vec<(String, usize, usize)>,
}

fn is_relaxable_branch(m: &str) -> bool {
    m == "jmp" || (m.starts_with('j') && !matches!(m, "jrcxz" | "jecxz" | "jcxz"))
}

impl Builder {
    fn section_index(&mut self, name: &str, flags: &str) -> usize {
        if let Some(i) = self.sections.iter().position(|s| s.name == name) {
            return i;
        }
        self.sections.push(SectionData {
            name: name.to_string(),
            code: flags.contains('x'),
            items: Vec::new(),
            size: 0,
        });
        self.sections.len() - 1
    }

    fn push(&mut self, kind: ItemKind, line: usize, col: usize) {
        self.seq += 1;
        let seq = self.seq;
        self.sections[self.current].items.push(Item {
            kind,
            line,
            col,
            seq,
            size: 0,
            offset: 0,
        });
    }

    fn define_label(&mut self, name: &str, line: usize, col: usize) -> Result<()> {
        if self.syms.by_name.contains_key(name) || self.syms.equs.contains_key(name) {
            return Err(AsmError::at(
                line,
                col,
                format!("symbol `{name}` is already defined"),
            ));
        }
        let id = self.syms.labels.len();
        self.seq += 1;
        self.syms.labels.push(Label {
            name: name.to_string(),
            section: self.current,
            offset: Cell::new(0),
            visit: Cell::new(0),
            global: false,
            local: false,
        });
        self.syms.by_name.insert(name.to_string(), id);
        let seq = self.seq;
        self.sections[self.current].items.push(Item {
            kind: ItemKind::Label(id),
            line,
            col,
            seq,
            size: 0,
            offset: 0,
        });
        Ok(())
    }
}

pub fn assemble(stmts: &[Stmt], features: X86Features, config: &AsmConfig) -> Result<AsmOutput> {
    let mut b = Builder {
        sections: Vec::new(),
        current: 0,
        syms: Symbols {
            labels: Vec::new(),
            by_name: HashMap::new(),
            equs: HashMap::new(),
            locals: HashMap::new(),
        },
        seq: 0,
        frag: 0,
        globals: Vec::new(),
    };
    b.section_index(".text", "ax");
    for st in stmts {
        match &st.kind {
            StmtKind::Label(name) => b.define_label(name, st.line, st.column)?,
            StmtKind::LocalLabel(n) => {
                let id = b.syms.labels.len();
                b.seq += 1;
                b.syms.labels.push(Label {
                    name: format!("{n}"),
                    section: b.current,
                    offset: Cell::new(0),
                    visit: Cell::new(0),
                    global: false,
                    local: true,
                });
                let seq = b.seq;
                b.syms.locals.entry(*n).or_default().push((seq, id));
                b.sections[b.current].items.push(Item {
                    kind: ItemKind::Label(id),
                    line: st.line,
                    col: st.column,
                    seq,
                    size: 0,
                    offset: 0,
                });
            }
            StmtKind::Instr(i) => {
                let relax = is_relaxable_branch(&i.mnemonic);
                if relax {
                    b.frag += 1;
                }
                b.push(
                    ItemKind::Instr {
                        instr: i.clone(),
                        long: false,
                        wide: false,
                        relaxable: relax,
                    },
                    st.line,
                    st.column,
                );
                if relax {
                    b.frag += 1;
                }
            }
            StmtKind::Directive(d) => match d {
                Directive::Section { name, flags } => {
                    b.current = b.section_index(name, flags);
                    b.frag += 1;
                }
                Directive::Equ {
                    name,
                    value,
                    redefinable,
                } => {
                    if b.syms.by_name.contains_key(name) {
                        return Err(AsmError::at(
                            st.line,
                            st.column,
                            format!("symbol `{name}` is already defined as a label"),
                        ));
                    }
                    // `.` means the position of the definition, not of the use.
                    let value = if has_dot(value) {
                        let hidden = format!(".Ldot.{}", b.syms.labels.len());
                        b.define_label(&hidden, st.line, st.column)?;
                        if let Some(l) = b.syms.labels.last_mut() {
                            l.local = true;
                        }
                        subst_dot(value, &hidden)
                    } else {
                        value.clone()
                    };
                    // A redefinition that mentions the symbol itself uses the
                    // previous definition.
                    let value = match b.syms.equs.get(name).and_then(|d| d.last()) {
                        Some(prev) => subst_sym(&value, name, &prev.expr),
                        None => value,
                    };
                    b.seq += 1;
                    let defs = b.syms.equs.entry(name.clone()).or_default();
                    if !defs.is_empty() && !redefinable {
                        return Err(AsmError::at(
                            st.line,
                            st.column,
                            format!("symbol `{name}` is already defined"),
                        ));
                    }
                    defs.push(EquDef {
                        expr: value,
                        seq: b.seq,
                    });
                }
                Directive::Global(names) => {
                    for n in names {
                        b.globals.push((n.clone(), st.line, st.column));
                    }
                }
                Directive::Ignored => {}
                other => {
                    let breaks = matches!(
                        other,
                        Directive::Align { .. }
                            | Directive::Space { .. }
                            | Directive::Nops { .. }
                            | Directive::Fill { .. }
                            | Directive::Org { .. }
                            | Directive::Uleb(_)
                            | Directive::Sleb(_)
                    );
                    if breaks {
                        b.frag += 1;
                    }
                    b.push(ItemKind::Dir(other.clone()), st.line, st.column);
                    if breaks {
                        b.frag += 1;
                    }
                }
            },
        }
    }
    for (name, line, col) in std::mem::take(&mut b.globals) {
        match b.syms.by_name.get(&name) {
            Some(&id) => b.syms.labels[id].global = true,
            None => {
                if !b.syms.equs.contains_key(&name) {
                    return Err(AsmError::at(
                        line,
                        col,
                        format!("undefined global symbol `{name}`"),
                    ));
                }
            }
        }
    }
    let Builder {
        mut sections, syms, ..
    } = b;
    let bases: Vec<u64> = sections
        .iter()
        .map(|s| config.section_base(&s.name))
        .collect();

    // Relaxation.  Like LLVM, a pass walks the fragments in order: earlier
    // labels have their new offsets, later ones their old offset plus the growth
    // of this pass so far (alignment padding is not re-derived ahead of time).
    // Immediates are judged without that growth.  Passes repeat while a branch
    // or immediate grew.
    layout_pass(
        &mut sections,
        &syms,
        &bases,
        features,
        Pass {
            optimistic: true,
            strict: false,
            only: None,
            relax: false,
            freeze: false,
        },
    )?;
    let mut rounds = 0;
    loop {
        rounds += 1;
        if rounds > 1000 {
            return Err(AsmError::new(0, "branch relaxation did not converge"));
        }
        let mut changed = false;
        for si in 0..sections.len() {
            changed |= layout_pass(
                &mut sections,
                &syms,
                &bases,
                features,
                Pass {
                    optimistic: true,
                    strict: false,
                    only: Some(si),
                    relax: true,
                    freeze: false,
                },
            )?;
        }
        if !changed {
            break;
        }
    }
    // Final pass: strict evaluation and byte generation.
    let mut outputs: Vec<Vec<u8>> = Vec::new();
    // Sizes of `.skip`/`.fill` that depend on labels were fixed by the last
    // relaxation pass; like LLVM they are not re-evaluated afterwards.
    let mut settled = false;
    for _ in 0..64 {
        let changed = layout_pass(
            &mut sections,
            &syms,
            &bases,
            features,
            Pass {
                optimistic: false,
                strict: true,
                only: None,
                relax: false,
                freeze: true,
            },
        )?;
        if !changed {
            settled = true;
            break;
        }
    }
    if !settled {
        return Err(AsmError::new(0, "layout did not converge"));
    }
    for (si, sec) in sections.iter().enumerate() {
        check_dynamic_sizes(sec, si, &syms, &bases)?;
    }
    for (si, sec) in sections.iter().enumerate() {
        let data = emit_section(sec, si, &syms, &bases, features)?;
        outputs.push(data);
    }
    let out_sections = sections
        .iter()
        .zip(outputs)
        .zip(&bases)
        .map(|((s, data), base)| Section {
            name: s.name.clone(),
            base_address: *base,
            data,
        })
        .collect();
    let symbols = syms
        .labels
        .iter()
        .filter(|l| !l.local)
        .map(|l| Symbol {
            name: l.name.clone(),
            section_index: l.section,
            offset: l.offset.get(),
            global: l.global,
        })
        .collect();
    Ok(AsmOutput {
        sections: out_sections,
        symbols,
    })
}

fn const_u(e: &Expr, env: &LayoutEnv, what: &str, line: usize, col: usize) -> Result<i128> {
    env.eval(e)
        .map_err(|m| AsmError::at(line, col, format!("{what}: {m}")))
}

/// Size in bytes of an alignment directive at `offset`.
fn align_size(
    d: &Directive,
    offset: u64,
    code: bool,
    env: &LayoutEnv,
    line: usize,
    col: usize,
) -> Result<(u64, Option<Vec<u8>>)> {
    let Directive::Align {
        align,
        fill,
        max,
        fill_size,
        pow2,
    } = d
    else {
        return Ok((0, None));
    };
    let a = const_u(align, env, "alignment", line, col)?;
    let bytes = if *pow2 {
        if !(0..32).contains(&a) {
            return Err(AsmError::at(line, col, "alignment is out of range"));
        }
        1u64 << a
    } else {
        if !(0..=(1 << 31)).contains(&a) || (a & (a - 1)) != 0 {
            return Err(AsmError::at(line, col, "alignment must be a power of 2"));
        }
        (a as u64).max(1)
    };
    let pad = (bytes - offset % bytes) % bytes;
    if let Some(m) = max {
        let m = const_u(m, env, "maximum skip", line, col)?;
        if pad as i128 > m {
            return Ok((0, None));
        }
    }
    let fillv = match fill {
        Some(f) => Some(const_u(f, env, "fill value", line, col)?),
        None => None,
    };
    let pattern = match fillv {
        Some(v) => {
            let n = *fill_size as usize;
            Some((v as u64).to_le_bytes()[..n].to_vec())
        }
        None if code => None,
        None => Some(vec![0u8]),
    };
    Ok((pad, pattern))
}

/// LLVM's multi-byte NOP sequences for code alignment.
fn nop_fill(mut count: u64, max: u64, out: &mut Vec<u8>) {
    const NOPS: [&[u8]; 10] = [
        &[0x90],
        &[0x66, 0x90],
        &[0x0f, 0x1f, 0x00],
        &[0x0f, 0x1f, 0x40, 0x00],
        &[0x0f, 0x1f, 0x44, 0x00, 0x00],
        &[0x66, 0x0f, 0x1f, 0x44, 0x00, 0x00],
        &[0x0f, 0x1f, 0x80, 0x00, 0x00, 0x00, 0x00],
        &[0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
        &[0x66, 0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
        &[0x66, 0x2e, 0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
    ];
    while count > 0 {
        let this = count.min(max);
        let prefixes = this.saturating_sub(10);
        for _ in 0..prefixes {
            out.push(0x66);
        }
        let rest = (this - prefixes) as usize;
        if rest != 0 {
            out.extend_from_slice(NOPS[rest - 1]);
        }
        count -= this;
    }
}

fn uleb(mut v: u128, out: &mut Vec<u8>) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn sleb(mut v: i128, out: &mut Vec<u8>) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        let done = (v == 0 && b & 0x40 == 0) || (v == -1 && b & 0x40 != 0);
        if done {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn data_bytes(d: &Directive, env: &LayoutEnv, line: usize, col: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let start = env.addr.get();
    match d {
        Directive::Data { size, values } => {
            for v in values {
                env.addr.set(start.wrapping_add(out.len() as u64));
                let x = const_u(v, env, "data value", line, col)?;
                let bits = *size as u32 * 8;
                let ok = if bits >= 128 {
                    true
                } else {
                    x >= -(1i128 << (bits - 1)) && x < (1i128 << bits)
                };
                if !ok {
                    return Err(AsmError::at(
                        line,
                        col,
                        format!("value {x:#x} does not fit in {size} bytes"),
                    ));
                }
                out.extend_from_slice(&(x as u128).to_le_bytes()[..*size as usize]);
            }
        }
        Directive::Float { double, values } => {
            for v in values {
                // LLVM's NaN has every payload bit set.
                if *double {
                    let bits = if v.is_nan() {
                        if v.is_sign_negative() {
                            u64::MAX
                        } else {
                            u64::MAX >> 1
                        }
                    } else {
                        v.to_bits()
                    };
                    out.extend_from_slice(&bits.to_le_bytes());
                } else {
                    let bits = if v.is_nan() {
                        if v.is_sign_negative() {
                            u32::MAX
                        } else {
                            u32::MAX >> 1
                        }
                    } else {
                        (*v as f32).to_bits()
                    };
                    out.extend_from_slice(&bits.to_le_bytes());
                }
            }
        }
        Directive::Ascii { strings, zero } => {
            for s in strings {
                out.extend_from_slice(s);
                if *zero {
                    out.push(0);
                }
            }
        }
        Directive::Uleb(vs) => {
            for v in vs {
                env.addr.set(start.wrapping_add(out.len() as u64));
                let x = const_u(v, env, "uleb128 value", line, col)?;
                if x < 0 {
                    return Err(AsmError::at(line, col, "uleb128 value is negative"));
                }
                uleb(x as u128, &mut out);
            }
        }
        Directive::Sleb(vs) => {
            for v in vs {
                env.addr.set(start.wrapping_add(out.len() as u64));
                sleb(const_u(v, env, "sleb128 value", line, col)?, &mut out);
            }
        }
        _ => {}
    }
    Ok(out)
}

fn check_size(total: u64, line: usize) -> Result<()> {
    if total > MAX_SECTION_SIZE {
        return Err(AsmError::new(line, "section is too large"));
    }
    Ok(())
}

/// How a layout pass behaves.
#[derive(Clone, Copy)]
struct Pass {
    /// Assume short forms where a value is not known yet.
    optimistic: bool,
    /// Report out-of-range values.
    strict: bool,
    /// Lay out only this section.
    only: Option<usize>,
    /// Decide relaxations while laying out (and report only those as changes).
    relax: bool,
    /// Keep the sizes of `.skip`/`.fill` fixed by the relaxation passes.
    freeze: bool,
}

/// Run one layout pass: assign offsets and sizes.  Returns whether anything changed.
fn layout_pass(
    sections: &mut [SectionData],
    syms: &Symbols,
    bases: &[u64],
    features: X86Features,
    pass: Pass,
) -> Result<bool> {
    let Pass {
        optimistic,
        strict,
        only,
        relax,
        freeze,
    } = pass;
    let env = LayoutEnv {
        syms,
        bases,
        strict,
        seq: Cell::new(0),
        section: Cell::new(0),
        addr: Cell::new(0),
        nodelta: Cell::new(false),
    };
    let mut changed = false;
    let mut decided = false;
    for (si, sec) in sections.iter_mut().enumerate() {
        if only.is_some_and(|o| o != si) {
            continue;
        }
        env.section.set(si);
        let mut off = 0u64;
        let code = sec.code;
        for idx in 0..sec.items.len() {
            // A `.skip`/`.fill` whose size is an expression sees later labels as
            // if it were empty (LLVM lays out the following fragments first).
            let mut zeroed = false;
            if !strict
                && !relax
                && let ItemKind::Dir(
                    Directive::Space { size, .. } | Directive::Fill { count: size, .. },
                ) = &sec.items[idx].kind
                && size.constant().is_none()
            {
                let mut o = off;
                for later in &sec.items[idx + 1..] {
                    match &later.kind {
                        ItemKind::Label(id) => {
                            let l = &syms.labels[*id];
                            l.offset.set(o);
                            l.visit.set(o);
                        }
                        _ => o += later.size,
                    }
                }
                zeroed = true;
            }
            let item = &mut sec.items[idx];
            env.seq.set(item.seq);
            env.addr.set(bases[si].wrapping_add(off));
            if item.offset != off {
                item.offset = off;
                changed = true;
            }
            let size = match &mut item.kind {
                ItemKind::Label(id) => {
                    let l = &syms.labels[*id];
                    l.visit.set(off);
                    if l.offset.get() != off {
                        l.offset.set(off);
                        changed = true;
                    }
                    0
                }
                ItemKind::Instr {
                    instr,
                    long,
                    wide,
                    relaxable,
                } => {
                    let size;
                    if relax {
                        // Decide against the layout so far: earlier labels are
                        // exact, later ones carry the growth of this pass.
                        loop {
                            let ctx = Ctx {
                                env: &env,
                                features,
                                addr: bases[si].wrapping_add(off),
                                long_branch: *long,
                                optimistic: false,
                                wide: *wide,
                                decide: true,
                            };
                            match encode::encode(instr, &ctx) {
                                Err(EncErr::NeedLong) if !*long => {
                                    *long = true;
                                    decided = true;
                                }
                                Err(EncErr::NeedWide) if !*wide => {
                                    // Immediates are judged against the layout
                                    // without this pass's growth.
                                    env.nodelta.set(true);
                                    let still = matches!(
                                        encode::encode(instr, &ctx),
                                        Err(EncErr::NeedWide)
                                    );
                                    env.nodelta.set(false);
                                    if !still {
                                        break;
                                    }
                                    *wide = true;
                                    decided = true;
                                }
                                _ => break,
                            }
                        }
                    }
                    loop {
                        let ctx = Ctx {
                            env: &env,
                            features,
                            addr: bases[si].wrapping_add(off),
                            long_branch: *long,
                            optimistic,
                            wide: *wide,
                            decide: false,
                        };
                        match encode::encode(instr, &ctx) {
                            Ok(e) => {
                                size = e.bytes.len() as u64;
                                break;
                            }
                            Err(EncErr::NeedLong) => {
                                *long = true;
                                changed = true;
                                decided = true;
                            }
                            Err(EncErr::Msg(m)) => {
                                return Err(AsmError::at(item.line, item.col, m));
                            }
                            Err(EncErr::NeedWide) => {
                                return Err(AsmError::at(item.line, item.col, "internal error"));
                            }
                        }
                    }
                    let _ = relaxable;
                    size
                }
                ItemKind::Dir(d) => match d {
                    Directive::Align { .. } => {
                        align_size(d, off, code, &env, item.line, item.col)?.0
                    }
                    Directive::Nops { size, .. } => {
                        let n = const_u(size, &env, ".nops size", item.line, item.col)?;
                        if n < 0 || n as u128 > MAX_SECTION_SIZE as u128 {
                            return Err(AsmError::at(item.line, item.col, "invalid .nops size"));
                        }
                        n as u64
                    }
                    Directive::Space { size, .. } => {
                        let n = const_u(size, &env, ".space size", item.line, item.col)?;
                        if freeze {
                            item.size
                        } else if n < 0 || n as u128 > MAX_SECTION_SIZE as u128 {
                            return Err(AsmError::at(item.line, item.col, "invalid .space size"));
                        } else {
                            n as u64
                        }
                    }
                    Directive::Fill { count, size, .. } => {
                        let n = const_u(count, &env, ".fill count", item.line, item.col)?;
                        let s = match size {
                            Some(s) => const_u(s, &env, ".fill size", item.line, item.col)?,
                            None => 1,
                        };
                        if freeze {
                            item.size
                        } else if n < 0 || !(0..=8).contains(&s) {
                            return Err(AsmError::at(
                                item.line,
                                item.col,
                                "invalid .fill operands",
                            ));
                        } else {
                            let total = n as u128 * s as u128;
                            if total > MAX_SECTION_SIZE as u128 {
                                return Err(AsmError::at(
                                    item.line,
                                    item.col,
                                    ".fill is too large",
                                ));
                            }
                            total as u64
                        }
                    }
                    Directive::Org { offset, .. } => {
                        let v = const_u(offset, &env, ".org offset", item.line, item.col)?;
                        let target = if offset.constant().is_some() {
                            v
                        } else {
                            v - bases[si] as i128
                        };
                        if target < off as i128 {
                            return Err(AsmError::at(
                                item.line,
                                item.col,
                                ".org cannot move backwards",
                            ));
                        }
                        if target > MAX_SECTION_SIZE as i128 {
                            return Err(AsmError::at(item.line, item.col, ".org is too large"));
                        }
                        (target - off as i128) as u64
                    }
                    Directive::Data { size, values } => *size as u64 * values.len() as u64,
                    Directive::Float { double, values } => {
                        values.len() as u64 * if *double { 8 } else { 4 }
                    }
                    other => data_bytes(other, &env, item.line, item.col)?.len() as u64,
                },
            };
            let growth = size as i64 - if zeroed { 0 } else { item.size as i64 };
            if size != item.size {
                item.size = size;
                changed = true;
            }
            let line = item.line;
            if relax && growth != 0 {
                // Later labels move with the growth (LLVM keeps stale offsets
                // plus the growth so far; it does not redo alignment).
                for later in &sec.items[idx + 1..] {
                    if let ItemKind::Label(id) = &later.kind {
                        let l = &syms.labels[*id];
                        l.offset.set((l.offset.get() as i64 + growth) as u64);
                    }
                }
            }
            off += size;
            check_size(off, line)?;
        }
        sec.size = off;
    }
    Ok(if relax { decided } else { changed })
}

/// Error out when a `.skip`/`.fill` whose size depends on labels would not
/// have the size the final layout gave it (the labels would then disagree with
/// the emitted bytes).
fn check_dynamic_sizes(sec: &SectionData, si: usize, syms: &Symbols, bases: &[u64]) -> Result<()> {
    let env = LayoutEnv {
        syms,
        bases,
        strict: true,
        seq: Cell::new(0),
        section: Cell::new(si),
        addr: Cell::new(0),
        nodelta: Cell::new(false),
    };
    for item in &sec.items {
        let ItemKind::Dir(d) = &item.kind else {
            continue;
        };
        env.seq.set(item.seq);
        env.addr.set(bases[si].wrapping_add(item.offset));
        let now = match d {
            Directive::Space { size, .. } if size.constant().is_none() => {
                const_u(size, &env, ".space size", item.line, item.col)?
            }
            Directive::Fill { count, size, .. } if count.constant().is_none() => {
                let n = const_u(count, &env, ".fill count", item.line, item.col)?;
                let s = match size {
                    Some(s) => const_u(s, &env, ".fill size", item.line, item.col)?,
                    None => 1,
                };
                n.saturating_mul(s)
            }
            _ => continue,
        };
        if now != item.size as i128 {
            return Err(AsmError::at(
                item.line,
                item.col,
                "the size of this directive depends on its own position",
            ));
        }
    }
    Ok(())
}

fn emit_section(
    sec: &SectionData,
    si: usize,
    syms: &Symbols,
    bases: &[u64],
    features: X86Features,
) -> Result<Vec<u8>> {
    let env = LayoutEnv {
        syms,
        bases,
        strict: true,
        seq: Cell::new(0),
        section: Cell::new(si),
        addr: Cell::new(0),
        nodelta: Cell::new(false),
    };
    let mut out: Vec<u8> = Vec::with_capacity(sec.size as usize);
    for item in &sec.items {
        env.seq.set(item.seq);
        let addr = bases[si].wrapping_add(item.offset);
        env.addr.set(addr);
        match &item.kind {
            ItemKind::Label(_) => {}
            ItemKind::Instr {
                instr, long, wide, ..
            } => {
                let ctx = Ctx {
                    env: &env,
                    features,
                    addr,
                    long_branch: *long,
                    optimistic: false,
                    wide: *wide,
                    decide: false,
                };
                match encode::encode(instr, &ctx) {
                    Ok(e) => out.extend_from_slice(&e.bytes),
                    Err(EncErr::NeedLong) => {
                        return Err(AsmError::at(
                            item.line,
                            item.col,
                            "branch relaxation failed",
                        ));
                    }
                    Err(EncErr::Msg(m)) => return Err(AsmError::at(item.line, item.col, m)),
                    Err(EncErr::NeedWide) => {
                        return Err(AsmError::at(item.line, item.col, "internal error"));
                    }
                }
            }
            ItemKind::Dir(d) => match d {
                Directive::Align { .. } => {
                    let (pad, pattern) =
                        align_size(d, item.offset, sec.code, &env, item.line, item.col)?;
                    match pattern {
                        None => nop_fill(pad, 10, &mut out),
                        Some(p) => {
                            for i in 0..pad as usize {
                                out.push(p[i % p.len()]);
                            }
                        }
                    }
                }
                Directive::Nops { control, .. } => {
                    let max = match control {
                        Some(c) => const_u(c, &env, ".nops control", item.line, item.col)?,
                        None => 10,
                    };
                    if !(0..=10).contains(&max) {
                        return Err(AsmError::at(item.line, item.col, "illegal NOP length"));
                    }
                    nop_fill(item.size, (max as u64).max(1), &mut out);
                }
                Directive::Space { fill, .. } => {
                    let v = match fill {
                        Some(f) => const_u(f, &env, ".space fill", item.line, item.col)? as u8,
                        None => 0,
                    };
                    out.extend(std::iter::repeat_n(v, item.size as usize));
                }
                Directive::Org { fill, .. } => {
                    let v = match fill {
                        Some(f) => const_u(f, &env, ".org fill", item.line, item.col)? as u8,
                        None => 0,
                    };
                    out.extend(std::iter::repeat_n(v, item.size as usize));
                }
                Directive::Fill { count, size, value } => {
                    let n = const_u(count, &env, ".fill count", item.line, item.col)?;
                    let s = match size {
                        Some(s) => const_u(s, &env, ".fill size", item.line, item.col)? as usize,
                        None => 1,
                    };
                    let v = match value {
                        Some(v) => const_u(v, &env, ".fill value", item.line, item.col)?,
                        None => 0,
                    };
                    let bytes = (v as u128).to_le_bytes();
                    // As in LLVM, the count is evaluated again here, against the
                    // final labels; it can differ from the size the layout used.
                    for _ in 0..n {
                        out.extend_from_slice(&bytes[..s]);
                    }
                }
                other => out.extend(data_bytes(other, &env, item.line, item.col)?),
            },
        }
    }
    Ok(out)
}

fn has_dot(e: &Expr) -> bool {
    match e {
        Expr::Dot => true,
        Expr::Neg(a) | Expr::Not(a) | Expr::LNot(a) => has_dot(a),
        Expr::Bin(_, a, b) => has_dot(a) || has_dot(b),
        _ => false,
    }
}

fn subst_dot(e: &Expr, name: &str) -> Expr {
    match e {
        Expr::Dot => Expr::Sym(name.to_string()),
        Expr::Neg(a) => Expr::Neg(Box::new(subst_dot(a, name))),
        Expr::Not(a) => Expr::Not(Box::new(subst_dot(a, name))),
        Expr::LNot(a) => Expr::LNot(Box::new(subst_dot(a, name))),
        Expr::Bin(op, a, b) => Expr::Bin(
            *op,
            Box::new(subst_dot(a, name)),
            Box::new(subst_dot(b, name)),
        ),
        other => other.clone(),
    }
}

fn subst_sym(e: &Expr, name: &str, with: &Expr) -> Expr {
    match e {
        Expr::Sym(n) if n == name => with.clone(),
        Expr::Neg(a) => Expr::Neg(Box::new(subst_sym(a, name, with))),
        Expr::Not(a) => Expr::Not(Box::new(subst_sym(a, name, with))),
        Expr::LNot(a) => Expr::LNot(Box::new(subst_sym(a, name, with))),
        Expr::Bin(op, a, b) => Expr::Bin(
            *op,
            Box::new(subst_sym(a, name, with)),
            Box::new(subst_sym(b, name, with)),
        ),
        other => other.clone(),
    }
}

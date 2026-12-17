//! Layout and emission: sections, labels, directives, literal pools.
//!
//! Every A64 instruction is four bytes, so layout needs only one pass; the
//! second pass encodes with all symbols known.

use std::collections::{HashMap, HashSet};

use super::AArch64Target;
use super::encode::{self, Val};
use super::features::Features;
use super::lexer::{Radix, Tok, Token};
use super::parser::{Bin, Cursor, Expr, Gpr, Insn, Kind, Operand, Stmt, parse};
use crate::{AsmConfig, AsmError, AsmOutput, MAX_SECTION_SIZE, Section, Symbol};

/// Rounds of layout tried when a size depends on labels defined later.
const MAX_LAYOUT_ROUNDS: usize = 16;

const NOP: u32 = 0xd503_201f;
/// Upper bound on statements after `.rept` expansion.
const MAX_STATEMENTS: usize = 1 << 22;

struct Sec {
    name: String,
    base: u64,
    size: u64,
    exec: bool,
}

/// Where a statement landed in pass 1.
#[derive(Clone, Copy, Default)]
struct Place {
    sec: usize,
    off: u64,
    size: u64,
}

#[derive(Clone)]
struct PoolEntry {
    expr: Expr,
    /// Constant value (when the expression has no symbols).
    constant: Option<i128>,
    /// Deduplication key: LLVM shares entries for equal constants and for
    /// plain symbol references (without addend), also across `.ltorg`s.
    key: Option<String>,
    /// Statement of the `ldr` (for local labels) and its source position.
    idx: usize,
    line: usize,
    col: usize,
    size: u64,
    /// Section offset assigned when the pool is flushed.
    off: u64,
}

#[derive(Default)]
struct Pool {
    entries: Vec<PoolEntry>,
    /// Statement index of a `ldr =` to the entry index.
    refs: Vec<(usize, usize)>,
    /// Entries of already flushed pools: (key, size) to section offset.
    placed: HashMap<(String, u64), u64>,
}

struct Asm<'a> {
    config: &'a AsmConfig,
    secs: Vec<Sec>,
    cur: usize,
    section_stack: Vec<usize>,
    prev: Option<usize>,
    labels: HashMap<String, (usize, u64)>,
    /// The fragment (section and counter) each label was defined in: LLVM folds a difference of
    /// labels at parse time only within one fragment.
    label_frag: HashMap<String, (usize, u32)>,
    /// Fragment counter of each section: alignments and pool flushes start a new one.
    frag: HashMap<usize, u32>,
    /// The fragment of each numeric label definition (by statement index).
    local_frag: HashMap<usize, (usize, u32)>,
    label_order: Vec<String>,
    /// Symbol assignments (`.set`/`.equ`/`=`) with the statement index of each
    /// definition; a use sees the latest earlier one (or the first, for a forward use).
    equs: HashMap<String, Vec<(usize, Expr)>>,
    /// Definitions being evaluated (cycle detection).
    active: std::cell::RefCell<Vec<usize>>,
    /// While set, labels are invisible (used to find absolute constants).
    hide_labels: std::cell::Cell<bool>,
    /// Added to every address while probing whether a value depends on the load address.
    shift: std::cell::Cell<u64>,
    /// Values of resolved definitions (by statement index) and their expressions.
    memo: std::cell::RefCell<HashMap<usize, i128>>,
    def_exprs: HashMap<usize, Expr>,
    /// `ldr Rt, =const` statements folded to `movz`: statement index to value.
    folded: HashMap<usize, i128>,
    globals: HashSet<String>,
    locals: HashMap<u32, Vec<(usize, u64)>>,
    pools: Vec<Pool>,
    /// Pool entries flushed at a `.ltorg` statement: (section, entries).
    flushed: HashMap<usize, (usize, Vec<PoolEntry>)>,
    /// `ldr =` statement index to (section, entry offset), after flushing.
    lit_off: HashMap<usize, (usize, u64)>,
    places: Vec<Place>,
    /// Sizes assumed for `.space`/`.skip`/`.zero` operands that name labels defined later,
    /// by statement index (from the previous layout round).
    size_hints: HashMap<usize, u64>,
    /// Statements whose size operand was not yet computable: index and expression.
    deferred: Vec<(usize, Expr)>,
    /// Statements laid out so far (in pass 1).
    places_done: usize,
}

fn err(s: &Stmt, m: impl Into<String>) -> AsmError {
    AsmError::at(s.line, s.col, m)
}

pub fn assemble(
    code: &str,
    target: AArch64Target,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    let (code, line_map) = match super::pre::expand(code)? {
        Some((text, map)) => (std::borrow::Cow::Owned(text), Some(map)),
        None => (std::borrow::Cow::Borrowed(code), None),
    };
    let remap = |line: usize| {
        line_map
            .as_ref()
            .and_then(|m| m.get(line.wrapping_sub(1)).copied())
            .unwrap_or(line)
    };
    let mut stmts = parse(&code).map_err(|mut e| {
        e.line = remap(e.line);
        e
    })?;
    for s in &mut stmts {
        s.line = remap(s.line);
    }
    let stmts = flatten(stmts)?;
    // A size that depends on labels defined later is found by repeating the layout with the
    // previous round's sizes until they no longer change. Such a size must not depend on
    // itself (or on another such size): LLVM evaluates it against stale offsets and gives up
    // after a few rounds, so only sizes that are the same whatever the others are are taken.
    let layout = |hints: &HashMap<usize, u64>| -> Result<(Asm, HashMap<usize, u64>), AsmError> {
        let mut a = Asm::new(config, stmts.len(), hints.clone());
        a.new_section(".text", true, 0, 0)?;
        a.pass1(&stmts)?;
        let mut next = HashMap::new();
        for (idx, e) in &a.deferred {
            let p = a.places[*idx];
            let dot = a.secs[p.sec].base.wrapping_add(p.off);
            let st = &stmts[*idx];
            let v = a
                .eval_expr(e, *idx, dot)
                .map_err(|m| err(st, format!("{m} (a value known at this point is required)")))?;
            a.require_absolute(e, *idx).map_err(|m| err(st, m))?;
            let v = u64::try_from(v).map_err(|_| err(st, "negative size"))?;
            if v > MAX_SECTION_SIZE {
                return Err(err(st, "size exceeds the maximum section size"));
            }
            next.insert(*idx, v);
        }
        Ok((a, next))
    };
    let first = stmts
        .iter()
        .position(|s| matches!(&s.kind, Kind::Directive(n, _) if matches!(n.as_str(), ".space" | ".skip" | ".zero")));
    let circular = || {
        AsmError::at(
            first.map_or(1, |i| stmts[i].line),
            0,
            "the size of a .space/.skip depends on itself",
        )
    };
    let (mut a, mut hints) = layout(&HashMap::new())?;
    if a.deferred.is_empty() {
        return a.pass2(&stmts, target.features);
    }
    for _ in 0..MAX_LAYOUT_ROUNDS {
        let (mut a, next) = layout(&hints)?;
        if next != hints {
            hints = next;
            continue;
        }
        // Stable: the sizes must be plain constants resolvable in dependency order.
        if !a.sizes_resolvable(&stmts) {
            return Err(circular());
        }
        return a.pass2(&stmts, target.features);
    }
    Err(circular())
}

impl<'a> Asm<'a> {
    fn new(config: &'a AsmConfig, stmts: usize, size_hints: HashMap<usize, u64>) -> Self {
        Asm {
            config,
            secs: Vec::new(),
            cur: 0,
            section_stack: Vec::new(),
            prev: None,
            labels: HashMap::new(),
            label_frag: HashMap::new(),
            frag: HashMap::new(),
            local_frag: HashMap::new(),
            label_order: Vec::new(),
            equs: HashMap::new(),
            active: std::cell::RefCell::new(Vec::new()),
            hide_labels: std::cell::Cell::new(false),
            shift: std::cell::Cell::new(0),
            memo: std::cell::RefCell::new(HashMap::new()),
            def_exprs: HashMap::new(),
            folded: HashMap::new(),
            globals: HashSet::new(),
            locals: HashMap::new(),
            pools: Vec::new(),
            flushed: HashMap::new(),
            lit_off: HashMap::new(),
            places: vec![Place::default(); stmts],
            size_hints,
            deferred: Vec::new(),
            places_done: 0,
        }
    }
}

/// Expand `.rept`/`.endr` blocks.
fn flatten(stmts: Vec<Stmt>) -> Result<Vec<Stmt>, AsmError> {
    fn is_dir(s: &Stmt, name: &str) -> bool {
        matches!(&s.kind, Kind::Directive(n, _) if n == name)
    }
    if !stmts.iter().any(|s| is_dir(s, ".rept")) {
        return Ok(stmts);
    }
    fn expand(stmts: &[Stmt], out: &mut Vec<Stmt>) -> Result<(), AsmError> {
        let mut i = 0;
        while i < stmts.len() {
            let s = &stmts[i];
            if is_dir(s, ".rept") {
                let Kind::Directive(_, toks) = &s.kind else {
                    unreachable!()
                };
                let mut cur = Cursor::new(toks, s.line);
                let e = cur.parse_expr()?;
                cur.expect_end()?;
                let n = const_eval(&e).ok_or_else(|| err(s, ".rept count must be constant"))?;
                if n < 0 {
                    return Err(err(s, "negative .rept count"));
                }
                // Find the matching .endr.
                let mut depth = 1;
                let mut j = i + 1;
                while j < stmts.len() {
                    if is_dir(&stmts[j], ".rept") {
                        depth += 1;
                    } else if is_dir(&stmts[j], ".endr") {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    j += 1;
                }
                if j >= stmts.len() {
                    return Err(err(s, ".rept without .endr"));
                }
                let body = &stmts[i + 1..j];
                for _ in 0..n {
                    if out.len() + body.len() > MAX_STATEMENTS {
                        return Err(err(s, ".rept expansion is too large"));
                    }
                    expand(body, out)?;
                }
                i = j + 1;
                continue;
            }
            if is_dir(s, ".endr") {
                return Err(err(s, ".endr without .rept"));
            }
            out.push(s.clone());
            i += 1;
        }
        Ok(())
    }
    let mut out = Vec::new();
    expand(&stmts, &mut out)?;
    Ok(out)
}

/// Evaluate an expression that has no symbols.
fn const_eval(e: &Expr) -> Option<i128> {
    if !e.is_constant() {
        return None;
    }
    let none = |_: &str| None;
    eval_with(e, 0, &none, &|_, _| None, &|_| None, 0).ok()
}

/// Evaluate an expression whose symbols all have known constant values.
pub(super) fn eval_env(e: &Expr, sym: &dyn Fn(&str) -> Option<i128>) -> Result<i128, String> {
    let lookup = |n: &str| sym(n).map(Ok);
    eval_with(e, 0, &lookup, &|_, _| None, &|_| None, 0)
}

type SymLookup<'a> = &'a dyn Fn(&str) -> Option<Result<i128, String>>;
type LocalLookup<'a> = &'a dyn Fn(u32, bool) -> Option<i128>;
type AddrLookup<'a> = &'a dyn Fn(u64) -> Option<i128>;

fn eval_with(
    e: &Expr,
    dot: u64,
    sym: SymLookup,
    local: LocalLookup,
    addr: AddrLookup,
    depth: u32,
) -> Result<i128, String> {
    if depth > 2500 {
        return Err("expression nesting too deep".into());
    }
    let ev = |x: &Expr| eval_with(x, dot, sym, local, addr, depth + 1);
    Ok(match e {
        Expr::Const(v) | Expr::Lit(v, _) => *v,
        Expr::Dot => dot as i128,
        Expr::Addr(a) => addr(*a).ok_or("an address is not an absolute value here")?,
        Expr::Symbol(s) => match sym(s) {
            Some(r) => r?,
            None => return Err(format!("undefined symbol `{s}`")),
        },
        Expr::Local(n, fwd) => match local(*n, *fwd) {
            Some(v) => v,
            None => {
                return Err(format!(
                    "undefined local label `{n}{}`",
                    if *fwd { 'f' } else { 'b' }
                ));
            }
        },
        Expr::Unary(op, x) => {
            let v = ev(x)?;
            match op {
                '-' => v.checked_neg().ok_or("expression overflow")?,
                '+' => v,
                '~' => !v,
                _ => (v == 0) as i128,
            }
        }
        Expr::Reloc(name, _) => {
            return Err(format!("relocation specifier `:{name}:` is not valid here"));
        }
        Expr::Binary(..) => {
            // Walk the left spine iteratively: long `a + b + c + ...` chains
            // are left-deep and must not use one stack frame per term.
            let mut spine = Vec::new();
            let mut cur = e;
            while let Expr::Binary(op, l, r) = cur {
                spine.push((*op, &**r));
                cur = l;
            }
            let mut acc = ev(cur)?;
            for (op, r) in spine.into_iter().rev() {
                acc = apply_bin(op, acc, ev(r)?)?;
            }
            acc
        }
    })
}

/// Binary operators on wrapping 64-bit integers, as in LLVM's assembler:
/// signed division and comparisons, logical `>>`.
fn apply_bin(op: Bin, x: i128, y: i128) -> Result<i128, String> {
    let (x, y) = (x as i64, y as i64);
    let r = match op {
        Bin::Add => x.wrapping_add(y),
        Bin::Sub => x.wrapping_sub(y),
        Bin::Mul => x.wrapping_mul(y),
        Bin::Div | Bin::Mod => {
            if y == 0 {
                return Err("division by zero".into());
            }
            if op == Bin::Div {
                x.wrapping_div(y)
            } else {
                x.wrapping_rem(y)
            }
        }
        Bin::Shl | Bin::Shr => {
            // Like LLVM on x86 hosts, the count wraps modulo 64.
            let y = y & 63;
            if op == Bin::Shl {
                x << y
            } else {
                ((x as u64) >> y) as i64
            }
        }
        Bin::And => x & y,
        Bin::Or => x | y,
        Bin::Xor => x ^ y,
        Bin::OrNot => x | !y,
        Bin::Eq => -((x == y) as i64),
        Bin::Ne => -((x != y) as i64),
        Bin::Lt => -((x < y) as i64),
        Bin::Gt => -((x > y) as i64),
        Bin::Le => -((x <= y) as i64),
        Bin::Ge => -((x >= y) as i64),
        Bin::LAnd => (x != 0 && y != 0) as i64,
        Bin::LOr => (x != 0 || y != 0) as i64,
    };
    Ok(r as i128)
}

fn mentions(e: &Expr, name: &str) -> bool {
    match e {
        Expr::Symbol(s) => s == name,
        Expr::Unary(_, x) | Expr::Reloc(_, x) => mentions(x, name),
        Expr::Binary(_, a, b) => mentions(a, name) || mentions(b, name),
        _ => false,
    }
}

fn bind_dot(e: &Expr, addr: u64) -> Expr {
    match e {
        Expr::Dot => Expr::Addr(addr),
        Expr::Unary(c, x) => Expr::Unary(*c, Box::new(bind_dot(x, addr))),
        Expr::Reloc(n, x) => Expr::Reloc(n.clone(), Box::new(bind_dot(x, addr))),
        Expr::Binary(o, a, b) => {
            Expr::Binary(*o, Box::new(bind_dot(a, addr)), Box::new(bind_dot(b, addr)))
        }
        other => other.clone(),
    }
}

impl Asm<'_> {
    fn new_section(
        &mut self,
        name: &str,
        exec: bool,
        line: usize,
        col: usize,
    ) -> Result<(), AsmError> {
        if let Some(i) = self.secs.iter().position(|s| s.name == name) {
            self.cur = i;
            return Ok(());
        }
        let base = if let Some(b) = self.config.section_bases.get(name) {
            *b
        } else if name == ".text" {
            self.config.base_address
        } else {
            return Err(AsmError::at(
                line,
                col,
                format!(
                    "section `{name}` requires a configured base address; \
                     use `AsmConfig::with_section_base`"
                ),
            ));
        };
        self.secs.push(Sec {
            name: name.to_string(),
            base,
            size: 0,
            exec,
        });
        self.pools.push(Pool::default());
        self.cur = self.secs.len() - 1;
        Ok(())
    }

    fn dot(&self) -> u64 {
        self.secs[self.cur]
            .base
            .wrapping_add(self.secs[self.cur].size)
    }

    fn grow(&mut self, n: u64, s: &Stmt) -> Result<(), AsmError> {
        let sec = &mut self.secs[self.cur];
        match sec.size.checked_add(n) {
            Some(v) if v <= MAX_SECTION_SIZE => {
                sec.size = v;
                Ok(())
            }
            _ => Err(err(
                s,
                format!(
                    "section `{}` exceeds the maximum size of {MAX_SECTION_SIZE} bytes",
                    sec.name
                ),
            )),
        }
    }

    /// Evaluate with the symbols known at this point (and `idx` for local labels).
    fn eval_expr(&self, e: &Expr, idx: usize, dot: u64) -> Result<i128, String> {
        self.eval_depth(e, idx, dot, 0)
    }

    /// Evaluate definition `start` after all definitions it depends on, using an
    /// explicit stack so that chains of any length work; cycles are errors.
    fn resolve_chain(&self, start: usize, name: &str) -> Result<(), String> {
        let pick = |sym: &str, at: usize| -> Option<usize> {
            let defs = self.equs.get(sym)?;
            Some(
                defs.iter()
                    .rev()
                    .find(|(i, _)| *i < at)
                    .unwrap_or(&defs[0])
                    .0,
            )
        };
        let deps_of = |top: usize| -> Result<Vec<usize>, String> {
            let Some(expr) = self.def_exprs.get(&top) else {
                return Err(format!("symbol `{name}` has no definition"));
            };
            let mut deps = Vec::new();
            let mut work = vec![expr];
            while let Some(x) = work.pop() {
                match x {
                    Expr::Symbol(s) => {
                        if let Some(d) = pick(s, top)
                            && !deps.contains(&d)
                        {
                            deps.push(d);
                        }
                    }
                    Expr::Unary(_, y) | Expr::Reloc(_, y) => work.push(y),
                    Expr::Binary(_, l, r) => {
                        work.push(l);
                        work.push(r);
                    }
                    _ => {}
                }
            }
            Ok(deps)
        };
        // Depth-first walk; `on_path` holds only the current ancestors.
        let mut frames: Vec<(usize, Vec<usize>, usize)> = vec![(start, deps_of(start)?, 0)];
        let mut on_path: HashSet<usize> = HashSet::from([start]);
        while let Some(frame) = frames.last_mut() {
            if frame.2 < frame.1.len() {
                let d = frame.1[frame.2];
                frame.2 += 1;
                if self.memo.borrow().contains_key(&d) {
                    continue;
                }
                if !on_path.insert(d) {
                    return Err(format!("symbol `{name}` is defined recursively"));
                }
                frames.push((d, deps_of(d)?, 0));
            } else {
                let top = frame.0;
                let expr = &self.def_exprs[&top];
                let v = self.eval_depth(expr, top, 0, 0)?;
                self.memo.borrow_mut().insert(top, v);
                on_path.remove(&top);
                frames.pop();
            }
        }
        Ok(())
    }

    fn eval_depth(&self, e: &Expr, idx: usize, dot: u64, depth: u32) -> Result<i128, String> {
        let sym = |name: &str| -> Option<Result<i128, String>> {
            if let Some(defs) = self.equs.get(name) {
                let (di, eq) = defs
                    .iter()
                    .rev()
                    .find(|(i, _)| *i < idx)
                    .unwrap_or(&defs[0]);
                if !self.hide_labels.get() && self.shift.get() == 0 {
                    if let Some(v) = self.memo.borrow().get(di) {
                        return Some(Ok(*v));
                    }
                    // Resolve long dependency chains bottom-up without recursion.
                    if let Err(m) = self.resolve_chain(*di, name) {
                        return Some(Err(m));
                    }
                    if let Some(v) = self.memo.borrow().get(di) {
                        return Some(Ok(*v));
                    }
                }
                if self.active.borrow().contains(di) || self.active.borrow().len() > 100 {
                    return Some(Err(format!("symbol `{name}` is defined recursively")));
                }
                self.active.borrow_mut().push(*di);
                let r = self.eval_depth(eq, *di, dot, depth + 1);
                self.active.borrow_mut().pop();
                return Some(r);
            }
            if self.hide_labels.get() {
                return None;
            }
            self.labels.get(name).map(|(s, o)| {
                Ok(self.secs[*s].base as i128 + *o as i128 + self.shift.get() as i128)
            })
        };
        let local = |n: u32, fwd: bool| -> Option<i128> {
            if self.hide_labels.get() {
                return None;
            }
            let list = self.locals.get(&n)?;
            let hit = if fwd {
                list.iter().find(|(i, _)| *i > idx)
            } else {
                list.iter().rev().find(|(i, _)| *i < idx)
            };
            hit.map(|(_, a)| *a as i128 + self.shift.get() as i128)
        };
        // Values are 64-bit and wrap, as in LLVM.
        let addr = |a: u64| -> Option<i128> {
            (!self.hide_labels.get()).then(|| a as i128 + self.shift.get() as i128)
        };
        eval_with(e, dot, &sym, &local, &addr, depth).map(|v| v as i64 as i128)
    }

    /// The value of `e` if it is an absolute constant at statement `idx`:
    /// built from literals and already-defined absolute symbols only.
    fn abs_value(&self, e: &Expr, idx: usize) -> Option<i128> {
        fn relocatable(e: &Expr) -> bool {
            match e {
                Expr::Dot | Expr::Addr(_) | Expr::Local(..) | Expr::Reloc(..) => true,
                Expr::Unary(_, x) => relocatable(x),
                Expr::Binary(_, a, b) => relocatable(a) || relocatable(b),
                _ => false,
            }
        }
        if relocatable(e) {
            return None;
        }
        self.hide_labels.set(true);
        let r = self.eval_expr(e, idx, 0).ok();
        self.hide_labels.set(false);
        r
    }

    fn eval_val(&self, e: &Expr, idx: usize, dot: u64) -> Result<Val, String> {
        if let Expr::Reloc(name, inner) = e {
            let v = self.eval_expr(inner, idx, dot)?;
            if name == "lo12"
                && let Some(c) = self.abs_value(inner, idx)
                && !(0..=0xfff).contains(&c)
            {
                return Err("fixup value out of range".into());
            }
            return Ok(Val {
                v,
                reloc: Some(name.clone()),
                addr: false,
                sym: false,
                symref: false,
            });
        }
        let v = self.eval_expr(e, idx, dot)?;
        // A value that moves with the load address needs a relocation (LLVM rejects it where
        // an absolute value is required); differences of labels and `.equ` constants do not.
        let mut addr = false;
        if !e.is_constant() {
            self.shift.set(0x1000_0000);
            addr = self
                .eval_expr(e, idx, dot.wrapping_add(0x1000_0000))
                .is_ok_and(|w| w != v);
            self.shift.set(0);
        }
        let sym = !e.is_constant() && self.abs_value(e, idx).is_none();
        let symref = sym && matches!(e, Expr::Symbol(n) if self.equs.contains_key(n));
        Ok(Val {
            v,
            reloc: None,
            addr,
            sym,
            symref,
        })
    }

    fn const_arg(&self, cur: &mut Cursor, s: &Stmt, idx: usize) -> Result<i128, AsmError> {
        let e = cur.parse_expr()?;
        self.require_absolute(&e, idx).map_err(|m| err(s, m))?;
        self.eval_expr(&e, idx, self.dot())
            .map_err(|m| err(s, format!("{m} (a value known at this point is required)")))
    }

    /// The fragments of the labels `e` refers to (through `.equ` symbols and numeric labels
    /// too); false when it holds anything else that depends on an address.
    fn fragments_of(&self, e: &Expr, idx: usize, out: &mut Vec<(usize, u32)>, depth: u32) -> bool {
        if depth > 64 {
            return false;
        }
        match e {
            Expr::Const(_) | Expr::Lit(..) => true,
            Expr::Symbol(n) => {
                if let Some(defs) = self.equs.get(n) {
                    let (di, eq) = defs
                        .iter()
                        .rev()
                        .find(|(i, _)| *i < idx)
                        .unwrap_or(&defs[0]);
                    return self.fragments_of(eq, *di, out, depth + 1);
                }
                match self.label_frag.get(n) {
                    Some(f) => {
                        out.push(*f);
                        true
                    }
                    None => false,
                }
            }
            Expr::Local(n, fwd) => {
                let Some(list) = self.locals.get(n) else {
                    return false;
                };
                let hit = if *fwd {
                    list.iter().find(|(i, _)| *i > idx)
                } else {
                    list.iter().rev().find(|(i, _)| *i < idx)
                };
                match hit.and_then(|(i, _)| self.local_frag.get(i)) {
                    Some(f) => {
                        out.push(*f);
                        true
                    }
                    None => false,
                }
            }
            Expr::Unary(_, x) => self.fragments_of(x, idx, out, depth + 1),
            Expr::Binary(_, a, b) => {
                self.fragments_of(a, idx, out, depth + 1)
                    && self.fragments_of(b, idx, out, depth + 1)
            }
            _ => false,
        }
    }

    /// Statement indices of the labels (and `.`) that `e` refers to; false when one cannot be
    /// placed.
    fn label_stmts(
        &self,
        e: &Expr,
        idx: usize,
        stmts: &[Stmt],
        out: &mut Vec<usize>,
        depth: u32,
    ) -> bool {
        if depth > 64 {
            return false;
        }
        match e {
            Expr::Const(_) | Expr::Lit(..) => true,
            Expr::Dot => {
                out.push(idx);
                true
            }
            Expr::Symbol(n) => {
                if let Some(defs) = self.equs.get(n) {
                    let (di, eq) = defs
                        .iter()
                        .rev()
                        .find(|(i, _)| *i < idx)
                        .unwrap_or(&defs[0]);
                    return self.label_stmts(eq, *di, stmts, out, depth + 1);
                }
                match stmts
                    .iter()
                    .position(|s| matches!(&s.kind, Kind::Label(l) if l == n))
                {
                    Some(i) => {
                        out.push(i);
                        true
                    }
                    None => false,
                }
            }
            Expr::Local(n, fwd) => {
                let Some(list) = self.locals.get(n) else {
                    return false;
                };
                let hit = if *fwd {
                    list.iter().find(|(i, _)| *i > idx)
                } else {
                    list.iter().rev().find(|(i, _)| *i < idx)
                };
                match hit {
                    Some((i, _)) => {
                        out.push(*i);
                        true
                    }
                    None => false,
                }
            }
            Expr::Unary(_, x) => self.label_stmts(x, idx, stmts, out, depth + 1),
            Expr::Binary(_, x, y) => {
                self.label_stmts(x, idx, stmts, out, depth + 1)
                    && self.label_stmts(y, idx, stmts, out, depth + 1)
            }
            _ => false,
        }
    }

    /// Whether every `.space`/`.skip`/`.zero` that names a label defined later can be resolved
    /// in dependency order. Such a size is the distance between labels (or `.`), so it is only
    /// a plain constant when every statement between them has a size that does not depend on
    /// its address: instructions, data, and `.skip`/`.space`/`.zero`/`.fill` with absolute
    /// sizes; or another such `.skip` that is resolved first. Alignments, literal pool flushes,
    /// sizes computed from `.` or labels, and anything in another section are not allowed
    /// between the labels.
    fn sizes_resolvable(&self, stmts: &[Stmt]) -> bool {
        let n = self.deferred.len();
        let mut spans = Vec::new();
        for (idx, e) in &self.deferred {
            let mut at = Vec::new();
            if !self.label_stmts(e, *idx, stmts, &mut at, 0) || at.is_empty() {
                return false;
            }
            spans.push((*at.iter().min().unwrap(), *at.iter().max().unwrap()));
        }
        let deferred_at: HashMap<usize, usize> = self
            .deferred
            .iter()
            .enumerate()
            .map(|(j, (i, _))| (*i, j))
            .collect();
        let absolute = |toks: &[Token], line: usize, idx: usize, count: usize| {
            let mut cur = Cursor::new(toks, line);
            for k in 0..count {
                if k > 0 && !cur.eat(',') {
                    break;
                }
                match cur.parse_expr() {
                    Ok(e) if self.abs_value(&e, idx).is_some() => {}
                    _ => return false,
                }
            }
            true
        };
        let span_ok = |k: usize, resolved: &[bool]| {
            let (lo, hi) = spans[k];
            let sec = self.places[self.deferred[k].0].sec;
            (lo..hi).all(|s| {
                if self.places[s].sec != sec {
                    return false;
                }
                if let Some(&j) = deferred_at.get(&s) {
                    return j != k && resolved[j];
                }
                match &stmts[s].kind {
                    Kind::Label(_) | Kind::LocalLabel(_) | Kind::Insn(_) => true,
                    Kind::Directive(d, toks) => match d.as_str() {
                        ".space" | ".skip" | ".zero" => absolute(toks, stmts[s].line, s, 1),
                        ".fill" => absolute(toks, stmts[s].line, s, 2),
                        ".byte" | ".2byte" | ".hword" | ".short" | ".half" | ".word" | ".4byte"
                        | ".long" | ".int" | ".dword" | ".inst" | ".8byte" | ".quad" | ".xword"
                        | ".ascii" | ".asciz" | ".string" | ".float" | ".single" | ".double"
                        | ".global" | ".globl" | ".weak" | ".equ" | ".set" | ".arch"
                        | ".arch_extension" | ".cpu" => true,
                        _ => false,
                    },
                }
            })
        };
        let mut resolved = vec![false; n];
        loop {
            let mut progress = false;
            for k in 0..n {
                if !resolved[k] && span_ok(k, &resolved) {
                    resolved[k] = true;
                    progress = true;
                }
            }
            if !progress {
                break;
            }
        }
        resolved.iter().all(|r| *r)
    }

    /// The section-relative terms of `e`, as a coefficient per section; an empty result (after
    /// cancelling) means `e` is absolute in LLVM's sense. `Err(true)` is a value that cannot
    /// be absolute (a label under `&`, `*`, ... or a relocation); `Err(false)` a symbol that is
    /// not defined yet.
    fn rel_terms(&self, e: &Expr, idx: usize, depth: u32) -> Result<HashMap<usize, i128>, bool> {
        fn merge(
            mut a: HashMap<usize, i128>,
            b: HashMap<usize, i128>,
            sign: i128,
        ) -> HashMap<usize, i128> {
            for (k, v) in b {
                *a.entry(k).or_insert(0) += sign * v;
            }
            a.retain(|_, v| *v != 0);
            a
        }
        if depth > 64 {
            return Err(true);
        }
        let one = |sec: usize| Ok(HashMap::from([(sec, 1)]));
        match e {
            Expr::Const(_) | Expr::Lit(..) => Ok(HashMap::new()),
            Expr::Dot => one(self.places[idx].sec),
            Expr::Symbol(n) => {
                if let Some(defs) = self.equs.get(n) {
                    let (di, eq) = defs
                        .iter()
                        .rev()
                        .find(|(i, _)| *i < idx)
                        .unwrap_or(&defs[0]);
                    return self.rel_terms(eq, *di, depth + 1);
                }
                match self.labels.get(n) {
                    Some((sec, _)) => one(*sec),
                    None => Err(false),
                }
            }
            Expr::Local(n, fwd) => {
                let Some(list) = self.locals.get(n) else {
                    return Err(false);
                };
                let hit = if *fwd {
                    list.iter().find(|(i, _)| *i > idx)
                } else {
                    list.iter().rev().find(|(i, _)| *i < idx)
                };
                match hit {
                    Some((i, _)) if *i < self.places.len() && self.placed(*i) => {
                        one(self.places[*i].sec)
                    }
                    _ => Err(false),
                }
            }
            Expr::Unary('-', x) => Ok(merge(
                HashMap::new(),
                self.rel_terms(x, idx, depth + 1)?,
                -1,
            )),
            Expr::Unary('+', x) => self.rel_terms(x, idx, depth + 1),
            Expr::Unary(_, x) => {
                if self.rel_terms(x, idx, depth + 1)?.is_empty() {
                    Ok(HashMap::new())
                } else {
                    Err(true)
                }
            }
            Expr::Binary(op, x, y) => {
                let (a, b) = (
                    self.rel_terms(x, idx, depth + 1)?,
                    self.rel_terms(y, idx, depth + 1)?,
                );
                match op {
                    Bin::Add => Ok(merge(a, b, 1)),
                    Bin::Sub => Ok(merge(a, b, -1)),
                    _ if a.is_empty() && b.is_empty() => Ok(HashMap::new()),
                    _ => Err(true),
                }
            }
            _ => Err(true),
        }
    }

    /// Whether the statement at `i` has been laid out (its place is meaningful).
    fn placed(&self, i: usize) -> bool {
        self.places_done > i
    }

    /// `e` must be absolute (a constant, or a difference of labels of one section).
    fn require_absolute(&self, e: &Expr, idx: usize) -> Result<(), String> {
        match self.rel_terms(e, idx, 0) {
            Ok(t) if t.is_empty() => Ok(()),
            Err(false) => Ok(()),
            _ => Err("expected assembly-time absolute expression".into()),
        }
    }

    /// Like `const_arg`, but the value must not depend on label addresses (alignments).
    fn abs_arg(&self, cur: &mut Cursor, s: &Stmt, idx: usize) -> Result<i128, AsmError> {
        let e = cur.parse_expr()?;
        if let Some(v) = self.abs_value(&e, idx) {
            return Ok(v);
        }
        // A difference of labels of one fragment is folded as it is parsed.
        let mut frags = Vec::new();
        if self.fragments_of(&e, idx, &mut frags, 0)
            && frags.windows(2).all(|w| w[0] == w[1])
            && let Ok(v) = self.eval_expr(&e, idx, self.dot())
        {
            // Only a difference folds: the value must not move with the load address.
            self.shift.set(0x1000_0000);
            let moved = self.eval_expr(&e, idx, self.dot().wrapping_add(0x1000_0000));
            self.shift.set(0);
            if moved.is_ok_and(|w| w == v) {
                return Ok(v);
            }
        }
        Err(err(s, "expected absolute expression"))
    }

    fn pass1(&mut self, stmts: &[Stmt]) -> Result<(), AsmError> {
        for (idx, s) in stmts.iter().enumerate() {
            self.places_done = idx + 1;
            self.places[idx] = Place {
                sec: self.cur,
                off: self.secs[self.cur].size,
                size: 0,
            };
            match &s.kind {
                Kind::Label(name) => {
                    if self.labels.contains_key(name) || self.equs.contains_key(name) {
                        return Err(err(s, format!("symbol `{name}` is already defined")));
                    }
                    self.labels
                        .insert(name.clone(), (self.cur, self.secs[self.cur].size));
                    self.label_frag.insert(
                        name.clone(),
                        (self.cur, self.frag.get(&self.cur).copied().unwrap_or(0)),
                    );
                    self.label_order.push(name.clone());
                }
                Kind::LocalLabel(n) => {
                    let a = self.dot();
                    self.locals.entry(*n).or_default().push((idx, a));
                    self.local_frag.insert(
                        idx,
                        (self.cur, self.frag.get(&self.cur).copied().unwrap_or(0)),
                    );
                }
                Kind::Insn(insn) => {
                    if insn.mnemonic == "ldr"
                        && matches!(insn.ops.get(1), Some(Operand::Literal(_)))
                    {
                        self.pass1_literal(insn, idx, s)?;
                    }
                    self.places[idx].size = 4;
                    self.grow(4, s)?;
                }
                Kind::Directive(name, toks) => {
                    let size = self.pass1_directive(name, toks, idx, s)?;
                    self.places[idx].size = size;
                    // Alignment and fill directives end the current fragment.
                    if matches!(
                        name.as_str(),
                        ".align"
                            | ".p2align"
                            | ".balign"
                            | ".p2alignw"
                            | ".p2alignl"
                            | ".balignw"
                            | ".balignl"
                    ) || (matches!(name.as_str(), ".ltorg" | ".pool") && size != 0)
                    {
                        *self.frag.entry(self.cur).or_insert(0) += 1;
                    }
                }
            }
        }
        self.check_cycles(stmts)?;
        // Flush remaining pools at the end of their sections.
        for sec in 0..self.secs.len() {
            if !self.pools[sec].entries.is_empty() {
                let save = self.cur;
                self.cur = sec;
                let end = stmts.last();
                let dummy;
                let s = match end {
                    Some(s) => s,
                    None => {
                        dummy = Stmt {
                            kind: Kind::LocalLabel(0),
                            line: 0,
                            col: 0,
                        };
                        &dummy
                    }
                };
                let entries = self.flush_pool(sec, s)?;
                self.flushed.insert(usize::MAX - sec, (sec, entries));
                self.cur = save;
            }
        }
        Ok(())
    }

    /// Reject definitions that depend on themselves, even when nothing uses them.
    fn check_cycles(&self, stmts: &[Stmt]) -> Result<(), AsmError> {
        let deps_of = |top: usize| -> Vec<usize> {
            let mut deps = Vec::new();
            let mut work = vec![&self.def_exprs[&top]];
            while let Some(x) = work.pop() {
                match x {
                    Expr::Symbol(n) => {
                        if let Some(defs) = self.equs.get(n) {
                            let d = defs
                                .iter()
                                .rev()
                                .find(|(i, _)| *i < top)
                                .unwrap_or(&defs[0])
                                .0;
                            deps.push(d);
                        }
                    }
                    Expr::Unary(_, y) | Expr::Reloc(_, y) => work.push(y),
                    Expr::Binary(_, l, r) => {
                        work.push(l);
                        work.push(r);
                    }
                    _ => {}
                }
            }
            deps.sort_unstable();
            deps.dedup();
            deps
        };
        let mut order: Vec<usize> = self.def_exprs.keys().copied().collect();
        order.sort_unstable();
        // 1 = on the current path, 2 = finished.
        let mut state: HashMap<usize, u8> = HashMap::new();
        for &root in &order {
            if state.contains_key(&root) {
                continue;
            }
            let mut frames = vec![(root, deps_of(root), 0usize)];
            state.insert(root, 1);
            while let Some(f) = frames.last_mut() {
                if f.2 < f.1.len() {
                    let d = f.1[f.2];
                    f.2 += 1;
                    match state.get(&d) {
                        Some(1) => {
                            let at = &stmts[d];
                            return Err(err(
                                at,
                                "cyclic dependency: symbol is defined recursively",
                            ));
                        }
                        Some(_) => {}
                        None => {
                            state.insert(d, 1);
                            frames.push((d, deps_of(d), 0));
                        }
                    }
                } else {
                    state.insert(f.0, 2);
                    frames.pop();
                }
            }
        }
        Ok(())
    }

    fn pass1_literal(&mut self, insn: &Insn, idx: usize, s: &Stmt) -> Result<(), AsmError> {
        let (Some(Operand::Gpr(rt)), Some(Operand::Literal(e))) =
            (insn.ops.first(), insn.ops.get(1))
        else {
            return Err(err(s, "invalid operand for `ldr` with `=`"));
        };
        let _ = rt;
        if insn.ops.len() != 2 {
            return Err(err(s, "invalid operand for `ldr` with `=`"));
        }
        let constant = self.abs_value(e, idx);
        if let Some(c) = constant
            && movz_form(rt, c).is_some()
        {
            self.folded.insert(idx, c);
            return Ok(());
        }
        let size = if rt.wide { 4 } else { 8 };
        let e = &bind_dot(e, self.dot());
        let key = match (constant, e) {
            (Some(c), _) => Some(format!("c{c}")),
            (None, Expr::Symbol(n)) => Some(match self.equs.get(n) {
                // A reassigned symbol is a different symbol for each definition.
                Some(defs) => match defs.iter().rev().find(|(i, _)| *i < idx) {
                    Some((di, _)) => format!("s{n}@{di}"),
                    None => format!("s{n}@fwd"),
                },
                None => format!("s{n}"),
            }),
            // `1b`/`1f` naming the same label share an entry: key on the
            // ordinal of the definition they resolve to.
            (None, Expr::Local(n, fwd)) => {
                let seen = self.locals.get(n).map_or(0, Vec::len);
                Some(format!("l{n}#{}", seen + *fwd as usize))
            }
            _ => None,
        };
        let cur = self.cur;
        let pool = &mut self.pools[cur];
        if let Some(k) = &key
            && let Some(off) = pool.placed.get(&(k.clone(), size))
        {
            self.lit_off.insert(idx, (cur, *off));
            return Ok(());
        }
        let existing = key.as_ref().and_then(|k| {
            pool.entries
                .iter()
                .position(|p| p.key.as_ref() == Some(k) && p.size == size)
        });
        let ei = match existing {
            Some(i) => i,
            None => {
                pool.entries.push(PoolEntry {
                    expr: e.clone(),
                    constant,
                    key,
                    idx,
                    line: s.line,
                    col: s.col,
                    size,
                    off: 0,
                });
                pool.entries.len() - 1
            }
        };
        pool.refs.push((idx, ei));
        Ok(())
    }

    /// Lay out the pending pool of `sec` at the end of the section.
    fn flush_pool(&mut self, sec: usize, s: &Stmt) -> Result<Vec<PoolEntry>, AsmError> {
        let entries_taken = std::mem::take(&mut self.pools[sec].entries);
        let refs_taken = std::mem::take(&mut self.pools[sec].refs);
        let mut entries = entries_taken;
        let save = self.cur;
        self.cur = sec;
        for e in entries.iter_mut() {
            let off = self.secs[sec].size;
            let pad = (e.size - off % e.size) % e.size;
            self.grow(pad, s)?;
            e.off = self.secs[sec].size;
            self.grow(e.size, s)?;
        }
        self.cur = save;
        for e in &entries {
            if let Some(k) = &e.key {
                self.pools[sec].placed.insert((k.clone(), e.size), e.off);
            }
        }
        for (idx, ei) in refs_taken {
            self.lit_off.insert(idx, (sec, entries[ei].off));
        }
        Ok(entries)
    }

    fn pass1_directive(
        &mut self,
        name: &str,
        toks: &[Token],
        idx: usize,
        s: &Stmt,
    ) -> Result<u64, AsmError> {
        let mut cur = Cursor::new(toks, s.line);
        let mut size = 0u64;
        match name {
            ".text" => self.switch(".text", true, s)?,
            ".data" => self.switch(".data", false, s)?,
            ".bss" => self.switch(".bss", false, s)?,
            ".rodata" => self.switch(".rodata", false, s)?,
            ".section" | ".pushsection" => {
                if name == ".pushsection" {
                    self.section_stack.push(self.cur);
                }
                let (n, exec) = section_args(&mut cur)?;
                self.switch(&n, exec, s)?;
            }
            ".popsection" => {
                let Some(p) = self.section_stack.pop() else {
                    return Err(err(s, ".popsection without .pushsection"));
                };
                self.prev = Some(self.cur);
                self.cur = p;
            }
            ".previous" => {
                if let Some(p) = self.prev {
                    let c = self.cur;
                    self.cur = p;
                    self.prev = Some(c);
                }
            }
            ".global" | ".globl" | ".weak" => {
                loop {
                    match cur.peek().cloned() {
                        Some(Tok::Ident(n)) => {
                            cur.pos += 1;
                            self.globals.insert(n);
                        }
                        _ => return Err(cur.err("expected symbol name")),
                    }
                    if !cur.eat(',') {
                        break;
                    }
                }
                cur.expect_end()?;
            }
            ".equ" | ".set" => {
                let n = match cur.peek().cloned() {
                    Some(Tok::Ident(n)) => {
                        cur.pos += 1;
                        n
                    }
                    _ => return Err(cur.err("expected symbol name")),
                };
                cur.expect(',')?;
                let e = cur.parse_expr()?;
                cur.expect_end()?;
                if self.labels.contains_key(&n) {
                    return Err(err(s, format!("symbol `{n}` is already defined")));
                }
                let mut bound = bind_dot(&e, self.dot());
                if !self.equs.contains_key(&n) && mentions(&bound, &n) {
                    return Err(err(s, format!("recursive use of `{n}`")));
                }
                // Fold absolute values now so long chains stay flat.
                if let Some(v) = self.abs_value(&e, idx) {
                    bound = Expr::Const(v);
                }
                if !self.equs.contains_key(&n) {
                    // Earlier forward uses now resolve to this first definition.
                    let (old, new) = (format!("s{n}"), format!("s{n}@{idx}"));
                    for pool in &mut self.pools {
                        for e in pool
                            .entries
                            .iter_mut()
                            .filter(|e| e.key.as_ref() == Some(&old))
                        {
                            e.key = Some(new.clone());
                        }
                        let moved: Vec<_> =
                            pool.placed.keys().filter(|k| k.0 == old).cloned().collect();
                        for k in moved {
                            if let Some(v) = pool.placed.remove(&k) {
                                pool.placed.insert((new.clone(), k.1), v);
                            }
                        }
                    }
                }
                self.def_exprs.insert(idx, bound.clone());
                self.equs.entry(n).or_default().push((idx, bound));
            }
            ".byte" | ".2byte" | ".hword" | ".short" | ".half" | ".word" | ".4byte" | ".long"
            | ".int" | ".8byte" | ".quad" | ".xword" | ".dword" | ".inst" | ".float"
            | ".single" | ".double" => {
                let unit = data_unit(name);
                let mut n = 0;
                loop {
                    cur.parse_data_item(matches!(name, ".float" | ".single" | ".double"))?;
                    n += 1;
                    if !cur.eat(',') {
                        break;
                    }
                }
                cur.expect_end()?;
                size = unit * n;
                self.grow(size, s)?;
            }
            ".ascii" | ".asciz" | ".string" => {
                let mut n = 0u64;
                loop {
                    match cur.peek().cloned() {
                        Some(Tok::Str(b)) => {
                            cur.pos += 1;
                            n += b.len() as u64 + (name != ".ascii") as u64;
                        }
                        _ => return Err(cur.err("expected string")),
                    }
                    if !cur.eat(',')
                        && !(name == ".ascii" && matches!(cur.peek(), Some(Tok::Str(_))))
                    {
                        break;
                    }
                }
                cur.expect_end()?;
                size = n;
                self.grow(size, s)?;
            }
            ".space" | ".skip" | ".zero" => {
                let e = cur.parse_expr()?;
                let n = match self.eval_expr(&e, idx, self.dot()) {
                    Ok(n) => {
                        self.require_absolute(&e, idx).map_err(|m| err(s, m))?;
                        n
                    }
                    // A label defined later: assume the size of the previous layout round and
                    // check it once every label is known.
                    Err(m)
                        if m.starts_with("undefined symbol")
                            || m.starts_with("undefined local label") =>
                    {
                        self.deferred.push((idx, e));
                        self.size_hints.get(&idx).map_or(0, |h| *h as i128)
                    }
                    Err(m) => {
                        return Err(err(
                            s,
                            format!("{m} (a value known at this point is required)"),
                        ));
                    }
                };
                if cur.eat(',') {
                    let v = cur.parse_expr()?;
                    self.require_absolute(&v, idx).map_err(|m| err(s, m))?;
                }
                cur.expect_end()?;
                size = u64::try_from(n).map_err(|_| err(s, "negative size"))?;
                if size > MAX_SECTION_SIZE {
                    return Err(err(s, "size exceeds the maximum section size"));
                }
                self.grow(size, s)?;
            }
            ".fill" => {
                let count = self.const_arg(&mut cur, s, idx)?;
                let mut unit = 1;
                if cur.eat(',') {
                    unit = self.const_arg(&mut cur, s, idx)?;
                    if cur.eat(',') {
                        let v = cur.parse_expr()?;
                        self.require_absolute(&v, idx).map_err(|m| err(s, m))?;
                    }
                }
                cur.expect_end()?;
                if !(0..=8).contains(&unit) {
                    return Err(err(s, ".fill size must be between 0 and 8"));
                }
                let total = count.checked_mul(unit).filter(|t| *t >= 0);
                let total = total.ok_or_else(|| err(s, "invalid .fill size"))?;
                if total > MAX_SECTION_SIZE as i128 {
                    return Err(err(s, "size exceeds the maximum section size"));
                }
                size = total as u64;
                self.grow(size, s)?;
            }
            ".align" | ".p2align" | ".balign" | ".p2alignw" | ".p2alignl" | ".balignw"
            | ".balignl" => {
                let v = self.abs_arg(&mut cur, s, idx)?;
                let mut max = None;
                let mut has_fill = false;
                if cur.eat(',') {
                    if cur.peek() != Some(&Tok::Punct(',')) {
                        cur.parse_expr()?;
                        has_fill = true;
                    }
                    if cur.eat(',') {
                        let m = self.abs_arg(&mut cur, s, idx)?;
                        if m < 1 {
                            return Err(err(
                                s,
                                "alignment directive can never be satisfied in this many bytes",
                            ));
                        }
                        max = Some(m);
                    }
                }
                cur.expect_end()?;
                let align = align_bytes(name, v).map_err(|m| err(s, m))?;
                let off = self.secs[self.cur].size;
                let mut pad = (align - off % align) % align;
                if max.is_some_and(|m| pad as i128 > m) {
                    pad = 0;
                }
                let unit = align_unit(name);
                // LLVM lays out the full padding for `.balignw`/`.balignl` (and the
                // `.p2align` forms) but emits only whole fill units, which breaks
                // every later relocation; that case is an error here instead.
                if !pad.is_multiple_of(unit) && (has_fill || !self.secs[self.cur].exec) {
                    return Err(err(
                        s,
                        format!(
                            "alignment padding of {pad} bytes is not a multiple of the \
                             {unit}-byte fill value"
                        ),
                    ));
                }
                size = pad;
                self.grow(size, s)?;
            }
            ".ltorg" | ".pool" => {
                cur.expect_end()?;
                let sec = self.cur;
                let before = self.secs[sec].size;
                let entries = self.flush_pool(sec, s)?;
                size = self.secs[sec].size - before;
                self.flushed.insert(idx, (sec, entries));
            }
            ".arch" | ".arch_extension" | ".cpu" => {}
            ".org" => return Err(err(s, "`.org` is not supported")),
            _ if is_ignored(name) => {}
            _ => return Err(err(s, format!("unknown directive `{name}`"))),
        }
        Ok(size)
    }

    fn switch(&mut self, name: &str, exec: bool, s: &Stmt) -> Result<(), AsmError> {
        let c = self.cur;
        self.new_section(name, exec, s.line, s.col)?;
        if self.cur != c {
            self.prev = Some(c);
        }
        Ok(())
    }

    fn pass2(&mut self, stmts: &[Stmt], features: Features) -> Result<AsmOutput, AsmError> {
        let mut data: Vec<Vec<u8>> = self
            .secs
            .iter()
            .map(|s| vec![0u8; s.size as usize])
            .collect();
        let mut feats = features;
        // The word of a `movprfx` still waiting for the instruction it prefixes.
        let mut prefix: Option<u32> = None;
        for (idx, s) in stmts.iter().enumerate() {
            let p = self.places[idx];
            let dot = self.secs[p.sec].base.wrapping_add(p.off);
            match &s.kind {
                Kind::Label(_) | Kind::LocalLabel(_) => {}
                Kind::Insn(insn) => {
                    let word = self.encode_insn(insn, idx, dot, feats, s)?;
                    if let Some(pw) = prefix.take() {
                        encode::sve::movprfx_check(pw, word)
                            .map_err(|m| err(s, format!("{}: {m}", insn.mnemonic)))?;
                    }
                    if encode::sve::movprfx_word(word).is_some() {
                        prefix = Some(word);
                    }
                    put(&mut data[p.sec], p.off, &word.to_le_bytes());
                }
                Kind::Directive(name, toks) => {
                    self.pass2_directive(name, toks, idx, s, p, dot, &mut data, &mut feats)?;
                }
            }
        }
        // Pools flushed at the end of sections.
        let keys: Vec<usize> = self.flushed.keys().copied().collect();
        for k in keys {
            let (sec, entries) = self.flushed[&k].clone();
            self.emit_pool(&entries, sec, &mut data[sec])?;
        }
        let mut sections = Vec::new();
        for (sec, d) in self.secs.iter().zip(data) {
            sections.push(Section {
                name: sec.name.clone(),
                base_address: sec.base,
                data: d,
            });
        }
        let symbols = self
            .label_order
            .iter()
            .map(|n| {
                let (sec, off) = self.labels[n];
                Symbol {
                    name: n.clone(),
                    section_index: sec,
                    offset: off,
                    global: self.globals.contains(n),
                }
            })
            .collect();
        Ok(AsmOutput { sections, symbols })
    }

    fn emit_pool(
        &self,
        entries: &[PoolEntry],
        _sec: usize,
        data: &mut [u8],
    ) -> Result<(), AsmError> {
        for e in entries {
            let v = match e.constant {
                Some(c) => c,
                None => self
                    .eval_expr(&e.expr, e.idx, 0)
                    .map_err(|m| AsmError::at(e.line, e.col, m))?,
            };
            let ok = if e.size == 4 {
                (-(1i128 << 31)..(1i128 << 32)).contains(&v)
            } else {
                (-(1i128 << 63)..(1i128 << 64)).contains(&v)
            };
            if !ok {
                return Err(AsmError::at(
                    e.line,
                    e.col,
                    format!("literal pool value {v:#x} does not fit in {} bytes", e.size),
                ));
            }
            put(data, e.off, &(v as u64).to_le_bytes()[..e.size as usize]);
        }
        Ok(())
    }

    fn encode_insn(
        &self,
        insn: &Insn,
        idx: usize,
        pc: u64,
        feats: Features,
        s: &Stmt,
    ) -> Result<u32, AsmError> {
        let synthetic: Insn;
        let mut insn = insn;
        if insn.mnemonic == "ldr"
            && let (Some(Operand::Gpr(rt)), Some(Operand::Literal(_))) =
                (insn.ops.first(), insn.ops.get(1))
        {
            if let Some((imm, shift)) = self.folded.get(&idx).and_then(|c| movz_form(rt, *c)) {
                let mut ops = vec![Operand::Gpr(*rt), Operand::Expr(Expr::Const(imm as i128))];
                if shift != 0 {
                    ops.push(Operand::Shift(
                        super::parser::ExtKind::Lsl,
                        Some(Expr::Const(shift as i128)),
                    ));
                }
                synthetic = Insn {
                    mnemonic: "movz".into(),
                    ops,
                    raw: None,
                    bad_ops: None,
                };
            } else {
                let (sec, off) = self.lit_off[&idx];
                let addr = self.secs[sec].base.wrapping_add(off);
                synthetic = Insn {
                    mnemonic: "ldr".into(),
                    ops: vec![
                        Operand::Gpr(*rt),
                        Operand::Expr(Expr::Const(addr.wrapping_sub(pc) as i64 as i128)),
                    ],
                    raw: None,
                    bad_ops: None,
                };
            }
            insn = &synthetic;
        }
        let ev_pc = |e: &Expr| self.eval_val(e, idx, pc);
        let ev_sym = |e: &Expr| {
            let v = ev_pc(e)?;
            if v.addr {
                return Err(
                    "expected an absolute expression (the value of a label depends on \
                            the load address and needs a relocation)"
                        .into(),
                );
            }
            Ok(v)
        };
        let ev = |e: &Expr| {
            let v = ev_sym(e)?;
            if v.sym {
                return Err(
                    "expected an absolute expression (a difference of labels is not \
                            known when the operand is parsed)"
                        .into(),
                );
            }
            Ok(v)
        };
        let ctx = encode::Ctx {
            pc,
            feats,
            ev: &ev,
            ev_sym: &ev_sym,
            ev_pc: &ev_pc,
        };
        encode::encode(insn, &ctx).map_err(|m| err(s, format!("{}: {m}", insn.mnemonic)))
    }

    #[allow(clippy::too_many_arguments)]
    fn pass2_directive(
        &self,
        name: &str,
        toks: &[Token],
        idx: usize,
        s: &Stmt,
        p: Place,
        dot: u64,
        data: &mut [Vec<u8>],
        feats: &mut Features,
    ) -> Result<(), AsmError> {
        let mut cur = Cursor::new(toks, s.line);
        let d = &mut data[p.sec];
        match name {
            ".byte" | ".2byte" | ".hword" | ".short" | ".half" | ".word" | ".4byte" | ".long"
            | ".int" | ".8byte" | ".quad" | ".xword" | ".dword" | ".inst" => {
                let unit = data_unit(name);
                let mut off = p.off;
                loop {
                    let e = cur.parse_expr()?;
                    if name == ".inst" && self.abs_value(&e, idx).is_none() {
                        return Err(err(s, "expected constant expression"));
                    }
                    let v = self
                        .eval_expr(&e, idx, dot + (off - p.off))
                        .map_err(|m| err(s, m))?;
                    let bits = unit * 8;
                    let ok = if bits == 64 {
                        (-(1i128 << 63)..(1i128 << 64)).contains(&v)
                    } else {
                        (-(1i128 << (bits - 1))..(1i128 << bits)).contains(&v)
                    };
                    if !ok {
                        return Err(err(s, format!("value {v} is out of range for `{name}`")));
                    }
                    put(d, off, &(v as u64).to_le_bytes()[..unit as usize]);
                    off += unit;
                    if !cur.eat(',') {
                        break;
                    }
                }
            }
            ".float" | ".single" | ".double" => {
                let mut off = p.off;
                loop {
                    let f = cur.parse_data_item(true)?.unwrap_or(0.0);
                    if name == ".double" {
                        put(d, off, &f.to_le_bytes());
                        off += 8;
                    } else {
                        put(d, off, &(f as f32).to_le_bytes());
                        off += 4;
                    }
                    if !cur.eat(',') {
                        break;
                    }
                }
            }
            ".ascii" | ".asciz" | ".string" => {
                let mut off = p.off;
                while let Some(Tok::Str(b)) = cur.peek().cloned() {
                    cur.pos += 1;
                    put(d, off, &b);
                    off += b.len() as u64 + (name != ".ascii") as u64;
                    if !cur.eat(',')
                        && !(name == ".ascii" && matches!(cur.peek(), Some(Tok::Str(_))))
                    {
                        break;
                    }
                }
            }
            ".space" | ".skip" | ".zero" => {
                cur.parse_expr()?;
                if cur.eat(',') {
                    let e = cur.parse_expr()?;
                    self.require_absolute(&e, idx).map_err(|m| err(s, m))?;
                    let v = self.eval_expr(&e, idx, dot).map_err(|m| err(s, m))?;
                    for i in 0..p.size {
                        d[(p.off + i) as usize] = v as u8;
                    }
                }
            }
            ".fill" => {
                cur.parse_expr()?;
                let mut unit = 1u64;
                let mut value = 0i128;
                if cur.eat(',') {
                    let e = cur.parse_expr()?;
                    unit = self.eval_expr(&e, idx, dot).map_err(|m| err(s, m))? as u64;
                    if cur.eat(',') {
                        let e = cur.parse_expr()?;
                        self.require_absolute(&e, idx).map_err(|m| err(s, m))?;
                        value = self.eval_expr(&e, idx, dot).map_err(|m| err(s, m))?;
                    }
                }
                if unit > 0 {
                    let bytes = (value as u64).to_le_bytes();
                    let mut off = p.off;
                    while off < p.off + p.size {
                        put(d, off, &bytes[..unit as usize]);
                        off += unit;
                    }
                }
            }
            ".align" | ".p2align" | ".balign" | ".p2alignw" | ".p2alignl" | ".balignw"
            | ".balignl" => {
                cur.parse_expr()?;
                let mut fill = None;
                if cur.eat(',') && cur.peek() != Some(&Tok::Punct(',')) {
                    let e = cur.parse_expr()?;
                    fill = Some(self.eval_expr(&e, idx, dot).map_err(|m| err(s, m))?);
                }
                match fill {
                    Some(v) => {
                        let bytes = (v as u64).to_le_bytes();
                        let unit = align_unit(name) as usize;
                        for i in 0..p.size as usize {
                            d[p.off as usize + i] = bytes[i % unit];
                        }
                    }
                    None if self.secs[p.sec].exec => {
                        // Zeros up to a word boundary, then NOPs.
                        let z = ((4 - p.off % 4) % 4).min(p.size);
                        let mut off = p.off + z;
                        while off + 4 <= p.off + p.size {
                            put(d, off, &NOP.to_le_bytes());
                            off += 4;
                        }
                    }
                    None => {}
                }
            }
            ".arch" => {
                let t = rest_text(toks);
                *feats = Features::from_arch(&t).map_err(|m| err(s, m))?;
            }
            ".cpu" => {
                let t = rest_text(toks);
                let (cpu, ext) = match t.split_once('+') {
                    Some((c, e)) => (c.to_string(), Some(e.to_string())),
                    None => (t, None),
                };
                let mut f = Features::from_cpu(&cpu).map_err(|m| err(s, m))?;
                if let Some(e) = ext {
                    f = f.apply_list(&e).map_err(|m| err(s, m))?;
                }
                *feats = f;
            }
            ".arch_extension" => {
                let t = rest_text(toks);
                let (neg, n) = match t.strip_prefix("no") {
                    Some(n) if Features::NONE.enable(n).is_ok() => (true, n.to_string()),
                    _ => (false, t.clone()),
                };
                *feats = if neg {
                    feats.disable(&n)
                } else {
                    feats.enable(&n)
                }
                .map_err(|m| err(s, m))?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn rest_text(toks: &[Token]) -> String {
    let mut out = String::new();
    for t in toks {
        match &t.tok {
            Tok::Ident(n) => out.push_str(n),
            Tok::Punct(c) => out.push(*c),
            Tok::Int(v) => out.push_str(&v.to_string()),
            _ => {}
        }
    }
    out
}

fn put(data: &mut [u8], off: u64, bytes: &[u8]) {
    let off = off as usize;
    if let Some(dst) = data.get_mut(off..off + bytes.len()) {
        dst.copy_from_slice(bytes);
    }
}

fn data_unit(name: &str) -> u64 {
    match name {
        ".byte" => 1,
        ".2byte" | ".hword" | ".short" | ".half" => 2,
        ".word" | ".4byte" | ".long" | ".int" | ".inst" | ".float" | ".single" => 4,
        _ => 8,
    }
}

/// Fill unit of an alignment directive (`w`/`l` variants use 2/4 bytes).
fn align_unit(name: &str) -> u64 {
    match name.as_bytes().last() {
        Some(b'w') => 2,
        Some(b'l') => 4,
        _ => 1,
    }
}

fn align_bytes(name: &str, v: i128) -> Result<u64, String> {
    let bytes = if name.starts_with(".balign") {
        if v <= 0 || (v & (v - 1)) != 0 {
            return Err("alignment must be a power of 2".into());
        }
        v
    } else {
        if !(0..=30).contains(&v) {
            return Err("alignment out of range".into());
        }
        1i128 << v
    };
    if bytes > (1 << 30) {
        return Err("alignment too large".into());
    }
    Ok(bytes as u64)
}

fn is_ignored(name: &str) -> bool {
    matches!(
        name,
        ".type"
            | ".size"
            | ".file"
            | ".ident"
            | ".local"
            | ".hidden"
            | ".protected"
            | ".internal"
            | ".extern"
            | ".loc"
            | ".lcomm"
            | ".subsection"
            | ".addrsig"
            | ".addrsig_sym"
    ) || name.starts_with(".cfi_")
}

/// Parse `.section name[, "flags"[, @type[, ...]]]`; returns the name and whether
/// the section is executable.
fn section_args(cur: &mut Cursor) -> Result<(String, bool), AsmError> {
    let name = match cur.peek().cloned() {
        Some(Tok::Ident(n)) => {
            cur.pos += 1;
            n
        }
        Some(Tok::Str(b)) => {
            cur.pos += 1;
            String::from_utf8_lossy(&b).into_owned()
        }
        _ => return Err(cur.err("expected section name")),
    };
    let mut exec = name == ".text" || name.starts_with(".text.");
    if cur.eat(',')
        && let Some(Tok::Str(f)) = cur.peek().cloned()
    {
        exec = f.contains(&b'x');
    }
    Ok((name, exec))
}

/// Whether `ldr Rt, =expr` becomes `movz` (as LLVM does), and with which
/// immediate and shift.
fn movz_form(rt: &Gpr, c: i128) -> Option<(u64, u32)> {
    let mut imm = c as u64;
    let mut shift = 0;
    while imm > 0xffff && imm.trailing_zeros() >= 16 {
        shift += 16;
        imm >>= 16;
    }
    let max = if rt.wide { 16 } else { 48 };
    if shift <= max && imm <= 0xffff {
        Some((imm, shift))
    } else {
        None
    }
}

impl Cursor<'_> {
    /// Skip one data item (an expression or float literal); returns the float
    /// value when the item is a float literal.
    fn parse_data_item(&mut self, float: bool) -> Result<Option<f64>, AsmError> {
        // Decimal integers are accepted as floats; LLVM rejects hexadecimal ones.
        let int_val = |c: &Self, at: usize, v: i128| match c.toks[at].radix {
            None => Ok(v as f64),
            Some(Radix::Octal) => Ok(format!("{v:o}").parse::<u64>().map_or(0.0, |d| d as f64)),
            Some(_) => Err(c.err("invalid floating point literal")),
        };
        match (self.peek().cloned(), self.peek_at(1).cloned()) {
            (Some(Tok::Float(f)), _) => {
                self.pos += 1;
                Ok(Some(f))
            }
            (Some(Tok::Int(v)), _) if float => {
                let f = int_val(self, self.pos, v)?;
                self.pos += 1;
                Ok(Some(f))
            }
            (Some(Tok::Punct(c @ ('-' | '+'))), Some(Tok::Float(f))) => {
                self.pos += 2;
                Ok(Some(if c == '-' { -f } else { f }))
            }
            (Some(Tok::Punct(c @ ('-' | '+'))), Some(Tok::Int(v))) if float => {
                let f = int_val(self, self.pos + 1, v)?;
                self.pos += 2;
                Ok(Some(if c == '-' { -f } else { f }))
            }
            _ if float => Err(self.err("invalid floating point literal")),
            _ => {
                self.parse_expr()?;
                Ok(None)
            }
        }
    }
}

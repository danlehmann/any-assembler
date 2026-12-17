//! Text-level preprocessor for conditional assembly, macros and repetition.
//!
//! `.if`/`.ifdef`/`.ifc` and friends, `.macro`, `.irp`, `.irpc` and `.rept` change which
//! statements exist, so they are resolved before parsing, in source order, the way LLVM's
//! assembler does while it reads the file.  A condition is evaluated with the symbols assigned
//! so far (`.set`, `.equ`, `=`); labels count as defined (for `.ifdef`) but have no value, so a
//! condition that depends on an address is an error here (LLVM can fold some of those).
//!
//! The result is plain source text with one statement per line and a map from each line back
//! to the line of the original source, so later diagnostics point at the right place.

use std::collections::{HashMap, HashSet};

use super::lexer::{Tok, tokenize_line};
use super::parser::Cursor;
use crate::AsmError;

/// Macro instantiations may nest this deep (LLVM's default limit).
const MAX_DEPTH: usize = 20;
/// Upper bound on emitted statements.
const MAX_LINES: usize = 1 << 22;

type Line = (String, usize);

struct Macro {
    params: Vec<Param>,
    body: Vec<Line>,
}

struct Param {
    name: String,
    default: Option<String>,
    required: bool,
    vararg: bool,
}

struct Cond {
    parent_active: bool,
    taken: bool,
    active: bool,
    seen_else: bool,
}

/// A block being executed: the statements and how far it has got. A `.rept`/`.irp`/`.irpc`
/// block runs its body once per value; nesting costs heap (frames), not native stack.
struct Frame {
    stmts: Vec<Line>,
    i: usize,
    /// Open conditionals when the block started (closed again after each pass).
    open: usize,
    rep: Option<Rep>,
}

struct Rep {
    body: Vec<Line>,
    subs: Subs,
    next: usize,
    /// The value of `\@` in the body, if it has one.
    count: Option<u64>,
    line: usize,
}

enum Subs {
    Count(i128),
    List(String, Vec<String>),
}

impl Rep {
    fn next_subs(&mut self) -> Option<Vec<(String, String)>> {
        let k = self.next;
        let r = match &self.subs {
            Subs::Count(n) => ((k as i128) < *n).then(Vec::new),
            Subs::List(sym, vals) => vals.get(k).map(|v| vec![(sym.clone(), v.clone())]),
        };
        if r.is_some() {
            self.next += 1;
        }
        r
    }
}

struct Pre {
    out: Vec<Line>,
    macros: HashMap<String, Macro>,
    /// Symbols assigned so far: `None` when the value is not a known constant.
    syms: HashMap<String, Option<i128>>,
    conds: Vec<Cond>,
    instances: u64,
    /// Iterations and instantiations so far (bounds the total work).
    work: u64,
    /// An upper-case `.ENDR`/`.ENDM` left a conditional open.
    unmatched: bool,
    /// Bytes emitted.
    bytes: usize,
}

/// Bounds on the work and the output of the expansion.
const MAX_WORK: u64 = 1 << 24;
const MAX_NEST: usize = 1500;
const MAX_BYTES: usize = 256 << 20;
const MAX_STMT_LEN: usize = 1 << 20;

/// Whether a statement starts one of the directives handled here.
fn is_trigger(stmt: &str) -> bool {
    let (_, rest) = split_labels(stmt);
    let (w, _) = first_word(rest);
    let w = w.to_ascii_lowercase();
    w.starts_with(".if")
        || w == ".macro"
        || w == ".irp"
        || w == ".irpc"
        || w == ".rep"
        || w == ".rept"
}

/// Expand the directives. Returns `None` when the source has none of them.
pub fn expand(src: &str) -> Result<Option<(String, Vec<usize>)>, AsmError> {
    let mut lines = Vec::new();
    for (i, l) in src.lines().enumerate() {
        for s in split_statements(l) {
            lines.push((s, i + 1));
        }
    }
    if !lines.iter().any(|(s, _)| is_trigger(s)) {
        return Ok(None);
    }
    let mut p = Pre {
        out: Vec::new(),
        macros: HashMap::new(),
        syms: HashMap::new(),
        conds: Vec::new(),
        instances: 0,
        work: 0,
        unmatched: false,
        bytes: 0,
    };
    p.run(&lines, 0)?;
    if !p.conds.is_empty() || p.unmatched {
        return Err(AsmError::new(
            lines.last().map_or(1, |l| l.1),
            "unmatched .ifs or .elses",
        ));
    }
    let mut text = String::new();
    let mut map = Vec::with_capacity(p.out.len());
    for (s, l) in p.out {
        text.push_str(&s);
        text.push('\n');
        map.push(l);
    }
    Ok(Some((text, map)))
}

/// Split a physical line into statements, dropping comments.
fn split_statements(line: &str) -> Vec<String> {
    if line.trim_start().starts_with('#') {
        return Vec::new();
    }
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'"' {
            let start = i;
            i += 1;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(b.len());
            cur.push_str(&line[start..i]);
            continue;
        }
        if c == b'\'' {
            // A character literal: `'x'` or `'\n'`.
            let start = i;
            i += 1;
            if b.get(i) == Some(&b'\\') {
                i += 1;
            }
            if i < b.len() {
                i += line[i..].chars().next().map_or(1, char::len_utf8);
            }
            if b.get(i) == Some(&b'\'') {
                i += 1;
            }
            cur.push_str(&line[start..i.min(b.len())]);
            continue;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            break;
        }
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            match line[i + 2..].find("*/") {
                Some(p) => {
                    i += p + 4;
                    cur.push(' ');
                    continue;
                }
                None => break,
            }
        }
        if c == b';' {
            out.push(std::mem::take(&mut cur));
            i += 1;
            continue;
        }
        let ch = line[i..].chars().next().unwrap();
        cur.push(ch);
        i += ch.len_utf8();
    }
    out.push(cur);
    out.into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '.' || c == '$'
}

fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '$'
}

/// Split leading `name:` labels off a statement.
fn split_labels(stmt: &str) -> (Vec<String>, &str) {
    let mut labels = Vec::new();
    let mut rest = stmt;
    loop {
        let t = rest.trim_start();
        let n = t.find(|c: char| !is_ident_char(c)).unwrap_or(t.len());
        if n > 0 && t[n..].starts_with(':') {
            let name = &t[..n];
            if name.chars().all(|c| c.is_ascii_digit()) || name.starts_with(is_ident_start) {
                labels.push(name.to_string());
                rest = &t[n + 1..];
                continue;
            }
        }
        return (labels, t);
    }
}

/// The first word of a statement (up to whitespace or a comma) and the remainder.
fn first_word(s: &str) -> (&str, &str) {
    let n = s
        .find(|c: char| c.is_whitespace() || c == ',')
        .unwrap_or(s.len());
    (&s[..n], s[n..].trim_start())
}

/// Split at commas outside quotes, parentheses and brackets.
fn split_commas(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote = false;
    let mut prev = ' ';
    for c in s.chars() {
        if quote {
            cur.push(c);
            if c == '"' && prev != '\\' {
                quote = false;
            }
        } else if c == '"' {
            quote = true;
            cur.push(c);
        } else if c == '(' || c == '[' {
            depth += 1;
            cur.push(c);
        } else if c == ')' || c == ']' {
            depth -= 1;
            cur.push(c);
        } else if c == ',' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
        prev = c;
    }
    if !cur.trim().is_empty() || !out.is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// Characters that continue an expression across white space in a macro argument.
fn is_op(c: char) -> bool {
    "+-*/%&|^<>=!~".contains(c)
}

/// Macro arguments: separated by commas, or by white space (unless an operator joins the two
/// sides, as in `#1 + 2`). Each comes with the character offset where it starts.
fn split_macro_args(s: &str) -> Vec<(String, usize)> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut quote = false;
    let mut have = false;
    let mut after_comma = false;
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        if quote {
            cur.push(c);
            if c == '"' && chars[i.saturating_sub(2)] != '\\' {
                quote = false;
            }
            continue;
        }
        after_comma = false;
        if c == '"' {
            if !have {
                start = i - 1;
            }
            quote = true;
            have = true;
            cur.push(c);
        } else if c == '(' {
            if !have {
                start = i - 1;
            }
            depth += 1;
            have = true;
            cur.push(c);
        } else if c == ')' {
            depth -= 1;
            cur.push(c);
        } else if depth == 0 && c == ',' {
            out.push((std::mem::take(&mut cur).trim().to_string(), start));
            have = false;
            after_comma = true;
            start = i;
        } else if depth == 0 && c.is_whitespace() {
            if !have {
                continue;
            }
            let next = chars[i..].iter().find(|c| !c.is_whitespace()).copied();
            let last = cur.chars().last().unwrap_or(' ');
            match next {
                None | Some(',') => {}
                Some(n) if is_op(n) || is_op(last) => cur.push(' '),
                Some(_) => {
                    out.push((std::mem::take(&mut cur), start));
                    have = false;
                }
            }
        } else {
            if !have {
                start = i - 1;
            }
            have = true;
            cur.push(c);
        }
    }
    if have || after_comma {
        out.push((cur.trim().to_string(), start));
    }
    out
}

fn err(line: usize, m: impl Into<String>) -> AsmError {
    AsmError::new(line, m)
}

/// Replace `\name`, `\@` and `\()` in `text`.
fn substitute(text: &str, names: &[(&str, &str)], instance: Option<u64>) -> String {
    let mut out = String::new();
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.peek().copied() {
            Some((_, '@')) if instance.is_some() => {
                it.next();
                out.push_str(&instance.unwrap_or(0).to_string());
            }
            Some((_, '(')) if text[i..].starts_with("\\()") => {
                it.next();
                it.next();
            }
            Some((j, ch)) if is_ident_char(ch) => {
                let end = text[j..]
                    .find(|c: char| !is_ident_char(c))
                    .map_or(text.len(), |n| j + n);
                let word = &text[j..end];
                // The whole word must name a parameter.
                match names.iter().find(|(n, _)| *n == word) {
                    Some((n, v)) => {
                        out.push_str(v);
                        for _ in 0..n.chars().count() {
                            it.next();
                        }
                    }
                    None => out.push('\\'),
                }
            }
            _ => out.push('\\'),
        }
    }
    out
}

impl Pre {
    fn active(&self) -> bool {
        self.conds.last().is_none_or(|c| c.active)
    }

    fn emit(&mut self, s: String, line: usize) -> Result<(), AsmError> {
        self.bytes += s.len() + 1;
        if self.out.len() >= MAX_LINES || self.bytes > MAX_BYTES {
            return Err(err(line, "expansion is too large"));
        }
        self.out.push((s, line));
        Ok(())
    }

    fn eval(&self, expr: &str, line: usize) -> Result<i128, AsmError> {
        let toks = tokenize_line(expr, line)?;
        let toks = toks
            .into_iter()
            .next()
            .filter(|t| !t.is_empty())
            .ok_or_else(|| err(line, "expected absolute expression"))?;
        if toks.iter().any(|t| t.tok == Tok::Ident(".".into())) {
            return Err(err(line, "expected absolute expression"));
        }
        if toks.iter().any(|t| t.tok == Tok::Punct('=')) {
            return Err(err(line, "expected newline"));
        }
        let mut cur = Cursor::new(&toks, line);
        let e = cur.parse_expr()?;
        cur.expect_end()?;
        let sym = |n: &str| self.syms.get(n).copied().flatten();
        super::asm::eval_env(&e, &sym).map_err(|_| err(line, "expected absolute expression"))
    }

    fn assign(&mut self, name: &str, expr: &str, line: usize) {
        let v = self.eval(expr, line).ok();
        self.syms.insert(name.to_string(), v);
    }

    /// Find the end of a block opened at `stmts[start]`: the index of the matching closer.
    fn block_end(stmts: &[Line], start: usize, opens: &[&str], close: &[&str]) -> Option<usize> {
        let mut depth = 1;
        for (j, (s, _)) in stmts.iter().enumerate().skip(start + 1) {
            // Closers are recognised only as the first word, in lower case, as in LLVM.
            let (w, _) = first_word(s);
            if opens.contains(&w) {
                depth += 1;
            } else if close.contains(&w) {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
        }
        None
    }

    fn run(&mut self, stmts: &[Line], depth: usize) -> Result<(), AsmError> {
        let mut frames = vec![Frame {
            stmts: stmts.to_vec(),
            i: 0,
            open: self.conds.len(),
            rep: None,
        }];
        while let Some(top) = frames.len().checked_sub(1) {
            if frames[top].i >= frames[top].stmts.len() {
                let fr = &mut frames[top];
                let Some(rep) = fr.rep.as_mut() else {
                    frames.pop();
                    continue;
                };
                self.conds.truncate(fr.open);
                match rep.next_subs() {
                    Some(sub) => {
                        self.work += 1;
                        if self.work > MAX_WORK {
                            return Err(err(rep.line, "expansion is too large"));
                        }
                        let names: Vec<(&str, &str)> =
                            sub.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
                        fr.stmts = expand_body(&rep.body, &names, rep.count, rep.line)?;
                        fr.i = 0;
                    }
                    None => {
                        frames.pop();
                    }
                }
                continue;
            }
            let (text, line) = frames[top].stmts[frames[top].i].clone();
            frames[top].i += 1;
            let i = frames[top].i;
            let (labels, rest) = split_labels(&text);
            let (w, args) = first_word(rest);
            let lw = w.to_ascii_lowercase();
            // Conditional directives are processed whether or not the region is active.
            if let Some(()) = self.conditional(&lw, args, line)? {
                continue;
            }
            if !self.active() {
                continue;
            }
            for l in &labels {
                self.syms.entry(l.clone()).or_insert(None);
                self.emit(format!("{l}:"), line)?;
            }
            if rest.is_empty() {
                continue;
            }
            let upper_endr = w != ".endr" && w.eq_ignore_ascii_case(".endr");
            let upper_endm = w != ".endm"
                && w != ".endmacro"
                && (w.eq_ignore_ascii_case(".endm") || w.eq_ignore_ascii_case(".endmacro"));
            match lw.as_str() {
                ".macro" => {
                    let end = Self::block_end(
                        &frames[top].stmts,
                        i - 1,
                        &[".macro"],
                        &[".endm", ".endmacro"],
                    )
                    .ok_or_else(|| err(line, "no matching '.endmacro' in definition"))?;
                    self.define_macro(args, &frames[top].stmts[i..end], line)?;
                    frames[top].i = end + 1;
                }
                _ if w == ".endm" || w == ".endmacro" => {
                    return Err(err(
                        line,
                        "unexpected '.endm' in file, no current macro definition",
                    ));
                }
                // `.exitm`, and an upper-case `.ENDR` (not a block terminator), end the
                // innermost repetition, or else the macro they are in.
                _ if lw == ".exitm" || upper_endr || upper_endm => {
                    let upper = upper_endr || upper_endm;
                    let target = frames.iter().rposition(|f| f.rep.is_some());
                    if upper && self.conds.len() > target.map_or(frames[0].open, |p| frames[p].open)
                    {
                        // LLVM leaves the conditional open and reports it at the end.
                        self.unmatched = true;
                    }
                    if let Some(p) = target {
                        if !upper {
                            self.conds.truncate(frames[p].open);
                        }
                        frames.truncate(p);
                        continue;
                    }
                    if depth == 0 {
                        return Err(err(
                            line,
                            if upper_endr {
                                "unmatched '.endr' directive".to_string()
                            } else if upper_endm {
                                format!("unexpected '{w}' in file, no current macro definition")
                            } else {
                                "unexpected '.exitm' outside of a macro".to_string()
                            },
                        ));
                    }
                    return Ok(());
                }
                ".purgem" => {
                    let n = args.trim();
                    if self.macros.remove(n).is_none() {
                        return Err(err(line, format!("macro '{n}' is not defined")));
                    }
                }
                ".rept" | ".rep" | ".irp" | ".irpc" => {
                    let end = Self::block_end(
                        &frames[top].stmts,
                        i - 1,
                        &[".rept", ".rep", ".irp", ".irpc"],
                        &[".endr"],
                    )
                    .ok_or_else(|| err(line, format!("no matching '.endr' for {lw}")))?;
                    let body = frames[top].stmts[i..end].to_vec();
                    frames[top].i = end + 1;
                    if frames.len() >= MAX_NEST {
                        return Err(err(line, "repetition blocks are nested too deeply"));
                    }
                    let rep = self.repeat_setup(&lw, args, body, line)?;
                    frames.push(Frame {
                        stmts: Vec::new(),
                        i: 0,
                        open: self.conds.len(),
                        rep: Some(rep),
                    });
                }
                _ if w == ".endr" => return Err(err(line, "unexpected '.endr' in file")),
                ".set" | ".equ" | ".equiv" | ".eqv" => {
                    let parts = split_commas(args);
                    if parts.len() == 2 {
                        self.assign(&parts[0], &parts[1], line);
                    }
                    self.emit(rest.to_string(), line)?;
                }
                _ => {
                    if let Some(m) = self.macros.get(w) {
                        let params: Vec<(String, Option<String>, bool, bool)> = m
                            .params
                            .iter()
                            .map(|p| (p.name.clone(), p.default.clone(), p.required, p.vararg))
                            .collect();
                        let body = m.body.clone();
                        let name = w.to_string();
                        self.invoke(&name, &params, &body, args, line, depth)?;
                        continue;
                    }
                    // `name = expr`
                    let n = rest.find(|c: char| !is_ident_char(c)).unwrap_or(rest.len());
                    let after = rest[n..].trim_start();
                    if n > 0
                        && is_plain_ident(&rest[..n])
                        && let Some(r) = after.strip_prefix('=')
                        && !r.starts_with('=')
                    {
                        self.assign(&rest[..n], r, line);
                    }
                    self.emit(rest.to_string(), line)?;
                }
            }
        }
        Ok(())
    }

    /// Handle `.if*`/`.else*`/`.endif`. Returns `Some(())` when the statement was one.
    fn conditional(&mut self, w: &str, args: &str, line: usize) -> Result<Option<()>, AsmError> {
        let kind = match w {
            ".if" | ".ifne" | ".ifeq" | ".ifge" | ".ifgt" | ".ifle" | ".iflt" | ".ifdef"
            | ".ifndef" | ".ifnotdef" | ".ifc" | ".ifnc" | ".ifeqs" | ".ifnes" | ".ifb"
            | ".ifnb" => true,
            ".elseif" => false,
            ".else" => {
                let Some(c) = self.conds.last_mut() else {
                    return Err(err(
                        line,
                        "Encountered a .else that doesn't follow  an .if or an .elseif",
                    ));
                };
                if c.seen_else {
                    return Err(err(
                        line,
                        "Encountered a .else that doesn't follow  an .if or an .elseif",
                    ));
                }
                c.seen_else = true;
                c.active = c.parent_active && !c.taken;
                c.taken |= c.active;
                return Ok(Some(()));
            }
            ".endif" => {
                if self.conds.pop().is_none() {
                    return Err(err(
                        line,
                        "Encountered a .endif that doesn't follow an .if or .else",
                    ));
                }
                return Ok(Some(()));
            }
            _ => return Ok(None),
        };
        if kind {
            let parent = self.active();
            let value = if parent {
                self.test(w, args, line)?
            } else {
                false
            };
            self.conds.push(Cond {
                parent_active: parent,
                taken: value,
                active: parent && value,
                seen_else: false,
            });
        } else {
            let Some(c) = self.conds.last() else {
                return Err(err(
                    line,
                    "Encountered a .elseif that doesn't follow an .if or an .elseif",
                ));
            };
            if c.seen_else {
                return Err(err(line, "Encountered a .elseif that follows a .else"));
            }
            let (parent, taken) = (c.parent_active, c.taken);
            let value = if parent && !taken {
                self.eval(args, line)? != 0
            } else {
                false
            };
            let c = self.conds.last_mut().unwrap();
            c.active = parent && !taken && value;
            c.taken |= c.active;
        }
        Ok(Some(()))
    }

    fn test(&self, w: &str, args: &str, line: usize) -> Result<bool, AsmError> {
        Ok(match w {
            ".if" | ".ifne" => self.eval(args, line)? != 0,
            ".ifeq" => self.eval(args, line)? == 0,
            ".ifge" => self.eval(args, line)? >= 0,
            ".ifgt" => self.eval(args, line)? > 0,
            ".ifle" => self.eval(args, line)? <= 0,
            ".iflt" => self.eval(args, line)? < 0,
            ".ifdef" | ".ifndef" | ".ifnotdef" => {
                let n = args.trim();
                if !is_plain_ident(n) {
                    return Err(err(line, format!("expected identifier after '{w}'")));
                }
                self.syms.contains_key(n) == (w == ".ifdef")
            }
            ".ifb" => args.trim().is_empty(),
            ".ifnb" => !args.trim().is_empty(),
            _ => {
                let Some((p0, p1)) = args.split_once(',') else {
                    return Err(err(
                        line,
                        format!("expected comma after first string for {w}"),
                    ));
                };
                let parts = [p0.trim().to_string(), p1.trim().to_string()];
                if w.ends_with('s')
                    && !parts
                        .iter()
                        .all(|p| p.len() >= 2 && p.starts_with('"') && p.ends_with('"'))
                {
                    return Err(err(line, "expected string"));
                }
                let strip = |s: &str| {
                    let s = s.trim();
                    s.strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .unwrap_or(s)
                        .to_string()
                };
                let same = if w.ends_with('s') {
                    strip(&parts[0]) == strip(&parts[1])
                } else {
                    parts[0].trim() == parts[1].trim()
                };
                if w == ".ifc" || w == ".ifeqs" {
                    same
                } else {
                    !same
                }
            }
        })
    }

    fn define_macro(&mut self, args: &str, body: &[Line], line: usize) -> Result<(), AsmError> {
        let (name, rest) = first_word(args);
        if name.is_empty() {
            return Err(err(line, "unexpected token in '.macro' directive"));
        }
        let rest = rest.strip_prefix(',').unwrap_or(rest).trim();
        let rest = &squeeze_equals(rest);
        if self.macros.contains_key(name) {
            return Err(err(line, format!("macro '{name}' is already defined")));
        }
        let mut params = Vec::new();
        let mut seen = HashSet::new();
        let toks: Vec<String> = if rest.contains(',') {
            split_commas(rest)
        } else {
            rest.split_whitespace().map(str::to_string).collect()
        };
        for t in toks {
            let (decl, default) = match t.split_once('=') {
                Some((d, v)) => (d.trim(), Some(v.trim().to_string())),
                None => (t.trim(), None),
            };
            let (pname, qual) = match decl.split_once(':') {
                Some((n, q)) => (n.trim(), q.trim()),
                None => (decl, ""),
            };
            if pname.is_empty() || !pname.chars().all(is_ident_char) {
                return Err(err(line, "expected identifier in '.macro' directive"));
            }
            if !matches!(qual, "" | "req" | "vararg") {
                return Err(err(line, format!("invalid operand qualifier '{qual}'")));
            }
            if !seen.insert(pname.to_string()) {
                return Err(err(
                    line,
                    format!("macro '{name}' has multiple parameters named '{pname}'"),
                ));
            }
            if params.last().is_some_and(|p: &Param| p.vararg) {
                return Err(err(
                    line,
                    format!(
                        "vararg parameter '{}' should be the last parameter",
                        params.last().unwrap().name
                    ),
                ));
            }
            params.push(Param {
                name: pname.to_string(),
                default,
                required: qual == "req",
                vararg: qual == "vararg",
            });
        }
        self.macros.insert(
            name.to_string(),
            Macro {
                params,
                body: body.to_vec(),
            },
        );
        Ok(())
    }

    fn invoke(
        &mut self,
        name: &str,
        params: &[(String, Option<String>, bool, bool)],
        body: &[Line],
        args: &str,
        line: usize,
        depth: usize,
    ) -> Result<(), AsmError> {
        if depth >= MAX_DEPTH {
            return Err(err(
                line,
                "macros cannot be nested more than 20 levels deep",
            ));
        }
        let given = split_macro_args(args);
        let arg_chars: Vec<char> = args.chars().collect();
        let mut values: Vec<Option<String>> = vec![None; params.len()];
        let mut pos = 0;
        // Named arguments (`name=value`) may appear anywhere.
        let mut positional = Vec::new();
        for a in given {
            if let Some((n, v)) = a.0.split_once('=')
                && let Some(k) = params.iter().position(|p| p.0 == n.trim())
            {
                values[k] = Some(v.trim().to_string());
                continue;
            }
            positional.push(a);
        }
        let mut positional = positional.into_iter();
        while pos < params.len() {
            if values[pos].is_none() {
                if params[pos].3 {
                    // A vararg keeps the raw text of the remaining arguments.
                    if let Some((_, st)) = positional.next() {
                        values[pos] = Some(
                            arg_chars[st..]
                                .iter()
                                .collect::<String>()
                                .trim()
                                .to_string(),
                        );
                    }
                    positional.by_ref().for_each(drop);
                } else if let Some((v, _)) = positional.next() {
                    values[pos] = Some(v);
                }
            }
            pos += 1;
        }
        if positional.next().is_some() {
            return Err(err(line, "too many positional arguments"));
        }
        let mut subst: Vec<(&str, String)> = Vec::new();
        for (p, v) in params.iter().zip(values) {
            let v = match v {
                Some(v) if !v.is_empty() => v,
                _ => {
                    if p.2 {
                        return Err(err(
                            line,
                            format!(
                                "missing value for required parameter '{}' in macro '{name}'",
                                p.0
                            ),
                        ));
                    }
                    p.1.clone().unwrap_or_default()
                }
            };
            let v = if p.3 {
                v
            } else {
                v.strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .map(str::to_string)
                    .unwrap_or(v)
            };
            subst.push((p.0.as_str(), v));
        }
        let names: Vec<(&str, &str)> = subst.iter().map(|(n, v)| (*n, v.as_str())).collect();
        let instance = self.instances;
        self.instances += 1;
        self.work += 1;
        if self.work > MAX_WORK {
            return Err(err(line, "expansion is too large"));
        }
        let expanded = expand_body(body, &names, Some(instance), line)?;
        // `.exitm` ends only this instantiation, even from inside a conditional.
        let open = self.conds.len();
        self.run(&expanded, depth + 1)?;
        self.conds.truncate(open);
        Ok(())
    }

    fn repeat_setup(
        &mut self,
        kind: &str,
        args: &str,
        body: Vec<Line>,
        line: usize,
    ) -> Result<Rep, AsmError> {
        // `\@` in `.irp`/`.irpc` is the current macro instantiation count; `.rept` has none.
        let count = (kind != ".rept" && kind != ".rep").then_some(self.instances);
        let subs = match kind {
            ".rept" | ".rep" => {
                let n = self.eval(args, line)?;
                if n < 0 {
                    return Err(err(line, "negative count for .rept"));
                }
                Subs::Count(n)
            }
            ".irp" => {
                let parts = split_commas(args);
                let Some((sym, vals)) = parts.split_first() else {
                    return Err(err(line, "expected symbol name in '.irp' directive"));
                };
                if !args.contains(',') {
                    return Err(err(line, "expected comma"));
                }
                let mut vals: Vec<String> = vals
                    .iter()
                    .map(|v| {
                        v.strip_prefix('"')
                            .and_then(|v| v.strip_suffix('"'))
                            .unwrap_or(v)
                            .to_string()
                    })
                    .collect();
                while vals.last().is_some_and(String::is_empty) {
                    vals.pop();
                }
                Subs::List(sym.clone(), vals)
            }
            _ => {
                let Some((sym, rest)) = args.split_once(',') else {
                    return Err(err(line, "expected comma"));
                };
                let (sym, rest) = (sym.trim(), rest.trim());
                if sym.is_empty() {
                    return Err(err(line, "expected symbol name in '.irpc' directive"));
                }
                let rest = rest
                    .strip_prefix('"')
                    .and_then(|r| r.strip_suffix('"'))
                    .unwrap_or(rest);
                if rest.is_empty() || (rest.contains(char::is_whitespace) && !args.contains('"')) {
                    return Err(err(line, "unexpected token in '.irpc' directive"));
                }
                Subs::List(
                    sym.to_string(),
                    rest.chars().map(|c| c.to_string()).collect(),
                )
            }
        };
        Ok(Rep {
            body,
            subs,
            next: 0,
            count,
            line,
        })
    }
}

/// Drop white space around `=` outside quotes (`a = 1` is `a=1`).
fn squeeze_equals(s: &str) -> String {
    let mut out = String::new();
    let mut quote = false;
    for c in s.chars() {
        if c == '"' {
            quote = !quote;
        }
        if c == '=' && !quote {
            while out.ends_with(' ') {
                out.pop();
            }
            out.push('=');
            continue;
        }
        if c == ' ' && !quote && out.ends_with('=') {
            continue;
        }
        out.push(c);
    }
    out
}

/// Substitute parameters in a body and split it into statements.
fn expand_body(
    body: &[Line],
    names: &[(&str, &str)],
    instance: Option<u64>,
    line: usize,
) -> Result<Vec<Line>, AsmError> {
    let mut out = Vec::new();
    for (s, l) in body {
        let text = substitute(s, names, instance);
        if text.len() > MAX_STMT_LEN {
            return Err(err(line, "macro expansion is too large"));
        }
        for piece in split_statements(&text) {
            out.push((piece, *l));
        }
    }
    Ok(out)
}

fn is_plain_ident(s: &str) -> bool {
    !s.is_empty() && s.starts_with(is_ident_start) && s.chars().all(is_ident_char)
}

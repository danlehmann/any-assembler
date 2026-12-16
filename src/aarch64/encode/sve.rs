//! SVE, SVE2 and SME encoders, driven by a table generated from LLVM.
//!
//! `src/aarch64/sve_table.txt` is written by `tools/aarch64_sve`: every instruction form LLVM's
//! disassembler knows (decoded without aliases) with the operand bits, the fixed opcode bits and
//! the features it requires; plus alias forms (`mov z0.s, p0/m, z1.s` is `sel ...`) with the
//! operand mapping to their base form.
//!
//! Operands are not parsed into [`Operand`](crate::aarch64::parser::Operand)s: the raw tokens of
//! the statement are reduced to a *shape* (the operand text with every variable number replaced by
//! a placeholder, e.g. `<z>.s, <p>/m, <z>.s, <imm>`) and the placeholder values.  The table is
//! keyed by (mnemonic, shape); the same reduction is done by `tools/aarch64_sve/shapes.py`.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use super::{Ctx, R, Val, logical_imm};
use crate::aarch64::features::Features;
use crate::aarch64::lexer::{Radix, Tok, Token};
use crate::aarch64::parser::{Cursor, Expr};

const TABLE: &str = include_str!("../sve_table.txt");

/// What register 31 means in an `x`/`w` operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum R31 {
    Zr,
    Sp,
    None,
}

/// How an immediate must be written: `#5` (`Hash`), `5` (`Bare`), or either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Hash,
    Bare,
    Either,
}

#[derive(Debug, Clone)]
struct Field {
    style: Style,
    /// An integer literal may stand for a floating point operand.
    int_ok: bool,
    /// A negative immediate is accepted as its element-sized two's complement.
    neg_ok: bool,
    kind: Kind,
}

#[derive(Debug, Clone)]
enum Kind {
    Const(i128),
    /// A fixed floating point operand (`#0.0`).
    ConstF(f64),
    /// `value = bias + sum(weight)` over the bits that are set.
    Lin {
        kind: String,
        bias: i128,
        bits: Vec<(u8, i64)>,
        r31: R31,
    },
    /// Operand values mapped to already-positioned bits.
    Enum {
        ints: Vec<(i128, u32)>,
        floats: Vec<(f64, u32)>,
    },
    /// A 13-bit logical immediate at bits 17..5.
    Bimm,
}

#[derive(Debug, Clone)]
enum Req {
    Atom(Option<Features>),
    And(Vec<Req>),
    Or(Vec<Req>),
}

impl Req {
    fn eval(&self, f: Features) -> bool {
        match self {
            Req::Atom(Some(a)) => f.contains(*a),
            Req::Atom(None) => false,
            Req::And(v) => v.iter().all(|r| r.eval(f)),
            Req::Or(v) => v.iter().any(|r| r.eval(f)),
        }
    }
}

#[derive(Debug, Clone)]
struct Form {
    opcode: u32,
    req: Req,
    req_text: String,
    fields: Vec<Field>,
}

/// What follows a `movprfx` (probed from LLVM): the element sizes a predicated prefix may have
/// (bit n: size 8<<n; 0 means only the unpredicated prefix) and the fields that must differ from
/// the destination.
#[derive(Debug, Clone)]
struct Mp {
    esz: u8,
    noalias: Vec<usize>,
}

fn parse_mp(s: &str) -> Option<Mp> {
    let (e, n) = s.split_once(':')?;
    Some(Mp {
        esz: u8::from_str_radix(e, 16).ok()?,
        noalias: n
            .split(',')
            .filter(|x| !x.is_empty())
            .map(|x| x.parse().ok())
            .collect::<Option<Vec<_>>>()?,
    })
}

/// A prefixable form as matched against an encoded word.
struct MpForm {
    mask: u32,
    opcode: u32,
    esz: u8,
    /// Governing predicate field.
    pg: Option<Vec<(u8, i64)>>,
    /// Fields (bias, bits) that must differ from the destination.
    noalias: Vec<(i128, Vec<(u8, i64)>)>,
}

#[derive(Debug, Clone)]
enum Src {
    Arg(usize),
    Const(i128),
}

#[derive(Debug, Clone)]
struct Alias {
    base_mnemonic: String,
    base_shape: String,
    map: Vec<Src>,
}

struct Table {
    forms: HashMap<(String, String), Vec<Form>>,
    aliases: HashMap<(String, String), Vec<Alias>>,
    mnemonics: HashSet<String>,
    keywords: HashSet<String>,
    mp_forms: Vec<MpForm>,
}

/// Parse LLVM's "instruction requires" text: items are ANDed, `a or b` groups bind tighter than
/// the juxtaposition, and `( ... and ... or ... )` groups are explicit.
fn parse_req(text: &str) -> Req {
    if text == "-" {
        return Req::And(Vec::new());
    }
    let mut toks: Vec<String> = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c == '(' || c == ')' || c == ' ' {
            if !cur.is_empty() {
                toks.push(std::mem::take(&mut cur));
            }
            if c != ' ' {
                toks.push(c.to_string());
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        toks.push(cur);
    }
    fn term(t: &[String], p: &mut usize) -> Req {
        let tok = t[*p].clone();
        *p += 1;
        if tok == "(" {
            let mut alts = Vec::new();
            let mut cur = Vec::new();
            while *p < t.len() && t[*p] != ")" {
                if t[*p] == "or" {
                    alts.push(Req::And(std::mem::take(&mut cur)));
                    *p += 1;
                } else if t[*p] == "and" {
                    *p += 1;
                } else {
                    cur.push(term(t, p));
                }
            }
            alts.push(Req::And(cur));
            *p += 1;
            Req::Or(alts)
        } else {
            Req::Atom(Features::lookup(&tok).ok())
        }
    }
    let mut p = 0;
    let mut items = Vec::new();
    while p < toks.len() {
        let mut terms = vec![term(&toks, &mut p)];
        while p < toks.len() && toks[p] == "or" {
            p += 1;
            terms.push(term(&toks, &mut p));
        }
        items.push(if terms.len() == 1 {
            terms.remove(0)
        } else {
            Req::Or(terms)
        });
    }
    Req::And(items)
}

fn parse_field(s: &str) -> Option<Field> {
    let (s, neg_ok) = match s.strip_suffix("+n") {
        Some(b) => (b, true),
        None => (s, false),
    };
    let (s, int_ok) = match s.strip_suffix("+i") {
        Some(b) => (b, true),
        None => (s, false),
    };
    let (body, style) = match s.rsplit_once('^') {
        Some((b, "h")) => (b, Style::Hash),
        Some((b, "b")) => (b, Style::Bare),
        _ => (s, Style::Either),
    };
    Some(Field {
        style,
        int_ok,
        neg_ok,
        kind: parse_kind(body)?,
    })
}

fn parse_kind(s: &str) -> Option<Kind> {
    let mut it = s.split(':');
    match it.next()? {
        "c" => {
            let v = it.next()?;
            match v.parse::<i128>() {
                Ok(i) => Some(Kind::Const(i)),
                Err(_) => Some(Kind::ConstF(v.parse().ok()?)),
            }
        }
        "l" => {
            let kind = it.next()?.to_string();
            let bias = it.next()?.parse().ok()?;
            let bits = it
                .next()?
                .split(',')
                .filter(|x| !x.is_empty())
                .map(|b| {
                    let (p, w) = b.split_once('/')?;
                    Some((p.parse().ok()?, w.parse().ok()?))
                })
                .collect::<Option<Vec<_>>>()?;
            let r31 = match it.next() {
                Some("z") => R31::Zr,
                Some("s") => R31::Sp,
                _ => R31::None,
            };
            Some(Kind::Lin {
                kind,
                bias,
                bits,
                r31,
            })
        }
        "e" => {
            let _kind = it.next()?;
            let (mut ints, mut floats) = (Vec::new(), Vec::new());
            for e in it.next()?.split(',') {
                let (v, b) = e.split_once('=')?;
                let bits = u32::from_str_radix(b, 16).ok()?;
                match v.parse::<i128>() {
                    Ok(i) => ints.push((i, bits)),
                    Err(_) => floats.push((v.parse().ok()?, bits)),
                }
            }
            Some(Kind::Enum { ints, floats })
        }
        "b" => Some(Kind::Bimm),
        _ => None,
    }
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = Table {
            forms: HashMap::new(),
            aliases: HashMap::new(),
            // `eon` has only an immediate form that is an alias of `eor`.
            mnemonics: HashSet::from(["eon".to_string()]),
            keywords: HashSet::new(),
            mp_forms: Vec::new(),
        };
        for line in TABLE.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            match c.first() {
                Some(&"F") if c.len() == 6 || c.len() == 7 => {
                    let fields: Option<Vec<Field>> = if c[5].is_empty() {
                        Some(Vec::new())
                    } else {
                        c[5].split(';').map(parse_field).collect()
                    };
                    let (Some(fields), Ok(opcode)) = (fields, u32::from_str_radix(c[3], 16)) else {
                        continue;
                    };
                    t.mnemonics.insert(c[1].to_string());
                    for w in shape_words(c[2]) {
                        t.keywords.insert(w);
                    }
                    let mp = c.get(6).and_then(|x| parse_mp(x));
                    if let Some(m) = &mp {
                        t.mp_forms.push(mp_form(opcode, &fields, m));
                    }
                    t.forms
                        .entry((c[1].to_string(), c[2].to_string()))
                        .or_default()
                        .push(Form {
                            opcode,
                            req: parse_req(c[4]),
                            req_text: c[4].to_string(),
                            fields,
                        });
                }
                Some(&"A") if c.len() == 6 => {
                    let map: Option<Vec<Src>> = c[5]
                        .split(',')
                        .map(|m| {
                            if let Some(n) = m.strip_prefix('a') {
                                Some(Src::Arg(n.parse().ok()?))
                            } else {
                                Some(Src::Const(m.strip_prefix('c')?.parse().ok()?))
                            }
                        })
                        .collect();
                    let Some(map) = map else { continue };
                    t.mnemonics.insert(c[1].to_string());
                    for w in shape_words(c[2]) {
                        t.keywords.insert(w);
                    }
                    t.aliases
                        .entry((c[1].to_string(), c[2].to_string()))
                        .or_default()
                        .push(Alias {
                            base_mnemonic: c[3].to_string(),
                            base_shape: c[4].to_string(),
                            map,
                        });
                }
                _ => {}
            }
        }
        t
    })
}

fn mp_form(opcode: u32, fields: &[Field], m: &Mp) -> MpForm {
    let mut var = 0u32;
    for f in fields {
        match &f.kind {
            Kind::Lin { bits, .. } => bits.iter().for_each(|(p, _)| var |= 1 << p),
            Kind::Enum { ints, floats } => {
                ints.iter().for_each(|(_, b)| var |= b);
                floats.iter().for_each(|(_, b)| var |= b);
            }
            Kind::Bimm => var |= 0x3ffe0,
            _ => {}
        }
    }
    let lin = |f: &Field| match &f.kind {
        Kind::Lin {
            bits, bias, kind, ..
        } => Some((kind.clone(), *bias, bits.clone())),
        _ => None,
    };
    MpForm {
        mask: !var,
        opcode,
        esz: m.esz,
        pg: fields
            .iter()
            .filter_map(lin)
            .find(|(k, _, _)| k == "p")
            .map(|(_, _, b)| b),
        noalias: m
            .noalias
            .iter()
            .filter_map(|&j| fields.get(j).and_then(lin))
            .map(|(_, bias, b)| (bias, b))
            .collect(),
    }
}

fn field_of(word: u32, bias: i128, bits: &[(u8, i64)]) -> i128 {
    bias + bits
        .iter()
        .filter(|(p, _)| word >> p & 1 != 0)
        .map(|(_, w)| *w as i128)
        .sum::<i128>()
}

/// Whether `word` is a `movprfx`: the destination, and the (size bit, governing predicate) of a
/// predicated one.
pub fn movprfx_word(word: u32) -> Option<(u32, Option<(u32, u32)>)> {
    if word & 0xffff_fc00 == 0x0420_bc00 {
        Some((word & 31, None))
    } else if word & 0xff3e_e000 == 0x0410_2000 {
        Some((word & 31, Some((1 << (word >> 22 & 3), word >> 10 & 7))))
    } else {
        None
    }
}

/// LLVM's checks of the instruction `word` following the `movprfx` `prefix`.
pub fn movprfx_check(prefix: u32, word: u32) -> Result<(), String> {
    let Some((dst, pred)) = movprfx_word(prefix) else {
        return Ok(());
    };
    let unpredictable = |m: &str| Err(format!("instruction is unpredictable when following a {m}"));
    let Some(f) = table().mp_forms.iter().find(|f| word & f.mask == f.opcode) else {
        return unpredictable("movprfx, suggest replacing movprfx with mov");
    };
    if word & 31 != dst {
        return unpredictable("movprfx writing to a different destination");
    }
    if f.noalias
        .iter()
        .any(|(b, bits)| field_of(word, *b, bits) == dst as i128)
    {
        return unpredictable("movprfx and destination also used as non-destructive source");
    }
    if let Some((size, pg)) = pred {
        if f.esz == 0 {
            return unpredictable("predicated movprfx, suggest using unpredicated movprfx");
        }
        if let Some(bits) = &f.pg
            && field_of(word, 0, bits) != pg as i128
        {
            return unpredictable("predicated movprfx using a different general predicate");
        }
        if f.esz as u32 & size == 0 {
            return unpredictable("predicated movprfx with a different element size");
        }
    }
    Ok(())
}

/// The literal words of a shape (`lsl`, `mul`, `vl`, `z`, `m`, `za`, `d`, ...).
fn shape_words(shape: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    for ch in shape.chars() {
        if ch == '<' {
            depth += 1;
        }
        if depth == 0 && (ch.is_ascii_alphanumeric() || ch == '-') {
            cur.push(ch);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        if ch == '>' {
            depth -= 1;
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// True when the table has an SVE/SME form (or alias) with this mnemonic.
pub fn mnemonic_known(m: &str) -> bool {
    table().mnemonics.contains(m)
}

// ---------------------------------------------------------------------------
// Operand reduction
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tag {
    Plain,
    Zr,
    Sp,
}

#[derive(Debug, Clone)]
struct V {
    n: i128,
    f: f64,
    tag: Tag,
    /// Written with a `#` prefix.
    hashed: bool,
    /// An integer literal standing for a floating point operand.
    from_int: bool,
    /// How an integer literal was spelled (a lower-case hexadecimal one is a raw `fmov` imm8).
    radix: Option<Radix>,
}

impl V {
    fn int(n: i128) -> V {
        V {
            n,
            f: 0.0,
            tag: Tag::Plain,
            hashed: false,
            from_int: false,
            radix: None,
        }
    }
}

const PATTERNS: &[(&str, i128)] = &[
    ("pow2", 0),
    ("vl1", 1),
    ("vl2", 2),
    ("vl3", 3),
    ("vl4", 4),
    ("vl5", 5),
    ("vl6", 6),
    ("vl7", 7),
    ("vl8", 8),
    ("vl16", 9),
    ("vl32", 10),
    ("vl64", 11),
    ("vl128", 12),
    ("vl256", 13),
    ("mul4", 29),
    ("mul3", 30),
    ("all", 31),
];

fn prfop_value(name: &str) -> Option<i128> {
    let (t, rest) = if let Some(r) = name.strip_prefix("pld") {
        (0, r)
    } else {
        (8, name.strip_prefix("pst")?)
    };
    let rest = rest.strip_prefix('l')?;
    let level: i128 = rest.get(..1)?.parse().ok()?;
    let hint = match rest.get(1..)? {
        "keep" => 0,
        "strm" => 1,
        _ => return None,
    };
    (1..=3)
        .contains(&level)
        .then_some(t + (level - 1) * 2 + hint)
}

/// Split a register name into (kind, number): `z3` -> ("z", 3), `za1h` -> ("zah", 1).
fn parse_reg(head: &str) -> Option<(String, i128)> {
    const PREFIXES: [&str; 14] = [
        "zad", "zah", "zav", "za", "zt", "pn", "z", "p", "x", "w", "b", "h", "s", "d",
    ];
    for pref in PREFIXES.iter().chain(["q", "v"].iter()) {
        let Some(rest) = head.strip_prefix(pref) else {
            continue;
        };
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        let tail = &rest[digits.len()..];
        let hv = match tail {
            "" => "",
            "h" => "h",
            "v" => "v",
            _ => continue,
        };
        if digits.is_empty() || head == "zt0" {
            continue;
        }
        if !hv.is_empty() && matches!(*pref, "b" | "h" | "s" | "d" | "q" | "x" | "w") {
            continue;
        }
        return Some((format!("{pref}{hv}"), digits.parse().ok()?));
    }
    None
}

#[derive(Clone)]
struct Built {
    shape: String,
    vals: Vec<V>,
}

fn expr_end(toks: &[Token], start: usize) -> usize {
    let mut depth = 0;
    let mut i = start;
    while i < toks.len() {
        match &toks[i].tok {
            Tok::Punct('(') => depth += 1,
            Tok::Punct(')') => depth -= 1,
            Tok::Punct(',' | ']' | '}') if depth <= 0 => break,
            Tok::Punct(':') if depth <= 0 => break,
            _ => {}
        }
        i += 1;
    }
    i
}

fn eval_expr(toks: &[Token], ev: &dyn Fn(&Expr) -> Result<Val, String>) -> Result<i128, String> {
    let mut cur = Cursor::new(toks, 0);
    let e = cur.parse_expr().map_err(|e| e.message)?;
    cur.expect_end().map_err(|e| e.message)?;
    let v = ev(&e)?;
    if v.reloc.is_some() {
        return Err("relocation specifiers are not allowed here".into());
    }
    Ok(v.v)
}

/// Reduce the operand tokens of one statement to a shape and its values.
fn build(
    mnem: &str,
    toks: &[Token],
    ev: &dyn Fn(&Expr) -> Result<Val, String>,
) -> Result<Built, String> {
    let t = table();
    let mut pieces: Vec<String> = Vec::new();
    let mut vals: Vec<V> = Vec::new();
    // Index into `pieces` of each placeholder that may become a pattern/prefetch operation.
    let mut imm_pieces: Vec<usize> = Vec::new();
    let mut i = 0;
    let bad = || "invalid operand".to_string();
    while i < toks.len() {
        // A bare number is allowed at the start of an operand, after `[` and after a keyword.
        let prev_open = pieces.last().is_some_and(|p| {
            p == "[" || p == "," || p.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        });
        match &toks[i].tok {
            Tok::Punct('#') => {
                i += 1;
                let negate = match toks.get(i).map(|t| &t.tok) {
                    Some(Tok::Punct('-')) => Some(true),
                    Some(Tok::Punct('+')) => Some(false),
                    _ => None,
                };
                let fi = i + usize::from(negate.is_some());
                if let Some(Tok::Float(f)) = toks.get(fi).map(|t| &t.tok) {
                    if negate == Some(false) {
                        return Err(bad());
                    }
                    let f = if negate == Some(true) { -*f } else { *f };
                    pieces.push("<fp>".into());
                    vals.push(V {
                        n: 0,
                        f,
                        tag: Tag::Plain,
                        hashed: true,
                        from_int: false,
                        radix: None,
                    });
                    i = fi + 1;
                    continue;
                }
                let end = expr_end(toks, i);
                if end == i {
                    return Err(bad());
                }
                let lo = eval_expr(&toks[i..end], ev)?;
                let radix = literal_radix(&toks[i..end], lo);
                i = end;
                if matches!(toks.get(i).map(|t| &t.tok), Some(Tok::Punct(':'))) {
                    let hi_end = expr_end(toks, i + 1);
                    let mut start = i + 1;
                    if matches!(toks.get(start).map(|t| &t.tok), Some(Tok::Punct('#'))) {
                        start += 1;
                    }
                    let hi = eval_expr(&toks[start..hi_end], ev)?;
                    pieces.push(format!("<range+{}>", hi - lo));
                    vals.push(V {
                        hashed: true,
                        from_int: false,
                        radix: None,
                        ..V::int(lo)
                    });
                    i = hi_end;
                } else {
                    imm_pieces.push(pieces.len());
                    pieces.push("<imm>".into());
                    vals.push(V {
                        hashed: true,
                        from_int: false,
                        radix,
                        ..V::int(lo)
                    });
                }
            }
            Tok::Punct(sign @ ('-' | '+'))
                if matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Float(_))) =>
            {
                let Some(Tok::Float(f)) = toks.get(i + 1).map(|t| &t.tok) else {
                    return Err(bad());
                };
                if *sign == '+' {
                    return Err(bad());
                }
                pieces.push("<fp>".into());
                vals.push(V {
                    n: 0,
                    f: if *sign == '-' { -*f } else { *f },
                    tag: Tag::Plain,
                    hashed: false,
                    from_int: false,
                    radix: None,
                });
                i += 2;
            }
            Tok::Int(_) | Tok::Punct('-' | '+' | '(') if prev_open || pieces.is_empty() => {
                let end = expr_end(toks, i);
                if end == i {
                    return Err(bad());
                }
                let lo = eval_expr(&toks[i..end], ev)?;
                let radix = literal_radix(&toks[i..end], lo);
                i = end;
                if matches!(toks.get(i).map(|t| &t.tok), Some(Tok::Punct(':'))) {
                    let hi_end = expr_end(toks, i + 1);
                    let hi = eval_expr(&toks[i + 1..hi_end], ev)?;
                    pieces.push(format!("<range+{}>", hi - lo));
                    vals.push(V::int(lo));
                    i = hi_end;
                } else {
                    imm_pieces.push(pieces.len());
                    pieces.push("<imm>".into());
                    vals.push(V {
                        radix,
                        ..V::int(lo)
                    });
                }
            }
            Tok::Float(f) => {
                pieces.push("<fp>".into());
                vals.push(V {
                    n: 0,
                    f: *f,
                    tag: Tag::Plain,
                    hashed: false,
                    from_int: false,
                    radix: None,
                });
                i += 1;
            }
            Tok::Punct('{')
                if matches!(toks.get(i + 1).map(|t| &t.tok), Some(Tok::Ident(n))
                    if is_tile_slice(n))
                    && matches!(toks.get(i + 2).map(|t| &t.tok), Some(Tok::Punct('['))) =>
            {
                // `{za0h.s[w12, 0]}`: a ZA tile slice in braces (the tile is read like `mova`).
                pieces.push("{".into());
                i += 1;
            }
            Tok::Punct('}') => {
                pieces.push("}".into());
                i += 1;
            }
            Tok::Punct('{') => {
                let mut j = i + 1;
                while j < toks.len() && toks[j].tok != Tok::Punct('}') {
                    j += 1;
                }
                if j >= toks.len() {
                    return Err("missing `}`".into());
                }
                let inner = &toks[i + 1..j];
                let (piece, v) = build_list(inner)?;
                pieces.push(piece);
                if let Some(v) = v {
                    vals.push(v);
                }
                i = j + 1;
            }
            Tok::Ident(name) => {
                i += 1;
                let lower = name.to_ascii_lowercase();
                let (head, suf) = match lower.split_once('.') {
                    Some((h, s)) => (h.to_string(), format!(".{s}")),
                    None => (lower.clone(), String::new()),
                };
                match head.as_str() {
                    "sp" | "wsp" | "xzr" | "wzr" => {
                        let kind = if head.starts_with('w') { "w" } else { "x" };
                        pieces.push(format!("<{kind}>{suf}"));
                        vals.push(V {
                            n: 31,
                            f: 0.0,
                            tag: if head.ends_with("sp") {
                                Tag::Sp
                            } else {
                                Tag::Zr
                            },
                            hashed: false,
                            from_int: false,
                            radix: None,
                        });
                        continue;
                    }
                    _ => {}
                }
                if suf.is_empty() {
                    if let Some((_, v)) = PATTERNS.iter().find(|(n, _)| *n == head) {
                        imm_pieces.push(pieces.len());
                        pieces.push("<pat>".into());
                        vals.push(V::int(*v));
                        continue;
                    }
                    if let Some(v) = prfop_value(&head) {
                        imm_pieces.push(pieces.len());
                        pieces.push("<prfop>".into());
                        vals.push(V::int(v));
                        continue;
                    }
                }
                if let Some((kind, n)) = parse_reg(&head) {
                    pieces.push(format!("<{kind}>{suf}"));
                    // LLVM reads `x31`/`w31` as the zero register, never as `sp`.
                    let zr = matches!(kind.as_str(), "x" | "w") && n == 31;
                    vals.push(V {
                        tag: if zr { Tag::Zr } else { Tag::Plain },
                        ..V::int(n)
                    });
                } else if head == "za" {
                    pieces.push(format!("za{suf}"));
                } else if t.keywords.contains(&lower) {
                    pieces.push(lower);
                } else {
                    // A symbol standing for a number.
                    let e = Expr::Symbol(name.clone());
                    let v = ev(&e)?;
                    imm_pieces.push(pieces.len());
                    pieces.push("<imm>".into());
                    vals.push(V::int(v.v));
                }
            }
            Tok::Punct(c @ ('[' | ']' | ',' | '/' | '!' | ':' | '-')) => {
                pieces.push(c.to_string());
                i += 1;
            }
            _ => return Err(bad()),
        }
    }
    // The first immediate of the counting instructions is a pattern, of prefetches an operation.
    let retag = |pieces: &mut Vec<String>, name: &str| {
        if let Some(&p) = imm_pieces.first()
            && matches!(pieces[p].as_str(), "<imm>" | "<pat>" | "<prfop>")
        {
            pieces[p] = format!("<{name}>");
        }
    };
    if is_pattern_mnemonic(mnem) {
        retag(&mut pieces, "pat");
    } else if mnem.starts_with("prf") {
        retag(&mut pieces, "prfop");
    }
    Ok(Built {
        shape: join_pieces(&pieces),
        vals,
    })
}

fn is_pattern_mnemonic(m: &str) -> bool {
    let m = m
        .strip_prefix("sq")
        .or_else(|| m.strip_prefix("uq"))
        .unwrap_or(m);
    let last = m.chars().last();
    let stem = &m[..m.len().saturating_sub(1)];
    matches!(last, Some('b' | 'h' | 'w' | 'd')) && matches!(stem, "inc" | "dec" | "cnt")
        || matches!(m, "ptrue" | "ptrues")
}

/// Join with the spacing rules of shapes.py.
fn join_pieces(pieces: &[String]) -> String {
    let mut out = String::new();
    let mut prev: Option<&str> = None;
    for p in pieces {
        if let Some(q) = prev {
            let no_space = matches!(p.as_str(), "," | "]" | "}" | "!" | "/" | ":")
                || (p == "[" && q != ",")
                || matches!(q, "[" | "{" | "/");
            if !no_space {
                out.push(' ');
            }
        }
        out.push_str(p);
        prev = Some(p);
    }
    out
}

fn build_list(inner: &[Token]) -> Result<(String, Option<V>), String> {
    let bad = || "invalid register list".to_string();
    let mut ids: Vec<(String, String)> = Vec::new();
    let mut raw: Vec<Option<String>> = Vec::new();
    let mut range = false;
    for t in inner {
        match &t.tok {
            Tok::Ident(n) => {
                let l = n.to_ascii_lowercase();
                let (h, s) = match l.split_once('.') {
                    Some((h, s)) => (h.to_string(), s.to_string()),
                    None => (l, String::new()),
                };
                // LLVM compares the element suffixes of a list as written (`z0.S, z1.s` is bad).
                let written = n.split_once('.').map(|x| x.1.to_string());
                if !h.starts_with("za") && raw.iter().any(|r: &Option<String>| *r != written) {
                    return Err(bad());
                }
                raw.push(written);
                ids.push((h, s));
            }
            Tok::Punct('-') => range = true,
            Tok::Punct(',') => {}
            _ => return Err(bad()),
        }
    }
    if ids.is_empty() {
        // `zero {}`: no tiles.
        return Ok(("{<tiles>.d}".into(), Some(V::int(0))));
    }
    if ids.len() == 1 && ids[0].0 == "zt0" {
        return Ok(("{zt<L1,1>}".into(), Some(V::int(0))));
    }
    if ids.len() == 1 && ids[0].0 == "za" && ids[0].1.is_empty() {
        return Ok(("{za}".into(), None));
    }
    if ids[0].0.starts_with("za") && !range {
        let suf = ids[0].1.clone();
        let mut mask = 0i128;
        for (h, s) in &ids {
            let n: u32 = h
                .strip_prefix("za")
                .and_then(|x| x.parse().ok())
                .ok_or_else(bad)?;
            if *s != suf || n > 7 {
                return Err(bad());
            }
            mask |= 1 << n;
        }
        return Ok((format!("{{<tiles>.{suf}}}"), Some(V::int(mask))));
    }
    let mut kind = None;
    let mut nums = Vec::new();
    for (h, s) in &ids {
        let (k, n) = parse_reg(h).ok_or_else(bad)?;
        if kind.as_ref().is_some_and(|x| *x != (k.clone(), s.clone())) {
            return Err(bad());
        }
        kind = Some((k, s.clone()));
        nums.push(n);
    }
    let (k, suf) = kind.ok_or_else(bad)?;
    if matches!(k.as_str(), "p" | "pn") && nums.iter().any(|n| *n > 15) {
        return Err(bad());
    }
    let (n, stride) = if range {
        if nums.len() != 2 {
            return Err(bad());
        }
        if nums[1] == nums[0] {
            return Err(bad());
        }
        ((nums[1] - nums[0]).rem_euclid(32) + 1, 1)
    } else if nums.len() == 1 {
        (1, 1)
    } else {
        let stride = (nums[1] - nums[0]).rem_euclid(32);
        for (a, x) in nums.iter().enumerate() {
            if *x != (nums[0] + stride * a as i128).rem_euclid(32) {
                return Err(bad());
            }
        }
        (nums.len() as i128, stride)
    };
    let suffix = if suf.is_empty() {
        String::new()
    } else {
        format!(".{suf}")
    };
    Ok((
        format!("{{{k}<L{n},{stride}>{suffix}}}"),
        Some(V::int(nums[0])),
    ))
}

// ---------------------------------------------------------------------------
// Encoding
// ---------------------------------------------------------------------------

fn solve(bias: i128, bits: &[(u8, i64)], value: i128) -> Option<u32> {
    // Weights are +-(power of two times a step).  The bits whose sign is in the minority (a
    // two's complement sign bit) are tried as subsets; the others are taken greedily, largest first.
    let npos = bits.iter().filter(|b| b.1 > 0).count();
    let flip = bits.len() - npos > npos;
    let sgn = if flip { -1 } else { 1 };
    let mut major: Vec<(u8, i128)> = Vec::new();
    let mut minor: Vec<(u8, i128)> = Vec::new();
    for &(p, w) in bits {
        let w = w as i128 * sgn;
        if w > 0 {
            major.push((p, w));
        } else {
            minor.push((p, w));
        }
    }
    major.sort_by_key(|b| std::cmp::Reverse(b.1));
    if minor.len() > 6 {
        return None;
    }
    for subset in 0u32..(1 << minor.len()) {
        let mut rem = (value - bias) * sgn;
        let mut out = 0u32;
        for (i, (p, w)) in minor.iter().enumerate() {
            if subset >> i & 1 != 0 {
                rem -= w;
                out |= 1 << p;
            }
        }
        for (p, w) in &major {
            if rem >= *w {
                rem -= w;
                out |= 1 << p;
            }
        }
        if rem == 0 {
            return Some(out);
        }
    }
    None
}

fn field_range(bias: i128, bits: &[(u8, i64)]) -> (i128, i128) {
    let (mut lo, mut hi) = (bias, bias);
    for (_, w) in bits {
        if *w > 0 {
            hi += *w as i128;
        } else {
            lo += *w as i128;
        }
    }
    (lo, hi)
}

/// LLVM's reading of a `cpy`/`dup` immediate for `eb`-bit elements: the value as a signed 64-bit
/// number (it wraps), required to be within +-2^eb, then sign-extended from `eb` bits.
/// A zero produced by wrapping a shifted value (`#-0x8000000000000000, lsl #8`), which LLVM
/// encodes with the shift bit set.
const SHIFTED_ZERO: i128 = 1 << 100;

fn wrap_element(n: i128, eb: u32) -> Option<i128> {
    let x = n as u64 as i64 as i128;
    if eb == 64 {
        return Some(x);
    }
    if !(-(1i128 << eb) < x && x < (1i128 << eb)) {
        return None;
    }
    let t = x & ((1i128 << eb) - 1);
    Some(if t >> (eb - 1) != 0 {
        t - (1i128 << eb)
    } else {
        t
    })
}

fn elem_bits(shape: &str) -> u32 {
    for (suf, b) in [(".b", 8), (".h", 16), (".s", 32), (".d", 64)] {
        if shape.contains(suf) {
            return b;
        }
    }
    64
}

fn encode_form(m: &str, shape: &str, form: &Form, vals: &[V]) -> Result<u32, String> {
    let mut word = form.opcode;
    let mut set_by: Vec<(u32, u32)> = Vec::new();
    for (field, v) in form.fields.iter().zip(vals) {
        if v.from_int && !field.int_ok {
            return Err("floating point constant expected".into());
        }
        match (field.style, v.hashed) {
            (Style::Hash, false) => return Err("immediate operand requires a `#` prefix".into()),
            (Style::Bare, true) => {
                return Err("immediate operand must not have a `#` prefix".into());
            }
            _ => {}
        }
        match &field.kind {
            Kind::ConstF(c) => {
                if v.f.to_bits() != c.to_bits() || v.n != 0 {
                    return Err(format!("invalid operand: expected {c:?}"));
                }
            }
            Kind::Const(c) => {
                // The operand is a fixed spelling (`lsl #1`, `mul #1`).
                if *c != v.n {
                    return Err(format!("invalid operand: expected {c}"));
                }
            }
            Kind::Lin {
                kind,
                bias,
                bits,
                r31,
            } => {
                let n = v.n;
                if matches!(kind.as_str(), "x" | "w") {
                    let ok = match v.tag {
                        Tag::Zr => *r31 == R31::Zr,
                        Tag::Sp => *r31 == R31::Sp,
                        Tag::Plain => n != 31 || *r31 != R31::None,
                    };
                    if !ok {
                        return Err("invalid register operand".into());
                    }
                }
                let found = if n == SHIFTED_ZERO {
                    // A zero that was written with `lsl #8` keeps the shift bit.
                    match (
                        solve(*bias, bits, 0),
                        solve(*bias, bits, 1),
                        solve(*bias, bits, 256),
                    ) {
                        (Some(z), Some(one), Some(shifted)) => Some(z | (one ^ shifted)),
                        _ => None,
                    }
                } else if field.neg_ok {
                    // `cpy`/`dup`: the (shifted) value wraps at 64 bits, must lie within the
                    // element's unsigned/signed range and is taken as an element-sized value.
                    wrap_element(n, elem_bits(shape)).and_then(|w| {
                        solve(*bias, bits, w)
                            .or_else(|| solve(*bias, bits, w + (1i128 << elem_bits(shape))))
                    })
                } else {
                    solve(*bias, bits, n)
                };
                let Some(b) = found else {
                    let (lo, hi) = field_range(*bias, bits);
                    return Err(match kind.as_str() {
                        "imm" | "range" | "pat" | "prfop" => {
                            format!("immediate must be an integer in range [{lo}, {hi}]")
                        }
                        _ => format!("invalid register or immediate (expected {lo}..={hi})"),
                    });
                };
                // A tied operand shares bits with an earlier one: the values must agree.
                let mask = bits.iter().fold(0u32, |a, (p, _)| a | (1 << p));
                for (pmask, pbits) in &set_by {
                    let both = pmask & mask;
                    if both != 0 && (pbits & both) != (b & both) {
                        return Err("operand must match the destination register".into());
                    }
                }
                word |= b;
                set_by.push((mask, b));
            }
            Kind::Enum { ints, floats } => {
                let found = if shape.contains("<fp>") {
                    floats.iter().find(|(k, _)| *k == v.f).map(|x| x.1)
                } else {
                    let eb = elem_bits(shape);
                    let find = |x: i128| ints.iter().find(|(k, _)| *k == x).map(|x| x.1);
                    if v.n == SHIFTED_ZERO {
                        match (find(0), find(1), find(256)) {
                            (Some(z), Some(one), Some(shifted)) => Some(z | (one ^ shifted)),
                            _ => None,
                        }
                    } else if field.neg_ok {
                        // `cpy`/`dup` immediates wrap as element-sized values.
                        wrap_element(v.n, eb)
                            .and_then(|w| find(w).or_else(|| find(w + (1i128 << eb))))
                    } else {
                        find(v.n)
                    }
                };
                match found {
                    Some(b) => word |= b,
                    None => {
                        return Err(if shape.contains("<fp>") {
                            "invalid floating point constant".into()
                        } else {
                            "immediate out of range or not encodable".into()
                        });
                    }
                }
            }
            Kind::Bimm => {
                let eb = elem_bits(shape);
                let mask = if eb == 64 { u64::MAX } else { (1u64 << eb) - 1 };
                let v = v.n;
                // The value must fit the element (or be a sign-extended negative of it).
                let fits = (0..=(mask as i128)).contains(&v)
                    || (v < 0
                        && v >= if eb == 64 {
                            -(1i128 << 63)
                        } else {
                            -(mask as i128)
                        });
                if !fits {
                    return Err("immediate out of range for the element size".into());
                }
                let mut x = (v as u64) & mask;
                let mut s = eb;
                while s < 64 {
                    x |= x << s;
                    s *= 2;
                }
                let Some((n, immr, imms)) = logical_imm(x, 64) else {
                    return Err("immediate cannot be encoded as a bitmask".into());
                };
                word |= (n << 17) | (immr << 11) | (imms << 5);
            }
        }
    }
    let _ = m;
    Ok(word)
}

/// Try every form registered for (mnemonic, shape).
fn encode_forms(
    mnem: &str,
    shape: &str,
    vals: &[V],
    feats: Features,
) -> Option<Result<u32, String>> {
    let forms = table().forms.get(&(mnem.to_string(), shape.to_string()))?;
    let mut first_err = None;
    let mut gate_err = None;
    for f in forms {
        if f.fields.len() != vals.len() {
            continue;
        }
        match encode_form(mnem, shape, f, vals) {
            Ok(w) => {
                if f.req.eval(feats) {
                    return Some(Ok(w));
                }
                gate_err.get_or_insert(format!("instruction requires: {}", f.req_text));
            }
            Err(e) => {
                first_err.get_or_insert(e);
            }
        }
    }
    gate_err.or(first_err).map(Err)
}

/// Try the exact shape, then its alias forms.
fn attempt(mnem: &str, shape: &str, vals: &[V], feats: Features) -> Option<Result<u32, String>> {
    let mut result = encode_forms(mnem, shape, vals, feats);
    if result.as_ref().is_some_and(|r| r.is_ok()) {
        return result;
    }
    if let Some(aliases) = table().aliases.get(&(mnem.to_string(), shape.to_string())) {
        for a in aliases {
            let avals: Vec<V> = a
                .map
                .iter()
                .map(|s| match s {
                    Src::Arg(j) => vals.get(*j).cloned().unwrap_or_else(|| V::int(0)),
                    Src::Const(c) => V::int(*c),
                })
                .collect();
            if let Some(r) = encode_forms(&a.base_mnemonic, &a.base_shape, &avals, feats) {
                let ok = r.is_ok();
                if ok || result.is_none() {
                    result = Some(r);
                }
                if ok {
                    break;
                }
            }
        }
    }
    result
}

/// Encode one SVE/SME instruction from its operand tokens.  `None` means the statement is not an
/// SVE/SME form (the caller falls back to the other encoders).
pub fn encode(mnem: &str, toks: &[Token], cx: &Ctx) -> Option<R> {
    encode_inner(mnem, toks, cx, false)
}

/// Like [`encode`] for a mnemonic no other A64 encoder knows: statements without an SVE/SME
/// register (`cntb x0`, `incd x1`) are reported here as well.
pub fn encode_forced(mnem: &str, toks: &[Token], cx: &Ctx) -> Option<R> {
    encode_inner(mnem, toks, cx, true)
}

fn encode_inner(mnem: &str, toks: &[Token], cx: &Ctx, force: bool) -> Option<R> {
    let t = table();
    if !t.mnemonics.contains(mnem) {
        return None;
    }
    let built = match build(mnem, toks, cx.ev) {
        Ok(b) => b,
        Err(e) => {
            // Not reducible: only report it when it looks like SVE/SME syntax.
            return (force || looks_sve(toks)).then_some(Err(e));
        }
    };
    let mut result = attempt(mnem, &built.shape, &built.vals, cx.feats);
    if !result.as_ref().is_some_and(|r| r.is_ok()) {
        for (m, v) in variants(mnem, &built) {
            if let Some(r) = attempt(&m, &v.shape, &v.vals, cx.feats) {
                let ok = r.is_ok();
                if ok || result.is_none() {
                    result = Some(r);
                }
                if ok {
                    break;
                }
            }
        }
    }
    match result {
        Some(r) => Some(r),
        None => {
            (force || looks_sve(toks)).then(|| Err("invalid operand for instruction".to_string()))
        }
    }
}

/// `za0h.s`, `za1v.q`: a ZA tile with a slice direction.
fn is_tile_slice(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    let head = l.split('.').next().unwrap_or("");
    head.strip_prefix("za").is_some_and(|r| {
        r.len() >= 2
            && r.ends_with(['h', 'v'])
            && r[..r.len() - 1].bytes().all(|b| b.is_ascii_digit())
    })
}

/// The value of an 8-bit floating point immediate (`abcdefgh`: sign, 3-bit exponent, 4-bit
/// fraction).
fn imm8_to_f64(imm: u32) -> f64 {
    let sign = if imm >> 7 & 1 != 0 { -1.0 } else { 1.0 };
    let exp = ((!imm >> 6 & 1) << 2 | (imm >> 4 & 3)) as i32 - 3;
    sign * (1.0 + f64::from(imm & 15) / 16.0) * 2f64.powi(exp)
}

/// The spelling of an expression that is one integer literal (`-0` counts as a spelling LLVM
/// refuses for floating point operands).
fn literal_radix(toks: &[Token], value: i128) -> Option<Radix> {
    match toks {
        // A literal above the signed 64-bit range is no value for a floating point operand.
        [t] if matches!(t.tok, Tok::Int(v) if v > i128::from(i64::MAX)) => Some(Radix::Other),
        [t] if matches!(t.tok, Tok::Int(_)) => t.radix,
        [m, t] if m.tok == Tok::Punct('-') && matches!(t.tok, Tok::Int(_)) => (value == 0
            || matches!(t.radix, Some(Radix::Hex | Radix::Other)))
        .then_some(Radix::Other)
        .or(t.radix),
        _ => Some(Radix::Other),
    }
}

/// Number of operands before byte offset `pos` of a shape.
fn operand_index(shape: &str, pos: usize) -> usize {
    shape[..pos].matches('<').count()
}

/// Other spellings of the same operands: a shifted immediate (`#1, lsl #8`), a zero extension
/// amount (`[x0, z1.d, lsl #0]`), an integer for a floating point operand, and bitmask
/// immediates on narrow elements (the `.d` form with a replicated value).
fn variants(mnem: &str, built: &Built) -> Vec<(String, Built)> {
    let mut out: Vec<(String, Built)> = Vec::new();
    let m0 = mnem.to_string();
    // `mov z0.s, #0.0` is `dup z0.s, #0` (`cpy` when predicated); `mov z0.d, #1.0` is the
    // bitmask immediate of the double's bit pattern.
    if mnem == "mov"
        && let Some(stem) = built.shape.strip_suffix(", <fp>")
        && let Some(last) = built.vals.last()
        && !last.from_int
    {
        let mut vals = built.vals.clone();
        if let Some(l) = vals.last_mut() {
            l.hashed = true;
        }
        if last.f == 0.0 && !last.f.is_sign_negative() {
            if let Some(l) = vals.last_mut() {
                l.f = 0.0;
                l.n = 0;
            }
            let to = if stem.contains('/') { "cpy" } else { "dup" };
            out.push((
                to.to_string(),
                Built {
                    shape: format!("{stem}, <imm>"),
                    vals,
                },
            ));
        } else if stem.ends_with(".d") && !stem.contains('/') {
            if let Some(l) = vals.last_mut() {
                l.n = i128::from(last.f.to_bits());
                l.f = 0.0;
            }
            out.push((
                "dupm".to_string(),
                Built {
                    shape: format!("{stem}, <imm>"),
                    vals,
                },
            ));
        }
    }
    // `incp z0.s, p0`: the element size of the predicate may be left out.
    if matches!(
        mnem,
        "incp" | "decp" | "sqincp" | "sqdecp" | "uqincp" | "uqdecp"
    ) && let Some(suf) = built.shape.strip_prefix("<z>.")
        && let Some(suf) = suf.strip_suffix(", <p>")
    {
        out.push((
            m0.clone(),
            Built {
                shape: format!("<z>.{suf}, <p>.{suf}"),
                vals: built.vals.clone(),
            },
        ));
    }
    // `psel pn8, pn9, ...` and `pfalse pn8.b` name the same registers as `p8`.
    if matches!(mnem, "psel" | "pfalse") && built.shape.contains("<pn>") {
        out.push((
            m0.clone(),
            Built {
                shape: built.shape.replace("<pn>", "<p>"),
                vals: built.vals.clone(),
            },
        ));
    }
    // `fmov z0.s, #0.0` is `dup z0.s, #0` (and `cpy z0.s, p0/m, #0` when predicated).
    if mnem == "fmov"
        && let Some(stem) = built
            .shape
            .strip_suffix(", <fp>")
            .or_else(|| built.shape.strip_suffix(", <imm>"))
        && let Some(last) = built.vals.last()
        && last.n == 0
        && last.f == 0.0
        && matches!(last.radix, None | Some(Radix::Octal))
        && !last.f.is_sign_negative()
        && !stem.contains(".b")
        && !stem.contains(".q")
    {
        let mut vals = built.vals.clone();
        if let Some(l) = vals.last_mut() {
            l.hashed = true;
            l.from_int = false;
        }
        let to = if stem.contains("/m") { "cpy" } else { "dup" };
        out.push((
            to.to_string(),
            Built {
                shape: format!("{stem}, <imm>"),
                vals,
            },
        ));
    }
    // `<imm>, lsl <imm>` as the last operand: combine into one value.
    if let Some(stem) = built.shape.strip_suffix(", lsl <imm>")
        && built.vals.len() >= 2
    {
        let sh = built.vals[built.vals.len() - 1].n;
        let mut vals = built.vals.clone();
        vals.pop();
        // Bitmask immediates take no shift; `mov` with a shift is the `dup`/`cpy` alias.
        let target = match mnem {
            "and" | "orr" | "eor" | "dupm" | "bic" | "orn" | "eon" => None,
            "mov" => Some(if stem.contains('/') { "cpy" } else { "dup" }),
            m => Some(m),
        };
        // Byte elements take no shift at all; the shifted value wraps at 64 bits.
        if (sh == 0 || (sh == 8 && !stem.starts_with("<z>.b")))
            && let Some(target) = target
            && let Some(last) = vals.last_mut()
            && (-(1i128 << 63)..(1i128 << 64)).contains(&last.n)
        {
            let orig = last.n;
            last.n = i128::from((last.n << sh) as u64 as i64);
            if sh == 8 && last.n == 0 && orig != 0 {
                last.n = SHIFTED_ZERO;
            }
            let mut later = Vec::new();
            if sh == 0 && mnem == "mov" {
                // `mov z0.d, #0xff00, lsl #0` may still be the bitmask form.
                let plain = Built {
                    shape: stem.to_string(),
                    vals: vals.clone(),
                };
                later.push((m0.clone(), plain.clone()));
                later.extend(variants(mnem, &plain));
            }
            out.push((
                target.to_string(),
                Built {
                    shape: stem.to_string(),
                    vals,
                },
            ));
            out.extend(later);
        }
    }
    // `zero {za0.h}`: the tiles of a narrower element size are tiles of `.d`.
    for (suf, tiles) in [("b", 1u32), ("h", 2), ("s", 4)] {
        if built.shape == format!("{{<tiles>.{suf}}}")
            && let Some(v) = built.vals.first()
            && (0..1i128 << tiles).contains(&v.n)
        {
            let mut mask = 0i128;
            for t in 0..tiles {
                if v.n >> t & 1 != 0 {
                    let mut k = t;
                    while k < 8 {
                        mask |= 1 << k;
                        k += tiles;
                    }
                }
            }
            out.push((
                m0.clone(),
                Built {
                    shape: "{<tiles>.d}".to_string(),
                    vals: vec![V::int(mask)],
                },
            ));
        }
    }
    // Unpredicated bitwise operations take any element size and encode the `.d` form.
    if matches!(
        mnem,
        "and" | "orr" | "eor" | "bic" | "eor3" | "bcax" | "bsl" | "bsl1n" | "bsl2n" | "nbsl"
    ) {
        for suf in ["b", "h", "s"] {
            let one = format!("<z>.{suf}");
            let all = vec![one.as_str(); built.vals.len()].join(", ");
            if built.shape == all {
                out.push((
                    m0.clone(),
                    Built {
                        shape: built.shape.replace(&format!(".{suf}"), ".d"),
                        vals: built.vals.clone(),
                    },
                ));
            }
        }
    }
    // `tbl z0.b, z1.b, z2.b`: the table register is a one-register list.
    if mnem == "tbl" {
        for suf in ["b", "h", "s", "d"] {
            if built.shape == format!("<z>.{suf}, <z>.{suf}, <z>.{suf}") {
                out.push((
                    m0.clone(),
                    Built {
                        shape: format!("<z>.{suf}, {{z<L1,1>.{suf}}}, <z>.{suf}"),
                        vals: built.vals.clone(),
                    },
                ));
            }
        }
    }
    // `za.s[w8, 0]` with a vector group: `vgx2`/`vgx4` follows from the list length.
    if let Some(open) = built.shape.find("za")
        && let Some(close) = built.shape[open..].find(']').map(|c| c + open)
        && built.shape[open..close].contains("[<w>, ")
        && !built.shape[open..close].contains("vgx")
        && let Some(l) = built.shape.find("<L")
        && let Some(n @ ('2' | '4')) = built.shape[l + 2..].chars().next()
    {
        out.push((
            m0.clone(),
            Built {
                shape: format!("{}, vgx{n}{}", &built.shape[..close], &built.shape[close..]),
                vals: built.vals.clone(),
            },
        ));
    }
    // Omitted trailing operands: the pattern defaults to `all` and the multiplier to 1.
    let mul = V {
        hashed: true,
        ..V::int(1)
    };
    let push = |out: &mut Vec<(String, Built)>, shape: String, extra: Vec<V>, drop_last: bool| {
        let mut vals = built.vals.clone();
        if drop_last {
            vals.pop();
        }
        vals.extend(extra);
        out.push((m0.clone(), Built { shape, vals }));
    };
    if built.shape.ends_with("<pat>") {
        push(
            &mut out,
            format!("{}, mul <imm>", built.shape),
            vec![mul.clone()],
            false,
        );
    } else if let Some(stem) = built.shape.strip_suffix(", <imm>") {
        // A numeric pattern: `cntb x0, #9`.
        push(
            &mut out,
            format!("{stem}, <pat>, mul <imm>"),
            vec![mul.clone()],
            false,
        );
    }
    push(
        &mut out,
        format!("{}, <pat>, mul <imm>", built.shape),
        vec![V::int(31), mul],
        false,
    );
    push(
        &mut out,
        format!("{}, <pat>", built.shape),
        vec![V::int(31)],
        false,
    );
    if let Some(stem) = built.shape.strip_suffix(", <imm>") {
        push(&mut out, format!("{stem}, <pat>"), vec![], false);
    }
    // A zero shift/extend amount inside an address: `lsl #0` is no shift at all, `sxtw #0` is
    // `sxtw`.
    for ext in ["lsl", "sxtw", "uxtw"] {
        let pat = format!(", {ext} <imm>]");
        if let Some(pos) = built.shape.rfind(&pat)
            && built.shape[..pos].rsplit_once('[').is_some_and(|(_, m)| {
                matches!(m, "<x>, <x>" | "<x>, <z>.d" | "<x>, <z>.s")
                    || (m.starts_with("<z>.")
                        && m.ends_with(", <x>")
                        && !matches!(mnem, "ld1q" | "st1q" | "ldnt1sb" | "ldnt1sh" | "ldnt1sw"))
            })
        {
            let idx = operand_index(&built.shape, pos + pat.len() - 6);
            if built.vals.get(idx).is_some_and(|v| v.n == 0) {
                let mut vals = built.vals.clone();
                vals.remove(idx);
                let keep = if ext == "lsl" {
                    ""
                } else {
                    &format!(", {ext}")
                };
                out.push((
                    m0.clone(),
                    Built {
                        shape: format!(
                            "{}{keep}]{}",
                            &built.shape[..pos],
                            &built.shape[pos + pat.len()..]
                        ),
                        vals,
                    },
                ));
            }
        }
    }
    // An integer where a floating point constant is expected.
    let mut from = 0;
    while let Some(off) = built.shape[from..].find("<imm>") {
        let pos = from + off;
        let idx = operand_index(&built.shape, pos);
        let mut vals = built.vals.clone();
        if let Some(v) = vals.get_mut(idx)
            && let Some(f) = match v.radix {
                // A lower-case hexadecimal literal is the raw 8-bit encoding.
                Some(Radix::Hex) => (0..=255).contains(&v.n).then(|| imm8_to_f64(v.n as u32)),
                Some(Radix::Other) => None,
                Some(Radix::Octal) => format!("{:o}", v.n.unsigned_abs())
                    .parse::<f64>()
                    .ok()
                    .map(|x| if v.n < 0 { -x } else { x }),
                _ => Some(v.n as f64),
            }
        {
            v.f = f;
            v.n = 0;
            v.from_int = true;
            out.push((
                m0.clone(),
                Built {
                    shape: format!("{}<fp>{}", &built.shape[..pos], &built.shape[pos + 5..]),
                    vals,
                },
            ));
        }
        from = pos + 5;
    }
    // `bic`/`orn`/`eon` with an immediate are `and`/`orr`/`eor` with the inverted bitmask.
    if let Some(base) = match mnem {
        "bic" => Some("and"),
        "orn" => Some("orr"),
        "eon" => Some("eor"),
        _ => None,
    } && built.shape.ends_with(", <imm>")
        && let Some(last) = built.vals.last()
    {
        let eb = elem_bits(&built.shape);
        let mask = if eb >= 64 { u64::MAX } else { (1u64 << eb) - 1 };
        let ok = if eb >= 64 {
            (i64::MIN as i128..=u64::MAX as i128).contains(&last.n)
        } else {
            (-(mask as i128)..=mask as i128).contains(&last.n)
        };
        if ok {
            let mut vals = built.vals.clone();
            if let Some(l) = vals.last_mut() {
                l.n = (!(last.n as u64) & mask) as i128;
            }
            let b = Built {
                shape: built.shape.clone(),
                vals,
            };
            out.extend(variants(base, &b));
            out.push((base.to_string(), b));
        }
    }
    // A single-register list written without braces (`ld1b z0.b, ...`).
    if let Some(rest) = built.shape.strip_prefix("<z>.")
        && let Some((suf, tail)) = rest.split_once(',')
        && suf.len() == 1
        && !matches!(mnem, "ld1q" | "st1q")
    {
        out.push((
            m0.clone(),
            Built {
                shape: format!("{{z<L1,1>.{suf}}},{tail}"),
                vals: built.vals.clone(),
            },
        ));
    }
    // Bitmask immediates on narrow elements.
    for (suf, to) in [(".b", ".d"), (".h", ".d"), (".s", ".d")] {
        if built.shape.contains(suf) && built.shape.contains("<imm>") {
            let shape = built.shape.replace(suf, to);
            if matches!(mnem, "and" | "orr" | "eor" | "mov" | "dupm")
                && built.shape.ends_with(", <imm>")
            {
                let eb = elem_bits(&built.shape);
                let mask = (1u64 << eb) - 1;
                let mut vals = built.vals.clone();
                if let Some(imm) = vals.last_mut() {
                    let ok = (0..=(mask as i128)).contains(&imm.n)
                        || (imm.n < 0 && imm.n >= -(mask as i128));
                    if ok {
                        let mut x = (imm.n as u64) & mask;
                        let mut s = eb;
                        while s < 64 {
                            x |= x << s;
                            s *= 2;
                        }
                        imm.n = x as i128;
                        out.push((m0.clone(), Built { shape, vals }));
                    }
                }
            }
        }
    }
    out
}

/// Whether the tokens contain an SVE/SME register or list.
pub fn looks_sve(toks: &[Token]) -> bool {
    toks.iter().any(|t| match &t.tok {
        Tok::Ident(n) => {
            let l = n.to_ascii_lowercase();
            let head = l.split('.').next().unwrap_or("");
            matches!(parse_reg(head), Some((k, _)) if matches!(k.as_str(), "z" | "p" | "pn" | "za" | "zah" | "zav"))
                || head == "za"
                || head == "zt0"
        }
        _ => false,
    })
}

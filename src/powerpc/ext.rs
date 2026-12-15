//! Mnemonics that need more than a field table: branches, the extended
//! mnemonics of Power ISA Appendix B and LLVM's other aliases.

use super::ast::{Instruction, Operand};
use super::encode::{InsnCtx, Opd, Val, encode_table};
use super::isa;

/// Size in bytes of the code `insn` assembles to.
pub fn size_of(insn: &Instruction) -> Result<usize, String> {
    Ok(match isa::lookup(&insn.mnemonic) {
        Some(entry) if isa::is_prefixed(entry) => 2,
        // The aliases that expand to a prefixed instruction.
        None if insn.mnemonic == "pla" => 2,
        _ => 1,
    })
}

fn num(v: i128) -> Opd {
    Opd::Val(Val {
        v,
        section: None,
        sliced: false,
        pcrel: false,
        crname: false,
        reloc: false,
    })
}

fn table(name: &str, ops: &[Opd]) -> Result<u64, String> {
    let entry = isa::lookup(name).ok_or_else(|| format!("unknown instruction `{name}`"))?;
    encode_table(name, entry, ops, (0, false))
}

/// The constant value of an operand, or an error naming what was expected.
fn constant(op: &Opd, what: &str) -> Result<i128, String> {
    match op {
        Opd::Val(v) if v.section.is_none() && !v.crname => Ok(v.v),
        _ => Err(format!("{what} must be a constant")),
    }
}

/// Encode one instruction to its words.
pub fn encode(ctx: &InsnCtx<'_>, insn: &Instruction) -> Result<Vec<u32>, String> {
    let word = encode_word(ctx, insn)?;
    // Prefixed instructions are two words, the prefix first.
    Ok(if word >> 32 != 0 {
        vec![(word >> 32) as u32, word as u32]
    } else {
        vec![word as u32]
    })
}

fn encode_word(ctx: &InsnCtx<'_>, insn: &Instruction) -> Result<u64, String> {
    let name = insn.mnemonic.as_str();
    let ops = insn
        .operands
        .iter()
        .map(|o: &Operand| ctx.eval_operand(o))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(result) = alias(ctx, name, &ops) {
        return result;
    }
    let entry = isa::lookup(name).ok_or_else(|| format!("unknown instruction `{name}`"))?;
    encode_table(name, entry, &ops, (ctx.pc(), ctx.little_endian()))
}

// ---------------------------------------------------------------------------
// Extended mnemonics
// ---------------------------------------------------------------------------

fn alias(ctx: &InsnCtx<'_>, name: &str, ops: &[Opd]) -> Option<Result<u64, String>> {
    if let Some(r) = branch(ctx, name, ops) {
        return Some(r);
    }
    if name == "pla" {
        return Some(pla(ctx, ops));
    }
    simple_alias(name, ops)
}

/// `pla rt, d(ra)` is `paddi rt, ra, d, 0` and `pla rt, label` is the
/// PC-relative `paddi rt, 0, label, 1`.
fn pla(ctx: &InsnCtx<'_>, ops: &[Opd]) -> Result<u64, String> {
    let (rt, base, disp, r) = match ops {
        [rt, Opd::Mem { disp, base }] => (*rt, *base, *disp, num(0)),
        [rt, Opd::Val(target)] => (*rt, *num_val(0), *target, num(1)),
        _ => return Err("invalid operands for `pla`".into()),
    };
    let entry = isa::lookup("paddi").ok_or("unknown instruction `paddi`")?;
    encode_table(
        "pla",
        entry,
        &[rt, Opd::Val(base), Opd::Val(disp), r],
        (ctx.pc(), ctx.little_endian()),
    )
}

fn num_val(v: i128) -> Box<Val> {
    Box::new(Val {
        v,
        section: None,
        sliced: false,
        pcrel: false,
        crname: false,
        reloc: false,
    })
}

/// A derived operand: its value is a slice of the computation, so the
/// range check is skipped and the bits are masked into the field.
fn derived(v: i128) -> Opd {
    Opd::Val(Val {
        v,
        section: None,
        sliced: true,
        pcrel: false,
        crname: false,
        reloc: false,
    })
}

/// A constant operand within `0..=max`.
fn uimm(op: &Opd, what: &str, max: i128) -> Result<i128, String> {
    let v = constant(op, what)?;
    if !(0..=max).contains(&v) {
        return Err(format!("{what} out of range (0 to {max})"));
    }
    Ok(v)
}

/// Names of special purpose registers with `mf`/`mt` mnemonics:
/// (name, SPR for mf, SPR for mt).
const SPRS: &[(&str, Option<u16>, Option<u16>)] = &[
    ("xer", Some(1), Some(1)),
    ("lr", Some(8), Some(8)),
    ("ctr", Some(9), Some(9)),
    ("dscr", Some(17), Some(17)),
    ("dsisr", Some(18), Some(18)),
    ("dar", Some(19), Some(19)),
    ("dec", Some(22), Some(22)),
    ("sdr1", Some(25), Some(25)),
    ("srr0", Some(26), Some(26)),
    ("srr1", Some(27), Some(27)),
    ("cfar", Some(28), Some(28)),
    ("amr", Some(29), Some(29)),
    ("pid", Some(48), Some(48)),
    ("vrsave", Some(256), Some(256)),
    ("asr", Some(280), Some(280)),
    ("dccr", Some(1018), Some(1018)),
    ("iccr", Some(1019), Some(1019)),
    ("spefscr", Some(512), Some(512)),
    ("pvr", Some(287), None),
    ("tbl", Some(268), Some(284)),
    ("tbu", Some(269), Some(285)),
    ("sprg0", Some(272), Some(272)),
    ("sprg1", Some(273), Some(273)),
    ("sprg2", Some(274), Some(274)),
    ("sprg3", Some(275), Some(275)),
    ("sprg4", Some(260), Some(260)),
    ("sprg5", Some(261), Some(261)),
    ("sprg6", Some(262), Some(262)),
    ("sprg7", Some(263), Some(263)),
    ("uamr", Some(13), Some(13)),
    ("dear", Some(981), Some(981)),
    ("esr", Some(980), Some(980)),
    ("ppr", Some(896), Some(896)),
    ("rtcu", Some(4), None),
    ("rtcl", Some(5), None),
    ("tcr", Some(986), Some(986)),
];

const TRAP_CONDS: &[(&str, i128)] = &[
    ("lt", 16),
    ("le", 20),
    ("eq", 4),
    ("ge", 12),
    ("gt", 8),
    ("nl", 12),
    ("ne", 24),
    ("ng", 20),
    ("llt", 2),
    ("lle", 6),
    ("lge", 5),
    ("lgt", 1),
    ("lnl", 5),
    ("lng", 6),
    ("u", 31),
];

/// Aliases that rewrite to a table instruction by transforming operands.
fn simple_alias(name: &str, ops: &[Opd]) -> Option<Result<u64, String>> {
    let (base, dot) = match name.strip_suffix('.') {
        Some(base) => (base, "."),
        None => (name, ""),
    };
    let to = |real: &str, new_ops: &[Opd]| table(&format!("{real}{dot}"), new_ops);
    let arity = |n: usize| -> Result<(), String> {
        match ops.len().cmp(&n) {
            std::cmp::Ordering::Less => Err(format!("too few operands for `{name}`")),
            std::cmp::Ordering::Greater => Err(format!("too many operands for `{name}`")),
            std::cmp::Ordering::Equal => Ok(()),
        }
    };
    macro_rules! tryit {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            }
        };
    }
    let r = match base {
        _ if base.len() > 2
            && (base.starts_with("tw") || base.starts_with("td"))
            && dot.is_empty()
            && trap_alias(base, ops).is_some() =>
        {
            trap_alias(base, ops)?
        }
        "mtocrf" | "mfocrf" if dot.is_empty() => {
            tryit!(arity(2));
            let fxm = &ops[if base == "mtocrf" { 0 } else { 1 }];
            let v = tryit!(constant(fxm, "FXM"));
            if !(0..=255).contains(&v) || v.count_ones() != 1 {
                return Some(Err("FXM must select exactly one CR field".into()));
            }
            table(base, ops)
        }
        "mr" | "not" => {
            tryit!(arity(2));
            let real = if base == "mr" { "or" } else { "nor" };
            to(real, &[ops[0], ops[1], ops[1]])
        }
        "nop" if dot.is_empty() => {
            tryit!(arity(0));
            Ok(0x6000_0000)
        }
        "xnop" if dot.is_empty() => {
            tryit!(arity(0));
            Ok(0x6800_0000)
        }
        "trap" if dot.is_empty() => {
            tryit!(arity(0));
            Ok(0x7fe0_0008)
        }
        "subi" | "subis" | "subic" => {
            tryit!(arity(3));
            let real = match base {
                "subi" => "addi",
                "subis" => "addis",
                _ => "addic",
            };
            let Opd::Val(v) = ops[2] else {
                return Some(Err("invalid operand".into()));
            };
            if v.sliced || v.section.is_some() {
                return Some(Err("operand 3 must be a constant".into()));
            }
            if !(-32768..=32767).contains(&v.v) {
                return Some(Err("operand 3 is out of range (-32768 to 32767)".into()));
            }
            // The negated value is stored as a 16-bit field.
            to(real, &[ops[0], ops[1], derived(-v.v)])
        }
        "subpcis" if dot.is_empty() => {
            tryit!(arity(2));
            let Opd::Val(v) = ops[1] else {
                return Some(Err("invalid operand".into()));
            };
            if v.section.is_some() || !(-32768..=32767).contains(&v.v) {
                return Some(Err("operand 2 is out of range (-32768 to 32767)".into()));
            }
            table("addpcis", &[ops[0], derived(-v.v)])
        }
        "la" if dot.is_empty() => {
            tryit!(arity(2));
            let Opd::Mem { disp, base } = ops[1] else {
                return Some(Err("invalid operand 2 for `la`".into()));
            };
            table("addi", &[ops[0], Opd::Mem { disp, base }])
                .or_else(|_| table("addi", &[ops[0], Opd::Val(base), Opd::Val(disp)]))
        }
        "vmr" | "vnot" | "xxswapd" | "xvmovdp" | "xvmovsp" | "xxlnot" | "xxspltd" | "xxmrghd"
        | "xxmrgld"
            if dot.is_empty() =>
        {
            let real = match base {
                "vmr" => "vor",
                "vnot" => "vnor",
                "xxswapd" => "xxpermdi",
                "xvmovdp" => "xvcpsgndp",
                "xvmovsp" => "xvcpsgnsp",
                "xxlnot" => "xxlnor",
                "xxspltd" => "xxpermdi",
                _ => "xxpermdi",
            };
            match base {
                "xxmrghd" | "xxmrgld" => {
                    tryit!(arity(3));
                    table(
                        real,
                        &[
                            ops[0],
                            ops[1],
                            ops[2],
                            num(if base == "xxmrghd" { 0 } else { 3 }),
                        ],
                    )
                }
                "xxswapd" => {
                    tryit!(arity(2));
                    table(real, &[ops[0], ops[1], ops[1], num(2)])
                }
                "xxspltd" => {
                    tryit!(arity(3));
                    let uim = tryit!(uimm(&ops[2], "UIM", 1));
                    table(
                        real,
                        &[ops[0], ops[1], ops[1], num(if uim == 0 { 0 } else { 3 })],
                    )
                }
                _ => {
                    tryit!(arity(2));
                    table(real, &[ops[0], ops[1], ops[1]])
                }
            }
        }
        "crset" | "crclr" => {
            tryit!(arity(1));
            to(
                if base == "crset" { "creqv" } else { "crxor" },
                &[ops[0], ops[0], ops[0]],
            )
        }
        "crmove" | "crnot" => {
            tryit!(arity(2));
            to(
                if base == "crmove" { "cror" } else { "crnor" },
                &[ops[0], ops[1], ops[1]],
            )
        }
        "mtcr" if dot.is_empty() => {
            tryit!(arity(1));
            table("mtcrf", &[num(255), ops[0]])
        }
        "mftb" | "mftbl" | "mftbu" if dot.is_empty() => {
            let spr = match (base, ops.len()) {
                ("mftb", 1) | ("mftbl", 1) => 268,
                ("mftbu", 1) => 269,
                ("mftb", 2) => tryit!(constant(&ops[1], "SPR")),
                _ => return Some(Err(format!("invalid operands for `{name}`"))),
            };
            table("mfspr", &[ops[0], num(spr)])
        }
        "mfsprg" | "mtsprg" if dot.is_empty() => {
            tryit!(arity(2));
            let (n, reg) = if base == "mfsprg" { (1, 0) } else { (0, 1) };
            let n = tryit!(uimm(&ops[n], "SPRG number", 7));
            let spr = if n < 4 { 272 + n } else { 256 + n };
            if base == "mfsprg" {
                table("mfspr", &[ops[reg], num(spr)])
            } else {
                table("mtspr", &[num(spr), ops[reg]])
            }
        }
        _ if dot.is_empty()
            && name.len() > 2
            && (name.starts_with("mf") || name.starts_with("mt")) =>
        {
            let spr_name = &name[2..];
            let found = SPRS.iter().find(|(n, _, _)| *n == spr_name)?;
            tryit!(arity(1));
            if name.starts_with("mf") {
                let spr = found.1?;
                table("mfspr", &[ops[0], num(spr.into())])
            } else {
                let spr = found.2?;
                table("mtspr", &[num(spr.into()), ops[0]])
            }
        }
        _ => {
            return rotate_alias(name, base, dot, ops)
                .or_else(|| compare_alias(name, ops))
                .or_else(|| trap_alias(base, ops));
        }
    };
    Some(r)
}

/// `tweq`, `tdlti`, `twui` ...: trap instructions with a mnemonic condition.
fn trap_alias(name: &str, ops: &[Opd]) -> Option<Result<u64, String>> {
    let rest = name
        .strip_prefix("tw")
        .map(|r| (r, "tw"))
        .or_else(|| name.strip_prefix("td").map(|r| (r, "td")))?;
    let (cond, immediate) = match rest.0.strip_suffix('i') {
        Some(c) if TRAP_CONDS.iter().any(|(n, _)| *n == c) => (c, true),
        _ => (rest.0, false),
    };
    let to = TRAP_CONDS.iter().find(|(n, _)| *n == cond)?.1;
    if ops.len() != 2 {
        return Some(Err(format!("invalid number of operands for `{name}`")));
    }
    let real = format!("{}{}", rest.1, if immediate { "i" } else { "" });
    Some(table(&real, &[num(to), ops[0], ops[1]]))
}

/// `cmpwi`, `cmpd` and friends: an optional CR field, then the operands.
fn compare_alias(name: &str, ops: &[Opd]) -> Option<Result<u64, String>> {
    let (real, l) = match name {
        "cmpwi" => ("cmpi", 0),
        "cmpdi" => ("cmpi", 1),
        "cmplwi" => ("cmpli", 0),
        "cmpldi" => ("cmpli", 1),
        "cmpw" => ("cmp", 0),
        "cmpd" => ("cmp", 1),
        "cmplw" => ("cmpl", 0),
        "cmpld" => ("cmpl", 1),
        _ => return None,
    };
    let (crf, rest) = match ops.len() {
        2 => (num(0), ops),
        3 => (ops[0], &ops[1..]),
        _ => return Some(Err(format!("invalid number of operands for `{name}`"))),
    };
    Some(table(real, &[crf, num(l), rest[0], rest[1]]))
}

/// Rotate and shift mnemonics whose operands are derived from the rotate
/// instructions' fields.
fn rotate_alias(name: &str, base: &str, dot: &str, ops: &[Opd]) -> Option<Result<u64, String>> {
    // (real mnemonic, operand count, 32-bit or 64-bit field limit)
    let (real, count, limit): (&str, usize, i128) = match base {
        "slwi" | "srwi" | "clrrwi" | "rotrwi" => ("rlwinm", 3, 31),
        "clrlslwi" | "extlwi" | "extrwi" => ("rlwinm", 4, 31),
        "inslwi" | "insrwi" => ("rlwimi", 4, 31),
        "sldi" | "clrrdi" => ("rldicr", 3, 63),
        "srdi" | "rotrdi" => ("rldicl", 3, 63),
        "clrlsldi" => ("rldic", 4, 63),
        "extldi" => ("rldicr", 4, 63),
        "extrdi" => ("rldicl", 4, 63),
        "insrdi" => ("rldimi", 4, 63),
        _ => return None,
    };
    if ops.len() != count {
        return Some(Err(format!("invalid number of operands for `{name}`")));
    }
    let run = || -> Result<u64, String> {
        let (mut n, mut b) = (uimm(&ops[2], "operand 3", limit)?, 0);
        if count == 4 {
            b = uimm(&ops[3], "operand 4", limit)?;
        }
        // These two take the clear count first and the shift second.
        if matches!(base, "clrlslwi" | "clrlsldi") {
            std::mem::swap(&mut n, &mut b);
        }
        let w = limit + 1;
        let (sh, mb, me): (i128, i128, i128) = match base {
            "slwi" => (n, 0, 31 - n),
            "srwi" => (w - n, n, 31),
            "clrrwi" => (0, 0, 31 - n),
            "rotrwi" => (w - n, 0, 31),
            "clrlslwi" => (n, b - n, 31 - n),
            "extlwi" => (b, 0, n - 1),
            "extrwi" => (b + n, w - n, 31),
            "inslwi" => (w - b, b, b + n - 1),
            "insrwi" => (w - (b + n), b, b + n - 1),
            "sldi" => (n, 63 - n, 0),
            "srdi" => (w - n, n, 0),
            "clrrdi" => (0, 63 - n, 0),
            "rotrdi" => (w - n, 0, 0),
            "clrlsldi" => (n, b - n, 0),
            "extldi" => (b, n - 1, 0),
            "extrdi" => (b + n, w - n, 0),
            "insrdi" => (w - (b + n), b, 0),
            _ => return Err("internal error".into()),
        };
        let name = format!("{real}{dot}");
        if limit == 31 {
            table(
                &name,
                &[ops[0], ops[1], derived(sh), derived(mb), derived(me)],
            )
        } else {
            // The 64-bit forms take one mask operand.
            table(&name, &[ops[0], ops[1], derived(sh), derived(mb)])
        }
    };
    Some(run())
}

// ---------------------------------------------------------------------------
// Branches
// ---------------------------------------------------------------------------

struct Cond {
    name: &'static str,
    bo: u32,
    bit: u32,
}

const CONDS: &[Cond] = &[
    Cond {
        name: "lt",
        bo: 12,
        bit: 0,
    },
    Cond {
        name: "le",
        bo: 4,
        bit: 1,
    },
    Cond {
        name: "eq",
        bo: 12,
        bit: 2,
    },
    Cond {
        name: "ge",
        bo: 4,
        bit: 0,
    },
    Cond {
        name: "gt",
        bo: 12,
        bit: 1,
    },
    Cond {
        name: "nl",
        bo: 4,
        bit: 0,
    },
    Cond {
        name: "ne",
        bo: 4,
        bit: 2,
    },
    Cond {
        name: "ng",
        bo: 4,
        bit: 1,
    },
    Cond {
        name: "so",
        bo: 12,
        bit: 3,
    },
    Cond {
        name: "ns",
        bo: 4,
        bit: 3,
    },
    Cond {
        name: "un",
        bo: 12,
        bit: 3,
    },
    Cond {
        name: "nu",
        bo: 4,
        bit: 3,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    /// Condition mnemonic with an optional leading CR field operand.
    Cond(usize),
    /// `bt`/`bf`/`bdnzt`...: BO fixed, BI explicit.
    Explicit(u32),
    /// `bdnz`/`bdz`: no condition.
    Count(u32),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dest {
    Relative,
    Absolute,
    Lr,
    Ctr,
}

struct Branch {
    family: Family,
    dest: Dest,
    link: bool,
    hint: Option<bool>,
}

const SUFFIXES: &[(&str, Dest, bool)] = &[
    ("", Dest::Relative, false),
    ("a", Dest::Absolute, false),
    ("l", Dest::Relative, true),
    ("la", Dest::Absolute, true),
    ("lr", Dest::Lr, false),
    ("lrl", Dest::Lr, true),
    ("ctr", Dest::Ctr, false),
    ("ctrl", Dest::Ctr, true),
];

fn parse_branch(name: &str) -> Option<Branch> {
    let (base, hint) = match name.as_bytes().last()? {
        b'+' => (&name[..name.len() - 1], Some(true)),
        b'-' => (&name[..name.len() - 1], Some(false)),
        _ => (name, None),
    };
    let rest = base.strip_prefix('b')?;
    let mut families: Vec<(&str, Family)> = vec![
        ("dnzt", Family::Explicit(8)),
        ("dnzf", Family::Explicit(0)),
        ("dzt", Family::Explicit(10)),
        ("dzf", Family::Explicit(2)),
        ("dnz", Family::Count(16)),
        ("dz", Family::Count(18)),
        ("t", Family::Explicit(12)),
        ("f", Family::Explicit(4)),
    ];
    for (i, c) in CONDS.iter().enumerate() {
        families.push((c.name, Family::Cond(i)));
    }
    for (prefix, family) in families {
        let Some(tail) = rest.strip_prefix(prefix) else {
            continue;
        };
        for (suffix, dest, link) in SUFFIXES {
            if tail != *suffix {
                continue;
            }
            // `bdnzctr` and friends do not exist.
            let counting = !matches!(family, Family::Cond(_)) && prefix.starts_with('d');
            if counting && *dest == Dest::Ctr {
                continue;
            }
            // Hints exist for the plain count and condition forms only.
            let hintable = !matches!(family, Family::Explicit(bo) if bo != 12 && bo != 4);
            if hint.is_some() && !hintable {
                continue;
            }
            return Some(Branch {
                family,
                dest: *dest,
                link: *link,
                hint,
            });
        }
    }
    None
}

fn branch(ctx: &InsnCtx<'_>, name: &str, ops: &[Opd]) -> Option<Result<u64, String>> {
    match name {
        "b" | "ba" | "bl" | "bla" => {
            return Some(direct_branch(ctx, name, ops).map(u64::from));
        }
        "bc" | "bca" | "bcl" | "bcla" => {
            return Some(conditional_branch(ctx, name, ops, 0).map(u64::from));
        }
        // `bc+` and `bc-` hint the branch: they set the two low BO bits.
        "bc+" | "bca+" | "bcl+" | "bcla+" | "bc-" | "bca-" | "bcl-" | "bcla-" => {
            let hint = if name.ends_with('+') { 3 } else { 2 };
            let base = &name[..name.len() - 1];
            return Some(conditional_branch(ctx, base, ops, hint).map(u64::from));
        }
        "bclr" | "bclrl" | "bcctr" | "bcctrl" => {
            return Some(register_branch(name, ops).map(u64::from));
        }
        "blr" | "blrl" | "bctr" | "bctrl" => {
            if !ops.is_empty() {
                return Some(Err(format!("too many operands for `{name}`")));
            }
            let xo = if name.starts_with("blr") { 16 } else { 528 };
            let lk = u32::from(name.ends_with('l'));
            return Some(Ok(u64::from((19u32 << 26) | (20 << 21) | (xo << 1) | lk)));
        }
        _ => {}
    }
    let b = parse_branch(name)?;
    Some(extended_branch(ctx, name, &b, ops).map(u64::from))
}

/// Like `constant` for a CR field or bit, where `cr1`, `lt`... are valid.
fn cr_constant(op: &Opd, what: &str) -> Result<i128, String> {
    match op {
        Opd::Val(v) if v.section.is_none() => Ok(v.v),
        _ => Err(format!("{what} must be a constant")),
    }
}

fn field(op: &Opd, what: &str, max: i128) -> Result<u32, String> {
    let v = if what == "BO" {
        constant(op, what)?
    } else {
        cr_constant(op, what)?
    };
    if !(0..=max).contains(&v) {
        return Err(format!("{what} out of range (0 to {max})"));
    }
    Ok(v as u32)
}

/// The displacement or address field of a branch to `target`.
fn branch_field(ctx: &InsnCtx<'_>, target: &Opd, absolute: bool, bits: u32) -> Result<u32, String> {
    let Opd::Val(val) = target else {
        return Err("invalid branch target".into());
    };
    if val.sliced {
        return Err("unsupported relocation type in a branch target".into());
    }
    let value = if absolute {
        val.v
    } else if val.section.is_none() {
        // A plain constant is the displacement itself, as in LLVM.
        val.v
    } else {
        val.v - ctx.pc()
    };
    let limit = 1i128 << (bits - 1);
    if value % 4 != 0 {
        return Err("branch target is not a multiple of 4".into());
    }
    if value < -limit || value >= limit {
        return Err(format!(
            "branch target out of range ({} to {})",
            -limit,
            limit - 4
        ));
    }
    Ok((value as u32) & ((1u32 << bits) - 1) & !3)
}

fn direct_branch(ctx: &InsnCtx<'_>, name: &str, ops: &[Opd]) -> Result<u32, String> {
    let [target] = ops else {
        return Err(format!("`{name}` takes one operand"));
    };
    let absolute = name.ends_with('a');
    let link = name == "bl" || name == "bla";
    let field = branch_field(ctx, target, absolute, 26)?;
    Ok((18 << 26) | field | u32::from(absolute) << 1 | u32::from(link))
}

fn conditional_branch(
    ctx: &InsnCtx<'_>,
    name: &str,
    ops: &[Opd],
    hint: u32,
) -> Result<u32, String> {
    let [bo, bi, target] = ops else {
        return Err(format!("`{name}` takes three operands"));
    };
    let absolute = name == "bca" || name == "bcla";
    let link = name == "bcl" || name == "bcla";
    let bo = field(bo, "BO", 31)? | hint;
    let bi = field(bi, "BI", 31)?;
    let field = branch_field(ctx, target, absolute, 16)?;
    Ok((16 << 26) | bo << 21 | bi << 16 | field | u32::from(absolute) << 1 | u32::from(link))
}

fn register_branch(name: &str, ops: &[Opd]) -> Result<u32, String> {
    let (bo, bi, bh) = match ops {
        [bo, bi] => (bo, bi, None),
        [bo, bi, bh] => (bo, bi, Some(bh)),
        _ => return Err(format!("`{name}` takes two or three operands")),
    };
    let bh = match bh {
        Some(bh) => constant(bh, "BH")? as u32 & 3,
        None => 0,
    };
    let xo = if name.starts_with("bclr") { 16 } else { 528 };
    let link = u32::from(name.ends_with('l'));
    Ok((19 << 26)
        | field(bo, "BO", 31)? << 21
        | field(bi, "BI", 31)? << 16
        | bh << 11
        | xo << 1
        | link)
}

fn extended_branch(ctx: &InsnCtx<'_>, name: &str, b: &Branch, ops: &[Opd]) -> Result<u32, String> {
    let mut ops = ops;
    let register_dest = matches!(b.dest, Dest::Lr | Dest::Ctr);
    let (mut bo, bi) = match b.family {
        Family::Cond(i) => {
            let cond = &CONDS[i];
            // An optional leading CR field operand.
            let wanted = if register_dest { 0 } else { 1 };
            let crf = if ops.len() == wanted + 1 {
                let c = field(&ops[0], "condition register field", 7)?;
                ops = &ops[1..];
                c
            } else {
                0
            };
            (cond.bo, crf * 4 + cond.bit)
        }
        Family::Explicit(bo) => {
            let Some(first) = ops.first() else {
                return Err(format!("too few operands for `{name}`"));
            };
            let bi = field(first, "BI", 31)?;
            ops = &ops[1..];
            (bo, bi)
        }
        Family::Count(bo) => (bo, 0),
    };
    if let Some(taken) = b.hint {
        bo |= if bo & 16 != 0 { 8 } else { 2 } | u32::from(taken);
    }
    let link = u32::from(b.link);
    match b.dest {
        Dest::Lr | Dest::Ctr => {
            if !ops.is_empty() {
                return Err(format!("too many operands for `{name}`"));
            }
            let xo = if b.dest == Dest::Lr { 16 } else { 528 };
            Ok((19 << 26) | bo << 21 | bi << 16 | xo << 1 | link)
        }
        Dest::Relative | Dest::Absolute => {
            let [target] = ops else {
                return Err(format!("`{name}` takes a branch target"));
            };
            let absolute = b.dest == Dest::Absolute;
            let field = branch_field(ctx, target, absolute, 16)?;
            Ok((16 << 26) | bo << 21 | bi << 16 | field | u32::from(absolute) << 1 | link)
        }
    }
}

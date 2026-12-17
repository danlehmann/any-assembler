//! Instruction selection and encoding.

use super::ast::*;
use super::features::X86Features;
use super::regs::{Reg, RegClass};
use super::table::{Evex, Form, K, Role, Vc, table};

/// Symbol and expression services provided by the layout driver.
pub trait Env {
    /// Full value of an expression (addresses include section bases).
    fn eval(&self, e: &Expr) -> Result<i128, String>;
    /// The value if the expression is a constant at parse time (LLVM folds
    /// such operands before choosing an instruction form).
    fn const_value(&self, e: &Expr) -> Option<i128>;
    /// Whether a branch to this expression may use a short form: all its
    /// symbols are labels in the current section.
    fn short_branch_ok(&self, e: &Expr) -> bool;
    /// Whether the expression resolves to an absolute value at assembly time
    /// (for example a difference of two labels in one section).
    fn is_absolute(&self, e: &Expr) -> bool;
    /// Whether symbol values are final (range errors are only reported then).
    fn strict(&self) -> bool;
}

pub struct Ctx<'a> {
    pub env: &'a dyn Env,
    pub features: X86Features,
    /// Address of the instruction.
    pub addr: u64,
    /// Use the near form of a relaxable branch.
    pub long_branch: bool,
    /// Make no relaxation decisions: keep short forms (sizing only).
    pub optimistic: bool,
    /// Use the wide immediate form (decided by an earlier relaxation step).
    pub wide: bool,
    /// Report (rather than apply) a needed wide immediate.
    pub decide: bool,
}

#[derive(Debug)]
pub enum EncErr {
    /// A relaxable `imm8` operand does not fit; use the wide immediate form.
    NeedWide,
    /// The short branch does not reach; the long form is needed.
    NeedLong,
    Msg(String),
}

impl From<String> for EncErr {
    fn from(s: String) -> Self {
        EncErr::Msg(s)
    }
}

impl From<&str> for EncErr {
    fn from(s: &str) -> Self {
        EncErr::Msg(s.to_string())
    }
}

type R<T> = Result<T, EncErr>;

fn err<T>(s: impl Into<String>) -> R<T> {
    Err(EncErr::Msg(s.into()))
}

#[derive(Debug, Default)]
pub struct Encoded {
    pub bytes: Vec<u8>,
    /// The instruction is a relaxable branch (it began as a short form).
    pub relaxable: bool,
}

struct Fixup {
    pos: usize,
    size: u8,
    value: i128,
    pcrel: bool,
    /// The field is sign-extended by the CPU.
    signed: bool,
    /// The value is known exactly (not a symbol address).
    exact: bool,
}

struct Opnd<'a> {
    op: &'a Operand,
    konst: Option<i128>,
}

fn reg_of<'a>(o: &'a Opnd) -> Option<&'a Reg> {
    match &o.op.kind {
        OpKind::Reg(r) => Some(r),
        _ => None,
    }
}

fn mem_of<'a>(o: &'a Opnd) -> Option<&'a Mem> {
    match &o.op.kind {
        OpKind::Mem(m) => Some(m),
        _ => None,
    }
}

fn fits_signed(v: i128, bits: u32) -> bool {
    v >= -(1i128 << (bits - 1)) && v < (1i128 << (bits - 1))
}

fn fits_range(v: i128, bits: u32) -> bool {
    v >= -(1i128 << (bits - 1)) && v < (1i128 << bits)
}

fn vclass(c: Vc) -> RegClass {
    match c {
        Vc::X => RegClass::Xmm,
        Vc::Y => RegClass::Ymm,
        Vc::Z => RegClass::Zmm,
        Vc::Q => RegClass::Mmx,
        Vc::T => RegClass::Tmm,
        Vc::K => RegClass::K,
    }
}

fn gpr_matches(r: &Reg, bits: u16) -> bool {
    r.gpr_bits() == Some(bits)
}

/// An absolute memory reference with no base or index register.
fn is_absolute(m: &Mem) -> bool {
    m.base.is_none() && m.index.is_none()
}

/// Whether an operand uses an extended general-purpose register (`r16`-`r31`).
fn has_egpr(o: &Operand) -> bool {
    let hi = |r: &Reg| r.gpr_bits().is_some() && r.num >= 16;
    match &o.kind {
        OpKind::Reg(r) => hi(r),
        OpKind::Mem(m) => m.base.as_ref().is_some_and(hi) || m.index.as_ref().is_some_and(hi),
        _ => false,
    }
}

/// Whether a legacy form has no REX2 encoding with extended registers (REX2 only carries the
/// opcode maps 0 and 0F; LLVM also rejects the `xsave` family).
fn rex2_incapable(f: &Form) -> bool {
    let op = match f.opcode.as_slice() {
        [0x9b, rest @ ..] if !rest.is_empty() => rest,
        all => all,
    };
    f.mnem.starts_with("xsave")
        || f.mnem.starts_with("xrstor")
        || (!matches!(op, [b] if *b != 0x0f)
            && !matches!(op, [0x0f, b, ..] if !matches!(*b, 0x38 | 0x3a)))
}

/// The displacement pseudo prefix in effect (`{disp8}` or `{disp32}`, the last one wins).
fn disp_pseudo(prefixes: &[Prefix]) -> Option<Pseudo> {
    prefixes.iter().rev().find_map(|p| match p {
        Prefix::Pseudo(q @ (Pseudo::Disp8 | Pseudo::Disp32)) => Some(*q),
        _ => None,
    })
}

/// The encoding pseudo prefix in effect: the last of `{vex}`, `{vex2}`, `{vex3}`, `{evex}` and
/// `{rex}` and `{rex2}` (`{nf}` is a separate flag).
fn encoding_pseudo(prefixes: &[Prefix]) -> Option<Pseudo> {
    prefixes.iter().rev().find_map(|p| match p {
        Prefix::Pseudo(
            q @ (Pseudo::Vex
            | Pseudo::Vex2
            | Pseudo::Vex3
            | Pseudo::Evex
            | Pseudo::Rex
            | Pseudo::Rex2),
        ) => Some(*q),
        _ => None,
    })
}

fn has_vec_index(m: &Mem) -> bool {
    m.index
        .is_some_and(|i| matches!(i.class, RegClass::Xmm | RegClass::Ymm | RegClass::Zmm))
}

fn mem_size_ok(m: &Mem, bits: u16) -> bool {
    bits == 0 || m.size.is_none_or(|s| s as u32 * 8 == bits as u32)
}

/// Memory operands that cannot use ModRM addressing (absolute address beyond 32 bits).
fn mem_encodable(m: &Mem, env: &dyn Env) -> bool {
    if has_vec_index(m) {
        return false;
    }
    if is_absolute(m)
        && let Some(v) = env.const_value(&m.disp)
    {
        return fits_signed(v, 32);
    }
    true
}

fn imm_matches(k: K, o: &Opnd) -> bool {
    if !matches!(o.op.kind, OpKind::Imm(_)) {
        return false;
    }
    let c = o.konst;
    let Some(v) = c else {
        // LLVM assumes a non-constant immediate fits and relaxes it later.
        return matches!(
            k,
            K::Ib | K::Ibl | K::Ibs(_) | K::Id | K::Is | K::Iz(_) | K::Iq | K::Iv(_) | K::Iw
        );
    };
    match k {
        K::One => v == 1,
        K::Ib => (-128..=255).contains(&v),
        K::Ibl => true,
        K::Ibs(osz) => match osz {
            16 => (-128..=127).contains(&v) || (0xff80..=0xffff).contains(&v),
            32 => (-128..=127).contains(&v) || (0xffff_ff80..=0xffff_ffff).contains(&v),
            _ => (-128..=127).contains(&v),
        },
        K::Iw | K::Id => true,
        K::Is => fits_signed(v, 32),
        K::Iz(osz) => match osz {
            16 | 32 => true,
            _ => fits_signed(v, 32),
        },
        K::Iq => (-(1i128 << 63)..(1i128 << 64)).contains(&v),
        K::Iv(osz) => match osz {
            16 | 32 => true,
            _ => (-(1i128 << 63)..(1i128 << 64)).contains(&v),
        },
        _ => false,
    }
}

fn operand_matches(k: K, o: &Opnd, env: &dyn Env) -> bool {
    let reg = reg_of(o);
    let mem = mem_of(o);
    match k {
        K::G(b) | K::R(b) | K::O(b) | K::Acc(b) | K::Hg(b) => {
            let Some(r) = reg else { return false };
            if !gpr_matches(r, b) {
                return false;
            }
            match k {
                K::Acc(_) => r.num == 0 && r.class != RegClass::G8High,
                _ => true,
            }
        }
        K::E(b) => match (reg, mem) {
            (Some(r), _) => gpr_matches(r, b),
            (_, Some(m)) => mem_size_ok(m, b) && mem_encodable(m, env),
            _ => false,
        },
        K::M(b) => mem.is_some_and(|m| mem_size_ok(m, b) && mem_encodable(m, env)),
        K::Ecx => reg.is_some_and(|r| r.class == RegClass::G32 && r.num == 1),
        K::Cl => reg.is_some_and(|r| r.class == RegClass::G8 && r.num == 1),
        K::Dx => reg.is_some_and(|r| r.class == RegClass::G16 && r.num == 2),
        K::Fs => reg.is_some_and(|r| r.class == RegClass::Seg && r.num == 4),
        K::Gs => reg.is_some_and(|r| r.class == RegClass::Seg && r.num == 5),
        K::Seg => reg.is_some_and(|r| r.class == RegClass::Seg),
        K::Cr => reg.is_some_and(|r| r.class == RegClass::Cr),
        K::Dr => reg.is_some_and(|r| r.class == RegClass::Dr),
        K::St0 => reg.is_some_and(|r| r.class == RegClass::St && r.num == 0),
        K::Sti => reg.is_some_and(|r| r.class == RegClass::St),
        K::Xmm0 => reg.is_some_and(|r| r.class == RegClass::Xmm && r.num == 0),
        K::V(c) | K::U(c) | K::H(c) | K::L(c) => reg.is_some_and(|r| r.class == vclass(c)),
        K::W(c, b) => match (reg, mem) {
            (Some(r), _) => r.class == vclass(c),
            (_, Some(m)) => mem_size_ok(m, b) && mem_encodable(m, env),
            _ => false,
        },
        K::Jb | K::Jz => match &o.op.kind {
            // A bare symbol or (AT&T) address; a numeric immediate target is invalid in LLVM.
            OpKind::Mem(m) => m.bare,
            _ => false,
        },
        // LLVM does not check the registers of string operands.
        K::Xs(b) | K::Yd(b) => mem.is_some_and(|m| {
            mem_size_ok(m, b)
                && m.base.is_some_and(|r| {
                    matches!(
                        r.class,
                        RegClass::G64 | RegClass::G32 | RegClass::Rip | RegClass::Eip
                    )
                })
        }),
        K::Xl => mem.is_some_and(|m| mem_size_ok(m, 8)),
        K::Mo(b) => mem.is_some_and(|m| is_absolute(m) && mem_size_ok(m, b)),
        K::Vsib(c) => mem.is_some_and(|m| m.index.is_some_and(|i| i.class == vclass(c))),
        K::One
        | K::Ib
        | K::Ibl
        | K::Ibs(_)
        | K::Iw
        | K::Id
        | K::Is
        | K::Iz(_)
        | K::Iq
        | K::Iv(_) => imm_matches(k, o),
    }
}

/// Whether an operand is a vector register above `xmm15` (EVEX only).
fn is_high_vec(o: &Operand) -> bool {
    let hi =
        |r: &Reg| r.num >= 16 && matches!(r.class, RegClass::Xmm | RegClass::Ymm | RegClass::Zmm);
    match &o.kind {
        OpKind::Reg(r) => hi(r),
        OpKind::Mem(m) => m.index.as_ref().is_some_and(hi),
        OpKind::Imm(_) => false,
    }
}

/// Whether `o` is an acceptable embedded-broadcast memory operand for operand kind `k` of an
/// EVEX form: the element count `{1toN}` must fill the memory operand of the form.
fn bcst_matches(ev: &Evex, k: K, o: &Opnd, env: &dyn Env) -> bool {
    let (Some(m), Some(n)) = (mem_of(o), o.op.decor.bcst) else {
        return false;
    };
    let bits = match k {
        K::W(_, b) | K::M(b) | K::E(b) => b,
        _ => 0,
    };
    let count = if ev.bn != 0 {
        ev.bn as u16
    } else {
        bits / (8 * ev.bcst.max(1) as u16)
    };
    ev.bcst != 0
        && bits != 0
        && count == n as u16
        && bits % (8 * ev.bcst as u16) == 0
        && m.size.is_none_or(|s| s as u32 == ev.bcst as u32)
        && mem_encodable(m, env)
}

/// The element size in bits of a gather/scatter, from its mnemonic (`vgatherdps`, `vpscatterqq`).
fn vsib_elem_bits(mnem: &str) -> u16 {
    if mnem.ends_with("ps") || mnem.ends_with("dd") || mnem.ends_with("qd") {
        32
    } else {
        64
    }
}

fn match_ops(f: &Form, opnds: &[Opnd], env: &dyn Env) -> bool {
    f.ops.iter().zip(opnds).all(|(k, o)| {
        // LLVM accepts a size keyword on a VSIB operand only if it is the element size.
        if matches!(k, K::Vsib(_))
            && let Some(sz) = mem_of(o).and_then(|m| m.size)
            && sz as u32 * 8 != vsib_elem_bits(&f.mnem) as u32
        {
            return false;
        }
        if o.op.decor.bcst.is_some() {
            f.evex.is_some_and(|ev| bcst_matches(&ev, *k, o, env))
        } else {
            operand_matches(*k, o, env)
        }
    })
}

/// Whether the AVX-512 decorations are supported by EVEX form `f`.
fn decor_ok(ev: &Evex, opnds: &[Opnd], rc: Option<(u8, usize)>) -> bool {
    if let Some((c, pos)) = rc {
        let ok = pos == ev.rcp as usize && if c < 4 { ev.er } else { ev.sae };
        if !ok || opnds.iter().any(|o| mem_of(o).is_some()) {
            return false;
        }
    }
    if let Some(first) = opnds.first() {
        if ev.maskreq && first.op.decor.mask.is_none() {
            return false;
        }
        if first.op.decor.mask.is_some() && !ev.mask {
            return false;
        }
        if first.op.decor.mask.is_some() && first.op.decor.zero && !ev.zero {
            return false;
        }
        // Zeroing a memory destination is invalid (EVEX.z with a store raises #UD).
        if first.op.decor.mask.is_some() && first.op.decor.zero && mem_of(first).is_some() {
            return false;
        }
    }
    true
}

/// Whether a size suffix may select form `f`: the form must have that
/// operand size, or be one of the few size-less forms LLVM gives suffixed
/// spellings (`fnstcww`, `lgdtq`, `fxsaveq`, ...).
fn suffix_fits(f: &Form, size: u16) -> bool {
    // Only the scalar integer conversions take a suffix among vector forms.
    if f.ops
        .iter()
        .any(|k| matches!(k, K::V(_) | K::W(..) | K::U(_) | K::H(_)))
        && !(f.mnem.contains("cvtsi2") || f.mnem.contains("2si"))
    {
        return false;
    }
    match f.size {
        Some(fs) => fs == size,
        None if f.mnem == "call" && f.ops.contains(&K::Jz) => size == 64,
        None => matches!(
            (f.mnem.as_str(), size),
            ("fnstcw" | "fstcw" | "fldcw" | "fnstsw" | "fstsw", 16)
                | ("lgdt" | "lidt" | "sgdt" | "sidt", 64)
                | ("mov" | "sldt" | "smsw" | "str", 16)
        ),
    }
}

/// Whether a table key is itself a size-suffixed spelling (`movzbl`, `nopw`,
/// `lretq`): all its forms have the size its last letter names, so a further
/// suffix is invalid.
fn is_sized_alias(base: &str) -> bool {
    // Never suffixable (a suffix would double one already spelled, or the
    // mnemonic has no operand size).
    if matches!(
        base,
        "cwd"
            | "cmpsd"
            | "invpcid"
            | "rdpid"
            | "movdiri"
            | "wrssd"
            | "wrussd"
            | "lkgs"
            | "vcvttsd2sis"
            | "vcvttss2sis"
            | "vcvttsd2usis"
            | "vcvttss2usis"
            | "clzero"
            | "cwtd"
            | "encodekey128"
            | "encodekey256"
            | "enqcmd"
            | "enqcmds"
            | "incsspd"
            | "invept"
            | "invlpga"
            | "invvpid"
            | "jmpabs"
            | "llwpcb"
            | "lwpins"
            | "lwpval"
            | "movdir64b"
            | "movsd"
            | "pop2"
            | "pop2p"
            | "popp"
            | "psmash"
            | "push2"
            | "push2p"
            | "pushp"
            | "rdmsr"
            | "rdsspd"
            | "senduipi"
            | "skinit"
            | "slwpcb"
            | "tpause"
            | "umonitor"
            | "umwait"
            | "urdmsr"
            | "uwrmsr"
            | "vmload"
            | "vmrun"
            | "vmsave"
            | "wrmsrns"
    ) {
        return true;
    }
    if let Some(stem) = base.strip_suffix(['b', 'w', 'l', 'q'])
        && !stem.is_empty()
        && matches!(
            stem,
            "crc32" | "movs" | "lods" | "stos" | "scas" | "cmps" | "ins" | "outs"
        )
    {
        return true;
    }
    let size = match base.as_bytes().last() {
        Some(b'b') => 8,
        Some(b'w') => 16,
        Some(b'l') => 32,
        Some(b'q') => 64,
        _ => return false,
    };
    table()
        .get(base)
        .is_some_and(|forms| forms.iter().all(|f| f.size == Some(size)))
}

/// Resolve a mnemonic to candidate (table key, suffix size) pairs.
fn candidates(name: &str, intel: bool) -> Vec<(String, Option<u16>)> {
    let t = table();
    let mut v = Vec::new();
    // A mnemonic spelled in the other syntax only is not a mnemonic at all.
    let wrong_syntax = if intel {
        super::table::ATT_ONLY_MNEMONICS.contains(&name)
    } else {
        super::table::INTEL_ONLY_MNEMONICS.contains(&name)
    };
    if !wrong_syntax
        && t.get(name).is_some_and(|forms| {
            forms
                .iter()
                .any(|f| !(f.att_only && intel) && !(f.intel_only && !intel))
        })
    {
        v.push((name.to_string(), None));
    }
    if !intel && name.len() > 1 {
        let (base, sz) = name.split_at(name.len() - 1);
        let size = match sz {
            "b" => Some(8),
            "w" => Some(16),
            "l" => Some(32),
            "q" => Some(64),
            _ => None,
        };
        if let Some(size) = size
            && !matches!(base, "movsxd" | "movzx" | "movsx" | "crc32")
            && !(base.starts_with("cmp") && base.ends_with("xadd"))
            && t.contains_key(base)
            && !super::table::INTEL_ONLY_MNEMONICS.contains(&base)
            && !is_sized_alias(base)
        {
            v.push((base.to_string(), Some(size)));
        }
        // `fxsaveq` and friends are the REX.W spellings.
        if sz == "q"
            && matches!(
                base,
                "fxsave"
                    | "fxrstor"
                    | "xsave"
                    | "xrstor"
                    | "xsaveopt"
                    | "xsavec"
                    | "xsaves"
                    | "xrstors"
            )
        {
            v.push((format!("{base}64"), None));
        }
    }
    v
}

pub fn encode(instr: &Instr, ctx: &Ctx) -> R<Encoded> {
    if ctx.wide {
        return encode_inner(instr, ctx, true);
    }
    match encode_inner(instr, ctx, false) {
        Err(EncErr::NeedWide) if !ctx.decide => encode_inner(instr, ctx, true),
        r => r,
    }
}

fn encode_inner(instr: &Instr, ctx: &Ctx, relaxed: bool) -> R<Encoded> {
    // Normalise operands.
    let mut ops: Vec<Operand> = instr.ops.clone();
    // `mov.intel` is the table's name for the segment-register moves of Intel syntax.
    if instr.mnemonic.contains('.') {
        return err(format!("invalid instruction mnemonic '{}'", instr.mnemonic));
    }
    let mut mnem = instr.mnemonic.as_str();
    let swapped: String;
    if matches!(
        mnem,
        "in" | "out" | "inb" | "inw" | "inl" | "outb" | "outw" | "outl"
    ) {
        for o in &mut ops {
            if let OpKind::Mem(m) = &o.kind
                && m.index.is_none()
                && m.disp.constant() == Some(0)
                && let Some(b) = m.base
                && b.class == RegClass::G16
                && b.num == 2
            {
                o.kind = OpKind::Reg(b);
            }
        }
    }
    if instr.intel {
        for o in &mut ops {
            let OpKind::Mem(m) = &o.kind else { continue };
            if !m.bare || m.seg.is_some() {
                continue;
            }
            if ctx.env.const_value(&m.disp).is_some() {
                // A symbol equated to a constant is an immediate.
                o.kind = OpKind::Imm(m.disp.clone());
            } else if m.disp.sym_count() > 1 && !matches!(mnem, "call" | "jmp") {
                return err("cannot use more than one symbol in memory operand");
            }
        }
    }
    // AT&T x87 arithmetic: one-operand and bare forms, and the long-standing
    // convention that `fsub`/`fdiv` with a register destination (and always
    // the popping `p` forms) are the reverse operations.
    {
        let (base, p) = match mnem.strip_suffix('p') {
            Some(b) if matches!(b, "fadd" | "fmul" | "fsub" | "fsubr" | "fdiv" | "fdivr") => {
                (b, true)
            }
            _ => (mnem, false),
        };
        let arith = matches!(base, "fadd" | "fmul" | "fsub" | "fsubr" | "fdiv" | "fdivr");
        let st = |o: &Operand| match &o.kind {
            OpKind::Reg(r) if r.class == RegClass::St => Some(r.num),
            _ => None,
        };
        let nums: Option<Vec<u8>> = ops.iter().map(st).collect();
        if arith
            && let Some(nums) = nums
            && (!instr.intel || nums.len() < 2 || (p && nums[0] == 0 && nums[1] != 0))
        {
            let mk = |n: u8| Operand::new(OpKind::Reg(Reg::new(RegClass::St, n)));
            let reverse_base = |b: &str| -> String {
                match b {
                    "fsub" => "fsubr",
                    "fsubr" => "fsub",
                    "fdiv" => "fdivr",
                    "fdivr" => "fdiv",
                    other => other,
                }
                .to_string()
            };
            let mut name = base.to_string();
            let mut pop = p;
            let mut flip = false;
            match (nums.as_slice(), pop) {
                ([], false) => pop = true,
                ([], true) => {}
                ([i], false) => ops = vec![mk(0), mk(*i)],
                ([i], true) => ops = vec![mk(*i), mk(0)],
                ([d, s], true) => ops = vec![mk(if *d != 0 { *d } else { *s }), mk(0)],
                ([d, s], false) => flip = *d != 0 && *s == 0,
                _ => {}
            }
            if pop && nums.len() <= 2 {
                ops.truncate(ops.len().min(2));
            }
            if !instr.intel
                && ((pop && matches!(base, "fsub" | "fsubr" | "fdiv" | "fdivr")) || flip)
            {
                name = reverse_base(&name);
            }
            if pop {
                name.push('p');
            }
            swapped = name;
            mnem = swapped.as_str();
        }
    }
    if mnem == "int"
        && ops.len() == 1
        && let OpKind::Imm(e) = &ops[0].kind
        && e.constant() == Some(3)
    {
        mnem = "int3";
        ops.clear();
    }
    if !instr.intel
        && matches!(
            mnem,
            "call"
                | "callq"
                | "calll"
                | "callw"
                | "jmp"
                | "jmpq"
                | "jmpl"
                | "jmpw"
                | "lcall"
                | "lcalll"
                | "lcallq"
                | "lcallw"
                | "ljmp"
                | "ljmpl"
                | "ljmpq"
                | "ljmpw"
        )
    {
        for o in &ops {
            let needs_star = match &o.kind {
                OpKind::Mem(m) => !m.bare,
                OpKind::Reg(_) => true,
                OpKind::Imm(_) => false,
            };
            if needs_star && !o.indirect {
                return err("unknown use of instruction mnemonic without a size suffix");
            }
        }
    }
    // AVX-512 operand decorations.  A standalone `{rn-sae}` / `{sae}` is a pseudo-operand whose
    // position LLVM checks; `{z}` without a write mask is accepted and ignored.
    let mut rc: Option<(u8, usize)> = None;
    {
        let mut real: Vec<Operand> = Vec::with_capacity(ops.len());
        for o in ops.drain(..) {
            if o.deco_only {
                match (o.decor.rc, rc) {
                    (Some(c), None) if o.decor.mask.is_none() && !o.decor.zero => {
                        rc = Some((c, real.len()));
                    }
                    _ => return err("invalid operand for instruction"),
                }
            } else {
                real.push(o);
            }
        }
        ops = real;
        for (i, o) in ops.iter_mut().enumerate() {
            let d = &mut o.decor;
            if d.rc.is_some() {
                return err("invalid operand for instruction");
            }
            if d.mask == Some(0) {
                return err("Register k0 can't be used as write mask");
            }
            if d.bcst.is_some() && !matches!(o.kind, OpKind::Mem(_)) {
                return err("invalid operand for instruction");
            }
            if i != 0 && (d.mask.is_some() || d.zero) {
                return err("invalid operand for instruction");
            }
            if d.mask.is_none() {
                d.zero = false;
            }
        }
    }
    let opnds: Vec<Opnd> = ops
        .iter()
        .map(|op| Opnd {
            op,
            konst: match &op.kind {
                OpKind::Imm(e) => ctx.env.const_value(e),
                _ => None,
            },
        })
        .collect();
    if instr.intel
        && mnem == "mov"
        && let [a, b] = &ops[..]
        && let (OpKind::Reg(x), OpKind::Reg(y)) = (&a.kind, &b.kind)
        && ((x.class == RegClass::Seg && y.class == RegClass::G16)
            || (x.class == RegClass::G16 && y.class == RegClass::Seg))
    {
        mnem = "mov.intel";
    }
    let mut cands = candidates(mnem, instr.intel);
    if instr.intel {
        // Intel syntax defaults to the 16-bit forms of these.
        let seg_stack = matches!(mnem, "push" | "pop")
            && matches!(&ops[..], [Operand { kind: OpKind::Reg(r), .. }]
                if r.class == RegClass::Seg && r.num >= 4);
        if seg_stack {
            cands = vec![(mnem.to_string(), Some(16))];
        } else if mnem == "ljmp" {
            // LLVM's Intel `ljmp` is the REX.W (64-bit) form.
            cands = vec![("ljmpq".to_string(), None)];
        } else if mnem == "iret" {
            cands = vec![("iretw".to_string(), None)];
        } else if mnem == "iretd" {
            cands = vec![("iretl".to_string(), None)];
        }
    }
    if cands.is_empty() {
        if let Some(family) = super::tableevex::unsupported_family(mnem) {
            return err(format!(
                "{family} instruction '{}' is not supported",
                instr.mnemonic
            ));
        }
        return err(format!("invalid instruction mnemonic '{}'", instr.mnemonic));
    }
    // The last of `{vex}`, `{vex2}`, `{vex3}`, `{evex}`, `{rex2}` wins.
    let encoding_pseudo = encoding_pseudo(&instr.prefixes);
    let force_evex = encoding_pseudo == Some(Pseudo::Evex);
    let force_vex = matches!(
        encoding_pseudo,
        Some(Pseudo::Vex | Pseudo::Vex2 | Pseudo::Vex3)
    );
    let force_vex3 = encoding_pseudo == Some(Pseudo::Vex3);
    let needs_evex_hard = rc.is_some()
        || ops
            .iter()
            .any(|o| o.decor.mask.is_some() || o.decor.bcst.is_some() || is_high_vec(o));
    let needs_evex = force_evex || needs_evex_hard;
    // An extended GPR (r16-r31) in a VEX instruction needs the EVEX encoding; legacy
    // instructions take a REX2 prefix instead.
    let egpr = ops.iter().any(has_egpr);
    let nf_pseudo = instr.prefixes.contains(&Prefix::Pseudo(Pseudo::Nf));
    let rex2_pseudo = encoding_pseudo == Some(Pseudo::Rex2);
    let rex_pseudo = encoding_pseudo == Some(Pseudo::Rex);
    // `{nf}` only combines with the EVEX encoding.
    if nf_pseudo && (force_vex || rex2_pseudo || rex_pseudo) {
        return err("unsupported instruction");
    }
    // `{evex}` / `{nf}` select the EVEX-promoted (APX) encoding of a legacy instruction.
    let want_apx = nf_pseudo || force_evex;
    let mut matched: Vec<&Form> = Vec::new();
    let mut feature_miss = false;
    let mut ambiguous = false;
    let target_long = ctx.long_branch
        || instr
            .prefixes
            .iter()
            .any(|_| disp_pseudo(&instr.prefixes) == Some(Pseudo::Disp32))
        || opnds.iter().any(|o| match &o.op.kind {
            OpKind::Mem(m) if m.bare => !ctx.env.short_branch_ok(&m.disp),
            OpKind::Imm(e) => !ctx.env.short_branch_ok(e),
            _ => false,
        });
    let intel_syntax = instr.intel;
    'outer: for pass in 0..2 {
        if pass == 0 && !want_apx {
            continue;
        }
        if pass == 1 && nf_pseudo {
            break;
        }
        for (key, sfx) in &cands {
            let forms = &table()[key.as_str()];
            let has_near = forms.iter().any(|f| f.ops.contains(&K::Jz));
            let has_ibs = forms
                .iter()
                .any(|f| f.ops.iter().any(|k| matches!(k, K::Ibs(_))));
            for f in forms {
                if relaxed
                    && (f.ops.iter().any(|k| matches!(k, K::Ibs(_)))
                        || (has_ibs && matches!(f.ops.first(), Some(K::Acc(_)))))
                {
                    continue;
                }
                if f.ops.len() != opnds.len() {
                    continue;
                }
                if (f.att_only && instr.intel) || (f.intel_only && !instr.intel) {
                    continue;
                }
                // `{dfv=...}` belongs to conditional compares and to nothing else.
                if f.evex.is_some_and(|e| e.dfv) != instr.dfv.is_some() {
                    continue;
                }
                let legacy = f.vex.is_none() && f.evex.is_none();
                if (rex2_pseudo || rex_pseudo) && !legacy {
                    continue;
                }
                let apx = f.evex.is_some_and(|e| e.map == 4);
                let nd = apx && f.ops.iter().any(|k| matches!(k, K::Hg(_)));
                if pass == 0 {
                    let vex_promo = f.vex.is_some_and(|v| v.promo > 0);
                    if !apx && !vex_promo {
                        continue;
                    }
                    if nf_pseudo
                        && !f.evex.is_some_and(|e| e.nf || e.nfq)
                        && !f.vex.is_some_and(|v| v.promo == 2)
                    {
                        continue;
                    }
                    if f.evex.is_some_and(|e| e.noacc)
                        && matches!(&opnds[0].op.kind, OpKind::Reg(r) if r.num == 0 && r.gpr_bits().is_some())
                    {
                        continue;
                    }
                } else if apx
                    && (rex2_pseudo
                        || rex_pseudo
                        || f.evex.is_some_and(|e| e.evonly)
                        || !nd && !egpr && !f.evex.is_some_and(|e| e.always))
                {
                    continue;
                }
                if legacy && rex_pseudo && egpr {
                    continue;
                }
                if legacy && egpr && rex2_incapable(f) {
                    continue;
                }
                // A few legacy forms ignore `{evex}` (there is no promoted accumulator form).
                let evex_ignored = force_evex
                    && legacy
                    && matches!(f.mnem.as_str(), "cmp" | "test")
                    && matches!(f.ops.first(), Some(K::Acc(_)));
                let promote = f.vex.is_some_and(|v| {
                    v.promo > 0 && (egpr || force_evex || nf_pseudo) && !force_vex
                });
                if nf_pseudo && f.vex.is_some_and(|v| v.promo == 1) {
                    continue;
                }
                // LLVM has no `{vex}` spelling of the XOP-encoded (0x8f) instructions.
                if force_vex && f.vex.is_some_and(|v| v.map >= 8) {
                    continue;
                }
                match &f.evex {
                    None if promote && !needs_evex_hard => {}
                    None if f.vex.is_some() && egpr => continue,
                    None if (needs_evex && !(evex_ignored && !(needs_evex_hard)))
                        || (f.vexp && !force_vex) =>
                    {
                        continue;
                    }
                    Some(_) if force_vex => continue,
                    Some(ev) if !decor_ok(ev, &opnds, rc) => continue,
                    _ => {}
                }
                if let Some(s) = sfx
                    && !suffix_fits(f, *s)
                {
                    continue;
                }
                // The 64-byte store instructions take the address size from the register size.
                if matches!(f.mnem.as_str(), "movdir64b" | "enqcmd" | "enqcmds")
                    && let (Some(r), Some(m)) = (
                        opnds.first().and_then(|o| match &o.op.kind {
                            OpKind::Reg(r) => Some(r),
                            _ => None,
                        }),
                        opnds.get(1).and_then(mem_of),
                    )
                {
                    let a32 = [m.base, m.index]
                        .iter()
                        .flatten()
                        .any(|r| r.class == RegClass::G32 || r.class == RegClass::Eip);
                    if a32 != (r.class == RegClass::G32) {
                        continue;
                    }
                }
                // %rsp cannot be an index; Intel `[rax+rsp]` swaps it into the base first.
                if f.ops.iter().zip(&opnds).any(|(k, o)| {
                    matches!(k, K::Xs(_) | K::Yd(_) | K::Xl)
                        && mem_of(o).is_some_and(|m| {
                            m.index.is_some_and(|i| {
                                i.num == 4
                                    && matches!(i.class, RegClass::G64 | RegClass::G32)
                                    && !(instr.intel
                                        && !m.scaled
                                        && m.base.is_some_and(|b| b.num != 4))
                            })
                        })
                }) {
                    continue;
                }
                // Both string operands must use the same index register width.
                {
                    let mut widths = f
                        .ops
                        .iter()
                        .zip(&opnds)
                        .filter(|(k, _)| matches!(k, K::Xs(_) | K::Yd(_)))
                        .filter_map(|(_, o)| {
                            mem_of(o)
                                .and_then(|m| m.base)
                                .map(|r| r.class == RegClass::G32 || r.class == RegClass::Eip)
                        });
                    if let Some(first) = widths.next()
                        && widths.any(|w| w != first)
                    {
                        continue;
                    }
                }
                // String operands paired with the accumulator must use %rsi/%rdi.
                if f.ops.iter().any(|k| matches!(k, K::Acc(_)))
                    && !f.ops.iter().zip(&opnds).all(|(k, o)| match (k, mem_of(o)) {
                        (K::Xs(_) | K::Yd(_), Some(m)) => {
                            let want = if matches!(k, K::Xs(_)) { 6 } else { 7 };
                            m.index.is_none()
                                && m.disp.constant() == Some(0)
                                && m.base.is_some_and(|r| {
                                    r.num == want
                                        && matches!(r.class, RegClass::G64 | RegClass::G32)
                                })
                        }
                        _ => true,
                    })
                {
                    continue;
                }
                // A bare AT&T branch target (no `*`) is never an indirect operand.
                if !intel_syntax
                    && matches!(f.mnem.as_str(), "call" | "jmp")
                    && matches!(f.ops.first(), Some(K::E(_)))
                    && opnds
                        .first()
                        .is_some_and(|o| matches!(&o.op.kind, OpKind::Mem(m) if m.bare))
                {
                    continue;
                }
                // Intel `push imm` has no 16-bit fallback.
                if intel_syntax
                    && sfx.is_none()
                    && f.mnem == "push"
                    && f.size == Some(16)
                    && matches!(f.ops.first(), Some(K::Iw | K::Ibs(_)))
                {
                    continue;
                }
                if target_long && has_near && f.ops.contains(&K::Jb) {
                    continue;
                }
                if !match_ops(f, &opnds, ctx.env) {
                    continue;
                }
                // `{nf}` forms need `nf` (and `ndd` for three operands), not `egpr`.
                let need = if nf_pseudo && f.evex.is_some_and(|e| e.nf) {
                    f.feat.without(X86Features::EGPR)
                } else {
                    f.feat
                };
                if !ctx.features.contains(need) {
                    feature_miss = true;
                    continue;
                }
                if sfx.is_none() && is_ambiguous(f, forms, &opnds, ctx, instr.intel) {
                    ambiguous = true;
                    continue;
                }
                if f.mnem == "xchg" && skip_xchg_short(f, &opnds) {
                    continue;
                }
                matched.push(f);
                break 'outer;
            }
        }
    }
    let chosen = matched.first().copied();
    if force_vex && chosen.is_some_and(|f| f.vex.is_none()) {
        return err("invalid instruction: {vex} requires a VEX-encodable instruction");
    }
    let Some(form) = chosen else {
        if ambiguous {
            return err("ambiguous operand size for instruction");
        }
        if force_evex
            && cands
                .iter()
                .all(|(k, _)| table()[k.as_str()].iter().all(|f| f.evex.is_none()))
        {
            return err(format!(
                "unsupported instruction: `{}` has no EVEX encoding for `{{evex}}`",
                instr.mnemonic
            ));
        }
        if feature_miss {
            return err(format!(
                "instruction `{}` requires a feature that is not enabled",
                instr.mnemonic
            ));
        }
        return err(format!(
            "invalid operand for instruction `{}`",
            instr.mnemonic
        ));
    };
    if egpr && !ctx.features.contains(X86Features::EGPR) {
        return err("extended registers r16-r31 require the `egpr` feature");
    }
    if nf_pseudo && !ctx.features.contains(X86Features::NF) {
        return err("`{nf}` requires the `nf` feature");
    }
    // AMX tile arithmetic needs three different tiles.
    let tiles: Vec<u8> = opnds
        .iter()
        .filter_map(|o| {
            reg_of(o)
                .filter(|r| r.class == RegClass::Tmm)
                .map(|r| r.num)
        })
        .collect();
    if tiles.len() == 3
        && !form.mnem.ends_with("f8ps")
        && (tiles[0] == tiles[1] || tiles[0] == tiles[2] || tiles[1] == tiles[2])
    {
        return err("all tmm registers must be distinct");
    }
    Emitter::new(form, instr, &opnds, ctx, force_vex3, rc).emit()
}

/// The memory size a form demands of operand `k`, if it is a sized memory
/// operand.
fn mem_demand(k: K) -> Option<u16> {
    match k {
        K::E(b) | K::W(_, b) | K::M(b) | K::Xs(b) | K::Yd(b) if b != 0 => Some(b),
        _ => None,
    }
}

/// Whether an unsized memory operand leaves the choice between forms that
/// differ in the memory size they demand (LLVM: "ambiguous operand size").
fn is_ambiguous(f: &Form, forms: &[Form], opnds: &[Opnd], ctx: &Ctx, intel: bool) -> bool {
    if f.amb_exempt == 1 || (f.amb_exempt == 2 && !intel) {
        return false;
    }
    for (i, o) in opnds.iter().enumerate() {
        if !mem_of(o).is_some_and(|m| m.size.is_none() && !m.bare) || o.op.decor.bcst.is_some() {
            continue;
        }
        let Some(mine) = mem_demand(f.ops[i]) else {
            continue;
        };
        for g in forms {
            if g.ops.len() != f.ops.len()
                || g.amb_exempt == 1
                || !ctx.features.contains(g.feat)
                || (g.evex.is_none() && opnds.iter().any(|o| is_high_vec(o.op)))
                || !match_ops(g, opnds, ctx.env)
            {
                continue;
            }
            if mem_demand(g.ops[i]).is_some_and(|other| other != mine) {
                return true;
            }
        }
    }
    false
}

fn skip_xchg_short(f: &Form, opnds: &[Opnd]) -> bool {
    // `xchg %eax, %eax` must not become `nop`.
    if f.opcode == [0x90]
        && f.plus_r
        && opnds.len() == 2
        && let (Some(a), Some(b)) = (reg_of(&opnds[0]), reg_of(&opnds[1]))
    {
        return a == b && a.class == RegClass::G32;
    }
    false
}

struct Emitter<'a> {
    form: &'a Form,
    instr: &'a Instr,
    ops: &'a [Opnd<'a>],
    ctx: &'a Ctx<'a>,
    vex3: bool,
    /// `{rn-sae}` .. `{rz-sae}` (0..=3) or `{sae}` (4) pseudo-operand and its position.
    rc: Option<(u8, usize)>,
}

#[derive(Default)]
struct MemEnc {
    modrm_mod: u8,
    modrm_rm: u8,
    sib: Option<u8>,
    disp: Option<(u8, i128, bool, bool, bool)>, // size, value, pcrel, signed-ext, exact
    rex_x: bool,
    rex_b: bool,
    /// Bit 4 of a vector index register (EVEX.V').
    index_hi: bool,
    /// Bit 4 of an extended base register (REX2.B4 / EVEX.B4) and of a GPR index (X4).
    b4: bool,
    x4: bool,
    addr32: bool,
    seg: Option<u8>,
}

impl<'a> Emitter<'a> {
    fn new(
        form: &'a Form,
        instr: &'a Instr,
        ops: &'a [Opnd<'a>],
        ctx: &'a Ctx<'a>,
        vex3: bool,
        rc: Option<(u8, usize)>,
    ) -> Self {
        Self {
            form,
            instr,
            ops,
            ctx,
            vex3,
            rc,
        }
    }

    fn has(&self, p: Prefix) -> bool {
        self.instr.prefixes.contains(&p)
    }

    fn pseudo(&self, p: Pseudo) -> bool {
        self.has(Prefix::Pseudo(p))
    }

    fn encode_mem(&self, m: &Mem, scale_n: u8) -> R<MemEnc> {
        let env = self.ctx.env;
        let mut e = MemEnc {
            seg: m.seg,
            ..Default::default()
        };
        let disp_const = env.const_value(&m.disp);
        let sym_disp = disp_const.is_none();
        let value = match disp_const {
            Some(v) => v,
            None => env.eval(&m.disp)?,
        };
        if let Some(i) = m.index
            && matches!(i.class, RegClass::Rip | RegClass::Eip)
        {
            return err(format!(
                "{} is not allowed as an index register",
                if i.class == RegClass::Rip {
                    "%rip"
                } else {
                    "%eip"
                }
            ));
        }
        if !sym_disp && !(i32::MIN as i128..=i32::MAX as i128).contains(&value) {
            return err(format!(
                "displacement {value} is not within [-2147483648, 2147483647]"
            ));
        }
        let mut base = m.base;
        let mut index = m.index;
        // Intel syntax: `[rax+rsp]` makes rsp the base.
        if self.instr.intel
            && !m.scaled
            && let (Some(b), Some(i)) = (base, index)
            && matches!(i.class, RegClass::G64 | RegClass::G32)
            && i.num == 4
            && b.num != 4
        {
            base = Some(i);
            index = Some(b);
        }
        let mut force_sib = self.form.sib;
        if let Some(i) = index
            && matches!(i.class, RegClass::Riz | RegClass::Eiz)
        {
            force_sib = true;
            e.addr32 = i.class == RegClass::Eiz;
            index = None;
        }
        // Address size.
        let mut width: Option<u16> = None;
        for r in [base, index].into_iter().flatten() {
            let w = match r.class {
                RegClass::G64 | RegClass::Rip => 64,
                RegClass::G32 | RegClass::Eip => 32,
                RegClass::G16 => return err("16-bit addressing is not supported in 64-bit mode"),
                RegClass::Xmm | RegClass::Ymm | RegClass::Zmm if Some(r) == index => continue,
                _ => return err("invalid base or index register"),
            };
            if width.is_some_and(|x| x != w) {
                return err("base and index registers must have the same size");
            }
            width = Some(w);
        }
        if width == Some(32) {
            e.addr32 = true;
        }
        if let Some(b) = base
            && matches!(b.class, RegClass::Rip | RegClass::Eip)
        {
            if index.is_some() {
                return err("rip-relative addressing cannot have an index register");
            }
            if self.form.sib {
                return err("invalid operand for instruction");
            }
            e.modrm_mod = 0;
            e.modrm_rm = 5;
            // A symbolic displacement is the target address; a constant one is literal.
            e.disp = Some((4, value, sym_disp, true, !sym_disp));
            return Ok(e);
        }
        if let Some(i) = index {
            if i.num == 4 && !has_vec_index(m) {
                return err("the stack pointer cannot be an index register");
            }
            e.rex_x = i.num & 8 != 0;
            if has_vec_index(m) {
                e.index_hi = i.num & 16 != 0;
            } else {
                e.x4 = i.num & 16 != 0;
            }
        }
        // EVEX compresses an 8-bit displacement by the tuple size N.
        let n = scale_n.max(1) as i128;
        let d8 = !sym_disp
            && value % n == 0
            && fits_signed(value / n, 8)
            && disp_pseudo(&self.instr.prefixes) != Some(Pseudo::Disp32);
        let scale_bits = match m.scale {
            1 => 0,
            2 => 1,
            4 => 2,
            _ => 3,
        };
        match (base, index) {
            (None, None) => {
                e.modrm_mod = 0;
                e.modrm_rm = 4;
                e.sib = Some(if force_sib {
                    (scale_bits << 6) | 0x25
                } else {
                    0x25
                });
                e.disp = Some((4, value, false, true, !sym_disp));
            }
            (None, Some(i)) => {
                e.modrm_mod = 0;
                e.modrm_rm = 4;
                e.sib = Some((scale_bits << 6) | ((i.num & 7) << 3) | 5);
                e.disp = Some((4, value, false, true, !sym_disp));
            }
            (Some(b), idx) => {
                e.rex_b = b.num & 8 != 0;
                e.b4 = b.num & 16 != 0;
                let low = b.num & 7;
                let need_sib = idx.is_some() || low == 4 || force_sib;
                // Displacement.
                let (md, disp) = if value == 0
                    && !sym_disp
                    && low != 5
                    && disp_pseudo(&self.instr.prefixes).is_none()
                {
                    (0, None)
                } else if d8
                    || (value == 0
                        && !sym_disp
                        && disp_pseudo(&self.instr.prefixes) == Some(Pseudo::Disp8))
                {
                    (1, Some((1, value / n, false, true, true)))
                } else {
                    (2, Some((4, value, false, true, !sym_disp)))
                };
                e.modrm_mod = md;
                e.disp = disp;
                if need_sib {
                    e.modrm_rm = 4;
                    let (ix, sc) = match idx {
                        Some(i) => (i.num & 7, scale_bits),
                        None => (4, if force_sib { scale_bits } else { 0 }),
                    };
                    e.sib = Some((sc << 6) | (ix << 3) | low);
                } else {
                    e.modrm_rm = low;
                }
            }
        }
        base = base.or(None);
        let _ = base;
        Ok(e)
    }

    fn emit(&self) -> R<Encoded> {
        let f = self.form;
        let ops = self.ops;
        let mut out = Encoded::default();
        let mut fixups: Vec<Fixup> = Vec::new();

        // Collect operand roles.
        let mut reg_op: Option<&Reg> = None;
        let mut rm_reg: Option<&Reg> = None;
        let mut rm_mem: Option<MemEnc> = None;
        let mut opc_reg: Option<&Reg> = None;
        let mut vvvv: Option<&Reg> = None;
        let mut is4: Option<&Reg> = None;
        let mut imm_ops: Vec<(K, &Opnd)> = Vec::new();
        let mut string_seg: Option<u8> = None;
        let mut string_a32 = false;
        for (k, o) in f.ops.iter().zip(ops) {
            match k.role() {
                Role::Reg => reg_op = reg_of(o),
                Role::Rm => match &o.op.kind {
                    OpKind::Reg(r) => rm_reg = Some(r),
                    OpKind::Mem(m) => {
                        let n = match &f.evex {
                            Some(ev) if o.op.decor.bcst.is_some() => ev.bcst,
                            Some(ev) => ev.n,
                            None => 1,
                        };
                        rm_mem = Some(self.encode_mem(m, n)?);
                    }
                    _ => {}
                },
                Role::Opc => opc_reg = reg_of(o),
                Role::Vvvv => vvvv = reg_of(o),
                Role::Is4 => is4 = reg_of(o),
                Role::Imm => imm_ops.push((*k, o)),
                Role::None => {
                    if let K::Xs(_) | K::Yd(_) = k
                        && let Some(m) = mem_of(o)
                    {
                        if matches!(k, K::Xs(_)) {
                            string_seg = m.seg.filter(|s| *s != 3);
                        } else if m.seg.is_some_and(|s| s != 0) {
                            return err("the destination string operand must use %es");
                        }
                        string_a32 = [m.base, m.index]
                            .into_iter()
                            .flatten()
                            .any(|r| matches!(r.class, RegClass::G32 | RegClass::Eip));
                    }
                }
            }
        }
        if f.dup {
            rm_reg = reg_op;
        }
        // The reg-role Imm of string operands is handled by `Role::None`.
        let reg_val: u8 = match (f.digit, reg_op) {
            (Some(d), _) => d,
            (None, Some(r)) => r.num,
            (None, None) => 0,
        };

        // REX bits.
        let mut rex_w = f.w;
        if f.mnem == "xchg" && f.plus_r && ops.len() == 2 && reg_of(&ops[0]) == reg_of(&ops[1]) {
            rex_w = false;
        }
        let mut rex_r = reg_val & 8 != 0 && f.digit.is_none();
        let mut rex_x = false;
        let mut rex_b = false;
        // REX2 extension bits (bit 4 of the registers).
        let mut r4 = false;
        let mut x4 = false;
        let mut b4 = false;
        if let Some(r) = reg_op
            && f.digit.is_none()
        {
            rex_r = r.num & 8 != 0;
            r4 = r.num & 16 != 0;
        }
        if let Some(r) = rm_reg {
            rex_b = r.num & 8 != 0;
            b4 = r.num & 16 != 0;
        }
        if let Some(m) = &rm_mem {
            rex_x = m.rex_x;
            rex_b = m.rex_b;
            x4 = m.x4;
            b4 = m.b4;
        }
        if let Some(r) = opc_reg {
            rex_b = r.num & 8 != 0;
            b4 = r.num & 16 != 0;
        }
        let mut force_rex = false;
        let mut high_byte = false;
        for o in ops {
            if let Some(r) = reg_of(o) {
                if r.class == RegClass::G8 && (4..8).contains(&r.num) {
                    force_rex = true;
                }
                if r.class == RegClass::G8High {
                    high_byte = true;
                }
            }
        }
        let force_rex_pseudo = encoding_pseudo(&self.instr.prefixes) == Some(Pseudo::Rex);
        if force_rex_pseudo {
            force_rex = true;
        }

        // Memory operand prefixes.
        let mem_enc = rm_mem.as_ref();
        let mut seg = mem_enc.and_then(|m| m.seg).or(string_seg);
        let mo_mem = f.ops.iter().zip(ops).find_map(|(k, o)| {
            if matches!(k, K::Mo(_)) {
                mem_of(o)
            } else {
                None
            }
        });
        if let Some(m) = mo_mem {
            seg = m.seg;
        }
        let is_string = f.ops.iter().any(|k| matches!(k, K::Xs(_) | K::Yd(_)));
        let addr32 = f.a32 || mem_enc.is_some_and(|m| m.addr32) || string_a32;

        let mut bytes: Vec<u8> = Vec::new();
        let seg_byte = |s: u8| [0x26u8, 0x2e, 0x36, 0x3e, 0x64, 0x65][s as usize];
        // LLVM order: the standalone prefixes as written (`data16`, `addr32`, segments, `rex64`,
        // `xacquire`/`xrelease`: each is an instruction of its own), the `fwait` of x87 forms,
        // then the `rep`/`repne` flags, the segment and address size of a memory operand, the
        // operand size, `lock` and `notrack`.  `rep` on a non-string instruction follows the
        // segment.
        bytes.extend_from_slice(&self.instr.lead);
        let fwait =
            f.opcode.len() > 1 && f.opcode[0] == 0x9b && f.vex.is_none() && f.evex.is_none();
        if fwait {
            bytes.push(0x9b);
        }
        let mem_seg = seg;
        let has_rep = self.has(Prefix::Rep) || self.has(Prefix::Repne);
        // The padlock instructions carry the F3 prefix as part of the instruction, which `rep`
        // shares; `repne` follows it.
        let rep_form = f.pp == 2
            && f.vex.is_none()
            && f.evex.is_none()
            && matches!(
                f.mnem.as_str(),
                "xsha1"
                    | "xsha256"
                    | "montmul"
                    | "xcryptecb"
                    | "xcryptcbc"
                    | "xcryptctr"
                    | "xcryptcfb"
                    | "xcryptofb"
            );
        let seg_before = has_rep && string_seg.is_none() && !is_string;
        if seg_before && let Some(s) = mem_seg {
            bytes.push(seg_byte(s));
        }
        if self.has(Prefix::Rep) || rep_form {
            bytes.push(0xf3);
        }
        if self.has(Prefix::Repne) {
            bytes.push(0xf2);
        }
        let mem_seg = if seg_before { None } else { mem_seg };
        if string_seg.is_some() && addr32 {
            bytes.push(0x67);
            if let Some(s) = mem_seg {
                bytes.push(seg_byte(s));
            }
        } else {
            if let Some(s) = mem_seg {
                bytes.push(seg_byte(s));
            }
            if addr32 {
                bytes.push(0x67);
            }
        }
        if f.p66 {
            bytes.push(0x66);
        }
        if self.has(Prefix::Lock) && f.vex.is_none() && f.evex.is_none() {
            bytes.push(0xf0);
        }
        // LLVM drops `notrack` on VEX/EVEX instructions.
        if self.has(Prefix::Notrack) && f.vex.is_none() && f.evex.is_none() {
            bytes.push(0x3e);
        }

        if let Some(ev) = f.evex {
            return self.emit_evex(ev, bytes, reg_op, rm_reg, rm_mem, vvvv, &imm_ops);
        }
        if let Some(vex) = f.vex
            && vex.promo > 0
            && (self.ops.iter().any(|o| has_egpr(o.op))
                || encoding_pseudo(&self.instr.prefixes) == Some(Pseudo::Evex)
                || self.pseudo(Pseudo::Nf))
        {
            let ev = Evex {
                l: 0,
                w: vex.w,
                map: vex.map,
                n: 0,
                bcst: 0,
                mask: false,
                zero: false,
                er: false,
                sae: false,
                rcp: 0,
                bn: 0,
                maskreq: false,
                b4: false,
                nf: vex.promo == 2,
                kpair: false,
                scc: None,
                dfv: false,
                evonly: false,
                nfset: false,
                always: false,
                nfq: false,
                noacc: false,
            };
            return self.emit_evex(ev, bytes, reg_op, rm_reg, rm_mem, vvvv, &imm_ops);
        }
        if let Some(vex) = f.vex {
            return self.emit_vex(
                vex, bytes, reg_op, rm_reg, rm_mem, vvvv, is4, &imm_ops, rex_w,
            );
        }

        if f.pp != 0 && !rep_form {
            bytes.push([0, 0x66, 0xf3, 0xf2][f.pp as usize]);
        }
        let rex2 =
            r4 || x4 || b4 || f.rex2 || encoding_pseudo(&self.instr.prefixes) == Some(Pseudo::Rex2);
        let mut opcode = f.opcode.clone();
        if fwait {
            opcode.remove(0);
        }
        if rex2 {
            if high_byte {
                return err("cannot encode a high-byte register in an instruction requiring REX2");
            }
            // REX2 replaces REX and carries the 0F map bit; longer opcode maps need EVEX.
            // (`{rex2}` alone may prefix any opcode map: the payload then has M0 = 0 and the
            // full opcode follows.)
            let m0 = match opcode.as_slice() {
                [0x0f, b, ..] if !matches!(*b, 0x38 | 0x3a) => {
                    opcode.remove(0);
                    true
                }
                _ if (r4 || x4 || b4) && !matches!(opcode.as_slice(), [b] if *b != 0x0f) => {
                    return err("this instruction cannot be encoded with an extended register");
                }
                _ => false,
            };
            bytes.push(0xd5);
            bytes.push(
                ((m0 as u8) << 7)
                    | ((r4 as u8) << 6)
                    | ((x4 as u8) << 5)
                    | ((b4 as u8) << 4)
                    | ((rex_w as u8) << 3)
                    | ((rex_r as u8) << 2)
                    | ((rex_x as u8) << 1)
                    | rex_b as u8,
            );
        } else if rex_w || rex_r || rex_x || rex_b || force_rex {
            if high_byte {
                return err("cannot encode a high-byte register in an instruction requiring REX");
            }
            let b = 0x40
                | ((rex_w as u8) << 3)
                | ((rex_r as u8) << 2)
                | ((rex_x as u8) << 1)
                | rex_b as u8;
            bytes.push(b);
        }
        if f.plus_r {
            let r = opc_reg.ok_or("missing register operand")?;
            if let Some(last) = opcode.last_mut() {
                *last += r.num & 7;
            }
        }
        bytes.extend_from_slice(&opcode);
        self.emit_modrm(&mut bytes, &mut fixups, reg_val, rm_reg, rm_mem.as_ref());
        self.emit_imms(&mut bytes, &mut fixups, &imm_ops, None)?;
        if let Some(b) = f.imm_fixed {
            bytes.push(b);
        }
        self.finish(bytes, fixups, out.relaxable).map(|b| {
            out.bytes = b.0;
            out.relaxable = b.1;
            out
        })
    }

    fn emit_modrm(
        &self,
        bytes: &mut Vec<u8>,
        fixups: &mut Vec<Fixup>,
        reg_val: u8,
        rm_reg: Option<&Reg>,
        rm_mem: Option<&MemEnc>,
    ) {
        if !self.form.modrm {
            return;
        }
        if let Some(m) = rm_mem {
            bytes.push((m.modrm_mod << 6) | ((reg_val & 7) << 3) | m.modrm_rm);
            if let Some(s) = m.sib {
                bytes.push(s);
            }
            if let Some((size, value, pcrel, signed, exact)) = m.disp {
                fixups.push(Fixup {
                    pos: bytes.len(),
                    size,
                    value,
                    pcrel,
                    signed,
                    exact,
                });
                bytes.extend(std::iter::repeat_n(0, size as usize));
            }
        } else {
            let rm = rm_reg.map_or(0, |r| r.num & 7);
            bytes.push(0xc0 | ((reg_val & 7) << 3) | rm);
        }
    }

    /// Append immediates; `is4` register byte is added by the VEX path.
    fn emit_imms(
        &self,
        bytes: &mut Vec<u8>,
        fixups: &mut Vec<Fixup>,
        imm_ops: &[(K, &Opnd)],
        _unused: Option<()>,
    ) -> R<()> {
        for (k, o) in imm_ops {
            let (size, signed, pcrel): (u8, bool, bool) = match k {
                K::Ib | K::Ibl | K::Ibs(_) => (1, false, false),
                K::Iw => (2, false, false),
                K::Id => (4, false, false),
                K::Is => (4, true, false),
                K::Iz(osz) => match osz {
                    16 => (2, false, false),
                    32 => (4, false, false),
                    _ => (4, true, false),
                },
                K::Iq => (8, false, false),
                K::Iv(osz) => ((osz / 8) as u8, *osz == 64 && false, false),
                K::Jb => (1, true, true),
                K::Jz => (4, true, true),
                K::Mo(_) => (8, false, false),
                _ => continue,
            };
            let expr = match &o.op.kind {
                OpKind::Imm(e) => e.clone(),
                OpKind::Mem(m) => m.disp.clone(),
                _ => continue,
            };
            let exact = self.ctx.env.const_value(&expr).is_some();
            let mut value = match o.konst {
                Some(v) => v,
                None => self.ctx.env.eval(&expr)?,
            };
            if matches!(k, K::Ibs(_)) {
                if !exact
                    && !self.ctx.optimistic
                    && !(self.ctx.env.is_absolute(&expr) && (-128..=127).contains(&value))
                {
                    return Err(EncErr::NeedWide);
                }
                value = value as i8 as i128;
            }
            fixups.push(Fixup {
                pos: bytes.len(),
                size,
                value,
                pcrel,
                signed: signed || matches!(k, K::Ibs(_)),
                exact: exact || matches!(k, K::Jb | K::Jz),
            });
            bytes.extend(std::iter::repeat_n(0, size as usize));
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_evex(
        &self,
        ev: Evex,
        mut bytes: Vec<u8>,
        reg_op: Option<&Reg>,
        rm_reg: Option<&Reg>,
        rm_mem: Option<MemEnc>,
        vvvv: Option<&Reg>,
        imm_ops: &[(K, &Opnd)],
    ) -> R<Encoded> {
        let f = self.form;
        // ah/bh/ch/dh have no EVEX encoding (the same bits would name spl/bpl/sil/dil).
        if self
            .ops
            .iter()
            .any(|o| matches!(reg_of(o), Some(r) if r.class == RegClass::G8High))
        {
            return err(
                "can't encode a high-byte register in an instruction requiring EVEX prefix",
            );
        }
        let mut fixups = Vec::new();
        let reg_num = match (f.digit, reg_op) {
            (Some(d), _) => d,
            (None, Some(r)) if ev.kpair => r.num & !1,
            (None, Some(r)) => r.num,
            _ => 0,
        };
        // (X, B, V' from a vector index, B4, X4 from a GPR index)
        let (x, b, idx_hi, b4, x4) = match (&rm_mem, rm_reg) {
            (Some(m), _) => (m.rex_x, m.rex_b, m.index_hi, m.b4, m.x4),
            (None, Some(r)) if r.gpr_bits().is_some() => {
                (false, r.num & 8 != 0, false, r.num & 16 != 0, false)
            }
            (None, Some(r)) => (r.num & 16 != 0, r.num & 8 != 0, false, false, false),
            _ => (false, false, false, false, false),
        };
        let vnum = vvvv.map_or(0, |r| r.num);
        let v_hi = if rm_mem.is_some() && idx_hi {
            true
        } else {
            vvvv.is_some() && vnum & 16 != 0
        };
        let first = self.ops.first().map(|o| o.op.decor);
        let mask = first.and_then(|d| d.mask).unwrap_or(0);
        let zero = first.is_some_and(|d| d.zero);
        let bcst = self.ops.iter().any(|o| o.op.decor.bcst.is_some());
        let (ll, bbit) = match self.rc {
            Some((c, _)) if c < 4 => (c, true),
            Some(_) => (0, true),
            None => (ev.l, bcst || ev.b4),
        };
        let mask = mask | ((self.pseudo(Pseudo::Nf) && !ev.nfq || ev.nfset) as u8) << 2;
        let digit = f.digit.is_some();
        let p0 = ((!(reg_num & 8 != 0 && !digit) as u8) << 7)
            | ((!x as u8) << 6)
            | ((!b as u8) << 5)
            | ((!(reg_num & 16 != 0 && !digit) as u8) << 4)
            | ((b4 as u8) << 3)
            | ev.map;
        let vbits = if ev.dfv || ev.scc.is_some() {
            self.instr.dfv.unwrap_or(0)
        } else {
            !vnum & 0xf
        };
        // AVX10.2 embedded rounding / SAE of a 256-bit operation clears EVEX.U (bit 2 of P1)
        // instead of using L'L = 2.
        let u = !x4 && !(self.rc.is_some() && ev.l == 1);
        let p1 = ((ev.w as u8) << 7) | (vbits << 3) | ((u as u8) << 2) | f.pp;
        let low = match ev.scc {
            Some(c) => c & 0xf,
            None => ((!v_hi as u8) << 3) | mask,
        };
        let p2 = ((zero as u8) << 7) | (ll << 5) | ((bbit as u8) << 4) | low;
        bytes.extend_from_slice(&[0x62, p0, p1, p2]);
        bytes.extend_from_slice(&f.opcode);
        let rm_reg_ref = rm_reg;
        self.emit_modrm(
            &mut bytes,
            &mut fixups,
            reg_num,
            rm_reg_ref,
            rm_mem.as_ref(),
        );
        self.emit_imms(&mut bytes, &mut fixups, imm_ops, None)?;
        if let Some(b) = f.imm_fixed {
            bytes.push(b);
        }
        self.finish(bytes, fixups, false).map(|b| Encoded {
            bytes: b.0,
            relaxable: b.1,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_vex(
        &self,
        vex: super::table::Vex,
        mut bytes: Vec<u8>,
        reg_op: Option<&Reg>,
        rm_reg: Option<&Reg>,
        rm_mem: Option<MemEnc>,
        vvvv: Option<&Reg>,
        is4: Option<&Reg>,
        imm_ops: &[(K, &Opnd)],
        _w: bool,
    ) -> R<Encoded> {
        let f = self.form;
        let mut fixups = Vec::new();
        let mut reg_num = match (f.digit, reg_op) {
            (Some(d), _) => d,
            (None, Some(r)) => r.num,
            _ => 0,
        };
        let mut rm_num = rm_reg.map(|r| r.num);
        let mut vvvv_num = vvvv.map_or(0, |r| r.num);
        let mut opcode = f.opcode.clone();
        let mut reversed = false;
        let w = vex.w;
        // LLVM swaps operands to reach the two-byte prefix when it can.
        if !self.vex3
            && encoding_pseudo(&self.instr.prefixes) != Some(Pseudo::Vex3)
            && vex.map == 1
            && !w
            && rm_mem.is_none()
            && rm_num.is_some_and(|n| n >= 8)
        {
            let imm_sym = f
                .imm_fixed
                .or_else(|| imm_ops.iter().find_map(|(_, o)| o.konst.map(|v| v as u8)));
            let comm =
                f.comm || (f.commcmp && imm_sym.is_some_and(|i| matches!(i & 7, 0 | 3 | 4 | 7)));
            if comm && vvvv.is_some() && vvvv_num < 8 {
                let n = rm_num.unwrap_or(0);
                rm_num = Some(vvvv_num);
                vvvv_num = n;
            } else if let Some(rev) = f.rev
                && reg_num < 8
                && f.digit.is_none()
            {
                let n = rm_num.unwrap_or(0);
                rm_num = Some(reg_num);
                reg_num = n;
                if let Some(last) = opcode.last_mut() {
                    *last = rev;
                }
                reversed = true;
            }
        }
        let b_of = |rm_num: Option<u8>, m: &Option<MemEnc>| match (rm_num, m) {
            (_, Some(m)) => m.rex_b,
            (Some(n), None) => n >= 8,
            _ => false,
        };
        let x_of = |m: &Option<MemEnc>| m.as_ref().is_some_and(|m| m.rex_x);
        let mut pp = f.pp;
        if reversed {
            pp = f.rev_pp.unwrap_or(pp);
        }
        let l = vex.l;
        let r_inv = (reg_num < 8) as u8;
        let x_inv = !x_of(&rm_mem) as u8;
        let b_inv = !b_of(rm_num, &rm_mem) as u8;
        let v_inv = !vvvv_num & 0xf;
        let two = !self.vex3
            && encoding_pseudo(&self.instr.prefixes) != Some(Pseudo::Vex3)
            && vex.map == 1
            && !w
            && x_inv == 1
            && b_inv == 1;
        if two {
            bytes.push(0xc5);
            bytes.push((r_inv << 7) | (v_inv << 3) | (l << 2) | pp);
        } else {
            bytes.push(if vex.map >= 8 { 0x8f } else { 0xc4 });
            bytes.push((r_inv << 7) | (x_inv << 6) | (b_inv << 5) | vex.map);
            bytes.push(((w as u8) << 7) | (v_inv << 3) | (l << 2) | pp);
        }
        bytes.extend_from_slice(&opcode);
        let rm_reg_tmp;
        let rm_reg_ref = match rm_num {
            Some(n) => {
                rm_reg_tmp = Reg::new(rm_reg.map_or(RegClass::Xmm, |r| r.class), n);
                Some(&rm_reg_tmp)
            }
            None => None,
        };
        self.emit_modrm(
            &mut bytes,
            &mut fixups,
            reg_num,
            rm_reg_ref,
            rm_mem.as_ref(),
        );
        self.emit_imms(&mut bytes, &mut fixups, imm_ops, None)?;
        if let Some(b) = f.imm_fixed {
            bytes.push(b);
        }
        if let Some(r) = is4 {
            bytes.push((r.num & 15) << 4);
        }
        self.finish(bytes, fixups, false).map(|b| Encoded {
            bytes: b.0,
            relaxable: b.1,
        })
    }

    /// Resolve fixups now that the instruction length is known.
    fn finish(&self, mut bytes: Vec<u8>, fixups: Vec<Fixup>, _r: bool) -> R<(Vec<u8>, bool)> {
        let len = bytes.len() as i128;
        let mut relaxable = false;
        for fx in &fixups {
            let mut v = fx.value;
            if fx.pcrel {
                v -= self.ctx.addr as i128 + len;
                if fx.size == 1 {
                    relaxable = true;
                    if !fits_signed(v, 8) && self.ctx.optimistic {
                        v = 0;
                    } else if !fits_signed(v, 8) {
                        let has_long = self.form_has_long();
                        if has_long {
                            return Err(EncErr::NeedLong);
                        }
                        return err("branch target out of range");
                    }
                }
            }
            let ok = if fx.pcrel {
                fits_signed(v, fx.size as u32 * 8)
            } else if fx.exact && fx.size < 8 {
                true
            } else if fx.size == 8 {
                (-(1i128 << 63)..(1i128 << 64)).contains(&v)
            } else if fx.signed {
                fits_signed(v, fx.size as u32 * 8)
            } else {
                fits_range(v, fx.size as u32 * 8)
            };
            if !ok && self.ctx.env.strict() {
                return err(format!("value {v:#x} does not fit in {} bytes", fx.size));
            }
            let b = (v as u128).to_le_bytes();
            bytes[fx.pos..fx.pos + fx.size as usize].copy_from_slice(&b[..fx.size as usize]);
        }
        Ok((bytes, relaxable))
    }

    fn form_has_long(&self) -> bool {
        table()
            .get(self.form.mnem.as_str())
            .is_some_and(|forms| forms.iter().any(|f| f.ops.contains(&K::Jz)))
    }
}

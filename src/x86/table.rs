//! The instruction table: a compact text DSL expanded into [`Form`]s.
//!
//! Each line is `mnemonic[/alias..] operands : encoding [@feature]`.  Operands
//! use Intel order and a notation modelled on the Intel opcode maps:
//!
//! * `Gb Gw Gd Gq Gv Gy`: general register in ModRM.reg (`v` = 16/32/64 by
//!   operand size, `y` = 32/64).  `E..`: register or memory in ModRM.rm,
//!   `R..`: register only in ModRM.rm, `O..`: register in the opcode byte.
//! * `M`, `M8`..`M512`: memory only (size in bits, none = any).
//! * `AL eAX CL DX 1 FS GS ST0 STi`: fixed operands.
//! * `Ib Ibs Iw Id Is Iz Iq Iv`: immediates (see [`K`]); `Jb Jz`: branch targets.
//! * `VX WX:128 UX HX LX` (and `Y`, `Z`, `Q` for ymm, zmm, mmx): vector register
//!   in ModRM.reg / ModRM.rm (register or memory of the given bits) / ModRM.rm
//!   register only / VEX.vvvv / immediate[7:4].
//!
//! Encoding tokens: `p66 pf2 pf3` mandatory prefix, `w` REX.W, `o16 o64`
//! operand size, `d64` default-64 operand size, `a32` address-size prefix,
//! hex bytes, `/r`, `/0`..`/7`, `+r`, `dup`, `v128 v256 v0` (VEX), `vw1`.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::features::X86Features;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vc {
    X,
    Y,
    Z,
    Q,
}

/// Operand kind of an expanded form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum K {
    G(u16),
    E(u16),
    R(u16),
    O(u16),
    /// Memory only; the size in bits, 0 for any.
    M(u16),
    Acc(u16),
    Cl,
    Dx,
    One,
    Fs,
    Gs,
    /// Unsigned-or-signed byte immediate (-128..=255).
    Ib,
    /// Sign-extended byte immediate for the given operand size (0 = strict).
    Ibs(u16),
    Iw,
    /// 32-bit immediate (-2^31..2^32).
    Id,
    /// 32-bit immediate sign-extended to 64 bits.
    Is,
    /// Operand-size immediate, 64-bit operand size sign-extends a 32-bit value.
    Iz(u16),
    Iq,
    /// Full-width immediate.
    Iv(u16),
    Jb,
    Jz,
    Seg,
    Cr,
    Dr,
    V(Vc),
    W(Vc, u16),
    U(Vc),
    H(Vc),
    L(Vc),
    Xmm0,
    Hg(u16),
    St0,
    Sti,
    /// String source `(%rsi)` of the given bits.
    Xs(u16),
    /// String destination `(%rdi)`.
    Yd(u16),
    /// Absolute memory offset (`movabs` forms).
    Mo(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Reg,
    Rm,
    Opc,
    Vvvv,
    Is4,
    Imm,
    None,
}

impl K {
    pub fn role(self) -> Role {
        match self {
            K::G(_) | K::Seg | K::Cr | K::Dr | K::V(_) => Role::Reg,
            K::E(_) | K::R(_) | K::M(_) | K::W(..) | K::U(_) => Role::Rm,
            K::O(_) | K::Sti => Role::Opc,
            K::H(_) | K::Hg(_) => Role::Vvvv,
            K::L(_) => Role::Is4,
            K::Ib
            | K::Ibs(_)
            | K::Iw
            | K::Id
            | K::Is
            | K::Iz(_)
            | K::Iq
            | K::Iv(_)
            | K::Jb
            | K::Jz
            | K::Mo(_) => Role::Imm,
            _ => Role::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vex {
    /// 0 = 128/scalar, 1 = 256.
    pub l: u8,
    pub w: bool,
    /// Opcode map: 1 = 0F, 2 = 0F38, 3 = 0F3A.
    pub map: u8,
}

#[derive(Debug, Clone)]
pub struct Form {
    pub mnem: String,
    pub ops: Vec<K>,
    /// Operand size in bits (0 = not size-dependent).
    pub osz: u16,
    /// REX.W / VEX.W.
    pub w: bool,
    pub p66: bool,
    pub a32: bool,
    /// Mandatory prefix: 0 none, 1 = 66, 2 = F3, 3 = F2.
    pub pp: u8,
    pub opcode: Vec<u8>,
    pub digit: Option<u8>,
    pub modrm: bool,
    pub plus_r: bool,
    pub dup: bool,
    /// Implicit trailing immediate byte.
    pub imm_fixed: Option<u8>,
    pub vex: Option<Vex>,
    pub feat: X86Features,
    /// Operands 1 and 2 may be exchanged to reach a 2-byte VEX prefix.
    pub comm: bool,
    /// Commutative when the compare predicate is symmetric (`vcmpps`).
    pub commcmp: bool,
    /// Alternate (store-direction) opcode used for the 2-byte VEX trick.
    pub rev: Option<u8>,
    /// Mandatory prefix of the alternate opcode, when it differs.
    pub rev_pp: Option<u8>,
    /// Size of the instruction's GPR operands, for AT&T suffix matching.
    pub size: Option<u16>,
    /// The size of an unsized memory operand is not determined by the form.
    pub ambiguous: bool,
}

fn kind(tok: &str, osz: u16) -> Result<K, String> {
    let sized = |c: char| -> Option<u16> {
        match c {
            'b' => Some(8),
            'w' => Some(16),
            'd' => Some(32),
            'q' => Some(64),
            'v' | 'y' => Some(osz),
            _ => None,
        }
    };
    let vc = |c: char| match c {
        'X' => Some(Vc::X),
        'Y' => Some(Vc::Y),
        'Z' => Some(Vc::Z),
        'Q' => Some(Vc::Q),
        _ => None,
    };
    let k = match tok {
        "AL" => K::Acc(8),
        "eAX" => K::Acc(osz),
        "AX" => K::Acc(16),
        "EAX" => K::Acc(32),
        "RAX" => K::Acc(64),
        "CL" => K::Cl,
        "DX" => K::Dx,
        "1" => K::One,
        "FS" => K::Fs,
        "GS" => K::Gs,
        "Ib" => K::Ib,
        "Ibs" => K::Ibs(osz),
        "Iw" => K::Iw,
        "Id" => K::Id,
        "Is" => K::Is,
        "Iz" => K::Iz(osz),
        "Iq" => K::Iq,
        "Iv" => K::Iv(osz),
        "Jb" => K::Jb,
        "Jz" => K::Jz,
        "Sw" => K::Seg,
        "CR" => K::Cr,
        "DR" => K::Dr,
        "ST0" => K::St0,
        "STi" => K::Sti,
        "X0" => K::Xmm0,
        "M" => K::M(0),
        _ => {
            let c: Vec<char> = tok.chars().collect();
            if let Some(n) = tok.strip_prefix('M')
                && let Ok(bits) = n.parse::<u16>()
            {
                K::M(bits)
            } else if c.len() == 2 && "GERO".contains(c[0]) && sized(c[1]).is_some() {
                let s = sized(c[1]).unwrap_or(0);
                match c[0] {
                    'G' => K::G(s),
                    'E' => K::E(s),
                    'R' => K::R(s),
                    _ => K::O(s),
                }
            } else if c.len() == 2 && c[0] == 'B' && sized(c[1]).is_some() {
                K::Hg(sized(c[1]).unwrap_or(0))
            } else if c.len() == 3 && c[0] == 'M' && c[1] == 'o' && sized(c[2]).is_some() {
                K::Mo(sized(c[2]).unwrap_or(0))
            } else if c.len() == 2 && c[0] == 'X' && sized(c[1]).is_some() {
                K::Xs(sized(c[1]).unwrap_or(0))
            } else if c.len() == 2 && c[0] == 'Y' && sized(c[1]).is_some() {
                K::Yd(sized(c[1]).unwrap_or(0))
            } else if c.len() == 2 && c[0] == 'V' && vc(c[1]).is_some() {
                K::V(vc(c[1]).unwrap_or(Vc::X))
            } else if c.len() == 2 && c[0] == 'U' && vc(c[1]).is_some() {
                K::U(vc(c[1]).unwrap_or(Vc::X))
            } else if c.len() == 2 && c[0] == 'H' && vc(c[1]).is_some() {
                K::H(vc(c[1]).unwrap_or(Vc::X))
            } else if c.len() == 2 && c[0] == 'L' && vc(c[1]).is_some() {
                K::L(vc(c[1]).unwrap_or(Vc::X))
            } else if c.len() >= 4
                && c[0] == 'W'
                && vc(c[1]).is_some()
                && c[2] == ':'
                && let Ok(bits) = tok[3..].parse::<u16>()
            {
                K::W(vc(c[1]).unwrap_or(Vc::X), bits)
            } else {
                return Err(format!("bad operand kind `{tok}`"));
            }
        }
    };
    Ok(k)
}

fn feature(name: &str) -> X86Features {
    match name {
        "mmx" => X86Features::MMX,
        "x87" => X86Features::X87,
        "base" => X86Features::NONE,
        _ => {
            X86Features::by_name(name).unwrap_or_else(|| panic!("table: unknown feature `{name}`"))
        }
    }
}

/// Parse one DSL line into the forms it expands to.
fn parse_line(line: &str, out: &mut Vec<Form>) -> Result<(), String> {
    let Some((lhs, rhs)) = line.split_once(" : ") else {
        return Err(format!("missing ` : ` in `{line}`"));
    };
    let mut lhs = lhs.split_whitespace();
    let names = lhs.next().ok_or("missing mnemonic")?;
    let ops: Vec<&str> = match lhs.next() {
        None | Some("-") => Vec::new(),
        Some(o) => o.split(',').collect(),
    };
    let uses_v = ops.iter().any(|t| {
        t.ends_with('v')
            && (t.len() == 2 || t.len() == 3 && t.starts_with("Mo"))
            && !t.starts_with('W')
            || matches!(*t, "Iz" | "Ibs" | "Iv" | "eAX")
    });
    let uses_y = ops.iter().any(|t| t.len() == 2 && t.ends_with('y'));
    let mut form = Form {
        mnem: String::new(),
        ops: Vec::new(),
        osz: 0,
        w: false,
        p66: false,
        a32: false,
        pp: 0,
        opcode: Vec::new(),
        digit: None,
        modrm: false,
        plus_r: false,
        dup: false,
        imm_fixed: None,
        vex: None,
        feat: X86Features::NONE,
        comm: false,
        commcmp: false,
        rev: None,
        rev_pp: None,
        size: None,
        ambiguous: false,
    };
    let mut fixed_osz = 0u16;
    let mut d64 = false;
    let mut dflt32 = false;
    let (mut vl, mut vw, mut is_vex) = (0u8, false, false);
    let mut explicit_w = false;
    for tok in rhs.split_whitespace() {
        match tok {
            "p66" => form.pp = 1,
            "pf3" => form.pp = 2,
            "pf2" => form.pp = 3,
            "w" => explicit_w = true,
            "o16" => fixed_osz = 16,
            "o32" => fixed_osz = 32,
            "o64" => fixed_osz = 64,
            "d64" => d64 = true,
            "dflt32" => dflt32 = true,
            "a32" => form.a32 = true,
            "/r" => form.modrm = true,
            "+r" => form.plus_r = true,
            "dup" => form.dup = true,
            "comm" => form.comm = true,
            "commcmp" => form.commcmp = true,
            "v128" | "v0" => is_vex = true,
            "v256" => {
                is_vex = true;
                vl = 1;
            }
            "vw1" => vw = true,
            t if t.starts_with("imm=") => {
                form.imm_fixed = Some(u8::from_str_radix(&t[4..], 16).map_err(|e| e.to_string())?)
            }
            t if t.starts_with("rev=") => {
                let (op, pp) = match t[4..].split_once(':') {
                    Some((op, "66")) => (op, Some(1)),
                    Some((op, "f3")) => (op, Some(2)),
                    Some((op, "f2")) => (op, Some(3)),
                    Some(_) => return Err(format!("bad rev prefix in `{line}`")),
                    None => (&t[4..], None),
                };
                form.rev = Some(u8::from_str_radix(op, 16).map_err(|e| e.to_string())?);
                form.rev_pp = pp;
            }
            t if t.starts_with('/') && t.len() == 2 => {
                form.digit = Some(t[1..].parse::<u8>().map_err(|e| e.to_string())?);
                form.modrm = true;
            }
            t if t.starts_with('@') => {
                for f in t[1..].split('+') {
                    form.feat = form.feat.union(feature(f));
                }
            }
            t if t.len() == 2 && u8::from_str_radix(t, 16).is_ok() => form
                .opcode
                .push(u8::from_str_radix(t, 16).map_err(|e| e.to_string())?),
            t => return Err(format!("bad encoding token `{t}` in `{line}`")),
        }
    }
    let sizes: Vec<u16> = if fixed_osz != 0 {
        vec![fixed_osz]
    } else if uses_v {
        if d64 {
            vec![64, 16]
        } else if dflt32 {
            vec![32, 16, 64]
        } else {
            vec![16, 32, 64]
        }
    } else if uses_y {
        vec![32, 64]
    } else {
        vec![0]
    };
    if is_vex {
        let mut map = 1u8;
        if form.opcode.len() >= 2 && form.opcode[0] == 0x0f && form.opcode[1] == 0x38 {
            map = 2;
            form.opcode.drain(..2);
        } else if form.opcode.len() >= 2 && form.opcode[0] == 0x0f && form.opcode[1] == 0x3a {
            map = 3;
            form.opcode.drain(..2);
        } else if form.opcode.first() == Some(&0x0f) {
            form.opcode.remove(0);
        } else {
            return Err(format!("VEX form without an opcode map in `{line}`"));
        }
        form.vex = Some(Vex { l: vl, w: vw, map });
    }
    for name in names.split('/') {
        for &osz in &sizes {
            let mut f = form.clone();
            f.mnem = name.to_string();
            f.osz = osz;
            f.ops = ops
                .iter()
                .map(|t| kind(t, osz))
                .collect::<Result<Vec<_>, _>>()?;
            f.p66 = osz == 16 && f.vex.is_none();
            f.w = explicit_w || (osz == 64 && fixed_osz == 0 && !d64);
            // Operand-size-dependent forms use the explicit `o..` size when given.
            let gpr_size = f.ops.iter().find_map(|k| match k {
                K::G(s) | K::E(s) | K::R(s) | K::O(s) | K::Acc(s) | K::Hg(s) => Some(*s),
                _ => None,
            });
            f.size = if osz != 0 { Some(osz) } else { gpr_size };
            let determinants = f
                .ops
                .iter()
                .filter(|k| matches!(k, K::G(_) | K::Acc(_) | K::Hg(_)))
                .count();
            f.ambiguous = determinants == 0
                && !d64
                && !dflt32
                && ops.iter().any(|t| matches!(*t, "Ev" | "Ey" | "Eb"));
            if let Some(v) = &mut f.vex {
                v.w = vw || f.w;
            }
            f.modrm = f.modrm || f.dup || f.ops.iter().any(|k| k.role() == Role::Rm);
            out.push(f);
        }
    }
    Ok(())
}

pub type Table = HashMap<String, Vec<Form>>;

pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut forms = Vec::new();
        let mut text = String::new();
        text.push_str(super::tabledata::GPR);
        super::tabledata::generated(&mut text);
        let mut vec_text = String::new();
        super::tablevec::all(&mut vec_text);
        text.push_str(&super::tablevec::expand(&vec_text));
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Err(e) = parse_line(line, &mut forms) {
                panic!("x86 table error: {e}");
            }
        }
        let mut map: Table = HashMap::new();
        for f in forms {
            map.entry(f.mnem.clone()).or_default().push(f);
        }
        // A sized memory operand is only ambiguous when the mnemonic has forms
        // of other sizes.
        for group in map.values_mut() {
            let snapshot: Vec<(usize, Option<u16>, bool)> = group
                .iter()
                .map(|f| (f.ops.len(), f.size, f.ambiguous))
                .collect();
            for f in group.iter_mut() {
                if f.ambiguous {
                    f.ambiguous = snapshot
                        .iter()
                        .any(|(n, sz, amb)| *amb && *n == f.ops.len() && *sz != f.size);
                }
            }
        }
        map
    })
}

#[cfg(test)]
mod dump {
    #[test]
    fn dump_forms() {
        let Ok(path) = std::env::var("DUMP_FORMS") else {
            return;
        };
        let mut out = String::new();
        let mut names: Vec<_> = super::table().keys().cloned().collect();
        names.sort();
        for n in names {
            for f in &super::table()[&n] {
                out.push_str(&format!(
                    "{}\t{:?}\t{}\t{}\n",
                    n,
                    f.ops,
                    f.osz,
                    f.feat.bits()
                ));
            }
        }
        std::fs::write(path, out).unwrap();
    }
}

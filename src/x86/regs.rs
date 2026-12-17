//! x86-64 register names.

/// Register class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegClass {
    /// `al`, `cl`, ..., `spl`, ..., `r15b`.
    G8,
    /// `ah`, `ch`, `dh`, `bh` (number 4..7 of the legacy byte registers).
    G8High,
    G16,
    G32,
    G64,
    Seg,
    Xmm,
    Ymm,
    Zmm,
    Mmx,
    /// AMX tile register.
    Tmm,
    /// x87 `st(i)`.
    St,
    Cr,
    Dr,
    /// AVX-512 mask register.
    K,
    Bnd,
    /// `rip`.
    Rip,
    /// `eip`.
    Eip,
    /// Pseudo index registers `riz`/`eiz`.
    Riz,
    Eiz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reg {
    pub class: RegClass,
    pub num: u8,
}

impl Reg {
    pub const fn new(class: RegClass, num: u8) -> Self {
        Self { class, num }
    }

    /// Size in bits of a general-purpose register.
    pub fn gpr_bits(self) -> Option<u16> {
        match self.class {
            RegClass::G8 | RegClass::G8High => Some(8),
            RegClass::G16 => Some(16),
            RegClass::G32 => Some(32),
            RegClass::G64 => Some(64),
            _ => None,
        }
    }
}

const GPR64: [&str; 16] = [
    "rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13",
    "r14", "r15",
];
const GPR32: [&str; 8] = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"];
const GPR16: [&str; 8] = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"];
const GPR8: [&str; 8] = ["al", "cl", "dl", "bl", "spl", "bpl", "sil", "dil"];
const GPR8H: [&str; 4] = ["ah", "ch", "dh", "bh"];
const SEGS: [&str; 6] = ["es", "cs", "ss", "ds", "fs", "gs"];

fn numbered(name: &str, prefix: &str, max: u8) -> Option<u8> {
    let rest = name.strip_prefix(prefix)?;
    if rest.is_empty() || rest.len() > 2 || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if rest.len() == 2 && rest.starts_with('0') {
        return None;
    }
    let n: u8 = rest.parse().ok()?;
    (n < max).then_some(n)
}

/// Look up a register by (lower-case, `%`-less) name.
pub fn parse_reg(name: &str) -> Option<Reg> {
    use RegClass::*;
    if let Some(i) = GPR64.iter().position(|&n| n == name) {
        return Some(Reg::new(G64, i as u8));
    }
    if let Some(i) = GPR32.iter().position(|&n| n == name) {
        return Some(Reg::new(G32, i as u8));
    }
    if let Some(i) = GPR16.iter().position(|&n| n == name) {
        return Some(Reg::new(G16, i as u8));
    }
    if let Some(i) = GPR8.iter().position(|&n| n == name) {
        return Some(Reg::new(G8, i as u8));
    }
    if let Some(i) = GPR8H.iter().position(|&n| n == name) {
        return Some(Reg::new(G8High, i as u8 + 4));
    }
    if let Some(i) = SEGS.iter().position(|&n| n == name) {
        return Some(Reg::new(Seg, i as u8));
    }
    if let Some(n) = numbered(name, "r", 32)
        && n >= 8
    {
        return Some(Reg::new(G64, n));
    }
    for (suffix, class) in [("d", G32), ("w", G16), ("b", G8)] {
        if let Some(base) = name.strip_suffix(suffix)
            && let Some(n) = numbered(base, "r", 32)
            && n >= 8
        {
            return Some(Reg::new(class, n));
        }
    }
    match name {
        "rip" => return Some(Reg::new(Rip, 0)),
        "eip" => return Some(Reg::new(Eip, 0)),
        "riz" => return Some(Reg::new(Riz, 4)),
        "eiz" => return Some(Reg::new(Eiz, 4)),
        "st" => return Some(Reg::new(St, 0)),
        _ => {}
    }
    if let Some(n) = numbered(name, "xmm", 32) {
        return Some(Reg::new(Xmm, n));
    }
    if let Some(n) = numbered(name, "ymm", 32) {
        return Some(Reg::new(Ymm, n));
    }
    if let Some(n) = numbered(name, "zmm", 32) {
        return Some(Reg::new(Zmm, n));
    }
    if let Some(n) = numbered(name, "tmm", 8) {
        return Some(Reg::new(Tmm, n));
    }
    if let Some(n) = numbered(name, "mm", 8) {
        return Some(Reg::new(Mmx, n));
    }
    if let Some(n) = numbered(name, "st", 8) {
        return Some(Reg::new(St, n));
    }
    if let Some(n) = numbered(name, "cr", 16) {
        return Some(Reg::new(Cr, n));
    }
    if let Some(n) = numbered(name, "dr", 16) {
        return Some(Reg::new(Dr, n));
    }
    if let Some(n) = numbered(name, "k", 8) {
        return Some(Reg::new(K, n));
    }
    if let Some(n) = numbered(name, "bnd", 4) {
        return Some(Reg::new(Bnd, n));
    }
    None
}

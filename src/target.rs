//! Architecture/target selection shared by every backend.

use crate::ast::{Cpu, Isa};

/// Address width of a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Xlen {
    X32,
    X64,
}

impl Xlen {
    /// Width of a general-purpose register/address in bits.
    pub fn bits(self) -> u8 {
        match self {
            Self::X32 => 32,
            Self::X64 => 64,
        }
    }

    /// Width of a register/address in bytes.
    pub fn bytes(self) -> u8 {
        self.bits() / 8
    }
}

/// RISC-V ISA extensions.
///
/// The base integer ISA (`I`) is always present; extensions are additive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extensions(u64);

impl Default for Extensions {
    fn default() -> Self {
        Self::I
    }
}

impl Extensions {
    pub const I: Self = Self(1 << 0);
    pub const M: Self = Self(1 << 1);
    pub const A: Self = Self(1 << 2);
    pub const F: Self = Self(1 << 3);
    pub const D: Self = Self(1 << 4);
    pub const C: Self = Self(1 << 5);
    pub const ZICSR: Self = Self(1 << 6);
    pub const ZIFENCEI: Self = Self(1 << 7);
    /// Embedded base ISA.  Accepted for `.option arch` strings; the backend
    /// still uses the full integer register set.
    pub const E: Self = Self(1 << 8);
    /// Extensions accepted by `.option arch` even when this backend does not
    /// encode their instructions.
    pub const ZBA: Self = Self(1 << 9);
    pub const ZBB: Self = Self(1 << 10);
    pub const ZBC: Self = Self(1 << 11);
    pub const ZBS: Self = Self(1 << 12);
    pub const ZCA: Self = Self(1 << 13);
    pub const ZCB: Self = Self(1 << 14);
    pub const ZCD: Self = Self(1 << 15);
    pub const ZCF: Self = Self(1 << 16);
    pub const ZCMP: Self = Self(1 << 17);
    pub const ZMMUL: Self = Self(1 << 18);

    /// The `G` shorthand: `IMAFD_Zicsr_Zifencei`.
    pub const G: Self = Self(
        Self::I.0
            | Self::M.0
            | Self::A.0
            | Self::F.0
            | Self::D.0
            | Self::ZICSR.0
            | Self::ZIFENCEI.0,
    );

    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    /// Parse a single extension letter (`i`, `m`, `a`, `f`, `d`, `c`, `g`).
    pub fn from_letter(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'i' => Some(Self::I),
            'm' => Some(Self::M),
            'a' => Some(Self::A),
            'f' => Some(Self::F),
            'd' => Some(Self::D),
            'c' => Some(Self::C),
            'g' => Some(Self::G),
            'e' => Some(Self::E),
            _ => None,
        }
    }

    /// Parse a named extension such as `zicsr` or `zifencei`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "zicsr" => Some(Self::ZICSR),
            "zifencei" => Some(Self::ZIFENCEI),
            "zba" => Some(Self::ZBA),
            "zbb" => Some(Self::ZBB),
            "zbc" => Some(Self::ZBC),
            "zbs" => Some(Self::ZBS),
            "zca" => Some(Self::ZCA),
            "zcb" => Some(Self::ZCB),
            "zcd" => Some(Self::ZCD),
            "zcf" => Some(Self::ZCF),
            "zcmp" => Some(Self::ZCMP),
            "zmmul" => Some(Self::ZMMUL),
            _ => None,
        }
    }

    /// Parse a comma-separated extension list (`m,a,f`) or an ISA-style
    /// string (`imafdc_zicsr`). `i` is implied and added automatically.
    pub fn parse_list(s: &str) -> Result<Self, String> {
        let s = s.trim();
        if s.is_empty() {
            return Err("extension list is empty".to_string());
        }

        let mut extensions = Self::I;
        for part in s.split([',', '_']) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let lower = part.to_ascii_lowercase();
            if lower.chars().all(|c| Self::from_letter(c).is_some()) {
                for c in lower.chars() {
                    extensions.insert(Self::from_letter(c).expect("checked above"));
                }
            } else {
                let ext = Self::from_name(&lower)
                    .ok_or_else(|| format!("unknown RISC-V extension `{part}`"))?;
                extensions.insert(ext);
            }
        }
        if !extensions.contains(Self::I) {
            extensions.insert(Self::I);
        }
        Ok(extensions)
    }
}

impl std::ops::BitOr for Extensions {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Extensions {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// ARM target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmTarget {
    pub cpu: Cpu,
    pub isa: Isa,
}

impl ArmTarget {
    pub fn new(cpu: Cpu, isa: Isa) -> Self {
        Self { cpu, isa }
    }

    /// Use the CPU's default ISA.
    pub fn for_cpu(cpu: Cpu) -> Self {
        Self {
            cpu,
            isa: cpu.default_isa(),
        }
    }
}

/// RISC-V target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiscVTarget {
    pub xlen: Xlen,
    pub extensions: Extensions,
}

impl RiscVTarget {
    pub fn new(xlen: Xlen, extensions: Extensions) -> Self {
        Self { xlen, extensions }
    }

    /// Parse a RISC-V ISA string such as `rv32i`, `rv64imac`, or
    /// `rv64imafdc_zicsr_zifencei`.
    pub fn from_march(march: &str) -> Result<Self, String> {
        let lower = march.trim().to_ascii_lowercase();
        let rest = lower
            .strip_prefix("rv")
            .ok_or_else(|| format!("RISC-V ISA string must start with `rv`: `{march}`"))?;
        let (width, body) = if let Some(body) = rest.strip_prefix("64") {
            (Xlen::X64, body)
        } else if let Some(body) = rest.strip_prefix("32") {
            (Xlen::X32, body)
        } else {
            return Err(format!("expected rv32 or rv64 in `{march}`"));
        };
        let extensions = Extensions::parse_list(body)?;
        Ok(Self::new(width, extensions))
    }
}

/// Selected instruction set architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Arm(ArmTarget),
    RiscV(RiscVTarget),
}

impl Target {
    /// Address width of the target.
    pub fn address_width(self) -> Xlen {
        match self {
            Self::Arm(_) => Xlen::X32,
            Self::RiscV(target) => target.xlen,
        }
    }

    /// Maximum addressable byte, inclusive.
    pub fn max_address(self) -> u64 {
        match self.address_width() {
            Xlen::X32 => u32::MAX as u64,
            Xlen::X64 => u64::MAX,
        }
    }

    /// Default instruction alignment in bytes.
    pub fn instruction_alignment(self) -> u64 {
        match self {
            Self::Arm(_) => 2,
            Self::RiscV(_) => 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rv32_march() {
        let target = RiscVTarget::from_march("rv32imac").unwrap();
        assert_eq!(target.xlen, Xlen::X32);
        assert!(target.extensions.contains(Extensions::M));
        assert!(target.extensions.contains(Extensions::A));
        assert!(target.extensions.contains(Extensions::C));
        assert!(!target.extensions.contains(Extensions::F));
    }

    #[test]
    fn parse_rv64_march_with_named_extensions() {
        let target = RiscVTarget::from_march("rv64imafdc_zicsr_zifencei").unwrap();
        assert_eq!(target.xlen, Xlen::X64);
        for extension in [
            Extensions::I,
            Extensions::M,
            Extensions::A,
            Extensions::F,
            Extensions::D,
            Extensions::C,
            Extensions::ZICSR,
            Extensions::ZIFENCEI,
        ] {
            assert!(target.extensions.contains(extension));
        }
    }

    #[test]
    fn parse_extension_list() {
        let extensions = Extensions::parse_list("m,a,zicsr").unwrap();
        assert!(extensions.contains(Extensions::I));
        assert!(extensions.contains(Extensions::M));
        assert!(extensions.contains(Extensions::A));
        assert!(extensions.contains(Extensions::ZICSR));

        let spaced = Extensions::parse_list("m, a, zifencei").unwrap();
        assert!(spaced.contains(Extensions::M));
        assert!(spaced.contains(Extensions::A));
        assert!(spaced.contains(Extensions::ZIFENCEI));
    }

    #[test]
    fn reject_unknown_extension() {
        assert!(RiscVTarget::from_march("rv64iq").is_err());
        assert!(Extensions::parse_list("m,not-an-extension").is_err());
    }
}

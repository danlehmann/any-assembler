//! Architecture/target selection shared by every backend.

#[cfg(feature = "aarch64")]
pub use crate::aarch64::{AArch64Target, Features as AArch64Features};
#[cfg(feature = "arm")]
pub use crate::arm::ArmTarget;
#[cfg(feature = "mips")]
pub use crate::mips::{MipsArch, MipsExt, MipsTarget};
#[cfg(feature = "powerpc")]
pub use crate::powerpc::{PowerPcCpu, PowerPcTarget};
#[cfg(feature = "riscv")]
pub use crate::riscv::{Extensions, RiscVTarget};
#[cfg(feature = "x86")]
pub use crate::x86::X86Target;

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

/// Byte order of a target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    Little,
    Big,
}

/// Selected instruction set architecture.
///
/// Only the architectures enabled through cargo features have a variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Target {
    #[cfg(feature = "arm")]
    Arm(ArmTarget),
    #[cfg(feature = "riscv")]
    RiscV(RiscVTarget),
    #[cfg(feature = "aarch64")]
    AArch64(AArch64Target),
    #[cfg(feature = "x86")]
    X86_64(X86Target),
    #[cfg(feature = "mips")]
    Mips(MipsTarget),
    #[cfg(feature = "powerpc")]
    PowerPc(PowerPcTarget),
}

impl Target {
    /// Address width of the target.
    pub fn address_width(self) -> Xlen {
        match self {
            #[cfg(feature = "arm")]
            Self::Arm(_) => Xlen::X32,
            #[cfg(feature = "riscv")]
            Self::RiscV(target) => target.xlen,
            #[cfg(feature = "aarch64")]
            Self::AArch64(_) => Xlen::X64,
            #[cfg(feature = "x86")]
            Self::X86_64(_) => Xlen::X64,
            #[cfg(feature = "mips")]
            Self::Mips(target) => target.xlen,
            #[cfg(feature = "powerpc")]
            Self::PowerPc(target) => target.xlen,
        }
    }

    /// Byte order of the target.
    pub fn endian(self) -> Endian {
        match self {
            #[cfg(feature = "arm")]
            Self::Arm(_) => Endian::Little,
            #[cfg(feature = "riscv")]
            Self::RiscV(_) => Endian::Little,
            #[cfg(feature = "aarch64")]
            Self::AArch64(_) => Endian::Little,
            #[cfg(feature = "x86")]
            Self::X86_64(_) => Endian::Little,
            #[cfg(feature = "mips")]
            Self::Mips(target) => target.endian,
            #[cfg(feature = "powerpc")]
            Self::PowerPc(target) => target.endian,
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
            #[cfg(feature = "arm")]
            Self::Arm(_) => 2,
            #[cfg(feature = "riscv")]
            Self::RiscV(_) => 4,
            #[cfg(feature = "aarch64")]
            Self::AArch64(_) => 4,
            #[cfg(feature = "mips")]
            Self::Mips(_) => 4,
            #[cfg(feature = "powerpc")]
            Self::PowerPc(_) => 4,
            #[cfg(feature = "x86")]
            Self::X86_64(_) => 1,
        }
    }
}

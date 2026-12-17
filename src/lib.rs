//! Assemble source for several architectures into raw machine code.
//!
//! Each architecture backend is behind a cargo feature, all enabled by
//! default: `arm` (A32/Thumb), `riscv`, `aarch64`, `x86` (x86-64), `mips` and
//! `powerpc`.  [`Target`] only has variants for the enabled backends; with no
//! features the crate still builds but has nothing to assemble.
//!
//! ```toml
//! any-assembler = { version = "0.1", default-features = false, features = ["riscv"] }
//! ```

#[cfg(feature = "aarch64")]
mod aarch64;
#[cfg(feature = "arm")]
mod arm;
mod error;
#[cfg(feature = "mips")]
mod mips;
#[cfg(feature = "powerpc")]
mod powerpc;
#[cfg(feature = "riscv")]
mod riscv;
mod target;
#[cfg(feature = "x86")]
mod x86;

use std::collections::HashMap;

#[cfg(feature = "arm")]
pub use arm::{Cpu, Isa};
pub use error::AsmError;
#[cfg(feature = "arm")]
pub use target::ArmTarget;
#[cfg(feature = "x86")]
pub use target::X86Target;
#[cfg(feature = "aarch64")]
pub use target::{AArch64Features, AArch64Target};
pub use target::{Endian, Target, Xlen};
#[cfg(feature = "riscv")]
pub use target::{Extensions, RiscVTarget};
#[cfg(feature = "mips")]
pub use target::{MipsArch, MipsExt, MipsTarget};
#[cfg(feature = "powerpc")]
pub use target::{PowerPcCpu, PowerPcTarget};

/// Largest section the assembler produces, in bytes.  Larger sections (for
/// example from `.space` or `.fill` with huge sizes) are an error, checked
/// before any memory is allocated: on Linux an oversized allocation usually
/// succeeds and then exhausts memory as it is filled.
pub const MAX_SECTION_SIZE: u64 = 1 << 30;

/// Configuration for the assembler.
#[derive(Debug, Clone)]
pub struct AsmConfig {
    /// Instruction set architecture to assemble for.
    pub target: Target,
    /// Base address of the `.text` section. Defaults to 0.
    ///
    /// This is the address the first byte of `.text` will have at runtime. It is
    /// added to labels and other absolute values (`.word label`, `ldr r0, =label`,
    /// the symbol table), while PC-relative encodings are unaffected.
    ///
    /// ARM section bases must be 4-byte aligned. ARM sections must end below
    /// 2^32; a section ending exactly at 2^32 is rejected.
    pub base_address: u64,
    /// Per-section base address overrides, keyed by section name (e.g. `".data"`).
    ///
    /// On ARM, sections not listed here use 0, except `.text`, which uses
    /// [`base_address`](Self::base_address). On RISC-V every section other
    /// than `.text` must be listed; switching to an unlisted section is an
    /// error.
    ///
    /// ARM section bases must be 4-byte aligned.
    pub section_bases: HashMap<String, u64>,
}

/// The default configuration targets ARM (Cortex-A7) when the `arm` feature
/// is enabled.  Without it, the default is the first enabled backend in the
/// order RISC-V (RV32I), AArch64, x86-64, MIPS, PowerPC; with no backend
/// enabled there is no default.
#[cfg(any(
    feature = "arm",
    feature = "riscv",
    feature = "aarch64",
    feature = "x86",
    feature = "mips",
    feature = "powerpc"
))]
impl Default for AsmConfig {
    fn default() -> Self {
        #[cfg(feature = "arm")]
        let target = Target::Arm(ArmTarget::for_cpu(Cpu::CortexA7));
        #[cfg(all(not(feature = "arm"), feature = "riscv"))]
        let target = Target::RiscV(RiscVTarget::new(Xlen::X32, Extensions::I));
        #[cfg(all(not(any(feature = "arm", feature = "riscv")), feature = "aarch64"))]
        let target = Target::AArch64(AArch64Target::default());
        #[cfg(all(
            not(any(feature = "arm", feature = "riscv", feature = "aarch64")),
            feature = "x86"
        ))]
        let target = Target::X86_64(X86Target::default());
        #[cfg(all(
            not(any(
                feature = "arm",
                feature = "riscv",
                feature = "aarch64",
                feature = "x86"
            )),
            feature = "mips"
        ))]
        let target = Target::Mips(MipsTarget::default());
        #[cfg(all(
            not(any(
                feature = "arm",
                feature = "riscv",
                feature = "aarch64",
                feature = "x86",
                feature = "mips"
            )),
            feature = "powerpc"
        ))]
        let target = Target::PowerPc(PowerPcTarget::new(Xlen::X32, Endian::Big));
        Self::new(target)
    }
}

impl AsmConfig {
    /// Create a config for `target` with no base addresses.
    pub fn new(target: Target) -> Self {
        Self {
            target,
            base_address: 0,
            section_bases: HashMap::new(),
        }
    }

    /// Convenience constructor for an ARM target.
    #[cfg(feature = "arm")]
    pub fn arm(cpu: Cpu, isa: Isa) -> Self {
        Self::new(Target::Arm(ArmTarget::new(cpu, isa)))
    }

    /// Convenience constructor for a RISC-V target.
    #[cfg(feature = "riscv")]
    pub fn riscv(target: RiscVTarget) -> Self {
        Self::new(Target::RiscV(target))
    }

    /// Set the base address of the `.text` section.
    pub fn with_base_address(mut self, base_address: u64) -> Self {
        self.base_address = base_address;
        self
    }

    /// Set the base address of a specific section.
    pub fn with_section_base(mut self, section: impl Into<String>, base_address: u64) -> Self {
        self.section_bases.insert(section.into(), base_address);
        self
    }

    /// Return the base address configured for `section`.
    pub fn section_base(&self, section: &str) -> u64 {
        self.section_bases
            .get(section)
            .copied()
            .unwrap_or(if section == ".text" {
                self.base_address
            } else {
                0
            })
    }
}

/// A named section in the output.
#[derive(Debug, Clone)]
pub struct Section {
    pub name: String,
    /// Address of the first byte of the section at runtime.
    pub base_address: u64,
    pub data: Vec<u8>,
}

/// A symbol (label) defined in the assembly.
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub section_index: usize,
    /// Offset of the symbol from the start of its section.
    pub offset: u64,
    pub global: bool,
}

/// Output of the assembler.
#[derive(Debug, Clone)]
pub struct AsmOutput {
    pub sections: Vec<Section>,
    pub symbols: Vec<Symbol>,
}

impl AsmOutput {
    /// Convenience: get the `.text` section bytes.
    pub fn text_bytes(&self) -> &[u8] {
        self.sections
            .iter()
            .find(|s| s.name == ".text")
            .map(|s| s.data.as_slice())
            .unwrap_or(&[])
    }

    /// Return the runtime address of a symbol, including its section's base address.
    pub fn symbol_address(&self, name: &str) -> Option<u64> {
        let symbol = self.symbols.iter().find(|s| s.name == name)?;
        let section = self.sections.get(symbol.section_index)?;
        Some(section.base_address.wrapping_add(symbol.offset))
    }
}

/// Assemble source code for the target selected in `config`.
pub fn assemble(code: &str, config: &AsmConfig) -> Result<AsmOutput, AsmError> {
    assemble_for_target(code, config)
}

/// With no backend enabled, `Target` has no values, so there is nothing to
/// assemble.
#[cfg(not(any(
    feature = "arm",
    feature = "riscv",
    feature = "aarch64",
    feature = "x86",
    feature = "mips",
    feature = "powerpc"
)))]
fn assemble_for_target(_code: &str, config: &AsmConfig) -> Result<AsmOutput, AsmError> {
    match config.target {}
}

#[cfg(any(
    feature = "arm",
    feature = "riscv",
    feature = "aarch64",
    feature = "x86",
    feature = "mips",
    feature = "powerpc"
))]
fn assemble_for_target(code: &str, config: &AsmConfig) -> Result<AsmOutput, AsmError> {
    // RISC-V checks its base addresses itself, with its own messages.
    #[cfg(feature = "riscv")]
    let checked_by_backend = matches!(config.target, Target::RiscV(_));
    #[cfg(not(feature = "riscv"))]
    let checked_by_backend = false;
    if !checked_by_backend {
        validate_addresses(config)?;
    }
    match config.target {
        #[cfg(feature = "arm")]
        Target::Arm(target) => arm::assemble(code, target, config),
        #[cfg(feature = "riscv")]
        Target::RiscV(target) => riscv::assemble(code, target, config),
        #[cfg(feature = "aarch64")]
        Target::AArch64(target) => aarch64::assemble(code, target, config),
        #[cfg(feature = "x86")]
        Target::X86_64(target) => x86::assemble(code, target, config),
        #[cfg(feature = "mips")]
        Target::Mips(target) => mips::assemble(code, target, config),
        #[cfg(feature = "powerpc")]
        Target::PowerPc(target) => powerpc::assemble(code, target, config),
    }
}

#[cfg(any(
    feature = "arm",
    feature = "riscv",
    feature = "aarch64",
    feature = "x86",
    feature = "mips",
    feature = "powerpc"
))]
/// Reject base addresses outside the target's address space.
fn validate_addresses(config: &AsmConfig) -> Result<(), AsmError> {
    let max = config.target.max_address();
    let arch = match config.target {
        #[cfg(feature = "arm")]
        Target::Arm(_) => "ARM",
        #[cfg(feature = "riscv")]
        Target::RiscV(_) => "RISC-V",
        #[cfg(feature = "aarch64")]
        Target::AArch64(_) => "AArch64",
        #[cfg(feature = "x86")]
        Target::X86_64(_) => "x86-64",
        #[cfg(feature = "mips")]
        Target::Mips(_) => "MIPS",
        #[cfg(feature = "powerpc")]
        Target::PowerPc(_) => "PowerPC",
    };
    let bits = config.target.address_width().bits();
    let check = |name: &str, address: u64| {
        if address > max {
            return Err(AsmError::new(
                0,
                format!(
                    "{name} base address {address:#x} exceeds the {arch} {bits}-bit address space"
                ),
            ));
        }
        Ok(())
    };
    check(".text", config.base_address)?;
    for (name, address) in &config.section_bases {
        check(name, *address)?;
    }
    Ok(())
}

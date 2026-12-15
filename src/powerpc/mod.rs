//! A PowerPC (32-bit and 64-bit, big and little endian) assembler backend.
//!
//! The reference is LLVM's integrated assembler; output is meant to be
//! byte-identical to it for everything it accepts (32-bit big endian,
//! 64-bit big endian and 64-bit little endian).
//!
//! # Coverage
//!
//! - The base Power ISA: fixed point (record and overflow forms), loads and
//!   stores in D/DS/X forms with update, byte-reversed, multiple and string
//!   variants, branches and all extended branch mnemonics (BO/BI, CR fields,
//!   `+`/`-` hints), rotate and shift extended mnemonics, compares, CR logic,
//!   named SPR moves, trap mnemonics, `li`/`lis`/`la`/`mr`/`not`/`nop`/`sub*`.
//! - Floating point, atomics, synchronization and system instructions,
//!   AltiVec, VSX, ISA 3.0 and 3.1 (including decimal floating point, BCD,
//!   the matrix-multiply accumulators and `hash*`).
//! - Power10 prefixed instructions (`paddi`, `pla`, `pli`, `pl*`, `pst*`,
//!   `xxsplti*`, `xxeval`, `xxpermx`, `xxblendv*`, `pmxv*`), with LLVM's
//!   `nop` padding so one never straddles a 64-byte boundary, and `@pcrel`.
//! - Register syntax as LLVM accepts it (`%r3`, bare numbers, `cr0`-`cr7`,
//!   `lt`/`gt`/`eq`/`so`), `@l`/`@h`/`@ha`/`@higher`/`@highera`/`@highest`/
//!   `@highesta` on absolute values, and LLVM's int64 expression semantics.
//! - Directives: sections, data, strings, alignment (code is padded with
//!   `nop`s), `.space`/`.fill`, `.equ`/`.set`, `.global`, `.rept`.
//!
//! # Known differences from LLVM
//!
//! - There are no relocations: undefined symbols and the `@toc`, `@got`,
//!   `@plt`, `@tls*` modifiers are errors where LLVM would emit a relocation.
//! - Embedded cores (`440`, `450`, `a2`, `e500*`, `e5500`) and their
//!   instructions (SPE, BookE `tlbsx`...) are not supported, nor are the
//!   `xxaes*` instructions and the prefixed dense-math `pmdmxv*` and
//!   `xxssumudmcext` forms (the 32-bit `dmxx*`/`dmxv*` ones are supported).
//! - A few odd operand ranges of `dquai`/`dquaiq` differ.
//! - LLVM's assembler does not gate instructions by CPU, so neither does this
//!   one: the CPU is accepted and validated but does not change the output.
//! - A `@l`/`@ha`/... modifier on a symbol applies to the whole expression
//!   (`foo@ha+4` is `ha(foo+4)`), as in LLVM.  In data directives only a
//!   4-byte value may carry one (it yields the full address, as LLVM's
//!   relocation resolves to); other sizes are rejected.  `foo@pcrel` is
//!   valid only as the displacement of a prefixed instruction with R=1.
//! - A PC-relative label in a prefixed instruction (`pla r3, label`) is
//!   encoded correctly on every endianness: the prefix word holds the high 18
//!   bits of the 34-bit distance and the suffix the low 16.  This is a
//!   deliberate difference from LLVM 23, which resolves such a label itself
//!   and on little-endian targets swaps the two halves (`pla 3, foo` with
//!   `foo` 0x108 ahead is `paddi 3,0,17301504,1` there and `paddi 3,0,264,1`
//!   on big endian).  The tests compare against LLVM's big-endian output.
//! - Condition register names (`cr1`, `lt`, ...) are accepted only in CR
//!   operands; elsewhere they are undefined symbols, as in LLVM.  Bare
//!   `lr`/`ctr`/... as an SPR operand (`mfspr 3, lr`) are not supported.
//! - `.half`/`.hword` are unknown to LLVM and are rejected here too.
//! - `0xffffffffffffffff` is read as -1, as LLVM does for most operands.
//!
//! The tables behind the encoder were generated from LLVM itself, see
//! [`isa`].

mod ast;
mod encode;
mod ext;
mod isa;
mod parser;

pub use crate::target::{Endian, Xlen};
use crate::{AsmConfig, AsmError, AsmOutput};

/// The processor families the target can name.
///
/// LLVM's assembler does not restrict the instruction set by CPU, and neither
/// does this one: the CPU is validated and carried along, but every
/// supported instruction is accepted for every CPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum PowerPcCpu {
    /// `ppc`, `ppc32`, `generic` and the 6xx/7xx cores (`g3`, `g4`, `750`...).
    #[default]
    Ppc,
    /// `ppc64`, `g5`, `970`, `620` and POWER3 to POWER6.
    Ppc64,
    Pwr7,
    /// Also `ppc64le`.
    Pwr8,
    Pwr9,
    Pwr10,
    Pwr11,
}

impl PowerPcCpu {
    /// Parse an LLVM `-mcpu` name.
    pub fn from_name(name: &str) -> Result<Self, String> {
        Ok(match name.to_ascii_lowercase().as_str() {
            "generic" | "ppc" | "ppc32" | "601" | "602" | "603" | "603e" | "603ev" | "604"
            | "604e" | "750" | "g3" | "7400" | "g4" | "7450" | "g4+" => Self::Ppc,
            "ppc64" | "620" | "970" | "g5" | "pwr3" | "pwr4" | "pwr5" | "pwr5x" | "pwr6"
            | "pwr6x" => Self::Ppc64,
            "pwr7" => Self::Pwr7,
            "ppc64le" | "pwr8" => Self::Pwr8,
            "pwr9" => Self::Pwr9,
            "pwr10" => Self::Pwr10,
            "pwr11" | "future" => Self::Pwr11,
            "440" | "450" | "a2" | "e500" | "e500mc" | "e5500" => {
                return Err(format!(
                    "CPU `{name}` (embedded PowerPC) is not supported by this assembler"
                ));
            }
            _ => return Err(format!("unknown PowerPC CPU `{name}`")),
        })
    }
}

/// PowerPC target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct PowerPcTarget {
    pub xlen: Xlen,
    pub endian: Endian,
    pub cpu: PowerPcCpu,
}

impl PowerPcTarget {
    /// A target with LLVM's default CPU for the triple: `ppc` for 32-bit,
    /// `ppc64` for 64-bit big endian and `ppc64le` for little endian.
    pub fn new(xlen: Xlen, endian: Endian) -> Self {
        let cpu = match (xlen, endian) {
            (Xlen::X32, _) => PowerPcCpu::Ppc,
            (Xlen::X64, Endian::Big) => PowerPcCpu::Ppc64,
            (Xlen::X64, Endian::Little) => PowerPcCpu::Pwr8,
        };
        Self { xlen, endian, cpu }
    }

    /// Replace the CPU.
    pub fn with_cpu(mut self, cpu: PowerPcCpu) -> Self {
        self.cpu = cpu;
        self
    }

    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`powerpc`, `powerpc64` or `powerpc64le`), `cpu` is an
    /// LLVM `-mcpu` name.  `--march` and `--extensions` do not apply.
    pub fn from_cli(
        target: &str,
        march: Option<&str>,
        cpu: Option<&str>,
        extensions: Option<&str>,
    ) -> Result<Self, String> {
        if march.is_some() || extensions.is_some() {
            return Err(format!(
                "--march and --extensions are not supported for `{target}`; use --cpu"
            ));
        }
        let (xlen, endian) = match target {
            "powerpc" => (Xlen::X32, Endian::Big),
            "powerpc64" => (Xlen::X64, Endian::Big),
            "powerpc64le" => (Xlen::X64, Endian::Little),
            _ => return Err(format!("unknown PowerPC target `{target}`")),
        };
        let mut target = Self::new(xlen, endian);
        if let Some(cpu) = cpu {
            target.cpu = PowerPcCpu::from_name(cpu)?;
        }
        Ok(target)
    }
}

/// Assemble PowerPC source code.
pub fn assemble(
    code: &str,
    target: PowerPcTarget,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    let statements = parser::parse(code)?;
    encode::assemble(&statements, target, config)
}

//! MIPS backend.
//!
//! Not implemented yet: [`assemble`] always returns an error.

use crate::target::{Endian, Xlen};
use crate::{AsmConfig, AsmError, AsmOutput};

/// MIPS target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MipsTarget {
    pub xlen: Xlen,
    pub endian: Endian,
}

impl MipsTarget {
    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`mips`, `mipsel`, `mips64` or `mips64el`), the
    /// others are `--march`, `--cpu` and `--extensions` when given.
    pub fn from_cli(
        target: &str,
        march: Option<&str>,
        cpu: Option<&str>,
        extensions: Option<&str>,
    ) -> Result<Self, String> {
        if march.is_some() || cpu.is_some() || extensions.is_some() {
            return Err(format!(
                "--march, --cpu and --extensions are not supported for `{target}` yet"
            ));
        }
        let (xlen, endian) = match target {
            "mips" => (Xlen::X32, Endian::Big),
            "mipsel" => (Xlen::X32, Endian::Little),
            "mips64" => (Xlen::X64, Endian::Big),
            "mips64el" => (Xlen::X64, Endian::Little),
            _ => return Err(format!("unknown MIPS target `{target}`")),
        };
        Ok(Self { xlen, endian })
    }
}

/// Assemble MIPS source code.
pub fn assemble(
    _code: &str,
    _target: MipsTarget,
    _config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    Err(AsmError::new(0, "the MIPS backend is not implemented yet"))
}

//! PowerPC backend.
//!
//! Not implemented yet: [`assemble`] always returns an error.

use crate::target::{Endian, Xlen};
use crate::{AsmConfig, AsmError, AsmOutput};

/// PowerPC target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerPcTarget {
    pub xlen: Xlen,
    pub endian: Endian,
}

impl PowerPcTarget {
    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`powerpc`, `powerpc64` or `powerpc64le`), the others are `--march`, `--cpu`
    /// and `--extensions` when given.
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
            "powerpc" => (Xlen::X32, Endian::Big),
            "powerpc64" => (Xlen::X64, Endian::Big),
            "powerpc64le" => (Xlen::X64, Endian::Little),
            _ => return Err(format!("unknown PowerPC target `{target}`")),
        };
        Ok(Self { xlen, endian })
    }
}

/// Assemble PowerPC source code.
pub fn assemble(
    _code: &str,
    _target: PowerPcTarget,
    _config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    Err(AsmError::new(
        0,
        "the PowerPC backend is not implemented yet",
    ))
}

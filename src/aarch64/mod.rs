//! AArch64 backend.
//!
//! Not implemented yet: [`assemble`] always returns an error.

use crate::{AsmConfig, AsmError, AsmOutput};

/// AArch64 target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AArch64Target {}

impl AArch64Target {
    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`aarch64`), the others are `--march`, `--cpu`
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
        let _ = target;
        Ok(Self {})
    }
}

/// Assemble AArch64 source code.
pub fn assemble(
    _code: &str,
    _target: AArch64Target,
    _config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    Err(AsmError::new(
        0,
        "the AArch64 backend is not implemented yet",
    ))
}

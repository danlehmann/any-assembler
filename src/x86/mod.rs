//! x86-64 backend.
//!
//! Not implemented yet: [`assemble`] always returns an error.

use crate::{AsmConfig, AsmError, AsmOutput};

/// x86-64 target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct X86Target {}

impl X86Target {
    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`x86_64`), the others are `--march`, `--cpu`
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

/// Assemble x86-64 source code.
pub fn assemble(
    _code: &str,
    _target: X86Target,
    _config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    Err(AsmError::new(
        0,
        "the x86-64 backend is not implemented yet",
    ))
}

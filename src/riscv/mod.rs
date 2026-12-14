//! A self-contained RV32I/RV64I assembler backend.
//!
//! The backend currently covers the base integer ISA (RV32I/RV64I), the M
//! (multiply/divide), A (atomics), and Zicsr extensions, plus the common GNU
//! `as` pseudo-instructions.  Compressed (C), floating-point (F/D), and vector
//! instructions are intentionally out of scope.
//!
//! Output is always little-endian.  Labels are resolved to absolute addresses
//! (section base plus section offset), and PC-relative instructions use those
//! absolute addresses, so a configured `.text` base cancels out naturally.

mod ast;
mod encode;
mod parser;

use crate::target::{Extensions, RiscVTarget};
use crate::{AsmConfig, AsmError, AsmOutput};

/// Assemble RISC-V source code.
///
/// `target` selects XLEN and the enabled extensions.  `config` supplies the
/// `.text` base address and optional per-section base overrides.
pub fn assemble(
    code: &str,
    target: RiscVTarget,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    validate_extensions(target)?;
    let statements = parser::parse(code)?;
    encode::assemble(&statements, target, config)
}

/// Reject extension combinations that this backend knows it cannot encode.
///
/// F/D are accepted by the target type (so callers can share ISA parsing with
/// other tooling), but this first backend has no floating-point instructions.
/// It is still valid to assemble integer code for a target that also has F/D;
/// the extension flags simply do not enable any additional instructions here.
fn validate_extensions(target: RiscVTarget) -> Result<(), AsmError> {
    // `I` is always present.  Keep this explicit so a future caller that
    // constructs a target by hand gets a useful error instead of silently
    // treating the target as an integer ISA.
    if !target.extensions.contains(Extensions::I) {
        return Err(AsmError::new(
            0,
            "RISC-V target must include the base integer extension `I`",
        ));
    }
    Ok(())
}

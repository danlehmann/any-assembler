//! A self-contained RV32I/RV64I assembler backend.
//!
//! The backend covers the base integer ISA (RV32I/RV64I), the M
//! (multiply/divide, or its Zmmul subset), A (atomics), Zicsr and Zifencei
//! extensions, explicit `c.*` compressed instructions (C/Zca), and the common
//! GNU `as` pseudo-instructions.  Ordinary instructions are never compressed
//! automatically.  Floating-point (F/D) and vector instructions are out of
//! scope, and ISA strings naming other extensions are rejected.
//!
//! The reference for encodings is LLVM's integrated assembler.  Known
//! differences, none of which change what the assembled code computes:
//!
//! * `li`, and `la`/`lla` of a constant, use GNU `as`'s expansion, which
//!   can pick different instructions than LLVM for the same value.
//! * Conditional branches are never relaxed: a target outside the B-type
//!   range is an error where LLVM emits an inverted branch over a `j`.  A
//!   branch to a constant label difference is likewise a single branch.
//! * Octal and hex escapes in character literals (`'\0'`, `'\x41'`) have
//!   their numeric value; LLVM does not interpret them.
//! * `%hi` of a value that RV64 `lui`/`auipc` cannot materialise is an
//!   error even for constants, as it is for a linker.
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

//! A self-contained RV32I/RV64I assembler backend.
//!
//! The backend covers the base integer ISA (RV32I/RV64I), the M
//! (multiply/divide, or its Zmmul subset), A (atomics), Zicsr and Zifencei
//! extensions, explicit `c.*` compressed instructions (C/Zca), the
//! floating-point extensions, and the common standard pseudo-instructions.
//! Vector instructions are out of scope, and ISA strings naming other
//! extensions are rejected.
//!
//! The floating-point extensions are `F`, `D` and `Q`; `Zfh`/`Zfhmin` (half
//! precision), `Zfbfmin` (BF16 conversions) and `Zfa`; the integer-register
//! variants `Zfinx`, `Zdinx`, `Zhinx` and `Zhinxmin` (with the even-register
//! pairs `Zdinx` needs on RV32); and the compressed loads and stores
//! (`c.fld`, `c.fsd`, `c.fldsp`, `c.fsdsp` with `C`/`Zcd`, and `c.flw`,
//! `c.fsw`, `c.flwsp`, `c.fswsp` on RV32 with `C`/`Zcf`).  Floating-point
//! registers are `f0`-`f31` and `ft0`-`ft11`, `fs0`-`fs11`, `fa0`-`fa7`
//! (matched case-sensitively, as LLVM does).  Rounding-mode operands are
//! `rne`, `rtz`, `rdn`, `rup`, `rmm` and `dyn`; when omitted they default to
//! `dyn`, or to `rne` for the exact widening conversions (`fcvt.d.s`,
//! `fcvt.d.w`, ...), as in LLVM.  The pseudo-instructions `fmv.s`/`fabs.s`/
//! `fneg.s` (and `.d`/`.h`/`.q`), `fgt`/`fge`, `fmv.x.s`/`fmv.s.x`,
//! `frcsr`/`fscsr`/`frrm`/`fsrm`/`fsrmi`/`frflags`/`fsflags`/`fsflagsi`, and
//! `flw rd, symbol, tmp` (likewise `fld`, `flh`, `flq` and the stores) are
//! supported.  With C/Zca (and `Zcf`/`Zcd`) enabled, eligible `fld`, `fsd`,
//! `flw` and `fsw` are compressed, as LLVM does.
//!
//! The reference for encodings is LLVM's integrated assembler: `li` and
//! `la`/`lla` of constants use LLVM's constant-materialization sequences,
//! out-of-range branches are relaxed the way LLVM relaxes them, and literals
//! and expressions follow LLVM's syntax.  With the C (or Zca) extension
//! enabled, every instruction with a 16-bit form is compressed, as LLVM does;
//! `.option norvc` (scoped with `.option push`/`.option pop`) or a target
//! without C turns this off.  Known differences:
//!
//! * Some forms LLVM rejects are accepted, such as `.` in `li` and `call`
//!   of symbol arithmetic.
//! * A floating-point rounding mode written in parentheses, such as `(rtz)`,
//!   is accepted.
//! * `.option arch, -f` (and the like) does not check that no dependent
//!   extension is still enabled.
//! * `%hi` of a value that RV64 `lui`/`auipc` cannot materialise is an
//!   error even for constants, as it is for a linker.
//!
//! Output is always little-endian.  Labels are resolved to absolute addresses
//! (section base plus section offset), and PC-relative instructions use those
//! absolute addresses, so a configured `.text` base cancels out naturally.

mod ast;
mod encode;
mod fp;
mod parser;

use crate::target::{Extensions, RiscVTarget, Xlen};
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

/// Reject extension combinations that this backend knows it cannot encode:
/// a target without the base integer ISA, `F` together with `Zfinx`, and
/// `Zcf` on RV64.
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
    if let Some(message) = target.extensions.conflict() {
        return Err(AsmError::new(
            0,
            format!("invalid RISC-V target: {message}"),
        ));
    }
    if target.xlen == Xlen::X64 && target.extensions.contains(Extensions::ZCF) {
        return Err(AsmError::new(
            0,
            "invalid RISC-V target: 'zcf' is only supported for 'rv32'",
        ));
    }
    Ok(())
}

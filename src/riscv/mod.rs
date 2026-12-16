//! A self-contained RV32I/RV64I assembler backend.
//!
//! The backend covers the base integer ISA (RV32I/RV64I and the 16-register
//! RV32E/RV64E), the M (multiply/divide, or its Zmmul subset), A (atomics),
//! Zicsr and Zifencei extensions, explicit `c.*` compressed instructions
//! (C/Zca), and the common standard pseudo-instructions.  The scalar ratified
//! extensions are covered too: B (Zba, Zbb, Zbs) and Zbc; scalar cryptography
//! (Zbkb, Zbkc, Zbkx, Zknd, Zkne, Zknh, Zksed, Zksh, Zkr and the Zk/Zkn/Zks/Zkt
//! umbrellas); Zicond; Zicbom/Zicbop/Zicboz; Zihintpause and Zihintntl (`ntl.*`,
//! `c.ntl.*`); Zawrs; Zacas and Zabha; Zimop and Zcmop; Zalasr; Zilsd/Zclsd (RV32
//! register pairs); the compressed Zcb, Zcmp (`cm.push`/`pop`/`popret`/`popretz`/
//! `mva01s`/`mvsa01`) and Zcmt (`cm.jt`/`cm.jalt`); Zicfiss and Zicfilp (which
//! LLVM still marks experimental); H, Svinval and Smrnmi.  Extensions that only
//! add CSRs or behaviour (Ztso, Zama16b, Sstc, ...) are accepted by name, and
//! every CSR name LLVM knows is available.  The floating-point and vector
//! extensions follow; ISA strings naming other extensions are rejected.
//!
//! The vector extensions are `V` (1.0) and the embedded subsets `Zve32x`,
//! `Zve32f`, `Zve64x`, `Zve64f` and `Zve64d`, with `Zvl*b` accepted (and
//! recorded, but it does not change the encoding); `Zvfh`, `Zvfhmin`,
//! `Zvfbfmin`, `Zvfbfwma`; and the vector cryptography extensions `Zvbb`,
//! `Zvbc`, `Zvkb`, `Zvkg`, `Zvkned`, `Zvknha`, `Zvknhb`, `Zvksed`, `Zvksh`,
//! `Zvkt` and the `Zvkn`/`Zvknc`/`Zvkng`/`Zvks`/`Zvksc`/`Zvksg` bundles.
//! Implications follow LLVM (`V` implies `Zve64d` and `Zvl128b`, `Zve64d`
//! implies `D`, `Zve32f` implies `F`, `Zvfh` implies `Zfhmin`, ...), and
//! `Zvl*b` without `V` or a `Zve*` is an error.  Vector registers are
//! `v0`-`v31` and the mask operand is `v0.t` (both matched case-sensitively).
//! All integer, fixed-point, floating-point, reduction, mask and permutation
//! instructions with their `.vv`/`.vx`/`.vi`/`.vf`/`.wv`/`.wx`/`.wi`/`.wf`/
//! `.vvm`/`.vxm`/`.vim`/`.vfm`/`.vs`/`.mm` forms are supported, as are all
//! vector loads and stores (unit-stride, strided, indexed, segment,
//! fault-only-first, whole-register and mask), `vsetvli`/`vsetivli`/`vsetvl`
//! (with LLVM's `vtype` syntax, `e8alt`/`e16alt` and numeric forms), the
//! `vstart`/`vxsat`/`vxrm`/`vcsr`/`vl`/`vtype`/`vlenb` CSR names, and LLVM's
//! aliases and macros (`vnot.v`, `vneg.v`, `vwcvt.x.x.v`, `vncvt.x.x.w`,
//! `vmmv.m`, `vmclr.m`, `vmset.m`, `vmnot.m`, `vfneg.v`, `vfabs.v`, `vmsgt.vv`
//! and friends, `vmslt.vi`/`vmsge.vi` with their immediate adjustment,
//! `vmsge{u}.vx` with and without a mask and temporary, `vl<n>r.v`, `vle1.v`,
//! `vpopc.m`, ...).  The register-overlap rules LLVM checks while parsing
//! (destination against `vs2`/`vs1`, against `v0` when masked, index against
//! the destination tuple of segment loads, `vmv<n>r.v` and `vl<n>r.v`
//! alignment) are errors here as well, as are 64-bit loads and stores without
//! `Zve64x` and 64-bit index elements on RV32.  Not supported: vendor vector
//! extensions (`XSfvcp` and the like) and the alternate-format instruction
//! variants (`Zvfbfa`).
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
//! * `prefetch.*` accepts `(rs1)` without an offset, which LLVM rejects.
//! * CSR names are not gated by the extension that defines them, as in LLVM.
//! * A parenthesised Zcmp stack adjustment such as `-(16)` is accepted.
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
mod scalar_ext;
mod target;
mod vector;

pub use self::target::{Extensions, RiscVTarget};
use crate::target::Xlen;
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
    let implied = target.extensions.with_implied_for(target.xlen);
    implied
        .scalar_conflicts()
        .and_then(|()| implied.scalar_xlen_check(target.xlen))
        .map_err(|message| AsmError::new(0, format!("invalid RISC-V target: {message}")))?;
    if target.xlen == Xlen::X64 && target.extensions.contains(Extensions::ZCF) {
        return Err(AsmError::new(
            0,
            "invalid RISC-V target: 'zcf' is only supported for 'rv32'",
        ));
    }
    Ok(())
}

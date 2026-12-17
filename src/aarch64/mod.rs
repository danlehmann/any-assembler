//! An AArch64 (A64) assembler backend.
//!
//! Covers the Armv8.0-A base instruction set (data processing, branches,
//! loads and stores, system instructions), scalar floating point, Advanced
//! SIMD (NEON) and the common extensions selectable by name: LSE atomics,
//! CRC32, RDM, RCpc, pointer authentication, BTI, the AES/SHA/SM3/SM4
//! crypto extensions, half-precision FP, dot product, FHM, JSCVT, FCMA,
//! FlagM, MTE and RCpc immediate-offset (`ldapur`/`stlur`), and the whole of SVE
//! and SME as LLVM 23 assembles them (see below).  ILP32 and big-endian are
//! rejected.
//!
//! SVE, SVE2 (with its AES, SHA3, SM4 and bit-permute parts), SVE2.1 to 2.3,
//! SME, SME2, SME2.1 to 2.3 and the optional SME/FP8/LUT extensions are
//! table driven: `sve_table.txt` is generated from LLVM by `tools/aarch64_sve`
//! (opcodes, operand bit layouts, the "instruction requires" feature
//! expressions and the `movprfx` rules), `encode/sve.rs` matches the operands
//! of a statement against it.  Feature names and their implications follow
//! `llc -mattr` (`sve2` implies `sve`, `sme2` implies `sme`, `fp8dot4` implies
//! `fp8`, ...).  Vector lists, predicate-as-counter registers, ZA tiles and
//! slices, `mul vl` and `mul #n` operands, patterns, prefetch operations and
//! the assembler-only alias spellings (`cmple`, `bic z0.s, z0.s, #imm`,
//! `fmov z0.s, #0.0`, `ld1b z0.b, ...`, omitted patterns and multipliers) are
//! covered, as are `smstart`/`smstop` and `msr svcr*, #imm`.  A `movprfx`
//! must be followed by an instruction it can prefix, with the same
//! destination, predicate and element size (LLVM's messages); a `movprfx` at
//! the end of the source is accepted, as in LLVM.  The error messages of
//! rejected SVE/SME statements differ from LLVM's except for the feature
//! requirement and `movprfx` diagnostics.
//!
//! LLVM's integrated assembler (triple `aarch64-unknown-none-elf`) is the
//! reference: aliases (`mov`, `cmp`, `ubfx`, ...), `ldr x0, =imm` literal
//! pools (flushed at `.ltorg`/`.pool` and at the end of each section), the
//! negative-immediate `add`/`sub` rewrites and range checks follow LLVM.
//!
//! The default feature set is Armv8.0-A with floating point and Advanced SIMD,
//! like `llc -mcpu=generic`, except that `el3` (`smc`) and `el2vmsa` (the EL2
//! translation table registers) are always on; extension instructions need their feature
//! (`--extensions lse,crc`, `.arch_extension lse`).  The hint-space
//! instructions (`bti`, `paciasp`, `csdb`, ...) assemble without a feature,
//! as in LLVM.
//!
//! Labels are resolved to absolute addresses (section base plus offset) so
//! relocation operators that resolve to absolute values (`:lo12:`,
//! `:abs_g0:`..., and the page of `adrp`) are evaluated directly; operators
//! that need a linker (GOT, TLS) are rejected.  As in LLVM, an immediate whose
//! value depends on a label's address (`add x0, x0, #lab`, `mov x0, #lab`,
//! `tbz x0, #lab, .`, `ldr x0, [x0, #lab]`, `add z0.s, z0.s, #lab`) is an
//! error, since it would need a relocation and the result would depend on the
//! base address.  Differences of labels (`#(lab - start)`, also through a symbol
//! defined as `.`) are known only after layout, so, as in LLVM, only `add`/`sub`
//! immediates, scaled load/store offsets and `mov` of a small value take them
//! (shift amounts, bit positions, logical immediates, `ext`, `scvtf` ... do not; LLVM
//! encodes garbage for the last two).  A symbol defined as such a difference is not taken by
//! `add`/`sub`/`cmp` or load/store offsets either, but `mov` takes it.  `.equ`
//! constants,
//! `ldr x0, =lab`, `adr`/`adrp`, branches, `:lo12:`/`:abs_g*:` operands and data
//! directives are unaffected.
//!
//! Conditional assembly (`.if`, `.ifdef`, `.ifc`, ... `.else`, `.elseif`, `.endif`), `.macro`
//! (defaults, `:req`, `:vararg`, `\@`, `\()`, `.exitm`, `.purgem`), `.irp`, `.irpc` and `.rept`
//! are resolved by a text-level preprocessor (`pre.rs`) in source order, with the symbols
//! assigned so far.  `.space`/`.skip`/`.zero` may use labels defined later (`.skip (e - s)`).
//! The extensions added since Armv8.0 are implemented as LLVM 23 has them, including MOPS,
//! WFxT, HBC, CPA, CSSC, BF16, I8MM, the `nXS` barriers, `rprfm` and `chkfeat`; the
//! architecture levels `v8.1a`..`v9.7a` select the features LLVM implies.
//!
//! Known differences from LLVM:
//! undefined (external) symbols are an error rather than a relocation;
//! system registers that depend on features this assembler does not model (BRBE, ...)
//! are rejected, and `ttbr0_el2`/`vttbr_el2` are accepted under `+v8r` because `el2vmsa`
//! is always on; `.org` is not supported; an `.if` condition that depends on an address
//! (not on `.set` values) is an error, where LLVM folds some of those; a `.space`/`.skip`
//! size that names a label defined later is accepted only when it is a plain distance: every
//! statement between the labels (or between `.` and the label) must have a size that does not
//! depend on its address, namely instructions, data directives, `.skip`/`.space`/`.zero`/`.fill`
//! with absolute sizes, labels, or another such `.skip` that is itself resolvable (so
//! `.skip (e - s)` with `s` and `e` after it, and chains of them, work).  Alignments, `.ltorg`,
//! sizes computed from `.` or labels, a `.skip` inside its own span (`s: nop; .skip (e - s);
//! e:`) and a span that crosses into another section are rejected, where LLVM evaluates
//! them against stale offsets and emits whatever that gives; a label difference as the shift
//! amount of `ext` or `scvtf` is rejected (LLVM encodes garbage); in macros, `.irp r, 1 2 3`
//! (white-space separated values), `.macro m a="x y"` (a quoted default with a space),
//! `.arch armv8-r`, a forward count in `.fill` and `sve-aes`/`sve-sha3`/`sve-sm4` implying
//! the NEON crypto features are not handled; `generic` accepts `ttbr0_el2`/`vttbr_el2`
//! without `+el2vmsa` (it is always on); some newer instructions
//! are not implemented: FP8 and LUT NEON forms, FPRCVT, LSE128 (`swpp`, ...), RCPC3, LSUI,
//! LSFE, THE (`rcw*`), D128 (`mrrs`, `msrr`, `sysp`), CMPBR, GCS, `tchange` and `hinte`;
//! and an alignment
//! (`.balignw`, `.balignl`, `.p2alignw`, `.p2alignl`, or any alignment with a
//! fill value) whose padding is not a whole number of fill units is an error.
//! LLVM lays such padding out in full but emits only the whole units, which
//! shifts all following bytes and breaks its own relocations.  Padding that
//! is a whole number of units, and NOP-filled code, match LLVM.

mod asm;
mod encode;
mod features;
mod lexer;
mod parser;
mod pre;
mod sysregs;

pub use features::Features;

use crate::{AsmConfig, AsmError, AsmOutput};

/// AArch64 target details: the enabled architecture features.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AArch64Target {
    /// Enabled features.
    pub features: Features,
}

impl Default for AArch64Target {
    fn default() -> Self {
        Self::new(Features::BASELINE)
    }
}

impl AArch64Target {
    /// A target with exactly the given features.
    pub fn new(features: Features) -> Self {
        Self { features }
    }

    /// Armv8.0-A with floating point and Advanced SIMD plus `extensions`
    /// (a comma-separated list such as `lse,crc`; `-name`/`noname` removes).
    pub fn with_extensions(extensions: &str) -> Result<Self, String> {
        Ok(Self::new(Features::BASELINE.apply_list(extensions)?))
    }

    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`aarch64`), `march` an architecture such as
    /// `armv8.2-a`, `cpu` a core name and `extensions` a feature list.
    pub fn from_cli(
        target: &str,
        march: Option<&str>,
        cpu: Option<&str>,
        extensions: Option<&str>,
    ) -> Result<Self, String> {
        if target != "aarch64" {
            return Err(format!(
                "unsupported target `{target}` (expected `aarch64`)"
            ));
        }
        let mut features = Features::BASELINE;
        if let Some(march) = march {
            features = Features::from_arch(march)?;
        }
        if let Some(cpu) = cpu {
            features = features.union(Features::from_cpu(cpu)?);
        }
        if let Some(ext) = extensions {
            features = features.apply_list(ext)?;
        }
        Ok(Self::new(features))
    }
}

/// Assemble AArch64 source code.
pub fn assemble(
    code: &str,
    target: AArch64Target,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    asm::assemble(code, target, config)
}

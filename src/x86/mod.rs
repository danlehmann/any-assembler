//! x86-64 backend.
//!
//! Assembles 64-bit x86 code written in either AT&T syntax (the default, as
//! in `llvm-mc` and GNU `as`) or Intel syntax (`.intel_syntax noprefix`,
//! switched back with `.att_syntax`).  Both syntaxes are parsed into one shared
//! representation (`ast`), and instructions are selected from a single table
//! (`table`) in the order LLVM's matcher prefers, so the bytes agree with
//! LLVM's integrated assembler: `imm8` versus `imm32` forms, the short
//! accumulator forms, `mov reg, reg` direction, `{vex}` two- versus
//! three-byte VEX prefixes and branch relaxation (`jmp`/`jcc` start short
//! and grow to the near form exactly where LLVM's relaxation does) are all
//! LLVM's choices.  `.align` in an executable section pads with LLVM's
//! multi-byte NOP sequences.
//!
//! Covered: the general-purpose integer instruction set (arithmetic, logic,
//! shifts, multiplication and division, moves of all kinds, conditional
//! moves/sets/jumps, stack and control flow, bit operations, string
//! instructions, atomics, system instructions), with prefixes (`lock`,
//! `rep`, `repne`, segment overrides, `data16`, `addr32`, `notrack`,
//! `xacquire`/`xrelease`).  Also covered: x87, MMX, SSE through SSE4.2, AES-NI,
//! PCLMULQDQ, SHA, AVX and AVX2 (including gathers), FMA3, F16C, BMI1/2,
//! LZCNT/POPCNT, ADX, RDRAND/RDSEED and the smaller system extensions
//! (see `X86Features`).  AVX-512 through the EVEX prefix is covered as well:
//! AVX512F, CD, BW, DQ, VL, IFMA, VBMI, VBMI2, VNNI, BITALG, VPOPCNTDQ, BF16,
//! FP16 and VP2INTERSECT, the EVEX forms of GFNI, VAES and VPCLMULQDQ, the
//! AVX-VNNI/AVX-IFMA VEX forms (`{vex}` spelling), `zmm0`-`zmm31` and
//! `xmm16`-`xmm31`/`ymm16`-`ymm31`, the opmask registers and instructions
//! (`kmov`, `kand`, `kshift`, ...), `{%k1}`/`{z}` masking, `{1toN}` embedded
//! broadcast, `{rn-sae}`-style embedded rounding and `{sae}`, compressed
//! `disp8*N` displacements, vector gathers/scatters, and the `{evex}`/`{vex}`
//! pseudo prefixes with LLVM's VEX-over-EVEX preference.  The AVX10.1 feature
//! name (`avx10.1`, `avx10.1-512`) enables the AVX-512 subfeatures it implies.
//! The EVEX table in `tableevex.rs` is generated from LLVM by `tools/x86_evex`.  Directives: sections, data and string directives,
//! `.align`/`.p2align`/`.balign`, `.space`/`.fill`/`.org`, `.equ`/`.set`,
//! `.rept`, `.global`, and `.intel_syntax`/`.att_syntax`.  The `cfi`, `type`,
//! `size` and similar metadata directives are accepted and ignored.
//!
//! Not covered, and rejected with an error: 16- and 32-bit modes
//! (`.code16`, `.code32`), 16-bit addressing, APX (`r16`-`r31`, EVEX-promoted
//! legacy instructions), AVX10.2, the Xeon Phi extensions (AVX512ER/PF,
//! 4FMAPS, 4VNNIW), AMX, MPX (`bnd`),
//! the `{load}`/`{store}` pseudo prefixes (LLVM rejects them in assembly
//! too), relocation specifiers such as `@PLT`, and references to undefined
//! symbols (the output has no relocations).
//!
//! Known differences from LLVM:
//!
//! * Symbols in other sections are resolved to absolute addresses from the
//!   configured section bases instead of emitting relocations.
//! * Some forms that LLVM rejects are accepted (an accepted superset; the
//!   bytes are the natural encoding): `movsxd` and `ud0` with operands, AT&T
//!   `insd`/`outsd`/`cmpsd` and `retf` spellings, Intel `xlat`/`lret`, Intel
//!   `jmp near ptr`, AT&T-only spellings such as `movsbl`, `fadds` and
//!   `cvtsi2sdl` in Intel syntax, `rep` after a segment prefix, `[2*rax*2]` and a numeric
//!   `jmp 0x1000` in Intel syntax.
//! * Some Intel operand forms that LLVM accepts are rejected: `fword ptr`
//!   operands, adjacent brackets (`[rbx][rax*2]`) and bit operators inside
//!   brackets (`[rax+3&1]`).
//! * Accepted by LLVM but rejected here with a clear error: the AVX10.2 instructions and the
//!   AVX10.2-only forms of `vmovd`/`vmovw` (register to register) and `vmpsadbw`, the
//!   x/y/z-suffixed register conversions (`vcvtpd2psx %xmm1, ...`), `.s` mnemonics,
//!   `$imm` rounding operands, BMM, VNNI-INT8/INT16, SHA512/SM3/SM4 and XOP.  Of the VEX
//!   AVX-NE-CONVERT instructions only `{vex} vcvtneps2bf16` is implemented.
//! * AVX-VNNI and AVX-IFMA instructions (`vpdpbusd`, `vpmadd52luq`, ...) always select
//!   EVEX unless `{vex}` is written, as LLVM does; the VEX forms need `avxvnni`/`avxifma`.
//! * `--cpu` gating makes this assembler stricter than `llc`, which does not
//!   reject instructions of extensions missing from `-mattr`.
//! * Duplicate prefixes are collapsed rather than repeated.  Prefix orders LLVM
//!   rejects (`rep data16 movsb`, `lock xacquire ...`) are accepted.
//! * `rex64` and the other raw REX prefixes are not supported.
//! * Branch relaxation follows LLVM's pass structure (earlier labels exact, later
//!   ones stale plus the growth so far), validated on tens of thousands of
//!   random programs; sizes that depend on later labels (`.fill (L2-L1)/64`) are
//!   evaluated against the layout so far and kept, as LLVM does.  Exotic
//!   programs may still relax differently.
//! * A `.skip`/`.fill` whose size depends on labels must give the same size
//!   against the final layout, or assembly fails (LLVM silently emits bytes
//!   that disagree with its labels).  Where both tools settle consistently but on
//!   different sizes (self-referential `.fill (L2-L1)/64`), results may differ.
//! * A label difference that does not fit a one-byte field (`cmpb $(L0-L5),%al`)
//!   is an error here; LLVM truncates it silently.
//! * Expressions are limited to 200 nesting levels and 5000 operators.

mod ast;
mod encode;
mod features;
mod layout;
mod parser;
mod regs;
mod table;
mod tabledata;
mod tableevex;
mod tableevexhand;
mod tablevec;
mod tablevex;

pub use features::X86Features;

use crate::{AsmConfig, AsmError, AsmOutput};

/// x86-64 target details: the enabled instruction-set extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct X86Target {
    features: X86Features,
}

impl Default for X86Target {
    /// Every instruction set this assembler supports is enabled.
    fn default() -> Self {
        Self::new(X86Features::ALL)
    }
}

impl X86Target {
    /// A target with exactly the given extensions enabled.
    pub fn new(features: X86Features) -> Self {
        Self { features }
    }

    /// The baseline LLVM `x86-64` CPU (x87, MMX, SSE and SSE2).
    pub fn baseline() -> Self {
        Self::new(X86Features::BASELINE)
    }

    /// The enabled extensions.
    pub fn features(&self) -> X86Features {
        self.features
    }

    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`x86_64`).
    ///
    /// `--cpu` names an LLVM CPU or level (`x86-64`, `x86-64-v2`, `x86-64-v3`,
    /// `x86-64-v4`, `haswell`, `nehalem`, `skylake-avx512`, `max`).
    /// `--extensions` is a comma-separated list of LLVM `-mattr` feature names
    /// (`+avx2,-fma`; a bare name enables).  Without `--cpu`, every extension
    /// is enabled by default (`max`); `--cpu x86-64 --extensions +avx2`
    /// matches `llc -mattr=+avx2`.  `--march` is not supported.
    pub fn from_cli(
        target: &str,
        march: Option<&str>,
        cpu: Option<&str>,
        extensions: Option<&str>,
    ) -> Result<Self, String> {
        if target != "x86_64" {
            return Err(format!(
                "unsupported x86 target `{target}` (expected `x86_64`)"
            ));
        }
        if march.is_some() {
            return Err("--march is not supported for `x86_64`".to_string());
        }
        let mut features = match cpu {
            Some(cpu) => X86Features::for_cpu(&cpu.to_ascii_lowercase())
                .ok_or_else(|| format!("unknown x86 CPU `{cpu}`"))?,
            None => X86Features::ALL,
        };
        if let Some(list) = extensions {
            features = features.apply_list(list)?;
        }
        Ok(Self::new(features))
    }
}

/// Assemble x86-64 source code.
pub fn assemble(code: &str, target: X86Target, config: &AsmConfig) -> Result<AsmOutput, AsmError> {
    let statements = parser::parse(code)?;
    layout::assemble(&statements, target.features, config)
}

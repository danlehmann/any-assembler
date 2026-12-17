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
//! The EVEX table in `tableevex.rs` is generated from LLVM by `tools/x86_evex`.
//!
//! Also covered, each gated by its `llc` feature name: AVX10.2 (the generated EVEX table
//! `tableavx102.rs`, built by `EVEX_AVX102=1 tools/x86_evex/avx102.py`: BF16 arithmetic, min/max,
//! saturating conversions, FP8 conversions, `vmovrs*`, `vcomxs*`, the EVEX VNNI-INT8/INT16 forms
//! and the register-to-register `vmovd`/`vmovw`), AVX-VNNI-INT8/INT16, AVX-NE-CONVERT, SHA512,
//! SM3, SM4, AMX (tile, int8, bf16, fp16, complex, fp8 and the AMX-AVX512 row moves, with the
//! SIB-only tile memory operand), TBM, LWP, XOP and FMA4 (0x8F-prefixed encodings), SSE4a, CET
//! (`incssp`, `rdssp`, ...), VMX and SVM, user MSR access, `rdmsrlist`/`wrmsrlist`, FRED, UINTR,
//! Key Locker, SGX, WAITPKG, PTWRITE, PREFETCHI, HRESET, MOVRS, `lkgs`, TDX/SEAM, SNP
//! (`pvalidate`, `rmpupdate`, ...) and a few AMD/VIA extras (`clzero`, `mwaitx`, `rdpru`, PadLock).
//! The hand-written part of that is `tablesys.rs`.  The pseudo prefixes `{rex}`, `{rex2}`,
//! `{vex}`, `{vex3}`, `{evex}`, `{disp8}`, `{disp32}`, the raw `rex64` prefix and prefix-only
//! lines are supported.
//!
//! APX (Advanced Performance Extensions) is covered as LLVM 23 assembles it: the extended
//! general registers `r16`-`r31` (and their `d`/`w`/`b` forms) in every legacy instruction that
//! has a REX2 form (prefix `0xD5`, opcode maps 0 and 0F), in the VEX instructions that have an
//! EVEX promotion (BMI1/BMI2, `kmov`, `cmp<cc>xadd`) and in the base and index registers of
//! AVX-512 memory operands (`EVEX.B4`/`X4`); the EVEX-promoted legacy instructions of map 4
//! (`{evex}` spelling, `{nf}` no-flags forms, three-operand NDD forms such as
//! `add %r16, %r17, %r18`, `movbe`/`crc32`/`adcx`/`adox`/`invpcid` and friends); `push2`,
//! `pop2`, `pushp`, `popp`; `ccmp<cc>`/`ctest<cc>` with `{dfv=...}`; `cfcmov<cc>`; `setzu<cc>`
//! and `imulzu`; `jmpabs`; and the `{rex2}`, `{evex}`, `{nf}` pseudo prefixes.  The map-4
//! table in `tableapx.rs` is generated from LLVM by `tools/x86_apx`.  The features `egpr`,
//! `ndd`, `nf`, `ppx`, `push2pop2`, `ccmp`, `cf`, `zu`, `jmpabs` (and the `apxf` group) gate
//! the corresponding forms.  The base instructions `invept`, `invvpid`, `movdir64b`, `enqcmd`,
//! `movdiri`, `wrss`/`wruss`, the RAO-INT `aadd`/`aand`/`aor`/`axor` and `cmp<cc>xadd` are
//! implemented so that their promotions exist.  Directives: sections, data and string directives,
//! `.align`/`.p2align`/`.balign`, `.space`/`.fill`/`.org`, `.equ`/`.set`,
//! `.rept`, `.global`, and `.intel_syntax`/`.att_syntax`.  The `cfi`, `type`,
//! `size` and similar metadata directives are accepted and ignored.
//!
//! Not covered, and rejected with an error: 16- and 32-bit modes
//! (`.code16`, `.code32`), 16-bit addressing, the Xeon Phi extensions (AVX512ER/PF,
//! 4FMAPS, 4VNNIW), AMX-MOVRS and AMX-TRANSPOSE (LLVM rejects them as well), MPX (`bnd`),
//! the `{load}`/`{store}` pseudo prefixes (LLVM rejects them in assembly
//! too), relocation specifiers such as `@PLT`, and references to undefined
//! symbols (the output has no relocations).
//!
//! Known differences from LLVM:
//!
//! * Symbols in other sections are resolved to absolute addresses from the
//!   configured section bases instead of emitting relocations.
//! * Some forms that LLVM rejects are accepted (an accepted superset; the
//!   bytes are the natural encoding): `rep` after a segment prefix and `[2*rax*2]`.
//!   (AT&T-only spellings such as `movsbl`, `fadds` and `cvtsi2sdl` are rejected in Intel
//!   syntax, and `movsxd`, `insd`, `retf` ... in AT&T syntax, as LLVM does.)
//! * LLVM encodes `call`/`jmp` with a non-qword `ptr` size (`call byte ptr [rax]`) as the far
//!   forms (`ff 18`); these are rejected here.
//! * Some Intel operand forms that LLVM accepts are rejected: `fword ptr`
//!   operands, adjacent brackets (`[rbx][rax*2]`) and bit operators inside
//!   brackets (`[rax+3&1]`).
//! * Accepted by LLVM but rejected here: `vpermil2ps`/`vpermil2pd` (XOP-era is4 plus a 4-bit
//!   immediate), the `$1` / trailing `1` spelling of an embedded-rounding operand of a few
//!   AVX10.2 conversions (`vcvtph2ibs $1, %zmm1, %zmm1`), `.s`, `.d8` and `.d32` mnemonic suffixes, BMM, a vector register
//!   as the index of a tile memory operand and the other AVX10.2 spellings LLVM only accepts for
//!   historical reasons.  LLVM rejects `{rn-sae}` on 256-bit operands even with AVX10.2-512, and
//!   so does this assembler; `{sae}` on the 256-bit `vcvttpd2dqs`, `vcvttpd2qqs`, `vcvttps2qqs`
//!   and their `u` variants is accepted (and encoded with EVEX.U clear) as LLVM does.  LLVM also
//!   reads a lone `{rn-sae}` on `vgetmantbf16`, `vreducebf16`, `vrndscalebf16`, `vminmax*` and
//!   `vcmpbf16` as an implicit `$0` immediate; that is rejected here.
//! * `{evex}` on the APX-promoted MSR-immediate (`rdmsr $1, %rax`, `urdmsr`) and AMX
//!   (`tileloadd`, `ldtilecfg`) instructions, and `{rex}` together with an extended register
//!   (`{rex} movl %r16d, %eax`, which LLVM encodes with REX2), are rejected here.
//! * AVX-VNNI and AVX-IFMA instructions (`vpdpbusd`, `vpmadd52luq`, ...) always select
//!   EVEX unless `{vex}` is written, as LLVM does; the VEX forms need `avxvnni`/`avxifma`.
//! * `--cpu` gating makes this assembler stricter than `llc`, which does not
//!   reject instructions of extensions missing from `-mattr`.  This includes APX: `llc`
//!   accepts extended registers, `{nf}`, `push2` and so on without any `-mattr`, while here
//!   they need `egpr`, `nf`, `push2pop2`, ... (all of them are on with `--cpu max`).
//! * `jmpabs` takes a constant only (LLVM emits a relocation for a
//!   symbol).  LLVM accepts a vector register as the index of an ordinary (non-VSIB) memory
//!   operand and encodes its number as a general index register (`vaddps (%rax,%xmm1), ...`
//!   is `(%rax,%rcx)`); that is rejected here.
//! * APX coverage holes, all rejected with an error although LLVM accepts them:
//!   `rex64 jmpabs`; the EVEX-promoted `movbe` with two register operands; extended registers in the memory
//!   operands of AMX tile instructions and `movrs`; `saveprevssp`; `lar`/`lsl` with a 16-bit
//!   or wider extended register; and
//!   `$imm` as a rounding-control operand.  The `--cpu` tables list only the features each CPU
//!   is known to have; the newest ones (AVX10.2, AMX-FP8, ...) are only on with `--cpu max` or
//!   an explicit `--extensions`.
//! * `{rex}` and the raw `rex64` prefix are supported; LLVM's other raw REX spellings are not.
//! * LLVM accepts `{evex} test %ah, %al`, `{evex} testb $1, %ah` and `{evex} cmpb $1, %bh`
//!   but encodes `ah`/`bh` as `spl`/`bpl` (the EVEX form cannot name a high-byte register);
//!   this assembler rejects them, as it does every other EVEX form with a high-byte register.
//! * Prefixes follow LLVM's model: `data16`, `addr32`, `rex64`, segment prefixes and
//!   `xacquire`/`xrelease` are instructions of their own (written order, repeats kept, a pseudo
//!   prefix written before one belongs to it), while `lock`, `rep`, `repne` and `notrack` are
//!   flags emitted in LLVM's fixed order (repeats collapse) and must come last.  Sampled
//!   orderings are in `tests/x86_gaps/prefix_*`.  A line of several prefixes without an
//!   instruction assembles to their bytes in order, except that combinations with `lock`/`rep*`
//!   among them (`rep data16`, which LLVM accepts) are rejected.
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
//! * The character literal `'\\0'` is 0 here; LLVM gives 0x30 (a bug in LLVM).
//! * Expressions are limited to 200 nesting levels and 5000 operators.

mod ast;
mod encode;
mod features;
mod layout;
mod parser;
mod regs;
mod table;
mod tableapx;
mod tableavx102;
mod tabledata;
mod tableevex;
mod tableevexhand;
mod tablesys;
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

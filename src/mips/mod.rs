//! A self-contained MIPS backend (MIPS32/MIPS64, big and little endian).
//!
//! # Covered
//!
//! * The integer instruction set of MIPS I through MIPS V and MIPS32/MIPS64
//!   releases 1, 2, 3, 5 and 6 (release 6 removals and replacements are gated
//!   per revision), loads/stores, branches and jumps with delay slots,
//!   branch-likely forms (pre-R6), R6 compact branches and PC-relative
//!   instructions (`addiupc`, `lwpc`, `auipc`, ...), `ext`/`ins`/`dext*`/`dins*`.
//! * The FPU: single, double and paired-single, `$fcc` condition codes,
//!   FR=0/FR=1 register models (`.set fp=...`), R6 `cmp.cond.fmt`/`sel`/`min`/`max`.
//! * COP0/system instructions (`mfc0`, `mtc0`, `eret`, `wait`, `tlb*`, `cache`,
//!   `sync`, ...).
//! * LLVM's assembler macros, expanded the way LLVM expands them: `li`/`dli`,
//!   `la`/`dla`, `move`, `neg`, `not`, `abs`, `mul`/`mulo`/`div`/`rem` families,
//!   `ulw`/`usw`/`ulh`/`ush`, `seq`/`sne`/`sge`/`sgt`/..., `bgt`/`bge`/`blt`/`ble`
//!   (including immediates, `$zero` and branch-likely forms), `beqz`/`bnez`,
//!   `rol`/`ror`/`drol`/`dror`, `dmulo`/`dmulou`, loads/stores with large or symbolic offsets, `ld`/`sd` on
//!   32-bit GPR CPUs, `li.s`/`li.d` for values that need no literal pool.
//! * `%hi`/`%lo`/`%higher`/`%highest` with addends and carries.
//! * Directives: sections, `.byte`/`.half`/`.word`/`.dword`/`.float`/`.double`,
//!   strings, `.align`/`.p2align`/`.balign` (with fill and maximum skip),
//!   `.space`/`.fill`, `.equ`/`.set` (each use sees the definition in effect,
//!   a forward reference sees the first), `.rept`/`.endr`, `.set`
//!   reorder/noreorder/at/noat/macro/nomacro/push/pop/arch, `.global`, `.org`
//!   (a constant offset or an expression over labels defined before it, with a fill byte;
//!   moving backwards is an error).
//!
//! In `.set reorder` mode (the default) every branch and jump gets a `nop` delay
//! slot; on release 6 a conditional compact branch followed by another control
//! transfer (or the end of the input) gets the `nop` LLVM inserts for the
//! forbidden slot.
//!
//! # Extensions
//!
//! The application-specific extensions are enabled like in LLVM: `--extensions` takes
//! a comma-separated list (`dsp`, `dspr2`, `dspr3`, `msa`, `mt`, `virt`, `eva`, `crc`,
//! `ginv`, `micromips`; `fp64` selects 64-bit FPU registers, which MSA needs), and
//! `.set dsp`, `.set dspr2`, `.set msa`, `.set mt`, `.set virt`, `.set crc`, `.set ginv`
//! and `.set micromips` (and their `no` forms) switch them in the source.  Extensions
//! survive `.set mipsN` and are reset by `.set mips0`.  Like LLVM, DSP r3 and EVA cannot be
//! enabled by `.set`, and the DSP ASE does not exist on release 6.
//!
//! * Cavium Octeon (cnMIPS): `--cpu octeon` and `octeon+` (MIPS64 release 2 plus `baddu`,
//!   `bbit0`/`bbit1`/`bbit032`/`bbit132`, `cins`/`cins32`, `exts`/`exts32`, `dmul`, `pop`/`dpop`,
//!   `seq`/`seqi`/`sne`/`snei`, `v3mulu`/`vmm0`/`vmulu`, `mtm0`-`mtm2`/`mtp0`-`mtp2`, and with
//!   Octeon+ `saa`/`saad`); `--extensions cnmips` and `cnmipsp` add them to any revision, like
//!   `-mattr=+cnmips`.  `.set arch=octeon` and `arch=octeon+` select them in the source, and
//!   a `.set mipsN` drops them, as in LLVM.  `seq`/`sne` take registers only (LLVM rejects the
//!   macro forms with a constant on these CPUs); the two-operand shortcuts (`pop $4`,
//!   `seqi $4, 5`, `cins $4, 3, 4`) and positions 32..63 of `cins`/`exts`/`bbit0`/`bbit1`
//!   (which select the `32` opcodes) are supported.  `saa` with an offset adds it to the base
//!   in `$at` first.
//! * `.set nooddspreg` (and `--extensions nooddspreg`, `.set oddspreg` to undo it): 32-bit FP
//!   operands (`add.s`, `mtc1`, `lwc1`, ...) in odd registers are errors, also in microMIPS;
//!   64-bit class operands (`dmtc1`, `mthc1`, `cvt.l.*` results, `bc1eqz`) are not.
//! * DSP, DSP r2 and r3 (r3 adds no instructions in LLVM), MT, the virtualization ASE
//!   (`hypcall`, ...; release 5 and later), EVA, MSA (all `w0`-`w31` forms, element
//!   suffixes, memory and immediate forms), the release 6 CRC and global-invalidate
//!   (GINV) ASEs.  The tables are generated from LLVM (`tools/mips_fixtures/learn`).
//! * microMIPS (`micromips`, `.set micromips`, `.set nomicromips`) on the 32-bit
//!   targets for releases 1 to 6: 32- and 16-bit encodings, the implicit 16-bit forms LLVM
//!   picks (`move`, `lw`/`sw` through `$sp`, `lw` through `$gp`, `jalr rs`, `b` with a
//!   constant), delay slots filled with 16- or 32-bit `nop`s as LLVM does, halfword branch
//!   and jump targets, labels that carry the ISA mode bit, and `jal` turned into `jalx`
//!   when it crosses ISA modes.  LLVM has no 64-bit microMIPS, so it is an error there.
//!   `ext`/`ins`, `lwp`/`swp`, `lwm32`/`swm32`/`lwm16`/`swm16` (and their `lwm`/`swm`
//!   spelling, which shortens like in LLVM) with register lists such as `$16, $17, $ra`
//!   or `$16-$23, $30, $ra`, `movep`, `lwxs`, `prefx`, the release 6 compact branches and
//!   PC-relative loads
//!   (`lwpc`, `lapc`, `addiupc`, `lsa`, ...) and the DSP, MT, virtualization, EVA, CRC
//!   and GINV extensions inside microMIPS code are covered; like in LLVM, `mips32` with
//!   microMIPS also accepts the release 2 instructions.  The MT and MSA extensions have no
//!   microMIPS encoding here: LLVM assembles them with the base-ISA words, which decode as
//!   other instructions, so they are errors in microMIPS code.
//!
//! # Not supported (rejected with an error)
//!
//! MIPS16: LLVM's integrated assembler cannot assemble it either (`.set mips16` is
//! accepted but `addiu` and the other MIPS16 instructions are errors even with
//! `+mips16`), so there is nothing to compare against; `.set mips16` and the `mips16`
//! extension are rejected.  Also: `.set eva`/`.set dspr3` and other directive names LLVM
//! rejects; the soft-float `.set softfloat`; the microMIPS `lwp`/`swp` of a symbol;
//! GOT/PIC/TLS relocations (`%got`, `%call16`, `.cpload`, `.cprestore`, `.option pic2`,
//! `.gpword`, ...), because the output is linked bytes rather than an object; the N32 ABI;
//! `.comm`/`.lcomm`, `.pushsection`/`.previous`, `.symver`/`.weakref`, `.octa`,
//! `.uleb128`/`.sleb128` and the `.p2alignw`/`.balignw` family.
//!
//! # Known differences from LLVM
//!
//! * Warnings are not produced.
//! * Where LLVM emits bytes that its own disassembler (or the architecture) reads as another
//!   instruction, this assembler emits the correct encoding or reports an error, and the
//!   fixtures list the line with a byte-checked reason (`tools/mips_fixtures/reasons.py`,
//!   `selfdis.py`).  The cases: release 6 microMIPS `beqc`/`bnec` with the registers in the
//!   wrong order (LLVM yields `bovc`/`bnvc`; the operands are sorted); compact-branch labels
//!   and constants counted in words or rounded (the offsets count halfwords here, as the
//!   architecture says); microMIPS `jalr.hb`/`jr.hb` (the POOL32A `jalr.hb` word is used;
//!   LLVM emits the base word); release 6 microMIPS `bal`/`nal`, `lwxs` on release 6,
//!   `dmfc2`/`dmtc2`/`dmfc0`/`dmtc0` on 32-bit CPUs, MT and MSA in microMIPS (errors);
//!   `lw` through `$gp` with a negative offset (the 32-bit form); `lwm16`/`swm16` with an
//!   offset that is not a multiple of 4; `sll16`/`srl16` with a shift outside 1..8; the
//!   microMIPS `lwl`/`lwr`/`swl`/`swr`, EVA `lbe`/`lbue` and `rddsp` operands that LLVM
//!   truncates, and `sdbbp` codes above 1023; release 6 microMIPS `add` with a constant
//!   (expanded through a temporary); constants beyond 32 bits that LLVM wraps.
//! * Linker-resolved fixups are applied directly: a branch or jump whose target
//!   is out of range or in another 256 MiB region is an error.
//! * Where LLVM silently emits garbage (a zero immediate for `li $4, symbol`, a
//!   truncated offset for `lwl`/`pref` with an out-of-range constant, `ext` with
//!   `pos + size` above 32, `ldpc` with a misaligned target, `ulw`/`ush` with a
//!   symbol operand), this assembler reports an error.  `li $4, <label
//!   difference>` is evaluated instead of encoded as zero.
//! * Instructions at an address that is not a multiple of 4 (2 in microMIPS) are an error.
//! * EVA and MSA loads and stores with a symbolic (`%lo`) offset: LLVM patches a 16-bit
//!   relocation into the 9- or 10-bit field and emits garbage; an error here.
//! * microMIPS release 6: LLVM assembles several release 2 macros (`add` with an
//!   immediate, `beqz`, `bgt`, `abs`, ...) with release 2 words that mean other
//!   instructions in release 6 (`addi` is `aui`), and expands `li`/`la`/`seq`/`sne` and
//!   logical operations with large immediates with base-ISA `lui` words; those are errors
//!   or use the correct release 6 expansion here.  A little-endian `jalx label` is broken
//!   by lld (the target lands in the wrong halfword); the correct halfwords are written here.
//! * microMIPS `beqz16`/`bnez16` with a label: LLVM applies the fixup to the following
//!   halfword and leaves the branch with offset 0; the correct branch is encoded here.
//! * Coprocessor, FPU-control and hardware registers must be written `$N` (as in LLVM):
//!   `mfc0 $4, $at` and `rdhwr $4, 29` are errors.
//! * `rol`/`ror` before MIPS32 (which LLVM drops) and `la`/`lw` of a symbol with
//!   the R6 9-bit `ll`/`sc` forms are errors.
//! * Floating-point constants for `li.s`/`li.d` that LLVM puts in a literal
//!   pool are errors.  `li.s $f2, -1.0` is encoded as -1.0 (LLVM yields -4.0).
//! * On N64, a load into `$zero` through a symbol uses `$at` as temporary where
//!   LLVM uses `$zero`.
//! * LLVM accepts the unsupported-branch-likely pseudo-instructions `beqzl` and
//!   `bnezl` on release 6; they are rejected here.
//! * `slt`/`sltu` with a constant that does not fit 16 bits and a destination
//!   different from the source: LLVM computes `imm < source` (a miscompile);
//!   this is an error here.
//! * `dsub`/`dsubu` with a constant that does not fit 16 bits: LLVM truncates
//!   the immediate (a miscompile); an error here.  `daddu`/`dadd` with such a
//!   constant are errors in both.
//! * `lw $4, 0x7fff8000($5)` and the like on 64-bit targets: LLVM forms the
//!   address with a sign-extending `lui` and reaches 0xffffffff7fff8000; the
//!   correct address is formed here.  `lw rt, big(rt)` on 64-bit targets:
//!   LLVM clobbers the base while forming the address; `$at` is used here.
//! * `li.s`/`li.d $f2, -0.0` give +0.0 in LLVM; the sign is kept here.
//! * `li.s`/`li.d` constants that LLVM places in a literal pool (negative
//!   integer operands such as `li.d $f2, -1`, and values that are not exact
//!   in single precision) are errors.  Non-negative integers are converted
//!   to the float first, like LLVM.
//! * With 32-bit FP registers (FR=0), `add.d $f1, ...` and other doubles in an
//!   odd register are errors; LLVM warns and silently encodes the even
//!   register.
//! * `ld`/`sd` macros on 32-bit GPR CPUs whose second offset does not fit:
//!   LLVM emits nothing; an error here.
//! * Out-of-range immediates: LLVM accepts and wraps or rejects them in a way
//!   that differs per macro (values from -2^32 up to 2^33 for `add`, `and`,
//!   `rem`, ...; only 32-bit signed or unsigned for `sge`, `div`, branches).
//!   The same ranges are used here for the forms that were checked against
//!   LLVM; a few unsigned comparisons with negative constants below -2^31 are
//!   errors where LLVM wraps the value.
//! * `.set fp=32` and `fp=xx` on N64, the vendor CPU `r5900`, and CPU names LLVM does
//!   not know are rejected.
//! * `add`/`sub`/`dadd`/`dsub` with a constant that does not fit 16 bits and `$zero` as
//!   destination: LLVM uses `$zero` as the temporary, so the constant is lost and the
//!   overflow trap tests nothing (on microMIPS release 6 it assembles base-ISA
//!   words that decode as `lh`); `$at` is used here, so the trap is kept (with `.set noat`
//!   that is an error, where LLVM accepts and loses the constant).  Signed `mulo`/`dmulo` into `$zero` is an
//!   error here (LLVM compares the high word with `$zero` and traps wrongly).
//! * `sub rd, rs, -2147483648`: LLVM adds 0x80000000, which tests the opposite overflow
//!   condition (and is not a sign-extended operand on 64-bit CPUs); `sub` with the constant
//!   in a register is used here for every destination.
//! * `lwc3`/`swc3` exist on MIPS I and II and `ldc3`/`sdc3` on MIPS II only.  From MIPS III on
//!   LLVM assembles them to the words of `pref`, an unused opcode, `ld` and `sd`; they are
//!   errors there.  `lwc2`/`swc2`/`ldc2`/`sdc2` are errors on cnMIPS, where LLVM emits the
//!   words of `bbit0`/`bbit1`/`bbit032`/`bbit132`.
//! * `trunc.w.s|d fd, fs, rt` on MIPS I (an expansion through the FCSR) with `$zero` or
//!   `$at` as the scratch register `rt`: LLVM destroys the saved FCSR; an error here.
//! * `rdhwr rt, rd, sel` in microMIPS release 2: LLVM drops a non-zero selector silently, so
//!   only selector 0 is accepted (release 6 encodes the selector, and so does this
//!   assembler).  The unusual microMIPS `dmfc2`/`dmtc2` and the `.set softfloat` forms are not
//!   supported.
//! * `.org` with a label defined later in the file is an error (LLVM accepts it), and so is a
//!   label of another section (LLVM subtracts its offset in its own section).
//!   `rdhwr` with a selector above 7 and `dsubi` with a constant outside 16 bits (LLVM
//!   truncates) are errors; `saa`/`saad` with a symbolic offset are errors.
//! * `.module` after code, `.set gp=...`, an unterminated `.cfi_startproc` and `.ent`/`.end`
//!   mismatches are accepted here although LLVM rejects them.
//! * Operands that LLVM accepts although they alias another instruction are
//!   rejected: `beqzc`/`bnezc`/`bgezc`/`blezc`/`bgtzc`/`bltzc` and the `*alc`
//!   forms (`beqzalc`, `bnezalc`, `blezalc`, `bgezalc`, `bgtzalc`, `bltzalc`) on `$zero`.
//! * Operands that LLVM silently truncates are errors here instead: the offsets of
//!   microMIPS `ll`/`sc`/`pref`/`cache` and `lwm32`/`swm32` beyond 12 bits (LLVM keeps
//!   the low 12 bits of the offset, or of the part left after a `lui` expansion),
//!   `bovc`/`bnvc` and `beqzc`/`bnezc` constant targets beyond the 16- and 21-bit fields,
//!   `jic`/`jialc` offsets outside -0x8000..0xffff, misaligned `bovc` constants and
//!   `ldpc` of a label that is not 8-byte aligned (LLVM floors the offset).
//! * `li $5, foo-bar` with a forward label: LLVM encodes zero without relocation (the
//!   difference is never evaluated, even when both labels are known); here a difference of
//!   labels that are already defined is folded and a forward one is an error.
//! * `li.s $4, -1` with a general register: LLVM reinterprets the 64 bits of the
//!   integer as a double and narrows it; the same is done here for integers from -2^62.
//! * `s.d` of a symbol on MIPS I (LLVM emits nothing) and the unusual `dmfc0`/`dmtc0`
//!   forms on MIPS I that LLVM accepts are not supported.
//! * `sgeu`/`sgtu`/`sleu` with a negative constant are rejected on 32-bit CPUs
//!   (as LLVM does); `lwc1`-style instructions take only 16-bit offsets or
//!   symbols.

mod ase;
mod ase_micro;
mod asm;
mod ast;
mod insn;
mod macros;
mod matcher;
mod micro;
mod micro16;
mod parser;

use crate::target::{Endian, Xlen};
use crate::{AsmConfig, AsmError, AsmOutput};

pub use ast::FpMode;

/// The MIPS instruction-set revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MipsArch {
    Mips1,
    Mips2,
    Mips3,
    Mips4,
    Mips5,
    Mips32,
    Mips32r2,
    Mips32r3,
    Mips32r5,
    Mips32r6,
    Mips64,
    Mips64r2,
    Mips64r3,
    Mips64r5,
    Mips64r6,
}

impl MipsArch {
    /// Parse an LLVM `-mcpu` style revision name (`mips32r2`, `mips64`, ...)
    /// or one of LLVM's named CPUs that matches a revision (`p5600`, `i6400`).
    /// The Octeon CPUs are [`MipsExt::for_cpu`] (they are MIPS64 release 2 with
    /// extra instructions); the vendor CPU `r5900` is not supported.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "mips1" => Self::Mips1,
            "mips2" => Self::Mips2,
            "mips3" => Self::Mips3,
            "mips4" => Self::Mips4,
            "mips5" => Self::Mips5,
            "mips32" | "generic" => Self::Mips32,
            "mips32r2" => Self::Mips32r2,
            "mips32r3" => Self::Mips32r3,
            "mips32r5" | "p5600" => Self::Mips32r5,
            "mips32r6" => Self::Mips32r6,
            "mips64" => Self::Mips64,
            "mips64r2" => Self::Mips64r2,
            "mips64r3" => Self::Mips64r3,
            "mips64r5" => Self::Mips64r5,
            "mips64r6" | "i6400" | "i6500" => Self::Mips64r6,
            _ => return None,
        })
    }

    /// Whether the revision has 64-bit general registers (MIPS III and up).
    pub fn is_64bit(self) -> bool {
        matches!(self, Self::Mips3 | Self::Mips4 | Self::Mips5) || self >= Self::Mips64
    }

    /// MIPS32/MIPS64 (any release).
    pub fn is_mips32_family(self) -> bool {
        self >= Self::Mips32
    }

    /// Release 2 or later (excluding nothing: includes R6).
    pub fn has_r2(self) -> bool {
        matches!(
            self,
            Self::Mips32r2
                | Self::Mips32r3
                | Self::Mips32r5
                | Self::Mips32r6
                | Self::Mips64r2
                | Self::Mips64r3
                | Self::Mips64r5
                | Self::Mips64r6
        )
    }

    pub fn is_r6(self) -> bool {
        matches!(self, Self::Mips32r6 | Self::Mips64r6)
    }

    /// Default floating-point register model: 32 bit registers in pairs,
    /// except 64-bit revisions and R6, which have 64-bit registers.
    fn default_fp(self) -> FpMode {
        if self.is_64bit() || self.is_r6() {
            FpMode::Fp64
        } else {
            FpMode::Fp32
        }
    }
}

/// Application-specific extensions (and microMIPS) enabled for the target or by `.set`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MipsExt(u16);

impl MipsExt {
    /// No extension.
    pub const NONE: Self = Self(0);
    /// The DSP ASE (revision 1).
    pub const DSP: Self = Self(1);
    /// The DSP ASE revision 2 (implies [`Self::DSP`]).
    pub const DSPR2: Self = Self(2);
    /// The DSP ASE revision 3 (only through the command line).
    pub const DSPR3: Self = Self(4);
    /// The SIMD architecture (MSA).
    pub const MSA: Self = Self(8);
    /// The multi-threading ASE.
    pub const MT: Self = Self(16);
    /// The virtualization ASE (needs release 5 or later).
    pub const VIRT: Self = Self(32);
    /// Enhanced virtual addressing (only through the command line).
    pub const EVA: Self = Self(64);
    /// microMIPS encodings (32-bit targets only).
    pub const MICROMIPS: Self = Self(128);
    /// The release 6 CRC ASE.
    pub const CRC: Self = Self(256);
    /// The release 6 global-invalidate ASE.
    pub const GINV: Self = Self(512);
    /// Cavium Octeon (cnMIPS) instructions (`baddu`, `bbit0`, `cins`, `pop`, ...).
    pub const CNMIPS: Self = Self(1024);
    /// The Octeon+ additions to cnMIPS (`saa`, `saad`); implies [`Self::CNMIPS`].
    pub const CNMIPSP: Self = Self(2048);
    /// `nooddspreg`: single-precision instructions may not use odd-numbered FP registers.
    pub const NOODDSPREG: Self = Self(4096);

    /// The extensions that LLVM's vendor CPU `name` adds to its base revision (`octeon`,
    /// `octeon+`, both MIPS64 release 2).
    pub fn for_cpu(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "octeon" => Some(Self::CNMIPS),
            "octeon+" => Some(Self::CNMIPS.with(Self::CNMIPSP)),
            _ => None,
        }
    }

    /// Whether every extension in `other` is enabled.
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// The union of both sets.
    pub fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// `self` without the extensions in `other`.
    pub fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether no extension is enabled.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Parse a comma-separated list such as `dsp,dspr2,msa` (an optional `+` before
    /// each name is accepted).  `dspr2` and `dspr3` imply the earlier DSP revisions.
    pub fn parse_list(list: &str) -> Result<Self, String> {
        let mut ext = Self::NONE;
        for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            ext = ext.with(match name.trim_start_matches('+') {
                "dsp" => Self::DSP,
                "dspr2" => Self::DSP.with(Self::DSPR2),
                "dspr3" => Self::DSP.with(Self::DSPR2).with(Self::DSPR3),
                "msa" => Self::MSA,
                "mt" => Self::MT,
                "virt" => Self::VIRT,
                "eva" => Self::EVA,
                "micromips" => Self::MICROMIPS,
                "crc" => Self::CRC,
                "ginv" => Self::GINV,
                "cnmips" => Self::CNMIPS,
                "cnmipsp" => Self::CNMIPS.with(Self::CNMIPSP),
                "nooddspreg" => Self::NOODDSPREG,
                "fp64" | "mips3d" => Self::NONE,
                other => return Err(format!("unknown MIPS extension `{other}`")),
            });
        }
        Ok(ext)
    }
}

/// MIPS target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct MipsTarget {
    /// Address width: `X32` is the O32 ABI, `X64` is N64.
    pub xlen: Xlen,
    pub endian: Endian,
    /// Instruction-set revision.
    pub arch: MipsArch,
    /// Floating-point register model.
    pub fp: FpMode,
    /// Enabled extensions.
    pub ext: MipsExt,
}

impl Default for MipsTarget {
    fn default() -> Self {
        Self::new(Xlen::X32, Endian::Big)
    }
}

impl MipsTarget {
    /// A target with LLVM's driver defaults: MIPS32 release 2 for 32-bit
    /// and MIPS64 release 2 for 64-bit.
    pub fn new(xlen: Xlen, endian: Endian) -> Self {
        let arch = match xlen {
            Xlen::X32 => MipsArch::Mips32r2,
            Xlen::X64 => MipsArch::Mips64r2,
        };
        Self::with_arch(xlen, endian, arch)
    }

    /// A target with an explicit revision.
    pub fn with_arch(xlen: Xlen, endian: Endian, arch: MipsArch) -> Self {
        Self {
            xlen,
            endian,
            arch,
            fp: arch.default_fp(),
            ext: MipsExt::NONE,
        }
    }

    /// The same target with the extensions `ext` enabled.
    pub fn with_ext(mut self, ext: MipsExt) -> Self {
        self.ext = ext;
        self
    }

    /// Build a target from the command-line options: `target` is the
    /// `--target` name (`mips`, `mipsel`, `mips64` or `mips64el`); `--march` and
    /// `--cpu` name the revision (`mips32r2`, `mips64r6`, ...).
    pub fn from_cli(
        target: &str,
        march: Option<&str>,
        cpu: Option<&str>,
        extensions: Option<&str>,
    ) -> Result<Self, String> {
        let (xlen, endian) = match target {
            "mips" => (Xlen::X32, Endian::Big),
            "mipsel" => (Xlen::X32, Endian::Little),
            "mips64" => (Xlen::X64, Endian::Big),
            "mips64el" => (Xlen::X64, Endian::Little),
            _ => return Err(format!("unknown MIPS target `{target}`")),
        };
        let name = match (march, cpu) {
            (Some(a), Some(b)) if a != b => {
                return Err("--march and --cpu name different MIPS revisions".to_string());
            }
            (Some(name), _) | (None, Some(name)) => Some(name),
            (None, None) => None,
        };
        let mut target = match name {
            None => Self::new(xlen, endian),
            Some(name) if MipsExt::for_cpu(name).is_some() => {
                Self::with_arch(xlen, endian, MipsArch::Mips64r2)
                    .with_ext(MipsExt::for_cpu(name).unwrap_or(MipsExt::NONE))
            }
            Some(name) => {
                let arch = MipsArch::parse(name).ok_or_else(|| {
                    format!(
                        "unknown MIPS revision `{name}` (expected mips1..mips5, mips32[rN], \
                         mips64[rN])"
                    )
                })?;
                Self::with_arch(xlen, endian, arch)
            }
        };
        if let Some(list) = extensions {
            target.ext = target.ext.with(MipsExt::parse_list(list)?);
            if list
                .split(',')
                .any(|n| n.trim().trim_start_matches('+') == "fp64")
            {
                target.fp = FpMode::Fp64;
            }
        }
        target.validate()?;
        Ok(target)
    }

    fn validate(&self) -> Result<(), String> {
        if self.arch.is_r6() && self.ext.contains(MipsExt::DSP) {
            return Err("MIPS32r6 is not compatible with the DSP ASE".to_string());
        }
        if self.ext.contains(MipsExt::MSA) && self.fp != FpMode::Fp64 {
            return Err(
                "MSA requires a 64-bit FPU register file (FR=1 mode); add the `fp64` extension"
                    .to_string(),
            );
        }
        if self.ext.contains(MipsExt::MICROMIPS) && self.xlen == Xlen::X64 {
            return Err("microMIPS 64-bit is not supported".to_string());
        }
        if self.xlen == Xlen::X64 && !self.arch.is_64bit() {
            return Err(
                "the 64-bit (N64) ABI needs a 64-bit revision such as mips64r2".to_string(),
            );
        }
        Ok(())
    }
}

/// Assemble MIPS source code.
pub fn assemble(code: &str, target: MipsTarget, config: &AsmConfig) -> Result<AsmOutput, AsmError> {
    target
        .validate()
        .map_err(|message| AsmError::new(0, message))?;
    let statements = parser::parse(code, target.xlen == Xlen::X64)?;
    asm::assemble(&statements, target, config)
}

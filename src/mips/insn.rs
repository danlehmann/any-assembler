//! The table of encodable instructions.
//!
//! Each entry is a mnemonic, an operand format, a base encoding and the ISA
//! revisions it exists in.  Format letters, one per comma-separated operand:
//!
//! * `v`: a general register in both the rd and rt fields (`clz`, `clo`).
//! * `z`: the register `$zero`, which has no field.
//! * `d` `s` `t`: general registers in the rd, rs and rt fields.
//! * `D` `S` `T` `R`: FPRs in the fd, fs, ft and fr fields; `y`: a register
//!   (GPR or FPR syntax) in the fs field (`cfc1`/`ctc1`).
//! * `i`: 16-bit immediate in -32768..=65535 (`addiu`, `lui`); `j`: signed
//!   16-bit; `u`: unsigned 16-bit.
//! * `m`: memory operand `offset(base)` with a 16-bit offset; `n`: 9-bit
//!   offset (R6).
//! * `b`: 16-bit branch offset; `B`: 26-bit jump target; `a`: 21-bit R6
//!   branch; `A`: 26-bit R6 branch; `l`: 19-bit PC-relative word offset
//!   (R6); `L`: 18-bit PC-relative doubleword offset; `x`: aluipc/auipc 16-bit.
//! * `<`: shift amount 0..31; `>`: shift amount 32..63 stored minus 32.
//! * `c`: 20-bit code in bits 25:6; `q`: 10-bit trap code in bits 15:6;
//!   `Q`: 10-bit code in bits 25:16 (R6 trap form).
//! * `e`: coprocessor select 0..7; `h`: hardware register number in rd.
//! * `f`: condition-code register in bits 20:18; `g`: in bits 10:8.
//! * `p`: 5-bit immediate in bits 10:6 (hint, `sync`); `o`: 5-bit in 20:16
//!   (`cache`/`pref` operation).
//! * `X`: indexed operand `index(base)` in rt and rs (indexed FP loads/stores).
//! * `k`: 2-bit scale minus one in 7:6 (R6 `lsa`).

use std::collections::HashMap;
use std::sync::OnceLock;

use super::ast::FpMode;
use super::{MipsArch, MipsExt};

pub const M2: u32 = 1;
pub const M3: u32 = 2;
pub const M4: u32 = 4;
pub const M32: u32 = 8;
pub const M64: u32 = 16;
pub const R2: u32 = 32;
pub const R6: u32 = 64;
pub const NOR6: u32 = 128;
pub const IDX: u32 = 256;
/// Floating-point <-> 64-bit integer conversions: 64-bit ISAs and release 2.
pub const FPL: u32 = 512;
/// MIPS III and later, including MIPS32/MIPS64.
pub const GE3: u32 = 1024;
/// Paired-single instructions need 64-bit floating-point registers.
pub const PS: u32 = 4096;
/// Needs 64-bit floating-point registers (`.l` conversions to or from FP).
pub const F64: u32 = 8192;
/// `recip`/`rsqrt`: like `IDX`, but release 6 keeps them.
pub const RCP: u32 = 16384;
/// Release 5 and later.
pub const R5: u32 = 32768;
/// Unaligned indexed FP accesses: not on MIPS IV/V.
pub const LUX: u32 = 2048;
/// The DSP ASE.
pub const DSP: u32 = 1 << 16;
/// The DSP ASE revision 2.
pub const DSPR2: u32 = 1 << 17;
/// The DSP ASE revision 3.
pub const DSPR3: u32 = 1 << 18;
/// The MSA (SIMD) ASE.
pub const MSA: u32 = 1 << 19;
/// The multi-threading ASE.
pub const MT: u32 = 1 << 20;
/// The virtualization ASE (release 5 or later).
pub const VIRT: u32 = 1 << 21;
/// Enhanced virtual addressing.
pub const EVA: u32 = 1 << 22;
/// The release 6 CRC ASE.
pub const CRC: u32 = 1 << 23;
/// The release 6 global-invalidate ASE.
pub const GINV: u32 = 1 << 24;
/// Only outside microMIPS mode.
pub const NOMM: u32 = 1 << 25;
/// Only with 32-bit floating-point registers.
pub const NOFP64: u32 = 1 << 26;
/// Release 2 or later, even where microMIPS lends `mips32` the release 2 instructions.
pub const R2S: u32 = 1 << 27;
/// Cavium Octeon (cnMIPS) instructions.
pub const OCTEON: u32 = 1 << 28;
/// Octeon+ instructions.
pub const OCTEONP: u32 = 1 << 29;
/// Only before MIPS III: the coprocessor 3 opcodes became `pref`, `ld` and `sd` there.
pub const LT3: u32 = 1 << 30;
/// Not on cnMIPS, which reuses the coprocessor 2 load and store opcodes for `bbit*`.
pub const NOCN: u32 = 1 << 31;

#[derive(Debug, Clone)]
pub struct Insn {
    pub fmt: String,
    pub word: u32,
    pub caps: u32,
    /// Size in bytes: 4, or 2 for the 16-bit microMIPS instructions.
    pub size: u8,
}

/// Whether an instruction with `caps` exists on `arch`.
pub fn allowed(arch: MipsArch, fp: FpMode, ext: MipsExt, caps: u32) -> bool {
    use MipsArch::*;
    let micro = ext.contains(MipsExt::MICROMIPS);
    let idx = matches!(arch, Mips4 | Mips5 | Mips32r2 | Mips32r3 | Mips32r5)
        || arch >= Mips64
        || (micro && arch == Mips32);
    let checks = [
        (M2, arch != Mips1),
        (M3, arch.is_64bit()),
        (M4, arch >= Mips4),
        (M32, arch.is_mips32_family()),
        (M64, arch >= Mips64),
        // LLVM enables the release 2 instructions in microMIPS even for `mips32`.
        (R2, arch.has_r2() || (micro && arch == Mips32)),
        (R2S, arch.has_r2()),
        (R6, arch.is_r6()),
        (NOR6, !arch.is_r6()),
        (FPL, arch.is_64bit() || arch.has_r2()),
        (PS, fp == FpMode::Fp64 && arch.has_r2()),
        (F64, fp == FpMode::Fp64),
        (GE3, arch >= Mips3),
        (LUX, !matches!(arch, Mips4 | Mips5)),
        (IDX, !arch.is_r6() && idx),
        (RCP, idx || arch.is_r6()),
        (R5, matches!(arch, Mips32r5 | Mips64r5) || arch.is_r6()),
        (DSP, ext.contains(MipsExt::DSP)),
        (DSPR2, ext.contains(MipsExt::DSPR2)),
        (DSPR3, ext.contains(MipsExt::DSPR3)),
        // LLVM encodes MSA and MT instructions in microMIPS code with the base-ISA words,
        // which decode as other instructions; neither extension has a microMIPS encoding here.
        (MSA, ext.contains(MipsExt::MSA) && !micro),
        (MT, ext.contains(MipsExt::MT) && !micro),
        (
            VIRT,
            ext.contains(MipsExt::VIRT) && (matches!(arch, Mips32r5 | Mips64r5) || arch.is_r6()),
        ),
        (EVA, ext.contains(MipsExt::EVA)),
        (CRC, ext.contains(MipsExt::CRC) && arch.is_r6()),
        (GINV, ext.contains(MipsExt::GINV) && arch.is_r6()),
        (NOMM, !ext.contains(MipsExt::MICROMIPS)),
        (NOFP64, fp != FpMode::Fp64),
        (OCTEON, ext.contains(MipsExt::CNMIPS)),
        (LT3, arch < Mips3),
        (NOCN, !ext.contains(MipsExt::CNMIPS)),
        (OCTEONP, ext.contains(MipsExt::CNMIPSP)),
    ];
    checks.iter().all(|(cap, ok)| caps & cap == 0 || *ok)
}

pub type Table = HashMap<String, Vec<Insn>>;

pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(build)
}

/// The microMIPS table (32- and 16-bit encodings).
pub fn micro_table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Table::new();
        // The 16-bit forms come first: some are aliases of 32-bit mnemonics (`move`,
        // `lw rt, off($sp)`, ...) that apply only when the operands fit.
        // LLVM assembles MSA in microMIPS mode with the ordinary words.
        let msa = super::ase::NAMED
            .iter()
            .filter(|(n, _)| *n == "MSA")
            .map(|(_, t)| *t);
        let ase = super::ase_micro::TABLES.iter().copied().chain(msa);
        let tables = [(2u8, super::micro16::MICRO16), (4, super::micro::MICRO)]
            .into_iter()
            .chain(ase.map(|t| (4, t)));
        for (size, text) in tables {
            for line in text.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.is_empty() {
                    continue;
                }
                assert_eq!(
                    parts.len(),
                    4,
                    "malformed line in the microMIPS table: `{line}`"
                );
                let word = u32::from_str_radix(parts[2], 16).expect("bad table encoding");
                let fmt = if parts[1] == "-" { "" } else { parts[1] };
                table.entry(parts[0].to_string()).or_default().push(Insn {
                    fmt: fmt.to_string(),
                    word,
                    caps: parse_caps(parts[3]),
                    size,
                });
            }
        }
        table
    })
}

/// The table for the current ISA mode.
pub fn table_for(micro: bool) -> &'static Table {
    if micro { micro_table() } else { table() }
}

fn parse_caps(spec: &str) -> u32 {
    let mut caps = 0;
    for part in spec.split('+') {
        if let Some(n) = part.strip_prefix('#') {
            caps |= n.parse::<u32>().expect("bad numeric caps");
            continue;
        }
        caps |= match part {
            "-" => 0,
            "2" => M2,
            "3" => M3,
            "4" => M4,
            "32" => M32,
            "64" => M64,
            "r2" => R2,
            "r6" => R6,
            "!6" => NOR6,
            "x" => IDX,
            "l" => FPL,
            "ge3" => GE3,
            "lux" => LUX,
            "ps" => PS,
            "f64" => F64,
            "rcp" => RCP,
            "r5" => R5,
            "dsp" => DSP,
            "dspr2" => DSPR2,
            "dspr3" => DSPR3,
            "msa" => MSA,
            "mt" => MT,
            "virt" => VIRT,
            "eva" => EVA,
            "crc" => CRC,
            "ginv" => GINV,
            "nomm" => NOMM,
            "nofp64" => NOFP64,
            "r2s" => R2S,
            "octeon" => OCTEON,
            "octeonp" => OCTEONP,
            "lt3" => LT3,
            "nocn" => NOCN,
            other => panic!("bad capability `{other}` in the MIPS table"),
        };
    }
    caps
}

// name, format, encoding, capabilities
const INTEGER: &str = "
sll d,t,< 00000000 -
srl d,t,< 00000002 -
sra d,t,< 00000003 -
sllv d,t,s 00000004 -
srlv d,t,s 00000006 -
srav d,t,s 00000007 -
jr s 00000008 !6
jalr s 0000f809 !6
jalr d,s 00000009 !6
movz d,s,t 0000000a 4+!6
movn d,s,t 0000000b 4+!6
syscall - 0000000c -
syscall c 0000000c -
break - 0000000d -
break Q 0000000d -
break Q,q 0000000d -
sync - 0000000f 2
sync E 0000000f 2
sync p 0000000f 32
mfhi d 00000010 !6
mthi s 00000011 !6
mflo d 00000012 !6
mtlo s 00000013 !6
dsllv d,t,s 00000014 3
dsrlv d,t,s 00000016 3
dsrav d,t,s 00000017 3
mult s,t 00000018 !6
multu s,t 00000019 !6
div z,s,t 0000001a !6
divu z,s,t 0000001b !6
dmult s,t 0000001c 3+!6
dmultu s,t 0000001d 3+!6
ddiv z,s,t 0000001e 3+!6
ddivu z,s,t 0000001f 3+!6
add d,s,t 00000020 -
addu d,s,t 00000021 -
sub d,s,t 00000022 -
subu d,s,t 00000023 -
and d,s,t 00000024 -
or d,s,t 00000025 -
xor d,s,t 00000026 -
nor d,s,t 00000027 -
slt d,s,t 0000002a -
sltu d,s,t 0000002b -
dadd d,s,t 0000002c 3
daddu d,s,t 0000002d 3
dsub d,s,t 0000002e 3
dsubu d,s,t 0000002f 3
tge s,t 00000030 2
tge s,t,q 00000030 2
tgeu s,t 00000031 2
tgeu s,t,q 00000031 2
tlt s,t 00000032 2
tlt s,t,q 00000032 2
tltu s,t 00000033 2
tltu s,t,q 00000033 2
teq s,t 00000034 2
teq s,t,q 00000034 2
tne s,t 00000036 2
tne s,t,q 00000036 2
dsll d,t,< 00000038 3
dsrl d,t,< 0000003a 3
dsra d,t,< 0000003b 3
dsll32 d,t,< 0000003c 3
dsrl32 d,t,< 0000003e 3
dsra32 d,t,< 0000003f 3
rotr d,t,< 00200002 r2
rotrv d,t,s 00000046 r2
drotr d,t,< 0020003a r2+3
drotr32 d,t,< 0020003e r2+3
drotrv d,t,s 00000056 r2+3
movf d,s,f 00000001 4+!6
movt d,s,f 00010001 4+!6
jr.hb s 00000408 r2+!6
jr.hb s 00000408 64+!6
jalr.hb s 0000fc09 32+!6
jalr.hb d,s 00000409 32+!6
ssnop - 00000040 -
ehb - 000000c0 -
pause - 00000140 r2
bltz s,b 04000000 -
bgez s,b 04010000 -
bltzl s,b 04020000 2+!6
bgezl s,b 04030000 2+!6
tgei s,j 04080000 2+!6
tgeiu s,j 04090000 2+!6
tlti s,j 040a0000 2+!6
tltiu s,j 040b0000 2+!6
teqi s,j 040c0000 2+!6
tnei s,j 040e0000 2+!6
bltzal s,b 04100000 !6
bgezal s,b 04110000 !6
bltzall s,b 04120000 2+!6
bgezall s,b 04130000 2+!6
synci m 041f0000 r2
j B 08000000 -
jal B 0c000000 -
jalx B 74000000 32+!6
jalx B 74000000 64+!6
beq s,t,b 10000000 -
bne s,t,b 14000000 -
blez s,b 18000000 -
bgtz s,b 1c000000 -
addi t,s,i 20000000 !6
addiu t,s,i 24000000 -
slti t,s,j 28000000 -
sltiu t,s,j 2c000000 -
andi t,s,u 30000000 -
ori t,s,u 34000000 -
xori t,s,u 38000000 -
lui t,i 3c000000 -
beql s,t,b 50000000 2+!6
bnel s,t,b 54000000 2+!6
blezl s,b 58000000 2+!6
bgtzl s,b 5c000000 2+!6
daddi t,s,j 60000000 3+!6
daddiu t,s,j 64000000 3
ldl t,m 68000000 3+!6
ldr t,m 6c000000 3+!6
madd s,t 70000000 32+!6
maddu s,t 70000001 32+!6
mul d,s,t 70000002 32+!6
msub s,t 70000004 32+!6
msubu s,t 70000005 32+!6
clz v,s 70000020 32+!6
clo v,s 70000021 32+!6
dclz v,s 70000024 64+!6
dclo v,s 70000025 64+!6
sdbbp - 7000003f 32+!6
sdbbp c 7000003f 32+!6
wsbh d,t 7c0000a0 r2
seb d,t 7c000420 r2
seh d,t 7c000620 r2
dsbh d,t 7c0000a4 r2+3
dshd d,t 7c000164 r2+3
rdhwr t,h 7c00003b -
rdhwr t,h,@U6:3 7c00003b -
lb t,m 80000000 -
lh t,m 84000000 -
lwl t,m 88000000 !6
lw t,m 8c000000 -
lbu t,m 90000000 -
lhu t,m 94000000 -
lwr t,m 98000000 !6
lwu t,m 9c000000 3
sb t,m a0000000 -
sh t,m a4000000 -
swl t,m a8000000 !6
sw t,m ac000000 -
sdl t,m b0000000 3+!6
sdr t,m b4000000 3+!6
swr t,m b8000000 !6
cache o,m bc000000 ge3+!6
ll t,m c0000000 2+!6
lwc1 T,m c4000000 -
lwc2 K,m c8000000 !6+nocn
lwc3 K,m cc000000 lt3
pref o,m cc000000 ge3+!6
lld t,m d0000000 3+!6
ldc1 T,m d4000000 2
ldc2 K,m d8000000 2+!6+nocn
ldc3 K,m dc000000 2+lt3
ld t,m dc000000 3
sc t,m e0000000 2+!6
swc1 T,m e4000000 -
swc2 K,m e8000000 !6+nocn
swc3 K,m ec000000 lt3
scd t,m f0000000 3+!6
sdc1 T,m f4000000 2
sdc2 K,m f8000000 2+!6+nocn
sdc3 K,m fc000000 2+lt3
sd t,m fc000000 3
mfc0 t,C 40000000 -
mfc0 t,C,E 40000000 -
mfc0 t,C,e 40000000 32
mtc0 t,C 40800000 -
mtc0 t,C,E 40800000 -
mtc0 t,C,e 40800000 32
dmfc0 t,C 40200000 3
dmfc0 t,C,e 40200000 3
dmtc0 t,C 40a00000 3
dmtc0 t,C,e 40a00000 3
mfc2 t,C 48000000 -
mfc2 t,C,E 48000000 -
mfc2 t,C,e 48000000 32
mtc2 t,C 48800000 -
mtc2 t,C,E 48800000 -
mtc2 t,C,e 48800000 32
dmfc2 t,C 48200000 3
dmfc2 t,C,e 48200000 3
dmtc2 t,C 48a00000 3
dmtc2 t,C,e 48a00000 3
tlbr - 42000001 -
tlbwi - 42000002 -
tlbwr - 42000006 -
tlbp - 42000008 -
eret - 42000018 ge3
deret - 4200001f 32
wait - 42000020 ge3
di - 41606000 r2
di t 41606000 r2
ei - 41606020 r2
ei t 41606020 r2
mfc1 t,S 44000000 -
dmfc1 t,S 44200000 3
cfc1 t,y 44400000 -
mfhc1 t,S 44600000 r2
mtc1 t,S 44800000 -
dmtc1 t,S 44a00000 3
ctc1 t,y 44c00000 -
mthc1 t,S 44e00000 r2
bc1f b 45000000 !6
bc1f f,b 45000000 4+!6
bc1t b 45010000 !6
bc1t f,b 45010000 4+!6
bc1fl b 45020000 2+!6
bc1fl f,b 45020000 4+!6
bc1tl b 45030000 2+!6
bc1tl f,b 45030000 4+!6
lwxc1 D,X 4c000000 x
ldxc1 D,X 4c000001 x
luxc1 D,X 4c000005 x+lux
swxc1 S,X 4c000008 x
sdxc1 S,X 4c000009 x
suxc1 S,X 4c00000d x+lux
";

// R6-only instructions and R6 replacements of removed ones.
const R6_ONLY: &str = "
muh d,s,t 000000d8 r6
mulu d,s,t 00000099 r6
muhu d,s,t 000000d9 r6
mul d,s,t 00000098 r6
div d,s,t 0000009a r6
mod d,s,t 000000da r6
divu d,s,t 0000009b r6
modu d,s,t 000000db r6
dmul d,s,t 0000009c r6+3
dmuh d,s,t 000000dc r6+3
dmulu d,s,t 0000009d r6+3
dmuhu d,s,t 000000dd r6+3
ddiv d,s,t 0000009e r6+3
dmod d,s,t 000000de r6+3
ddivu d,s,t 0000009f r6+3
dmodu d,s,t 000000df r6+3
selnez d,s,t 00000037 r6
seleqz d,s,t 00000035 r6
clz d,s 00000050 r6
clo d,s 00000051 r6
dclz d,s 00000052 r6+3
dclo d,s 00000053 r6+3
jalr s 0000f809 r6
jalr d,s 00000009 r6
jr s 00000009 r6
lsa d,s,t,k 00000005 r6
dlsa d,s,t,k 00000015 r6+3
bitswap d,t 7c000020 r6
dbitswap d,t 7c000024 r6+3
align d,s,t,P 7c000220 r6
dalign d,s,t,N 7c000224 r6+3
aui t,s,i 3c000000 r6
daui t,s,u 74000000 r6+3
dahi s,Y,u 04060000 r6+3
dati s,Y,u 041e0000 r6+3
addiupc s,l ec000000 r6
lapc s,l ec000000 r6
lwpc s,l ec080000 r6
lwupc s,l ec100000 r6+3
ldpc s,L ec180000 r6+3
dvp t 41600024 r6
dvp - 41600024 r6
evp t 41600004 r6
evp - 41600004 r6
auipc s,i ec1e0000 r6
aluipc s,i ec1f0000 r6
bc A c8000000 r6
balc A e8000000 r6
beqzc W,a d8000000 r6
bnezc W,a f8000000 r6
jic t,i d8000000 r6
jialc t,i f8000000 r6
jrc t d8000000 r6
jalrc t f8000000 r6
blezalc Z,b 18000000 r6
bgezalc x,b 18000000 r6
bgtzalc Z,b 1c000000 r6
bltzalc x,b 1c000000 r6
blezc Z,b 58000000 r6
bgezc x,b 58000000 r6
bgtzc Z,b 5c000000 r6
bltzc x,b 5c000000 r6
beqzalc Z,b 20000000 r6
bnezalc Z,b 60000000 r6
bgec s,t,b 58000000 r6
bltc s,t,b 5c000000 r6
bgeuc s,t,b 18000000 r6
bltuc s,t,b 1c000000 r6
beqc s,t,b 20000000 r6
bnec s,t,b 60000000 r6
bovc s,t,b 20000000 r6
bnvc s,t,b 60000000 r6
bc1eqz T,b 45200000 r6
bc1nez T,b 45a00000 r6
bc2eqz t,b 49200000 r6
bc2nez t,b 49a00000 r6
ll t,n 7c000036 r6
sc t,n 7c000026 r6
lld t,n 7c000037 r6+3
scd t,n 7c000027 r6+3
cache o,n 7c000025 r6
pref o,n 7c000035 r6
sigrie - 04170000 r6
sdbbp - 0000000e r6
sdbbp c 0000000e r6
sigrie u 04170000 r6
eretnc - 42000058 r5
nal - 04100000 -
bal b 04110000 -
jr.hb s 00000409 r6
jalr.hb s 0000fc09 r6
jalr.hb d,s 00000409 r6
lwc2 K,M 49400000 r6
swc2 K,M 49600000 r6
ldc2 K,M 49c00000 r6
sdc2 K,M 49e00000 r6
";

const FORMATS: [(&str, u32); 5] = [("s", 16), ("d", 17), ("w", 20), ("l", 21), ("ps", 22)];

const CONDS: [&str; 16] = [
    "f", "un", "eq", "ueq", "olt", "ult", "ole", "ule", "sf", "ngle", "seq", "ngl", "lt", "nge",
    "le", "ngt",
];

const R6_CONDS: [&str; 16] = [
    "af", "un", "eq", "ueq", "lt", "ult", "le", "ule", "saf", "sun", "seq", "sueq", "slt", "sult",
    "sle", "sule",
];

fn fmt_of(name: &str) -> u32 {
    FORMATS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
        .unwrap_or(0)
}

fn build() -> Table {
    let mut table = Table::new();
    let mut add = |name: &str, fmt: &str, word: u32, caps: u32| {
        table.entry(name.to_string()).or_default().push(Insn {
            fmt: fmt.to_string(),
            word,
            caps,
            size: 4,
        });
    };
    for line in INTEGER
        .lines()
        .chain(R6_ONLY.lines())
        .chain(super::ase::TABLES.iter().flat_map(|t| t.lines()))
    {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        assert_eq!(
            parts.len(),
            4,
            "malformed line in the MIPS instruction table: `{line}`"
        );
        let word = u32::from_str_radix(parts[2], 16).expect("bad table encoding");
        let fmt = if parts[1] == "-" { "" } else { parts[1] };
        add(parts[0], fmt, word, parse_caps(parts[3]));
    }
    let cop1 = |fmt: &str, funct: u32| 0x4400_0000 | (fmt_of(fmt) << 21) | funct;
    // Arithmetic on single and double (and paired single with `ps`).
    for f in ["s", "d", "ps"] {
        let ps = if f == "ps" { IDX | PS } else { 0 };
        for (name, funct) in [("add", 0), ("sub", 1), ("mul", 2)] {
            add(&format!("{name}.{f}"), "D,S,T", cop1(f, funct), ps);
        }
        if f != "ps" {
            add(&format!("div.{f}"), "D,S,T", cop1(f, 3), 0);
            add(&format!("sqrt.{f}"), "D,S", cop1(f, 4), M2);
        }
        add(&format!("abs.{f}"), "D,S", cop1(f, 5), ps);
        add(&format!("mov.{f}"), "D,S", cop1(f, 6), ps);
        add(&format!("neg.{f}"), "D,S", cop1(f, 7), ps);
        add(&format!("movz.{f}"), "D,S,t", cop1(f, 0x12), M4 | NOR6 | ps);
        add(&format!("movn.{f}"), "D,S,t", cop1(f, 0x13), M4 | NOR6 | ps);
        add(&format!("movf.{f}"), "D,S,f", cop1(f, 0x11), M4 | NOR6 | ps);
        add(
            &format!("movt.{f}"),
            "D,S,f",
            cop1(f, 0x11) | 0x10000,
            M4 | NOR6 | ps,
        );
        for (i, cond) in CONDS.iter().enumerate() {
            let word = cop1(f, 0x30 + i as u32);
            add(&format!("c.{cond}.{f}"), "S,T", word, NOR6 | ps);
            add(&format!("c.{cond}.{f}"), "g,S,T", word, M4 | NOR6 | ps);
        }
    }
    for f in ["s", "d"] {
        add(&format!("round.l.{f}"), "D,S", cop1(f, 8), FPL | F64);
        add(&format!("trunc.l.{f}"), "D,S", cop1(f, 9), FPL | F64);
        add(&format!("ceil.l.{f}"), "D,S", cop1(f, 0xa), FPL | F64);
        add(&format!("floor.l.{f}"), "D,S", cop1(f, 0xb), FPL | F64);
        add(&format!("round.w.{f}"), "D,S", cop1(f, 0xc), M2);
        add(&format!("trunc.w.{f}"), "D,S", cop1(f, 0xd), M2);
        // LLVM accepts (and ignores) the scratch register of the MIPS I expansion.
        add(&format!("trunc.w.{f}"), "D,S,@x", cop1(f, 0xd), M2);
        add(&format!("ceil.w.{f}"), "D,S", cop1(f, 0xe), M2);
        add(&format!("floor.w.{f}"), "D,S", cop1(f, 0xf), M2);
        add(&format!("recip.{f}"), "D,S", cop1(f, 0x15), RCP);
        add(&format!("rsqrt.{f}"), "D,S", cop1(f, 0x16), RCP);
        add(&format!("cvt.w.{f}"), "D,S", cop1(f, 0x24), 0);
        add(&format!("cvt.l.{f}"), "D,S", cop1(f, 0x25), FPL);
    }
    for (f, fmt) in [("s", 16u32), ("d", 17)] {
        for (name, funct) in [
            ("sel", 0x10),
            ("seleqz", 0x14),
            ("selnez", 0x17),
            ("min", 0x1c),
            ("mina", 0x1d),
            ("max", 0x1e),
            ("maxa", 0x1f),
            ("maddf", 0x18),
            ("msubf", 0x19),
        ] {
            add(&format!("{name}.{f}"), "D,S,T", cop1(f, funct), R6);
        }
        add(&format!("rint.{f}"), "D,S", cop1(f, 0x1a), R6);
        add(&format!("class.{f}"), "D,S", cop1(f, 0x1b), R6);
        let cmp_fmt = fmt + 4;
        for (i, cond) in R6_CONDS.iter().enumerate() {
            let word = 0x4600_0000 | (cmp_fmt << 21) | i as u32;
            add(&format!("cmp.{cond}.{f}"), "D,S,T", word, R6);
        }
    }
    add("cvt.s.d", "D,S", cop1("d", 0x20), 0);
    add("cvt.s.w", "D,S", cop1("w", 0x20), 0);
    add("cvt.s.l", "D,S", cop1("l", 0x20), FPL | F64);
    add("cvt.d.s", "D,S", cop1("s", 0x21), 0);
    add("cvt.d.w", "D,S", cop1("w", 0x21), 0);
    add("cvt.d.l", "D,S", cop1("l", 0x21), FPL | F64);
    add("cvt.ps.s", "D,S,T", cop1("s", 0x26), IDX | PS);
    add("cvt.s.pl", "D,S", cop1("ps", 0x28), IDX | PS);
    add("cvt.s.pu", "D,S", cop1("ps", 0x20), IDX | PS);
    add("pll.ps", "D,S,T", cop1("ps", 0x2c), IDX | PS);
    add("plu.ps", "D,S,T", cop1("ps", 0x2d), IDX | PS);
    add("pul.ps", "D,S,T", cop1("ps", 0x2e), IDX | PS);
    add("puu.ps", "D,S,T", cop1("ps", 0x2f), IDX | PS);
    for (base, name) in [
        (0x20u32, "madd"),
        (0x28, "msub"),
        (0x30, "nmadd"),
        (0x38, "nmsub"),
    ] {
        add(&format!("{name}.s"), "D,R,S,T", 0x4c00_0000 | base, IDX);
        add(&format!("{name}.d"), "D,R,S,T", 0x4c00_0000 | base | 1, IDX);
        add(
            &format!("{name}.ps"),
            "D,R,S,T",
            0x4c00_0000 | base | 6,
            IDX | PS,
        );
    }
    table
}

#[cfg(test)]
mod tests {
    /// Write the table as `name fmt word caps` lines to the file named by `MIPS_DUMP_TABLE`
    /// (input of `tools/mips_fixtures/learn/gen_micro.py`); a no-op without the variable.
    #[test]
    fn dump_table() {
        let Ok(path) = std::env::var("MIPS_DUMP_TABLE") else {
            return;
        };
        let mut lines = Vec::new();
        for (name, entries) in super::table() {
            for e in entries {
                let fmt = if e.fmt.is_empty() { "-" } else { &e.fmt };
                lines.push(format!("{name} {fmt} {:08x} {}", e.word, e.caps));
            }
        }
        lines.sort();
        std::fs::write(path, lines.join("\n") + "\n").unwrap();
    }
}

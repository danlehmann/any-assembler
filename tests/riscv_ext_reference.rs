//! Differential tests for the scalar RISC-V extensions (bit manipulation,
//! scalar cryptography, Zicond, cache-block operations, compressed
//! extensions, hypervisor, ...) against LLVM's integrated assembler, driven
//! through `llc -mattr`.

mod common;

use any_assembler::{AsmConfig, Extensions, RiscVTarget, Xlen, assemble};
use common::{LlcTarget, llc_bytes};

/// A target under test: XLEN and the extensions as ISA-string names (single
/// letters such as `c` or multi-letter names such as `zba`).
#[derive(Clone, Copy)]
struct Case {
    xlen: u32,
    exts: &'static str,
}

impl Case {
    fn march(self) -> String {
        let mut letters = String::new();
        let mut names = Vec::new();
        for ext in self.exts.split(',').filter(|e| !e.is_empty()) {
            if ext.len() == 1 {
                letters.push_str(ext);
            } else {
                names.push(ext);
            }
        }
        let base = if letters.contains('e') {
            letters = letters.replace('e', "");
            "e"
        } else {
            "i"
        };
        let mut march = format!("rv{}{base}{letters}", self.xlen);
        for name in names {
            march.push('_');
            march.push_str(name);
        }
        march
    }

    fn llc(self) -> LlcTarget {
        let mattr: Vec<String> = self
            .exts
            .split(',')
            .filter(|e| !e.is_empty())
            .map(|e| match e {
                "zicfilp" | "zicfiss" => format!("+experimental-{e}"),
                _ => format!("+{e}"),
            })
            .collect();
        let mattr: &'static str = Box::leak(mattr.join(",").into_boxed_str());
        LlcTarget {
            triple: if self.xlen == 64 {
                "riscv64-unknown-elf"
            } else {
                "riscv32-unknown-elf"
            },
            cpu: None,
            mattr: Some(mattr),
            emulation: if self.xlen == 64 {
                "elf64lriscv"
            } else {
                "elf32lriscv"
            },
        }
    }

    fn target(self) -> RiscVTarget {
        RiscVTarget::from_march(&self.march())
            .unwrap_or_else(|e| panic!("bad march {}: {e}", self.march()))
    }
}

const fn rv32(exts: &'static str) -> Case {
    Case { xlen: 32, exts }
}

const fn rv64(exts: &'static str) -> Case {
    Case { xlen: 64, exts }
}

/// Assemble `source` with this crate and LLVM and compare the bytes.
fn check(case: Case, source: &str) {
    let expected = llc_bytes(source, &case.llc(), 0, &[]);
    let output = assemble(source, &AsmConfig::riscv(case.target()))
        .unwrap_or_else(|e| panic!("{} failed to assemble: {e}\n{source}", case.march()));
    assert_eq!(
        output.text_bytes(),
        expected,
        "mismatch for {}:\n{source}\nexpected: {expected:02x?}\nactual: {:02x?}",
        case.march(),
        output.text_bytes()
    );
}

/// Both sides must reject `source`; ours with a message containing `needle`.
fn check_error(case: Case, source: &str, needle: &str) {
    let llvm = std::panic::catch_unwind(|| llc_bytes(source, &case.llc(), 0, &[]));
    assert!(
        llvm.is_err(),
        "{}: LLVM unexpectedly accepts {source:?}",
        case.march()
    );
    match assemble(source, &AsmConfig::riscv(case.target())) {
        Ok(output) => panic!(
            "{}: expected error containing {needle:?} for {source:?}, got {:02x?}",
            case.march(),
            output.text_bytes()
        ),
        Err(error) => assert!(
            error.message.contains(needle),
            "{}: expected error containing {needle:?} for {source:?}, got: {error}",
            case.march()
        ),
    }
}

/// Register triples used to exercise operand fields.
const REGS: &[(&str, &str, &str)] = &[
    ("a0", "a1", "a2"),
    ("x31", "x1", "x17"),
    ("t0", "s11", "zero"),
    ("zero", "sp", "t6"),
    ("s1", "s0", "tp"),
];

/// One line per register triple for an instruction template where `{0}`,
/// `{1}` and `{2}` are replaced.
fn sweep(template: &str) -> String {
    REGS.iter()
        .map(|(a, b, c)| {
            template
                .replace("{0}", a)
                .replace("{1}", b)
                .replace("{2}", c)
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn sweep_all(templates: &[&str]) -> String {
    templates.iter().map(|t| sweep(t)).collect()
}

#[test]
fn zba_instructions() {
    let ops = [
        "sh1add {0}, {1}, {2}",
        "sh2add {0}, {1}, {2}",
        "sh3add {0}, {1}, {2}",
    ];
    check(rv32("zba"), &sweep_all(&ops));
    check(rv64("zba"), &sweep_all(&ops));
    let ops64 = [
        "add.uw {0}, {1}, {2}",
        "sh1add.uw {0}, {1}, {2}",
        "sh2add.uw {0}, {1}, {2}",
        "sh3add.uw {0}, {1}, {2}",
        "slli.uw {0}, {1}, 0",
        "slli.uw {0}, {1}, 63",
        "slli.uw {0}, {1}, 17",
        "zext.w {0}, {1}",
    ];
    check(rv64("zba"), &sweep_all(&ops64));
    check(rv64("b"), &sweep_all(&ops64));
}

const ZBB_COMMON: &[&str] = &[
    "andn {0}, {1}, {2}",
    "orn {0}, {1}, {2}",
    "xnor {0}, {1}, {2}",
    "clz {0}, {1}",
    "ctz {0}, {1}",
    "cpop {0}, {1}",
    "max {0}, {1}, {2}",
    "maxu {0}, {1}, {2}",
    "min {0}, {1}, {2}",
    "minu {0}, {1}, {2}",
    "sext.b {0}, {1}",
    "sext.h {0}, {1}",
    "zext.h {0}, {1}",
    "rol {0}, {1}, {2}",
    "ror {0}, {1}, {2}",
    "rori {0}, {1}, 0",
    "rori {0}, {1}, 31",
    "ror {0}, {1}, 9",
    "orc.b {0}, {1}",
    "rev8 {0}, {1}",
];

const ZBB_RV64: &[&str] = &[
    "clzw {0}, {1}",
    "ctzw {0}, {1}",
    "cpopw {0}, {1}",
    "rolw {0}, {1}, {2}",
    "rorw {0}, {1}, {2}",
    "roriw {0}, {1}, 31",
    "rorw {0}, {1}, 5",
    "rori {0}, {1}, 63",
];

#[test]
fn zbb_instructions() {
    check(rv32("zbb"), &sweep_all(ZBB_COMMON));
    check(rv64("zbb"), &sweep_all(ZBB_COMMON));
    check(rv64("zbb"), &sweep_all(ZBB_RV64));
    check(rv64("b"), &sweep_all(ZBB_RV64));
    check(rv32("b"), &sweep_all(ZBB_COMMON));
    // Zbb pseudo-instructions expand through the base ISA without it.
    check(
        rv64(""),
        "zext.h a0, a1\nsext.b a0, a1\nsext.h a0, a1\nzext.w a0, a1\n",
    );
    check(
        rv64("zba"),
        "zext.h a0, a1\nsext.b a0, a1\nsext.h a0, a1\nzext.w a0, a1\n",
    );
    check(
        rv64("zbkb"),
        "zext.h a0, a1\nsext.b a0, a1\nsext.h a0, a1\nzext.w a0, a1\n",
    );
    check(
        rv32("zbkb"),
        "zext.h a0, a1\nsext.b a0, a1\nsext.h a0, a1\n",
    );
    check(rv32(""), "zext.h a0, a1\nsext.b a0, a1\nsext.h a0, a1\n");
}

#[test]
fn zbs_instructions() {
    let common = [
        "bclr {0}, {1}, {2}",
        "bext {0}, {1}, {2}",
        "binv {0}, {1}, {2}",
        "bset {0}, {1}, {2}",
        "bclri {0}, {1}, 0",
        "bexti {0}, {1}, 31",
        "binvi {0}, {1}, 7",
        "bseti {0}, {1}, 19",
        "bset {0}, {1}, 3",
        "bclr {0}, {1}, 4",
        "binv {0}, {1}, 5",
        "bext {0}, {1}, 6",
    ];
    check(rv32("zbs"), &sweep_all(&common));
    check(rv64("zbs"), &sweep_all(&common));
    check(
        rv64("zbs"),
        "bseti a0, a1, 63\nbclri a0, a1, 32\nbexti a0, a1, 40\nbinvi a0, a1, 33\n",
    );
    check(rv64("b"), "bseti a0, a1, 63\nbclri a0, a1, 32\n");
}

#[test]
fn zbc_zbkc_zbkx_zbkb_instructions() {
    let clmul = ["clmul {0}, {1}, {2}", "clmulh {0}, {1}, {2}"];
    check(rv32("zbc"), &sweep_all(&clmul));
    check(rv64("zbc"), &sweep_all(&clmul));
    check(rv64("zbkc"), &sweep_all(&clmul));
    check(rv32("zbkc"), &sweep_all(&clmul));
    check(rv64("zbc"), &sweep("clmulr {0}, {1}, {2}"));
    check(rv32("zbc"), &sweep("clmulr {0}, {1}, {2}"));
    let xperm = ["xperm4 {0}, {1}, {2}", "xperm8 {0}, {1}, {2}"];
    check(rv32("zbkx"), &sweep_all(&xperm));
    check(rv64("zbkx"), &sweep_all(&xperm));
    let kb = [
        "pack {0}, {1}, {2}",
        "packh {0}, {1}, {2}",
        "brev8 {0}, {1}",
        "rev8 {0}, {1}",
        "rol {0}, {1}, {2}",
        "ror {0}, {1}, {2}",
        "rori {0}, {1}, 12",
        "andn {0}, {1}, {2}",
        "orn {0}, {1}, {2}",
        "xnor {0}, {1}, {2}",
        "zext.h {0}, {1}",
    ];
    check(rv32("zbkb"), &sweep_all(&kb));
    check(rv64("zbkb"), &sweep_all(&kb));
    check(
        rv32("zbkb"),
        &sweep_all(&["zip {0}, {1}", "unzip {0}, {1}"]),
    );
    check(
        rv64("zbkb"),
        &sweep_all(&[
            "packw {0}, {1}, {2}",
            "rolw {0}, {1}, {2}",
            "rorw {0}, {1}, {2}",
            "roriw {0}, {1}, 7",
        ]),
    );
}

#[test]
fn scalar_crypto_instructions() {
    check(
        rv32("zknd"),
        &sweep_all(&[
            "aes32dsi {0}, {1}, {2}, 0",
            "aes32dsmi {0}, {1}, {2}, 3",
            "aes32dsi {0}, {1}, {2}, 2",
        ]),
    );
    check(
        rv32("zkne"),
        &sweep_all(&["aes32esi {0}, {1}, {2}, 1", "aes32esmi {0}, {1}, {2}, 3"]),
    );
    check(
        rv64("zknd"),
        &sweep_all(&[
            "aes64ds {0}, {1}, {2}",
            "aes64dsm {0}, {1}, {2}",
            "aes64im {0}, {1}",
            "aes64ks1i {0}, {1}, 0",
            "aes64ks1i {0}, {1}, 10",
            "aes64ks2 {0}, {1}, {2}",
        ]),
    );
    check(
        rv64("zkne"),
        &sweep_all(&[
            "aes64es {0}, {1}, {2}",
            "aes64esm {0}, {1}, {2}",
            "aes64ks1i {0}, {1}, 5",
            "aes64ks2 {0}, {1}, {2}",
        ]),
    );
    let sha256 = [
        "sha256sig0 {0}, {1}",
        "sha256sig1 {0}, {1}",
        "sha256sum0 {0}, {1}",
        "sha256sum1 {0}, {1}",
    ];
    check(rv32("zknh"), &sweep_all(&sha256));
    check(rv64("zknh"), &sweep_all(&sha256));
    check(
        rv32("zknh"),
        &sweep_all(&[
            "sha512sig0h {0}, {1}, {2}",
            "sha512sig0l {0}, {1}, {2}",
            "sha512sig1h {0}, {1}, {2}",
            "sha512sig1l {0}, {1}, {2}",
            "sha512sum0r {0}, {1}, {2}",
            "sha512sum1r {0}, {1}, {2}",
        ]),
    );
    check(
        rv64("zknh"),
        &sweep_all(&[
            "sha512sig0 {0}, {1}",
            "sha512sig1 {0}, {1}",
            "sha512sum0 {0}, {1}",
            "sha512sum1 {0}, {1}",
        ]),
    );
    let sm = [
        "sm4ed {0}, {1}, {2}, 0",
        "sm4ks {0}, {1}, {2}, 3",
        "sm3p0 {0}, {1}",
        "sm3p1 {0}, {1}",
    ];
    check(rv32("zksed,zksh"), &sweep_all(&sm));
    check(rv64("zksed,zksh"), &sweep_all(&sm));
}

#[test]
fn crypto_umbrella_extensions_imply_their_parts() {
    let all = "aes64ds a0, a1, a2\naes64es a0, a1, a2\nsha256sig0 a0, a1\nsha512sum0 a0, a1\n\
               pack a0, a1, a2\nclmul a0, a1, a2\nxperm8 a0, a1, a2\n";
    check(rv64("zk"), all);
    check(rv64("zkn"), all);
    check(rv64("zkn,zkr,zkt"), all);
    let ks = "sm4ed a0, a1, a2, 1\nsm3p0 a0, a1\npack a0, a1, a2\nclmulh a0, a1, a2\nxperm4 a0, a1, a2\n";
    check(rv64("zks"), ks);
    check(rv32("zks"), ks);
    check(
        rv32("zk"),
        "aes32dsi a0, a1, a2, 0\nsha512sig0h a0, a1, a2\nzip a0, a1\n",
    );
    check(rv64("zkt"), "nop\n");
    check_error(rv64("zkn"), "sm4ed a0, a1, a2, 1\n", "Zksed");
    check_error(rv64("zks"), "aes64ds a0, a1, a2\n", "Zknd");
}

#[test]
fn zkr_seed_csr() {
    check(
        rv64("zkr"),
        "csrr a0, seed\ncsrrw a0, seed, a1\ncsrrs a0, 0x015, zero\n",
    );
    check(rv32("zk"), "csrrw a0, seed, a1\n");
}

#[test]
fn zicond_and_cache_block_operations() {
    check(
        rv64("zicond"),
        &sweep_all(&["czero.eqz {0}, {1}, {2}", "czero.nez {0}, {1}, {2}"]),
    );
    check(
        rv32("zicbom,zicboz"),
        "cbo.inval (a0)\ncbo.clean (a1)\ncbo.flush 0(t0)\ncbo.zero (s11)\n",
    );
    check(
        rv64("zicbop"),
        "prefetch.i 0(a0)\nprefetch.r 32(a1)\nprefetch.w -2048(a2)\nprefetch.r 2016(t6)\n\
         prefetch.w 64(x31)\n",
    );
    check_error(rv64("zicbom"), "cbo.zero (a0)\n", "Zicboz");
    check_error(rv64("zicbom"), "cbo.clean 4(a0)\n", "zero offset");
    check_error(rv64("zicbop"), "prefetch.r 16(a0)\n", "multiple of 32");
    check_error(rv64("zicbop"), "prefetch.r 2048(a0)\n", "multiple of 32");
}

#[test]
fn hints_and_wait_instructions() {
    check(rv64("zihintntl"), "ntl.p1\nntl.pall\nntl.s1\nntl.all\n");
    check(rv64("zihintpause"), "pause\n");
    check(rv64("zawrs"), "wrs.nto\nwrs.sto\n");
    check(rv64(""), "ntl.p1\nntl.all\n");
    check_error(rv64(""), "wrs.nto\n", "Zawrs");
}

#[test]
fn atomic_extensions() {
    check(
        rv64("zabha"),
        "amoswap.b a0, a1, (a2)\namoadd.h a0, a1, (a2)\namoxor.b.aq a0, a1, (a2)\n\
         amoand.h.rl a0, a1, (a2)\namoor.b.aqrl a0, a1, (a2)\namomin.h a0, a1, (a2)\n\
         amomax.b a0, a1, (a2)\namominu.h a0, a1, (a2)\namomaxu.b a0, a1, (a2)\n",
    );
    check(
        rv32("zacas"),
        "amocas.w a0, a1, (a2)\namocas.w.aq a0, a1, (a2)\namocas.w.rl a0, a1, (a2)\n\
         amocas.d a0, a2, (a4)\namocas.d.aqrl a2, a4, (a6)\namoadd.w a0, a1, (a2)\n",
    );
    check(
        rv64("zacas"),
        "amocas.w a0, a1, (a2)\namocas.d a0, a1, (a2)\namocas.q a0, a2, (a4)\n\
         amocas.q.aqrl a2, a4, (a6)\n",
    );
    check(
        rv64("zacas,zabha"),
        "amocas.b a0, a1, (a2)\namocas.h.aq a0, a1, (a2)\n",
    );
    check_error(rv64("zacas"), "amocas.b a0, a1, (a2)\n", "Zabha");
    check_error(rv64("zabha"), "amocas.w a0, a1, (a2)\n", "Zacas");
    check_error(rv64("zacas"), "amocas.q a1, a2, (a4)\n", "even");
    check_error(rv32("zacas"), "amocas.q a0, a2, (a4)\n", "RV64");
    check_error(rv64(""), "amoadd.b a0, a1, (a2)\n", "Zabha");
}

#[test]
fn zimop_and_zcmop() {
    let mut source = String::new();
    for n in [0, 1, 2, 3, 4, 7, 8, 15, 16, 17, 28, 31] {
        source.push_str(&format!("mop.r.{n} a0, a1\nmop.r.{n} t6, x1\n"));
    }
    for n in 0..8 {
        source.push_str(&format!("mop.rr.{n} a0, a1, a2\nmop.rr.{n} x31, x5, x17\n"));
    }
    check(rv64("zimop"), &source);
    check(rv32("zimop"), &source);
    check_error(rv64("zimop"), "mop.r.32 a0, a1\n", "MOP");
    check_error(rv64("zimop"), "mop.rr.8 a0, a1, a2\n", "MOP");
    check_error(rv64(""), "mop.r.0 a0, a1\n", "Zimop");
}

#[test]
fn zicfiss_and_zicfilp() {
    check(
        rv64("zicfiss"),
        "sspush x1\nsspush x5\nsspopchk x1\nsspopchk x5\nssrdp a0\nssrdp t6\n\
         ssamoswap.w a0, a1, (a2)\nssamoswap.d.aq a0, a1, (a2)\nssamoswap.d.aqrl a0, a1, (a2)\n",
    );
    check(
        rv32("zicfiss"),
        "sspush ra\nsspopchk t0\nssamoswap.w.rl a0, a1, (a2)\n",
    );
    check(
        rv64("zicfilp"),
        "lpad 0\nlpad 1\nlpad 0xfffff\nlpad 0x12345\n",
    );
    check(rv32("zicfilp"), "lpad 0\nlpad 0xfffff\n");
    check_error(rv64("zicfiss"), "sspush a0\n", "x1 or x5");
    check_error(rv64("zicfilp"), "lpad 0x100000\n", "0..=");
    check_error(rv32("zicfiss"), "ssamoswap.d a0, a1, (a2)\n", "RV64");
}

#[test]
fn hypervisor_and_svinval() {
    let h = "hlv.b a0, (a1)\nhlv.bu a0, (a1)\nhlv.h a0, (a1)\nhlv.hu a0, (a1)\nhlvx.hu a0, (a1)\n\
             hlv.w a0, (a1)\nhlvx.wu a0, (a1)\nhsv.b a0, (a1)\nhsv.h a0, (a1)\nhsv.w t6, (x31)\n\
             hlv.w a0, 0(a1)\nhfence.vvma\nhfence.vvma a0\nhfence.vvma a0, a1\nhfence.gvma\n\
             hfence.gvma a0, a1\nhfence.gvma x31, x1\n";
    check(rv32("h"), h);
    check(rv64("h"), h);
    check(
        rv64("h"),
        "hlv.wu a0, (a1)\nhlv.d a0, (a1)\nhsv.d a0, (a1)\n",
    );
    check_error(rv32("h"), "hlv.d a0, (a1)\n", "RV64");
    check_error(rv64("h"), "hlv.w a0, 4(a1)\n", "zero offset");
    check_error(rv64(""), "hlv.w a0, (a1)\n", "`H`");
    let inval = "sinval.vma a0, a1\nsinval.vma x31, x1\nsfence.w.inval\nsfence.inval.ir\n";
    check(rv64("svinval"), inval);
    check(
        rv32("svinval,h"),
        &format!("{inval}hinval.vvma a0, a1\nhinval.gvma a0, a1\n"),
    );
    check(rv64("svinval"), "hinval.vvma a0, a1\nhinval.gvma a0, a1\n");
    check_error(rv64("h"), "hinval.gvma a0, a1\n", "Svinval");
    check(rv64("smrnmi"), "mnret\n");
}

#[test]
fn zalasr_instructions() {
    let all = "lb.aq a0, (a1)\nlh.aq a0, (a1)\nlw.aq a0, (a1)\nlb.aqrl a0, (a1)\nlh.aqrl a0, (a1)\n\
               lw.aqrl a0, (a1)\nsb.rl a0, (a1)\nsh.rl a0, (a1)\nsw.rl a0, (a1)\nsb.aqrl a0, (a1)\n\
               sh.aqrl a0, (a1)\nsw.aqrl x31, (x17)\n";
    check(rv32("zalasr"), all);
    check(rv64("zalasr"), all);
    check(
        rv64("zalasr"),
        "ld.aq a0, (a1)\nld.aqrl a0, (a1)\nsd.rl a0, (a1)\nsd.aqrl a0, (a1)\n",
    );
    check_error(rv32("zalasr"), "ld.aq a0, (a1)\n", "RV64");
}

/// A small deterministic generator for the constant fuzz tests.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// A mix of random and structured 64-bit constants: shifted, masked,
/// repeated halves, near powers of two, rotated runs of ones.
fn li_constants(count: usize, seed: u64) -> Vec<i64> {
    let mut rng = Rng(seed);
    let mut out = vec![
        0,
        1,
        -1,
        0x800,
        0x7ff,
        -0x800,
        0x8000_0000,
        0xffff_ffff,
        0x1_0000_0000,
        0x7fff_ffff,
        i64::MIN,
        i64::MAX,
        0x1234_5678_9abc_def0,
    ];
    while out.len() < count {
        let a = rng.next();
        let b = rng.next();
        let value = match b % 17 {
            0 => a,
            1 => a >> ((b >> 8) % 64),
            2 => a << ((b >> 8) % 64),
            3 => a.rotate_left(32),
            4 => (a & 0xffff_ffff) * 0x1_0000_0001,
            5 => 1u64
                .wrapping_shl(((b >> 8) % 64) as u32)
                .wrapping_add((a % 5).wrapping_sub(2)),
            6 => (a & 0xfff) | (u64::MAX << ((b >> 8) % 64)),
            7 => (!0u64 >> ((b >> 8) % 64)).rotate_left(((b >> 16) % 64) as u32),
            8 => (a as i32 as i64 as u64) << ((b >> 8) % 33),
            9 => (a % 100_000) * [3u64, 5, 9, 0x1_0000_0000, 6, 10, 18][((b >> 8) % 7) as usize],
            10 => ((a as u32) as u64) << ((b >> 8) % 32),
            11 => ((a % 4096) << 12) | ((b >> 40) << 32 & 0xffff_0000_0000_0000),
            12 => a & 0x0000_ffff_ffff_0fff,
            // A random low half with a few bits set (or cleared) above it.
            13 => (a & 0xffff_ffff) | (1 << (32 + (b >> 8) % 32)) | (1 << (32 + (b >> 16) % 32)),
            14 => (a & 0xffff_ffff) | (1 << (32 + (b >> 8) % 32)),
            15 => (a & 0xffff_ffff) | (u64::MAX << 32) & !(1 << (32 + (b >> 8) % 32)),
            16 => (a % 0x2000) ^ (0x1000 | (b << 32)),
            _ => a ^ (1 << ((b >> 8) % 64)),
        };
        out.push(value as i64);
    }
    out
}

/// Compare `li` sequences for `constants` between this crate and LLVM,
/// reporting the first constants that differ.
fn check_li_constants(case: Case, constants: &[i64]) {
    let mut failures = Vec::new();
    for chunk in constants.chunks(250) {
        let mut source = String::new();
        for value in chunk {
            source.push_str(&format!("li a0, {value}\necall\n"));
        }
        let expected = llc_bytes(&source, &case.llc(), 0, &[]);
        let actual = assemble(&source, &AsmConfig::riscv(case.target()))
            .unwrap_or_else(|e| panic!("{e}"))
            .text_bytes()
            .to_vec();
        if expected == actual {
            continue;
        }
        let split = |bytes: &[u8]| -> Vec<Vec<u32>> {
            let mut groups = vec![Vec::new()];
            for word in bytes.chunks(4) {
                let word = u32::from_le_bytes(word.try_into().unwrap());
                if word == 0x73 {
                    groups.push(Vec::new());
                } else {
                    groups.last_mut().unwrap().push(word);
                }
            }
            groups
        };
        let (e, a) = (split(&expected), split(&actual));
        for (index, value) in chunk.iter().enumerate() {
            if e.get(index) != a.get(index) {
                failures.push(format!(
                    "li {value} ({value:#x}): expected {:x?}, got {:x?}",
                    e.get(index),
                    a.get(index)
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} constants differ for {}:\n{}",
        failures.len(),
        constants.len(),
        case.march(),
        failures[..failures.len().min(25)].join("\n")
    );
}

fn li_count() -> usize {
    std::env::var("LI_FUZZ_COUNT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1500)
}

#[test]
fn li_materialisation_with_bitmanip_extensions() {
    for exts in [
        "",
        "zba",
        "zbb",
        "zbs",
        "zba,zbb,zbs",
        "b",
        "zbkb",
        "zba,zbs",
        "zbb,zbs",
        "zba,zbb,zbs,zbkb",
        "zba,zbkb",
    ] {
        check_li_constants(rv64(exts), &li_constants(li_count(), 0x9e37_79b9_7f4a_7c15));
    }
    for exts in ["zba,zbb,zbs", "zbs"] {
        let small: Vec<i64> = li_constants(500, 7)
            .iter()
            .map(|v| *v as i32 as i64)
            .collect();
        check_li_constants(rv32(exts), &small);
    }
}

/// Constants with one or two bits set in each half, empty halves, and a few
/// bits cleared from or added to a run of ones: the cases where Zbs patches
/// single bits.
fn li_bit_pattern_constants() -> Vec<i64> {
    let mut out = vec![
        0x8000_0000_8000_0000u64 as i64,
        18_014_402_804_449_280,
        9_007_199_252_643_605,
        4_611_686_017_353_645_567,
    ];
    let bits = [0u32, 1, 11, 12, 30, 31, 32, 33, 43, 52, 53, 54, 62, 63];
    let mut halves = vec![0u64, 0xffff_ffff];
    for (i, &a) in bits.iter().enumerate().filter(|(_, b)| **b < 32) {
        halves.push(1 << a);
        halves.push(!(1u64 << a) & 0xffff_ffff);
        for &b in bits[i + 1..].iter().filter(|b| **b < 32) {
            halves.push((1 << a) | (1 << b));
        }
    }
    for &lo in &halves {
        for &hi in &halves {
            out.push(((hi << 32) | lo) as i64);
        }
    }
    // A single bit, plus or minus a small amount, and shifted runs.
    for &a in &bits {
        for delta in [-3i64, -1, 1, 2, 0x7ff, -0x800, 0x801] {
            out.push((1i64 << a).wrapping_add(delta));
            out.push(((1i64 << a) | (1i64 << ((a + 21) % 64))).wrapping_add(delta));
        }
    }
    out
}

#[test]
fn li_bit_patterns_match_llvm() {
    let constants = li_bit_pattern_constants();
    for exts in ["zbs", "zba,zbb,zbs", "b", "zbs,zbkb"] {
        check_li_constants(rv64(exts), &constants);
    }
}

#[test]
fn li_materialisation_compresses_with_bitmanip_extensions() {
    let constants = li_constants(1200, 0x1234_5678_9abc_def1);
    for exts in ["c,zba,zbb,zbs", "c,zbs,zbkb", "c,zcb,zba,zbb"] {
        for chunk in constants.chunks(100) {
            let source: String = chunk
                .iter()
                .map(|value| format!("li a1, {value}\nli a0, {value}\n"))
                .collect();
            let case = rv64(exts);
            let expected = llc_bytes(&source, &case.llc(), 0, &[]);
            let actual = assemble(&source, &AsmConfig::riscv(case.target())).unwrap();
            if actual.text_bytes() != expected {
                // Narrow the failure down to one constant.
                for value in chunk {
                    check(case, &format!("li a1, {value}\nli a0, {value}\n"));
                }
            }
        }
    }
}

#[test]
fn zcb_explicit_instructions() {
    let source = "c.lbu a0, 0(a1)\nc.lbu s0, 3(s1)\nc.lbu a5, 1(a4)\nc.lbu a2, 2(a3)\n\
                  c.lhu a0, 0(a1)\nc.lhu s0, 2(s1)\nc.lh a0, 0(a1)\nc.lh a5, 2(a4)\n\
                  c.sb a0, 0(a1)\nc.sb s0, 3(s1)\nc.sb a5, 2(a4)\nc.sb a2, 1(a3)\n\
                  c.sh a0, 0(a1)\nc.sh s0, 2(s1)\nc.zext.b a0\nc.zext.b s1\nc.not a2\nc.not a5\n\
                  c.mul a0, a1\nc.mul s0, a5\n";
    check(rv32("zcb,m"), source);
    check(rv64("zcb,m"), source);
    check(rv64("zcb,zmmul"), "c.mul a0, a1\n");
    check(
        rv64("zcb,zbb"),
        "c.sext.b a0\nc.sext.h s1\nc.zext.h a5\nc.sext.b s0\n",
    );
    check(rv32("zcb,zbb"), "c.sext.b a0\nc.sext.h s1\nc.zext.h a5\n");
    check(rv64("zcb,zba"), "c.zext.w a0\nc.zext.w s1\n");
    check_error(rv64("zcb"), "c.mul a0, a1\n", "M");
    check_error(rv64("zcb"), "c.sext.b a0\n", "Zbb");
    check_error(rv64("zcb"), "c.zext.w a0\n", "Zba");
    check_error(rv32("zcb,zba"), "c.zext.w a0\n", "RV64");
    check_error(rv64("zcb"), "c.lbu a0, 4(a1)\n", "out of range");
    check_error(rv64("zcb"), "c.lhu a0, 1(a1)\n", "out of range");
    check_error(rv64("zcb"), "c.lbu a0, 0(t0)\n", "compressed register");
    check_error(rv64("c"), "c.not a0\n", "Zcb");
}

#[test]
fn zcb_compression_of_ordinary_instructions() {
    let source = "lbu a0, 0(a1)\nlbu s0, 3(s1)\nlbu a0, 4(a1)\nlbu t0, 0(a1)\nlhu a0, 2(a1)\n\
                  lhu a0, 4(a1)\nlh a0, 0(a1)\nlh a5, 2(a4)\nsb a0, 1(a1)\nsb a0, 4(a1)\n\
                  sh a0, 0(a1)\nsh a1, 2(a1)\nsh a1, 3(a1)\nandi a0, a0, 255\nandi a0, a1, 255\n\
                  zext.b a1, a1\nzext.b a1, a2\nxori a0, a0, -1\nnot a2, a2\nnot a0, a1\n\
                  mul a0, a0, a1\nmul a0, a1, a0\nmul a0, a1, a2\nmul s0, s0, s1\nmul t0, t0, a1\n";
    check(rv32("c,zcb,m"), source);
    check(rv64("c,zcb,m"), source);
    check(rv64("c,zcb,zmmul"), source);
    check(rv64("zcb,m"), source);
    check(rv64("c,m"), source);
    check(
        rv64("c,zcb,zbb,zbkb"),
        "sext.b a0, a0\nsext.h a1, a1\nsext.b a0, a1\nzext.h a0, a0\nzext.h a0, a1\n\
         pack a0, a0, zero\npackw a0, a0, zero\nzext.h t0, t0\n",
    );
    check(
        rv32("c,zcb,zbb,zbkb"),
        "sext.b a0, a0\nsext.h a1, a1\nzext.h a0, a0\nzext.h a2, a1\npack a0, a0, zero\npack a0, a0, a1\n",
    );
    check(
        rv64("c,zcb,zbb"),
        "sext.b s0, s0\nsext.h s1, s1\nsext.b t0, t0\n",
    );
    check(
        rv64("c,zcb,zba"),
        "zext.w a0, a0\nzext.w a0, a1\nadd.uw a0, a0, zero\nadd.uw a0, a0, a1\n",
    );
    check(rv64("c,zba"), "zext.w a0, a0\n");
    check(rv64("c,zcb"), "sext.w a0, a0\nzext.b a0, a0\nnot a0, a0\n");
}

/// Register lists and the number of registers (`ra` included) each saves.
const ZCMP_LISTS: &[(&str, u32)] = &[
    ("{ra}", 1),
    ("{ra, s0}", 2),
    ("{ra, s0-s1}", 3),
    ("{ra, s0-s2}", 4),
    ("{ra, s0-s3}", 5),
    ("{ra, s0-s4}", 6),
    ("{ra, s0-s5}", 7),
    ("{ra, s0-s6}", 8),
    ("{ra, s0-s7}", 9),
    ("{ra, s0-s8}", 10),
    ("{ra, s0-s9}", 11),
    ("{ra, s0-s11}", 13),
    ("{x1}", 1),
    ("{x1, x8}", 2),
    ("{x1, x8-x9}", 3),
    ("{x1, x8-x9, x18}", 4),
    ("{x1, x8-x9, x18-x20}", 6),
    ("{x1, x8-x9, x18-x25}", 11),
    ("{x1, x8-x9, x18-x27}", 13),
    ("{ra, fp}", 2),
    ("{ra, fp-s1}", 3),
    ("{ra,s0-s2}", 4),
];

fn zcmp_source(case: Case) -> String {
    let bytes = case.xlen / 8;
    let mut source = String::new();
    for (list, registers) in ZCMP_LISTS {
        let base = (registers * bytes).div_ceil(16) * 16;
        for extra in [0, 16, 32, 48] {
            let adjustment = base + extra;
            source.push_str(&format!("cm.push {list}, -{adjustment}\n"));
            source.push_str(&format!("cm.pop {list}, {adjustment}\n"));
            source.push_str(&format!("cm.popret {list}, {adjustment}\n"));
            source.push_str(&format!("cm.popretz {list}, {adjustment}\n"));
        }
    }
    source.push_str(
        "cm.push {ra, s0-s1}, -0x20\ncm.mva01s s0, s1\ncm.mva01s s7, s2\ncm.mva01s s0, s0\n\
         cm.mva01s s3, s4\ncm.mvsa01 s0, s1\ncm.mvsa01 s3, s7\ncm.mvsa01 s1, s0\n\
         cm.mvsa01 s6, s5\ncm.mva01s x8, x9\ncm.mvsa01 x18, x23\n",
    );
    source
}

#[test]
fn zcmp_instructions() {
    for case in [
        rv32("zcmp"),
        rv64("zcmp"),
        rv64("zce"),
        rv64("zcmp,c"),
        rv32("zcmp,c,m"),
    ] {
        check(case, &zcmp_source(case));
    }
    check_error(rv64("c"), "cm.push {ra}, -16\n", "Zcmp");
    for bad in [
        "cm.push {ra, s0-s10}, -112\n",
        "cm.push {s0}, -16\n",
        "cm.push {ra, s1}, -16\n",
        "cm.push {ra}, 16\n",
        "cm.pop {ra}, -16\n",
        "cm.push {ra}, -80\n",
        "cm.push {ra, s0-s11}, -48\n",
        "cm.push {ra, x8-x9}, -32\n",
        "cm.push {x1, s0-s1}, -32\n",
        "cm.push {x1, x8-x10}, -32\n",
        "cm.push {x1, x8, x9}, -32\n",
        "cm.push {x1, x8-x9, x18-x26}, -112\n",
        "cm.push {ra, s0-s1, s2}, -32\n",
        "cm.push {ra, s0-s0}, -32\n",
        "cm.push {ra}, 0\n",
        "cm.mvsa01 s0, s0\n",
        "cm.mva01s a0, s1\n",
        "cm.mva01s s0, s8\n",
    ] {
        check_error(rv64("zcmp"), bad, "");
    }
}

#[test]
fn zcmt_instructions() {
    check(
        rv32("zcmt"),
        "cm.jt 0\ncm.jt 31\ncm.jt 5\ncm.jalt 32\ncm.jalt 255\ncm.jalt 100\ncsrr a0, jvt\n\
         csrw jvt, a0\n",
    );
    check(rv64("zce"), "cm.jt 1\ncm.jalt 40\n");
    check_error(rv64("zcmt"), "cm.jt 32\n", "0..=31");
    check_error(rv64("zcmt"), "cm.jalt 31\n", "32..=255");
    check_error(rv64("zcmt"), "cm.jalt 256\n", "32..=255");
    check_error(rv64("c"), "cm.jt 1\n", "Zcmt");
}

#[test]
fn zcmop_and_zihintntl_compressed() {
    let mut source = String::new();
    for n in [1, 3, 5, 7, 9, 11, 13, 15] {
        source.push_str(&format!("c.mop.{n}\n"));
    }
    check(rv64("zcmop"), &source);
    check(rv32("zcmop"), &source);
    check_error(rv64("zcmop"), "c.mop.2\n", "valid");
    check_error(rv64("zcmop"), "c.mop.17\n", "valid");
    check_error(rv64("c"), "c.mop.1\n", "Zcmop");
    check(
        rv64("c,zihintntl"),
        "c.ntl.p1\nc.ntl.pall\nc.ntl.s1\nc.ntl.all\nntl.p1\nntl.all\n",
    );
    check(
        rv64("c,zicfiss,zcmop"),
        "c.sspush ra\nc.sspopchk t0\nsspush ra\nsspush t0\nsspopchk ra\nsspopchk t0\n\
         mop.rr.7 zero, zero, ra\nmop.r.28 zero, t0\nc.mop.1\n",
    );
    check_error(rv64("c,zicfiss,zcmop"), "c.sspush t0\n", "x1");
    check_error(rv64("c,zicfiss,zcmop"), "c.sspopchk ra\n", "x5");
}

#[test]
fn embedded_base_isa() {
    let source = "add a0, a1, a2\naddi a5, a4, 3\nlw a0, 4(sp)\nsw s1, 0(s0)\nlui a5, 1\nli a0, 0x12345678\n\
                  li a1, -1\nmv a3, a4\nj 1f\n1:\nbeq a0, a5, 1b\njalr ra, 0(a2)\nmul a0, a1, a2\n";
    check(rv32("e,m"), source);
    check(rv32("e,m,c"), source);
    check(
        rv64("e,m"),
        "li a0, 0x123456789abcdef0\nadd a0, a1, a2\naddiw a0, a1, 1\n",
    );
    check(
        rv32("e,zcmp"),
        "cm.push {ra}, -16\ncm.push {ra, s0}, -16\ncm.push {ra, s0-s1}, -16\n\
                           cm.pop {ra, s0-s1}, 16\ncm.popret {ra}, 16\ncm.mva01s s0, s1\n",
    );
    for bad in [
        "add a6, a1, a2\n",
        "add a0, x16, a2\n",
        "lw a0, 0(s2)\n",
        "mv t3, a0\n",
        "li t6, 1\n",
    ] {
        check_error(rv32("e"), bad, "RV32E");
    }
    check_error(rv32("e,zcmp"), "cm.push {ra, s0-s2}, -16\n", "RV32E");
    // Without E the same registers are fine.
    check(rv32(""), "add a6, a1, a2\n");
    assert!(RiscVTarget::from_march("rv32e").is_ok());
    assert!(RiscVTarget::from_march("rv64emac_zba").is_ok());
    assert!(RiscVTarget::from_march("rv32ei").is_err());
    assert!(RiscVTarget::from_march("rv32ie").is_err());
}

#[test]
fn zilsd_and_zclsd() {
    let source = "ld a0, 8(a2)\nsd a0, 8(a2)\nld t1, 0(sp)\nsd t1, 2047(sp)\nld s0, -2048(a0)\nld zero, 0(a0)\n\
                  sd s2, 8(s0)\nld a4, 4(a2)\nsd x30, 0(x31)\n";
    check(rv32("zilsd"), source);
    check(rv32("zilsd,c"), source);
    check(rv32("zilsd,zclsd"), source);
    check(
        rv32("zclsd"),
        "c.ld a0, 8(a2)\nc.sd a4, 8(s0)\nc.ldsp a0, 8(sp)\nc.sdsp a2, 504(sp)\nc.ldsp t1, 0(sp)\nc.ld s0, 248(a0)\n",
    );
    check_error(rv32("zilsd"), "ld a1, 0(a0)\n", "even");
    check_error(rv32("zilsd"), "sd a3, 0(a0)\n", "even");
    check_error(rv32(""), "ld a0, 0(a1)\n", "RV64");
    check_error(rv32("c"), "c.ld a0, 8(a1)\n", "Zclsd");
    check_error(rv32("zclsd"), "c.ld a1, 8(a1)\n", "even");
}

#[test]
fn option_arch_enables_scalar_extensions() {
    check(
        rv64(""),
        ".option arch, +zbb, +zba\nclz a0, a1\nzext.w a0, a1\nli a0, 0xffffffff0\n\
         .option push\n.option arch, +zbs\nbseti a0, a1, 3\n.option pop\n.option arch, -zbb\n\
         zext.h a0, a1\n",
    );
    check(
        rv32("c"),
        ".option arch, +zcb\nc.not a0\n.option arch, +zcmp\ncm.push {ra}, -16\n",
    );
    let result = assemble(
        ".option arch, +zbb\n.option arch, -zbb\nclz a0, a1\n",
        &AsmConfig::riscv(rv64("").target()),
    );
    assert!(result.is_err());
}

#[test]
fn extension_names_and_implications() {
    for march in [
        "rv64imac_zba_zbb_zbc_zbs",
        "rv64gcb",
        "rv64i_zk_zks_zkt",
        "rv32i_zkn_zkr_ztso_zama16b",
        "rv64i_zicond_zicbom_zicbop_zicboz_zihintpause_zihintntl_zawrs_zacas_zabha",
        "rv64i_zimop_zcmop_zca_zcb_zcmp_zcmt_zce",
        "rv64i_zicfiss_zicfilp_svinval_smrnmi",
        "rv32ih_zilsd_zclsd",
        "rv64i2p1_zba1p0_zbb1p0",
        "rv64i_sstc_svnapot_svpbmt_zic64b_ziccif",
    ] {
        RiscVTarget::from_march(march).unwrap_or_else(|e| panic!("{march}: {e}"));
    }
    for march in [
        "rv64i_zcmp_zcd",
        "rv64imafdc_zcmp",
        "rv64i_zfoo",
        "rv32ei",
        "rv64i_zcmt_zcd",
    ] {
        assert!(RiscVTarget::from_march(march).is_err(), "{march}");
    }
    // `zce` implies its parts, `b` implies Zba/Zbb/Zbs.
    check(rv32("zce"), "c.not a0\ncm.push {ra}, -16\ncm.jt 1\n");
    check(
        rv64("b"),
        "clz a0, a1\nsh1add a0, a1, a2\nbseti a0, a1, 1\n",
    );
}

#[test]
fn scalar_extensions_coexist_with_floating_point() {
    let mixed = "flw fa0, 8(a1)\nfld fa1, 16(a2)\nlbu a0, 1(a1)\nfsw fa0, 4(sp)\nfsd fa2, 24(s0)\n\
                 not a0, a0\nmul a0, a0, a1\nzext.b a2, a2\nfld fa0, 8(sp)\nlhu a0, 2(a1)\n\
                 flw fs0, 0(a5)\nfadd.s fa0, fa1, fa2\nsb a0, 3(a1)\n";
    check(rv32("c,f,d,zcb,m"), mixed);
    check(rv64("c,f,d,zcb,m"), mixed);
    check(
        rv64("c,d,zcb,zba,zbb,zbs,m"),
        &format!("li a0, 0x123456789abc\nli a1, 0xffffffff0\n{mixed}"),
    );
    check(
        rv32("c,f,zcb,zcf"),
        "c.flw fa0, 4(a1)\nc.fsw fa1, 8(a2)\nc.flwsp fa0, 4(sp)\nc.lbu a0, 1(a1)\nflw fa5, 0(a4)\n",
    );
    check(
        rv64("c,d,zcb,zcd"),
        "c.fld fa0, 8(a1)\nc.fsdsp fa1, 8(sp)\nc.zext.b a0\nfld fa0, 0(a5)\n",
    );
    // Zcmp and Zcmt can combine with F code and Zcf, but not Zcd.
    check(
        rv32("c,f,zcmp,zcmt"),
        "cm.push {ra, s0-s1}, -32\nflw fa0, 0(a1)\ncm.popret {ra, s0-s1}, 32\ncm.jt 1\n",
    );
    check(
        rv64("zca,f,d,zcmp"),
        "fld fa0, 0(a1)\ncm.push {ra}, -16\nfadd.d fa0, fa1, fa2\n",
    );
    check(
        rv64("zce,zba"),
        "cm.push {ra}, -16\nc.not a0\nli a0, 0x123456789abc\n",
    );
    assert!(RiscVTarget::from_march("rv32imafdc_zcmp").is_err());
    assert!(RiscVTarget::from_march("rv32imafc_zcmp_zcmt").is_ok());
    assert!(RiscVTarget::from_march("rv64i_zca_zcd_zcmt").is_err());
    assert!(RiscVTarget::from_march("rv32imafd_zca_zcmp").is_ok());
    // Zce with F on RV32 includes Zcf.
    check(rv32("zce,f"), "c.flw fa0, 4(a1)\n");
}

/// Both sides must reject the target itself; ours with `needle`.
fn check_target_error(case: Case, needle: &str) {
    let llvm = std::panic::catch_unwind(|| llc_bytes("nop\n", &case.llc(), 0, &[]));
    assert!(llvm.is_err(), "{}: LLVM accepts the target", case.march());
    let error = RiscVTarget::from_march(&case.march())
        .expect_err(&format!("{}: target accepted", case.march()));
    assert!(error.contains(needle), "{}: {error}", case.march());
}

#[test]
fn zext_h_compresses_without_zbb() {
    for exts in ["c", "zca", "zca,zcb", "zca,zcmp", "zce", "zca,zcmop"] {
        check(rv64(exts), "zext.h a0, a0\nzext.h s1, a5\n");
    }
    check(rv32("zce,f"), "zext.h a0, a0\n");
    check(rv64("c,zcb,zbb"), "zext.h a0, a0\nzext.h a0, a1\n");
}

#[test]
fn tail_uses_t2_with_zicfilp() {
    check(rv64("zicfilp"), "tail foo\nfoo:\n");
    check(rv32("c,zicfilp"), "tail foo\nfoo:\ncall foo\n");
    check(rv64("c"), "tail foo\nfoo:\n");
}

#[test]
fn zclsd_conflicts_with_zcf_and_needs_rv32() {
    check_target_error(
        rv32("zclsd,zcf"),
        "'zclsd' and 'zcf' extensions are incompatible",
    );
    check_target_error(
        rv32("c,f,zclsd"),
        "'zclsd' and 'zcf' extensions are incompatible",
    );
    check_target_error(
        rv32("zce,f,zclsd"),
        "'zclsd' and 'zcf' extensions are incompatible",
    );
    check_target_error(rv64("zilsd"), "'zilsd' is only supported for 'rv32'");
    check_target_error(rv64("zclsd"), "'zclsd' is only supported for 'rv32'");
    check(rv32("c,zclsd"), "ld a0, 0(a2)\nsd a0, 8(sp)\n");
}

#[test]
fn option_arch_checks_conflicts_and_xlen() {
    for (name, needle) in [
        ("zcmp", "'zcmp' and 'zcd' extensions are incompatible"),
        ("zcmt", "'zcmt' and 'zcd' extensions are incompatible"),
        ("zce", "'zcmt' and 'zcd' extensions are incompatible"),
    ] {
        check_error(
            rv64("c,d"),
            &format!(".option arch, +{name}\ncm.push {{ra}}, -16\n"),
            needle,
        );
    }
    check_error(
        rv64("c"),
        ".option arch, +zclsd\nnop\n",
        "only supported for 'rv32'",
    );
    check_error(
        rv32("c,f,d"),
        ".option arch, +zclsd\nnop\n",
        "'zclsd' and 'zcf' extensions are incompatible",
    );
    // Without D there is no Zcd, so Zcmp is fine.
    check(rv64("c"), ".option arch, +zcmp\ncm.push {ra}, -16\n");
}

#[test]
fn hypervisor_csr_numbers_and_aliases() {
    check(
        rv64("h"),
        "csrr a0, mtinst\ncsrr a0, mtval2\ncsrr a0, htinst\ncsrr a0, htval\n\
         csrr a0, sbadaddr\ncsrr a0, mbadaddr\ncsrr a0, sptbr\ncsrr a0, dscratch\n",
    );
    for name in [
        "uie", "ustatus", "utvec", "uscratch", "uepc", "ucause", "utval", "uip",
    ] {
        check_error(rv64(""), &format!("csrr a0, {name}\n"), "CSR");
    }
}

#[test]
fn constants_are_required_where_llvm_requires_them() {
    check_error(rv32("zcmt"), "1:\ncm.jt 1b\n", "constant");
    check_error(rv32("zcmt"), "cm.jalt 1f\n1:\n", "constant");
    check_error(rv64("zimop"), "mop.r.01 a0, a1\n", "");
    check_error(rv64("zcmop"), "c.mop.01\n", "");
    check_error(rv64("zbb"), "foo:\nclz a0, a1\nrori a0, a1, foo\n", "");
    check(rv64("zimop,zcmop"), "mop.r.1 a0, a1\nc.mop.1\n");
}

#[test]
fn e_and_i_are_exclusive_in_lists() {
    assert!(Extensions::parse_list("e,i").is_err());
    assert!(Extensions::parse_list("i,e").is_err());
    assert!(Extensions::parse_list("e,m").is_ok());
    // `rv32ei` is rejected by LLVM's ISA-string parser (`-mattr=+e,+i` is
    // not checked there); the list parser follows the ISA-string rule.
    assert!(RiscVTarget::from_march("rv32ei").is_err());
}

#[test]
fn scalar_extensions_coexist_with_vector_code() {
    let mixed = "li a0, 0x123456789abc\nvsetvli t0, a0, e32, m1, ta, ma\nvle32.v v1, (a1)\n\
                 vadd.vv v2, v1, v1\nzext.h a2, a2\nlbu a3, 1(a4)\nclz a5, a5\nsh2add a0, a1, a2\n\
                 vse32.v v2, (a1)\nli a1, 0x8000000080000000\nfadd.d fa0, fa1, fa2\n";
    check(rv64("c,d,v,zba,zbb,zbs,zcb"), mixed);
    check(rv64("v,zba,zbb,zbs,zbkb"), mixed);
    check(
        rv64("zca,zcmp,v,f,zbb"),
        "cm.push {ra, s0-s1}, -32\nvle8.v v1, (a1)\nclz a0, a0\ncm.popret {ra, s0-s1}, 32\n",
    );
}

#[test]
fn option_arch_cannot_disable_required_scalar_extensions() {
    for (enable, disable, probe) in [
        ("zacas", "zaamo", "amocas.w a0, a1, (a2)"),
        ("zclsd", "zilsd", "c.ld a0, 0(a2)"),
        ("zclsd", "zca", "c.ld a0, 0(a2)"),
        ("zcb", "zca", "lbu a0, 0(a1)"),
        ("zcmp", "zca", "cm.push {ra}, -16"),
        ("zce", "zcb", "nop"),
        ("zabha", "zaamo", "nop"),
        ("b", "zba", "nop"),
        ("b", "zbs", "nop"),
        ("zk", "zkt", "nop"),
        ("zkn", "zbkb", "nop"),
        ("zks", "zksh", "nop"),
        ("zbc", "zbkc", "nop"),
    ] {
        check_error(
            rv32(""),
            &format!(".option arch, +{enable}\n.option arch, -{disable}\n{probe}\n"),
            &format!("can't disable {disable} extension; {enable} extension requires {disable}"),
        );
    }
    check_error(
        rv32("zicfiss"),
        ".option arch, -zimop\nnop\n",
        "can't disable zimop extension; zicfiss extension requires zimop",
    );
    // Removing something nothing else needs is fine.
    check(rv32(""), ".option arch, +zbb\n.option arch, -zbb\nnop\n");
}

#[test]
fn option_arch_derives_zcd_zcf_only_from_zca_already_on() {
    for prefix in [
        ".option arch, +zca\n.option arch, +d\n",
        ".option arch, +zca, +d\n",
        ".option arch, +zcb\n.option arch, +d\n",
    ] {
        check(rv32(""), &format!("{prefix}fld fa0, 8(sp)\n"));
    }
    check(
        rv32(""),
        ".option arch, +zca\n.option arch, +f\nflw fa0, 8(sp)\n",
    );
    // The other order does not compress.
    check(
        rv32(""),
        ".option arch, +d\n.option arch, +zca\nfld fa0, 8(sp)\n",
    );
    check_error(
        rv32(""),
        ".option arch, +zcmp\n.option arch, +d\ncm.push {ra}, -16\n",
        "'zcmp' and 'zcd' extensions are incompatible",
    );
}

#[test]
fn api_targets_are_checked_for_xlen_and_conflicts() {
    for name in ["zilsd", "zclsd"] {
        let target = RiscVTarget::new(Xlen::X64, Extensions::parse_list(name).unwrap());
        let error = assemble("nop\n", &AsmConfig::riscv(target)).unwrap_err();
        assert!(
            error.message.contains("only supported for 'rv32'"),
            "{error}"
        );
        check_target_error(rv64(name), "only supported for 'rv32'");
    }
    let target = RiscVTarget::new(
        Xlen::X32,
        Extensions::parse_list("c,f").unwrap() | Extensions::ZCLSD,
    );
    assert!(assemble("nop\n", &AsmConfig::riscv(target)).is_err());
}

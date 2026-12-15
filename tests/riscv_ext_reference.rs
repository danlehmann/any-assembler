//! Differential tests for the scalar RISC-V extensions (bit manipulation,
//! scalar cryptography, Zicond, cache-block operations, compressed
//! extensions, hypervisor, ...) against LLVM's integrated assembler, driven
//! through `llc -mattr`.

mod common;

use any_assembler::{AsmConfig, RiscVTarget, assemble};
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

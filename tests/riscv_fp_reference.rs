//! Differential tests for the RISC-V floating-point extensions against LLVM's
//! integrated assembler (via `llc`, which honours `-mattr`).
//!
//! Every configuration sweeps the instruction tables: for each mnemonic a
//! probe line says whether LLVM accepts it, this assembler must agree, and the
//! accepted mnemonics are then assembled in bulk with many register
//! combinations and rounding modes and compared byte for byte.

mod common;

use any_assembler::{AsmConfig, RiscVTarget, assemble};
use common::{LlcTarget, llc_bytes};

const BASE: u64 = 0x1000;

#[derive(Clone, Copy)]
struct Cfg {
    march: &'static str,
    llc: LlcTarget,
    /// FP values live in integer registers (`Zfinx`).
    inx: bool,
    /// Doubles on this configuration need even register pairs.
    pairs: bool,
}

const fn cfg(march: &'static str, rv64: bool, mattr: &'static str, inx: bool) -> Cfg {
    Cfg {
        march,
        llc: LlcTarget {
            triple: if rv64 {
                "riscv64-unknown-elf"
            } else {
                "riscv32-unknown-elf"
            },
            cpu: None,
            mattr: Some(mattr),
            emulation: if rv64 { "elf64lriscv" } else { "elf32lriscv" },
        },
        inx,
        pairs: inx && !rv64,
    }
}

const RV64_FD: Cfg = cfg("rv64ifd", true, "+f,+d", false);
const RV32_FD: Cfg = cfg("rv32ifd", false, "+f,+d", false);
const RV64_F: Cfg = cfg("rv64if", true, "+f", false);
const RV32_F: Cfg = cfg("rv32if", false, "+f", false);
const RV64_ALL: Cfg = cfg(
    "rv64iq_zfh_zfa_zfbfmin",
    true,
    "+q,+zfh,+zfa,+zfbfmin",
    false,
);
const RV32_ALL: Cfg = cfg(
    "rv32iq_zfh_zfa_zfbfmin",
    false,
    "+q,+zfh,+zfa,+zfbfmin",
    false,
);
const RV64_ZFH: Cfg = cfg("rv64id_zfh", true, "+d,+zfh", false);
const RV32_ZFHMIN: Cfg = cfg("rv32if_zfhmin", false, "+f,+zfhmin", false);
const RV64_ZFHMIN_D: Cfg = cfg("rv64id_zfhmin", true, "+d,+zfhmin", false);
const RV64_ZFBFMIN: Cfg = cfg("rv64i_zfbfmin", true, "+zfbfmin", false);
const RV64_ZFA: Cfg = cfg("rv64id_zfa", true, "+d,+zfa", false);
const RV32_ZFA: Cfg = cfg("rv32id_zfa", false, "+d,+zfa", false);
const RV64_ZFINX: Cfg = cfg("rv64i_zfinx", true, "+zfinx", true);
const RV64_ZDINX: Cfg = cfg("rv64i_zdinx", true, "+zdinx", true);
const RV32_ZFINX: Cfg = cfg("rv32i_zfinx", false, "+zfinx", true);
const RV32_ZDINX: Cfg = cfg("rv32i_zdinx", false, "+zdinx", true);
const RV64_ZHINX: Cfg = cfg("rv64i_zdinx_zhinx", true, "+zdinx,+zhinx", true);
const RV32_ZHINX: Cfg = cfg("rv32i_zdinx_zhinx", false, "+zdinx,+zhinx", true);
const RV64_ZHINXMIN: Cfg = cfg("rv64i_zhinxmin", true, "+zhinxmin", true);
const RV64_ZHINXMIN_D: Cfg = cfg("rv64i_zdinx_zhinxmin", true, "+zdinx,+zhinxmin", true);

fn target(march: &str) -> RiscVTarget {
    RiscVTarget::from_march(march).unwrap_or_else(|e| panic!("bad march {march}: {e}"))
}

fn ours(source: &str, march: &str) -> Result<Vec<u8>, String> {
    let config = AsmConfig::riscv(target(march)).with_base_address(BASE);
    assemble(source, &config)
        .map(|output| output.text_bytes().to_vec())
        .map_err(|error| error.to_string())
}

/// LLVM's bytes for `source`, or `None` if `llc` rejects it.
fn llvm(source: &str, cfg: &Cfg) -> Option<Vec<u8>> {
    static QUIET: std::sync::Once = std::sync::Once::new();
    QUIET.call_once(|| {
        // `llc_bytes` panics when LLVM rejects the input; that is an answer
        // here, not a failure, so do not print it.
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let rejected = info
                .payload()
                .downcast_ref::<String>()
                .is_some_and(|message| message.starts_with("tool failed"));
            if !rejected {
                default(info);
            }
        }));
    });
    let source = source.to_string();
    let llc = cfg.llc;
    std::panic::catch_unwind(move || llc_bytes(&source, &llc, BASE, &[])).ok()
}

/// Assert both assemblers produce the same bytes for `source`.
fn check(cfg: &Cfg, source: &str) {
    let expected = llvm(source, cfg)
        .unwrap_or_else(|| panic!("llc rejected the reference for {}:\n{source}", cfg.march));
    match ours(source, cfg.march) {
        Ok(actual) if actual == expected => {}
        Ok(actual) => report_mismatch(cfg, source, &expected, &actual),
        Err(error) => panic!("{}: error {error} for:\n{source}", cfg.march),
    }
}

/// Compare a many-line snippet; on mismatch, find the offending lines.
fn check_lines(cfg: &Cfg, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let source = lines.join("\n");
    let expected = llvm(&source, cfg);
    let actual = ours(&source, cfg.march);
    if let (Some(expected), Ok(actual)) = (&expected, &actual)
        && expected == actual
    {
        return;
    }
    let mut failures = Vec::new();
    for line in lines {
        let expected = llvm(line, cfg);
        let actual = ours(line, cfg.march);
        match (&expected, &actual) {
            (Some(expected), Ok(actual)) if expected == actual => {}
            _ => failures.push(format!(
                "{line}: llvm {:02x?}, ours {:02x?}",
                expected,
                actual.as_ref().map_err(|e| e.as_str())
            )),
        }
        if failures.len() >= 15 {
            break;
        }
    }
    panic!(
        "mismatch for {} ({} lines):\n{}",
        cfg.march,
        lines.len(),
        failures.join("\n")
    );
}

fn report_mismatch(cfg: &Cfg, source: &str, expected: &[u8], actual: &[u8]) -> ! {
    panic!(
        "mismatch for {}:\n{source}\nexpected: {expected:02x?}\nactual:   {actual:02x?}",
        cfg.march
    );
}

/// Assert that LLVM and this assembler both reject (or both accept) `line`.
fn check_acceptance(cfg: &Cfg, line: &str) -> bool {
    let llvm_ok = llvm(line, cfg).is_some();
    let our_ok = ours(line, cfg.march).is_ok();
    assert_eq!(
        llvm_ok, our_ok,
        "{}: acceptance differs for `{line}` (llvm {llvm_ok}, ours {our_ok})",
        cfg.march
    );
    llvm_ok
}

fn check_error(source: &str, march: &str, needle: &str) {
    match ours(source, march) {
        Ok(bytes) => panic!("expected an error for `{source}` ({march}), got {bytes:02x?}"),
        Err(error) => assert!(
            error.contains(needle),
            "`{source}` ({march}): expected an error containing {needle:?}, got: {error}"
        ),
    }
}

// ---------------------------------------------------------------------------
// Instruction generators
// ---------------------------------------------------------------------------

const FP_NAMES: [&str; 32] = [
    "ft0", "ft1", "ft2", "ft3", "ft4", "ft5", "ft6", "ft7", "fs0", "fs1", "fa0", "fa1", "fa2",
    "fa3", "fa4", "fa5", "fa6", "fa7", "fs2", "fs3", "fs4", "fs5", "fs6", "fs7", "fs8", "fs9",
    "fs10", "fs11", "ft8", "ft9", "ft10", "ft11",
];

const X_NAMES: [&str; 32] = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4",
    "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4",
    "t5", "t6",
];

const RMS: [&str; 6] = ["rne", "rtz", "rdn", "rup", "rmm", "dyn"];

fn gpr(n: usize) -> String {
    match n % 3 {
        0 => X_NAMES[n % 32].to_string(),
        _ => format!("x{}", n % 32),
    }
}

fn fpr(n: usize) -> String {
    match n % 5 {
        0 => format!("f{}", n % 32),
        _ => FP_NAMES[n % 32].to_string(),
    }
}

/// An instruction under test: mnemonic and operand shape, where `F` is a
/// floating-point value, `X` an integer register and `I` a `fli` constant.
#[derive(Clone)]
struct Insn {
    name: String,
    shape: &'static str,
    /// Whether the instruction takes an optional rounding mode.
    rm: bool,
}

fn insn(name: impl Into<String>, shape: &'static str, rm: bool) -> Insn {
    Insn {
        name: name.into(),
        shape,
        rm,
    }
}

/// The mnemonics to probe, for all formats.
fn all_insns() -> Vec<Insn> {
    let mut v = Vec::new();
    for f in ["s", "d", "h", "q"] {
        for stem in ["fadd", "fsub", "fmul", "fdiv"] {
            v.push(insn(format!("{stem}.{f}"), "FFF", true));
        }
        v.push(insn(format!("fsqrt.{f}"), "FF", true));
        for stem in [
            "fsgnj", "fsgnjn", "fsgnjx", "fmin", "fmax", "fminm", "fmaxm",
        ] {
            v.push(insn(format!("{stem}.{f}"), "FFF", false));
        }
        for stem in ["fround", "froundnx"] {
            v.push(insn(format!("{stem}.{f}"), "FF", true));
        }
        for stem in ["feq", "flt", "fle", "fleq", "fltq", "fgt", "fge"] {
            v.push(insn(format!("{stem}.{f}"), "XFF", false));
        }
        v.push(insn(format!("fclass.{f}"), "XF", false));
        for stem in ["fmadd", "fmsub", "fnmsub", "fnmadd"] {
            v.push(insn(format!("{stem}.{f}"), "FFFF", true));
        }
        for stem in ["fmv", "fabs", "fneg"] {
            v.push(insn(format!("{stem}.{f}"), "FF", false));
        }
        for int in ["w", "wu", "l", "lu"] {
            v.push(insn(format!("fcvt.{int}.{f}"), "XF", true));
            v.push(insn(format!("fcvt.{f}.{int}"), "FX", true));
        }
        v.push(insn(format!("fli.{f}"), "FI", false));
    }
    for a in ["s", "d", "h", "q", "bf16"] {
        for b in ["s", "d", "h", "q", "bf16"] {
            if a != b {
                v.push(insn(format!("fcvt.{a}.{b}"), "FF", true));
            }
        }
    }
    for (name, shape) in [
        ("fmv.x.w", "XF"),
        ("fmv.w.x", "FX"),
        ("fmv.x.s", "XF"),
        ("fmv.s.x", "FX"),
        ("fmv.x.d", "XF"),
        ("fmv.d.x", "FX"),
        ("fmv.x.h", "XF"),
        ("fmv.h.x", "FX"),
        ("fmv.x.q", "XF"),
        ("fmvh.x.d", "XF"),
        ("fmvp.d.x", "FXX"),
        ("fmvh.x.q", "XF"),
        ("fmvp.q.x", "FXX"),
    ] {
        v.push(insn(name, shape, false));
    }
    v
}

/// Operand text for one line of `insn`; `seed` rotates the registers.
fn operands(cfg: &Cfg, insn: &Insn, seed: usize) -> String {
    let doubles = insn.name.contains(".d") || insn.name.ends_with("d.x");
    let mut parts = Vec::new();
    for (i, shape) in insn.shape.chars().enumerate() {
        let n = seed * 7 + i * 11 + 3 * i * i + seed;
        parts.push(match shape {
            'X' => gpr(n),
            'F' if cfg.inx => {
                let n = n % 32;
                let n = if cfg.pairs && doubles { n & !1 } else { n };
                gpr(n)
            }
            'F' => fpr(n),
            'I' => FLI_VALUES[seed % FLI_VALUES.len()].to_string(),
            other => panic!("bad shape {other}"),
        });
    }
    parts.join(", ")
}

const FLI_VALUES: [&str; 31] = [
    "-1.0",
    "min",
    "0x1p-16",
    "0x1p-15",
    "0.00390625",
    "0.0078125",
    "0.0625",
    "0.125",
    "0.25",
    "0.3125",
    "0.375",
    "0.4375",
    "0.5",
    "0.625",
    "0.75",
    "0.875",
    "1.0",
    "1.25",
    "1.5",
    "1.75",
    "2.0",
    "2.5",
    "3.0",
    "4.0",
    "8.0",
    "16.0",
    "128.0",
    "256.0",
    "32768.0",
    "inf",
    "nan",
];

/// A probe line: a fixed register pattern with no rounding mode.
fn probe(cfg: &Cfg, insn: &Insn) -> String {
    let ops = operands(cfg, insn, 1);
    if insn.name == "fcvtmod.w.d" {
        format!("{} {ops}, rtz", insn.name)
    } else {
        format!("{} {ops}", insn.name)
    }
}

/// Lines sweeping registers and rounding modes for an accepted instruction.
fn sweep(cfg: &Cfg, insn: &Insn) -> Vec<String> {
    let mut lines = Vec::new();
    for seed in 0..12 {
        let ops = operands(cfg, insn, seed);
        let rtz = if insn.name == "fcvtmod.w.d" {
            ", rtz"
        } else {
            ""
        };
        lines.push(format!("{} {ops}{rtz}", insn.name));
        if insn.rm {
            lines.push(format!("{} {ops}, {}", insn.name, RMS[seed % RMS.len()]));
        }
    }
    if insn.rm {
        // Every rounding mode on one register combination.
        let ops = operands(cfg, insn, 2);
        for rm in RMS {
            lines.push(format!("{} {ops}, {rm}", insn.name));
        }
    }
    lines
}

/// Check one configuration: the accepted set must match LLVM's and the
/// accepted instructions must encode identically.
fn check_config(cfg: &Cfg) {
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    let mut insns = all_insns();
    insns.push(insn("fcvtmod.w.d", "XF", false));
    for insn in &insns {
        if check_acceptance(cfg, &probe(cfg, insn)) {
            accepted.push(insn.clone());
        } else {
            rejected.push(insn.name.clone());
        }
    }
    assert!(
        !accepted.is_empty(),
        "{}: no instruction accepted",
        cfg.march
    );
    let mut lines = Vec::new();
    for insn in &accepted {
        lines.extend(sweep(cfg, insn));
    }
    for chunk in lines.chunks(400) {
        check_lines(cfg, chunk);
    }
}

#[test]
fn rv64_f_d() {
    check_config(&RV64_FD);
}

#[test]
fn rv32_f_d() {
    check_config(&RV32_FD);
}

#[test]
fn rv64_f_only() {
    check_config(&RV64_F);
}

#[test]
fn rv32_f_only() {
    check_config(&RV32_F);
}

#[test]
fn rv64_q_zfh_zfa_zfbfmin() {
    check_config(&RV64_ALL);
}

#[test]
fn rv32_q_zfh_zfa_zfbfmin() {
    check_config(&RV32_ALL);
}

#[test]
fn rv64_zfh_with_d() {
    check_config(&RV64_ZFH);
}

#[test]
fn rv32_zfhmin_only() {
    check_config(&RV32_ZFHMIN);
}

#[test]
fn rv64_zfhmin_with_d() {
    check_config(&RV64_ZFHMIN_D);
}

#[test]
fn rv64_zfbfmin_only() {
    check_config(&RV64_ZFBFMIN);
}

#[test]
fn rv64_zfa_with_d() {
    check_config(&RV64_ZFA);
}

#[test]
fn rv32_zfa_with_d() {
    check_config(&RV32_ZFA);
}

#[test]
fn rv64_zfinx() {
    check_config(&RV64_ZFINX);
}

#[test]
fn rv64_zdinx() {
    check_config(&RV64_ZDINX);
}

#[test]
fn rv32_zfinx() {
    check_config(&RV32_ZFINX);
}

#[test]
fn rv32_zdinx_register_pairs() {
    check_config(&RV32_ZDINX);
}

#[test]
fn rv64_zhinx() {
    check_config(&RV64_ZHINX);
}

#[test]
fn rv32_zhinx() {
    check_config(&RV32_ZHINX);
}

#[test]
fn rv64_zhinxmin() {
    check_config(&RV64_ZHINXMIN);
}

#[test]
fn rv64_zhinxmin_with_zdinx() {
    check_config(&RV64_ZHINXMIN_D);
}

#[test]
fn no_floating_point_extension() {
    let cfg = cfg("rv64i", true, "+m", false);
    for line in [
        "fadd.s ft0, ft1, ft2",
        "fadd.d ft0, ft1, ft2",
        "flw ft0, 0(a0)",
        "fsd ft0, 0(a0)",
        "fmv.x.w a0, ft0",
        "frcsr a0",
        "fsrmi 1",
        "fcvt.s.w ft0, a0",
    ] {
        assert!(!check_acceptance(&cfg, line), "{line}");
    }
}

// ---------------------------------------------------------------------------
// Operand forms
// ---------------------------------------------------------------------------

#[test]
fn register_names() {
    let mut lines = Vec::new();
    for n in 0..32 {
        lines.push(format!(
            "fadd.d f{n}, {}, {}",
            FP_NAMES[n],
            FP_NAMES[(n + 5) % 32]
        ));
        lines.push(format!(
            "FADD.S {}, f{}, ft{}",
            FP_NAMES[n],
            (n + 1) % 32,
            n % 8
        ));
    }
    check_lines(&RV64_FD, &lines);
    // LLVM matches register names case-sensitively.
    for line in [
        "fadd.s FT0, ft1, ft2",
        "fadd.s ft0, Ft1, ft2",
        "fadd.s ft0, ft1, F2",
        "fadd.s ft0, ft1, FA0",
    ] {
        assert!(!check_acceptance(&RV64_FD, line), "{line}");
    }
}

#[test]
fn rounding_mode_forms() {
    let mut lines = Vec::new();
    for rm in RMS {
        for line in [
            "fadd.s ft0, ft1, ft2",
            "fsqrt.d fa0, fa1",
            "fmadd.s ft0, ft1, ft2, ft3",
            "fcvt.w.s a0, ft1",
            "fcvt.s.w ft0, a1",
            "fcvt.d.w ft0, a1",
            "fcvt.d.wu ft0, a1",
            "fcvt.l.d a0, ft1",
            "fcvt.d.l ft0, a1",
            "fcvt.d.s ft0, ft1",
            "fcvt.s.d ft0, ft1",
        ] {
            lines.push(format!("{line}, {rm}"));
        }
    }
    check_lines(&RV64_FD, &lines);
}

#[test]
fn rounding_mode_errors() {
    for line in [
        "fadd.s ft0, ft1, ft2, RTZ",
        "fadd.s ft0, ft1, ft2, 1",
        "fadd.s ft0, ft1, ft2, foo",
        "fadd.s ft0, ft1, ft2, rtz, rtz",
        "fmin.s ft0, ft1, ft2, rne",
        "feq.s a0, ft1, ft2, rne",
        "fclass.s a0, ft1, rne",
        "fmv.x.w a0, ft1, rne",
        "fmv.s ft0, ft1, rne",
        "fadd.s ft0, ft1",
        "fadd.s ft0",
        "fadd.s",
        "fmadd.s ft0, ft1, ft2",
    ] {
        assert!(!check_acceptance(&RV64_FD, line), "{line}");
    }
}

#[test]
fn register_class_errors() {
    for line in [
        "fadd.s x1, ft1, ft2",
        "fadd.s ft0, a1, ft2",
        "fadd.s fp, ft1, ft2",
        "feq.s ft0, ft1, ft2",
        "fcvt.w.s ft0, ft1",
        "fcvt.s.w ft0, ft1",
        "fmv.x.w ft0, ft1",
        "flw a0, 0(a1)",
        "flw ft0, 0(ft1)",
        "fadd.s ft0, ft1, ft32",
        "fadd.s f32, ft1, ft2",
        "fadd.s ft0, ft1, 1",
    ] {
        assert!(!check_acceptance(&RV64_FD, line), "{line}");
    }
    for line in [
        "fadd.s ft0, ft1, ft2",
        "fadd.s f0, f1, f2",
        "fmv.x.w a0, a1",
    ] {
        assert!(!check_acceptance(&RV64_ZFINX, line), "{line}");
    }
}

#[test]
fn zdinx_pair_rules() {
    let cfg = &RV32_ZDINX;
    let mut valid = Vec::new();
    let mut errors = Vec::new();
    for a in 0..32usize {
        // A destination, two sources and a mixed conversion at every
        // register: the odd ones are errors on RV32.
        let line = format!(
            "fadd.d {}, {}, {}",
            gpr(a),
            gpr((a + 2) % 32),
            gpr((a + 6) % 32)
        );
        if a % 2 == 0 && (a + 2) % 2 == 0 {
            valid.push(line);
        } else {
            errors.push(line);
        }
        errors.push(format!("fadd.d {}, {}, {}", gpr(2), gpr(a | 1), gpr(4)));
        valid.push(format!("fcvt.w.d {}, {}", gpr(a), gpr(a & !1)));
        valid.push(format!("fcvt.d.w {}, {}", gpr(a & !1), gpr(a)));
        valid.push(format!("fcvt.s.d {}, {}", gpr(a), gpr(a & !1)));
        valid.push(format!("fcvt.d.s {}, {}", gpr(a & !1), gpr(a)));
        valid.push(format!("feq.d {}, {}, {}", gpr(a), gpr(a & !1), gpr(30)));
        valid.push(format!("fclass.d {}, {}", gpr(a), gpr(a & !1)));
        valid.push(format!("fmv.d {}, {}", gpr(a & !1), gpr(4)));
        valid.push(format!(
            "fadd.s {}, {}, {}",
            gpr(a),
            gpr((a + 1) % 32),
            gpr(3)
        ));
        if a % 2 == 1 {
            errors.push(format!("fcvt.w.d a0, {}", gpr(a)));
            errors.push(format!("fcvt.d.w {}, a0", gpr(a)));
            errors.push(format!("fcvt.s.d a0, {}", gpr(a)));
            errors.push(format!("feq.d a0, a2, {}", gpr(a)));
            errors.push(format!("fsqrt.d a2, {}", gpr(a)));
            errors.push(format!("fmadd.d a0, a2, a4, {}", gpr(a)));
        }
    }
    check_lines(cfg, &valid);
    for line in errors {
        assert!(!check_acceptance(cfg, &line), "{line}");
    }
    // On RV64 the same odd registers are fine.
    check(&RV64_ZDINX, "fadd.d a1, a3, a5\nfcvt.w.d a1, a3");
}

// ---------------------------------------------------------------------------
// Loads, stores and pseudo-instructions
// ---------------------------------------------------------------------------

#[test]
fn loads_and_stores() {
    for cfg in [&RV64_ALL, &RV32_ALL] {
        let mut lines = Vec::new();
        for name in ["flw", "fsw", "fld", "fsd", "flh", "fsh", "flq", "fsq"] {
            for (i, offset) in [
                "0",
                "4",
                "-4",
                "-2048",
                "2047",
                "8",
                "1",
                "-1",
                "%lo(sym)",
                "(1 + 2) * 8",
            ]
            .iter()
            .enumerate()
            {
                lines.push(format!("{name} {}, {offset}({})", fpr(i * 3), gpr(i + 5)));
            }
            lines.push(format!("{name} ft1, (a0)"));
        }
        lines.push("sym:".to_string());
        check_lines(cfg, &lines);
    }
}

#[test]
fn load_store_errors() {
    for line in [
        "flw ft0, 2048(a0)",
        "flw ft0, -2049(a0)",
        "fsd ft0, 4096(a0)",
        "flw ft0, a0",
        "flw ft0, 1",
        "flw ft0",
        "flw ft0, sym",
        "fsw ft0, sym",
        "flw ft0, 0(a0), t0",
        "fld ft0, 0(a0), t0",
    ] {
        assert!(!check_acceptance(&RV64_ALL, line), "{line}");
    }
    assert!(!check_acceptance(&RV64_F, "fld ft0, 0(a0)"));
    assert!(!check_acceptance(&RV64_F, "flh ft0, 0(a0)"));
    assert!(check_acceptance(&RV32_ZFHMIN, "flh ft0, 0(a0)"));
    assert!(check_acceptance(&RV64_ZFBFMIN, "fsh ft0, 0(a0)"));
}

#[test]
fn symbol_loads_and_stores() {
    for cfg in [&RV64_ALL, &RV32_ALL] {
        let source = "
flw ft0, near, t0
fld fa1, near, a2
fsw ft2, far, t1
fsd fs0, near, t2
flh ft3, near, t0
fsh ft3, near, t0
flq ft3, far, t0
fsq ft3, near, t6
near:
.word 1
.space 0x100000
far:
.word 2
flw ft1, near + 4, t0
fsd ft1, far - 4, t0
";
        check(cfg, source);
    }
}

#[test]
fn pcrel_lo_and_hi_forms() {
    for cfg in [&RV64_ALL, &RV32_ALL] {
        check(
            cfg,
            "
1: auipc a0, %pcrel_hi(data)
flw ft0, %pcrel_lo(1b)(a0)
2: auipc a1, %pcrel_hi(data + 8)
fsd fa0, %pcrel_lo(2b)(a1)
fld fa1, %pcrel_lo(2b)(a1)
fsh fa1, %pcrel_lo(1b)(a0)
lui a2, %hi(data)
fld fa2, %lo(data)(a2)
fsq fa2, %lo(data + 16)(a2)
data:
.word 1, 2, 3, 4, 5
",
        );
    }
}

#[test]
fn symbol_temporaries() {
    for line in [
        "flw ft0, sym, x0",
        "flw ft0, sym, zero",
        "flw ft0, sym, sp",
        "fld ft0, sym(a0)",
        "fld ft0, sym",
        "fsd ft0, sym(a0)",
        "flw ft0, sym, a0",
        "fsw ft0, sym, ft0",
    ] {
        let line = format!("{line}\nsym:");
        check_acceptance(&RV64_ALL, &line);
    }
}

#[test]
fn symbol_load_errors() {
    for line in [
        "flw ft0, 5, t0",
        "fld ft0, %hi(sym), t0",
        "fsw ft0, 5, t0",
        "fld ft0, sym, ft1",
        "fld ft0, sym, t0, t1",
    ] {
        assert!(!check_acceptance(&RV64_ALL, line), "{line}\nsym:");
    }
}

#[test]
fn pseudo_instructions() {
    let mut lines = Vec::new();
    for f in ["s", "d", "h", "q"] {
        for stem in ["fmv", "fabs", "fneg"] {
            lines.push(format!("{stem}.{f} ft0, ft1"));
            lines.push(format!("{stem}.{f} fa5, fs11"));
            lines.push(format!("{stem}.{f} f31, f0"));
        }
        for stem in ["fgt", "fge"] {
            lines.push(format!("{stem}.{f} a0, ft1, ft2"));
            lines.push(format!("{stem}.{f} t6, fs11, f3"));
        }
    }
    lines.push("fmv.x.s a0, ft0".to_string());
    lines.push("fmv.s.x ft0, a0".to_string());
    check_lines(&RV64_ALL, &lines);
}

#[test]
fn csr_pseudo_instructions() {
    let source = "
frcsr a0
frrm a1
frflags a2
fscsr a0, a1
fscsr a2
fsrm a0, a1
fsrm a2
fsflags a0, a1
fsflags a2
fsrmi a0, 1
fsrmi 3
fsrmi a1, 31
fsflagsi a0, 3
fsflagsi 5
fsflagsi t0, 0
csrr a0, fcsr
csrr a0, frm
csrr a0, fflags
csrw fcsr, a0
csrwi frm, 2
csrs fflags, a0
csrrw a0, fcsr, a1
";
    check(&RV64_FD, source);
    check(&RV32_F, source);
    check(&RV64_ZFINX, source);
    check(&RV32_ZDINX, source);
    for line in [
        "frcsr",
        "fscsr",
        "fscsr a0, a1, a2",
        "fscsr a0, 3",
        "fsrmi a0, a1",
        "fsrmi a0, 32",
        "fsflagsi 32",
        "fsrm",
        "frrm a0, a1",
        "fsflagsi a0, a1, 1",
    ] {
        assert!(!check_acceptance(&RV64_FD, line), "{line}");
    }
    assert!(!check_acceptance(
        &cfg("rv64i", true, "+m", false),
        "frcsr a0"
    ));
}

// ---------------------------------------------------------------------------
// Zfa
// ---------------------------------------------------------------------------

#[test]
fn fli_constants() {
    let mut lines = Vec::new();
    for (i, value) in FLI_VALUES.iter().enumerate() {
        for f in ["s", "d", "h", "q"] {
            lines.push(format!("fli.{f} {}, {value}", fpr(i)));
        }
    }
    for value in [
        "1",
        "0x1p0",
        "0x1.0p0",
        "0x2p-1",
        "1e0",
        "1.e0",
        ".5",
        "5e-1",
        "0.5e0",
        "1.0E0",
        "- 1.0",
        "-1",
        "Inf",
        "NaN",
        "MIN",
        "0x1.8p1",
        "10.0e-1",
        "1.00000000000000000001",
        "0x1p-16",
        "1.52587890625e-05",
        "65536",
        "65536.0",
        "2.5e0",
    ] {
        let line = format!("fli.s ft0, {value}");
        // Accepted spellings must agree with LLVM one by one.
        check_acceptance(&RV64_ALL, &line);
    }
    check_lines(&RV64_ALL, &lines);
}

#[test]
fn fli_errors() {
    for line in [
        "fli.s ft0, 0",
        "fli.s ft0, 0.0",
        "fli.s ft0, -0.0",
        "fli.s ft0, +1.0",
        "fli.s ft0, 3",
        "fli.s ft0, 0.3",
        "fli.s ft0, -inf",
        "fli.s ft0, -0.25",
        "fli.s ft0, 0.015625",
        "fli.s ft0, 1.0f",
        "fli.s ft0, sym",
        "fli.s ft0, 1.0, rtz",
        "fli.s a0, 1.0",
        "fli.s ft0",
        "fli.s ft0, 6.103515625e-05",
        "fli.h ft0, 0.000015258789",
    ] {
        assert!(!check_acceptance(&RV64_ALL, line), "{line}");
    }
}

#[test]
fn fcvtmod_requires_rtz() {
    for line in [
        "fcvtmod.w.d a0, ft0, rtz",
        "fcvtmod.w.d a0, ft0",
        "fcvtmod.w.d a0, ft0, rne",
        "fcvtmod.w.d a0, ft0, dyn",
        "fcvtmod.w.d a0, ft0, rtz, rtz",
    ] {
        check_acceptance(&RV64_ZFA, line);
        check_acceptance(&RV32_ZFA, line);
    }
}

// ---------------------------------------------------------------------------
// Compressed floating-point instructions
// ---------------------------------------------------------------------------

const COMPRESSIBLE: &str = "
fld fa0, 8(a1)
fld fa0, 0(a1)
fld ft0, 8(a1)
fld fs0, 248(s1)
fld fs0, 256(s1)
fld fs0, 4(s1)
fld fs0, -8(s1)
fld fa0, 8(sp)
fld fa0, 504(sp)
fld fa0, 512(sp)
fld ft0, 8(sp)
fld f31, 0(sp)
fld fa0, 8(t0)
fsd fa0, 8(a1)
fsd fa0, 8(sp)
fsd ft0, 504(sp)
fsd ft0, 508(sp)
fsd ft0, 8(a5)
fsd ft0, 8(a6)
fsd f31, 16(sp)
flw fa0, 8(a1)
flw fa0, 124(a1)
flw fa0, 128(a1)
flw fa0, 4(sp)
flw fa0, 252(sp)
flw fa0, 256(sp)
flw ft0, 4(a1)
fsw fa0, 8(a1)
fsw fa0, 8(sp)
fsw fs1, 252(sp)
fsw ft7, 0(sp)
flw fa5, 2(sp)
fld fa1, %lo(x)(sp)
x:
";

#[test]
fn compressed_loads_and_stores() {
    for (march, mattr, rv64) in [
        ("rv64idc", "+d,+c", true),
        ("rv32idc", "+d,+c", false),
        ("rv32ifc", "+f,+c", false),
        ("rv64ifc", "+f,+c", true),
        ("rv64id_zca_zcd", "+d,+zca,+zcd", true),
        ("rv32id_zca", "+d,+zca", false),
        ("rv32id_zcd", "+d,+zcd", false),
        ("rv32if_zca_zcf", "+f,+zca,+zcf", false),
        ("rv32if_zcf", "+f,+zcf", false),
        ("rv32ifd_zcf", "+f,+d,+zcf", false),
        ("rv32ifd_zcd_zcf", "+f,+d,+zcd,+zcf", false),
        ("rv64id_zcd", "+d,+zcd", true),
        ("rv32ifd_zca_zcf", "+f,+d,+zca,+zcf", false),
    ] {
        let config = cfg(march, rv64, mattr, false);
        let source = if march.contains("zcf") && !march.contains('d') {
            // Without D the double-precision lines are errors.
            COMPRESSIBLE
                .lines()
                .filter(|line| !line.starts_with("fld") && !line.starts_with("fsd"))
                .collect::<Vec<_>>()
                .join("\n")
        } else if !march.contains('d') && !march.contains("rv32idc") {
            COMPRESSIBLE
                .lines()
                .filter(|line| !line.starts_with("fld") && !line.starts_with("fsd"))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            COMPRESSIBLE.to_string()
        };
        check(&config, &source);
    }
}

#[test]
fn explicit_compressed_instructions() {
    let source = "
c.fld fa0, 8(a1)
c.fld fs0, 0(s1)
c.fld f15, 248(a5)
c.fsd fa0, 8(a1)
c.fsd fs1, 248(a5)
c.fldsp fa0, 8(sp)
c.fldsp f31, 504(sp)
c.fldsp ft0, 0(sp)
c.fsdsp fa0, 8(sp)
c.fsdsp f31, 504(sp)
c.fsdsp ft0, 0(sp)
";
    check(&cfg("rv64idc", true, "+d,+c", false), source);
    check(&cfg("rv32idc", false, "+d,+c", false), source);
    check(&cfg("rv64id_zcd", true, "+d,+zcd", false), source);
    let single = "
c.flw fa0, 4(a1)
c.flw f15, 124(a5)
c.fsw fa0, 4(a1)
c.fsw fs1, 124(a5)
c.flwsp fa0, 8(sp)
c.flwsp f31, 252(sp)
c.flwsp ft0, 0(sp)
c.fswsp fa0, 8(sp)
c.fswsp f31, 252(sp)
c.fswsp ft0, 0(sp)
";
    check(&cfg("rv32ifc", false, "+f,+c", false), single);
    check(&cfg("rv32if_zcf", false, "+f,+zcf", false), single);
    for (config, line) in [
        (&RV64_FD, "c.fld fa0, 8(a1)"),
        (
            &cfg("rv32id_zca", false, "+d,+zca", false),
            "c.fld fa0, 8(a1)",
        ),
        (&cfg("rv32ifc", false, "+f,+c", false), "c.fld fa0, 8(a1)"),
        (&cfg("rv64ifc", true, "+f,+c", false), "c.flw fa0, 4(a1)"),
        (&cfg("rv64idc", true, "+d,+c", false), "c.fsw fa0, 4(a1)"),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fld ft0, 8(a1)"),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fld fa0, 8(t0)"),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fld fa0, 4(a1)"),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fld fa0, 256(a1)"),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fldsp fa0, 4(sp)"),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fldsp fa0, 8(a1)"),
        (
            &cfg("rv32idc", false, "+d,+c", false),
            "c.fsdsp fa0, 512(sp)",
        ),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fld a0, 8(a1)"),
        (&cfg("rv32idc", false, "+d,+c", false), "c.fld fa0, 8(fa1)"),
        (&cfg("rv32ifc", false, "+f,+c", false), "c.flwsp fa0, 2(sp)"),
        (&cfg("rv32ifc", false, "+f,+c", false), "c.fsw ft0, 4(a1)"),
    ] {
        assert!(!check_acceptance(config, line), "{} {line}", config.march);
    }
}

#[test]
fn compression_follows_option_rvc() {
    let source = "
fld fa0, 8(sp)
.option norvc
fld fa0, 8(sp)
fsd fa0, 8(sp)
.option rvc
fsd fa0, 8(sp)
.option push
.option norvc
fld fa1, 8(a1)
.option pop
fld fa1, 8(a1)
";
    check(&cfg("rv64idc", true, "+d,+c", false), source);
    check(&cfg("rv32idc", false, "+d,+c", false), source);
    check(&cfg("rv32id_zcd", false, "+d,+zcd", false), source);
    check(
        &cfg("rv32if_zcf", false, "+f,+zcf", false),
        source.replace("fld", "flw").replace("fsd", "fsw").as_str(),
    );
}

#[test]
fn compressible_offsets_from_constants() {
    let source = "
.equ off, 16
.equ big, 600
fld fa0, off(sp)
fld fa0, off + 8(a1)
fld fs0, off * 2(s1)
fsd fa0, big(sp)
fsd fa0, (off + 8)(sp)
flw fa0, off(sp)
fsw fs1, -off(s1)
lbl2:
lbl:
";
    check(&cfg("rv32ifdc", false, "+f,+d,+c", false), source);
    check(&cfg("rv64ifdc", true, "+f,+d,+c", false), source);
}

#[test]
fn compressed_branch_sizes_with_fp_code() {
    // Loop bodies mixing compressed and uncompressed FP instructions
    // exercise the relaxation sizing.
    let source = "
start:
fld fa0, 8(a1)
fadd.d fa0, fa0, fa1
fsd fa0, 8(a1)
fld fa2, 800(a1)
bnez a0, start
flw ft0, far, t0
j start
.space 300
far:
";
    check(&cfg("rv64idc", true, "+d,+c", false), source);
}

// ---------------------------------------------------------------------------
// Extension parsing
// ---------------------------------------------------------------------------

/// `.attribute arch` makes LLVM parse an ISA string, so it is the reference
/// for which ISA strings are valid and for what they imply.
#[test]
fn isa_strings_agree_with_llvm() {
    let cfg = cfg("rv64i", true, "+i", false);
    let _ = cfg;
    for (xlen, isa) in [
        (64, "rv64if"),
        (64, "rv64ifd"),
        (64, "rv64id"),
        (64, "rv64iq"),
        (64, "rv64imafdc"),
        (64, "rv64izfinx"),
        (64, "rv64i_zfinx"),
        (64, "rv64i_zdinx"),
        (64, "rv64i_zhinx"),
        (64, "rv64i_zhinxmin"),
        (64, "rv64if_zfinx"),
        (64, "rv64id_zfinx"),
        (64, "rv64i_zfinx_zfh"),
        (64, "rv64i_zhinx_zfh"),
        (64, "rv64i_zfh"),
        (64, "rv64i_zfhmin"),
        (64, "rv64i_zfa"),
        (64, "rv64i_zfbfmin"),
        (64, "rv64ic_zcd"),
        (64, "rv64i_zcd"),
        (64, "rv64i_zca_zcd"),
        (64, "rv64if_zca_zcf"),
        (64, "rv64i_zcf"),
        (32, "rv32i_zcf"),
        (32, "rv32ifc"),
        (32, "rv32if_zca_zcf"),
        (32, "rv32i_zdinx"),
        (32, "rv32iq"),
        (32, "rv32izfh1p0"),
        (32, "rv32i2p1_f2p2_zicsr2p0"),
    ] {
        let source = format!(".attribute arch, \"{isa}\"");
        let llvm_ok = std::panic::catch_unwind(|| {
            llc_bytes(
                &source,
                &LlcTarget {
                    triple: if xlen == 64 {
                        "riscv64-unknown-elf"
                    } else {
                        "riscv32-unknown-elf"
                    },
                    cpu: None,
                    mattr: Some("+i"),
                    emulation: if xlen == 64 {
                        "elf64lriscv"
                    } else {
                        "elf32lriscv"
                    },
                },
                BASE,
                &[],
            )
        })
        .is_ok();
        let ours = RiscVTarget::from_march(isa).is_ok();
        assert_eq!(
            llvm_ok, ours,
            "ISA string `{isa}`: llvm {llvm_ok}, ours {ours}"
        );
    }
}

#[test]
fn extension_implications() {
    use any_assembler::Extensions as E;
    let ext = |march: &str| target(march).extensions;
    assert!(ext("rv64id").contains(E::F));
    assert!(ext("rv64iq").contains(E::D | E::F));
    assert!(ext("rv64i_zfh").contains(E::ZFHMIN | E::F));
    assert!(ext("rv64i_zfhmin").contains(E::F));
    assert!(ext("rv64i_zfa").contains(E::F));
    assert!(ext("rv64i_zfbfmin").contains(E::F));
    assert!(ext("rv64i_zdinx").contains(E::ZFINX));
    assert!(ext("rv64i_zhinx").contains(E::ZHINXMIN | E::ZFINX));
    assert!(ext("rv64i_zhinxmin").contains(E::ZFINX));
    assert!(ext("rv64i_zcd").contains(E::ZCA | E::D | E::F));
    assert!(ext("rv32i_zcf").contains(E::ZCA | E::F));
    assert!(ext("rv64if").contains(E::ZICSR));
    assert!(ext("rv64i_zfinx").contains(E::ZICSR));
    assert!(ext("rv64g").contains(E::F | E::D));
    assert!(!ext("rv64if").contains(E::D));
    assert!(!ext("rv64ifc").contains(E::ZCF));
}

#[test]
fn extension_errors() {
    for (march, needle) in [
        ("rv64if_zfinx", "incompatible"),
        ("rv64id_zdinx", "incompatible"),
        ("rv64i_zhinx_zfh", "incompatible"),
        ("rv64i_zfinx_zfa", "incompatible"),
        ("rv64i_zcf", "rv32"),
        ("rv64if_zcf", "rv32"),
        ("rv64i_zfx", "unknown"),
    ] {
        match RiscVTarget::from_march(march) {
            Ok(_) => panic!("`{march}` should be rejected"),
            Err(message) => assert!(message.contains(needle), "{march}: {message}"),
        }
    }
    // The CLI-style comma lists share the parsing.
    assert!(any_assembler::Extensions::parse_list("f,zfinx").is_err());
    assert!(any_assembler::Extensions::parse_list("d,zfh,zfa,q,zfinx").is_err());
    assert!(any_assembler::Extensions::parse_list("zdinx,zhinx").is_ok());
}

#[test]
fn option_arch_floating_point() {
    let source = "
.option arch, +f
fadd.s ft0, ft1, ft2
.option arch, +d
fadd.d ft0, ft1, ft2
.option push
.option arch, +zfa
fli.s ft0, 1.0
.option pop
.option arch, +zfh
fadd.h ft0, ft1, ft2
.option arch, +q
fadd.q ft0, ft1, ft2
";
    check(&cfg("rv64i", true, "+f,+d,+zfa,+zfh,+q", false), source);
    check_error(
        ".option arch, +f\n.option arch, +zfinx",
        "rv64i",
        "incompatible",
    );
    check_error(
        ".option arch, +zfinx\n.option arch, +f",
        "rv64i",
        "incompatible",
    );
    check_error("fadd.s ft0, ft1, ft2", "rv64i", "F or Zfinx");
    check_error("fadd.d ft0, ft1, ft2", "rv64if", "D or Zdinx");
    check_error("fadd.q ft0, ft1, ft2", "rv64id", "Q");
    check_error("fadd.h ft0, ft1, ft2", "rv64id_zfhmin", "Zfh");
    check_error("fcvt.l.s a0, ft0", "rv32if", "RV64");
    check_error("fmv.x.d a0, ft0", "rv32id", "RV64");
    check_error("fmvh.x.d a0, ft0", "rv64id_zfa", "RV32");
}

#[test]
fn floating_point_constants_in_other_contexts_are_errors() {
    check_error("addi a0, a0, 1.5", "rv64ifd", "");
    check_error(".word 1.5", "rv64ifd", "");
    check_error("fadd.s ft0, 1.5, ft1", "rv64ifd", "");
}

#[test]
fn symbols_named_like_fp_registers_in_data() {
    // Only operands are registers: labels and directives may use the names.
    check(
        &RV64_FD,
        "ft0:\n.word 1\nfa1:\nfadd.s ft0, ft1, ft2\n.equ f5, 3\n.word f5",
    );
}

// ---------------------------------------------------------------------------
// `.option arch` and the C/Zcd/Zcf implications
// ---------------------------------------------------------------------------

#[test]
fn option_arch_keeps_compressed_fp_forms() {
    let c_d64 = cfg("rv64idc", true, "+d,+c", false);
    let c_f32 = cfg("rv32ifc", false, "+f,+c", false);
    for source in [
        ".option arch, -c\nfld fs0, 0(s0)\nfld fs0, 8(sp)\nc.fld fs0, 8(s0)\nc.fsdsp fs0, 8(sp)",
        ".option arch, -zcd\nfld fs0, 0(s0)\nfsd fs0, 8(sp)",
        ".option arch, -zcd, +c\nfld fs0, 0(s0)",
        ".option arch, -c, +c\nfld fs0, 0(s0)",
        ".option norvc\nfld fs0, 0(s0)\n.option rvc\nfld fs0, 0(s0)\nc.fld fs0, 0(s0)",
    ] {
        check(&c_d64, source);
    }
    for source in [
        ".option arch, -c\nflw fs0, 8(s0)\nc.flw fs0, 8(s0)\nc.fswsp fs0, 4(sp)",
        ".option arch, -zcf\nflw fs0, 0(s0)",
        ".option norvc\nflw fs0, 0(s0)\n.option rvc\nflw fs0, 0(s0)",
    ] {
        check(&c_f32, source);
    }
    // Enabling C afterwards (or F/D under C) brings Zcd/Zcf with it.
    check(
        &cfg("rv64id", true, "+d", false),
        ".option rvc\nfld fs0, 0(s0)\nc.fld fs0, 0(s0)",
    );
    check(
        &cfg("rv64ic", true, "+c", false),
        ".option arch, +d\nfld fs0, 0(s0)",
    );
    check(
        &cfg("rv32ic", false, "+c", false),
        ".option arch, +f\nflw fs0, 0(s0)",
    );
}

#[test]
fn option_arch_dependency_errors() {
    let cd = cfg("rv64idc", true, "+d,+c", false);
    for line in [
        ".option arch, -f",
        ".option arch, -d",
        ".option arch, -zicsr\nfadd.s ft0, ft1, ft2",
        ".option arch, -zicsr",
        ".option arch, -d, -f, +zfinx",
        ".option arch, +zcf",
        ".option arch, -zca",
    ] {
        assert!(!check_acceptance(&cd, line), "{line}");
    }
    assert!(!check_acceptance(
        &cfg("rv64i_zcd", true, "+zcd", false),
        ".option arch, -zca"
    ));
    assert!(!check_acceptance(
        &cfg("rv32i_zcf_zcd", false, "+zcf,+zcd", false),
        ".option arch, -zca"
    ));
    assert!(!check_acceptance(&RV64_ZFINX, ".option arch, -zicsr"));
    assert!(!check_acceptance(
        &cfg("rv64iq", true, "+q", false),
        ".option arch, -d"
    ));
    assert!(!check_acceptance(
        &cfg("rv64i_zfh", true, "+zfh", false),
        ".option arch, -zfhmin"
    ));
    assert!(check_acceptance(
        &cfg("rv32idc", false, "+d,+c", false),
        ".option arch, +zcf"
    ));
}

#[test]
fn real_literal_spellings() {
    for value in [
        "1.",
        "2.",
        "0.5e",
        "1e+",
        "1e-",
        "1e",
        "1.e",
        ".5e",
        "0x.8p0",
        "0x1.p0",
        "0x1p",
        "0x.p0",
        "1e99999",
        "0x1p99999",
        "1.0e+1",
        "1_0.0",
    ] {
        check_acceptance(&RV64_ALL, &format!("fli.s fa0, {value}"));
    }
    check(
        &RV64_ALL,
        "fli.s fa0, 1.\nfli.s fa0, 0x.8p0\nfli.s fa0, 1e+",
    );
}

#[test]
fn leading_zero_fp_registers_and_old_csr_aliases() {
    for line in [
        "fadd.s f08, f1, f2",
        "fadd.s f1, f01, f2",
        "fadd.s f0, f1, f2",
    ] {
        check_acceptance(&RV64_FD, line);
    }
    check(&RV64_FD, "frsr a0\nfssr a0, a1\nfssr a1");
    check(&RV32_ZFINX, "frsr a0\nfssr a0, a1");
}

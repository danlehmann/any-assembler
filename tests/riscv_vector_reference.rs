//! Differential tests for the RISC-V vector extensions against LLVM's
//! integrated assembler (via `llc`, which honours `-mattr`).
//!
//! The instruction tables are swept programmatically: every mnemonic and form
//! is assembled in bulk with many register and immediate combinations, with
//! and without a mask, and compared byte for byte.  Register-overlap rules and
//! extension gating are checked by comparing whether LLVM and this assembler
//! accept each probe line.

mod common;

use any_assembler::{AsmConfig, RiscVTarget, assemble};
use common::{LlcTarget, llc_bytes};

const BASE: u64 = 0x1000;

#[derive(Clone, Copy)]
struct Cfg {
    march: &'static str,
    llc: LlcTarget,
}

const fn cfg(march: &'static str, rv64: bool, mattr: &'static str) -> Cfg {
    Cfg {
        march,
        llc: LlcTarget {
            triple: if rv64 {
                "riscv64-unknown-elf"
            } else {
                "riscv32-unknown-elf"
            },
            cpu: Some(if rv64 { "generic-rv64" } else { "generic-rv32" }),
            mattr: Some(mattr),
            emulation: if rv64 { "elf64lriscv" } else { "elf32lriscv" },
        },
    }
}

const ALL_MATTR: &str = "+v,+zvfh,+zvfbfwma,+zvbb,+zvbc,+zvkg,+zvkned,+zvknhb,+zvksed,+zvksh,+zvkt";
const ALL_MARCH64: &str = "rv64iv_zvfh_zvfbfwma_zvbb_zvbc_zvkg_zvkned_zvknhb_zvksed_zvksh_zvkt";
const ALL_MARCH32: &str = "rv32iv_zvfh_zvfbfwma_zvbb_zvbc_zvkg_zvkned_zvknhb_zvksed_zvksh_zvkt";
const RV64_ALL: Cfg = cfg(ALL_MARCH64, true, ALL_MATTR);
const RV32_ALL: Cfg = cfg(ALL_MARCH32, false, ALL_MATTR);
const RV64_V: Cfg = cfg("rv64iv", true, "+v");
const RV32_V: Cfg = cfg("rv32iv", false, "+v");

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
        Ok(actual) => panic!(
            "mismatch for {}:\n{source}\nexpected: {expected:02x?}\nactual:   {actual:02x?}",
            cfg.march
        ),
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

/// Assert that LLVM and this assembler both reject (or both accept) `line`,
/// and agree on the bytes when they accept it.
fn check_acceptance(cfg: &Cfg, line: &str) -> bool {
    let llvm_bytes = llvm(line, cfg);
    let our_bytes = ours(line, cfg.march);
    assert_eq!(
        llvm_bytes.is_some(),
        our_bytes.is_ok(),
        "{}: acceptance differs for `{line}` (llvm {:02x?}, ours {:02x?})",
        cfg.march,
        llvm_bytes,
        our_bytes
    );
    if let (Some(expected), Ok(actual)) = (&llvm_bytes, &our_bytes) {
        assert_eq!(expected, actual, "{}: bytes differ for `{line}`", cfg.march);
    }
    llvm_bytes.is_some()
}

/// Run `check_acceptance` over many lines on several threads, collecting every
/// disagreement instead of stopping at the first.
fn check_acceptance_all(cfg: &Cfg, lines: &[String]) {
    let failures: Vec<String> = std::thread::scope(|scope| {
        let chunk = lines.len().div_ceil(3).max(1);
        let handles: Vec<_> = lines
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .filter_map(|line| {
                            std::panic::catch_unwind(|| check_acceptance(cfg, line))
                                .err()
                                .map(|payload| {
                                    payload
                                        .downcast_ref::<String>()
                                        .cloned()
                                        .unwrap_or_else(|| format!("panic on `{line}`"))
                                })
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap_or_default())
            .collect()
    });
    assert!(
        failures.is_empty(),
        "{} disagreements for {}:\n{}",
        failures.len(),
        cfg.march,
        failures
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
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
// Instruction universe
// ---------------------------------------------------------------------------

/// How a mask appears in an instruction.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mask {
    /// An optional `v0.t`.
    Optional,
    /// No mask operand.
    No,
    /// A mandatory `v0`.
    Carry,
}

/// An instruction under test.  Shape letters: `D` destination vector, `S`
/// vs2, `T` vs1, `X` integer source, `F` floating-point source, `I` simm5,
/// `U` uimm5, `W` uimm6, `Y` integer destination, `G` floating-point
/// destination, `M` memory operand `(rs1)`, `R` stride register.
#[derive(Clone)]
struct Insn {
    name: String,
    shape: String,
    mask: Mask,
}

fn insn(name: impl Into<String>, shape: &str, mask: Mask) -> Insn {
    Insn {
        name: name.into(),
        shape: shape.to_string(),
        mask,
    }
}

const FMA: &[&str] = &[
    "vmadd",
    "vnmsub",
    "vmacc",
    "vnmsac",
    "vwmaccu",
    "vwmacc",
    "vwmaccus",
    "vwmaccsu",
    "vfmadd",
    "vfnmadd",
    "vfmsub",
    "vfnmsub",
    "vfmacc",
    "vfnmacc",
    "vfmsac",
    "vfnmsac",
    "vfwmacc",
    "vfwnmacc",
    "vfwmsac",
    "vfwnmsac",
    "vfwmaccbf16",
];

const UIMM: &[&str] = &[
    "vsll",
    "vsrl",
    "vsra",
    "vssrl",
    "vssra",
    "vnsrl",
    "vnsra",
    "vnclipu",
    "vnclip",
    "vslideup",
    "vslidedown",
    "vrgather",
    "vwsll",
];

fn arithmetic(v: &mut Vec<Insn>, stems_forms: &[(&str, &str)], mask: Mask) {
    for (stem, forms) in stems_forms {
        for form in forms.split_whitespace() {
            let fma = FMA.contains(stem);
            let scalar = match form {
                "vv" | "wv" | "vs" | "mm" | "vm" | "vvm" => 'T',
                "vx" | "wx" | "vxm" => 'X',
                "vf" | "wf" | "vfm" => 'F',
                "vi" | "wi" | "vim" if UIMM.contains(stem) => 'U',
                "vi" | "wi" | "vim" if *stem == "vror" => 'W',
                "vi" | "wi" | "vim" => 'I',
                other => panic!("bad form {other}"),
            };
            let shape = if fma {
                format!("D{scalar}S")
            } else {
                format!("DS{scalar}")
            };
            let mask = if form.ends_with('m') && form != "vm" && form != "mm" && mask != Mask::No {
                Mask::Carry
            } else {
                mask
            };
            v.push(insn(format!("{stem}.{form}"), &shape, mask));
        }
    }
}

fn universe() -> Vec<Insn> {
    use Mask::{Carry, No, Optional};
    let mut v = Vec::new();
    arithmetic(
        &mut v,
        &[
            ("vadd", "vv vx vi"),
            ("vsub", "vv vx"),
            ("vrsub", "vx vi"),
            ("vminu", "vv vx"),
            ("vmin", "vv vx"),
            ("vmaxu", "vv vx"),
            ("vmax", "vv vx"),
            ("vand", "vv vx vi"),
            ("vor", "vv vx vi"),
            ("vxor", "vv vx vi"),
            ("vrgather", "vv vx vi"),
            ("vrgatherei16", "vv"),
            ("vslideup", "vx vi"),
            ("vslidedown", "vx vi"),
            ("vmseq", "vv vx vi"),
            ("vmsne", "vv vx vi"),
            ("vmsltu", "vv vx"),
            ("vmslt", "vv vx"),
            ("vmsleu", "vv vx vi"),
            ("vmsle", "vv vx vi"),
            ("vmsgtu", "vx vi"),
            ("vmsgt", "vx vi"),
            ("vsaddu", "vv vx vi"),
            ("vsadd", "vv vx vi"),
            ("vssubu", "vv vx"),
            ("vssub", "vv vx"),
            ("vsll", "vv vx vi"),
            ("vsmul", "vv vx"),
            ("vsrl", "vv vx vi"),
            ("vsra", "vv vx vi"),
            ("vssrl", "vv vx vi"),
            ("vssra", "vv vx vi"),
            ("vnsrl", "wv wx wi"),
            ("vnsra", "wv wx wi"),
            ("vnclipu", "wv wx wi"),
            ("vnclip", "wv wx wi"),
            ("vwredsumu", "vs"),
            ("vwredsum", "vs"),
            ("vredsum", "vs"),
            ("vredand", "vs"),
            ("vredor", "vs"),
            ("vredxor", "vs"),
            ("vredminu", "vs"),
            ("vredmin", "vs"),
            ("vredmaxu", "vs"),
            ("vredmax", "vs"),
            ("vaaddu", "vv vx"),
            ("vaadd", "vv vx"),
            ("vasubu", "vv vx"),
            ("vasub", "vv vx"),
            ("vslide1up", "vx"),
            ("vslide1down", "vx"),
            ("vdivu", "vv vx"),
            ("vdiv", "vv vx"),
            ("vremu", "vv vx"),
            ("vrem", "vv vx"),
            ("vmulhu", "vv vx"),
            ("vmul", "vv vx"),
            ("vmulhsu", "vv vx"),
            ("vmulh", "vv vx"),
            ("vmadd", "vv vx"),
            ("vnmsub", "vv vx"),
            ("vmacc", "vv vx"),
            ("vnmsac", "vv vx"),
            ("vwaddu", "vv vx wv wx"),
            ("vwadd", "vv vx wv wx"),
            ("vwsubu", "vv vx wv wx"),
            ("vwsub", "vv vx wv wx"),
            ("vwmulu", "vv vx"),
            ("vwmulsu", "vv vx"),
            ("vwmul", "vv vx"),
            ("vwmaccu", "vv vx"),
            ("vwmacc", "vv vx"),
            ("vwmaccus", "vx"),
            ("vwmaccsu", "vv vx"),
            ("vfadd", "vv vf"),
            ("vfredusum", "vs"),
            ("vfsub", "vv vf"),
            ("vfredosum", "vs"),
            ("vfmin", "vv vf"),
            ("vfredmin", "vs"),
            ("vfmax", "vv vf"),
            ("vfredmax", "vs"),
            ("vfsgnj", "vv vf"),
            ("vfsgnjn", "vv vf"),
            ("vfsgnjx", "vv vf"),
            ("vfslide1up", "vf"),
            ("vfslide1down", "vf"),
            ("vmfeq", "vv vf"),
            ("vmfle", "vv vf"),
            ("vmflt", "vv vf"),
            ("vmfne", "vv vf"),
            ("vmfgt", "vf"),
            ("vmfge", "vf"),
            ("vfdiv", "vv vf"),
            ("vfrdiv", "vf"),
            ("vfmul", "vv vf"),
            ("vfrsub", "vf"),
            ("vfmadd", "vv vf"),
            ("vfnmadd", "vv vf"),
            ("vfmsub", "vv vf"),
            ("vfnmsub", "vv vf"),
            ("vfmacc", "vv vf"),
            ("vfnmacc", "vv vf"),
            ("vfmsac", "vv vf"),
            ("vfnmsac", "vv vf"),
            ("vfwadd", "vv vf wv wf"),
            ("vfwredusum", "vs"),
            ("vfwsub", "vv vf wv wf"),
            ("vfwredosum", "vs"),
            ("vfwmul", "vv vf"),
            ("vfwmacc", "vv vf"),
            ("vfwnmacc", "vv vf"),
            ("vfwmsac", "vv vf"),
            ("vfwnmsac", "vv vf"),
            ("vfwmaccbf16", "vv vf"),
            ("vandn", "vv vx"),
            ("vrol", "vv vx"),
            ("vror", "vv vx vi"),
            ("vwsll", "vv vx vi"),
            ("vclmul", "vv vx"),
            ("vclmulh", "vv vx"),
        ],
        Optional,
    );
    arithmetic(
        &mut v,
        &[
            ("vadc", "vvm vxm vim"),
            ("vsbc", "vvm vxm"),
            ("vmerge", "vvm vxm vim"),
            ("vfmerge", "vfm"),
            ("vmadc", "vvm vxm vim"),
            ("vmsbc", "vvm vxm"),
        ],
        Carry,
    );
    arithmetic(
        &mut v,
        &[
            ("vmadc", "vv vx vi"),
            ("vmsbc", "vv vx"),
            ("vmandn", "mm"),
            ("vmand", "mm"),
            ("vmor", "mm"),
            ("vmxor", "mm"),
            ("vmorn", "mm"),
            ("vmnand", "mm"),
            ("vmnor", "mm"),
            ("vmxnor", "mm"),
            ("vcompress", "vm"),
            ("vghsh", "vv"),
            ("vsha2ms", "vv"),
            ("vsha2ch", "vv"),
            ("vsha2cl", "vv"),
            ("vsm3me", "vv"),
        ],
        No,
    );
    for name in [
        "vfcvt.xu.f.v",
        "vfcvt.x.f.v",
        "vfcvt.f.xu.v",
        "vfcvt.f.x.v",
        "vfcvt.rtz.xu.f.v",
        "vfcvt.rtz.x.f.v",
        "vfwcvt.xu.f.v",
        "vfwcvt.x.f.v",
        "vfwcvt.f.xu.v",
        "vfwcvt.f.x.v",
        "vfwcvt.f.f.v",
        "vfwcvt.rtz.xu.f.v",
        "vfwcvt.rtz.x.f.v",
        "vfncvt.xu.f.w",
        "vfncvt.x.f.w",
        "vfncvt.f.xu.w",
        "vfncvt.f.x.w",
        "vfncvt.f.f.w",
        "vfncvt.rod.f.f.w",
        "vfncvt.rtz.xu.f.w",
        "vfncvt.rtz.x.f.w",
        "vfwcvtbf16.f.f.v",
        "vfncvtbf16.f.f.w",
        "vfsqrt.v",
        "vfrsqrt7.v",
        "vfrec7.v",
        "vfclass.v",
        "vzext.vf2",
        "vzext.vf4",
        "vzext.vf8",
        "vsext.vf2",
        "vsext.vf4",
        "vsext.vf8",
        "vmsbf.m",
        "vmsof.m",
        "vmsif.m",
        "viota.m",
        "vbrev8.v",
        "vrev8.v",
        "vbrev.v",
        "vclz.v",
        "vctz.v",
        "vcpop.v",
        "vfneg.v",
        "vfabs.v",
        "vnot.v",
        "vneg.v",
        "vwcvt.x.x.v",
        "vwcvtu.x.x.v",
        "vncvt.x.x.w",
    ] {
        v.push(insn(name, "DS", Optional));
    }
    v.push(insn("vid.v", "D", Optional));
    for name in [
        "vgmul.vv",
        "vaesdm.vv",
        "vaesdf.vv",
        "vaesem.vv",
        "vaesef.vv",
        "vaesdm.vs",
        "vaesdf.vs",
        "vaesem.vs",
        "vaesef.vs",
        "vaesz.vs",
        "vsm4r.vv",
        "vsm4r.vs",
        "vmmv.m",
        "vmnot.m",
    ] {
        v.push(insn(name, "DS", No));
    }
    for name in ["vaeskf1.vi", "vaeskf2.vi", "vsm4k.vi", "vsm3c.vi"] {
        v.push(insn(name, "DSU", No));
    }
    for name in ["vmclr.m", "vmset.m"] {
        v.push(insn(name, "D", No));
    }
    for name in [
        "vmsgt.vv",
        "vmsgtu.vv",
        "vmsge.vv",
        "vmsgeu.vv",
        "vmfgt.vv",
        "vmfge.vv",
    ] {
        v.push(insn(name, "DST", Optional));
    }
    // Scalar moves.
    v.push(insn("vmv.x.s", "YS", No));
    v.push(insn("vcpop.m", "YS", Optional));
    v.push(insn("vpopc.m", "YS", Optional));
    v.push(insn("vfirst.m", "YS", Optional));
    v.push(insn("vmv.s.x", "DX", No));
    v.push(insn("vfmv.f.s", "GS", No));
    v.push(insn("vfmv.s.f", "DF", No));
    v.push(insn("vmv.v.v", "DT", No));
    v.push(insn("vmv.v.x", "DX", No));
    v.push(insn("vmv.v.i", "DI", No));
    v.push(insn("vfmv.v.f", "DF", No));
    for name in ["vmv1r.v", "vmv2r.v", "vmv4r.v", "vmv8r.v"] {
        v.push(insn(name, "DS", No));
    }
    for (name, real) in [
        ("vfredsum.vs", "vfredusum.vs"),
        ("vfwredsum.vs", "vfwredusum.vs"),
    ] {
        let _ = real;
        v.push(insn(name, "DST", Optional));
    }
    for name in ["vmandnot.mm", "vmornot.mm"] {
        v.push(insn(name, "DST", No));
    }
    let _ = Carry;
    v
}

fn memory_universe() -> Vec<Insn> {
    use Mask::{No, Optional};
    let mut v = Vec::new();
    for eew in [8, 16, 32, 64] {
        v.push(insn(format!("vle{eew}.v"), "DM", Optional));
        v.push(insn(format!("vle{eew}ff.v"), "DM", Optional));
        v.push(insn(format!("vse{eew}.v"), "DM", Optional));
        v.push(insn(format!("vlse{eew}.v"), "DMR", Optional));
        v.push(insn(format!("vsse{eew}.v"), "DMR", Optional));
        for kind in ["lux", "lox", "sux", "sox"] {
            v.push(insn(format!("v{kind}ei{eew}.v"), "DMS", Optional));
        }
        for regs in [1, 2, 4, 8] {
            v.push(insn(format!("vl{regs}re{eew}.v"), "DM", No));
        }
        for nf in 2..=8 {
            v.push(insn(format!("vlseg{nf}e{eew}.v"), "DM", Optional));
            v.push(insn(format!("vlseg{nf}e{eew}ff.v"), "DM", Optional));
            v.push(insn(format!("vsseg{nf}e{eew}.v"), "DM", Optional));
            v.push(insn(format!("vlsseg{nf}e{eew}.v"), "DMR", Optional));
            v.push(insn(format!("vssseg{nf}e{eew}.v"), "DMR", Optional));
            for kind in ["lux", "lox", "sux", "sox"] {
                v.push(insn(format!("v{kind}seg{nf}ei{eew}.v"), "DMS", Optional));
            }
        }
    }
    for name in ["vlm.v", "vsm.v", "vle1.v", "vse1.v"] {
        v.push(insn(name, "DM", No));
    }
    for regs in [1, 2, 4, 8] {
        v.push(insn(format!("vl{regs}r.v"), "DM", No));
        v.push(insn(format!("vs{regs}r.v"), "DM", No));
    }
    v
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

const X_NAMES: [&str; 32] = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4",
    "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4",
    "t5", "t6",
];

const F_NAMES: [&str; 32] = [
    "ft0", "ft1", "ft2", "ft3", "ft4", "ft5", "ft6", "ft7", "fs0", "fs1", "fa0", "fa1", "fa2",
    "fa3", "fa4", "fa5", "fa6", "fa7", "fs2", "fs3", "fs4", "fs5", "fs6", "fs7", "fs8", "fs9",
    "fs10", "fs11", "ft8", "ft9", "ft10", "ft11",
];

const SIMM: [i32; 8] = [-16, -1, 0, 1, 7, 15, -8, 5];
const UIMM5: [u32; 8] = [0, 1, 31, 8, 16, 7, 30, 3];
const UIMM6: [u32; 8] = [0, 32, 63, 1, 31, 40, 33, 5];

/// Register numbers for iteration `i`: `vd`, `vs2` and `vs1` are distinct and
/// `vd` is never `v0`.
fn regs(i: usize) -> (usize, usize, usize) {
    let vd = 1 + (i * 5) % 31;
    (vd, (vd + 7) % 32, (vd + 13) % 32)
}

/// The register-group alignment of whole-register instructions.
fn alignment(name: &str) -> usize {
    let digit = |prefix: &str, suffix: &str| {
        name.strip_prefix(prefix)
            .and_then(|rest| rest.split(suffix).next())
            .and_then(|n| n.parse::<usize>().ok())
    };
    if name.starts_with("vmv") && name.ends_with("r.v") {
        return digit("vmv", "r.v").unwrap_or(1);
    }
    if name.starts_with("vl") && name.contains('r') && !name.contains("seg") {
        return digit("vl", "r").unwrap_or(1);
    }
    if name.starts_with("vs") && name.ends_with("r.v") {
        return digit("vs", "r").unwrap_or(1);
    }
    1
}

fn render(insn: &Insn, i: usize, masked: bool) -> String {
    let (vd, vs2, vs1) = regs(i);
    let align = alignment(&insn.name);
    let (vd, vs2) = (vd / align * align, vs2 / align * align);
    // The index of a segment load must lie outside the destination tuple.
    let vs2 = if insn.name.contains("seg") && insn.name.contains("ei") {
        (vd + 8) % 32
    } else {
        vs2
    };
    let x = |n: usize| X_NAMES[(n * 3 + 1) % 32].to_string();
    let mut ops = Vec::new();
    for (k, c) in insn.shape.chars().enumerate() {
        let n = i + k;
        ops.push(match c {
            'D' => format!("v{vd}"),
            'S' => format!("v{vs2}"),
            'T' => format!("v{vs1}"),
            'X' => x(n),
            'R' => x(n + 5),
            'F' => F_NAMES[(n * 7 + 3) % 32].to_string(),
            'I' => SIMM[n % 8].to_string(),
            'U' => UIMM5[n % 8].to_string(),
            'W' => UIMM6[n % 8].to_string(),
            'Y' => x(n),
            'G' => F_NAMES[(n * 5 + 2) % 32].to_string(),
            'M' => match n % 3 {
                0 => format!("({})", X_NAMES[(n * 3 + 2) % 32]),
                1 => format!("0({})", X_NAMES[(n * 3 + 2) % 32]),
                _ => format!("(x{})", (n * 3 + 2) % 32),
            },
            other => panic!("bad shape {other}"),
        });
    }
    match insn.mask {
        Mask::Carry => ops.push("v0".to_string()),
        Mask::Optional if masked => ops.push("v0.t".to_string()),
        _ => {}
    }
    format!("{} {}", insn.name, ops.join(", "))
}

/// Sweep `insns` for `rounds` register combinations, in chunks.
fn sweep(cfg: &Cfg, insns: &[Insn], rounds: usize) {
    let mut lines = Vec::new();
    for (index, insn) in insns.iter().enumerate() {
        for round in 0..rounds {
            let i = index * 3 + round * 11;
            lines.push(render(insn, i, false));
            if insn.mask == Mask::Optional {
                lines.push(render(insn, i + 1, true));
            }
        }
    }
    for chunk in lines.chunks(400) {
        check_lines(cfg, chunk);
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn arithmetic_rv64() {
    sweep(&RV64_ALL, &universe(), 3);
}

#[test]
fn arithmetic_rv32() {
    sweep(&RV32_ALL, &universe(), 1);
}

#[test]
fn memory_rv64() {
    sweep(&RV64_ALL, &memory_universe(), 2);
}

#[test]
fn memory_rv32() {
    // 64-bit index elements need RV64: both assemblers reject them.
    let (wide, narrow): (Vec<_>, Vec<_>) = memory_universe()
        .into_iter()
        .partition(|insn| insn.name.contains("ei64"));
    sweep(&RV32_ALL, &narrow, 1);
    let lines: Vec<String> = wide
        .iter()
        .enumerate()
        .map(|(i, insn)| render(insn, i, false))
        .collect();
    for line in &lines {
        assert!(
            ours(line, RV32_ALL.march).is_err(),
            "RV32 accepted `{line}`"
        );
    }
    check_acceptance_all(&RV32_ALL, &lines);
}

/// Probe lines for destination/source overlap: `vd == vs2`, `vd == vs1`, a
/// masked `v0` destination and an unmasked `v0` destination.
fn overlap_lines(insns: &[Insn]) -> Vec<String> {
    let mut lines = Vec::new();
    for insn in insns {
        let render_with = |vd: usize, vs2: usize, vs1: usize, masked: bool| {
            let mut copy = insn.clone();
            copy.shape = insn.shape.clone();
            let line = render(&copy, 40, masked);
            // Replace the registers rendered for iteration 40.
            let (d, s, t) = regs(40);
            let mut out = Vec::new();
            for token in line.split(' ') {
                let bare = token.trim_end_matches(',');
                let suffix = &token[bare.len()..];
                let replaced = if bare == format!("v{d}") {
                    format!("v{vd}")
                } else if bare == format!("v{s}") {
                    format!("v{vs2}")
                } else if bare == format!("v{t}") {
                    format!("v{vs1}")
                } else {
                    bare.to_string()
                };
                out.push(format!("{replaced}{suffix}"));
            }
            out.join(" ")
        };
        let has = |c: char| insn.shape.contains(c);
        if has('S') {
            lines.push(render_with(8, 8, 12, false));
        }
        if has('T') {
            lines.push(render_with(12, 8, 12, false));
        }
        lines.push(render_with(0, 8, 12, true));
        lines.push(render_with(0, 8, 12, false));
        lines.push(render_with(4, 8, 4, false));
    }
    lines
}

#[test]
fn register_overlap_constraints() {
    let mut insns = universe();
    insns.extend(
        memory_universe()
            .into_iter()
            .filter(|i| i.name.contains("2e")),
    );
    check_acceptance_all(&RV64_ALL, &overlap_lines(&insns));
}

#[test]
fn register_overlap_constraints_memory_segments() {
    let insns: Vec<_> = memory_universe()
        .into_iter()
        .filter(|i| i.name.contains("seg3") || i.name.contains("seg8e"))
        .collect();
    check_acceptance_all(&RV64_ALL, &overlap_lines(&insns));
}

#[test]
fn immediates_and_scalar_operand_errors() {
    let cfg = RV64_ALL;
    let mut lines = Vec::new();
    for name in [
        "vadd", "vrsub", "vand", "vor", "vxor", "vsaddu", "vsadd", "vmseq", "vmsne", "vmsleu",
        "vmsle", "vmsgtu", "vmsgt", "vmadc", "vmerge", "vadc",
    ] {
        for imm in [-17, -16, 15, 16, 31, 32, 100] {
            let extra = if matches!(name, "vmerge" | "vadc") {
                ", v0"
            } else {
                ""
            };
            let form = if matches!(name, "vmerge" | "vadc") {
                "vim"
            } else {
                "vi"
            };
            lines.push(format!("{name}.{form} v4, v8, {imm}{extra}"));
        }
    }
    for name in [
        "vsll",
        "vsrl",
        "vsra",
        "vssrl",
        "vssra",
        "vnsrl",
        "vnsra",
        "vnclipu",
        "vnclip",
        "vslideup",
        "vslidedown",
        "vrgather",
        "vwsll",
        "vaeskf1",
        "vaeskf2",
        "vsm4k",
        "vsm3c",
        "vror",
    ] {
        let form = if name.starts_with("vn") { "wi" } else { "vi" };
        for imm in [-1, 0, 31, 32, 63, 64] {
            lines.push(format!("{name}.{form} v4, v8, {imm}"));
        }
    }
    // Wrong operand classes.
    for line in [
        "vadd.vv v1, v2, a0",
        "vadd.vx v1, v2, v3",
        "vadd.vx v1, v2, fa0",
        "vfadd.vf v1, v2, a0",
        "vfadd.vv v1, v2, fa0",
        "vadd.vv a0, v2, v3",
        "vadd.vv v1, v2",
        "vadd.vv v1, v2, v3, v4",
        "vadd.vv v1, v2, v3, v0",
        "vadd.vv v1, v2, v3, v0.t, v0.t",
        "vadd.vv v1, v2, v0.t, v3",
        "vadc.vvm v1, v2, v3",
        "vadc.vvm v1, v2, v3, v0.t",
        "vadc.vvm v1, v2, v3, v1",
        "vmerge.vvm v0, v2, v3, v0",
        "vmerge.vvm v1, v2, v3, v0",
        "vmv.v.v v1, v2, v0.t",
        "vmv.x.s a0, v2, v0.t",
        "vmv.x.s v0, v2",
        "vcpop.m a0, v2, v0.t",
        "vmv1r.v v1, v2, v0.t",
        "vid.v v1, v0.t",
        "vid.v v0, v0.t",
        "vid.v v0",
        "viota.m v0, v2, v0.t",
        "vmsbf.m v2, v2",
        "vmsbf.m v0, v2, v0.t",
        "vmseq.vv v0, v2, v3, v0.t",
        "vredsum.vs v0, v2, v3, v0.t",
        "vfirst.m v1, v2",
        "vzext.vf2 v2, v2",
        "vzext.vf2 v0, v2, v0.t",
        "vcompress.vm v0, v2, v3",
        "vcompress.vm v2, v2, v3",
        "vcompress.vm v1, v2, v2",
        "vcompress.vm v1, v2, v3, v0.t",
        "vrgather.vv v2, v2, v3",
        "vrgatherei16.vv v3, v2, v3",
        "vslideup.vx v2, v2, a0",
        "vslide1up.vx v2, v2, a0",
        "vslidedown.vx v2, v2, a0",
        "vwadd.vv v2, v2, v3",
        "vwadd.wv v2, v2, v3",
        "vwadd.wv v3, v2, v3",
        "vwadd.wx v2, v2, a0",
        "vwmacc.vx v2, a0, v2",
        "vwmacc.vv v2, v3, v2",
        "vnsrl.wv v2, v2, v3",
        "vnsrl.wv v0, v2, v3, v0.t",
        "vle8.v v0, (a0), v0.t",
        "vle8.v v0, (a0)",
        "vle8.v v1, (a0), v1.t",
        "vle8.v v1, 4(a0)",
        "vle8.v v1, 0(a0)",
        "vle8.v v1, a0",
        "vle8.v v1, (a0), v0",
        "vlse8.v v1, (a0)",
        "vlse8.v v1, (a0), v2",
        "vluxei8.v v1, (a0), a1",
        "vlm.v v1, (a0), v0.t",
        "vl1re8.v v1, (a0), v0.t",
        "vs1r.v v1, (a0), v0.t",
        "vlseg1e8.v v1, (a0)",
        "vlseg9e8.v v1, (a0)",
        "vl3r.v v1, (a0)",
        "vs3r.v v1, (a0)",
        "vs1re8.v v1, (a0)",
        "vl1re128.v v1, (a0)",
        "vle128.v v1, (a0)",
        "vlb.v v1, (a0)",
        "vle8.v V1, (a0)",
        "vadd.vv V1, v2, v3",
        "VADD.VV v1, v2, v3",
        "vadd.vv v01, v2, v3",
        "vadd.vv v32, v2, v3",
        "vadd.vv v1, v2, v3 # comment",
        "vmv.v.i v1, 16",
        "vmv.v.i v1, -16",
        "vmv.v.x v1, a0, v0.t",
        "vfmv.v.f v1, fa0",
        "vfmv.s.f v1, fa0",
        "vfmv.f.s fa0, v1",
        "vmv.s.x v1, a0",
        "vmv.s.x v0, a0",
        "vmv.x.s a0, v0",
        "vmv2r.v v2, v2",
        "vmv2r.v v1, v2",
        "vmv8r.v v8, v8",
        "vmv.v.v v0, v1",
        "vnot.v v1, v1",
        "vnot.v v0, v1, v0.t",
        "vneg.v v1, v1",
        "vwcvt.x.x.v v2, v2",
        "vwcvt.x.x.v v0, v2, v0.t",
        "vncvt.x.x.w v2, v2",
        "vmmv.m v1, v1",
        "vmclr.m v0",
        "vmset.m v0",
        "vmnot.m v0, v1",
        "vfneg.v v0, v1, v0.t",
        "vfabs.v v1, v1",
        "vmsgt.vv v1, v2, v3, v0.t",
        "vmsgt.vv v0, v2, v3, v0.t",
        "vmsge.vv v1, v1, v3",
        "vmfgt.vv v1, v2, v3",
        "vmandnot.mm v1, v2, v3",
        "vmornot.mm v1, v2, v3",
        "vmand.mm v1, v2, v3, v0.t",
        "vmand.mm v0, v2, v3",
        "vpopc.m a0, v1",
        "vfredsum.vs v1, v2, v3",
        "vfwredsum.vs v1, v2, v3",
        "vfredusum.vs v0, v2, v3, v0.t",
    ] {
        lines.push(line.to_string());
    }
    check_acceptance_all(&cfg, &lines);
}

#[test]
fn compare_aliases_and_macros() {
    let cfg = RV64_V;
    let mut lines = Vec::new();
    for name in ["vmslt.vi", "vmsltu.vi", "vmsge.vi", "vmsgeu.vi"] {
        for imm in [-17, -16, -15, -1, 0, 1, 5, 15, 16, 17] {
            lines.push(format!("{name} v1, v2, {imm}"));
            lines.push(format!("{name} v1, v2, {imm}, v0.t"));
        }
        lines.push(format!("{name} v0, v2, 3, v0.t"));
        lines.push(format!("{name} v0, v2, 0, v0.t"));
        lines.push(format!("{name} v0, v2, 3"));
        lines.push(format!("{name} v2, v2, 3"));
        lines.push(format!("{name} v2, v2, 0"));
    }
    for name in ["vmsge.vx", "vmsgeu.vx"] {
        for (vd, va) in [(1, 2), (0, 2), (3, 3), (4, 1), (31, 30)] {
            lines.push(format!("{name} v{vd}, v{va}, a0"));
            lines.push(format!("{name} v{vd}, v{va}, a0, v0.t"));
            for vt in [0, 1, 2, 3, 4, 9, 31] {
                lines.push(format!("{name} v{vd}, v{va}, a0, v0.t, v{vt}"));
            }
        }
        lines.push(format!("{name} v1, v2, a0, v9"));
        lines.push(format!("{name} v1, v2, a0, v0.t, v9, v8"));
        lines.push(format!("{name} v1, v2, v3"));
        lines.push(format!("{name} v1, v2, 3"));
        lines.push(format!("{name} v1, v2, a0, v1.t"));
    }
    check_acceptance_all(&cfg, &lines);
    // Macro sizes: the following label must land after the expansion.
    check(
        &cfg,
        "vmsge.vx v1, v2, a0\nvmsge.vx v1, v2, a0, v0.t\nvmsge.vx v0, v2, a0, v0.t, v9\n\
         vmsgeu.vx v1, v2, a0, v0.t, v9\nl: vadd.vv v1, v2, v3\nj l\n",
    );
}

#[test]
fn vsetvl_forms() {
    let mut lines = Vec::new();
    let sews = [
        "e8", "e16", "e32", "e64", "e8alt", "e16alt", "e32alt", "e128", "E8", "e1",
    ];
    let lmuls = [
        "m1", "m2", "m4", "m8", "mf2", "mf4", "mf8", "mf16", "m3", "M1", "f2",
    ];
    for sew in sews {
        lines.push(format!("vsetvli a0, a1, {sew}"));
        for lmul in lmuls {
            lines.push(format!("vsetvli a0, a1, {sew}, {lmul}"));
            for tail in ["ta", "tu", "ma", "mu", "tma", "TA"] {
                lines.push(format!("vsetvli a0, a1, {sew}, {lmul}, {tail}"));
                lines.push(format!("vsetivli a0, 7, {sew}, {lmul}, {tail}"));
            }
            for (tail, mask) in [
                ("ta", "ma"),
                ("ta", "mu"),
                ("tu", "ma"),
                ("tu", "mu"),
                ("ma", "ta"),
                ("mu", "tu"),
            ] {
                lines.push(format!("vsetvli a0, a1, {sew}, {lmul}, {tail}, {mask}"));
                lines.push(format!("vsetivli t0, 31, {sew}, {lmul}, {tail}, {mask}"));
            }
        }
        for tail in ["ta", "tu", "ma", "mu"] {
            lines.push(format!("vsetvli a0, a1, {sew}, {tail}"));
        }
        lines.push(format!("vsetvli a0, a1, {sew}, ta, ma"));
        lines.push(format!("vsetvli a0, a1, {sew}, ma, ta"));
        lines.push(format!("vsetvli a0, a1, {sew}, m1, ta, ma, ta"));
        lines.push(format!("vsetvli a0, a1, m1, {sew}"));
    }
    for imm in [
        "0", "1", "0xd0", "255", "256", "1023", "1024", "2047", "2048", "-1", "1+2", "0x1ff",
    ] {
        lines.push(format!("vsetvli a0, a1, {imm}"));
        lines.push(format!("vsetivli a0, 3, {imm}"));
    }
    for uimm in ["0", "1", "31", "32", "-1", "a1", "1+1"] {
        lines.push(format!("vsetivli a0, {uimm}, e32, m2, ta, ma"));
    }
    for regs in [
        "a0, a1, a2",
        "zero, zero, a2",
        "x0, x0, x31",
        "t6, s11, s0",
        "a0, a1",
        "a0, a1, a2, a3",
        "a0, v1, a2",
        "a0, a1, v2",
    ] {
        lines.push(format!("vsetvl {regs}"));
        lines.push(format!("vsetvli {regs}, e8, m1"));
    }
    for rd in ["a0", "zero", "x0", "t6"] {
        for rs in ["a1", "zero", "x31"] {
            lines.push(format!("vsetvli {rd}, {rs}, e32, m1, ta, ma"));
        }
    }
    lines.push("vsetvli a0, a1".to_string());
    lines.push("vsetivli a0, 3".to_string());
    lines.push("vsetvli a0, a1, e8 , m1 , ta , ma".to_string());
    check_acceptance_all(&RV64_V, &lines);
    check_acceptance_all(&RV32_V, &lines[..lines.len().min(400)]);
}

#[test]
fn csr_names() {
    let cfg = RV64_V;
    let mut lines = Vec::new();
    for csr in ["vstart", "vxsat", "vxrm", "vcsr", "vl", "vtype", "vlenb"] {
        lines.push(format!("csrr a0, {csr}"));
        lines.push(format!("csrw {csr}, a0"));
    }
    check_acceptance_all(&cfg, &lines);
}

/// Each extension configuration: ISA string, LLVM `-mattr`.
const GATING: &[(&str, &str)] = &[
    ("rv64i_zve32x", "+zve32x"),
    ("rv64i_zve32f", "+zve32f"),
    ("rv64i_zve64x", "+zve64x"),
    ("rv64i_zve64f", "+zve64f"),
    ("rv64i_zve64d", "+zve64d"),
    ("rv64iv", "+v"),
    ("rv64iv_zvfh", "+v,+zvfh"),
    ("rv64i_zve32f_zvfhmin", "+zve32f,+zvfhmin"),
    ("rv64i_zvfhmin", "+zvfhmin"),
    ("rv64i_zvfbfmin", "+zvfbfmin"),
    ("rv64i_zvfbfwma", "+zvfbfwma"),
    ("rv64i_zvbb", "+zvbb"),
    ("rv64i_zvkb", "+zvkb"),
    ("rv64i_zvbc", "+zvbc"),
    ("rv64i_zvkg", "+zvkg"),
    ("rv64i_zvkned", "+zvkned"),
    ("rv64i_zvknha", "+zvknha"),
    ("rv64i_zvknhb", "+zvknhb"),
    ("rv64i_zvksed", "+zvksed"),
    ("rv64i_zvksh", "+zvksh"),
    ("rv64i_zvkt", "+zvkt"),
    ("rv32i_zve32x_zvknha", "+zve32x,+zvknha"),
    ("rv64i_zve64x_zvbb_zvknha", "+zve64x,+zvbb,+zvknha"),
    ("rv32i_zve32x_zvl64b", "+zve32x,+zvl64b"),
    ("rv64i", ""),
];

fn gating_lines() -> Vec<String> {
    let mut insns = universe();
    insns.extend(memory_universe().into_iter().filter(|i| {
        i.name.contains("e64")
            || i.name.contains("ei64")
            || i.name.starts_with("vle8")
            || i.name.starts_with("vlm")
            || i.name.starts_with("vl1r")
            || i.name.contains("seg2e8")
            || i.name.contains("seg2ei8")
    }));
    let mut lines: Vec<String> = insns.iter().map(|i| render(i, 20, false)).collect();
    lines.push("vsetvli a0, a1, e64, m1".to_string());
    lines.push("vsetivli a0, 3, e8, mf8".to_string());
    lines.push("vsetvl a0, a1, a2".to_string());
    lines
}

#[test]
fn extension_gating() {
    let lines = gating_lines();
    for (march, mattr) in &GATING[..13] {
        let cfg = cfg(march, true, mattr);
        check_acceptance_all(&cfg, &lines);
    }
}

#[test]
fn extension_gating_more() {
    let lines = gating_lines();
    for (march, mattr) in &GATING[13..] {
        if mattr.is_empty() {
            continue;
        }
        let rv64 = march.starts_with("rv64");
        let cfg = cfg(march, rv64, mattr);
        check_acceptance_all(&cfg, &lines);
    }
}

#[test]
fn umbrella_extensions_and_implications() {
    // Each umbrella enables the instructions of its constituents.
    let probes = [
        "vaesef.vv v1, v2",
        "vsha2ms.vv v1, v2, v3",
        "vandn.vv v1, v2, v3",
        "vclmul.vv v1, v2, v3",
        "vghsh.vv v1, v2, v3",
        "vsm4k.vi v1, v2, 3",
        "vsm3me.vv v1, v2, v3",
        "vle64.v v1, (a0)",
        "vwsll.vv v2, v4, v6",
        "vfadd.vv v1, v2, v3",
    ];
    for (march, mattr) in [
        ("rv64i_zvkn", "+zvkn"),
        ("rv64i_zvknc", "+zvknc"),
        ("rv64i_zvkng", "+zvkng"),
        ("rv64i_zvks", "+zvks"),
        ("rv64i_zvksc", "+zvksc"),
        ("rv64i_zvksg", "+zvksg"),
        ("rv64i_zvbb", "+zvbb"),
        ("rv64i_zvl128b_zve64x", "+zvl128b,+zve64x"),
        ("rv64i_zve64x_zvl1024b", "+zve64x,+zvl1024b"),
        ("rv32imafdcv", "+m,+a,+f,+d,+c,+v"),
        ("rv64gcv", "+m,+a,+f,+d,+c,+v"),
        ("rv64i_zve64d", "+zve64d"),
        ("rv32i_zve32f", "+zve32f"),
        ("rv64ifd_zve64x1p0_zvl64b1p0", "+f,+d,+zve64x,+zvl64b"),
    ] {
        let cfg = cfg(march, march.starts_with("rv64"), mattr);
        for probe in probes {
            check_acceptance(&cfg, probe);
        }
        // Scalar instructions enabled by implication.
        for probe in [
            "fadd.s fa0, fa1, fa2",
            "fadd.d fa0, fa1, fa2",
            "flh fa0, 0(a0)",
        ] {
            check_acceptance(&cfg, probe);
        }
    }
}

#[test]
fn isa_string_validation() {
    for good in [
        "rv64iv",
        "rv32iv",
        "rv64gcv",
        "rv64gc_zve64d",
        "rv64i_zvl128b_zve32x",
        "rv64iv_zvl512b",
        "rv32i_zve32x_zvl32b",
        "rv64i_zvkn_zvks",
        "rv64i_zvkng_zvksg_zvknc_zvksc",
        "rv64iv1p0",
        "rv64i2p1_v1p0_zvfh1p0",
        "rv64i_zve64x1p0_zvl65536b1p0",
    ] {
        RiscVTarget::from_march(good).unwrap_or_else(|e| panic!("{good}: {e}"));
    }
    for bad in [
        "rv64i_zvl128b",
        "rv64i_zvl16b",
        "rv64i_zvl100b",
        "rv64i_zvl131072b",
        "rv64i_zve32x_zvfoo",
        "rv64i_zfinx_zve32f",
        "rv64i_zfinx_v",
    ] {
        assert!(RiscVTarget::from_march(bad).is_err(), "{bad} should fail");
    }
    let v = RiscVTarget::from_march("rv64iv").unwrap().extensions;
    use any_assembler::Extensions as E;
    for ext in [
        E::V,
        E::ZVE64D,
        E::ZVE64F,
        E::ZVE64X,
        E::ZVE32F,
        E::ZVE32X,
        E::ZVL128B,
        E::ZVL64B,
        E::ZVL32B,
        E::D,
        E::F,
    ] {
        assert!(v.contains(ext));
    }
    assert!(!v.contains(E::ZVL256B));
    let kn = RiscVTarget::from_march("rv64i_zvkng").unwrap().extensions;
    for ext in [E::ZVKNED, E::ZVKNHB, E::ZVKB, E::ZVKT, E::ZVKG, E::ZVE64X] {
        assert!(kn.contains(ext));
    }
    assert!(!kn.contains(E::ZVBC));
    check_error(
        "vadd.vv v1, v2, v3",
        "rv64i",
        "requires the `V or Zve32x` extension",
    );
    check_error(
        "vfadd.vv v1, v2, v3",
        "rv64i_zve32x",
        "requires the `Zve32f` extension",
    );
    check_error(
        "vle64.v v1, (a0)",
        "rv64i_zve32x",
        "requires the `Zve64x` extension",
    );
}

#[test]
fn directives_and_labels_with_vectors() {
    let cfg = RV64_V;
    check(
        &cfg,
        "start:\n  vsetvli t0, a0, e32, m1, ta, ma\n  vle32.v v1, (a1)\n  .align 3\n  vadd.vv v1, v1, v1\n  \
         .word 0x12345678\n  vse32.v v1, (a1)\n  j start\n  vmsge.vx v1, v2, a0\n  .option push\n  \
         .option norvc\n  vadd.vi v1, v2, 3\n  .option pop\n",
    );
    // With the C extension, vector instructions stay 32 bits wide.
    let c = cfg_c();
    check(
        &c,
        "vadd.vv v1, v2, v3\nvle8.v v1, (a0)\nvsetvli a0, a1, e8, m1\nnop\nvmsge.vx v1, v2, a0\nl: j l\n",
    );
    // `.option arch` enables an extension for the instructions that follow.
    for source in [
        ".option arch, +zvbb\nvandn.vv v1, v2, v3\n",
        ".option push\n.option arch, +zvbb\n.option pop\nvandn.vv v1, v2, v3\n",
        ".option arch, +zvkned\nvaesz.vs v1, v2\n",
        ".option arch, -zvbb\nvadd.vv v1, v2, v3\n",
    ] {
        check_acceptance(&cfg, source);
    }
}

fn cfg_c() -> Cfg {
    cfg("rv64ivc", true, "+v,+c")
}

#[test]
fn vtype_without_element_width_and_symbols() {
    let cfg = RV64_V;
    let mut sources: Vec<String> = [
        "vsetvli a0, a1, ta",
        "vsetvli a0, a1, m2",
        "vsetvli a0, a1, ta, ma",
        "vsetvli a0, a1, mf8, mu",
        "vsetvli a0, a1, mu",
        "vsetvli a0, a1, ma",
        "vsetivli a0, 3, m8",
        "vsetivli a0, 1, ta, ma",
        "vsetvli a0, a1, e8, m1, ta, ma,",
        "vsetvli a0, a1, e8,",
        "vsetvli a0, a1, ta,",
        "vsetivli a0, 3, e8, m1,",
        "vsetvli a0, a1, 3,",
        "vsetvl a0, a1, a2,",
        "vadd.vv v1, v2, v3,",
        "vsetvli a0, a1, m1, e8",
        "vsetvli a0, a1, ta, m1",
        "vsetvli a0, a1, ma, ta",
        "vsetvli a0, a1, e8, e8",
        "vsetvli a0, a1, m1, m2",
        "vsetvli a0, a1, ta, tu",
        "vsetvli a0, a1, ta, ma, ma",
        "vsetvli a0, a1, e8,, m1",
        "vsetvli a0, a1, e128, m1",
        // A symbol with a vtype name is still a vtype name.
        ".equ m2, 0\nvsetvli a0, a1, m2",
        ".equ ma, 4\nvsetivli a0, 1, ma",
        ".equ ta, 3\nvsetvli a0, a1, ta",
        ".equ e8, 3\nvsetvli a0, a1, e8",
        ".equ foo, 0xd0\nvsetvli a0, a1, foo",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    sources.push("vle8.v v1, 0x0(a0)\nvle8.v v1, 00(a0)".to_string());
    for source in &sources {
        check_acceptance(&cfg, source);
    }
}

#[test]
fn memory_offset_must_be_a_literal_zero() {
    let cfg = RV64_V;
    for source in [
        "vle8.v v1, -0(a0)",
        "vle8.v v1, +0(a0)",
        "vle8.v v1, 1-1(a0)",
        ".equ Z, 0\nvle8.v v1, Z(a0)",
        "vse8.v v1, 0(a0)",
        "vle8.v v1, 4(a0)",
    ] {
        check_acceptance(&cfg, source);
    }
}

#[test]
fn parenthesized_vector_offset_is_rejected() {
    assert!(!check_acceptance(
        &RV64_V,
        "vle8.v v1,(0)(a0)"
    ));
}

#[test]
fn option_arch_cannot_disable_vector_dependencies() {
    let cfg = cfg(
        "rv64gv_zvfh_zvfbfwma_zvbb_zvbc_zvknhb",
        true,
        "+m,+a,+f,+d,+v,+zvfh,+zvfbfwma,+zvbb,+zvbc,+zvknhb",
    );
    let mut sources = Vec::new();
    for ext in [
        "zve32x", "zve64d", "zve32f", "zve64f", "zve64x", "d", "f", "zvfhmin", "zvfbfmin",
        "zvl128b", "zvl64b", "zvl32b", "zvkb", "zfhmin", "zfbfmin", "zvbb", "zvbc", "zvfh", "v",
        "zvknhb",
    ] {
        sources.push(format!(".option arch, -{ext}\nvadd.vv v1, v2, v3\n"));
        sources.push(format!(
            ".option push\n.option arch, -{ext}\n.option pop\nvfadd.vv v1, v2, v3\n"
        ));
    }
    sources.push(".option arch, -zve32x, -zve32f, -zve64x, -zve64f, -zve64d, -v\nnop\n".into());
    check_acceptance_all(&cfg, &sources);
}

#[test]
fn symbols_named_like_registers() {
    let rv64gc = cfg("rv64gc", true, "+m,+a,+f,+d,+c");
    let rv64gcv = cfg("rv64gcv", true, "+m,+a,+f,+d,+c,+v");
    let sources = [
        "j v1\nv1: nop",
        "jal v3\nv3: nop",
        "call v4\nv4: nop",
        ".equ v5, 4\ncsrr a0, v5",
        ".equ v0.t, 1\naddi a0, a0, v0.t",
        "j v31\nv31: nop",
        "j ft1\nft1: nop",
        "jal f3\nf3: nop",
        ".equ fa0, 4\ncsrr a0, fa0",
    ];
    for source in sources {
        check_acceptance(&rv64gc, source);
        check_acceptance(&rv64gcv, source);
    }
    // Registers where a vector or floating-point instruction wants one.
    check_acceptance(&rv64gcv, "vadd.vv v1, v2, v3");
    check_acceptance(&rv64gcv, "fadd.s ft1, ft2, ft3");
    check_acceptance(&rv64gcv, "c.fldsp ft1, 8(sp)");
    // Errors never show internal representations.
    for (source, march) in [
        ("addi v1, a0, 1", "rv64gcv"),
        ("vsetvli a0, v1, e8", "rv64gcv"),
        ("vadd.vv v1, v2, a0", "rv64gcv"),
        ("vadd.vv v1, v2, ft1", "rv64gcv"),
        ("jalr v1", "rv64gcv"),
        ("add a0, ft1, a2", "rv64gcv"),
        ("fadd.s a0, a1, a2", "rv64gcv"),
    ] {
        if let Err(error) = ours(source, march) {
            assert!(
                !error.contains("Reg(") && !error.contains("VMask") && !error.contains("Expr("),
                "{source}: {error}"
            );
        }
    }
}

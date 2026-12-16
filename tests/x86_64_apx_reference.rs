//! Differential tests of the APX support (extended general registers, REX2, EVEX-promoted legacy
//! instructions, NDD, `{nf}`, `push2`/`pop2`, `ccmp`/`ctest`, `cfcmov`, `setzu`/`imulzu`,
//! `jmpabs`) against LLVM's integrated assembler.
//!
//! `x86_apx_att.txt` and `x86_apx_intel.txt` are corpora of instructions LLVM accepts: a sample
//! of the sweeps run with `tools/x86_apx` (every promoted legacy form with extended registers in
//! each operand position, memory shapes around the disp8 boundaries, `{evex}`/`{nf}`/`{rex2}`
//! combinations, NDD forms) plus the hand-written special families.  They are compared in
//! batches with `llc`; a failing batch is bisected down to the offending line.
//! `x86_apx_err.txt` lists AT&T lines LLVM rejects (and so must this assembler).
//!
//! The gating tests check the feature names (`egpr`, `ndd`, `nf`, ...): `llc` accepts APX
//! without any `-mattr`, this assembler does not.

mod common;

use any_assembler::{AsmConfig, Target, X86Target, assemble};
use common::{LlcTarget, llc_bytes};
use std::panic::{AssertUnwindSafe, catch_unwind};

const ATT: &str = include_str!("x86_apx_att.txt");
const INTEL: &str = include_str!("x86_apx_intel.txt");
const ERR: &str = include_str!("x86_apx_err.txt");

/// Lines per `llc` run.
const CHUNK: usize = 3000;

const MATTR: &str = "+avx2,+avx512f,+avx512cd,+avx512bw,+avx512dq,+avx512vl,+avx512ifma,\
+avx512vbmi,+avx512vbmi2,+avx512vnni,+avx512bitalg,+avx512vpopcntdq,+avx512bf16,+avx512fp16,\
+avx512vp2intersect,+gfni,+vaes,+vpclmulqdq,+avxvnni,+avxifma,+apxf,+jmpabs";

fn llc_target() -> LlcTarget {
    LlcTarget {
        triple: "x86_64-unknown-none-elf",
        cpu: Some("x86-64"),
        mattr: Some(MATTR),
        emulation: "elf_x86_64",
    }
}

fn mine_with(source: &str, cpu: Option<&str>, ext: Option<&str>) -> Result<Vec<u8>, String> {
    let target = X86Target::from_cli("x86_64", None, cpu, ext).map_err(|e| e.to_string())?;
    let config = AsmConfig::new(Target::X86_64(target));
    assemble(source, &config)
        .map(|o| o.text_bytes().to_vec())
        .map_err(|e| e.to_string())
}

fn mine(source: &str) -> Result<Vec<u8>, String> {
    mine_with(source, Some("max"), None)
}

fn llc_ok(source: &str) -> Option<Vec<u8>> {
    catch_unwind(AssertUnwindSafe(|| {
        llc_bytes(source, &llc_target(), 0, &[])
    }))
    .ok()
}

fn source(lines: &[&str], intel: bool) -> String {
    let mut s = String::new();
    if intel {
        s.push_str(".intel_syntax noprefix\n");
    }
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s
}

/// The first line of `lines` whose bytes differ from LLVM's, or `Ok` when all agree.
fn find_mismatch(lines: &[&str], intel: bool) -> Result<(), String> {
    if lines.is_empty() {
        return Ok(());
    }
    let src = source(lines, intel);
    let expected = llc_ok(&src);
    let actual = mine(&src);
    if let (Some(e), Ok(a)) = (&expected, &actual)
        && e == a
    {
        return Ok(());
    }
    if lines.len() == 1 {
        return Err(format!(
            "{}{}\n  llc:  {:02x?}\n  ours: {:02x?}",
            if intel { "[intel] " } else { "" },
            lines[0],
            expected,
            actual
        ));
    }
    let (a, b) = lines.split_at(lines.len() / 2);
    find_mismatch(a, intel)?;
    find_mismatch(b, intel)
}

fn check_corpus(text: &str, intel: bool) {
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert!(lines.len() > 1000, "corpus is unexpectedly small");
    let mut failures = Vec::new();
    for chunk in lines.chunks(CHUNK) {
        if let Err(e) = find_mismatch(chunk, intel) {
            failures.push(e);
            if failures.len() >= 5 {
                break;
            }
        }
    }
    assert!(failures.is_empty(), "mismatches:\n{}", failures.join("\n"));
}

#[test]
fn att_corpus_matches_llvm() {
    check_corpus(ATT, false);
}

#[test]
fn intel_corpus_matches_llvm() {
    check_corpus(INTEL, true);
}

#[test]
fn rejected_lines_are_rejected() {
    let lines: Vec<&str> = ERR
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert!(lines.len() > 50);
    assert!(lines.iter().any(|l| l.starts_with("intel: ")));
    let mut bad = Vec::new();
    for l in &lines {
        // Lines tagged `intel:` are in Intel syntax.
        let (l, src) = match l.strip_prefix("intel: ") {
            Some(rest) => (*l, format!(".intel_syntax noprefix\n{rest}\n")),
            None => (*l, format!("{l}\n")),
        };
        // Every line must be rejected by LLVM (checked here so the list cannot rot) and by us.
        if llc_ok(&src).is_some() {
            bad.push(format!("llc accepts: {l}"));
        }
        if let Ok(b) = mine(&src) {
            bad.push(format!("we accept: {l} -> {b:02x?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// ---- spot checks of the well-known encodings (independent of the corpus) ----

fn bytes(src: &str) -> Vec<u8> {
    mine(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn well_known_encodings() {
    let cases: &[(&str, &str)] = &[
        ("add %r16,%rax", "d54801c0"),
        ("add %r16,%r17,%r18", "62ecec1001c1"),
        ("add $1,%r16,%r17", "62fcf41083c001"),
        ("{evex} add %rax,%rbx", "62f4fc0801c3"),
        ("data16 {evex} add %rax,%rbx", "6662f4fc0801c3"),
        ("xrelease {rex2} add %rax,(%rbx)", "f3d5080103"),
        ("cs {disp32} add %rax,(%rbx)", "2e48018300000000"),
        ("{nf} add %rax,%rbx", "62f4fc0c01c3"),
        ("{nf} add %rax,%rbx,%rcx", "62f4f41c01c3"),
        ("{rex2} add %rax,%rbx", "d50801c3"),
        ("push %r16", "d51050"),
        ("pushp %r16", "d51850"),
        ("push2 %r16,%r17", "62fc7410fff0"),
        ("pop2 %r17,%r16", "62fc7c108fc1"),
        ("push2p %r16,%r17", "62fcf410fff0"),
        ("setzune %r16b", "62fc7f1845c0"),
        ("imulzu $5,%rax,%rbx", "62f4fc186bd805"),
        ("ccmpne {dfv=of,sf} %r16,%rax", "62e4e40539c0"),
        ("ctestne {dfv=} %r16,%rax", "62e4840585c0"),
        ("cfcmovne %r16,%rax", "62e4fc0c45c0"),
        ("cfcmovne (%rax),%rbx", "62f4fc084518"),
        ("jmpabs $0x1234567890", "d500a19078563412000000"),
        ("andn %r16,%r17,%r18", "62eaf400f2d0"),
        ("movbe (%r16),%rax", "62fcfc086000"),
        ("crc32b %r16b,%rax", "62fcfc08f0c0"),
        ("adcx %r16,%rax", "62fcfd0866c0"),
        ("kmovw %k1,%r16d", "62e17c0893c1"),
        ("invept (%r16),%rax", "62fc7e08f000"),
        ("vmovd %r16d,%xmm0", "62f97d086ec0"),
    ];
    for (src, hex) in cases {
        let got: String = bytes(&format!("{src}\n"))
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(&got, hex, "{src}");
    }
}

// ---- feature gating ----

fn with_features(src: &str, attr: &str) -> Result<Vec<u8>, String> {
    mine_with(src, Some("x86-64"), Some(attr))
}

#[test]
fn features_gate_apx_forms() {
    let cases: &[(&str, &str)] = &[
        ("add %r16,%rax", "egpr"),
        ("vmovd %r16d,%xmm0", "egpr,avx512f"),
        ("add %r16,%r17,%r18", "egpr,ndd"),
        ("{nf} add %rax,%rbx", "nf"),
        ("push2 %rax,%rbx", "push2pop2"),
        ("pop2p %rax,%rbx", "push2pop2,ppx"),
        ("pushp %rax", "ppx"),
        ("ccmpe {dfv=} %rax,%rbx", "ccmp"),
        ("cfcmove %rax,%rbx", "cf"),
        ("setzue %al", "zu"),
        ("imulzu $5,%rax,%rbx", "zu"),
        ("jmpabs $5", "jmpabs"),
    ];
    for (src, needed) in cases {
        let src = src.trim_end_matches(',');
        let line = format!("{src}\n");
        assert!(with_features(&line, "").is_err(), "{src} needs {needed}");
        assert!(
            with_features(&line, needed).is_ok(),
            "{src} with {needed}: {:?}",
            with_features(&line, needed)
        );
        // `-mattr` features accumulate on top of the baseline: every one of them is required.
        for drop in needed.split(',') {
            let rest: Vec<&str> = needed.split(',').filter(|n| n != &drop).collect();
            assert!(
                with_features(&line, &rest.join(",")).is_err(),
                "{src} without {drop}"
            );
        }
    }
    // `apxf` is every APX feature except `jmpabs`.
    for src in [
        "add %r16,%r17,%r18",
        "{nf} add %rax,%rbx",
        "push2p %rax,%rbx",
        "ccmpe {dfv=} %rax,%rbx",
        "cfcmove %rax,%rbx",
        "setzue %al",
    ] {
        assert!(with_features(&format!("{src}\n"), "apxf").is_ok(), "{src}");
    }
    assert!(with_features("jmpabs $5\n", "apxf").is_err());
}

/// `--cpu` feature sets, as derived from LLVM's CPU definitions with one codegen probe per
/// feature (`llc -mcpu=...`).
#[test]
fn cpu_names_enable_the_extensions_llvm_enables() {
    let ok = |cpu: &str, src: &str| mine_with(&format!("{src}\n"), Some(cpu), None).is_ok();
    let cases: &[(&str, &str, bool)] = &[
        ("movdiri %eax,(%rbx)", "tigerlake", true),
        ("movdir64b (%rax),%rax", "tigerlake", true),
        ("enqcmd (%rax),%rax", "tigerlake", false),
        ("movdiri %eax,(%rbx)", "sapphirerapids", true),
        ("movdir64b (%rax),%rax", "sapphirerapids", true),
        ("enqcmd (%rax),%rax", "sapphirerapids", true),
        ("movdiri %eax,(%rbx)", "graniterapids", true),
        ("movdir64b (%rax),%rax", "graniterapids", true),
        ("enqcmd (%rax),%rax", "graniterapids", true),
        ("movdiri %eax,(%rbx)", "icelake-server", false),
        ("movdiri %eax,(%rbx)", "skylake-avx512", false),
        ("rdrand %eax", "haswell", true),
        ("aesenc %xmm0,%xmm1", "x86-64-v3", false),
        ("aesenc %xmm0,%xmm1", "haswell", false),
        ("clwb (%rax)", "icelake-client", false),
        ("clwb (%rax)", "icelake-server", true),
        ("vaddph %zmm0,%zmm1,%zmm2", "sapphirerapids", true),
        ("vaddph %zmm0,%zmm1,%zmm2", "tigerlake", false),
        ("add %r16,%rax", "graniterapids", false),
        ("{vex} vpdpbusd %xmm0,%xmm1,%xmm2", "sapphirerapids", true),
        ("{vex} vpdpbusd %xmm0,%xmm1,%xmm2", "icelake-server", false),
        ("clac", "x86-64", true),
        ("mwait", "x86-64", false),
        ("mwait", "nehalem", true),
    ];
    for (src, cpu, want) in cases {
        assert_eq!(ok(cpu, src), *want, "{src} on {cpu}");
    }
}

/// Intel `[reg+rsp]` swaps rsp into the base, so it is a valid string operand; a scaled
/// `%rsp` index or an AT&T `(%reg,%rsp)` is not.
#[test]
fn string_operands_with_rsp_follow_llvm() {
    let intel = [
        "lodsb byte ptr [rax+rsp]",
        "lodsb byte ptr [r21+rsp]",
        "lodsb byte ptr [eax+esp]",
        "stosb byte ptr [rdi+rsp]",
        "movsb byte ptr [rdi+rsp], byte ptr [rsi]",
        "cmpsb byte ptr [rsi+rsp], byte ptr [rdi]",
        "outsb dx, byte ptr [rsi+rsp]",
        "lodsb byte ptr [r21+rsp*2]",
        "data16 {evex} add qword ptr [rbx], rax",
    ];
    for l in intel {
        let src = format!(".intel_syntax noprefix\n{l}\n");
        let want = llc_ok(&src);
        let got = mine(&src).ok();
        assert_eq!(got, want, "{l}");
    }
}

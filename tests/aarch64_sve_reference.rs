//! Differential tests for the SVE and SME instructions of the AArch64 backend against LLVM's
//! integrated assembler (via `llc`, see `common`).
//!
//! `tests/aarch64/sve.s` holds, for every form of the generated table, sample lines and every
//! operand at the ends of its range (`tools/aarch64_sve/corpus.py`); `sve.err.s` holds lines one
//! step outside those ranges.  The tests below cover what a corpus line cannot: aliases LLVM's
//! disassembler never prints, feature gating, `movprfx` pairing and the SME system instructions.

mod common;

use any_assembler::{AArch64Target, AsmConfig, Target, assemble};
use common::{LlcTarget, llc_bytes, remap_text_section};

/// Every SVE/SME feature `llc` knows (the reference for gating and the corpora).
const ALL: &str = "+sve,+sve2,+sve2p1,+sve2p2,+sve2p3,+sve-aes,+sve2-aes,+sve-aes2,+sve-sha3,\
+sve2-sha3,+sve-sm4,+sve2-sm4,+sve-bitperm,+sve2-bitperm,+sve-b16b16,+sve-b16mm,+sve-bfscale,\
+sve-f16f32mm,+sme,+sme2,+sme2p1,+sme2p2,+sme2p3,+sme-f64f64,+sme-i16i64,+sme-f16f16,\
+sme-b16b16,+sme-f8f16,+sme-f8f32,+sme-fa64,+sme-lutv2,+sme-mop4,+sme-tmop,+ssve-aes,\
+ssve-bitperm,+ssve-fexpa,+ssve-fp8dot2,+ssve-fp8dot4,+ssve-fp8fma,+fp8,+fp8dot2,+fp8dot4,\
+fp8fma,+lut,+bf16,+i8mm,+f32mm,+f64mm,+fullfp16,+f8f16mm,+f8f32mm,+aes,+sha3,+sm4,+rcpc";

fn llc_target(mattr: &'static str) -> LlcTarget {
    LlcTarget {
        triple: "aarch64-unknown-none-elf",
        cpu: Some("generic"),
        mattr: Some(mattr),
        emulation: "aarch64elf",
    }
}

fn config(mattr: &str) -> AsmConfig {
    let list: Vec<&str> = mattr
        .split(',')
        .map(|x| x.trim_start_matches('+'))
        .filter(|x| !x.is_empty())
        .collect();
    let target = AArch64Target::with_extensions(&list.join(",")).unwrap();
    AsmConfig::new(Target::AArch64(target)).with_base_address(0)
}

/// `source` must assemble to the same bytes as with LLVM.
fn check(source: &str, mattr: &'static str) {
    let expected = llc_bytes(&remap_text_section(source), &llc_target(mattr), 0, &[]);
    let output = assemble(source, &config(mattr)).unwrap_or_else(|e| panic!("{e}\n{source}"));
    let actual = output.text_bytes();
    if actual != expected {
        let n = actual.len().min(expected.len());
        let word = (0..n / 4).find(|i| actual[i * 4..i * 4 + 4] != expected[i * 4..i * 4 + 4]);
        let line = word.and_then(|w| source.lines().filter(|l| !l.trim().is_empty()).nth(w));
        panic!("mismatch (first differing word {word:?}, near `{line:?}`)");
    }
}

/// The 1-based numbers of the lines of `source` that LLVM rejects.
fn llc_rejected(source: &str, mattr: &'static str) -> Vec<usize> {
    let src = remap_text_section(source);
    let target = llc_target(mattr);
    let result = std::panic::catch_unwind(|| llc_bytes(&src, &target, 0, &[]));
    let Err(payload) = result else {
        return Vec::new();
    };
    let msg = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default();
    assert!(
        msg.contains("<inline asm>"),
        "llc failed unexpectedly: {msg}"
    );
    let mut lines: Vec<usize> = msg
        .split("<inline asm>:")
        .skip(1)
        .filter_map(|rest| rest.split(':').next()?.parse::<usize>().ok())
        // The harness prepends a `.section` line to the snippet.
        .map(|n| n.saturating_sub(1))
        .collect();
    lines.sort_unstable();
    lines.dedup();
    lines
}

/// LLVM and this assembler accept and reject the same lines of `source`.
fn agree(source: &str, mattr: &'static str) {
    let rejected = llc_rejected(source, mattr);
    for (i, line) in source.lines().enumerate() {
        let theirs = rejected.contains(&(i + 1));
        let ours = assemble(line, &config(mattr)).is_err();
        assert_eq!(
            theirs, ours,
            "`{line}` with {mattr}: LLVM rejects: {theirs}, this assembler rejects: {ours}"
        );
    }
}

fn error_of(source: &str, mattr: &str) -> String {
    match assemble(source, &config(mattr)) {
        Ok(out) => panic!("expected an error, assembled {:02x?}", out.text_bytes()),
        Err(e) => e.message,
    }
}

#[test]
fn corpus_forms() {
    check(include_str!("aarch64/sve.s"), ALL);
}

#[test]
fn corpus_errors() {
    let source = include_str!("aarch64/sve.err.s");
    let n = source.lines().filter(|l| !l.trim().is_empty()).count();
    assert_eq!(
        llc_rejected(source, ALL).len(),
        n,
        "LLVM accepts a line of sve.err.s"
    );
    for line in source.lines().filter(|l| !l.trim().is_empty()) {
        assert!(
            assemble(line, &config(ALL)).is_err(),
            "`{line}` is rejected by LLVM but accepted here"
        );
    }
}

/// Spellings the disassembler never prints.
#[test]
fn aliases() {
    check(
        "cmple p0.b, p1/z, z2.b, z3.b
cmplo p0.s, p1/z, z2.s, z3.s
cmpls p0.h, p1/z, z2.h, z3.h
cmplt p0.d, p1/z, z2.d, z3.d
cmple p0.b, p1/z, z2.b, z3.d
cmple p0.b, p1/z, z2.b, #3
facle p0.s, p1/z, z2.s, z3.s
faclt p0.s, p1/z, z2.s, z3.s
fcmle p0.s, p1/z, z2.s, z3.s
fcmlt p0.s, p1/z, z2.s, z3.s
fcmle p0.s, p1/z, z2.s, #0.0
bic z0.s, z0.s, #0xfff0
bic z0.d, z0.d, #0xfff0
orn z0.s, z0.s, #0xfff0
eon z0.s, z0.s, #0xfff0
mov z0.s, #0xfff0
mov z0.h, #1
mov z0.s, #1, lsl #8
mov z0.s, #256
mov z0.s, #-1
mov z0.s, p0/m, #1
mov z0.s, p0/z, #1
mov z0.s, p0/m, w1
mov z0.s, p0/m, s1
mov z0.s, w1
mov z0.s, s1
mov z0.s, z1.s[1]
mov p0.b, p1.b
mov p0.b, p1/z, p2.b
movs p0.b, p1/z, p2.b
not p0.b, p1/z, p2.b
cpy z0.s, p0/z, #1
fmov z0.s, #1.0
fmov z0.s, #1
fmov z0.s, #0
fmov z0.s, p0/m, #1.0
fdup z0.s, #1
fcmeq p0.d, p1/z, z2.d, #0.0
fadd z0.d, p0/m, z0.d, #1
fmul z0.d, p0/m, z0.d, #2
ld1b z0.b, p0/z, [x0]
ld1b {z0.b}, p0/z, [x0, #0, mul vl]
ld1h {z20.s}, p5/z, [x26, z2.s, sxtw #0]
ld1h {z20.d}, p5/z, [x26, z2.d, lsl #0]
ld1b {z0.b}, p0/z, [sp, x1]
whilelo p0.s, xzr, x1
index z0.s, wzr, #1
mova z0.b, p0/m, za0h.b[w12, 0]
mov z0.b, p0/m, za0h.b[w12, 0]
mov za0h.b[w12,0], p0/m, z0.b
ptrue p0.s, vl3
setffr
rdffr p0.b
",
        ALL,
    );
}

#[test]
fn sme_system() {
    check(
        "smstart
smstart sm
smstart za
smstop
smstop sm
smstop za
msr svcrsm, #1
msr svcrsm, #0
msr svcrza, #1
msr svcrsmza, #0
mrs x0, svcr
mrs x1, smcr_el1
msr smcr_el2, x1
mrs x1, smidr_el1
mrs x1, tpidr2_el0
mrs x1, zcr_el1
mrs x1, id_aa64zfr0_el1
mrs x1, id_aa64smfr0_el1
",
        ALL,
    );
    // `smstart` needs no feature in LLVM, `msr svcrsm` does.
    agree(
        "smstart\nsmstop za\nmsr svcrsm, #1\nmrs x0, svcr\n",
        "+neon",
    );
    agree(
        "smstart\nmsr svcrsm, #1\nmrs x0, svcr\nmrs x0, zcr_el1\n",
        "+sve",
    );
    agree(
        "smstart\nmsr svcrsm, #1\nmrs x0, svcr\nmrs x0, zcr_el1\n",
        "+sme",
    );
}

/// Feature gating, including the implications between features.
#[test]
fn feature_gating() {
    let source = "add z0.s, z0.s, z1.s
sqrdmlah z0.s, z1.s, z2.s
aesd z0.b, z0.b, z1.b
rax1 z0.d, z1.d, z2.d
sm4e z0.s, z0.s, z1.s
bext z0.s, z1.s, z2.s
ld1q {z0.q}, p0/z, [z1.d, x0]
sdot z0.s, z1.h, z2.h
bfadd z0.h, p0/m, z0.h, z1.h
bf1cvt z0.h, z1.b
zero {za}
zero {zt0}
ld1w {za0h.s[w12, 0]}, p0/z, [x0]
fmopa za0.d, p0/m, p1/m, z0.d, z1.d
smopa za0.d, p0/m, p1/m, z0.h, z1.h
ld1h {z0.h, z1.h}, pn8/z, [x0]
fmla za.h[w8, 0, vgx2], {z0.h, z1.h}, z2.h
movaz z0.b, za0h.b[w12, 0]
luti4 z0.b, zt0, z1[0]
bfmop4a za0.h, z0.h, z16.h
ftmopa za0.s, z0.s, z1.s, z2, #0
movprfx z0, z1
";
    for mattr in [
        "+neon",
        "+sve",
        "+sve2",
        "+sve2p1",
        "+sve2p2",
        "+sve2p3",
        "+sve-aes",
        "+sve2-aes",
        "+sve2-sha3",
        "+sve2-sm4",
        "+sve-bitperm",
        "+sve2-bitperm",
        "+sve-b16b16",
        "+sme",
        "+sme2",
        "+sme2p1",
        "+sme2p2",
        "+sme-f64f64",
        "+sme-i16i64",
        "+sme-f16f16",
        "+sme-b16b16",
        "+sme-f8f16",
        "+sme-lutv2",
        "+sme-mop4",
        "+sme-tmop",
        "+ssve-aes",
        "+fp8",
        "+fp8dot4",
        "+sve2,+sme2",
        "+sve2,+fp8",
        "+sve2p1,+sme-i16i64",
    ] {
        agree(source, mattr);
    }
}

#[test]
fn gating_messages() {
    assert!(error_of("add z0.s, z0.s, z1.s", "neon").contains("instruction requires: sve or sme"));
    assert!(
        error_of("ld1q {z0.q}, p0/z, [z1.d, x0]", "sve").contains("instruction requires: sve2p1")
    );
    assert!(assemble("add z0.s, z0.s, z1.s", &config("sve")).is_ok());
    assert!(assemble("sqrdmlah z0.s, z1.s, z2.s", &config("sve2")).is_ok());
    // sve2 implies sve, sme2 implies sme.
    assert!(assemble("add z0.s, z0.s, z1.s", &config("sve2")).is_ok());
    assert!(assemble("zero {za}", &config("sme2")).is_ok());
}

/// `movprfx` followed by an instruction it cannot prefix.
#[test]
fn movprfx() {
    let pairs: &[(&str, &str)] = &[
        ("movprfx z0, z1", "add z0.s, p0/m, z0.s, z2.s"),
        ("movprfx z0.s, p0/m, z1.s", "add z0.s, p0/m, z0.s, z2.s"),
        ("movprfx z0.s, p0/z, z1.s", "add z0.s, p0/m, z0.s, z2.s"),
        ("movprfx z0, z1", "mla z0.s, p0/m, z2.s, z3.s"),
        ("movprfx z0, z1", "ext z0.b, z0.b, z2.b, #1"),
        ("movprfx z0, z1", "cpy z0.s, p0/m, #1"),
        ("movprfx z0, z1", "fcvtzs z0.s, p0/m, z1.s"),
        ("movprfx z0.s, p0/m, z1.s", "fcvt z0.h, p0/m, z1.s"),
        ("movprfx z0, z1", "sqadd z0.s, z0.s, #1"),
        ("movprfx z0, z1", "mov z0.s, p0/m, w1"),
    ];
    for (a, b) in pairs {
        check(&format!("{a}\n{b}\n"), ALL);
    }
    let bad: &[(&str, &str, &str)] = &[
        (
            "movprfx z0, z1",
            "add z3.s, p0/m, z3.s, z2.s",
            "writing to a different destination",
        ),
        (
            "movprfx z0.s, p1/m, z1.s",
            "add z0.s, p0/m, z0.s, z2.s",
            "different general predicate",
        ),
        (
            "movprfx z0.d, p0/m, z1.d",
            "add z0.s, p0/m, z0.s, z2.s",
            "different element size",
        ),
        (
            "movprfx z0, z1",
            "add z0.s, p0/m, z0.s, z0.s",
            "destination also used as non-destructive source",
        ),
        (
            "movprfx z0, z1",
            "mla z0.s, p0/m, z0.s, z3.s",
            "destination also used as non-destructive source",
        ),
        (
            "movprfx z0, z1",
            "nop",
            "suggest replacing movprfx with mov",
        ),
        (
            "movprfx z0, z1",
            "movprfx z1, z2",
            "suggest replacing movprfx with mov",
        ),
        (
            "movprfx z0, z1",
            "fadd z0.s, z1.s, z2.s",
            "suggest replacing movprfx with mov",
        ),
        (
            "movprfx z0, z1",
            "ptrue p0.s",
            "suggest replacing movprfx with mov",
        ),
        (
            "movprfx z0, z1",
            "add x0, x1, x2",
            "suggest replacing movprfx with mov",
        ),
        (
            "movprfx z0.s, p0/m, z1.s",
            "sdot z0.s, z1.b, z2.b",
            "suggest using unpredicated movprfx",
        ),
        (
            "movprfx z0.b, p0/m, z1.b",
            "ext z0.b, z0.b, z2.b, #1",
            "suggest using unpredicated movprfx",
        ),
        (
            "movprfx z0.s, p0/m, z1.s",
            "sdot z0.s, z0.b, z2.b",
            "destination also used as non-destructive source",
        ),
    ];
    for (a, b, needle) in bad {
        let source = format!("{a}\n{b}\n");
        assert_eq!(
            llc_rejected(&source, ALL),
            vec![2],
            "LLVM accepts `{a}; {b}`"
        );
        let msg = error_of(&source, ALL);
        assert!(msg.contains(needle), "`{a}; {b}`: {msg}");
    }
    // Labels and directives between the two do not matter, a trailing movprfx is fine.
    check(
        "movprfx z0, z1\nlbl:\n.p2align 2\nadd z0.s, p0/m, z0.s, z2.s\n",
        ALL,
    );
    check("movprfx z0, z1\n", ALL);
}

/// Operand syntax that needs the generic lexer and parser changes (lists, `/z`, `[w12, 0]`).
#[test]
fn operand_syntax() {
    check(
        "ld1b {z0.b, z1.b}, pn8/z, [x0]
ld1b {z0.b-z3.b}, pn8/z, [x0, #4, mul vl]
ld1d {z0.d, z4.d, z8.d, z12.d}, pn15/z, [x0, x1, lsl #3]
st1w {z4.s-z7.s}, pn9, [x1, #-8, mul vl]
ld1w {za0v.s[w13, 3]}, p7/z, [x2, x3, lsl #2]
st1d {za0h.d[w12, 1]}, p0, [x0]
mova {z0.d, z1.d}, za0h.d[w12, 0:1]
mova za.d[w8, 7, vgx4], {z4.d-z7.d}
zero {za0.d, za4.d}
ld1h {z0.s}, p0/z, [x0, z1.s, uxtw #1]
",
        ALL,
    );
}

/// `.arch_extension`/`.arch` switch SVE and SME features (and `no` removes them with their
/// dependants, as in LLVM).
#[test]
fn arch_extension_directives() {
    let cases = [
        ".arch_extension sve\nadd z0.s, z0.s, z1.s",
        ".arch_extension sve2\nsqrdmlah z0.s, z1.s, z2.s",
        ".arch_extension nosve\nadd z0.s, z0.s, z1.s",
        ".arch_extension sve\n.arch_extension nosve\nadd z0.s, z0.s, z1.s",
        ".arch_extension sve2\n.arch_extension nosve\nsqrdmlah z0.s, z1.s, z2.s",
        ".arch_extension sve\n.arch_extension nosve2\nadd z0.s, z0.s, z1.s",
        ".arch_extension sme\nzero {za}",
        ".arch_extension sme2\nzero {zt0}",
        ".arch_extension sme\nzero {zt0}",
        ".arch_extension sme2\n.arch_extension nosme\nzero {zt0}",
        ".arch_extension sve2-aes\naesd z0.b, z0.b, z1.b",
        ".arch_extension sve2-bitperm\nbext z0.s, z1.s, z2.s",
        ".arch_extension sve2p1\nld1q {z0.q}, p0/z, [z1.d, x0]",
        ".arch_extension sme-f64f64\nfmopa za0.d, p0/m, p1/m, z0.d, z1.d",
        ".arch armv8-a+sve\nadd z0.s, z0.s, z1.s",
        ".cpu generic+sve\nadd z0.s, z0.s, z1.s",
    ];
    for source in cases {
        let theirs = !llc_rejected(source, "+neon").is_empty();
        let ours = assemble(source, &config("neon")).is_err();
        assert_eq!(
            theirs, ours,
            "`{source}`: LLVM rejects: {theirs}, this assembler: {ours}"
        );
    }
}

/// Optional and alternate spellings LLVM accepts (and malformed ones it does not).
#[test]
fn alternate_spellings() {
    let source = "\
fmla za.s[w8, 0], {z0.s, z1.s}, z2.s
fmla za.s[w8, 0, vgx2], {z0.s, z1.s}, z2.s
add za.s[w8, 0], {z0.s, z1.s}
add za.s[w8, 0], {z0.s-z3.s}
sub za.d[w9, 7], {z4.d-z7.d}
mova za.d[w8, 7], {z0.d-z3.d}
sdot za.s[w8, 0], {z0.b-z3.b}, z4.b[3]
and z0.b, z1.b, z2.b
orr z0.h, z1.h, z2.h
eor z0.s, z1.s, z2.s
bic z0.b, z1.b, z2.b
eor3 z0.b, z0.b, z1.b, z2.b
bcax z0.s, z0.s, z1.s, z2.s
nbsl z0.h, z0.h, z1.h, z2.h
and z0.q, z1.q, z2.q
and z0.b, z1.h, z2.b
tbl z0.b, z1.b, z2.b
tbl z0.s, z1.s, z2.s
tbl z0.s, z1.d, z2.s
tblq z0.s, z1.s, z2.s
tbx z0.s, z1.s, z2.s
ld1q {z29.q}, p4/z, [z3.d, x10]
ld1q z29.q, p4/z, [z3.d, x10]
st1q z29.q, p2, [z10.d, x18]
mov z0.d, #1.0
mov z0.h, #0.0
mov z0.s, #0.0
mov z0.s, #1.0
mov z0.d, #-2.5
mov z0.s, p0/m, #0.0
mov z0.s, p0/m, #1.0
incp z0.s, p0
decp z0.h, p0
sqincp z0.s, p0
uqdecp z0.d, p0
zero {}
psel pn8, pn9, p2.b[w12, 15]
psel p0, p1, p2.b[w12, 0]
pfalse pn8.b
pfalse pn8
pfalse p0.b
cpy z0.b, p0/m, #-129
cpy z0.b, p0/m, #-130
cpy z0.b, p0/m, #-256
cpy z0.h, p0/m, #-32769
dup z0.b, #-129
mov z0.b, p0/m, #-129
and z0.d, z0.d, #1, lsl #8
orr z0.d, z0.d, #1, lsl #0
eor z0.d, z0.d, #1, lsl #8
dupm z0.d, #1, lsl #8
mov z0.d, #255, lsl #8
mov z0.d, #0xff00, lsl #0
mov z0.s, #1, lsl #8
add z0.s, z0.s, #1, lsl #0
add z0.s, z0.s, #1, lsl #8
cpy z0.s, p0/m, #1, lsl #8
ld1w {z0.s-z0.s}, p0/z, [x0]
ld1w {z0.s-z1.s}, pn8/z, [x0]
ld1w {z31.s-z0.s}, pn8/z, [x0]
umullt z17.s, z19.h, z7.h[3, lsl #0]
ldr zt0, [x7, lsl #0]
ld1b {z0.b}, p0/z, [x0, x1, lsl #0]
ldnt1b {z0.d}, p0/z, [z3.d, x1, lsl #0]
ldnt1sb {z0.d}, p0/z, [z3.d, x1, lsl #0]
";
    agree(source, ALL);
    check(
        "fmla za.s[w8, 0], {z0.s, z1.s}, z2.s\nand z0.b, z1.b, z2.b\ntbl z0.b, z1.b, z2.b\n\
         mov z0.d, #1.0\nincp z0.s, p0\npsel pn8, pn9, p2.b[w12, 15]\npfalse pn8.b\n\
         cpy z0.b, p0/m, #-129\nzero {}\n",
        ALL,
    );
}

/// `.arch armv9.x-a` enables what LLVM implies.
#[test]
fn arch_directive_armv9() {
    let lines = [
        "add z0.s, z0.s, z1.s",
        "sqrdmlah z0.s, z1.s, z2.s",
        "fmov h0, h1",
        "frint32z s0, s1",
        "sclamp z0.h, z1.h, z2.h",
        "uzpq1 z0.s, z1.s, z2.s",
        "luti2 z0.b, {z27.b}, z28[2]",
        "ursqrte z11.s, p5/z, z10.s",
        "zero {za}",
        "ldaprb w0, [x1]",
    ];
    for arch in [
        "armv8.5-a",
        "armv9-a",
        "armv9.1-a",
        "armv9.3-a",
        "armv9.4-a",
        "armv9.6-a",
        "armv9.7-a",
    ] {
        let source: String = lines
            .iter()
            .map(|l| format!(".arch {arch}\n{l}\n"))
            .collect();
        let rejected = llc_rejected(&source, "+neon");
        for (i, line) in lines.iter().enumerate() {
            // Each instruction sits on the line after its own `.arch`.
            let theirs = rejected.contains(&(2 * i + 2));
            let ours = assemble(&format!(".arch {arch}\n{line}"), &config("neon")).is_err();
            assert_eq!(
                theirs, ours,
                "`.arch {arch}` then `{line}`: LLVM rejects: {theirs}"
            );
        }
    }
}

/// `cpy`/`dup`/`mov` immediates wrap at the element size: the (shifted) value, read as a signed
/// 64-bit number, must lie within +-2^bits and is then taken modulo the element size.
#[test]
fn wrapped_immediates() {
    let mut source = String::new();
    for e in ["b", "h", "s", "d"] {
        for v in [
            0i64,
            -65536,
            -65535,
            -65281,
            -65280,
            -33024,
            -32769,
            -32768,
            -257,
            -256,
            -255,
            -129,
            -128,
            127,
            128,
            255,
            256,
            257,
            32512,
            32513,
            32767,
            32768,
            65280,
            65535,
            65536,
            65537,
            -4294967296,
            -4294967295,
            4294967295,
            4294967296,
        ] {
            for f in [
                "cpy z0.E, p0/m, #V",
                "cpy z0.E, p0/z, #V",
                "dup z0.E, #V",
                "mov z0.E, #V",
                "mov z0.E, p0/m, #V",
                "and z0.E, z0.E, #V",
            ] {
                source.push_str(&f.replace('E', e).replace('V', &v.to_string()));
                source.push('\n');
            }
        }
        for sh in [0, 8] {
            for v in [-255, -129, -128, -1, 0, 1, 127, 255, 256] {
                for f in [
                    "cpy z0.E, p0/m, #V, lsl #S",
                    "dup z0.E, #V, lsl #S",
                    "mov z0.E, #V, lsl #S",
                ] {
                    source.push_str(
                        &f.replace('E', e)
                            .replace('V', &v.to_string())
                            .replace('S', &sh.to_string()),
                    );
                    source.push('\n');
                }
            }
        }
    }
    agree(&source, ALL);
}

/// `.arch armv8.8-a` and later imply NMI; `armv8.4-a` and later DIT.
#[test]
fn arch_implied_features() {
    let lines = ["msr allint, #1", "mrs x0, allint", "msr dit, #1"];
    for arch in [
        "armv8.3-a",
        "armv8.4-a",
        "armv8.7-a",
        "armv8.8-a",
        "armv8.9-a",
        "armv9-a",
        "armv9.2-a",
        "armv9.3-a",
        "armv9.4-a",
        "armv9.7-a",
    ] {
        let source: String = lines
            .iter()
            .map(|l| format!(".arch {arch}\n{l}\n"))
            .collect();
        let rejected = llc_rejected(&source, "+neon");
        for (i, line) in lines.iter().enumerate() {
            let theirs = rejected.contains(&(2 * i + 2));
            let ours = assemble(&format!(".arch {arch}\n{line}"), &config("neon")).is_err();
            assert_eq!(
                theirs, ours,
                "`.arch {arch}` then `{line}`: LLVM rejects: {theirs}"
            );
        }
    }
}

/// `lsl #8` on a value that wraps to zero keeps the shift bit; `bic` takes the same range.
#[test]
fn shifted_zero_and_bic_wrap() {
    let mut source = String::new();
    for e in ["h", "s", "d"] {
        for v in [
            "-9223372036854775808",
            "9223372036854775808",
            "-72057594037927936",
        ] {
            for f in [
                "cpy z0.E, p0/m, #V, lsl #8",
                "cpy z0.E, p0/z, #V, lsl #8",
                "dup z0.E, #V, lsl #8",
                "mov z0.E, #V, lsl #8",
                "add z0.E, z0.E, #V, lsl #8",
            ] {
                source.push_str(&f.replace('E', e).replace('V', v));
                source.push('\n');
            }
        }
    }
    for (e, bits) in [("b", 8u32), ("h", 16), ("s", 32)] {
        for m in ["bic", "orn", "eon"] {
            let max = (1i64 << bits) - 1;
            for v in [
                -max - 1,
                -max,
                -(1i64 << (bits - 1)) - 1,
                -129,
                -2,
                1,
                max,
                max + 1,
            ] {
                source.push_str(&format!("{m} z0.{e}, z0.{e}, #{v}\n"));
            }
        }
    }
    agree(&source, ALL);
}

/// Features implied by the architecture: UAO from Armv8.2, `nxs` TLBI from Armv8.7.
#[test]
fn arch_implied_system_features() {
    let lines = [
        "msr uao, #1",
        "tlbi vmalle1nxs",
        "tlbi rvae1is, x0",
        "msr scxtnum_el0, x0",
    ];
    for arch in [
        "armv8-a",
        "armv8.1-a",
        "armv8.2-a",
        "armv8.4-a",
        "armv8.5-a",
        "armv8.7-a",
        "armv9.2-a",
    ] {
        let source: String = lines
            .iter()
            .map(|l| format!(".arch {arch}\n{l}\n"))
            .collect();
        let rejected = llc_rejected(&source, "+neon");
        for (i, line) in lines.iter().enumerate() {
            let theirs = rejected.contains(&(2 * i + 2));
            let ours = assemble(&format!(".arch {arch}\n{line}"), &config("neon")).is_err();
            assert_eq!(
                theirs, ours,
                "`.arch {arch}` then `{line}`: LLVM rejects: {theirs}"
            );
        }
    }
}

/// Integer literals above the signed 64-bit range are no floating point values.
#[test]
fn large_integers_for_fp_immediates() {
    let mut source = String::new();
    for e in ["h", "s", "d"] {
        for v in [
            "1",
            "-2",
            "9223372036854775807",
            "9223372036854775808",
            "18446744073709551614",
            "18446744073709551615",
            "18446744073709551616",
        ] {
            for f in [
                "fdup z0.E, #V",
                "fmov z0.E, #V",
                "fmov z0.E, p0/m, #V",
                "fcpy z0.E, p0/m, #V",
            ] {
                source.push_str(&f.replace('E', e).replace('V', v));
                source.push('\n');
            }
        }
    }
    agree(&source, ALL);
}

/// `msr pan, x0` needs only `pan` (Armv8.1), `at s1e1rp` needs `pan-rwv` (Armv8.2).
#[test]
fn pan_register_gating() {
    let lines = ["msr pan, x0", "mrs x0, pan", "msr pan, #1", "at s1e1rp, x0"];
    for arch in ["armv8-a", "armv8.1-a", "armv8.2-a"] {
        let source: String = lines
            .iter()
            .map(|l| format!(".arch {arch}\n{l}\n"))
            .collect();
        let rejected = llc_rejected(&source, "+neon");
        for (i, line) in lines.iter().enumerate() {
            let theirs = rejected.contains(&(2 * i + 2));
            let ours = assemble(&format!(".arch {arch}\n{line}"), &config("neon")).is_err();
            assert_eq!(
                theirs, ours,
                "`.arch {arch}` then `{line}`: LLVM rejects: {theirs}"
            );
        }
    }
}

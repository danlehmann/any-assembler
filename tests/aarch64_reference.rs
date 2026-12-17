//! Differential tests for the AArch64 backend against LLVM's integrated
//! assembler (via `llc`, triple `aarch64-unknown-none-elf`); see `common` for
//! how the reference bytes are produced.
//!
//! The instruction corpora in `tests/aarch64/*.s` hold one instruction per
//! line, each accepted by LLVM; the matching `*.err.s` files hold lines both
//! LLVM and this assembler reject.

mod common;

use any_assembler::{AArch64Features, AArch64Target, AsmConfig, Target, assemble};
use common::{LlcTarget, llc_bytes, remap_text_section};

fn llc_target(mattr: Option<&'static str>) -> LlcTarget {
    LlcTarget {
        triple: "aarch64-unknown-none-elf",
        // Pin the CPU: LLVM's default can differ between versions.
        cpu: Some("generic"),
        mattr,
        emulation: "aarch64elf",
    }
}

fn target(mattr: Option<&str>) -> AArch64Target {
    match mattr {
        None => AArch64Target::default(),
        Some(m) => {
            let list: Vec<&str> = m.split(',').map(|x| x.trim_start_matches('+')).collect();
            AArch64Target::with_extensions(&list.join(",")).unwrap()
        }
    }
}

fn config(mattr: Option<&str>, base: u64) -> AsmConfig {
    AsmConfig::new(Target::AArch64(target(mattr))).with_base_address(base)
}

/// Compare `source` against LLVM with `.text` linked at `base`.
fn check_at(source: &str, mattr: Option<&'static str>, base: u64, section_bases: &[(&str, u64)]) {
    let expected = llc_bytes(
        &remap_text_section(source),
        &llc_target(mattr),
        base,
        section_bases,
    );
    let mut cfg = config(mattr, base);
    for (name, address) in section_bases {
        cfg = cfg.with_section_base(*name, *address);
    }
    let output = assemble(source, &cfg).unwrap_or_else(|e| panic!("{e}\n{source}"));
    let actual = output.text_bytes();
    if actual != expected {
        let n = actual.len().min(expected.len());
        let word = (0..n / 4).find(|i| actual[i * 4..i * 4 + 4] != expected[i * 4..i * 4 + 4]);
        let line = word.and_then(|w| {
            source
                .lines()
                .filter(|l| !l.trim().is_empty())
                .nth(w)
                .map(str::to_string)
        });
        panic!(
            "mismatch at base {base:#x} (first differing word {word:?}, near `{line:?}`)\n\
             source:\n{source}\nexpected: {expected:02x?}\nactual:   {actual:02x?}"
        );
    }
}

fn check(source: &str, mattr: Option<&'static str>) {
    check_at(source, mattr, 0, &[]);
}

fn check_error(source: &str, mattr: Option<&str>, needle: &str) {
    match assemble(source, &config(mattr, 0)) {
        Ok(out) => panic!(
            "expected error {needle:?}, assembled {:02x?}",
            out.text_bytes()
        ),
        Err(e) => assert!(e.message.contains(needle), "expected {needle:?}, got: {e}"),
    }
}

/// Lines (1-based, within `source`) that LLVM's assembler rejects; panics if
/// `llc` fails for another reason.
fn llc_rejected_lines(source: &str, mattr: Option<&'static str>) -> Vec<usize> {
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

/// Every non-empty line of `source` must be rejected by LLVM and by us.
fn assert_all_rejected(source: &str, mattr: Option<&'static str>) {
    let n = source.lines().filter(|l| !l.trim().is_empty()).count();
    let rejected = llc_rejected_lines(source, mattr);
    assert_eq!(
        rejected.len(),
        n,
        "LLVM does not reject every line of:\n{source}"
    );
    for line in source.lines().filter(|l| !l.trim().is_empty()) {
        if assemble(line, &config(mattr, 0)).is_ok() {
            panic!("`{line}` is rejected by LLVM but accepted here");
        }
    }
}

fn corpus(ok: &str, err: &str, mattr: Option<&'static str>) {
    check(ok, mattr);
    assert_all_rejected(err, mattr);
}

/// A fixture made of sections, each introduced by a `//## <mattr>` line (`-` for no `-mattr`).
fn sections(src: &str) -> Vec<(Option<&'static str>, String)> {
    let mut out: Vec<(Option<&'static str>, String)> = Vec::new();
    for line in src.lines() {
        if let Some(m) = line.strip_prefix("//## ") {
            let mattr = (m != "-").then(|| &*Box::leak(m.to_string().into_boxed_str()));
            out.push((mattr, String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// `corpus` for fixtures with per-section `-mattr` (see `sections`).
fn corpus_sections(ok: &str, err: &str) {
    for (mattr, body) in sections(ok) {
        check(&body, mattr);
    }
    for (mattr, body) in sections(err) {
        assert_all_rejected(&body, mattr);
    }
}

#[test]
fn corpus_base() {
    corpus(
        include_str!("aarch64/base.s"),
        include_str!("aarch64/base.err.s"),
        Some("+el3,+el2vmsa"),
    );
}

#[test]
fn corpus_extensions() {
    corpus(
        include_str!("aarch64/ext.s"),
        include_str!("aarch64/ext.err.s"),
        Some("+el3,+el2vmsa,lse,+rcpc,+crc,+pauth,+lor"),
    );
}

#[test]
fn corpus_scalar_fp() {
    corpus(
        include_str!("aarch64/fp.s"),
        include_str!("aarch64/fp.err.s"),
        Some("+el3,+el2vmsa,fullfp16,+jsconv,+fptoint"),
    );
}

#[test]
fn corpus_neon_integer_and_fp() {
    corpus(
        include_str!("aarch64/neon1.s"),
        include_str!("aarch64/neon1.err.s"),
        Some("+el3,+el2vmsa,fullfp16"),
    );
}

#[test]
fn corpus_neon_shifts_elements_immediates() {
    corpus(
        include_str!("aarch64/neon2.s"),
        include_str!("aarch64/neon2.err.s"),
        Some("+el3,+el2vmsa,fullfp16,+rdm,+aes"),
    );
}

#[test]
fn corpus_neon_structures_and_crypto() {
    corpus(
        include_str!("aarch64/neon3.s"),
        include_str!("aarch64/neon3.err.s"),
        Some("+el3,+el2vmsa,fullfp16,+rdm,+aes,+sha2,+sha3,+sm4,+dotprod,+complxnum,+fp16fml"),
    );
}

#[test]
fn corpus_mte_and_rcpc_immediate() {
    corpus(
        include_str!("aarch64/mte.s"),
        include_str!("aarch64/mte.err.s"),
        Some("+el3,+el2vmsa,+mte,+rcpc,+rcpc-immo"),
    );
}

// ---------------------------------------------------------------------------
// Labels, relocation operators, literal pools and directives (linked output)
// ---------------------------------------------------------------------------

#[test]
fn branches_to_labels() {
    let src = r#"
start:
    b target
    bl target
    b.eq target
    b.ne start
    cbz x0, target
    cbnz w1, start
    tbz w2, #3, target
    tbnz x3, #40, start
    adr x0, target
    adr x1, start
    ldr x2, lit
    ldr w3, lit
    ldrsw x4, lit
    ldr d0, lit
    prfm pldl1keep, lit
    nop
    nop
target:
    ret
lit:
    .xword 0x1122334455667788
"#;
    for base in [0, 0x1000, 0x8000_0000, 0xffff_0000_0000_0000] {
        check_at(src, None, base, &[]);
    }
}

#[test]
fn forward_and_backward_numeric_labels() {
    let src = r#"
1:  b 2f
    b 1b
2:  bl 1b
    bl 2b
    cbz x0, 1f
    nop
1:  nop
    b 1b
"#;
    check_at(src, None, 0x4000, &[]);
}

#[test]
fn adrp_and_low12_operators() {
    let src = r#"
    adrp x0, data
    add x0, x0, :lo12:data
    adrp x1, data + 0x1234
    add x1, x1, :lo12:data + 0x1234
    adrp x2, data
    ldr x3, [x2, :lo12:data]
    ldr w3, [x2, :lo12:data + 4]
    ldrb w3, [x2, :lo12:data + 1]
    ldrh w3, [x2, :lo12:data + 2]
    ldr q3, [x2, :lo12:data + 16]
    str d3, [x2, :lo12:data + 8]
    ldrsw x3, [x2, :lo12:data + 4]
    adrp x3, far
    add x3, x3, :lo12:far
    adr x4, near
near:
    ret
.data
data:
    .quad 1, 2, 3, 4
far:
    .word 0
"#;
    check_at(src, None, 0x10_0000, &[(".data", 0x4000_1230)]);
    check_at(src, None, 0x4000_1000, &[(".data", 0x4000_1230)]);
}

#[test]
fn movw_relocation_operators() {
    let src = r#"
    movz x0, #:abs_g0:sym
    movk x0, #:abs_g0_nc:sym
    movz x1, #:abs_g1:sym
    movk x1, #:abs_g1_nc:sym
    movz x2, #:abs_g2:sym
    movk x2, #:abs_g2_nc:sym
    movz x3, #:abs_g3:sym
    movk x3, #:abs_g2_nc:sym
    movz x4, #:abs_g0_s:sym
    movz x5, #:abs_g1_s:sym
    movz x6, #:abs_g2_s:sym
    movn w7, #:abs_g0_s:neg
    movz w8, #:abs_g1:sym
.set sym, 0x1234
.set neg, -5
"#;
    check_at(src, None, 0, &[]);
}

#[test]
fn literal_pools() {
    let src = r#"
    ldr x0, =0x1122334455667788
    ldr w1, =0x11223344
    ldr x2, =0x1122334455667788
    ldr x3, =sym
    ldr w4, =sym
    ldr x5, =0xffff
    ldr x6, =0x10000
    ldr x7, =0x12340000
    ldr x8, =0
    ldr x9, =-1
    ldr w10, =-1
    ldr w11, =0xffff0000
    ldr x12, =0x1234000000000000
    ldr x13, =sym + 8
    ldr x14, =sym + 8
    ldr w15, =0x11223344
    nop
    .ltorg
    ldr x0, =0x1122334455667788
    ldr w1, =0x55
    ldr x2, =sym
    ret
sym:
    nop
"#;
    check_at(src, None, 0x2000, &[]);
}

#[test]
fn literal_pool_end_of_section_and_alignment() {
    let src = r#"
    ldr x0, =0x1122334455667788
    .word 1
    ldr w1, =0x99aabbcc
    ldr x2, =0xdeadbeefcafe
"#;
    check_at(src, None, 0x100, &[]);
}

#[test]
fn directives_in_text() {
    let src = r#"
    .byte 1, 2, 0xff, -1, 'a'
    .align 2
    .hword 0x1234, 5
    .short 7
    .2byte 8
    .word 0x11223344, -1
    .long 5
    .int 6
    .4byte 7
    .quad 0x1122334455667788
    .8byte -1
    .xword 9
    .ascii "ab\n\x41\101"
    .asciz "x", "yz"
    .string "s"
    .p2align 3
    .balign 16
    .space 3
    .zero 5
    .skip 2, 0x55
    .fill 3, 2, 0x1234
    .fill 2
    .balign 4
    .align 4, 0xaa
    nop
    .p2align 4
    nop
    .inst 0xd503201f
    .inst 0x1 + 2
    .equ K, 12
    .set L, K * 2
    .word K, L, . + 4, . - 8
    .rept 3
    .byte 1
    .endr
    .balign 4
    add x0, x0, #K
x:  .word x
    .word y - x
y:
"#;
    check_at(src, None, 0x3000, &[]);
}

#[test]
fn data_sections_and_section_directives() {
    let src = r#"
    nop
    ldr x0, =msg
    adrp x1, msg
    add x1, x1, :lo12:msg
    .section .rodata
msg:
    .asciz "hello"
    .section .mydata, "aw"
    .word 1
    .text
    nop
    .pushsection .data
    .word 2
    .popsection
    ret
"#;
    check_at(
        src,
        None,
        0x1000,
        &[(".rodata", 0x2000), (".mydata", 0x3000), (".data", 0x4000)],
    );
}

#[test]
fn expression_syntax() {
    let src = r#"
    .word 1 + 2 * 3
    .word (1 + 2) * 3
    .word 10 / 3, 10 % 3
    .word 1 << 4, 256 >> 2
    .word 0xf0 & 0x3c, 0xf0 | 0x0f, 0xf0 ^ 0xff
    .word ~0
    .word -5
    .word !0
    .word 6 & 3 + 1
    .word 1 + 2 & 3
    .word 2 * 3 << 1
    .word 1 == 1, 1 == 2, 3 > 2, 3 < 2, 3 >= 3, 3 <= 2
    .word 0b101, 010, 0x1F
    .word 1 || 0, 1 && 0
"#;
    check(src, None);
}

#[test]
fn errors() {
    check_error("foo x0, x1", None, "unrecognized instruction");
    check_error("add x0, x1", None, "invalid operand");
    check_error("add x0, x1, #0x1001", None, "immediate must be");
    check_error("add x0, x1, w2", None, "mismatched");
    check_error("mov x0, #0x12345678abcd", None, "mov");
    check_error("ldr x0, [x1, #4097]", None, "index must be");
    check_error("b .+2", None, "4-byte aligned");
    check_error("b .+0x10000000", None, "out of range");
    check_error("b.eq .+0x200000", None, "out of range");
    check_error("tbz x0, #3, .+0x10000", None, "out of range");
    check_error("adr x0, .+0x200000", None, "out of range");
    check_error("b undefined_symbol", None, "undefined symbol");
    check_error("ptrue p0.b", None, "requires: sve or sme");
    check_error("ldadd w0, w1, [x2]", None, "requires: lse");
    check_error("crc32b w0, w1, w2", None, "requires: crc");
    check_error("fadd h0, h1, h2", None, "requires: fullfp16");
    check_error("sdot v0.4s, v1.16b, v2.16b", None, "requires: dotprod");
    check_error("aese v0.16b, v1.16b", None, "requires: aes");
    check_error("retaa", None, "requires: pauth");
    check_error(".byte 256", None, "out of range");
    check_error(".unknown_directive", None, "unknown directive");
    check_error("x: nop\nx: nop", None, "already defined");
    check_error(".rept 2\nnop", None, ".endr");
    check_error("sym = 4\nmovz x0, #:got:sym", None, "relocation");
    assert!(AArch64Target::with_extensions("sve").is_ok());
    assert!(AArch64Target::with_extensions("nonsense").is_err());
    assert!(AArch64Target::from_cli("arm", None, None, None).is_err());
}

#[test]
fn float_directives() {
    let src = r#"
    .float 1, 2.5, -1e3, 0.5e1, -2
    .double 1, 0.1, -2, 1e100
    .single 1.5
    .float 3
"#;
    check(src, None);
}

#[test]
fn from_cli_and_features() {
    let d = AArch64Target::default();
    assert!(d.features.contains(AArch64Features::NEON));
    assert!(!d.features.contains(AArch64Features::LSE));
    let t = AArch64Target::from_cli("aarch64", None, None, Some("lse,crc")).unwrap();
    assert!(t.features.contains(AArch64Features::LSE));
    assert!(t.features.contains(AArch64Features::CRC));
    let t = AArch64Target::from_cli("aarch64", Some("armv8.2-a"), None, None).unwrap();
    assert!(t.features.contains(AArch64Features::RDM));
    let t = AArch64Target::from_cli("aarch64", None, Some("cortex-a76"), None).unwrap();
    assert!(t.features.contains(AArch64Features::DOTPROD));
    let t = AArch64Target::from_cli("aarch64", None, None, Some("lse,nolse")).unwrap();
    assert!(!t.features.contains(AArch64Features::LSE));
    assert!(AArch64Target::from_cli("riscv64", None, None, None).is_err());
    assert!(AArch64Target::from_cli("aarch64", None, Some("nonexistent"), None).is_err());
    assert!(AArch64Target::from_cli("aarch64", None, None, Some("bogus")).is_err());
    let t = AArch64Target::from_cli("aarch64", None, None, Some("sve2")).unwrap();
    assert!(t.features.contains(AArch64Features::SVE));
    assert!(AArch64Target::from_cli("aarch64", Some("armv7-a"), None, None).is_err());
}

#[test]
fn extensions_gate_instructions() {
    let cfg = AsmConfig::new(Target::AArch64(
        AArch64Target::from_cli("aarch64", None, None, Some("lse")).unwrap(),
    ));
    assert!(assemble("ldadd w0, w1, [x2]", &cfg).is_ok());
    assert!(assemble("crc32b w0, w1, w2", &cfg).is_err());
}

#[test]
fn base_address_and_empty_input() {
    let out = assemble("", &config(None, 0)).unwrap();
    assert!(out.text_bytes().is_empty());
    check_at("nop\nb .\nbl .+8\nnop", None, 0x1234_5670, &[]);
}

// ---------------------------------------------------------------------------
// Regression tests for review findings
// ---------------------------------------------------------------------------

fn reject(source: &str, mattr: Option<&'static str>, needle: &str) {
    assert_eq!(
        llc_rejected_lines(source, mattr).len(),
        1,
        "LLVM accepts `{source}`"
    );
    check_error(source, mattr, needle);
}

#[test]
fn symbol_redefinition_uses_history() {
    check(".set x, 1\nadd x0, x0, #x\n.set x, 2", None);
    check(".word y\n.set y, 5\n.set y, 6\n.word y", None);
    check(
        ".set x, 1\n.set x, x + 1\n.word x\nx = x * 10\n.word x",
        None,
    );
    check("a = 1\n.word a\na = 2\n.word a", None);
    let (mut long_chain, mut sum) = (String::from("a0 = 1\n"), String::from(".word 0"));
    for i in 1..500 {
        long_chain.push_str(&format!("a{i} = a{} + 1\n", i - 1));
    }
    long_chain.push_str(".word a499\n");
    check(&long_chain, None);
    for _ in 0..1500 {
        sum.push_str(" + 1");
    }
    check(&sum, None);
    // A forward chain is evaluated lazily.
    let mut fwd = String::from(".word a300\n");
    for i in 1..=300 {
        fwd.push_str(&format!("a{i} = a{} + 1\n", i - 1));
    }
    fwd.push_str("a0 = 5\n");
    check(&fwd, None);
    check_error(".set a, a", None, "recursive");
    check_error(".word x\nx = y\ny = x", None, "recursively");
}

#[test]
fn huge_expression_is_an_error_not_a_crash() {
    let src = format!(".word 1{}", " + 1".repeat(100_000));
    check_error(&src, None, "too complex");
}

#[test]
fn ldr_literal_of_absolute_symbol_folds_to_movz() {
    check_at(
        ".equ K, 0x10\nldr x0, =K\nldr x1, =K + 1\nnop",
        None,
        0x1000,
        &[],
    );
    check_at(
        ".equ K, 0x123456789\nldr x0, =K\nldr x1, =K\nldr x2, =0x123456789\nldr w3, =K2\n.equ K2, 5",
        None,
        0x1000,
        &[],
    );
    // A label is not an absolute constant.
    check_at(
        "x: nop\n.set k, x + 4\nldr x0, =k\nldr x1, =x",
        None,
        0x2000,
        &[],
    );
}

#[test]
fn literal_pool_values_are_bound_at_the_ldr() {
    check_at(
        "1: nop\nldr x0, =1b\n1: nop\nldr x2, =1b",
        None,
        0x1000,
        &[],
    );
    check_at("ldr x0, =1f\nnop\n1: nop", None, 0x1000, &[]);
    check_at("nop\nldr x7, =label - .\nlabel: nop", None, 0x1000, &[]);
    check_at("nop\nldr x7, =. + 8\nnop\nldr x8, =.", None, 0x1000, &[]);
}

#[test]
fn pool_errors_have_a_line() {
    let e = assemble("nop\nldr w0, =0x1ffffffff\nnop", &config(None, 0)).unwrap_err();
    assert_eq!(e.line, 2);
}

#[test]
fn vector_logical_immediates_only_for_orr_and_bic() {
    reject("and v1.4s, #15", None, "invalid operand");
    reject("eor v1.4s, #15", None, "invalid operand");
    reject("orn v1.4s, #15", None, "invalid operand");
    reject("bsl v1.4s, #15", None, "invalid operand");
    reject("bit v1.4s, #15", None, "invalid operand");
    reject("bif v1.4s, #15", None, "invalid operand");
    check("orr v1.4s, #15\nbic v1.4s, #15, lsl #8", None);
}

#[test]
fn single_lane_lists_need_matching_count() {
    reject("ld1 {v0.b, v1.b}[0], [x0]", None, "list of 1");
    reject("st1 {v0.s, v1.s, v2.s}[1], [x0]", None, "list of 1");
    reject("ld2 {v0.s}[1], [x0]", None, "list of 2");
    reject("ld3 {v0.s, v1.s}[1], [x0]", None, "list of 3");
    check(
        "ld1 {v0.b}[0], [x0]\nld2 {v0.s, v1.s}[1], [x0]\nst4 {v0.d, v1.d, v2.d, v3.d}[1], [x0]",
        None,
    );
}

#[test]
fn neg_has_no_immediate_form() {
    reject("neg x0, #4095", None, "invalid operand");
    reject("neg x0, .", None, "invalid operand");
    reject("negs w0, #1", None, "invalid operand");
    check("neg x0, x1\nnegs w0, w1, lsl #2\nneg x0, x1, asr #3", None);
}

#[test]
fn alignment_padding_and_max_skip() {
    check(".byte 1\n.align 3\nnop", None);
    check(".byte 1, 2\n.p2align 4\nnop", None);
    check(".byte 1\n.p2align 3,,2\nnop", None);
    check(".byte 1\n.p2align 3,,6\nnop", None);
    check(".byte 1\n.p2align 4,0xff,3\n.byte 2", None);
    check(".byte 1\n.balign 8,0x11,2\n.byte 2", None);
    check(".byte 1\n.balign 8,0x11,7\n.byte 2", None);
    check(".byte 1, 1\n.balignw 4, 0x1234\n.byte 2", None);
    check(".byte 1, 1, 1, 1, 1, 1\n.balignw 8, 0x1234\n.byte 2", None);
    check(
        ".byte 1, 1, 1, 1, 1, 1, 1, 1\n.balignl 16, 0x12345678\n.byte 2",
        None,
    );
    check(".byte 1, 1\n.balignw 8\n.byte 2", None);
    check(".byte 1, 1\n.balignw 8,,3\n.byte 2", None);
    check(".byte 1, 1, 1, 1\n.p2alignl 3, 0x12345678\n.byte 2", None);
    check(".byte 1, 1\n.p2alignw 3, 0x1234\n.byte 2", None);
}

#[test]
fn lo12_alignment_and_range() {
    let src = "adrp x1, data\nldr x1, [x1, :lo12:data + 4]\n.data\n.balign 8\ndata: .quad 0";
    check_error(&format!(".text\n{src}"), None, "section");
    let cfg = config(None, 0x1000).with_section_base(".data", 0x20000);
    let e = assemble(&format!(".text\n{src}"), &cfg).unwrap_err();
    assert!(e.message.contains("alignment"), "{e}");
    for (insn, align) in [("ldr q1", 16), ("ldr h1", 2), ("ldrh w1", 2), ("ldr w1", 4)] {
        let src = format!(
            "adrp x1, data\n{insn}, [x1, :lo12:data + 1]\n.data\n.balign {align}\ndata: .quad 0"
        );
        let e = assemble(&src, &cfg).unwrap_err();
        assert!(e.message.contains("alignment"), "{insn}: {e}");
    }
    // Absolute values must fit the 12-bit field.
    reject("k = -8\nadd x0, x0, :lo12:k", None, "out of range");
    reject("k = 0x12345\nadd x0, x0, :lo12:k", None, "out of range");
    reject("k = 0x12345\nldr x0, [x0, :lo12:k]", None, "out of range");
    check(
        "k = 0x128\nadd x0, x0, :lo12:k\nldr x0, [x0, :lo12:k + 8]",
        None,
    );
}

#[test]
fn scalar_fp_requires_fp() {
    let nofp = Some("-fp-armv8");
    for line in [
        "fmov d0, d1",
        "fadd s0, s1, s2",
        "ldr d0, [x0]",
        "str q0, [x0]",
        "fcvtzs x0, d1",
        "fcmp s0, #0.0",
        "ldr s0, .",
        "ldp q0, q1, [x0]",
        "scvtf d0, x1",
        "fmov s0, #1.0",
        "ldur b0, [x0]",
    ] {
        reject(line, nofp, "fp-armv8");
    }
    check("add x0, x1, x2\nldr x0, [x1]\nprfm pldl1keep, [x0]", None);
    reject("mrs x0, fpcr", nofp, "fp-armv8");
}

#[test]
fn unpredictable_operand_overlaps() {
    let bad = "\
ldr x0, [x0], #8
ldr x0, [x0, #8]!
str x0, [x0, #8]!
str x1, [x1], #8
ldrb w0, [x0, #1]!
strb w0, [x0, #1]!
ldrsw x0, [x0], #4
ldrh w1, [x1], #2
ldrsb x2, [x2, #1]!
ldp x0, x1, [x0], #16
ldp x0, x1, [x1], #16
stp x0, x1, [x0], #16
stp x0, x1, [x1], #16
stp x0, x1, [x0, #16]!
ldp w0, w1, [x0, #8]!
ldpsw x0, x1, [x0, #8]!
ldp x0, x0, [x2]
ldp s0, s0, [x2]
ldp d0, d0, [x0], #8
ldp xzr, xzr, [x2]
ldpsw x0, x0, [x2]
ldpsw x0, x0, [x2], #8
stxr w0, x0, [x2]
stxr w2, x1, [x2]
stxr w1, x1, [x2]
stxr wzr, xzr, [x2]
stlxr w0, x0, [x2]
stxrb w0, w0, [x2]
stxrh w2, w0, [x2]
stxp w0, x0, x1, [x2]
stxp w0, x1, x0, [x2]
stxp w1, x0, x1, [x2]
stxp w2, x0, x1, [x2]
stlxp w2, x0, x1, [x2]
stxp wzr, xzr, xzr, [x2]
ldraa x0, [x0, #8]!
ldrab x0, [x0, #8]!
";
    let mattr = Some("+pauth");
    assert_all_rejected(bad, mattr);
    let good = "\
ldr xzr, [sp], #8
str xzr, [sp, #8]!
ldr x0, [x0]
ldr x0, [x1, #8]!
ldr d0, [x0], #8
ldp x0, x1, [sp], #16
ldp xzr, x1, [sp], #16
stp xzr, xzr, [sp, #-16]!
ldp x0, x0, [x2], #16
ldp x0, x0, [x2, #16]!
ldnp x0, x0, [x2]
ldpsw x0, x1, [x1], #8
ldpsw x0, x1, [x0], #8
stp x0, x0, [x2]
stxr w3, x1, [x2]
stxr w0, x1, [sp]
stxr w1, xzr, [x2]
stxp w3, x1, x1, [x2]
ldxp x0, x0, [x1]
ldxp x0, x1, [x0]
swp x0, x0, [x1]
ldraa x0, [x1, #8]!
ldraa x0, [x0, #8]
";
    check(good, Some("+pauth,+lse"));
}

#[test]
fn operand_forms_llvm_rejects() {
    for (src, needle) in [
        ("tst w3, #1, x5", "invalid operand"),
        ("ldr x0, [x1]!", "invalid operand"),
        ("ldp x0, x1, [x2]!", "invalid operand"),
        ("ldr w0, [x1, x2, uxtx]", "invalid"),
        ("ldr w0, [x1, x2, lsl]", "invalid"),
        ("ldrh w0, [x1, x2, uxtx #1]", "invalid"),
        ("mvn w2, #4095", "invalid operand"),
        ("adds x0, x0, #:lo12:sym\nsym:", "relocation"),
        ("sub x0, x0, :lo12:sym\nsym:", "relocation"),
        ("cmp x0, :lo12:sym\nsym:", "relocation"),
        ("tsb csync", "tracev8.4"),
        (".ascii \"\\400\"", "octal"),
        (".byte 'a", "character"),
        ("x: nop\nadrp x0, :pg_hi21:x", "relocation"),
        ("sxtw w0, w1", "invalid operand"),
        ("uxtb x0, x1", "invalid operand"),
        ("uxtw w0, w1", "invalid operand"),
        ("add x0, xzr, #1", "invalid operand"),
        ("add xzr, x1, #1", "invalid operand"),
        ("cmp xzr, #1", "invalid operand"),
    ] {
        reject(src, None, needle);
    }
    reject(".asciz \"a\" \"b\"", None, "end of statement");
}

#[test]
fn syntax_llvm_accepts() {
    check("fcvt h0, d1\nfcvt d0, h1\nfcvt h0, s1\nfcvt s0, h1", None);
    check(
        "add x0, xzr, x1\ncmp xzr, x1\ncmn xzr, x1, lsl #2\nadd xzr, x1, x2\nadds xzr, x1, #1\n\
         subs w0, wzr, w1\nadd x0, sp, x1\ncmp wsp, w1",
        None,
    );
    check(
        "beq .\nbne .+8\nbgt .\nbhi .\nblo .\nbhs .\nbcs .\nbls .\nbal .\nbvs .",
        None,
    );
    check("udf #5\nudf #65535\nudf #0", None);
    check_error("udf #65536", None, "range");
    check(".ascii \"a\" \"b\",  \"c\"", None);
    check("ld1 {v0.4s}, [x0], xzr\nst1 {v0.s}[1], [x0], xzr", None);
    check(
        "cmle v0.4s, v1.4s, v2.4s\ncmlt d0, d1, d2\ncmlo v0.4s, v1.4s, v2.4s\ncmls d0, d1, d2\n\
         fcmle v0.4s, v1.4s, v2.4s\nfcmlt s0, s1, s2\nfacle v0.4s, v1.4s, v2.4s\n\
         faclt s0, s1, s2\ncmle v0.4s, v1.4s, #0",
        None,
    );
    check(
        "mov v0.1d, v1.1d\nmov v0.4h, v1.4h\nmov v0.2d, v1.2d\nmov v0.2s, v1.2s\nmov v0.8h, v1.8h",
        None,
    );
    check_error("mov v0.2d, v1.4s", None, "arrangement");
    check(
        "sxtb x0, x1\nsxth x0, x1\nsxtw x0, x1\nsxtw x0, w1\nsxtb w0, w1\nuxtb w0, w1\nuxtb x0, w1\n\
         uxth x0, w1\nuxtw x0, w1\nuxtw x0, x1\nuxtw x0, xzr",
        None,
    );
    check(
        "mov x0, #-0xffffffffffffffff\nmov x0, #-0x8000000000000001\nmov w0, #0x1ffffffff\n\
         mov w0, #-0x80000001\nmov x0, #0xffffffffffffffff",
        None,
    );
    check(
        "prfm pldslckeep, [x0]\nprfm pldslcstrm, [x0]\nprfm plislckeep, [x0]\n\
         prfm plislcstrm, [x0]\nprfm pstslckeep, [x0]\nprfm pstslcstrm, [x0]",
        None,
    );
    check(
        "str x31, [sp]\nldr x31, [sp]\nldrb w31, [sp]\nadd x31, x1, x2\nmov x31, x1",
        None,
    );
    check("tsb csync", Some("+tracev8.4"));
    check(
        "mrs x0, icv_hppir_el1\nmsr icv_hppir_el1, x0\nmrs x0, icv_hapr_el1",
        None,
    );
    check(
        "ldr x0, [x1, x2, lsl #0]\nldr x0, [x1, x2, sxtx]\nldrb w0, [x1, x2, sxtx #0]",
        None,
    );
}

// ---------------------------------------------------------------------------
// Regression tests for the second review round
// ---------------------------------------------------------------------------

#[test]
fn literal_pool_dedup_respects_redefinition_and_local_labels() {
    check_at(
        "a: nop\nb: nop\n.set x, a\nldr x0, =x\n.set x, b\nldr x1, =x",
        None,
        0x1000,
        &[],
    );
    check_at(
        "a: nop\nb: nop\n.set x, a\nldr x0, =x\n.ltorg\n.set x, b\nldr x1, =x",
        None,
        0x1000,
        &[],
    );
    check_at(
        "ldr x0, =1f\n1: nop\nldr x1, =1b\n.ltorg\nldr x2, =1b",
        None,
        0x1000,
        &[],
    );
    check_at(
        "1: nop\nldr x0, =1b\n1: nop\nldr x1, =1b\nldr x2, =1b",
        None,
        0x1000,
        &[],
    );
}

#[test]
fn compare_aliases_need_two_register_operands() {
    for line in [
        "cmlt v0.4s, #0, v1.4s",
        "cmle v0.4s, #0, v1.4s",
        "fcmle v0.4s, #0, v1.4s",
        "fcmlt v7.4h, #0, v31.4h",
        "cmlt d0, #0, d1",
        "fcmlt s0, #0, s1",
    ] {
        reject(line, Some("+fullfp16"), "invalid operand");
    }
    for line in [
        "fcmle h0, h1, h2",
        "fcmlt h0, h1, h2",
        "faclt h0, h1, h2",
        "facle h0, h1, h2",
    ] {
        reject(line, Some("+fullfp16"), "invalid operand");
    }
    check("fcmge h0, h1, h2\ncmlt v0.4s, v1.4s, #0", Some("+fullfp16"));
}

#[test]
fn unscaled_loads_have_no_writeback() {
    for line in [
        "ldur x0, [x1, #8]!",
        "stur x0, [x1, #8]!",
        "ldurb w0, [x1, #8]!",
        "ldursw x0, [x1, #8]!",
        "ldur d0, [x1, #8]!",
        "stur q0, [x1, #8]!",
        "ldur x0, [x1], #8",
    ] {
        reject(line, None, "invalid operand");
    }
    check("ldur x0, [x1, #8]\nstur q0, [x1, #-8]", None);
}

#[test]
fn unit_aligns_without_fill_pad_code_with_nops() {
    check(".byte 1\n.balignw 8\nnop", None);
    check(".byte 1\n.balignl 8\nnop", None);
    check(".byte 1\n.p2alignw 3\nnop", None);
    check(".byte 1\n.p2alignl 3\nnop", None);
    check(".byte 1, 1\n.balignw 8\n.byte 2", None);
}

#[test]
fn ldpsw_pre_index_rules() {
    assert_all_rejected(
        "ldpsw x1, x0, [x0, #16]!\nldpsw x0, x1, [x1, #-16]!\nldpsw x0, x1, [x0, #16]!\n\
         ldpsw x0, x0, [x2]\nldpsw x0, x0, [x2], #8",
        None,
    );
    check(
        "ldpsw x1, x1, [x0, #16]!\nldpsw x0, x0, [sp, #16]!\nldpsw x0, x1, [x0], #8\n\
         ldpsw x0, x1, [x1], #8",
        None,
    );
}

#[test]
fn mov_vector_arrangements() {
    reject("mov v0.2h, v1.2h", None, "arrangement");
    reject("mov v0.1q, v1.1q", None, "arrangement");
}

#[test]
fn align_max_skip_must_be_positive() {
    reject(".p2align 3,,0", None, "never be satisfied");
    reject(".p2align 3,,-1", None, "never be satisfied");
}

#[test]
fn long_forward_definition_chains() {
    let mut src = String::from(".word a3000\n");
    for i in 1..=3000 {
        src.push_str(&format!("a{i} = a{} + 1\n", i - 1));
    }
    src.push_str("a0 = 5\n");
    check(&src, None);
    check_error(".word x\nx = y + 1\ny = z\nz = x", None, "recursively");
}

#[test]
fn expression_semantics_match_llvm() {
    check(
        ".quad 1+2<<1, 1+3&1, 5|3&1, 6^3&5, 8-2|1, -16>>2, 5||0, 1&&2, 3<4, \
         0xffffffffffffffff+1, 0x8000000000000000/2",
        None,
    );
    check(
        ".quad 0x7fffffffffffffff+1, 0xffffffffffffffff*2, 1<<63, 3-5>>1, 7!2, \
         1+2*3-4/2%5, 2*3<<1, 1<<2+1, ~5, !0, 1<<64, 1>>65",
        None,
    );
    check(
        ".quad -1>>1, 0x8000000000000000>>63, -7/2, -7%3, 5>3>1, 2-3<1, 1==1, 1!=1",
        None,
    );
    check(".quad 0x8000000000000000 < 1, 0xffffffffffffffff > 0", None);
    reject(".quad 0x10000000000000000", None, "out of range");
    // Arithmetic on high addresses wraps instead of overflowing.
    check_at(
        "b . + 8\nnop\nadr x0, . + 4\nldr x1, =. + 8",
        None,
        0xffff_0000_0000_0000,
        &[],
    );
}

// ---------------------------------------------------------------------------
// Third review round
// ---------------------------------------------------------------------------

#[test]
fn unit_aligns_with_whole_unit_padding_match_llvm() {
    for (pre, dir) in [
        (".byte 1,1", ".balignw 8"),
        (".word 1", ".balignl 8"),
        (".byte 1,1", ".balignw 8, 0x1234"),
        (".word 1", ".p2alignl 3"),
        (".byte 1,1", ".p2alignw 3, 0xabcd"),
        (".quad 1", ".balign 16"),
        (".word 1", ".balignl 16, 0x11223344"),
    ] {
        let src = format!("nop\n.quad d2\n.data\n{pre}\n{dir}\n.byte 2\nd2: .byte 9");
        check_at(&src, None, 0x1000, &[(".data", 0x4000)]);
    }
}

#[test]
fn unit_aligns_with_partial_unit_padding_are_errors() {
    for (dir, msg) in [
        (
            ".balignw 8",
            "padding of 7 bytes is not a multiple of the 2-byte",
        ),
        (
            ".balignl 8",
            "padding of 7 bytes is not a multiple of the 4-byte",
        ),
        (".balignw 8, 0x1234", "padding of 7 bytes"),
        (".p2alignl 3", "padding of 7 bytes"),
        (".p2alignw 3, 0xabcd", "padding of 7 bytes"),
        (".balignl 16, 0x11223344", "padding of 15 bytes"),
    ] {
        let src = format!(".data\n.byte 1\n{dir}\n.byte 2");
        let cfg = config(None, 0x1000).with_section_base(".data", 0x4000);
        let e = assemble(&src, &cfg).unwrap_err();
        assert!(e.message.contains(msg), "{dir}: {e}");
    }
    // Code with an explicit fill value is an error too; without one it is NOP padded.
    check_error(".byte 1\n.balignl 8, 0x11223344", None, "not a multiple");
    check("nop\n.byte 1\n.balignl 16", None);
}

#[test]
fn fmov_raw_imm8_for_lowercase_hex_literals() {
    for src in [
        "fmov d0, #0x10",
        "fmov d0, #0xff",
        "fmov d0, #0xFF",
        "fmov d0, #0x0",
        "fmov d0, #0x80",
        "fmov s0, #0x70",
        "fmov d0, #0xffffffffffffffff",
        "fmov d0, #0xfffffffffffffffe",
        "fmov s0, #0xfffffffffffffffd",
        "fmov d0, #0x8000000000000000",
        "fmov d0, #0xffffffffffffff00",
        "fmov v0.2d, #0xffffffffffffffff",
        "fmov v0.4s, #0x70",
        "fmov v0.2s, #0x70",
        "fmov d0, #16",
        "fmov d0, #-2",
        "fmov d0, #010",
        "fmov d0, #-010",
        "fmov d0, #1e1",
        "fmov d0, #0",
        "fmov v0.4s, #16",
    ] {
        check(src, None);
    }
    check("fmov h0, #0xfffffffffffffffc", Some("+fullfp16"));
    check("fmov v0.4h, #0x70", Some("+fullfp16"));
    for src in [
        "fmov d0, #0x100",
        "fmov d0, #0x1ff",
        "fmov d0, #0x7fffffffffffffff",
        "fmov d0, #-0x2",
        "fmov d0, #-0xffffffffffffffff",
        "fmov d0, #0xffffffffffffffff + 0",
        "fmov d0, #0x10 + 0",
        "fmov d0, #1 + 1",
        "fmov d0, #18446744073709551615",
        "fmov d0, #9223372036854775808",
        "fmov d0, #0X10",
        "fmov d0, #0b11111111",
        "fmov d0, #0b1",
        "fmov d0, #-0",
        "fmov d0, #+2",
        "fmov d0, #K",
        "fmov v0.2s, #0b1",
    ] {
        reject(src, None, "");
    }
}

#[test]
fn float_directives_reject_hex_integers() {
    for src in [
        ".float 0xffffffffffffffff",
        ".double 0x8000000000000000",
        ".float 0x10",
        ".float -0x1",
        ".double 0b1",
        ".float 0X1",
    ] {
        reject(src, None, "invalid floating point literal");
    }
    for src in [".float 1", ".double -3", ".float 010", ".single 7"] {
        check(src, None);
    }
}

#[test]
fn unused_cyclic_definitions_are_errors() {
    check_error("a = b\nb = a", None, "cyclic dependency");
    check_error("a = a + 1", None, "recursive use");
    check("a = 1\na = a + 1\n.word a", None);
    check(".set a, 1\n.set a, a + 1\nb = a", None);
}

#[test]
fn ext_immediates_keep_the_low_bits() {
    for imm in ["#0xffffffffffffffff", "#-1", "#16", "#32", "#17"] {
        check(&format!("ext v0.16b, v1.16b, v2.16b, {imm}"), None);
        check(&format!("ext v0.8b, v1.8b, v2.8b, {imm}"), None);
    }
}

#[test]
fn diamond_and_repeated_symbol_dependencies() {
    check(".word a\na = b + b\nb = 1", None);
    check("a = b + b\nb = 1\n.word a", None);
    check(".word a\na = b + c\nb = c + 1\nc = 5", None);
    check(
        ".word a\na = b + c + b + c\nb = d + d\nc = d + b\nd = 2",
        None,
    );
    check_error(".word a\na = b + b\nb = a", None, "recursively");
    check_error(".word a\na = b + c\nb = c\nc = a", None, "recursively");
}

#[test]
fn adrp_page_numbers_wrap() {
    check_at("nop\nadrp x0, . - 0x1000", None, 0, &[]);
    check_at("nop\nadrp x0, lab - 0x3000\nlab:", None, 0, &[]);
    check_at("nop\nadrp x0, . - 0x1000", None, 0x10_0000, &[]);
}

#[test]
fn forward_symbol_pool_entries_resolve_to_the_first_definition() {
    check_at(
        "ldr x0, =y\n.set y, lab\nldr x1, =y\nlab: nop",
        None,
        0x1000,
        &[],
    );
    check_at(
        "ldr x0, =y\n.set y, lab\n.ltorg\nldr x1, =y\nlab: nop",
        None,
        0x1000,
        &[],
    );
    check_at(
        "ldr x0, =y\n.set y, lab\nldr x1, =y\n.set y, lab2\nldr x2, =y\nlab: nop\nlab2: nop",
        None,
        0x1000,
        &[],
    );
}

#[test]
fn wide_literals_wrap_to_64_bits() {
    check(
        ".word 0xffffffffffffffff\n.byte 0xffffffffffffffff\n.hword 0xffffffffffff8000\n\
         .quad -0xffffffffffffffff\n.quad ~0xffffffffffffffff\n.quad -0x8000000000000000",
        None,
    );
    check(
        "add x0, x1, #0xffffffffffffffff\nldr x0, [x1, #0xfffffffffffffff8]\nmov x0, #-1",
        None,
    );
    reject("movz x0, #0xffffffffffffffff", None, "range");
}

/// Immediates that depend on the load address need a relocation: LLVM rejects them, so do we.
/// Label differences and absolute constants are fine, as are the relocation operators.
#[test]
fn label_dependent_immediates() {
    let header = "start: nop\nlab: nop\n";
    let bad = "add x0, x0, #lab\nmov x0, #lab\ntbz x0, #lab, lab\nldr x0, [x0, #lab]\n\
               add x0, x0, #(lab + 1)\nmovz x0, #(lab - start + lab)\nsub x0, x0, #lab\n\
               ldur x0, [x0, #lab]\nmovz x0, #lab, lsl #16\ncmp x0, #lab\nand x0, x0, #lab\n";
    let rejected = llc_rejected_lines(&format!("{header}{bad}"), None);
    assert_eq!(
        rejected.len(),
        bad.lines().count(),
        "LLVM rejects every line: {rejected:?}"
    );
    for line in bad.lines() {
        let ours = assemble(&format!("{header}{line}"), &config(None, 0));
        assert!(
            ours.is_err(),
            "`{line}` must be rejected: it depends on the load address"
        );
    }
    let good = "start: nop\nlab: nop\n.equ K, 3\nadd x0, x0, #(lab - start)\n\
                add x0, x0, #K\nmov x1, #(lab - start + 8)\n\
                ldr x0, [x0, #(lab - start + 4)]\nadd x0, x0, :lo12:lab\nmovz x0, #:abs_g0:lab\n\
                adr x0, lab\nadrp x0, lab\nb lab\ncbz x0, lab\ntbz x0, #3, lab\nldr x0, lab\n\
                ldr x0, =lab\nadd x0, x0, #(. - start)\n.word lab\n";
    check_at(good, None, 0x1000, &[]);
    check_at(good, None, 0, &[]);
}

/// A register range of one register is not a list LLVM accepts.
#[test]
fn degenerate_register_ranges() {
    assert_all_rejected(
        "ld1 {v0.16b-v0.16b}, [x0]\nld1 {v31.16b-v31.16b}, [x0]\n\
         tbl v0.16b, {v1.16b-v1.16b}, v2.16b\nst1 {v0.s-v0.s}[1], [x0]\n",
        None,
    );
    check(
        "ld1 {v0.16b-v1.16b}, [x0]\nld1 {v31.16b-v0.16b}, [x0]\nld1 {v0.16b}, [x0]\n",
        None,
    );
}

/// Symbols defined as `.` or as label differences are addresses, not absolute values.
#[test]
fn symbols_defined_from_dot() {
    let good = [
        "msg: .ascii \"hello\"\n.equ len, . - msg\n.p2align 2\nmov x0, #len\n",
        "start: nop\nhere = .\nadd x0, x0, #(here - start)\n",
        "start: nop\n.equ e, .\n.equ sz, e - start\nmov x0, #sz\n",
        "msg: .ascii \"hello world!\"\n.set n, (. - msg) / 4\nmov x1, #n\n",
        "start: nop\n.equ here, .\nmov x0, #(start - here)\n",
    ];
    for src in good {
        check_at(src, None, 0x1000, &[]);
        check_at(src, None, 0, &[]);
    }
    let bad = "s: nop\n.equ h, .\nmov x0, #h\n";
    assert!(assemble(bad, &config(None, 0)).is_err());
    assert!(!llc_rejected_lines(bad, None).is_empty());
}

/// Label differences are only known after layout: LLVM takes them where a fixup can carry them
/// (`add`, scaled offsets, `mov` of a small value) and rejects them as shift amounts, bit
/// positions, logical immediates and the like.
#[test]
fn label_differences_need_a_fixup() {
    let header = "s0: nop\nl0: nop\n";
    let bad = "lsl x1, x1, #(l0 - s0)\nlsr x1, x1, #(l0 - s0)\nasr x1, x1, #(l0 - s0)\n\
               ror x1, x1, #(l0 - s0)\nubfx x1, x1, #(l0 - s0), #1\nsbfiz x1, x1, #1, #(l0 - s0)\n\
               and x0, x0, #(l0 - s0 + 3)\ntst x0, #(l0 - s0 + 3)\ntbz x0, #(l0 - s0), s0\n\
               movi v0.4s, #(l0 - s0)\nsvc #(l0 - s0)\nldur x0, [x0, #(l0 - s0)]\n\
               add x0, x0, #(l0 - s0 + 4092)\nmov x0, #(l0 - s0 + 65532)\nsub x0, x0, #(l0 - s0 - 8)\n\
               movz x0, #(l0 - s0)\nldp x0, x1, [x0, #(l0 - s0)]\nfcvtzs x0, d0, #(l0 - s0)\n";
    let rejected = llc_rejected_lines(&format!("{header}{bad}"), None);
    assert_eq!(rejected.len(), bad.lines().count(), "{rejected:?}");
    for line in bad.lines() {
        assert!(
            assemble(&format!("{header}{line}"), &config(None, 0)).is_err(),
            "`{line}` must be rejected"
        );
    }
    check_at(
        &format!(
            "{header}add x0, x0, #(l0 - s0)\nmov x1, #(l0 - s0 + 8)\nmov x1, #(l0 - s0 - 5)\n\
             ldr x0, [x0, #(l0 - s0 + 4)]\nstrb w0, [x0, #(l0 - s0)]\ncmp x0, #(l0 - s0)\n\
             sub x0, x0, #(l0 - s0), lsl #12\n"
        ),
        None,
        0x1000,
        &[],
    );
}

/// A symbol defined as a difference of labels is no constant for `add`, `cmp` or an address
/// offset, but `mov` takes it; `.inst` needs a constant and alignments a foldable difference.
#[test]
fn symbols_for_label_differences() {
    let header = "s: nop\nnop\ne: nop\n.equ d, e - s\n.equ d2, d\n.set f, d + 8\n";
    let bad = "add x0, x1, #d\nadd x0, x1, #d2\nadd x0, x1, #f\ncmp x0, #d\nsub sp, sp, #d\n\
               add x0, x1, #d, lsl #12\nldr x0, [x1, #d2]\nldrb w0, [x1, #d]\n\
               .inst (0xd503201f + (e - s) - 8)\n.inst (0xd503201f + d - 8)\n\
               ext v0.16b, v1.16b, v2.16b, #(e - s)\nucvtf s0, w1, #(e - s)\n";
    let rejected = llc_rejected_lines(&format!("{header}{bad}"), None);
    // `ext` and `ucvtf` are accepted by LLVM, which encodes garbage; see the module docs.
    assert!(rejected.len() >= bad.lines().count() - 2, "{rejected:?}");
    for line in bad.lines() {
        assert!(
            assemble(&format!("{header}{line}"), &config(None, 0)).is_err(),
            "`{line}` must be rejected"
        );
    }
    check_at(
        &format!(
            "{header}mov x0, #d\nmov x0, #d2\nmov x0, #f\nadd x0, x1, #(d + 1)\n\
             ldr w0, [x1, #(d2 + 4)]\n.inst 0xd503201f + 8\n.balign (e - s)\n"
        ),
        None,
        0,
        &[],
    );
    // After an alignment the labels belong to different fragments, and LLVM no longer folds.
    let after = "s: nop\n.balign 4\ne: nop\n.balign (e - s)\n";
    assert!(!llc_rejected_lines(after, None).is_empty());
    assert!(assemble(after, &config(None, 0)).is_err());
}

/// A 32-bit logical immediate must be a sign extension of its low half; `mov w` truncates.
#[test]
fn logical_immediates_of_32_bit_registers() {
    let bad = "and w0, w1, #4294967297\norr w0, w1, #0x100000001\neor w0, w1, #0x5555555555555555\n\
               ands w0, w1, #0x1ffffffff\ntst w0, #4294967297\nbic w0, w1, #0x100000001\n\
               orn w0, w1, #0x100000001\nmov w0, #0x5555555555555555\n";
    assert_all_rejected(bad, None);
    check(
        "and w0, w1, #0xffffffff00000001\nand w0, w1, #-2\norr w0, w1, #0x55555555\n\
         mov w0, #4294967297\nmov w0, #4294967296\nmov w0, #-4294967297\nmov w0, #0xaaaaaaaa\n",
        None,
    );
}

/// An alignment argument folds a difference of labels of one fragment, wherever the directive
/// is; only an alignment or a literal-pool flush between the labels splits them.
#[test]
fn alignment_with_label_differences() {
    let good = [
        "1: nop\nnop\n2:\n.balign (2b - 1b)\n",
        "1: nop\nnop\n2:\n.p2align (2b - 1b)/4\n",
        "1: nop\nnop\n2: .balign 4*(2b - 1b)\n",
        "s: nop\nnop\ne:\n.set d1, e - s\nd2 = d1\n.balign d2\n",
        "s: nop\nnop\ne:\n.equ d, e - s\n.balign d\n",
        "s: nop\nnop\ne:\n.equ d, e - s\n.equ d2, d\n.p2align d2/4\n",
        "s: nop\n.skip 4\ne:\n.p2align (e-s)/4\n",
        "s: nop\n.fill 1,4,7\ne:\n.balign (e-s)\n",
        "s: nop\nnop\ne:\n.skip 4\n.balign (e - s)\n",
        "s: nop\nnop\ne:\n.space 4,1\n.p2align (e-s)/4\n",
        "s: nop\nnop\ne:\nnop\n.balign 8\n.balign (e - s)\n",
        "s: nop\nnop\ne:\n.balign (e - s)\n.balign (e - s)\n",
        "s: nop\nnop\ne:\n.ltorg\n.balign (e - s)\n",
    ];
    for src in good {
        check_at(src, None, 0, &[]);
    }
    let bad = [
        "s: nop\n.balign 4\ne: nop\n.balign (e - s)\n",
        "s: nop\nnop\ne:\n.balign e\n",
        "s: nop\nnop\ne:\n.balign (e + s)\n",
        "s: nop\nnop\ne:\n.inst (0xd503201f + e - s - 8)\n",
    ];
    for src in bad {
        assert!(assemble(src, &config(None, 0)).is_err(), "{src}");
        assert!(!llc_rejected_lines(src, None).is_empty(), "{src}");
    }
}

/// Only an alignment or pool flush in the labels' own section splits their fragment.
#[test]
fn alignment_in_another_section() {
    let good = [
        "s: nop\n.section .o2,\"ax\"\n.balign 8\n.text\nnop\ne:\n.balign (e - s)\n",
        "s: nop\n.pushsection .o2,\"ax\"\n.balign 8\n.popsection\nnop\ne:\n.balign (e - s)\n",
        "s: nop\n.section .o2,\"ax\"\nldr x0, =0x1234567890\n.ltorg\n.text\nnop\ne:\n.balign (e - s)\n",
    ];
    for src in good {
        check_at(src, None, 0, &[(".o2", 0x1000)]);
    }
    let bad = "s: nop\n.balign 8\nnop\ne:\n.balign (e - s)\n";
    assert!(assemble(bad, &config(None, 0)).is_err());
    assert!(!llc_rejected_lines(bad, None).is_empty());
}

// ---------------------------------------------------------------------------
// Gap-filling round: features, system registers and operations, fixed-point quirk
// ---------------------------------------------------------------------------

#[test]
fn corpus_system_registers_by_feature() {
    corpus_sections(
        include_str!("aarch64/gaps_sysreg.s"),
        include_str!("aarch64/gaps_sysreg.err.s"),
    );
}

#[test]
fn corpus_system_operations_by_feature() {
    corpus_sections(
        include_str!("aarch64/gaps_sysop.s"),
        include_str!("aarch64/gaps_sysop.err.s"),
    );
}

#[test]
fn fixed_point_conversions_are_not_range_checked_like_llvm() {
    // LLVM wraps the scale field of `scvtf`/`ucvtf` (`#0` assembles as `#32` for a W source,
    // `#33` as `#1`); the `fcvtz*` forms keep their range check.
    let src = "scvtf s0, w1, #0\nscvtf s0, w1, #1\nscvtf s0, w1, #33\nscvtf s0, w1, #-3\n\
               scvtf d0, w1, #0\nscvtf d0, x1, #0\nscvtf d0, x1, #65\nscvtf s0, x1, #1000\n\
               ucvtf s0, w1, #0\nucvtf d0, x1, #0\nucvtf d0, w1, #64\nucvtf h0, w1, #0\n\
               scvtf h0, x1, #0\nscvtf s0, w1, #4294967296\nucvtf d0, x1, #18446744073709551615\n";
    check(src, Some("+fullfp16"));
    let rejected = "fcvtzs w0, s1, #0\nfcvtzs x0, d1, #0\nfcvtzu w0, s1, #33\nscvtf s0, s1, #0\n\
                    scvtf v0.4s, v1.4s, #0\nscvtf s0, w1, #18446744073709551616\n";
    assert_all_rejected(rejected, Some("+fullfp16"));
}

#[test]
fn extended_register_operands_of_w_registers() {
    // `uxtx`/`sxtx` with W registers encode (option 3/7 with sf=0), as in LLVM.
    let src = "add w0, w10, w1, sxtx #2\nadd w0, w1, w2, uxtx\nsub w21, w4, w15, sxtx\n\
               adds w28, w0, w19, uxtx #1\ncmp w1, w2, sxtx\ncmn w1, w2, uxtx #4\n\
               add wsp, w1, w2, uxtx #3\nsubs w0, wsp, w2, sxtx #4\n";
    check(src, None);
    let rejected = "add w0, w10, x1, sxtx #2\nadd w0, w1, x2, uxtx\nadd x0, x1, w2, sxtx\n\
                    add w0, w1, w2, sxtx #5\n";
    assert_all_rejected(rejected, None);
}

#[test]
fn corpus_mops() {
    corpus_sections(
        include_str!("aarch64/gaps_mops.s"),
        include_str!("aarch64/gaps_mops.err.s"),
    );
}

#[test]
fn corpus_wfxt_hbc_cpa_cssc_xs_and_hints() {
    // wfet/wfit, bc.cond, addpt/subpt/maddpt/msubpt, abs/cnt/ctz/smax/smin/umax/umin,
    // `dsb <x>nxs`, rprfm and chkfeat (the last two need no feature).
    corpus_sections(
        include_str!("aarch64/gaps_misc.s"),
        include_str!("aarch64/gaps_misc.err.s"),
    );
}

#[test]
fn corpus_bf16_i8mm_and_frint3264_vectors() {
    corpus_sections(
        include_str!("aarch64/gaps_bf16_i8mm.s"),
        include_str!("aarch64/gaps_bf16_i8mm.err.s"),
    );
}

/// Whole programs (macros, conditional assembly, repetition), one per `//## <mattr>` section.
/// A program that LLVM rejects must be rejected here too.
fn corpus_programs(ok: &str, err: &str) {
    for (mattr, body) in sections(ok) {
        check(&body, mattr);
    }
    for (mattr, body) in sections(err) {
        assert!(
            !llc_rejected_lines(&body, mattr).is_empty(),
            "LLVM accepts:\n{body}"
        );
        assert!(
            assemble(&body, &config(mattr, 0)).is_err(),
            "LLVM rejects but we accept:\n{body}"
        );
    }
}

#[test]
fn corpus_macros_conditionals_and_repetition() {
    corpus_programs(
        include_str!("aarch64/gaps_directives.s"),
        include_str!("aarch64/gaps_directives.err.s"),
    );
    corpus_programs(
        include_str!("aarch64/gaps_directives2.s"),
        include_str!("aarch64/gaps_directives2.err.s"),
    );
}

#[test]
fn space_sizes_may_use_labels_defined_later() {
    // `.skip (e - s)` with `s` and `e` after it, and the absolute-expression requirement.
    // Sizes that only converge by LLVM's bounded relaxation (`s: nop; .skip (e - s); e:`) are
    // rejected here; see the module documentation.
    corpus_programs(
        include_str!("aarch64/gaps_skip.s"),
        include_str!("aarch64/gaps_skip.err.s"),
    );
    corpus_programs(
        include_str!("aarch64/gaps_skip2.s"),
        include_str!("aarch64/gaps_skip2.err.s"),
    );
}

#[test]
fn macro_and_skip_corner_cases() {
    corpus_programs(
        include_str!("aarch64/gaps_directives3.s"),
        include_str!("aarch64/gaps_directives3.err.s"),
    );
    corpus_programs(
        include_str!("aarch64/gaps_skip3.s"),
        include_str!("aarch64/gaps_skip3.err.s"),
    );
}

/// Sizes that depend on themselves are rejected here, also through the alignment padding or
/// literal pool between the labels (LLVM evaluates them against stale offsets and gives up
/// after a few rounds, so its result is arbitrary or, for a few, only coincides with ours).
#[test]
fn self_referential_space_sizes_are_rejected() {
    for src in [
        "s: nop\n.skip (e - s)\ne: nop\n",
        "a: nop\n.skip (c - a) & 4\nb: nop\nc: nop\n",
        "start: nop\n.skip (16 - ((end - start) & 15)) & 15\nend: nop\n",
        "start: .word 1\n.skip ((end-start) % 8)\nend: nop\n",
        "a: .skip 4 - (b-a)\nb:\n",
        "s: .skip (e - s)\ne: nop\n",
        ".skip (e - s)\ns: .skip (e - s)\ne: nop\n",
        "nop\n.skip 1f - .\n1: nop\n",
        "s: nop\n.skip (e - s) / 2\ne: nop\n",
        "nop\nL3:\n.skip ((L0 - L3) & 256)\nL0:\nnop\n",
        ".skip c-b\nb: ldr x0, =0x1122334455\n.ltorg\nc: nop\n",
        ".skip c-b\n.p2align 4,,4\nb: .byte 1\n.p2align 3\nc: nop\n",
        ".skip c-b\nb: .fill 3,1,0xaa\n.p2align 2\nc: nop\n",
        ".skip c-b\nb: nop\n.p2align 3\nc: nop\n.p2align 3\nd: nop\n",
        ".skip c-b\nb: .hword 2\n.ltorg\nc: nop\n",
        ".skip (e - s)\n.balign 16\ns: nop\n.balign 8\ne: nop\n",
        ".skip d-c\nb: nop\n.p2align 3\nc: nop\n.p2align 3\nd: nop\n",
        "X: nop\n.word 7\n.skip (c - b)&8\n.word 7\nb: nop\n.skip ((. - X)&8)\nc: nop\n",
    ] {
        let e = assemble(src, &config(None, 0)).unwrap_err();
        assert!(e.message.contains("depends on itself"), "{src}: {e}");
    }
}

/// Runaway expansions are clean errors (LLVM takes minutes or aborts on these).
#[test]
fn runaway_expansions_are_errors() {
    for src in [
        ".rept 100000000000\n.endr\n".to_string(),
        // `.` has no value while macros are expanded (llc runs out of memory on this one).
        ".rept .\nnop\n.endr\n".to_string(),
        ".macro m a\nm \\a\\a\\a\\a\n.endm\nm x\n".to_string(),
        ".rept 1\n".repeat(20000) + &".endr\n".repeat(20000),
    ] {
        assert!(assemble(&src, &config(None, 0)).is_err());
    }
}

#[test]
fn flag_setting_extended_register_with_w_index() {
    // `adds x0, x1, w2, uxtx` and `cmp x1, w2, lsl #2` are accepted by LLVM only in the
    // flag-setting forms (and `add x0, x1, w2, uxtx` is not).
    corpus_sections(
        include_str!("aarch64/gaps_ext_w.s"),
        include_str!("aarch64/gaps_ext_w.err.s"),
    );
}

#[test]
fn chained_space_sizes() {
    corpus_programs(
        include_str!("aarch64/gaps_skip4.s"),
        include_str!("aarch64/gaps_skip4.err.s"),
    );
}

/// Run `f` on a thread with the default 2 MiB stack, so that native recursion that grows with
/// the input shows up as a stack overflow.
fn on_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn deeply_nested_repetition_does_not_overflow_the_stack() {
    on_small_stack(|| {
        // LLVM accepts 300 levels; 1000 must work here too, and deeper nesting is an error.
        let n = 1000;
        let src = ".rept 1\n".repeat(n) + "nop\n" + &".endr\n".repeat(n);
        assert_eq!(
            assemble(&src, &config(None, 0)).unwrap().text_bytes(),
            [0x1f, 0x20, 0x03, 0xd5]
        );
        let n = 3000;
        let src = ".rept 1\n".repeat(n) + "nop\n" + &".endr\n".repeat(n);
        assert!(assemble(&src, &config(None, 0)).is_err());
    });
}

#[test]
fn deep_macro_recursion_and_conditional_nesting_fit_a_small_stack() {
    on_small_stack(|| {
        // Recursive macros (LLVM allows 20 levels) and a long chain of nested `.if`s.
        let src = ".macro m n\n.if \\n > 0\nm \"(\\n - 1)\"\n.endif\nnop\n.endm\nm 18\n";
        assert_eq!(
            assemble(src, &config(None, 0)).unwrap().text_bytes().len(),
            19 * 4
        );
        let src = ".macro m\nm\n.endm\nm\n";
        assert!(assemble(src, &config(None, 0)).is_err());
        let n = 20000;
        let src = ".if 1\n".repeat(n) + "nop\n" + &".endif\n".repeat(n);
        assert_eq!(
            assemble(&src, &config(None, 0)).unwrap().text_bytes().len(),
            4
        );
    });
}

#[test]
fn shifted_register_with_sp_only_takes_lsl() {
    corpus_sections(
        include_str!("aarch64/gaps_sp_shift.s"),
        include_str!("aarch64/gaps_sp_shift.err.s"),
    );
    corpus_programs(
        include_str!("aarch64/gaps_directives4.s"),
        include_str!("aarch64/gaps_directives4.err.s"),
    );
}

#[test]
fn acyclic_space_sizes_match_llvm() {
    corpus_programs(
        include_str!("aarch64/gaps_skip5.s"),
        include_str!("aarch64/gaps_skip5.err.s"),
    );
}

#[test]
fn add_sub_cmp_sp_zr_width_and_modifier_sweep() {
    // Every add/adds/sub/subs/cmp/cmn with SP/WSP/ZR operands, X/W indexes and extends or shifts
    // (all the accepted forms, and every sixth rejected one).
    corpus_sections(
        include_str!("aarch64/gaps_add_sweep.s"),
        include_str!("aarch64/gaps_add_sweep.err.s"),
    );
}

#[test]
fn upper_case_block_terminators_end_the_instantiation() {
    corpus_programs(
        include_str!("aarch64/gaps_directives5.s"),
        include_str!("aarch64/gaps_directives5.err.s"),
    );
}

#[test]
fn space_and_fill_operands_must_be_absolute() {
    // A section-relative value (a label, `.`) through any operator but a difference of labels
    // of one section is not absolute, whether the label comes before or after the directive.
    // (`.rept`/`.if` with a label difference are folded by LLVM and are an error here.)
    corpus_programs(
        include_str!("aarch64/gaps_absolute.s"),
        include_str!("aarch64/gaps_absolute.err.s"),
    );
}

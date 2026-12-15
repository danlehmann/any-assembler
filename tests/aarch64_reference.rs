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

fn corpus(ok: &str, err: &str, mattr: Option<&'static str>) {
    check(ok, mattr);
    for line in err.lines().filter(|l| !l.trim().is_empty()) {
        if assemble(line, &config(mattr, 0)).is_ok() {
            panic!("`{line}` is rejected by LLVM but accepted here");
        }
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
    check_error("ptrue p0.b", None, "SVE");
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
    assert!(AArch64Target::with_extensions("sve").is_err());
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
    assert!(AArch64Target::from_cli("aarch64", None, None, Some("sve2")).is_err());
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

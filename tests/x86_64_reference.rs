//! Differential tests for the x86-64 backend against LLVM's integrated
//! assembler (through `llc`); see `common` for how the reference is produced.

mod common;

use any_assembler::{AsmConfig, Target, X86Target, assemble};
use common::{LlcTarget, llc_bytes};

/// A target for `llc` with the given `-mattr` features on top of the baseline CPU.
fn llc_target(mattr: Option<&'static str>) -> LlcTarget {
    LlcTarget {
        triple: "x86_64-unknown-none-elf",
        cpu: Some("x86-64"),
        mattr,
        emulation: "elf_x86_64",
    }
}

fn target(extensions: Option<&str>) -> X86Target {
    X86Target::from_cli("x86_64", None, Some("x86-64"), extensions).unwrap()
}

fn mine(source: &str, extensions: Option<&str>, base: u64) -> Result<Vec<u8>, String> {
    let config = AsmConfig::new(Target::X86_64(target(extensions))).with_base_address(base);
    assemble(source, &config)
        .map(|o| o.text_bytes().to_vec())
        .map_err(|e| e.to_string())
}

/// Compare against LLVM; `features` is the `-mattr` string (`+avx2,+fma`).
fn check_with(source: &str, features: Option<&'static str>, base: u64) {
    let expected = llc_bytes(source, &llc_target(features), base, &[]);
    let actual = mine(source, features, base).unwrap_or_else(|e| panic!("{e}\n{source}"));
    assert_eq!(
        actual, expected,
        "mismatch for:\n{source}\nexpected: {expected:02x?}\nactual:   {actual:02x?}"
    );
}

fn check(source: &str) {
    check_with(source, None, 0);
}

/// Check AT&T source, and the same instructions in Intel syntax.
fn check_both(att: &str, intel: &str, features: Option<&'static str>) {
    check_with(att, features, 0);
    let intel_src = format!(".intel_syntax noprefix\n{intel}");
    check_with(&intel_src, features, 0);
}

fn check_error(source: &str, needle: &str) {
    match mine(source, None, 0) {
        Ok(bytes) => panic!("expected an error containing {needle:?}, got {bytes:02x?}"),
        Err(e) => assert!(e.contains(needle), "expected {needle:?} in error, got: {e}"),
    }
}

#[test]
fn branches_and_relaxation() {
    check(
        r#"
start:
    jmp end
    nop
    je start
    jne end
    call start
    call end
    jmp *%rax
    loop start
    jrcxz end
    jecxz end
end:
    ret
"#,
    );
    // A forward jump of exactly 127 bytes stays short, 128 bytes relaxes.
    for pad in [126, 127, 128, 129] {
        check(&format!(
            "jmp 1f\n.space {pad}, 0x90\n1:\nje 2f\n.space {pad}, 0x90\n2: nop"
        ));
    }
    // Backward jumps.
    for pad in [125, 126, 127, 128, 129] {
        check(&format!("1:\n.space {pad}, 0x90\njmp 1b\nje 1b"));
    }
    // Relaxation of one jump pushes another over the edge.
    check(&format!(
        "jmp a\njmp b\n.space 124, 0x90\na: .space 1, 0x90\nb: nop"
    ));
}

#[test]
fn alignment_padding() {
    for n in 1..=40 {
        check(&format!(".space {n}, 0x90\n.p2align 4\nret"));
        check(&format!(".space {n}, 0x90\n.align 16\nret"));
    }
    check(".byte 1\n.p2align 5, 0xcc\nret\n.balign 8, 0\nnop\n.p2align 3, , 2\nnop");
    check("nop\n.p2align 6\nnop\n.p2align 7");
}

#[test]
fn rip_relative_and_absolute() {
    check(
        r#"
    movl foo(%rip), %eax
    leaq foo(%rip), %rax
    movq %rax, bar(%rip)
    addl $5, foo(%rip)
    cmpb $1, bar+1(%rip)
    movl 16(%rip), %eax
    movl foo, %eax
    movl $foo, %eax
    movq $foo, %rax
    movabsq $foo, %rax
foo: .long 1
bar: .quad 2
"#,
    );
}

#[test]
fn rip_relative_intel() {
    check_with(
        r#".intel_syntax noprefix
    mov eax, dword ptr [rip + foo]
    lea rax, [rip + foo]
    mov qword ptr [rip + bar], rax
    add dword ptr [rip + foo], 5
    mov eax, [foo]
    mov eax, offset foo
    mov rax, qword ptr [rip + 16]
foo: .long 1
bar: .quad 2
"#,
        None,
        0,
    );
}

#[test]
fn data_directives() {
    check(
        r#"
.byte 1, 2, -1, 255
.word 0x1234, -2
.short 5
.long 0x12345678, -1
.int 7
.quad 0x123456789abcdef0, -1
.ascii "hi\n\t\"\\"
.asciz "x"
.string "yz"
.space 3
.space 2, 0xab
.fill 3, 2, 0x1234
.zero 4
.octa 0x0123456789abcdef0123456789abcdef
.uleb128 624485
.sleb128 -123456
.long end - start
start: .byte 1
end:
"#,
    );
}

#[test]
fn equ_and_expressions() {
    check(
        r#"
.equ FOO, 5
.set BAR, FOO * 2 + 1
    addl $FOO, %eax
    addl $BAR, %ebx
    addl $(1 << 10), %ecx
    movl $-(3 + 4), %edx
    leal BAR(%rax), %ecx
l1:
    nop
l2:
    addl $(l2 - l1), %eax
    addl $(l3 - l2), %eax
l3:
    .long l3 - l1
"#,
    );
}

#[test]
fn base_address() {
    check_with(
        "movl foo(%rip), %eax\njmp foo\nmovl $foo, %eax\ncall foo\n.p2align 4\nfoo: nop",
        None,
        0x1000,
    );
}

#[test]
fn rejects_non_64bit_and_garbage() {
    check_error(".code32\nnop", "64-bit");
    check_error(".code16\nnop", "64-bit");
    check_error("foo %eax", "mnemonic");
    check_error("addl $1", "invalid");
    check_error("movl (%rax), (%rbx)", "invalid");
    check_error("jmp nowhere", "undefined");
}

//! Differential tests for the PowerPC backend against LLVM's integrated
//! assembler (via `llc`); see `common` for how the reference bytes are made.
//!
//! The instruction corpus (`powerpc_corpus.txt`) holds instructions that
//! LLVM's disassembler printed for sampled encodings of every instruction it
//! knows, so it covers operand placement for the whole ISA; the alias list
//! (`powerpc_aliases.txt`) covers extended mnemonics the disassembler never
//! prints.  The remaining tests cover branches, labels, operators,
//! directives and error handling.

mod common;

use any_assembler::{AsmConfig, Endian, PowerPcCpu, PowerPcTarget, Target, Xlen, assemble};
use common::{LlcTarget, llc_bytes, remap_text_section};

struct Variant {
    name: &'static str,
    llc: LlcTarget,
    xlen: Xlen,
    endian: Endian,
    cpu: PowerPcCpu,
}

const VARIANTS: [Variant; 3] = [
    Variant {
        name: "powerpc",
        llc: LlcTarget {
            triple: "powerpc-unknown-linux-gnu",
            cpu: Some("ppc"),
            mattr: None,
            emulation: "elf32ppc",
        },
        xlen: Xlen::X32,
        endian: Endian::Big,
        cpu: PowerPcCpu::Ppc,
    },
    Variant {
        name: "powerpc64",
        llc: LlcTarget {
            triple: "powerpc64-unknown-linux-gnu",
            cpu: Some("pwr8"),
            mattr: None,
            emulation: "elf64ppc",
        },
        xlen: Xlen::X64,
        endian: Endian::Big,
        cpu: PowerPcCpu::Pwr8,
    },
    Variant {
        name: "powerpc64le",
        llc: LlcTarget {
            triple: "powerpc64le-unknown-linux-gnu",
            cpu: Some("pwr10"),
            mattr: None,
            emulation: "elf64lppc",
        },
        xlen: Xlen::X64,
        endian: Endian::Little,
        cpu: PowerPcCpu::Pwr10,
    },
];

fn config(v: &Variant, base: u64) -> AsmConfig {
    let target = PowerPcTarget::new(v.xlen, v.endian).with_cpu(v.cpu);
    AsmConfig::new(Target::PowerPc(target)).with_base_address(base)
}

fn mine(v: &Variant, source: &str, base: u64) -> Vec<u8> {
    assemble(source, &config(v, base))
        .unwrap_or_else(|e| panic!("{}: assembly failed: {e}\n{source}", v.name))
        .text_bytes()
        .to_vec()
}

/// Assemble `source` with both assemblers at `base` and compare.
fn check_at(v: &Variant, source: &str, base: u64) {
    let expected = llc_bytes(&remap_text_section(source), &v.llc, base, &[]);
    let actual = mine(v, source, base);
    if expected != actual {
        // Pinpoint the first differing word.
        let at = expected
            .iter()
            .zip(&actual)
            .position(|(a, b)| a != b)
            .unwrap_or(expected.len().min(actual.len()));
        panic!(
            "{}: mismatch at byte {at} (base {base:#x}) in:\n{source}\nexpected: {expected:02x?}\nactual:   {actual:02x?}",
            v.name
        );
    }
}

fn check(source: &str) {
    for v in &VARIANTS {
        check_at(v, source, 0);
    }
}

/// One instruction per line, four bytes each: on a mismatch name the line.
fn check_lines(v: &Variant, lines: &[&str]) {
    check_lines_sized(v, lines, 4);
}

/// Like `check_lines` for instructions of `width` bytes.
fn check_lines_sized(v: &Variant, lines: &[&str], width: usize) {
    let source = lines.join("\n");
    let expected = llc_bytes(&source, &v.llc, 0, &[]);
    let actual = mine(v, &source, 0);
    assert_eq!(
        expected.len(),
        lines.len() * width,
        "reference size for {}",
        v.name
    );
    let mut failures = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let range = i * width..(i + 1) * width;
        if expected[range.clone()] != actual[range.clone()] {
            failures.push(format!(
                "{line}: expected {:02x?} got {:02x?}",
                &expected[range.clone()],
                &actual[range]
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{}: {} mismatches:\n{}",
        v.name,
        failures.len(),
        failures
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

fn error_of(v: &Variant, source: &str) -> String {
    match assemble(source, &config(v, 0)) {
        Ok(out) => panic!(
            "{}: expected an error for {source:?}, got {:02x?}",
            v.name,
            out.text_bytes()
        ),
        Err(e) => e.to_string(),
    }
}

fn check_error(source: &str, needle: &str) {
    for v in &VARIANTS {
        let message = error_of(v, source);
        assert!(
            message.contains(needle),
            "{}: error for {source:?} was {message:?}, expected it to contain {needle:?}",
            v.name
        );
    }
}

fn lines_of(text: &'static str) -> Vec<&'static str> {
    text.lines().filter(|l| !l.trim().is_empty()).collect()
}

/// Sampled encodings of every instruction LLVM's disassembler knows.
#[test]
fn instruction_corpus() {
    let lines = lines_of(include_str!("powerpc_corpus.txt"));
    for v in &VARIANTS {
        check_lines(v, &lines);
    }
}

/// Extended mnemonics and aliases.
#[test]
fn alias_corpus() {
    let lines = lines_of(include_str!("powerpc_aliases.txt"));
    for v in &VARIANTS {
        check_lines(v, &lines);
    }
}

#[test]
fn branches_to_labels() {
    check(
        "start:
        b end
        bl end
        beq end
        bne- cr1, end
        blt+ cr2, start
        bdnz start
        bdnz+ start
        bdz- end
        bdnzt 4*cr1+eq, end
        bdzf 2, start
        bt 2, end
        bf- 4*cr3+so, end
        bc 12, 2, end
        bcl 20, 31, end
        bcl 20, 31, .+4
        beql end
        bnel cr7, start
        bdnzl end
        blr
        blrl
        bctr
        bctrl
        beqlr
        bnelr cr2
        bgtlr+ cr3
        bltlr- cr1
        bdnzlr
        bdzlrl
        bdnzflr 3
        bdnztlr 4
        beqctr
        bgectrl cr4
        btlr 5
        bflr 6
        btctr 7
        bfctrl 8
        bclr 12, 2
        bclr 12, 2, 1
        bclrl 4, 6, 3
        bcctr 12, 2
        bcctr 20, 0, 3
        bcctrl 4, 2
end:
        blr",
    );
}

#[test]
fn branches_at_a_base_address() {
    for v in &VARIANTS {
        check_at(
            v,
            "start: b end\n bl start\n beq end\n bdnz start\nend: blr",
            0x1000,
        );
        check_at(v, "b 8\nbl 12\nbeq 16\nbeq cr3, 32\nblr", 0x4000);
    }
}

#[test]
fn absolute_branches() {
    check(
        "ba 8\nbla 0x1000\nbca 12, 2, 0x100\nbcla 20, 0, 0x2000\nbeqa 0x100\nbnela cr2, 0x40\nbdnza 0x100\nbdnzla 0x80\nbta 4, 0x100\nbfla 5, 0x44",
    );
    check("ba 0x1fffffc\nbca 12,2,0x7ffc\nba 0\nbca 12, 2, 0");
}

#[test]
fn branch_range_limits() {
    for v in &VARIANTS {
        let far = "b far\n.space 0x1fffff8\nfar: nop";
        check_at(v, far, 0);
        check_at(v, "far: nop\n.space 0x1fffff8\nb far", 0);
    }
    check_error("b far\n.space 0x2000000\nfar: nop", "out of range");
    check_error("far: nop\n.space 0x2000000\nb far", "out of range");
    check_error("beq far\n.space 0x8000\nfar: nop", "out of range");
    check_error("b .+2", "multiple of 4");
    check_error("ba 0x2000000", "out of range");
}

#[test]
fn local_labels_and_symbols() {
    check(
        "1: b 1b
        b 1f
        nop
1:      bne 1b
        beq 2f
2:      bl 2b
        .equ target, 12
        b target
        .set other, target + 8
        bl other
        b .
        b . + 8
        b . - 4",
    );
}

#[test]
fn address_operators() {
    check(
        "lis 3, 0x12345678@ha
        addi 3, 3, 0x12345678@l
        lis 4, 0x12348765@ha
        ori 4, 4, 0x12348765@l
        lis 5, 0x1234fff8@h
        lis 5, 0x1234fff8@ha
        li 6, 0x1234fff8@l
        lis 7, 0x123456789abcdef0@highest
        ori 7, 7, 0x123456789abcdef0@higher
        lis 8, 0xffffffffffff8000@highesta
        ori 8, 8, 0xffffffffffff8000@highera
        lwz 3, 0x12345678@l(4)
        ld 3, 0x1234@l(4)
        stw 3, (0x12348000)@l(1)
        addis 3, 0, 0x7fff8000@ha
        addi 3, 3, -1@l",
    );
    check(
        "foo: lis 3, foo@ha
        addi 3, 3, foo@l
        lis 4, bar@h
        ori 4, 4, bar@l
        lwz 5, bar@l(4)
bar:    nop",
    );
}

#[test]
fn labels_at_a_base_address() {
    for v in &VARIANTS {
        check_at(
            v,
            "foo: lis 3, foo@ha\naddi 3, 3, foo@l\nlis 4, bar@ha\nlwz 5, bar@l(4)\nbar: .long bar\n.long foo + 4\n",
            0x1234_8000,
        );
    }
}

#[test]
fn data_directives() {
    check(
        ".byte 1, 2, 255, -128
        .short 0x1234, -1, 65535
        .long 0x12345678, -1, 0xffffffff
        .quad 0x123456789abcdef0, -1, 0xffffffffffffffff
        .int 7
        .word 9
        .2byte 3
        .4byte 4
        .8byte 5
        .ascii \"abc\"
        .asciz \"de\"
        .string \"f\\n\\t\\x41\\101\"
        .space 3
        .space 2, 0xaa
        .zero 1
        .skip 2, 1
        .fill 2, 2, 0x1234
        .fill 3, 1, 7
        .fill 1, 4, 0xdeadbeef
        .fill 1, 8, 0x1122334455667788",
    );
}

#[test]
fn expression_operators() {
    check(
        ".long 1+2*3, 7-8, 1<<4, 100/7, 100%7, ~0, !0, 5&3, 5|3, 5^1, 3==3, 3<4, 3>4, 3!=3, 2<=2, 2>=3
        .long (1+2)*3, -(-5), +5, 0x10 + 0b101 + 010, 'a', 1 && 0, 1 || 0
        .long 6 >> 1, 1 << 31, 0xffffffffffffffff, -1 << 1",
    );
}

#[test]
fn alignment_in_code_and_data() {
    check(
        "nop
        .align 4
        nop
        .balign 8
        .byte 1
        .p2align 3
        nop
        .byte 2
        .align 2, 0x11
        .byte 3
        .balign 16, 0xff
        .p2align 4, , 8
        .byte 4
        .p2align 5, 0xcc, 2
        nop",
    );
    check(".byte 1\n.p2align 3\n.byte 2\n.balign 4\n.long 5\n.align 3\nnop");
}

#[test]
fn sections() {
    check(
        ".text
        nop
        .data
        .long 1
        .text
        nop
        .section .rodata,\"a\"
        .long 2
        .text
        blr",
    );
}

#[test]
fn rept() {
    check(".rept 3\nnop\n.endr\n.rept 2\nli 3, 1\n.rept 2\nblr\n.endr\n.endr");
}

#[test]
fn comments_and_separators() {
    check("nop # comment\n/* block\n comment */ blr ; nop\n li 3, 1 ; li 4, 2 # more\n");
    check("  \n\n label: nop\nlabel2: label3: blr\n");
}

#[test]
fn register_syntax() {
    check(
        "add 3, 4, 5
        add %r3, %r4, %r5
        add 3, %r4, 5
        addi 3, 0, 5
        addi %r3, %r0, 5
        lwz 3, 4(5)
        lwz %r3, 4(%r5)
        lwz 3, 4(0)
        fadd 1, 2, 3
        fadd %f1, %f2, %f3
        vaddubm %v1, %v2, %v3
        xxlor %vs1, %vs2, %vs3
        xxlor 33, 34, 35
        cmpw cr1, 3, 4
        cmpw %cr1, 3, 4
        cmpw 1, 3, 4
        mfspr 3, %lr
        mtspr %ctr, 3
        mfspr 3, %vrsave
        crand 4*cr1+lt, 2, 3
        crand lt, gt, eq
        crand so, un, cr1
        crand 4*cr7+so, 4*cr2+eq, 4*cr3+gt
        isel 3, 4, 5, 4*cr1+eq
        isel 3, 4, 5, 2",
    );
}

/// Power10 prefixed instructions (eight bytes each).
#[test]
fn prefixed_corpus() {
    let lines = lines_of(include_str!("powerpc_prefixed.txt"));
    for v in &VARIANTS {
        check_lines_sized(v, &lines, 8);
    }
}

#[test]
fn prefixed_forms_and_alignment() {
    check(
        "paddi 3, 4, 8
        paddi 3, 4, 8, 0
        paddi 3, 0, 8, 1
        pla 3, 8(4)
        pli 3, -5
        plwz 3, 8(4)
        plwz 3, 8(0), 1
        pstd 3, -8(4), 0
        plxvp 4, 8(4), 0
        .rept 13
        nop
        .endr
        paddi 3, 4, 5
        paddi 3, 4, 5
        nop
        paddi 3, 4, 6
        .rept 12
        nop
        .endr
        paddi 3, 4, 7
        xxspltiw 3, 5
        pmxvf32ger 1, 2, 3, 4, 5",
    );
    // A label before an instruction that gets padded names the padding; the
    // `@pcrel` relocations only work with a Power10 CPU.
    for v in VARIANTS.iter().filter(|v| v.cpu == PowerPcCpu::Pwr10) {
        check_at(
            v,
            ".rept 15\nnop\n.endr\npaddi 3, 4, 8\npla 3, bar@pcrel\nplwz 3, bar@pcrel(0), 1\nbar: nop\n",
            0,
        );
    }
}

#[test]
fn errors_name_the_problem() {
    check_error("addi 3, 4, 40000", "out of range");
    check_error("rlwinm 3, 4, 32, 0, 0", "out of range");
    check_error("foo 1", "unknown instruction");
    check_error("r3", "unknown instruction");
    check_error("add 1, 2", "too few operands");
    check_error("b undefined_sym", "undefined symbol");
    check_error("lwz 3, sym@toc(4)", "unsupported relocation modifier");
    check_error(".foo", "unsupported PowerPC directive");
    check_error("b 2", "multiple of 4");
    check_error("beq cr1, 0x20000", "out of range");
    check_error("mtocrf 3, 3", "FXM");
    check_error("li 3,", "expected expression");
    check_error("lwz 3, 8(4", "expected");
    check_error("lis 3, 1@ha@l", "");
    check_error("paddi 3, 0, 8, 2", "");
    check_error("plwz 3, 8(4), 1", "zero base register");
    check_error("paddi 3, 4, 0x200000000, 0", "out of range");
    check_error("pla 3, nowhere@pcrel", "undefined symbol");
}

#[test]
fn errors_carry_a_position() {
    let v = &VARIANTS[0];
    let message = error_of(v, "nop\n  bogus 1\n");
    assert!(message.starts_with("line 2, column 3"), "{message}");
}

#[test]
fn huge_sections_are_rejected() {
    check_error(".space 2000000000", "maximum size");
    check_error(".fill 0x7fffffff, 8, 1", "maximum size");
}

#[test]
fn section_base_addresses() {
    for v in &VARIANTS {
        let cfg = config(v, 0x1000).with_section_base(".data", 0x2_0000);
        let out = assemble(
            ".text\nlis 3, msg@ha\naddi 3, 3, msg@l\nbl f\nf: blr\n.data\n.long 1\nmsg: .long msg\n",
            &cfg,
        )
        .expect("assembles");
        let data = out.sections.iter().find(|s| s.name == ".data").unwrap();
        assert_eq!(data.base_address, 0x2_0000);
        let word = |bytes: &[u8]| match v.endian {
            Endian::Big => u32::from_be_bytes(bytes.try_into().unwrap()),
            Endian::Little => u32::from_le_bytes(bytes.try_into().unwrap()),
        };
        assert_eq!(word(&data.data[4..8]), 0x2_0004, "{}", v.name);
        let text = out.text_bytes();
        assert_eq!(word(&text[0..4]), 0x3c60_0002, "{}: lis", v.name);
        assert_eq!(word(&text[4..8]), 0x3863_0004, "{}: addi", v.name);
    }
}

#[test]
fn target_construction_and_cli() {
    use PowerPcCpu::*;
    let t = PowerPcTarget::from_cli("powerpc64le", None, Some("pwr9"), None).unwrap();
    assert_eq!(
        t,
        PowerPcTarget::new(Xlen::X64, Endian::Little).with_cpu(Pwr9)
    );
    let t = PowerPcTarget::from_cli("powerpc", None, None, None).unwrap();
    assert_eq!(t, PowerPcTarget::new(Xlen::X32, Endian::Big));
    assert_eq!(PowerPcTarget::new(Xlen::X64, Endian::Big).cpu, Ppc64);
    assert!(PowerPcTarget::from_cli("powerpc", Some("rv64"), None, None).is_err());
    assert!(PowerPcTarget::from_cli("powerpc", None, None, Some("x")).is_err());
    assert!(PowerPcTarget::from_cli("powerpc64", None, Some("nonsense"), None).is_err());
    let e = PowerPcTarget::from_cli("powerpc", None, Some("e500"), None).unwrap_err();
    assert!(e.contains("not supported"), "{e}");
    assert!(PowerPcTarget::from_cli("ppc", None, None, None).is_err());
}

//! Differential tests for the MIPS backend against LLVM's integrated
//! assembler (`llc`); see `common` for how the reference bytes are produced.
//!
//! Every test runs on the four little/big-endian, 32/64-bit variants
//! (`mips`, `mipsel`, `mips64`, `mips64el`, O32 and N64 ABIs) where the input
//! makes sense there.  `-mcpu` is always pinned: without it LLVM assumes
//! MIPS32r1/MIPS64r1, so release 2 instructions would be rejected.
//!
//! Per revision, three fixture files under `tests/mips/` come from feeding one
//! large corpus (a sample of every table entry, macro forms with registers
//! `$0`/`$at`/rd = rs and immediates around 0x7fff, 0x8000, 0xffff,
//! 0x7fffffff, 0x80000000, 0xffffffff, 2^32 and negatives, and the review
//! regressions) to LLVM and to this assembler: `insns_*.s` holds the lines
//! both accept with identical bytes, `rejects_*.s` a sample of the lines LLVM
//! rejects (this assembler must reject them too), and `allow_*.txt` every line
//! where the two deliberately differ, with the reason; see `check_fixture_set`.
//! Nothing is dropped silently, and the test fails on any other difference.

mod common;

use any_assembler::{AsmConfig, Endian, MipsArch, MipsTarget, Target, Xlen, assemble};
use common::{LlcTarget, llc_bytes, remap_text_section};

#[derive(Clone, Copy)]
struct Variant {
    name: &'static str,
    triple: &'static str,
    emulation: &'static str,
    xlen: Xlen,
    endian: Endian,
}

const BE32: Variant = Variant {
    name: "mips",
    triple: "mips-unknown-linux-gnu",
    emulation: "elf32btsmip",
    xlen: Xlen::X32,
    endian: Endian::Big,
};
const LE32: Variant = Variant {
    name: "mipsel",
    triple: "mipsel-unknown-linux-gnu",
    emulation: "elf32ltsmip",
    xlen: Xlen::X32,
    endian: Endian::Little,
};
const BE64: Variant = Variant {
    name: "mips64",
    triple: "mips64-unknown-linux-gnuabi64",
    emulation: "elf64btsmip",
    xlen: Xlen::X64,
    endian: Endian::Big,
};
const LE64: Variant = Variant {
    name: "mips64el",
    triple: "mips64el-unknown-linux-gnuabi64",
    emulation: "elf64ltsmip",
    xlen: Xlen::X64,
    endian: Endian::Little,
};
const ALL: [Variant; 4] = [BE32, LE32, BE64, LE64];

/// The default CPU for a variant, as LLVM's driver would pick it.
fn default_cpu(v: Variant) -> &'static str {
    match v.xlen {
        Xlen::X32 => "mips32r2",
        Xlen::X64 => "mips64r2",
    }
}

fn target(v: Variant, cpu: &str) -> MipsTarget {
    let arch = MipsArch::parse(cpu).unwrap_or_else(|| panic!("unknown cpu {cpu}"));
    MipsTarget::with_arch(v.xlen, v.endian, arch)
}

fn config(v: Variant, cpu: &str, base: u64) -> AsmConfig {
    AsmConfig::new(Target::Mips(target(v, cpu))).with_base_address(base)
}

/// Labels the fixtures and snippets may branch to.
/// The words are non-zero so that a missing or extra `nop` before them cannot
/// hide in padding.
const FOOTER: &str = "\nfoo:\n.word 0x7f7f7f7f\nbar:\n.word 0x7e7e7e7e\n";

fn llc_target(v: Variant, cpu: &'static str) -> LlcTarget {
    LlcTarget {
        triple: v.triple,
        cpu: Some(cpu),
        mattr: None,
        emulation: v.emulation,
    }
}

/// Compare the linked bytes of `source` against LLVM.
fn check_with(
    source: &str,
    v: Variant,
    cpu: &'static str,
    base: u64,
    section_bases: &[(&str, u64)],
) {
    let expected = llc_bytes(
        &remap_text_section(source),
        &llc_target(v, cpu),
        base,
        section_bases,
    );
    let mut cfg = config(v, cpu, base);
    for (name, address) in section_bases {
        cfg = cfg.with_section_base(*name, *address);
    }
    let output =
        assemble(source, &cfg).unwrap_or_else(|e| panic!("{} {cpu}: {e}\n{source}", v.name));
    let actual = output.text_bytes();
    if actual != expected.as_slice() {
        // Report the first differing instruction word to keep failures readable.
        let at = actual
            .iter()
            .zip(&expected)
            .position(|(a, b)| a != b)
            .unwrap_or(actual.len().min(expected.len()));
        panic!(
            "{} {cpu} at base {base:#x}: bytes differ at offset {at:#x} (word {}): \
             expected {:02x?}, actual {:02x?}\nlengths: expected {}, actual {}\n{source}",
            v.name,
            at / 4,
            &expected[at / 4 * 4..(at / 4 * 4 + 8).min(expected.len())],
            &actual[at / 4 * 4..(at / 4 * 4 + 8).min(actual.len())],
            expected.len(),
            actual.len(),
        );
    }
}

fn check(source: &str, v: Variant, cpu: &'static str) {
    check_with(&format!("{source}{FOOTER}"), v, cpu, 0x1000, &[]);
}

/// Run `check` for each variant with its default CPU.
fn check_all(source: &str) {
    for v in ALL {
        check(source, v, default_cpu(v));
    }
}

/// Whether LLVM (via `llc` and `lld`) rejects `source` for this variant.
fn llvm_rejects(source: &str, v: Variant, cpu: &'static str) -> bool {
    let source = remap_text_section(source);
    let target = llc_target(v, cpu);
    std::panic::catch_unwind(move || llc_bytes(&source, &target, 0x1000, &[])).is_err()
}

fn expect_error(source: &str, v: Variant, cpu: &str, needle: &str) {
    match assemble(source, &config(v, cpu, 0x1000)) {
        Ok(output) => panic!(
            "{} {cpu}: expected an error containing {needle:?}, got {:02x?}\n{source}",
            v.name,
            output.text_bytes()
        ),
        Err(e) => assert!(
            e.to_string().contains(needle),
            "{} {cpu}: error `{e}` does not contain {needle:?}\n{source}",
            v.name
        ),
    }
}

/// Assemble expecting an error that mentions `needle`; LLVM must reject the
/// input as well.
fn check_error(source: &str, v: Variant, cpu: &'static str, needle: &str) {
    expect_error(source, v, cpu, needle);
    assert!(
        llvm_rejects(source, v, cpu),
        "{} {cpu}: LLVM accepts input this assembler rejects:\n{source}",
        v.name
    );
}

fn check_error_all(source: &str, needle: &str) {
    for v in ALL {
        check_error(source, v, default_cpu(v), needle);
    }
}

/// Input LLVM accepts (often by emitting something meaningless or by relying
/// on the linker) that this assembler deliberately rejects; see the module
/// documentation in `src/mips/mod.rs`.
fn check_stricter_than_llvm(source: &str, v: Variant, cpu: &str, needle: &str) {
    expect_error(source, v, cpu, needle);
}

fn check_stricter_all(source: &str, needle: &str) {
    for v in ALL {
        check_stricter_than_llvm(source, v, default_cpu(v), needle);
    }
}

// ---------------------------------------------------------------------------
// Instruction fixtures per revision.

/// One revision's fixture set.
///
/// * `insns`: lines LLVM accepts and this assembler encodes identically.
/// * `rejects`: a sample of the lines LLVM rejects; this assembler must
///   reject them too (and LLVM is asked again for a few of them).
/// * `allow`: lines where this assembler deliberately differs, as
///   `kind<TAB>reason<TAB>line`.  `reject`: LLVM accepts, this assembler
///   errors.  `differ`: both accept but the bytes differ.  `accept`: this
///   assembler accepts what LLVM rejects.  LLVM must accept the first two
///   kinds, so the file stays honest when LLVM changes.
fn check_fixture_set(
    cpu: &'static str,
    variants: &[Variant],
    insns: &str,
    rejects: &str,
    allow: &str,
) {
    for &v in variants {
        check(insns, v, cpu);
        // Rejected lines.
        for line in rejects.lines().filter(|l| !l.trim().is_empty()) {
            let source = format!("{line}{FOOTER}");
            assert!(
                assemble(&source, &config(v, cpu, 0x1000)).is_err(),
                "{} {cpu}: LLVM rejects `{line}` but this assembler accepts it",
                v.name
            );
        }
        for line in rejects.lines().filter(|l| !l.trim().is_empty()).step_by(16) {
            assert!(
                llvm_rejects(&format!("{line}{FOOTER}"), v, cpu),
                "{} {cpu}: expected LLVM to reject `{line}`",
                v.name
            );
        }
        // Documented differences.
        let mut llvm_accepts = String::new();
        let mut differing = String::new();
        for entry in allow.lines().filter(|l| !l.trim().is_empty()) {
            let mut parts = entry.splitn(3, '\t');
            let (kind, reason, line) = (
                parts.next().unwrap_or(""),
                parts.next().unwrap_or(""),
                parts.next().unwrap_or(""),
            );
            assert!(
                !reason.is_empty() && !line.is_empty(),
                "bad allow-list entry `{entry}`"
            );
            let result = assemble(&format!("{line}{FOOTER}"), &config(v, cpu, 0x1000));
            match kind {
                "reject" => {
                    assert!(
                        result.is_err(),
                        "{} {cpu}: `{line}` is allow-listed as an error",
                        v.name
                    );
                    llvm_accepts.push_str(line);
                    llvm_accepts.push('\n');
                }
                "differ" => {
                    assert!(result.is_ok(), "{} {cpu}: `{line}` should assemble", v.name);
                    llvm_accepts.push_str(line);
                    llvm_accepts.push('\n');
                    differing.push_str(line);
                    differing.push('\n');
                }
                "accept" => {
                    assert!(result.is_ok(), "{} {cpu}: `{line}` should assemble", v.name);
                    assert!(
                        llvm_rejects(&format!("{line}{FOOTER}"), v, cpu),
                        "{} {cpu}: LLVM accepts `{line}`",
                        v.name
                    );
                }
                other => panic!("unknown allow-list kind `{other}`"),
            }
        }
        if !llvm_accepts.is_empty() {
            // LLVM must still accept everything we claim it accepts.
            let source = remap_text_section(&format!("{llvm_accepts}{FOOTER}"));
            llc_bytes(&source, &llc_target(v, cpu), 0x1000, &[]);
        }
        if !differing.is_empty() {
            // A marker word between the lines lets each line be compared on its own, so
            // a stale entry cannot hide behind another line that still differs.
            let marker = ".word 0xdeadbeef";
            let lines: Vec<&str> = differing.lines().collect();
            let mut body = String::new();
            for line in &lines {
                body.push_str(&format!("{line}\n{marker}\n"));
            }
            let source = format!("{body}{FOOTER}");
            let ours =
                assemble(&source, &config(v, cpu, 0x1000)).expect("differing lines assemble");
            let theirs = llc_bytes(
                &remap_text_section(&source),
                &llc_target(v, cpu),
                0x1000,
                &[],
            );
            let marker_bytes = assemble(&format!("{marker}\n"), &config(v, cpu, 0x1000))
                .expect("marker assembles")
                .text_bytes()
                .to_vec();
            let split = |bytes: &[u8]| -> Vec<Vec<u8>> {
                let mut out = vec![Vec::new()];
                for word in bytes.chunks(4) {
                    if word == marker_bytes.as_slice() {
                        out.push(Vec::new());
                    } else if let Some(last) = out.last_mut() {
                        last.extend_from_slice(word);
                    }
                }
                out
            };
            let (ours, theirs) = (split(ours.text_bytes()), split(&theirs));
            for (n, line) in lines.iter().enumerate() {
                assert_ne!(
                    ours.get(n),
                    theirs.get(n),
                    "{} {cpu}: the `differ` entry `{line}` now matches LLVM",
                    v.name
                );
            }
        }
    }
}

macro_rules! fixtures {
    ($($name:ident: $cpu:literal, [$($v:ident),+];)+) => {
        $(
            #[test]
            fn $name() {
                check_fixture_set(
                    $cpu,
                    &[$($v),+],
                    include_str!(concat!("mips/insns_", $cpu, ".s")),
                    include_str!(concat!("mips/rejects_", $cpu, ".s")),
                    include_str!(concat!("mips/allow_", $cpu, ".txt")),
                );
            }
        )+
    };
}

fixtures! {
    insns_mips1: "mips1", [BE32, LE32];
    insns_mips2: "mips2", [BE32, LE32];
    insns_mips32: "mips32", [BE32, LE32];
    insns_mips32r2: "mips32r2", [BE32, LE32];
    insns_mips32r5: "mips32r5", [BE32, LE32];
    insns_mips32r6: "mips32r6", [BE32, LE32];
    insns_mips3: "mips3", [BE64, LE64];
    insns_mips4: "mips4", [BE64, LE64];
    insns_mips64: "mips64", [BE64, LE64];
    insns_mips64r2: "mips64r2", [BE64, LE64];
    insns_mips64r5: "mips64r5", [BE64, LE64];
    insns_mips64r6: "mips64r6", [BE64, LE64];
}

#[test]
fn directives_and_data() {
    // The file defines its own labels, so no footer.
    for v in ALL {
        check_with(
            include_str!("mips/directives.s"),
            v,
            default_cpu(v),
            0x1000,
            &[],
        );
    }
}

#[test]
fn control_flow_and_labels() {
    check_all(include_str!("mips/control.s"));
}

#[test]
fn symbols_dot_and_relocation_addends() {
    // `.` in `.equ` is the position of the directive; `%hi`/`%lo` with
    // addends, negative values and the 0x8000 carry.
    check_all(include_str!("mips/symbols.s"));
}

#[test]
fn set_redefinition_and_alignment_limits() {
    // Uses see the definition in effect; a forward reference takes the first
    // one.  `.p2align n, fill, max` skips the padding when it exceeds `max`.
    check_all(include_str!("mips/align_sets.s"));
}

#[test]
fn assembler_state() {
    // `.set reorder/noreorder/at/noat/push/pop`: delay-slot nops and macros.
    for v in ALL {
        check_with(include_str!("mips/state.s"), v, default_cpu(v), 0x1000, &[]);
    }
}

#[test]
fn jumps_in_another_region() {
    // Absolute jump targets: `j`/`jal` keep the 256 MiB region of the base.
    let source = "\
start:
j func
jal func
b func
nop
.align 4
func:
jr $ra
";
    for v in ALL {
        check_with(source, v, default_cpu(v), 0x4000_0000, &[]);
        check_with(source, v, default_cpu(v), 0x0fff_ff00, &[]);
        // The delay slot is in the first region and the target in the next.
        let cfg = config(v, default_cpu(v), 0x0fff_fff0);
        let err = assemble(source, &cfg).expect_err("jump across a 256 MiB region");
        assert!(err.to_string().contains("256 MiB"), "{err}");
    }
}

// ---------------------------------------------------------------------------
// Sweeps generated here.

fn lines(items: impl IntoIterator<Item = String>) -> String {
    items.into_iter().collect::<Vec<_>>().join("\n")
}

#[test]
fn register_sweep() {
    let mut out = Vec::new();
    for r in 0..32 {
        let a = (r + 1) % 32;
        let b = (r + 7) % 32;
        out.push(format!("addu ${r}, ${a}, ${b}"));
        out.push(format!("subu ${r}, ${a}, ${b}"));
        out.push(format!("slt ${r}, ${a}, ${b}"));
        out.push(format!("sllv ${r}, ${a}, ${b}"));
        out.push(format!("addiu ${r}, ${a}, {}", r * 1000 - 16000));
        out.push(format!("lw ${r}, {}(${a})", r * 4));
        out.push(format!("sb ${r}, -{}(${b})", r + 1));
        out.push(format!("lui ${r}, {}", r * 2000));
        out.push(format!("mult ${a}, ${b}"));
        out.push(format!("mfhi ${r}"));
        out.push(format!("add.s $f{r}, $f{a}, $f{b}"));
        out.push(format!("lwc1 $f{r}, 4(${a})"));
        out.push(format!("swc1 $f{r}, 8(${b})"));
        out.push(format!("mtc1 ${r}, $f{a}"));
        out.push(format!("mfc1 ${r}, $f{a}"));
        out.push(format!("move ${r}, ${a}"));
        out.push(format!("not ${r}, ${a}"));
        out.push(format!("neg ${r}, ${a}"));
        out.push(format!("jr ${r}"));
        out.push(format!("jalr ${r}"));
        out.push(format!("jalr ${a}, ${r}"));
    }
    check_all(&lines(out));
}

#[test]
fn register_names() {
    let names = [
        "zero", "at", "v0", "v1", "a0", "a1", "a2", "a3", "t0", "t1", "t2", "t3", "t4", "t5", "t6",
        "t7", "s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "t8", "t9", "k0", "k1", "gp", "sp",
        "fp", "ra", "s8",
    ];
    let mut out = Vec::new();
    for pair in names.windows(3) {
        out.push(format!("addu ${}, ${}, ${}", pair[0], pair[1], pair[2]));
    }
    out.push("or $0, $zero, $31".to_string());
    check_all(&lines(out));
}

#[test]
fn immediate_boundaries() {
    let mut out = Vec::new();
    for v in [
        0i64,
        1,
        -1,
        2,
        0x7fff,
        0x8000,
        -0x8000,
        -0x8001,
        0xffff,
        0x1_0000,
        0x7fff_ffff,
        0x8000_0000,
        0xffff_ffff,
        -0x8000_0000,
        0x1234_5678,
        0xdead_beef,
    ] {
        out.push(format!("li $4, {v}"));
        out.push(format!("li $5, {v:#x}"));
    }
    for v in [-0x8000i32, -1, 0, 1, 0x7fff] {
        out.push(format!("addiu $4, $5, {v}"));
        out.push(format!("slti $4, $5, {v}"));
        out.push(format!("sltiu $4, $5, {v}"));
        out.push(format!("lw $4, {v}($5)"));
        out.push(format!("sw $4, {v}($5)"));
    }
    for v in [0u32, 1, 0x7fff, 0x8000, 0xffff] {
        out.push(format!("ori $4, $5, {v}"));
        out.push(format!("andi $4, $5, {v}"));
        out.push(format!("xori $4, $5, {v}"));
        out.push(format!("lui $4, {v}"));
    }
    for v in 0..32 {
        out.push(format!("sll $4, $5, {v}"));
        out.push(format!("srl $4, $5, {v}"));
        out.push(format!("sra $4, $5, {v}"));
        out.push(format!("rotr $4, $5, {v}"));
    }
    // Macro forms with out-of-range or unusual immediates.
    for v in [0x8000i32, 0xffff, 0x10000, 0x12345678, -0x8001, -0x12345678] {
        out.push(format!("addu $4, $5, {v}"));
        out.push(format!("sub $4, $5, {v}"));
        out.push(format!("subu $4, $4, {v}"));
        out.push(format!("sge $4, $5, {v}"));
        out.push(format!("sgt $4, $4, {v}"));
        out.push(format!("sle $4, $5, {v}"));
        out.push(format!("and $4, $5, {v}"));
        out.push(format!("or $4, $5, {v}"));
        out.push(format!("xor $4, $5, {v}"));
        out.push(format!("slt $4, $4, {v}"));
        out.push(format!("sltu $4, $4, {v}"));
        out.push(format!("lw $4, {v}($5)"));
        out.push(format!("sb $4, {v}($5)"));
        out.push(format!("seq $4, $5, {v}"));
        out.push(format!("sne $4, $5, {v}"));
        out.push(format!("mul $4, $5, {v}"));
    }
    // Divisors and comparison constants LLVM special-cases.
    for v in [0i32, 1, -1, 2, 7, 0x7fff, -0x8000] {
        for m in ["div", "divu", "rem", "remu"] {
            out.push(format!("{m} $4, $5, {v}"));
        }
        out.push(format!("seq $4, $5, {v}"));
        out.push(format!("sne $4, $5, {v}"));
        out.push(format!("sltu $4, $5, {v}"));
    }
    check_all(&lines(out));
}

#[test]
fn immediate_boundaries_64() {
    let mut out = Vec::new();
    for v in [
        0i64,
        1,
        -1,
        0xffff,
        0x1_0000,
        0x7fff_ffff,
        0x8000_0000,
        0xffff_ffff,
        0x1_0000_0000,
        0x1_2345_6789,
        0x7fff_ffff_ffff,
        0x8000_0000_0000,
        0xffff_ffff_ffff,
        0x1234_5678_9abc_def0,
        i64::MAX,
        i64::MIN,
        -0x1_0000_0000,
        -0x8000_0001,
        0x0000_ffff_0000_0000,
        0x00ff_00ff_00ff_00ff,
    ] {
        out.push(format!("dli $4, {v}"));
        out.push(format!("dli $5, {v:#x}"));
    }
    for v in 0..64 {
        out.push(format!("dsll $4, $5, {v}"));
        out.push(format!("dsrl $4, $5, {v}"));
        out.push(format!("dsra $4, $5, {v}"));
        out.push(format!("drotr $4, $5, {v}"));
    }
    for v in [0x8000i64, 0x12345678, 0x1_2345_6789, -0x8001] {
        out.push(format!("ld $4, {v}($5)"));
        out.push(format!("sd $4, {v}($5)"));
    }
    for v in [BE64, LE64] {
        check(&lines(out.clone()), v, "mips64r2");
    }
}

#[test]
fn symbol_relocations() {
    let source = "\
lui $4, %hi(foo)
addiu $4, $4, %lo(foo)
lui $5, %hi(bar + 0x8000)
lw $6, %lo(bar + 0x8000)($5)
la $7, foo
la $7, bar+4
la $8, foo($9)
lw $4, foo
sw $4, bar
lw $4, foo+4($5)
lb $4, bar
lhu $4, foo
lwc1 $f2, foo
swc1 $f2, bar
.word foo, bar, bar - foo
";
    check_all(source);
    let source64 = "\
lui $4, %highest(foo)
daddiu $4, $4, %higher(foo)
dsll $4, $4, 16
daddiu $4, $4, %hi(foo)
dsll $4, $4, 16
daddiu $4, $4, %lo(foo)
dla $5, foo
dla $5, bar+8
ld $4, foo
sd $4, bar($6)
";
    for v in [BE64, LE64] {
        check(source64, v, "mips64r2");
    }
}

#[test]
fn data_sections() {
    let source = "\
.text
la $4, dval
lui $5, %hi(dval)
lw $6, %lo(dval)($5)
lw $7, dval
sw $7, dval + 4
la $8, dstr
.data
dval: .word 0x11223344, 0x55667788
dstr: .asciz \"hi\"
.align 2
ptr: .word dval, dstr
";
    for v in ALL {
        check_with(source, v, default_cpu(v), 0x1000, &[(".data", 0x2000)]);
    }
}

#[test]
fn expression_semantics() {
    // GNU precedence, 64-bit wrapping arithmetic, logical `>>`, comparisons
    // yielding -1, `&&`/`||` yielding 1.
    check_all(include_str!("mips/expressions.s"));
}

#[test]
fn rejects_expressions_that_do_not_fit() {
    check_error_all(".word -16>>2", "does not fit");
    check_error_all(".word 1<<32", "does not fit");
    check_error_all(".word 1<<63", "does not fit");
    check_error_all(".word 100000000*100000000", "does not fit");
    check_error_all(".byte 256", "does not fit");
    check_error_all(".word 1/0", "division by zero");
}

#[test]
fn rept_blocks() {
    check_all(".rept 3\naddu $4, $5, $6\n.rept 2\n.byte 1, 2\n.endr\n.endr\n.rept 0\nnop\n.endr\n");
}

#[test]
fn macros_across_isa_levels() {
    // Same source on very different ISA levels: the expansions differ (for
    // example no `rotr` before release 2, no `seb`), LLVM's choices are kept.
    let source = "\
rol $4, $5, 3
ror $4, $5, 7
rol $4, $5, $6
ror $4, $5, $6
rol $4, $5, 0
ulw $4, 1($5)
usw $4, 3($5)
ulh $4, 2($5)
ulhu $4, 2($5)
ush $4, 2($5)
mul $4, $5, 12
mulo $4, $5, $6
mulou $4, $5, $6
div $4, $5, $6
div $4, $5, 3
rem $4, $5, $6
remu $4, $5, 8
abs $4, $5
neg $4, $5
not $4, $5
bgt $4, $5, foo
bgeu $4, $5, foo
bltu $4, 3, foo
beqz $4, foo
sgt $4, $5, $6
sge $4, $5, $6
sle $4, $5, $6
sleu $4, $5, 9
";
    for cpu in ["mips32", "mips32r2"] {
        for v in [BE32, LE32] {
            check(source, v, cpu);
        }
    }
    for cpu in ["mips64", "mips64r2"] {
        for v in [BE64, LE64] {
            check(source, v, cpu);
        }
    }
}

#[test]
fn bitfield_instructions() {
    let source = "\
ext $4, $5, 0, 1
ext $4, $5, 3, 7
ext $4, $5, 31, 1
ext $4, $5, 0, 32
ins $4, $5, 0, 1
ins $4, $5, 8, 8
ins $4, $5, 31, 1
ins $4, $5, 0, 32
wsbh $4, $5
seb $4, $5
seh $4, $5
";
    check_all(source);
    let source64 = "\
dext $4, $5, 0, 1
dext $4, $5, 3, 40
dext $4, $5, 40, 8
dext $4, $5, 0, 64
dextm $4, $5, 3, 40
dextu $4, $5, 40, 8
dins $4, $5, 0, 1
dins $4, $5, 3, 40
dins $4, $5, 40, 8
dins $4, $5, 0, 64
dinsm $4, $5, 3, 40
dinsu $4, $5, 40, 8
dsbh $4, $5
dshd $4, $5
";
    for v in [BE64, LE64] {
        check(source64, v, "mips64r2");
    }
}

#[test]
fn floating_point_modes() {
    // Single/double arithmetic, conversions, compares with condition codes,
    // conditional moves, paired single on a 64-bit FPU.
    let source = "\
add.s $f0, $f1, $f2
add.d $f0, $f2, $f4
sub.d $f6, $f8, $f10
mul.s $f1, $f3, $f5
div.d $f0, $f2, $f4
sqrt.s $f0, $f1
abs.d $f0, $f2
neg.s $f0, $f1
mov.d $f2, $f4
cvt.d.s $f0, $f1
cvt.s.d $f0, $f2
cvt.d.w $f0, $f2
cvt.w.d $f0, $f2
trunc.w.s $f0, $f1
round.w.d $f0, $f2
ceil.w.d $f0, $f2
floor.w.s $f0, $f1
c.eq.s $f0, $f1
c.lt.d $f0, $f2
c.eq.s $fcc1, $f0, $f1
c.ule.d $fcc7, $f0, $f2
movt $4, $5, $fcc1
movf $4, $5, $fcc2
movz.s $f0, $f1, $4
movn.d $f0, $f2, $4
movt.s $f0, $f1, $fcc3
bc1t foo
bc1f foo
bc1t $fcc1, foo
bc1f $fcc3, foo
ldc1 $f0, 8($4)
sdc1 $f2, 16($4)
lwc1 $f1, 4($4)
swc1 $f1, 4($4)
l.s $f0, 4($5)
s.d $f2, 8($5)
mfc1 $4, $f1
mtc1 $4, $f3
cfc1 $4, $31
ctc1 $4, $31
madd.s $f0, $f2, $f4, $f6
msub.d $f0, $f2, $f4, $f6
nmadd.d $f0, $f2, $f4, $f6
recip.d $f0, $f2
rsqrt.s $f0, $f1
li.s $f0, 1.5
li.s $f1, 0.0
li.d $f0, 1.5
li.d $f2, 0.0
";
    check_all(source);
    let source64 = "\
cvt.l.d $f0, $f2
cvt.d.l $f1, $f3
trunc.l.d $f0, $f2
cvt.s.l $f1, $f2
dmtc1 $4, $f1
dmfc1 $4, $f1
mthc1 $4, $f1
mfhc1 $4, $f1
add.d $f1, $f3, $f5
ldc1 $f1, 0($5)
";
    for v in [BE64, LE64] {
        check(source64, v, "mips64r2");
    }
}

#[test]
fn coprocessor_zero_and_system() {
    let source = "\
mfc0 $4, $12
mtc0 $4, $12
mfc0 $4, $12, 1
mtc0 $4, $15, 2
eret
tlbp
tlbr
tlbwi
tlbwr
wait
syscall
syscall 5
break
break 7
break 1, 2
sync
sync 4
cache 1, 8($5)
pref 0, 16($5)
deret
ei
di $4
ei $5
rdhwr $4, $29
synci 8($5)
sdbbp
sdbbp 3
teq $4, $5
tgeu $4, $5, 7
tnei $4, 5
";
    check_all(source);
}

// ---------------------------------------------------------------------------
// Errors: input that must be rejected rather than mis-encoded.

#[test]
fn rejects_unknown_and_malformed() {
    check_error_all("frobnicate $4, $5", "unknown instruction");
    check_error_all("addu $4", "invalid");
    check_error_all("addu $4, $5, $6, $7", "invalid");
    check_error_all("addu $4, $5, $32", "immediate");
    check_error_all("lw $4, 4(", "expected");
    check_error_all("beq $4, $5, nowhere", "nowhere");
    check_error_all("foo:\nfoo:\nnop", "already defined");
}

#[test]
fn rejects_out_of_range_operands() {
    check_error_all("sll $4, $5, 32", "5-bit");
    check_error_all("sll $4, $5, -1", "5-bit");
    check_error_all("ori $4, $5, 0x10000", "16-bit");
    check_error_all("andi $4, $5, -1", "16-bit");
    check_error_all("lui $4, 0x10000", "16-bit");
    check_stricter_all("ext $4, $5, 31, 2", "size");
    check_error_all("ext $4, $5, 32, 1", "position");
    check_error_all("break 0x400", "10-bit");
    check_error_all("rotr $4, $5, 32", "5-bit");
    check_stricter_all("jal 0x10000002", "word");
}

#[test]
fn rejects_cross_region_and_far_branches() {
    check_stricter_all("jal 0x20000000", "256 MiB");
    for v in ALL {
        check_error(
            "start: beq $4, $5, far\nnop\n.space 0x40000\nfar: nop",
            v,
            default_cpu(v),
            "out of range",
        );
    }
}

#[test]
fn rejects_instructions_missing_on_the_isa() {
    for v in [BE32, LE32] {
        check_error("daddu $4, $5, $6", v, "mips32r2", "CPU feature");
        check_error("seb $4, $5", v, "mips32", "CPU feature");
        check_error("ext $4, $5, 0, 4", v, "mips32", "CPU feature");
        check_error("ll $4, 0($5)", v, "mips1", "CPU feature");
        check_error("movz $4, $5, $6", v, "mips1", "CPU feature");
        check_error("mul $4, $5, $6", v, "mips1", "CPU feature");
        check_error("mult $4, $5", v, "mips32r6", "CPU feature");
        check_error("lwl $4, 0($5)", v, "mips32r6", "CPU feature");
        check_error("beql $4, $5, 0", v, "mips32r6", "CPU feature");
        check_error("bc1t 0", v, "mips32r6", "CPU feature");
        check_error("bgezc $4, 0", v, "mips32r2", "CPU feature");
        check_error("lsa $4, $5, $6, 1", v, "mips32r5", "CPU feature");
    }
    for v in [BE64, LE64] {
        check_error("bgezc $4, 0", v, "mips64r2", "CPU feature");
        check_error("dmult $4, $5", v, "mips64r6", "CPU feature");
        check_error("dahi $4, $4, 1", v, "mips64r2", "CPU feature");
        check_error("dext $4, $5, 0, 4", v, "mips3", "CPU feature");
    }
}

#[test]
fn rejects_unsupported_extensions_and_relocations() {
    check_stricter_all(".set mips16", "unsupported");
    check_error_all(".set eva", "unsupported");
    check_stricter_all(".cpload $25", "unsupported");
    check_stricter_all(".cprestore 16", "unsupported");
    check_error_all("lw $4, %got(foo)($28)", "relocation");
    check_error_all("addiu $4, $4, %got_lo(foo)", "relocation");
    check_error_all("lui $4, %tprel_hi(foo)", "relocation");
    check_error_all("lui $4, %pcrel_hi(foo)", "relocation");
    check_stricter_all(".option pic2", "unsupported");
}

#[test]
fn rejects_bad_assembler_state() {
    check_error_all(".set noat\naddu $4, $4, 0x12345", "$at");
    check_error_all(".set noat\nsw $4, foo\nfoo:", "$at");
    check_error_all(".set reorder\n.set nomacro", "noreorder");
    check_error_all(".set arch=bogus", "architecture");
    check_stricter_than_llvm(".set mips32r2", BE64, "mips64r2", "32-bit");
    check_error_all(".rept 3\nnop", "endr");
    check_error_all(".endr", "rept");
    check_error_all(".rept foo\nnop\n.endr", "constant");
}

#[test]
fn rejects_huge_expressions_without_overflowing() {
    let terms = vec!["1"; 100_000].join("+");
    check_stricter_all(&format!(".word {terms}"), "operators");
    let nested = format!("{}1{}", "(".repeat(100_000), ")".repeat(100_000));
    check_stricter_all(&format!(".word {nested}"), "nesting");
}

#[test]
fn rejects_relocations_that_are_not_a_plain_operand() {
    // LLVM rejects these as well ("expected relocatable expression").
    check_error_all("lui $4, %hi(foo)+4\nfoo:", "relocation");
    check_error_all(".word %hi(foo)\nfoo:", "");
}

#[test]
fn rejects_large_output() {
    check_stricter_all(".space 0x80000000", "out of range");
    check_stricter_all(".rept 0x7fffffff\nnop\n.endr", "too large");
}

#[test]
fn unaligned_instruction_is_an_error() {
    check_stricter_all(".byte 1\nnop", "aligned");
}

// ---------------------------------------------------------------------------
// Target construction.

#[test]
fn from_cli_names() {
    let t = |name, march, cpu| MipsTarget::from_cli(name, march, cpu, None);
    assert!(t("mips", None, None).is_ok());
    assert!(t("mipsel", Some("mips32r6"), None).is_ok());
    assert!(t("mips64", None, Some("mips64r6")).is_ok());
    assert!(t("mips64el", Some("mips64r2"), Some("mips64r2")).is_ok());
    assert!(t("mips64", Some("mips3"), None).is_ok());
    assert!(t("mips", Some("mips1"), None).is_ok());
    assert!(t("mips", Some("mips32r2"), Some("mips32r6")).is_err());
    assert!(t("mips", Some("bogus"), None).is_err());
    assert!(t("mips64", Some("mips32r2"), None).is_err());
    assert!(
        t("mips", None, None)
            .map(|t| t == MipsTarget::default())
            .unwrap()
    );
    assert!(MipsTarget::from_cli("mips", None, None, Some("dsp")).is_ok());
    assert!(MipsTarget::from_cli("mips", None, None, Some("bogus")).is_err());
    assert!(MipsTarget::from_cli("sparc", None, None, None).is_err());
}

#[test]
fn default_revisions_match_llvm_driver() {
    // LLVM's driver defaults to release 2 for both widths; the tests above
    // pin `-mcpu` to the same values.
    let source = "ext $4, $5, 1, 3\nseb $4, $5\nrotr $4, $5, 2";
    for v in ALL {
        let cfg = AsmConfig::new(Target::Mips(MipsTarget::new(v.xlen, v.endian)))
            .with_base_address(0x1000);
        let out = assemble(source, &cfg).unwrap();
        let expected = assemble(source, &config(v, default_cpu(v), 0x1000)).unwrap();
        assert_eq!(out.text_bytes(), expected.text_bytes());
    }
}

// ---------------------------------------------------------------------------
// Regressions from the review of the first version.

const BE_LE_32: [Variant; 2] = [BE32, LE32];
const BE_LE_64: [Variant; 2] = [BE64, LE64];

#[test]
fn wide_immediates_on_64bit_registers() {
    // The 64-bit forms must not sign-extend 0x80000000..0xffffffff.
    let source = lines(
        [
            "and $4, $5, 0xffffffff",
            "or $4, $5, 0xffffffff",
            "xor $4, $5, 0x80000000",
            "nor $4, $5, 0xfffffffe",
            "sltu $4, $4, 0xffffffff",
            "sge $4, $5, 0xffffffff",
            "sgtu $4, $5, 0xffffffff",
            "blt $4, 0xffffffff, foo",
            "bgeu $4, 0x80000000, foo",
            "bleul $4, 0x80000000, foo",
            "ddivu $4, $5, 0xffffffff",
            "ddiv $4, $5, 0x80000000",
            "add $4, $5, 0xffffffff",
            "addu $4, $5, 0xfffffffe",
            "seq $4, $5, 0xfffffffe",
            "drem $4, $5, 0xffffffff",
            "dmul $4, $5, 7",
            "dmul $4, $5, 2147483648",
            "sub $4, $5, -2147483648",
            "subu $4, $5, 2147483649",
            "li.d $4, 1.0",
            "li.d $4, 0.0",
        ]
        .map(String::from),
    );
    for v in BE_LE_64 {
        check(&source, v, "mips64r2");
    }
}

#[test]
fn narrow_immediates_on_32bit_registers() {
    let source = lines(
        [
            "addu $4, $5, 0xffffffff",
            "add $4, $5, 0xffffffff",
            "slt $4, $4, 0xffffffff",
            "sltu $4, $4, 0xffffffff",
            "seq $4, $5, 0xffffffff",
            "sne $4, $5, 0x7fffffff",
            "rem $4, $5, 0xffffffff",
            "remu $4, $5, 0xfffffffe",
            "div $4, $5, $0",
            "rem $0, $5, $6",
            "remu $0, $5, $6",
            "seq $4, $5, $0",
            "sne $4, $5, $0",
            "seq $4, $0, 1",
            "sne $4, $0, 70000",
            "seq $0, $6",
            "rol $4, $5, $4",
            "rol $4, $5, -1",
            "ror $4, $5, 33",
            "neg $4",
            "not $4",
            "beql $4, 5, foo",
            "bnel $4, 0x12345, foo",
            "li.s $4, 1.0",
            "li.d $4, 1.0",
            "li.d $4, 0.0",
            "li.s $f2, 1.0",
            "li.d $f3, 0.5",
            "li.d $f2, 0.0",
        ]
        .map(String::from),
    );
    for v in BE_LE_32 {
        check(&source, v, "mips32r2");
    }
    // Without `mthc1` a double is written as two single registers.
    let source = "li.d $f2, 1.0\nli.d $f2, 0.0\nli.d $f3, 3.0";
    for v in BE_LE_32 {
        check(source, v, "mips1");
        check(source, v, "mips32");
    }
}

#[test]
fn constants_beyond_32_bits_are_errors() {
    // LLVM drops the upper bits of these (up to 2^33); here they are errors.
    for v in BE_LE_32 {
        for line in [
            "add $4, $5, 0x100000000",
            "sne $4, $5, 0x100000000",
            "remu $4, $5, 0x100000000",
        ] {
            check_stricter_than_llvm(line, v, "mips32r2", "32-bit");
        }
    }
}

#[test]
fn immediates_that_llvm_rejects() {
    for v in BE_LE_32 {
        for line in [
            "div $4, $5, 0x80000000",
            "divu $4, $5, 0xffffffff",
            "sge $4, $5, 0x80000000",
            "lw $4, 0x80000000($5)",
            "lb $4, 0x80000000",
        ] {
            check_error(&format!("{line}{FOOTER}"), v, "mips32r2", "");
        }
    }
    for v in BE_LE_64 {
        check_error(".set fp=32", v, "mips64r2", "N64");
        check_error(".set fp=xx", v, "mips64r2", "N64");
    }
}

#[test]
fn release6_compact_branches_on_zero_are_rejected() {
    for v in BE_LE_32 {
        for m in ["beqzc", "bnezc", "bgezc", "blezc", "bgtzc", "bltzc"] {
            check_error(&format!("{m} $0, foo{FOOTER}"), v, "mips32r6", "zero");
        }
        check_error(&format!("lwupc $4, foo{FOOTER}"), v, "mips32r6", "");
        check_error("rem $4, $5, 0", v, "mips32r6", "");
        check_error("rem $4, $5, $6", v, "mips32r6", "");
        // The `*alc` forms on `$zero` would encode as other instructions.
        for m in [
            "beqzalc", "bnezalc", "blezalc", "bgezalc", "bgtzalc", "bltzalc",
        ] {
            check_stricter_than_llvm(&format!("{m} $0, foo{FOOTER}"), v, "mips32r6", "zero");
            check(&format!("{m} $4, foo"), v, "mips32r6");
        }
    }
}

#[test]
fn unknown_and_vendor_cpus_are_rejected() {
    for name in [
        "octeon", "octeon+", "r5900", "4kc", "24kc", "74kc", "m4k", "5kc", "20kc",
    ] {
        assert!(
            MipsTarget::from_cli("mips64", None, Some(name), None).is_err(),
            "{name}"
        );
        expect_error(
            &format!(".set arch={name}"),
            BE64,
            "mips64r2",
            "architecture",
        );
    }
    assert!(MipsTarget::from_cli("mips", None, Some("p5600"), None).is_ok());
    assert!(MipsTarget::from_cli("mips64", None, Some("i6400"), None).is_ok());
    assert!(MipsTarget::from_cli("mips", None, Some("generic"), None).is_ok());
}

#[test]
fn constant_relocation_operators() {
    let source32 =
        "ori $4, $4, %lo(0x8000)\nlui $4, %hi(0x12348000)\naddiu $4, $4, %lo(0x12348000)";
    for v in BE_LE_32 {
        check(source32, v, "mips32r2");
    }
    let source64 = "lui $4, %highest(0x1234567890abcdef)\n\
        daddiu $4, $4, %higher(0x1234567890abcdef)\n\
        daddiu $4, $4, %hi(0x1234567890abcdef)\n\
        daddiu $4, $4, %lo(0x1234567890abcdef)\n\
        daddiu $4, $4, %higher(0x0000900000000000)\n\
        ori $4, $4, %lo(0x8000)";
    for v in BE_LE_64 {
        check(source64, v, "mips64r2");
    }
    // LLVM accepts nested operators; they are an error here.
    check_stricter_all("ori $4, $4, %lo(%hi(foo))\nfoo:", "nested");
}

#[test]
fn floating_point_register_and_literal_rules() {
    for v in BE_LE_32 {
        check_stricter_than_llvm("add.d $f1, $f3, $f5", v, "mips32r2", "odd-numbered");
        check_stricter_than_llvm("ldc1 $f1, 0($4)", v, "mips32r2", "odd-numbered");
        check_stricter_than_llvm("li.d $f2, -1", v, "mips32r2", "literal pool");
        check_stricter_than_llvm("li.s $f2, 1e300", v, "mips32r2", "literal pool");
        check_stricter_than_llvm("li.s $f2, 0.1", v, "mips32r2", "literal pool");
    }
}

#[test]
fn less_common_forms() {
    for v in BE_LE_64 {
        check(
            "dmulo $4, $5, $6\ndmulou $4, $5, $6\ndmul $4, $5, 7\ndneg $4\ndnegu $4",
            v,
            "mips64r2",
        );
        check(
            "drol $4, $5, 3\ndror $4, $5, 3\ndrol $4, $5, 40\ndror $4, $5, $6\ndrol $4, $5, $6\njr.hb $4",
            v,
            "mips64",
        );
        check("dmfc0 $4, $5, 1\ndmtc0 $4, $5, 1", v, "mips3");
        check(".set mips3\nnop\n.set mips0\nnop", v, "mips4");
    }
}

#[test]
fn integer_operands_of_li_s_and_li_d() {
    for v in ALL {
        {
            let cpu = if v.xlen == Xlen::X64 {
                "mips64r2"
            } else {
                "mips32r2"
            };
            check(
                "li.s $f2, 0\nli.s $f2, 1\nli.d $f2, 0\nli.d $f2, 1\nli.s $f2, 0x3f800000\n\
                 li.s $4, 2\nli.d $4, 2",
                v,
                cpu,
            );
            // Negative integers and inexact ones need a literal pool.
            check_stricter_than_llvm("li.s $f2, -1", v, cpu, "literal pool");
            check_stricter_than_llvm("li.d $f2, -1", v, cpu, "literal pool");
            check_stricter_than_llvm("li.s $f2, 16777217", v, cpu, "literal pool");
        }
    }
}

#[test]
fn negative_subtrahends_and_rotate_amounts_match_llvm() {
    for v in BE_LE_32 {
        check(
            "sub $4, $5, -0xffffffff\nsubu $4, $5, -0xffff8000\nsub $4, $5, -0xffff7fff\n\
             sub $4, $5, -0x8000\nsubu $4, $4, -0xffff8000",
            v,
            "mips32r2",
        );
        for cpu in ["mips32", "mips32r2"] {
            check(
                "rol $4, $5, -32768\nror $4, $5, -32768\nrol $4, $5, 32",
                v,
                cpu,
            );
        }
    }
    for v in BE_LE_64 {
        check(
            "drol $4, $5, -64\ndror $4, $5, -0x8000\ndrol $4, $5, 64",
            v,
            "mips64",
        );
        check(
            "drol $4, $5, -32\ndror $4, $5, -96\ndrol $4, $5, -128",
            v,
            "mips64r2",
        );
        check_error("drol $4, $5, -1", v, "mips64r2", "rotate");
        check_error("drol $4, $5, -33", v, "mips64r2", "rotate");
    }
}

#[test]
fn coprocessor_registers_must_be_written_as_numbers() {
    // Coprocessor, FPU-control and hardware registers are plain `$N` numbers in LLVM; the
    // names of general registers are not accepted there.
    for v in ALL {
        let cpu = default_cpu(v);
        check(
            "mfc0 $4, $5\nmtc0 $at, $5, 1\nmfc2 $4, $5\ncfc1 $4, $31\nctc1 $4, $31\n\
             rdhwr $4, $29\nmfc1 $4, $5\nmtc1 $4, $31\nmfhc1 $4, $6\nswc1 $5, 0($4)\n\
             lwc2 $5, 0($4)\nsdc2 $5, 0($4)",
            v,
            cpu,
        );
        for source in [
            "mfc0 $4, $at",
            "mtc0 $4, $ra",
            "mfc0 $4, 5",
            "mfc2 $4, $at",
            "cfc1 $4, $at",
            "cfc1 $4, $f5",
            "rdhwr $4, $at",
            "rdhwr $4, 29",
            "mfc1 $4, $at",
            "mtc1 $4, $ra",
            "mfhc1 $4, $at",
            "swc2 $at, 0($4)",
            "lwc2 $at, 0($4)",
        ] {
            check_error(source, v, cpu, "");
        }
    }
}

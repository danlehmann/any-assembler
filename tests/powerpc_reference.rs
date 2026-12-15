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
use common::{LlcTarget, llc_bytes};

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
    let expected = llc_bytes(source, &v.llc, base, &[]);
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
    let source = lines.join("\n");
    let expected = llc_bytes(&source, &v.llc, 0, &[]);
    let actual = mine(v, &source, 0);
    assert_eq!(
        expected.len(),
        lines.len() * 4,
        "reference size for {}",
        v.name
    );
    let mut failures = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if expected[i * 4..i * 4 + 4] != actual[i * 4..i * 4 + 4] {
            failures.push(format!(
                "{line}: expected {:02x?} got {:02x?}",
                &expected[i * 4..i * 4 + 4],
                &actual[i * 4..i * 4 + 4]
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

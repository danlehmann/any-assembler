//! Differential tests for the AArch64 backend against LLVM's integrated
//! assembler (via `llc`, triple `aarch64-unknown-none-elf`); see `common` for
//! how the reference bytes are produced.
//!
//! The instruction corpora in `tests/aarch64/*.s` hold one instruction per
//! line, each accepted by LLVM; the matching `*.err.s` files hold lines both
//! LLVM and this assembler reject.

mod common;

use any_assembler::{AArch64Target, AsmConfig, Target, assemble};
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
fn check_at(
    source: &str,
    mattr: Option<&'static str>,
    base: u64,
    section_bases: &[(&str, u64)],
) {
    let expected = llc_bytes(&remap_text_section(source), &llc_target(mattr), base, section_bases);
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
        Ok(out) => panic!("expected error {needle:?}, assembled {:02x?}", out.text_bytes()),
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

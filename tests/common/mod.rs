//! Shared reference harness: assemble a snippet with LLVM's integrated
//! assembler, link it with `rust-lld`, and extract the bytes with
//! `rust-objcopy`.  No GNU binutils are required.
//!
//! There are two ways in: [`llvm_bytes`] goes through `rustc`'s
//! `global_asm!` and needs the target's libcore installed, while [`llc_bytes`]
//! feeds the snippet to `llc` as module-level inline assembly and works for
//! every architecture rustc's LLVM was built with.  Both use the same LLVM.
//! Missing targets or tools fail the suite with installation instructions
//! rather than skipping it.

#![allow(dead_code)]

pub mod fixtures;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// Section the snippet under test is assembled into.  `rustc` puts its own
/// code into `.text`, so the reference bytes come from a dedicated section.
pub const TEST_SECTION: &str = ".asmtest";

/// How to produce reference bytes with `llc` for one architecture variant.
#[derive(Debug, Clone, Copy)]
pub struct LlcTarget {
    /// LLVM target triple, e.g. `mips64el-unknown-linux-gnuabi64`.
    pub triple: &'static str,
    /// Optional `-mcpu`.  `None` means LLVM's default for the triple, which
    /// can be older than expected (MIPS32r1 for `mips-*`, ELFv1 for
    /// big-endian `powerpc64-*`) and may change between LLVM releases, so
    /// backend tests should pin it.
    pub cpu: Option<&'static str>,
    /// Optional `-mattr`, e.g. `+zbb,+zba`.
    pub mattr: Option<&'static str>,
    /// `ld -m` emulation name.
    pub emulation: &'static str,
}

/// How to produce reference bytes through `rustc` for one architecture variant.
#[derive(Debug, Clone, Copy)]
pub struct LlvmTarget {
    /// Rust target triple whose LLVM backend assembles the snippet.
    pub rust_target: &'static str,
    /// Optional `-C target-cpu`.
    pub target_cpu: Option<&'static str>,
    /// `ld -m` emulation name.
    pub emulation: &'static str,
    /// Where to put `rustc`'s own `.text`, out of the snippet's way.
    pub rustc_text_base: u64,
}

fn run(cmd: &mut Command) -> Vec<u8> {
    let output = cmd.output().expect("failed to spawn tool");
    if !output.status.success() {
        panic!(
            "tool failed: {cmd:?}\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    output.stdout
}

#[derive(Debug)]
struct LlvmEnv {
    rustc: String,
    toolchain_sysroot: PathBuf,
    requested_sysroot: Option<PathBuf>,
    local_sysroot: PathBuf,
    lld: PathBuf,
    objcopy: PathBuf,
    llc: PathBuf,
}

fn llvm_env() -> &'static LlvmEnv {
    static ENV: OnceLock<LlvmEnv> = OnceLock::new();
    ENV.get_or_init(|| {
        let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
        let manifest = std::env::var("CARGO_MANIFEST_DIR").ok();
        let local_sysroot = manifest
            .as_deref()
            .map(|manifest| Path::new(manifest).join(".tmp/rust-target/sysroot"))
            .unwrap_or_default();
        let requested_sysroot = std::env::var("RUST_SYSROOT").ok().map(PathBuf::from);

        let toolchain_sysroot = Command::new(&rustc)
            .arg("--print")
            .arg("sysroot")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()));
        let Some(toolchain_sysroot) = toolchain_sysroot else {
            panic!(
                "LLVM reference tests require a working `{rustc}`. \
                 Install a Rust toolchain or set RUSTC."
            );
        };
        let host = Command::new(&rustc)
            .arg("-vV")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| {
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .find_map(|line| line.strip_prefix("host: ").map(str::to_string))
            });
        let Some(host) = host else {
            panic!("could not determine the host triple from `{rustc} -vV`");
        };
        let bin = toolchain_sysroot
            .join("lib")
            .join("rustlib")
            .join(host)
            .join("bin");
        let lld = bin.join("rust-lld");
        let objcopy = bin.join("rust-objcopy");
        if !lld.is_file() || !objcopy.is_file() {
            panic!(
                "LLVM reference tests require rust-lld and rust-objcopy under {}. \
                 Install them with `rustup component add llvm-tools-preview`.",
                bin.display(),
            );
        }
        let llc = bin.join("llc");
        LlvmEnv {
            llc,
            rustc,
            toolchain_sysroot,
            requested_sysroot,
            local_sysroot,
            lld,
            objcopy,
        }
    })
}

fn target_available(sysroot: &Path, rust_target: &str) -> bool {
    let lib = sysroot
        .join("lib")
        .join("rustlib")
        .join(rust_target)
        .join("lib");
    lib.read_dir().is_ok_and(|entries| {
        entries
            .filter_map(Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().starts_with("libcore"))
    })
}

/// Find a sysroot that has `rust_target` installed.  Reference tests must not
/// pass silently when their oracle is unavailable, so this fails with an
/// actionable message instead of skipping.
fn target_sysroot(env: &'static LlvmEnv, rust_target: &str) -> &'static Path {
    let candidates = env
        .requested_sysroot
        .iter()
        .chain([&env.local_sysroot, &env.toolchain_sysroot]);
    for candidate in candidates.clone() {
        if target_available(candidate, rust_target) {
            return candidate;
        }
    }
    let searched = candidates
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    panic!(
        "LLVM reference test for {rust_target}: target libcore not found in {searched} \
         (set RUST_SYSROOT or run `rustup target add {rust_target}`)"
    );
}

/// Redirect `.text` to [`TEST_SECTION`] so a snippet that switches sections
/// and back keeps assembling into the section the reference is read from.
pub fn remap_text_section(source: &str) -> String {
    source
        .lines()
        .map(|line| {
            if line.trim() == ".text" {
                format!(".section {TEST_SECTION},\"ax\"")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Assemble `asm_source` with LLVM, link [`TEST_SECTION`] at `base` (and any
/// other sections at `section_bases`), and return the test section's bytes.
///
/// The reference is always linked: whether LLVM resolves a fixup at assembly
/// time or leaves a relocation for the linker varies between LLVM versions,
/// so the bytes of an unlinked object are not a stable reference.
pub fn llvm_bytes(
    asm_source: &str,
    target: &LlvmTarget,
    base: u64,
    section_bases: &[(&str, u64)],
) -> Vec<u8> {
    let env = llvm_env();
    let sysroot = target_sysroot(env, target.rust_target);
    let dir = tempfile::tempdir().expect("tempdir");
    let obj = dir.path().join("input.o");
    let rs = dir.path().join("input.rs");
    // `global_asm!` treats braces as format placeholders.
    let asm_source = asm_source.replace('{', "{{").replace('}', "}}");
    let rust_source = format!(
        r##"#![no_std]
#![no_main]
use core::arch::global_asm;
global_asm!(r#".section {TEST_SECTION},"ax"
{asm_source}
"#);
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {{ loop {{}} }}
"##
    );
    std::fs::write(&rs, rust_source).unwrap();

    let mut rustc = Command::new(&env.rustc);
    rustc.args([
        "--target",
        target.rust_target,
        "--sysroot",
        sysroot.to_str().unwrap(),
        "--emit=obj",
        "-C",
        "panic=abort",
        "-o",
        obj.to_str().unwrap(),
        rs.to_str().unwrap(),
    ]);
    if let Some(cpu) = target.target_cpu {
        rustc.arg("-C").arg(format!("target-cpu={cpu}"));
    }
    run(&mut rustc);
    link_and_extract(
        env,
        dir.path(),
        target.emulation,
        Some(target.rustc_text_base),
        base,
        section_bases,
    )
}

/// Assemble `asm_source` with `llc` (as module-level inline assembly), link
/// [`TEST_SECTION`] at `base` (and any other sections at `section_bases`),
/// and return the test section's bytes.
///
/// The snippet is not processed by rustc, so `{`/`}` need no escaping and x86
/// starts in AT&T syntax, as in a standalone assembler.
pub fn llc_bytes(
    asm_source: &str,
    target: &LlcTarget,
    base: u64,
    section_bases: &[(&str, u64)],
) -> Vec<u8> {
    let env = llvm_env();
    if !env.llc.is_file() {
        panic!(
            "LLVM reference tests require llc under {}. \
             Install it with `rustup component add llvm-tools-preview`.",
            env.llc.display(),
        );
    }
    let dir = tempfile::tempdir().expect("tempdir");
    let obj = dir.path().join("input.o");
    let ll = dir.path().join("input.ll");
    let mut module = format!("target triple = \"{}\"\n", target.triple);
    let snippet = format!(".section {TEST_SECTION},\"ax\"\n{asm_source}\n");
    for line in snippet.lines() {
        module.push_str("module asm \"");
        for byte in line.bytes() {
            if byte == b'"' || byte == b'\\' || !(0x20..0x7f).contains(&byte) {
                module.push_str(&format!("\\{byte:02X}"));
            } else {
                module.push(byte as char);
            }
        }
        module.push_str("\"\n");
    }
    std::fs::write(&ll, module).unwrap();

    let mut llc = Command::new(&env.llc);
    llc.args([
        "-filetype=obj",
        &format!("-mtriple={}", target.triple),
        "-o",
        obj.to_str().unwrap(),
        ll.to_str().unwrap(),
    ]);
    if let Some(cpu) = target.cpu {
        llc.arg(format!("-mcpu={cpu}"));
    }
    if let Some(mattr) = target.mattr {
        llc.arg(format!("-mattr={mattr}"));
    }
    llc.env(
        "LD_LIBRARY_PATH",
        env.toolchain_sysroot.join("lib").to_str().unwrap(),
    );
    run(&mut llc);
    link_and_extract(env, dir.path(), target.emulation, None, base, section_bases)
}

/// Link `dir/input.o` and return the bytes of [`TEST_SECTION`].
fn link_and_extract(
    env: &LlvmEnv,
    dir: &Path,
    emulation: &str,
    rustc_text_base: Option<u64>,
    base: u64,
    section_bases: &[(&str, u64)],
) -> Vec<u8> {
    let obj = dir.join("input.o");
    let elf = dir.join("input.elf");
    let bin = dir.join("input.bin");
    let mut ld = Command::new(&env.lld);
    ld.args([
        "-flavor",
        "gnu",
        "-m",
        emulation,
        "-e",
        "0",
        "--no-relax",
        "--image-base=0",
        &format!("--section-start={TEST_SECTION}=0x{base:x}"),
        "-o",
        elf.to_str().unwrap(),
        obj.to_str().unwrap(),
    ]);
    if let Some(text_base) = rustc_text_base {
        ld.arg(format!("--section-start=.text=0x{text_base:x}"));
    }
    for (name, address) in section_bases {
        ld.arg(format!("--section-start={name}=0x{address:x}"));
    }
    run(&mut ld);

    let mut objcopy = Command::new(&env.objcopy);
    objcopy.args([
        "-O",
        "binary",
        "-j",
        TEST_SECTION,
        elf.to_str().unwrap(),
        bin.to_str().unwrap(),
    ]);
    objcopy.env(
        "LD_LIBRARY_PATH",
        env.toolchain_sysroot.join("lib").to_str().unwrap(),
    );
    run(&mut objcopy);
    std::fs::read(&bin).unwrap_or_default()
}

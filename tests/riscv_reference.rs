//! Differential tests for the RISC-V backend against GNU RISC-V binutils.
//!
//! The tools are expected to be on `PATH` as `riscv64-unknown-elf-as`,
//! `riscv64-unknown-elf-ld`, and `riscv64-unknown-elf-objcopy`.  Locally the
//! repository's `.tmp/rv-tools/root/usr/bin` directory provides them; CI
//! installs the same binutils package.

use any_assembler::{AsmConfig, RiscVTarget, assemble};
use std::process::Command;

fn target(march: &str) -> RiscVTarget {
    RiscVTarget::from_march(march).unwrap_or_else(|e| panic!("bad march {march}: {e}"))
}

fn abi(march: &str) -> &'static str {
    if march.starts_with("rv64") {
        "lp64"
    } else {
        "ilp32"
    }
}

fn config(march: &str, base: u64) -> AsmConfig {
    AsmConfig::riscv(target(march)).with_base_address(base)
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

/// True when the GNU RISC-V binutils are available on `PATH`.
fn gnu_tools_available() -> bool {
    [
        "riscv64-unknown-elf-as",
        "riscv64-unknown-elf-ld",
        "riscv64-unknown-elf-objcopy",
    ]
    .iter()
    .all(|tool| Command::new(tool).arg("--version").output().is_ok())
}

/// Report and skip a differential test when the reference tools are absent.
fn skipped_without_gnu_tools() -> bool {
    if gnu_tools_available() {
        return false;
    }
    eprintln!(
        "skipping RISC-V differential test: install binutils-riscv64-unknown-elf \
         (expected riscv64-unknown-elf-as/ld/objcopy on PATH)"
    );
    true
}

/// Assemble with GNU as, optionally link, and return raw `.text` bytes.
fn gnu_bytes(
    source: &str,
    march: &str,
    link_base: Option<u64>,
    section_bases: &[(&str, u64)],
) -> Vec<u8> {
    let dir = tempfile::tempdir().expect("tempdir");
    let asm = dir.path().join("input.s");
    let obj = dir.path().join("input.o");
    let elf = dir.path().join("input.elf");
    let bin = dir.path().join("input.bin");
    std::fs::write(&asm, source).unwrap();

    let mut as_cmd = Command::new("riscv64-unknown-elf-as");
    as_cmd.args([
        &format!("-march={march}"),
        &format!("-mabi={}", abi(march)),
        "-o",
        obj.to_str().unwrap(),
        asm.to_str().unwrap(),
    ]);
    run(&mut as_cmd);

    let input = if let Some(base) = link_base {
        let emulation = if march.starts_with("rv64") {
            "elf64lriscv"
        } else {
            "elf32lriscv"
        };
        let mut ld_cmd = Command::new("riscv64-unknown-elf-ld");
        ld_cmd.args([
            "-m",
            emulation,
            "-e",
            "0",
            "--no-relax",
            &format!("-Ttext=0x{base:x}"),
            "-o",
            elf.to_str().unwrap(),
            obj.to_str().unwrap(),
        ]);
        for (name, address) in section_bases {
            ld_cmd.arg(format!("--section-start={name}=0x{address:x}"));
        }
        run(&mut ld_cmd);
        elf
    } else {
        obj
    };

    let mut objcopy = Command::new("riscv64-unknown-elf-objcopy");
    objcopy.args([
        "-O",
        "binary",
        "-j",
        ".text",
        input.to_str().unwrap(),
        bin.to_str().unwrap(),
    ]);
    run(&mut objcopy);
    std::fs::read(&bin).unwrap_or_default()
}

fn check_raw(source: &str, march: &str) {
    if skipped_without_gnu_tools() {
        return;
    }
    let expected = gnu_bytes(source, march, None, &[]);
    let output = assemble(source, &config(march, 0)).unwrap();
    assert_eq!(
        output.text_bytes(),
        expected,
        "raw mismatch for {march}:\n{source}\nexpected: {expected:02x?}\nactual: {:02x?}",
        output.text_bytes()
    );
}

fn check_linked(source: &str, march: &str, base: u64, section_bases: &[(&str, u64)]) {
    if skipped_without_gnu_tools() {
        return;
    }
    let expected = gnu_bytes(source, march, Some(base), section_bases);
    let mut cfg = config(march, base);
    for (name, address) in section_bases {
        cfg = cfg.with_section_base(*name, *address);
    }
    let output = assemble(source, &cfg).unwrap();
    assert_eq!(
        output.text_bytes(),
        expected,
        "linked mismatch for {march} at base {base:#x}:\n{source}\nexpected: {expected:02x?}\nactual: {:02x?}",
        output.text_bytes()
    );
}

fn check_error(source: &str, march: &str, needle: &str) {
    let result = assemble(source, &config(march, 0));
    match result {
        Ok(output) => panic!(
            "expected error containing {needle:?}, but assembly succeeded with {:02x?}",
            output.text_bytes()
        ),
        Err(error) => assert!(
            error.message.contains(needle),
            "expected error containing {needle:?}, got: {error}"
        ),
    }
}

// ---------------------------------------------------------------------------
// Base integer ISA
// ---------------------------------------------------------------------------

#[test]
fn rv32i_register_operations() {
    check_raw(
        r#"
.text
add a0, a1, a2
sub a3, a4, a5
sll a0, a1, a2
slt a0, a1, a2
sltu a0, a1, a2
xor a0, a1, a2
srl a0, a1, a2
sra a0, a1, a2
or a0, a1, a2
and a0, a1, a2
"#,
        "rv32i",
    );
}

#[test]
fn rv32i_immediate_operations_and_boundaries() {
    check_raw(
        r#"
.text
addi a0, a1, -2048
addi a0, a1, 2047
slti a0, a1, -1
sltiu a0, a1, 1
xori a0, a1, -1
ori a0, a1, 0x7ff
andi a0, a1, 0x555
slli a0, a1, 0
slli a0, a1, 31
srli a0, a1, 31
srai a0, a1, 31
lui a0, 0
lui a0, 0xfffff
auipc a0, 0x12345
"#,
        "rv32i",
    );
}

#[test]
fn rv32i_loads_stores_and_jalr_offsets() {
    check_raw(
        r#"
.text
lb a0, -2048(a1)
lh a0, 2047(a1)
lw a0, 0(sp)
lbu a0, -1(a1)
lhu a0, 1(a1)
lb a0, (a1)
sb a0, -2048(a1)
sh a0, 2047(a1)
sw a0, 16(a1)
jalr a0, -2048(a1)
jalr a0, 2047(a1)
jalr a0, a1, 0
"#,
        "rv32i",
    );
}

#[test]
fn rv32i_misc_and_aliases() {
    check_raw(
        r#"
.text
ecall
ebreak
fence
fence rw, rw
fence iorw, iorw
fence.i
addi zero, zero, 0
addi x10, x11, 3
"#,
        "rv32i_zicsr_zifencei",
    );
}

#[test]
fn rv64i_register_and_immediate_operations() {
    check_raw(
        r#"
.text
addw a0, a1, a2
subw a0, a1, a2
sllw a0, a1, a2
srlw a0, a1, a2
sraw a0, a1, a2
addiw a0, a1, -2048
addiw a0, a1, 2047
slliw a0, a1, 31
srliw a0, a1, 31
sraiw a0, a1, 31
slli a0, a1, 63
srli a0, a1, 63
srai a0, a1, 63
"#,
        "rv64i",
    );
}

#[test]
fn rv64i_wide_loads_and_stores() {
    check_raw(
        r#"
.text
ld a0, -2048(a1)
ld a0, 2047(a1)
lwu a0, 0(a1)
sd a0, -2048(a1)
sd a0, 2047(a1)
"#,
        "rv64i",
    );
}

// ---------------------------------------------------------------------------
// Labels, branches and jumps
// ---------------------------------------------------------------------------

#[test]
fn branches_jumps_and_negative_offsets() {
    let source = r#"
.text
start:
  beq a0, a1, b1
  bne a0, a1, b2
  blt a0, a1, b3
  bge a0, a1, b4
  bltu a0, a1, b5
  bgeu a0, a1, b6
  beqz a0, b1
  bnez a0, b2
  blez a0, b3
  bgez a0, b4
  bltz a0, b5
  bgtz a0, b6
  nop
b1:
  nop
b2:
  nop
b3:
  nop
b4:
  nop
b5:
  nop
b6:
  jal ra, start
  jal start
  jalr zero, 0(ra)
  j start
"#;
    for base in [0, 0x8000_0000] {
        check_linked(source, "rv32i", base, &[]);
    }
    check_linked(source, "rv64i", 0x8000_0000, &[]);
}

#[test]
fn numeric_local_labels() {
    check_linked(
        r#"
.text
1:
  addi a0, a0, 1
  j 1f
  nop
1:
  addi a0, a0, 2
  beq a0, a1, 1b
  bnez a0, 1b
  j 1f
  nop
1:
  ret
"#,
        "rv32i",
        0x1000,
        &[],
    );
}

#[test]
fn explicit_hi_lo_and_pcrel_relocations() {
    check_linked(
        r#"
.text
start:
1:
  auipc a0, %pcrel_hi(target)
  addi a0, a0, %pcrel_lo(1b)
  auipc a1, %pcrel_hi(target + 4)
  addi a1, a1, %pcrel_lo(1b)
  lui a2, %hi(target)
  addi a2, a2, %lo(target)
  sw a2, %lo(target)(a3)
  nop
  nop
target:
  nop
"#,
        "rv32i",
        0x8000_0000,
        &[],
    );
}

// ---------------------------------------------------------------------------
// M, A and CSR extensions
// ---------------------------------------------------------------------------

#[test]
fn m_extension_rv32_and_rv64() {
    check_raw(
        r#"
.text
mul a0, a1, a2
mulh a0, a1, a2
mulhsu a0, a1, a2
mulhu a0, a1, a2
div a0, a1, a2
divu a0, a1, a2
rem a0, a1, a2
remu a0, a1, a2
"#,
        "rv32im",
    );
    check_raw(
        r#"
.text
mul a0, a1, a2
mulw a0, a1, a2
div a0, a1, a2
divw a0, a1, a2
divuw a0, a1, a2
rem a0, a1, a2
remw a0, a1, a2
remuw a0, a1, a2
"#,
        "rv64im",
    );
}

#[test]
fn a_extension_rv32_and_rv64() {
    check_raw(
        r#"
.text
lr.w a0, (a1)
lr.w.aq a0, (a1)
sc.w a0, a1, (a2)
sc.w.rl a0, a1, (a2)
amoswap.w a0, a1, (a2)
amoadd.w.aq a0, a1, (a2)
amoxor.w.rl a0, a1, (a2)
amoand.w.aqrl a0, a1, (a2)
amoor.w a0, a1, (a2)
amomin.w a0, a1, (a2)
amomax.w a0, a1, (a2)
amominu.w a0, a1, (a2)
amomaxu.w a0, a1, (a2)
"#,
        "rv32ima",
    );
    check_raw(
        r#"
.text
lr.d a0, (a1)
sc.d.aq a0, a1, (a2)
amoswap.d.rl a0, a1, (a2)
amoadd.d.aqrl a0, a1, (a2)
amoand.d a0, a1, (a2)
amoor.d a0, a1, (a2)
amomin.d a0, a1, (a2)
amomax.d a0, a1, (a2)
amominu.d a0, a1, (a2)
amomaxu.d a0, a1, (a2)
lr.w a0, (a1)
sc.w a0, a1, (a2)
"#,
        "rv64ima",
    );
}

#[test]
fn zicsr_instructions_and_aliases() {
    check_raw(
        r#"
.text
csrrw a0, mstatus, a1
csrrs a0, 0x300, a1
csrrc a0, mstatus, a1
csrrwi a0, mstatus, 31
csrrsi a0, mstatus, 0
csrrci a0, mstatus, 5
csrr a0, mstatus
csrw mstatus, a1
csrs mstatus, a1
csrc mstatus, a1
csrr a1, cycle
csrw satp, a2
"#,
        "rv32ima_zicsr",
    );
}

// ---------------------------------------------------------------------------
// Pseudo-instructions
// ---------------------------------------------------------------------------

#[test]
fn simple_pseudoinstructions() {
    check_raw(
        r#"
.text
nop
mv a0, a1
not a0, a1
neg a0, a1
jr a0
ret
seqz a0, a1
snez a0, a1
sltz a0, a1
sgtz a0, a1
"#,
        "rv32i",
    );
}

#[test]
fn li_pseudo_rv32() {
    check_raw(
        r#"
.text
li a0, 0
li a0, 1
li a0, -1
li a0, 2047
li a0, 2048
li a0, 4095
li a0, 4096
li a0, 0x12345
li a0, 0x7fffffff
li a0, 0x80000000
li a0, 0xffffffff
li a0, -2048
li a0, -2049
li a0, -0x80000000
li a0, 0xfffff800
"#,
        "rv32i",
    );
}

#[test]
fn li_pseudo_rv64() {
    check_raw(
        r#"
.text
li a0, 0
li a0, 1
li a0, -1
li a0, 2047
li a0, 2048
li a0, 4096
li a0, 0x12345
li a0, 0x7fffffff
li a0, 0x80000000
li a0, 0xffffffff
li a0, 0x100000000
li a0, 0x123456789
li a0, 0x123456789abcdef0
li a0, 0x7fffffffffffffff
li a0, 0x8000000000000000
li a0, 0xffffffffffffffff
li a0, 0xffffffff00000000
li a0, 0xdeadbeefcafebabe
"#,
        "rv64i",
    );
}

#[test]
fn li_additional_constants() {
    check_raw(
        r#"
.text
li t0, 0x7ff
li t0, 0x800
li t0, 0xfff
li t0, 0x1000
li t0, 0x1001
li t0, 0x1fffff
li t0, 0x200000
li t0, 0x7ffff800
li t0, 0x80000001
li t0, 0xfffff800
li t0, 0xdeadbeef
li t0, 0x0000ffffffffffff
"#,
        "rv32i",
    );
    check_raw(
        r#"
.text
li t0, 0x7ff
li t0, 0x800
li t0, 0xfff
li t0, 0x1000
li t0, 0x1001
li t0, 0x1fffff
li t0, 0x200000
li t0, 0x7ffff800
li t0, 0x80000001
li t0, 0xfffff800
li t0, 0xfffffffffffff800
li t0, 0x1000000000000
li t0, 0xdeadbeef
li t0, 0xdeadbeefcafebabe
"#,
        "rv64i",
    );
}

#[test]
fn la_with_constant_expression() {
    check_raw(
        r#"
.text
la a0, 1
la a0, 2048
la a0, 0x12345678
la a0, 0x80000000
"#,
        "rv32i",
    );
    check_raw(
        r#"
.text
la a0, 1
la a0, 2048
la a0, 0x12345678
la a0, 0x7fffffff
"#,
        "rv64i",
    );
}

#[test]
fn mnemonics_and_registers_are_case_insensitive() {
    check_raw(
        r#"
.text
ADD a0, a1, a2
ADDI x10, x11, 1
AMOADD.W.AQRL a0, a1, (a2)
CSRR a0, mstatus
"#,
        "rv32ima_zicsr",
    );
}

#[test]
fn la_call_and_tail() {
    let source = r#"
.text
start:
  la a0, target
  call target
  tail target
  la a1, start
  call start
  tail start
  nop
target:
  nop
"#;
    for base in [0, 0x8000_0000] {
        check_linked(source, "rv32i", base, &[]);
    }
    check_linked(source, "rv64i", 0x8000_0000, &[]);
}

// ---------------------------------------------------------------------------
// Directives, sections, symbols and layout
// ---------------------------------------------------------------------------

#[test]
fn data_directives_align_and_base_addresses() {
    let source = r#"
.text
.global start
start:
  .byte 0, 1, 0xff, -1
  .align 2
  .short 0x1234, -1
  .2byte 0x55aa
  .word start
  .4byte start + 4
  .dword 0x123456789abcdef0
  .quad -2
  .ascii "hi"
  .asciz "x"
  .space 3, 0xaa
  .zero 2
"#;
    check_linked(source, "rv32i", 0x1000, &[]);
    check_linked(source, "rv64i", 0x8000_0000, &[]);
}

#[test]
fn sections_symbols_and_globals() {
    let source = r#"
.text
.global entry
entry:
  nop
.data
.global value
value:
  .word entry
.bss
buffer:
  .space 16
"#;
    let mut cfg = config("rv32i", 0x1000).with_section_base(".data", 0x2000);
    cfg = cfg.with_section_base(".bss", 0x3000);
    let output = assemble(source, &cfg).unwrap();

    assert_eq!(output.text_bytes(), &[0x13, 0x00, 0x00, 0x00]);
    let text = output.sections.iter().find(|s| s.name == ".text").unwrap();
    assert_eq!(text.base_address, 0x1000);
    let data = output.sections.iter().find(|s| s.name == ".data").unwrap();
    assert_eq!(data.base_address, 0x2000);
    assert_eq!(data.data, 0x1000u32.to_le_bytes());
    let bss = output.sections.iter().find(|s| s.name == ".bss").unwrap();
    assert_eq!(bss.base_address, 0x3000);
    assert_eq!(bss.data, vec![0; 16]);

    let entry = output.symbols.iter().find(|s| s.name == "entry").unwrap();
    assert_eq!(entry.offset, 0);
    assert!(entry.global);
    assert_eq!(output.symbol_address("entry"), Some(0x1000));
    let value = output.symbols.iter().find(|s| s.name == "value").unwrap();
    assert_eq!(value.offset, 0);
    assert!(value.global);
    assert_eq!(output.symbol_address("value"), Some(0x2000));
    assert!(output.symbols.iter().any(|s| s.name == "buffer"));
}

#[test]
fn equ_set_and_directive_ignoring() {
    check_raw(
        r#"
.option arch, +m
.equ FOUR, 4
.set EIGHT, FOUR * 2
.type start, @function
.text
.global start
start:
  .word FOUR, EIGHT
  .align 2
  addi a0, a0, FOUR
"#,
        "rv32i",
    );

    // `.syntax` is accepted and ignored (GNU RISC-V as does not know it).
    let output = assemble(
        ".syntax unified\n.text\naddi a0, a1, 1\n",
        &config("rv32i", 0),
    )
    .unwrap();
    assert_eq!(output.text_bytes(), [0x13, 0x85, 0x15, 0x00]);
}

// ---------------------------------------------------------------------------
// Gating, ranges and alignment errors
// ---------------------------------------------------------------------------

#[test]
fn extension_gating_errors() {
    check_error(".text\nmul a0, a1, a2\n", "rv32i", "M");
    check_error(".text\namoadd.w a0, a1, (a2)\n", "rv32im", "A");
    check_error(".text\ncsrr a0, mstatus\n", "rv32i", "Zicsr");
    check_error(".text\nfence.i\n", "rv32i", "Zifencei");
    check_error(".text\naddw a0, a1, a2\n", "rv32i", "RV64");
    check_error(".text\nld a0, 0(a1)\n", "rv32i", "RV64");
    check_error(".text\namoadd.d a0, a1, (a2)\n", "rv32ima", "RV64");
    check_error(".text\nsd a0, 0(a1)\n", "rv32ima", "RV64");
}

#[test]
fn immediate_range_and_alignment_errors() {
    check_error(".text\naddi a0, a1, 2048\n", "rv32i", "signed 12-bit");
    check_error(".text\naddi a0, a1, -2049\n", "rv32i", "signed 12-bit");
    check_error(".text\nlw a0, 2048(a1)\n", "rv32i", "signed 12-bit");
    check_error(".text\nslli a0, a1, 32\n", "rv32i", "shift amount");
    check_error(".text\nslli a0, a1, 64\n", "rv64i", "shift amount");
    check_error(".text\nlui a0, 0x100000\n", "rv32i", "1048575");
    check_error(
        ".text\n.byte 0\naddi a0, a1, 0\n",
        "rv32i",
        "not 4-byte aligned",
    );
    check_error(
        ".text\nstart:\n  beq a0, a1, target\n  nop\n  .byte 0, 0\ntarget:\n",
        "rv32i",
        "not 4-byte aligned",
    );
}

#[test]
fn branch_and_jump_range_errors() {
    check_error(
        ".text\nstart:\n  beq a0, a1, end\n  .space 5000\nend:\n  nop\n",
        "rv32i",
        "branch target out of range",
    );
    check_error(
        ".text\nstart:\n  jal ra, end\n  .space 1100000\nend:\n  nop\n",
        "rv32i",
        "jal` target out of range",
    );
}

#[test]
fn address_overflow_is_rejected() {
    let mut cfg = config("rv64i", u64::MAX - 3);
    let error = assemble(".text\nnop\n", &cfg).unwrap_err();
    assert!(error.message.contains("overflows u64"), "{error}");
    cfg = config("rv32i", 0xffff_fffc);
    let output = assemble(".text\nnop\n", &cfg).unwrap();
    assert_eq!(output.text_bytes().len(), 4);
    let error = assemble(".text\nnop\nnop\n", &cfg).unwrap_err();
    assert!(error.message.contains("RV32 address space"), "{error}");
}

#[test]
fn pcrel_lo_direct_target_is_accepted() {
    if skipped_without_gnu_tools() {
        return;
    }
    // GNU requires the anchor label form, but accepting the target itself is
    // useful for hand-written code.  Compare against the anchor form so the
    // emitted bytes stay identical.
    let direct = r#"
.text
  auipc a0, %pcrel_hi(target)
  addi a0, a0, %pcrel_lo(target)
  nop
  nop
target:
  nop
"#;
    let anchored = r#"
.text
1:
  auipc a0, %pcrel_hi(target)
  addi a0, a0, %pcrel_lo(1b)
  nop
  nop
target:
  nop
"#;
    let expected = gnu_bytes(anchored, "rv32i", Some(0x8000_0000), &[]);
    let output = assemble(direct, &config("rv32i", 0x8000_0000)).unwrap();
    assert_eq!(output.text_bytes(), expected);
}

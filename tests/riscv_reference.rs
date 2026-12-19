//! Differential tests for the RISC-V backend against LLVM's integrated
//! assembler; see `common` for how the reference bytes are produced.

mod common;

use any_assembler::{AsmConfig, RiscVTarget, Xlen, assemble};
use common::{LlvmTarget, llvm_bytes, remap_text_section};

fn target(march: &str) -> RiscVTarget {
    RiscVTarget::from_march(march).unwrap_or_else(|e| panic!("bad march {march}: {e}"))
}

fn config(march: &str, base: u64) -> AsmConfig {
    AsmConfig::riscv(target(march)).with_base_address(base)
}

fn llvm_target(march: &str) -> LlvmTarget {
    let rv64 = march.starts_with("rv64");
    LlvmTarget {
        rust_target: if rv64 {
            "riscv64imac-unknown-none-elf"
        } else {
            "riscv32imac-unknown-none-elf"
        },
        target_cpu: None,
        emulation: if rv64 { "elf64lriscv" } else { "elf32lriscv" },
        rustc_text_base: 0x10_0000,
    }
}

/// The reference target is always an IMAC one, so the snippet sets the
/// compression state the target under test implies; like this assembler,
/// LLVM then compresses whatever it can.
fn llvm_asm_source(source: &str, c_enabled: bool) -> String {
    let option = if c_enabled { "rvc" } else { "norvc" };
    format!(".option {option}\n{}", remap_text_section(source))
}

/// LLVM's bytes for `source`, with `.text` linked at `base`.
fn reference_bytes(source: &str, march: &str, base: u64, section_bases: &[(&str, u64)]) -> Vec<u8> {
    let c_enabled = target(march)
        .extensions
        .contains(any_assembler::Extensions::C);
    llvm_bytes(
        &llvm_asm_source(source, c_enabled),
        &llvm_target(march),
        base,
        section_bases,
    )
}

/// Compare against LLVM with `.text` at address 0.
///
/// The reference is always linked: whether LLVM resolves a fixup at assembly
/// time or leaves a relocation for the linker varies between LLVM versions,
/// so the bytes of an unlinked object are not a stable reference.
fn check_raw(source: &str, march: &str) {
    check_linked(source, march, 0, &[]);
}

fn check_linked(source: &str, march: &str, base: u64, section_bases: &[(&str, u64)]) {
    let expected = reference_bytes(source, march, base, section_bases);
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
        "rv32i",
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
csrwi mstatus, 3
csrsi mstatus, 3
csrci mstatus, 3
"#,
        "rv32ima",
    );
}

#[test]
fn system_instructions_and_unimp() {
    check_raw(
        r#"
.text
fence.tso
mret
sret
wfi
unimp
"#,
        "rv32i",
    );
    check_raw(
        r#"
.text
sext.w a0, a1
negw a0, a1
"#,
        "rv64i",
    );

    let output = assemble(".text\nunimp\n", &config("rv32ic", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x00, 0x00]);
}

#[test]
fn pseudo_branches_and_lla() {
    check_linked(
        r#"
.text
start:
  bgt a0, a1, end
  ble a0, a1, end
  bgtu a0, a1, end
  bleu a0, a1, end
  sgt a0, a1, a2
  sgtu a0, a1, a2
  lla a0, end
end:
  add a0, a1, a2
"#,
        "rv32i",
        0,
        &[],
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

fn emulate_li(value: &str, march: &str) -> u64 {
    let source = format!(".text\nli a0, {value}\n");
    let output = assemble(&source, &config(march, 0)).unwrap();
    let bytes = output.text_bytes();
    assert_eq!(bytes.len() % 4, 0, "li must expand to 32-bit words");
    let mask = if target(march).xlen == Xlen::X32 {
        u32::MAX as u64
    } else {
        u64::MAX
    };
    let mut reg = 0u64;
    for chunk in bytes.chunks(4) {
        let word = u32::from_le_bytes(chunk.try_into().unwrap());
        let opcode = word & 0x7f;
        let funct3 = (word >> 12) & 7;
        let imm12 = (((word >> 20) & 0xfff) as i32) << 20 >> 20;
        match opcode {
            0x37 => {
                let upper = ((word >> 12) & 0xfffff) << 12;
                reg = (upper as i32 as i64) as u64;
            }
            0x13 if funct3 == 0 => reg = reg.wrapping_add(imm12 as i64 as u64),
            0x1b if funct3 == 0 => {
                let word = (reg as u32).wrapping_add(imm12 as u32);
                reg = word as i32 as i64 as u64;
            }
            0x13 if funct3 == 1 => {
                let shift = (word >> 20) & 0x3f;
                reg = reg.wrapping_shl(shift);
            }
            0x13 if funct3 == 5 && word >> 26 == 0 => {
                let shift = (word >> 20) & 0x3f;
                reg = (reg & mask).wrapping_shr(shift);
            }
            0x13 if funct3 == 4 => reg ^= imm12 as i64 as u64,
            _ => panic!("unexpected instruction in li sequence: {word:#010x}"),
        }
        reg &= mask;
    }
    reg
}

#[test]
fn li_loads_correct_values() {
    for value in [
        "0",
        "1",
        "-1",
        "2047",
        "2048",
        "4095",
        "4096",
        "0x12345",
        "0x7fffffff",
        "0x80000000",
        "0xffffffff",
        "-2048",
        "-2049",
        "-0x80000000",
        "0xfffff800",
        "0xdeadbeef",
    ] {
        let expected = value.parse::<i128>().unwrap_or_else(|_| {
            let (negative, digits) = value
                .strip_prefix('-')
                .map_or((false, value), |digits| (true, digits));
            let parsed =
                i128::from_str_radix(digits.strip_prefix("0x").unwrap_or(digits), 16).unwrap();
            if negative { -parsed } else { parsed }
        });
        assert_eq!(
            emulate_li(value, "rv32i"),
            (expected as u64) & u32::MAX as u64,
            "RV32 li {value}"
        );
    }
    for value in [
        "0",
        "1",
        "-1",
        "0x12345678",
        "0x100000000",
        "0x123456789",
        "0x123456789abcdef0",
        "0x7fffffffffffffff",
        "0x8000000000000000",
        "0xffffffffffffffff",
        "0xffffffff00000000",
        "0xdeadbeefcafebabe",
    ] {
        let expected = u64::from_str_radix(value.strip_prefix("0x").unwrap_or(value), 16)
            .unwrap_or_else(|_| value.parse::<i64>().unwrap() as u64);
        assert_eq!(emulate_li(value, "rv64i"), expected, "RV64 li {value}");
    }
}

#[test]
fn li_sequences_match_llvm() {
    // LLVM's RISCVMatInt sequences, including the shifted, SRLI and XORI
    // forms it picks for RV64 constants.
    let values = [
        "0",
        "1",
        "-1",
        "2047",
        "2048",
        "-2048",
        "-2049",
        "4095",
        "4096",
        "0x12345",
        "0x7ff",
        "0x800",
        "0x17ff",
        "0xfff",
        "0x7ffff800",
        "0x7fffffff",
        "0x80000000",
        "0xffffffff",
        "-0x80000000",
        "0xdeadbeef",
    ];
    let wide = [
        "0x100000000",
        "0xfffffffff",
        "0x7fffffffffffffff",
        "0x8000000000000000",
        "0xffffffffffffffff",
        "0x00ff00ff00ff00ff",
        "0x123456789abcdef0",
        "0x1000000000000800",
        "0xa7004b001f000000",
        "0xffffffff80000000",
        "0x00000000ffffffff",
        "0x0000ffffffffffff",
        "0xfffffffffffff800",
        "0x8000000000000001",
        "0x000000ff00000000",
        "0x0123000000000456",
    ];
    let mut rv32 = String::from(".text\n");
    let mut rv64 = String::from(".text\n");
    for value in values {
        rv32.push_str(&format!("li a0, {value}\nla a1, {value}\n"));
        rv64.push_str(&format!("li a0, {value}\nlla a1, {value}\n"));
    }
    for value in wide {
        rv64.push_str(&format!("li a0, {value}\nla t3, {value}\n"));
    }
    check_raw(&rv32, "rv32i");
    check_raw(&rv64, "rv64i");
}

#[test]
fn la_with_constant_expression() {
    check_raw(
        ".text\nla a0, 1\nla a0, 2048\nla a0, 0x12345678\nla a0, 0x80000000\n",
        "rv32i",
    );
}

#[test]
fn compressed_rv32_encodings() {
    check_raw(
        r#"
.text
c.addi4spn a0, sp, 8
c.lw a0, 4(a1)
c.sw a0, 4(a1)
c.addi a0, -1
c.li a0, -1
c.addi16sp sp, -32
c.lui a0, 1
c.lui a0, 0xfffff
c.srli a0, 1
c.srai a1, 31
c.andi a2, -3
c.sub a0, a1
c.xor a0, a1
c.or a0, a1
c.and a0, a1
c.slli a0, 3
c.lwsp ra, 12(sp)
c.jr ra
c.mv a0, a1
c.ebreak
c.jalr a0
c.add a0, a1
c.swsp ra, 12(sp)
c.nop
c.unimp
"#,
        "rv32ic",
    );
}

#[test]
fn compressed_rv64_encodings() {
    check_raw(
        r#"
.text
c.addi4spn a0, sp, 8
c.lw a0, 4(a1)
c.sw a0, 4(a1)
c.ld a0, 8(a1)
c.sd a0, 8(a1)
c.addi a0, -1
c.li a0, -1
c.addi16sp sp, -32
c.addiw a0, -1
c.addiw a0, 31
c.lui a0, 1
c.srli a0, 1
c.srai a1, 31
c.andi a2, -3
c.sub a0, a1
c.xor a0, a1
c.or a0, a1
c.and a0, a1
c.subw a0, a1
c.addw a0, a1
c.slli a0, 63
c.slli64 a0
c.srli64 a0
c.srai64 a0
c.lwsp ra, 12(sp)
c.ldsp ra, 24(sp)
c.jr ra
c.mv a0, a1
c.ebreak
c.jalr a0
c.add a0, a1
c.swsp ra, 12(sp)
c.sdsp ra, 24(sp)
c.nop
c.unimp
"#,
        "rv64ic",
    );
}

#[test]
fn compressed_load_store_offsets() {
    check_raw(
        r#"
.text
c.lw a0, 0(a1)
c.lw a0, 4(a1)
c.lw a0, 8(a1)
c.lw a0, 32(a1)
c.lw a0, 64(a1)
c.lw a0, 124(a1)
c.sw a0, 0(a1)
c.sw a0, 4(a1)
c.sw a0, 32(a1)
c.sw a0, 64(a1)
c.sw a0, 124(a1)
c.addi4spn a0, sp, 4
c.addi4spn a0, sp, 8
c.addi4spn a0, sp, 32
c.addi4spn a0, sp, 64
c.addi4spn a0, sp, 128
c.addi4spn a0, sp, 512
c.addi4spn a0, sp, 1020
c.addi16sp sp, -512
c.addi16sp sp, -32
c.addi16sp sp, 16
c.addi16sp sp, 496
c.lwsp ra, 0(sp)
c.lwsp ra, 4(sp)
c.lwsp ra, 32(sp)
c.lwsp ra, 64(sp)
c.lwsp ra, 128(sp)
c.lwsp ra, 252(sp)
c.swsp ra, 0(sp)
c.swsp ra, 4(sp)
c.swsp ra, 32(sp)
c.swsp ra, 64(sp)
c.swsp ra, 128(sp)
c.swsp ra, 252(sp)
c.li a0, -32
c.li a0, 31
c.andi a2, -32
c.andi a2, 31
c.addi a0, -32
c.addi a0, 31
"#,
        "rv32ic",
    );
    check_raw(
        r#"
.text
c.ld a0, 0(a1)
c.ld a0, 8(a1)
c.ld a0, 16(a1)
c.ld a0, 64(a1)
c.ld a0, 128(a1)
c.ld a0, 248(a1)
c.sd a0, 0(a1)
c.sd a0, 8(a1)
c.sd a0, 64(a1)
c.sd a0, 128(a1)
c.sd a0, 248(a1)
c.ldsp ra, 0(sp)
c.ldsp ra, 8(sp)
c.ldsp ra, 24(sp)
c.ldsp ra, 64(sp)
c.ldsp ra, 128(sp)
c.ldsp ra, 256(sp)
c.ldsp ra, 504(sp)
c.sdsp ra, 0(sp)
c.sdsp ra, 8(sp)
c.sdsp ra, 24(sp)
c.sdsp ra, 64(sp)
c.sdsp ra, 128(sp)
c.sdsp ra, 256(sp)
c.sdsp ra, 504(sp)
c.srli a0, 1
c.srli a0, 31
c.srli a0, 63
c.srai a1, 1
c.srai a1, 31
c.srai a1, 63
c.slli a0, 1
c.slli a0, 31
c.slli a0, 63
"#,
        "rv64ic",
    );
}

#[test]
fn compressed_branches_and_mixed_layout() {
    let rv32 = r#"
.text
start:
  c.nop
  c.j start
  c.jal start
  c.beqz a0, start
  c.bnez a1, start
  c.nop
"#;
    check_linked(rv32, "rv32ic", 0, &[]);
    check_linked(rv32, "rv32ic", 0x8000_0000, &[]);

    let rv64 = r#"
.text
start:
  c.nop
  c.j start
  c.beqz a0, start
  c.bnez a1, start
  c.nop
"#;
    check_linked(rv64, "rv64ic", 0x8000_0000, &[]);

    let mixed = r#"
.text
  c.nop
  add a0, a1, a2
  c.addi a0, 1
start:
  c.j start
  c.beqz a0, start
  c.bnez a1, start
  add a0, a1, a2
  c.nop
"#;
    check_linked(mixed, "rv32ic", 0, &[]);
    check_linked(mixed, "rv32ic", 0x8000_0000, &[]);
    let output = assemble(mixed, &config("rv32ic", 0)).unwrap();
    let start = output
        .symbols
        .iter()
        .find(|symbol| symbol.name == "start")
        .unwrap();
    assert_eq!(start.offset, 8);
    assert_eq!(output.text_bytes().len(), 20);
}

/// Build one section containing every legal CJ-format offset.  Each block is
/// laid out so the jump's displacement is exactly `delta`; the returned list
/// maps `delta` to the byte offset of the jump instruction.
fn cj_offset_sweep(mnemonic: &str) -> (String, Vec<(i32, usize)>) {
    let mut source = String::from(".text\n");
    let mut starts = Vec::new();
    let mut pc = 0usize;

    for delta in (-2048..=2046).step_by(2) {
        if delta == 0 {
            starts.push((delta, pc));
            source.push_str(&format!("1: {mnemonic} 1b\n"));
            pc += 2;
        } else if delta > 0 {
            starts.push((delta, pc));
            source.push_str(&format!("{mnemonic} 1f\n"));
            let padding = delta as usize - 2;
            if padding > 0 {
                source.push_str(&format!(".space {padding}\n"));
            }
            // The target label is exactly `delta` bytes after the jump.
            source.push_str("1:\n");
            source.push_str("c.nop\n");
            pc += delta as usize;
        } else {
            let padding = (-delta) as usize;
            // The label is at the block start; the jump sits `padding`
            // bytes later, giving a negative displacement of `delta`.
            source.push_str("1:\n");
            source.push_str(&format!(".space {padding}\n"));
            starts.push((delta, pc + padding));
            source.push_str(&format!("{mnemonic} 1b\n"));
            pc += padding + 2;
        }
    }

    (source, starts)
}

fn check_cj_offset_sweep(mnemonic: &str, march: &str) {
    let (source, starts) = cj_offset_sweep(mnemonic);
    let base = 0x8000_0000;
    let expected = reference_bytes(&source, march, base, &[]);
    let output = assemble(&source, &config(march, base)).unwrap();
    assert_eq!(
        output.text_bytes().len(),
        expected.len(),
        "layout mismatch for {mnemonic} on {march}"
    );
    for (delta, offset) in starts {
        let actual = &output.text_bytes()[offset..offset + 2];
        let reference = &expected[offset..offset + 2];
        assert_eq!(
            actual, reference,
            "{mnemonic} displacement {delta} on {march} (byte offset {offset})"
        );
    }
}

#[test]
fn compressed_jump_offsets_match_llvm() {
    check_cj_offset_sweep("c.j", "rv32ic");
    check_cj_offset_sweep("c.j", "rv64ic");
    check_cj_offset_sweep("c.jal", "rv32ic");
}

#[test]
fn compressed_instruction_errors() {
    check_error(".text\nc.lw a0, 256(a1)\n", "rv32ic", "out of range");
    check_error(".text\nc.lw a0, 2(a1)\n", "rv32ic", "out of range");
    check_error(".text\nc.lwsp ra, 256(sp)\n", "rv32ic", "out of range");
    check_error(".text\nc.ldsp ra, 512(sp)\n", "rv64ic", "out of range");
    check_error(".text\nc.ld a0, 256(a1)\n", "rv64ic", "out of range");
    check_error(".text\nc.addi4spn a0, sp, 1024\n", "rv32ic", "out of range");
    check_error(".text\nc.li a0, 32\n", "rv32ic", "out of range");
    check_error(".text\nc.j 1\n", "rv32ic", "2-byte aligned");
    check_error(".text\nc.ld a0, 8(a1)\n", "rv32ic", "RV64");
    check_error(".text\nc.addiw a0, 1\n", "rv32ic", "RV64");
    check_error(".text\nc.subw a0, a1\n", "rv32ic", "RV64");
    check_error(".text\nc.jal start\nstart:\n", "rv64ic", "RV32");
    check_error(".text\nc.lui a0, 0\n", "rv32ic", "out of range");
    check_error(".text\nc.addi4spn a0, sp, 0\n", "rv32ic", "out of range");
    check_error(".text\nc.addi16sp sp, 0\n", "rv32ic", "non-zero");
    check_error(".text\nc.beqz a6, start\nstart:\n", "rv32ic", "x8..x15");
    check_error(".text\nc.nop a0\n", "rv32ic", "operand");
    check_error(".text\nc.foo\n", "rv32ic", "unknown RISC-V instruction");
    let output = assemble(".text\n.option rvc\nc.nop\n", &config("rv32i", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x01, 0x00]);
    let output = assemble(".text\n.option arch, +c\nc.nop\n", &config("rv32i", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x01, 0x00]);
    assemble(".text\n.option rvc\nc.nop\n", &config("rv32ic", 0)).unwrap();
    assemble(".text\n.option arch, +c\nc.nop\n", &config("rv32ic", 0)).unwrap();
}

#[test]
fn code_alignment_padding_does_not_pad_text_end() {
    let output = assemble(".text\n.byte 1\n.align 3\nnop\n", &config("rv32i", 0)).unwrap();
    assert_eq!(
        output.text_bytes(),
        [
            0x01, 0x00, 0x01, 0x00, 0x13, 0x00, 0x00, 0x00, 0x13, 0x00, 0x00, 0x00
        ]
    );

    for march in ["rv32i", "rv32ic"] {
        let output = assemble(".text\n.byte 1\n", &config(march, 0)).unwrap();
        assert_eq!(
            output.text_bytes(),
            [0x01],
            "end of .text must not be padded for {march}"
        );
    }

    let output = assemble(".text\n.byte 1\n.align 3\nc.nop\n", &config("rv32ic", 0)).unwrap();
    assert_eq!(
        output.text_bytes(),
        [0x01, 0x00, 0x01, 0x00, 0x13, 0x00, 0x00, 0x00, 0x01, 0x00]
    );
}

#[test]
fn current_location_expression() {
    check_linked(
        ".text\nstart:\n  .word .\n  .word . + 4\n  c.j .\n",
        "rv32ic",
        0x1000,
        &[],
    );
    check_raw(".text\nc.j .\n", "rv32ic");
}

#[test]
fn current_location_in_immediates_and_relocations() {
    // `%hi` uses the address of its own instruction; `%lo` likewise.  With one
    // preceding nop the low half of the `addi` is 8, not 0.
    check_linked(
        ".text\nnop\nlui a0, %hi(.)\naddi a0, a0, %lo(.)\n",
        "rv32i",
        0,
        &[],
    );
    check_linked(
        ".text\nnop\nlui a0, %hi(.)\naddi a0, a0, %lo(.)\n",
        "rv32i",
        0x8000_0000,
        &[],
    );

    // `li` uses the instruction address; `la` and `lla` must use a PC-relative
    // auipc/addi sequence, not collapse `.` to an absolute `addi` with pc 0.
    // LLVM rejects a bare `.` in `li`, so this checks our documented
    // evaluate-everywhere behavior rather than diffing against LLVM.
    let output = assemble(
        ".text\nli a0, .\nla a1, .\nlla a2, . + 4\n",
        &config("rv64i", 0x8000_0000),
    )
    .unwrap();
    assert_eq!(
        output.text_bytes(),
        [
            0x13, 0x05, 0x10, 0x00, 0x13, 0x15, 0xf5, 0x01, 0x97, 0x05, 0x00, 0x00, 0x93, 0x85,
            0x05, 0x00, 0x17, 0x06, 0x00, 0x00, 0x13, 0x06, 0x46, 0x00,
        ]
    );
}

#[test]
fn current_location_in_equ_and_set_is_bound_at_definition() {
    check_linked(".text\nnop\n.equ y, .\nnop\nj y\n", "rv32i", 0, &[]);
    check_linked(
        ".text\nnop\n.set y, . + 8\n.word y, y\n",
        "rv32i",
        0x1000,
        &[],
    );
    check_linked(
        ".text\n.equ y, .\nnop\nbeq a0, a1, y\n",
        "rv32i",
        0x1000,
        &[],
    );
    check_linked(".text\nnop\n.equ y, .\nla a0, y\n", "rv32i", 0, &[]);
    check_linked(
        ".text\nnop\n.equ y, .\nla a0, y\n",
        "rv32i",
        0x8000_0000,
        &[],
    );
    check_linked(
        ".text\nnop\n.equ y, .\n.equ z, y + 4\nla a0, z\n",
        "rv32i",
        0,
        &[],
    );
    check_linked(
        ".text\nnop\n.equ y, .\n.equ z, y + 4\nla a0, z\n",
        "rv32i",
        0x8000_0000,
        &[],
    );
    check_linked(
        ".text\nla a0, z\nnop\n.equ y, .\n.equ z, y + 4\n",
        "rv32i",
        0,
        &[],
    );
    check_linked(
        ".text\nla a0, z\nnop\n.equ y, .\n.equ z, y + 4\n",
        "rv32i",
        0x8000_0000,
        &[],
    );
    check_linked(".text\n1:\n.equ y, 1b\n.word y\n", "rv32i", 0, &[]);
}

#[test]
fn equ_set_reassignment_is_order_sensitive() {
    check_linked(
        ".text\nnop\n.set y, .\n.word y\nnop\n.set y, .\n.word y\n",
        "rv32i",
        0,
        &[],
    );
    check_linked(
        ".text\n.set y, 1\n.word y\n.set y, 2\n.word y\n",
        "rv32i",
        0,
        &[],
    );
    check_linked(
        ".text\n.set y, 1\n.word y\n.set y, y + 1\n.word y\n",
        "rv32i",
        0,
        &[],
    );
}

#[test]
fn current_location_and_options_reject_unsupported_forms() {
    for source in [
        ".text\ncall .\n",
        ".text\ntail .\n",
        ".text\n.space . - 4\n",
        ".text\n.balign .\n",
        ".text\n.space 4, .\n",
        ".text\n.byte 1\n.balign 4, .\n",
        ".text\n.byte 1\n.align 2, .\n",
        ".text\n.set y, %pcrel_hi(.)\n",
    ] {
        assert!(
            assemble(source, &config("rv32i", 0)).is_err(),
            "accepted {source:?}"
        );
    }

    let output = assemble(".text\n.option norvc\nunimp\n", &config("rv32imac", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x73, 0x10, 0x00, 0xc0]);

    assert!(assemble(".text\n.option norvc\nc.nop\n", &config("rv32imac", 0)).is_err());
    assert!(assemble(".text\n.option pop\n", &config("rv32imac", 0)).is_err());
    assert!(assemble(".text\n.option arch, rv32i\n", &config("rv32imac", 0)).is_ok());
    assert!(
        assemble(
            ".text\n.option arch, rv32i\nc.nop\n",
            &config("rv32imac", 0)
        )
        .is_err()
    );

    // `-c` leaves Zca enabled, as in LLVM; `c.*` mnemonics stay available.
    assert!(assemble(".text\n.option arch, -c\nc.nop\n", &config("rv32imac", 0)).is_ok());
    assert!(
        assemble(
            ".text\n.option arch, +m, -c\nc.nop\n",
            &config("rv32imac", 0)
        )
        .is_ok()
    );

    let output = assemble(
        ".text\n.option arch, rv32imac\nc.nop\n",
        &config("rv32imac", 0),
    )
    .unwrap();
    assert_eq!(output.text_bytes(), [0x01, 0x00]);

    let output = assemble(".text\n.option arch, +c\nc.nop\n", &config("rv32imac", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x01, 0x00]);

    for option in ["relax", "norelax", "pic", "nopic"] {
        assemble(
            &format!(".text\n.option {option}\nnop\n"),
            &config("rv32i", 0),
        )
        .unwrap();
    }

    check_raw(".text\nc.nop\n.option norvc\nnop\n", "rv32ic");
}

#[test]
fn label_difference_la_matches_llvm_at_high_base() {
    let output = assemble(
        ".text\ny1:\nnop\ny2:\nnop\nla a0, y2 - y1\n",
        &config("rv64i", 0),
    )
    .unwrap();
    assert_eq!(
        output.text_bytes(),
        [
            0x13, 0x00, 0x00, 0x00, 0x13, 0x00, 0x00, 0x00, 0x17, 0x05, 0x00, 0x00, 0x13, 0x05,
            0xc5, 0xff
        ]
    );

    let output = assemble(
        ".text\ny1:\nnop\ny2:\nnop\nla a0, y2 - y1\n",
        &config("rv64i", 0x8000_0000),
    )
    .unwrap();
    assert_eq!(
        output.text_bytes(),
        [
            0x13, 0x00, 0x00, 0x00, 0x13, 0x00, 0x00, 0x00, 0x17, 0x05, 0x00, 0x80, 0x13, 0x05,
            0xc5, 0xff
        ]
    );
}

#[test]
fn rv64_hi_rejects_values_that_do_not_fit_signed_32_bits() {
    for base in [0x7fff_f800, 0x7fff_fffc, 0x8000_0000] {
        let error = assemble(
            ".text\nlabel:\nnop\nlui a0, %hi(label)\n",
            &config("rv64i", base),
        )
        .unwrap_err();
        assert!(error.to_string().contains("%hi"), "{error}");
    }
}

#[test]
fn errors_report_source_columns() {
    let error = assemble(".text\n  addi a0, a1, 9999\n", &config("rv32i", 0)).unwrap_err();
    assert_eq!((error.line, error.column), (2, 3), "{error}");
    assert!(error.to_string().contains("column 3"), "{error}");

    let error = assemble(".text\n  @\n", &config("rv32i", 0)).unwrap_err();
    assert_eq!((error.line, error.column), (2, 3), "{error}");

    let error = assemble(".globl 5\n", &config("rv32i", 0)).unwrap_err();
    assert_eq!((error.line, error.column), (1, 8), "{error}");

    let error = assemble(".text\n.space 0xffffffff\n.space 2\n", &config("rv32i", 0)).unwrap_err();
    assert_eq!((error.line, error.column), (3, 1), "{error}");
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
    check_linked(".text\n.equ f, 4\ncall f\n", "rv64i", 0, &[]);
    check_linked(".text\n.equ f, 4\ncall f\n", "rv64i", 0x8000_0000, &[]);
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
  .balign 4, 0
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

    // `.syntax` is accepted and ignored; ordinary RISC-V assembly does not
    // need the ARM-style unified syntax directive.
    let output = assemble(
        ".syntax unified\n.text\naddi a0, a1, 1\n",
        &config("rv32i", 0),
    )
    .unwrap();
    assert_eq!(output.text_bytes(), [0x13, 0x85, 0x15, 0x00]);

    assemble(
        ".text\n.option arch, +m\nmul a0, a1, a2\n",
        &config("rv32im", 0),
    )
    .unwrap();
}

// ---------------------------------------------------------------------------
// Gating, ranges and alignment errors
// ---------------------------------------------------------------------------

#[test]
fn strict_truncation_errors() {
    check_error(".text\nli a0, -2147483649\n", "rv32i", "out of range");
    check_error(".text\nli a0, 0x100000000\n", "rv32i", "out of range");
    check_error(".text\n.byte 256\n", "rv32i", ".byte");
    check_error(".text\n.byte -129\n", "rv32i", ".byte");
    check_error(".text\n.half 0x10000\n", "rv32i", ".half");
    check_error(".text\n.short -32769\n", "rv32i", ".half");
    check_error(".text\n.word 0x100000000\n", "rv32i", ".word");
    check_error(".text\n.word -2147483649\n", "rv32i", ".word");

    // A symbolic .half must not silently keep the low 16 bits of an absolute
    // address that cannot be represented.
    let error = assemble(".text\nlabel:\n  .half label\n", &config("rv32i", 0x1_0000)).unwrap_err();
    assert!(error.message.contains(".half"), "{error}");

    assemble(
        ".text\n.byte -128, 255\n.half -32768, 65535\n.word -2147483648, 4294967295\n",
        &config("rv32i", 0),
    )
    .unwrap();
    assemble(
        ".text\n.dword -9223372036854775808, 18446744073709551615\n",
        &config("rv32i", 0),
    )
    .unwrap();
}

#[test]
fn sections_require_configured_base_addresses() {
    for section in [".data", ".rodata", ".bss"] {
        let source = format!(".text\nla a0, target\n.word target\n{section}\ntarget:\n.word 1\n");
        let error = assemble(&source, &config("rv32i", 0)).unwrap_err();
        assert!(
            error.message.contains("requires a configured base address"),
            "section {section}: {error}"
        );
    }

    let source = r#"
.text
la a0, table
.word table
.data
table:
  .word 1
"#;
    check_linked(source, "rv32i", 0x1000, &[(".data", 0x2000)]);
    let mut cfg = config("rv32i", 0x1000).with_section_base(".data", 0x2000);
    cfg = cfg.with_section_base(".rodata", 0x3000);
    let output = assemble(
        ".text\nla a0, data_value\n.word ro_value\n.data\ndata_value:\n.word 1\n.rodata\nro_value:\n.word 2\n",
        &cfg,
    )
    .unwrap();
    assert!(!output.text_bytes().is_empty());
}

#[test]
fn expression_nesting_is_capped() {
    let nested = format!(".text\n.word {}1{}\n", "(".repeat(200), ")".repeat(200));
    let error = assemble(&nested, &config("rv32i", 0)).unwrap_err();
    assert!(error.message.contains("nesting exceeds"), "{error}");

    let nested = format!(".text\n.word {}1{}\n", "(".repeat(32), ")".repeat(32));
    assemble(&nested, &config("rv32i", 0)).unwrap();
}

#[test]
fn extension_gating_errors() {
    check_error(".text\nmul a0, a1, a2\n", "rv32i", "M");
    check_error(".text\namoadd.w a0, a1, (a2)\n", "rv32im", "A");
    check_error(".text\nc.nop\n", "rv32i", "C");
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
}

#[test]
fn branch_and_jump_range_errors() {
    // Out-of-range conditional branches are relaxed (see
    // `branches_relax_like_llvm`); `jal` has no longer form.
    check_error(
        ".text\nstart:\n  beq a0, a1, end\n  .space 1100000\nend:\n  nop\n",
        "rv32i",
        "jal` target out of range",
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
    // LLVM/GNU require the anchor label form, but accepting the target itself
    // is useful for hand-written code.  Both forms must emit the same bytes.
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
    let expected = assemble(anchored, &config("rv32i", 0x8000_0000))
        .unwrap()
        .text_bytes()
        .to_vec();
    let output = assemble(direct, &config("rv32i", 0x8000_0000)).unwrap();
    assert_eq!(output.text_bytes(), expected.as_slice());
}

#[test]
fn string_escapes_match_llvm() {
    check_raw(
        r#"
.text
.ascii "\012"
.ascii "\00"
.ascii "\7"
.ascii "\101"
.ascii "\x41a"
.asciz "A\012"
"#,
        "rv32i",
    );
}

#[test]
fn expression_operators_and_wide_arithmetic_match_llvm() {
    check_raw(
        r#"
.text
.quad 2147483648 - 2147483647*(2147483648)*31 / -3 / 3
.quad 1 << 4
.quad 0xffffffffffffffff + 1
.quad 0xffffffffffffffff >> 4
.quad -1 >> 4
.quad 6 % 4
.quad 5 & 3 | 8 ^ 1
.quad ~0
.quad 7 / -2
.quad 2 | 1 + 2
.quad 1 + 1 | 2
.quad 1 << 64
.quad 1 << -1
"#,
        "rv64i",
    );
}

#[test]
fn new_pseudos_symbol_memory_and_fill_match_llvm() {
    check_raw(
        r#"
.text
.option norvc
rdcycle a0
rdtime a0
rdinstret a0
zext.b a0, a1
jump target, t0
call t0, target
jalr (a0)
csrs mstatus, 1
csrc mstatus, 1
csrw mstatus, 1
lw a1, target
sw a0, target, t0
.fill 3, 2, 0x1234
target:
.word 0
"#,
        "rv64i",
    );
}

#[test]
fn rv32_counter_pseudos_and_new_csr_names_match_llvm() {
    check_raw(
        r#"
.text
.option norvc
rdcycleh a0
rdtimeh a0
rdinstreth a0
csrr a1, tselect
csrr a2, tdata1
csrr a3, tdata2
csrr a4, tdata3
csrr a5, dcsr
csrr a6, dpc
csrr a7, dscratch0
csrr s0, dscratch1
csrr s1, mcountinhibit
csrr s2, mhpmcounter3
csrr s3, mhpmevent3
csrr s4, hpmcounter3
csrr s5, hpmcounter3h
csrr s6, mconfigptr
"#,
        "rv32imac",
    );
}

#[test]
fn rv64_la_small_constants_and_hi_constants_match_llvm() {
    check_raw(
        r#"
.text
.option norvc
la a0, 4
la a1, 2047
lui a2, %hi(0x7ffff7ff)
lui a3, %hi(-0x80000000)
lui a4, %hi(0xffffffff80000000)
lui a5, %hi(-1)
"#,
        "rv64i",
    );
    // RV64 `lui` sign-extends, so these values cannot be produced.  Older
    // LLVM truncated them silently; a linker rejects the relocation.
    for value in [
        "0x80000000",
        "0x7fffffff",
        "0x7ffff800",
        "0xffffffff",
        "0x100000000",
    ] {
        check_error(
            &format!(".text\nlui a0, %hi({value})\n"),
            "rv64i",
            "rounds outside signed 32 bits",
        );
    }
    check_raw(
        ".text\nlui a0, %hi(0x80000000)\nlui a1, %hi(0xffffffff)\n",
        "rv32i",
    );
}

#[test]
fn wide_li_and_unknown_arch_extensions_are_rejected() {
    check_error(
        ".text\nli a0, 0x10000000000000001\n",
        "rv64i",
        "does not fit in 64 bits",
    );
    check_error(
        ".text\n.equ huge, 0x10000000000000001\nli a0, huge\n",
        "rv64i",
        "does not fit in 64 bits",
    );
    check_error(
        ".text\n.option arch, +xyz\nnop\n",
        "rv64i",
        "unknown RISC-V extension",
    );
    check_error(
        ".text\n.ascii \"\\777\"\n",
        "rv32i",
        "octal escape out of range",
    );
    check_error(".text\ncsrr a0, ustatus\n", "rv32i", "unknown CSR");
}

#[test]
fn ninth_review_call_and_jump_classify_addresses_and_constants() {
    let source = r#"
.text
.option norvc
nop
.equ y, .
nop
call y
tail y
call t0, y
a:
nop
b:
nop
.equ z, b - a
nop
call z
tail z
call t0, z
jump y, t0
jump z, t0
"#;
    for base in [0, 0x8000_0000] {
        check_linked(source, "rv64i", base, &[]);
        check_linked(source, "rv32i", base, &[]);
    }
}

#[test]
fn ninth_review_jal_and_branches_treat_constants_as_offsets() {
    let source = r#"
.text
.option norvc
nop
jal 8
beq a0, a1, 8
bne a0, a1, -4
"#;
    for base in [0, 0x8000_0000] {
        check_linked(source, "rv64i", base, &[]);
    }
    check_raw(".text\n.option rvc\nc.nop\nc.j 8\nc.beqz a0, 8\n", "rv32ic");
}

#[test]
fn ninth_review_signed_operator_results_and_comparisons() {
    let source = r#"
.text
.option norvc
andi a0, a0, ~7
addi a0, a0, ~0
lw a0, ~3(t0)
.word ~0
.word -1 & -1
.word 1 == 1
.word 1 != 2
.word 1 <> 2
.word 1 < 2
.word 2 > 1
.word 1 <= 1
.word 2 >= 3
.word 1 && 0
.word 1 || 0
.word !0
.word 1 + 2 == 3
.word 1 & 1 == 1
.word 1 < 2 == 1
.word 1 == 1 < 2
.word 1 || 0 && 0
.quad 0xffffffffffffffff >> 4
"#;
    check_raw(source, "rv64i");

    let rv32 = r#"
.text
.option norvc
li a0, ~0
andi a0, a0, ~7
addi a0, a0, ~0
lw a0, ~3(t0)
.word ~0
.word -1 & -1
.word 1 == 1
.word 1 || 0
"#;
    check_raw(rv32, "rv32i");
}

#[test]
fn ninth_review_escapes_pseudos_and_csr_immediates() {
    let rv64 = r#"
.text
.option norvc
zext.h a0, a1
zext.w a0, a1
sext.b a0, a1
sext.h a0, a1
jalr a0, 4
jr (a0)
jr 4(a0)
jr a0, 4
csrrw a0, mstatus, 1
csrrs a0, mstatus, 1
csrrc a0, mstatus, 1
.ascii "\b\f\X41\X4"
.string "a\X41a"
.word '\''
"#;
    check_raw(rv64, "rv64i");

    let rv32 = r#"
.text
.option norvc
zext.h a0, a1
sext.b a0, a1
sext.h a0, a1
jalr a0, 4
jr (a0)
jr 4(a0)
jr a0, 4
csrrw a0, mstatus, 1
csrr a0, mhpmcounter3h
csrr a0, mhpmevent3h
csrr a0, hpmcounter3h
csrr a0, mseccfg
csrr a0, stimecmp
"#;
    check_raw(rv32, "rv32i");
}

#[test]
fn ninth_review_assignments_fill_and_arch_options() {
    let source = r#"
.text
.option norvc
.fill count, 1, 7
count = 4
y = .
nop
la a0, y
"#;
    check_raw(source, "rv64i");
    check_raw(source, "rv32i");

    let output = assemble(".text\n.option arch, +c\nc.nop\n", &config("rv32i", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x01, 0x00]);

    // Zca is the integer subset of C, which is all this backend encodes.
    let output = assemble(".text\n.option arch, +zca\nc.nop\n", &config("rv32i", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x01, 0x00]);
}

#[test]
fn ninth_review_rejects_invalid_forms() {
    check_error(".text\nlw a0, 4\n", "rv64i", "address symbol");
    check_error(".text\nlw a0, %lo(t)\nt:\n", "rv64i", "address symbol");
    check_error(
        ".text\nt:\nnop\ncall t + 4\n",
        "rv64i",
        "target must be a symbol",
    );
    check_error(".text\ncall 4\n", "rv64i", "target must be a symbol");
    check_error(".text\njump 4, t0\n", "rv64i", "target must be a symbol");
    check_error(
        ".text\n.fill 1, 4, label\nlabel:\n",
        "rv64i",
        "absolute value",
    );
    check_error(".text\ncsrr a0, hpmcounter03\n", "rv32i", "unknown CSR");
    check_error(".text\ncsrr a0, mcycleh\n", "rv64i", "unknown CSR");
    check_error(".text\nzext.w a0, a1\n", "rv32i", "RV64");
    check_error(".text\n.ascii \"\\'\"\n", "rv32i", "unsupported escape");
    check_error(
        ".text\n.option arch, rv32i\nnop\n",
        "rv64i",
        "ISA string is RV32",
    );

    let err = assemble(
        ".text\nnop\n.equ y, .\nlui a0, %hi(y)\n",
        &config("rv64i", 0x8000_0000),
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("rounds outside signed 32 bits"),
        "{err}"
    );

    let err = assemble(
        ".text\nnop\nlui a0, %hi(.)\n",
        &config("rv64i", 0x8000_0000),
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("rounds outside signed 32 bits"),
        "{err}"
    );

    // As in LLVM, `-c` leaves Zca enabled, so `unimp` stays compressed;
    // `.option norvc` is what turns compression off.
    let output = assemble(".text\n.option arch, -c\nunimp\n", &config("rv32imac", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x00, 0x00]);
    let output = assemble(".text\n.option norvc\nunimp\n", &config("rv32imac", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x73, 0x10, 0x00, 0xc0]);
}

#[test]
fn ninth_review_followup_classification_regressions() {
    let dot_difference = r#"
.text
.option norvc
nop
.equ z, . - .
call z
nop
a: nop
.equ w, . - a
call w
"#;
    for base in [0, 0x8000_0000] {
        check_linked(dot_difference, "rv64i", base, &[]);
    }

    let reverse_dot_chain = r#"
.text
.option norvc
.equ c, b
.equ b, a
.equ a, d
.equ d, .
nop
la a0, c
lla a1, c
"#;
    check_raw(reverse_dot_chain, "rv64i");
    check_raw(reverse_dot_chain, "rv32i");

    let jump_difference = r#"
.text
.option norvc
nop
a: nop
b: nop
.equ z, b - a
jump z, t0
"#;
    check_linked(jump_difference, "rv64i", 0, &[]);

    let derived_load_and_jump = r#"
.text
.option norvc
nop
a: nop
.equ z, . - a
lw a0, z
sw a0, z, t0
lw a1, z + 4
"#;
    check_linked(derived_load_and_jump, "rv64i", 0, &[]);

    // Kept apart from the symbol loads above: newer LLVM does not fold a
    // label difference that spans one of those pseudo-instructions.
    let derived_jump = r#"
.text
.option norvc
nop
a: nop
nop
b: nop
.equ w, b - a
.equ w2, w + 4
jump w2, t0
"#;
    check_linked(derived_jump, "rv64i", 0, &[]);

    check_error(
        ".text\n.equ f, 4\njump f, t0\n",
        "rv64i",
        "valid jump target",
    );
    check_error(".text\n.equ f, 4\nlw a0, f\n", "rv64i", "address symbol");
}

// ---------------------------------------------------------------------------
// Far calls, comparison precedence, and `.option arch` extension state
// ---------------------------------------------------------------------------

#[test]
fn far_call_and_tail_offsets_match_llvm() {
    // Offsets on both sides of the +-0x800 rounding boundary of the AUIPC
    // high part, plus larger ones that need a multi-bit high part.
    for gap in [
        0x7f4u32, 0x7f8, 0x7fc, 0x800, 0xffc, 0x1000, 0x1804, 0x12340,
    ] {
        let forward = format!(
            ".text\ncall target\ntail target\ncall t0, target\njump target, t1\n\
             .space {gap:#x}\ntarget:\nnop\n"
        );
        let backward = format!(
            ".text\ntarget:\nnop\n.space {gap:#x}\n\
             call target\ntail target\ncall t0, target\njump target, t1\n"
        );
        for march in ["rv32i", "rv64i", "rv32imac"] {
            for base in [0x1_0000, 0x8000_0000] {
                check_linked(&forward, march, base, &[]);
                check_linked(&backward, march, base, &[]);
            }
        }
    }

    // A constant `call` target is an offset from the call itself.
    let output = assemble(".text\n.equ k, 0x12344\ncall k\n", &config("rv32i", 0)).unwrap();
    assert_eq!(
        output.text_bytes(),
        [0x97, 0x20, 0x01, 0x00, 0xe7, 0x80, 0x40, 0x34]
    );
    let output = assemble(
        ".text\ncall far\n.space 0x1000\nfar:\nnop\n",
        &config("rv32i", 0),
    )
    .unwrap();
    assert_eq!(
        &output.text_bytes()[..8],
        [0x97, 0x10, 0x00, 0x00, 0xe7, 0x80, 0x80, 0x00]
    );
}

#[test]
fn call_into_another_section_matches_llvm() {
    let source = r#"
.text
call data_fn
tail data_fn
.section .data
.word 0
data_fn:
.word 0
"#;
    check_linked(source, "rv64i", 0x8000_0000, &[(".data", 0x8012_3000)]);
    check_linked(source, "rv32i", 0x8000_0000, &[(".data", 0x7ffe_d000)]);
}

#[test]
fn comparison_operators_share_one_precedence_level() {
    check_raw(
        r#"
.text
.quad 3 < 2 == 0
.quad 1 == 1 < 5
.quad 2 > 1 != 0 >= -1
.quad 1 + 2 == 3 <= 0
.quad 5 <> 5 == 0 && 1
.quad 0 == 0 > -2 || 0
"#,
        "rv64i",
    );
}

#[test]
fn option_arch_tracks_the_enabled_extensions() {
    // Adding an extension enables its instructions until the matching pop.
    let source = ".text\n.option push\n.option arch, +m\nmul a0, a0, a1\n.option pop\n";
    let output = assemble(source, &config("rv32i", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x33, 0x05, 0xb5, 0x02]);
    check_error(
        &format!("{source}mul a0, a0, a1\n"),
        "rv32i",
        "requires the `M`",
    );

    // Replacing the ISA string disables what it does not name.
    check_error(
        ".text\n.option arch, rv32i\nmul a0, a0, a1\n",
        "rv32im",
        "requires the `M`",
    );
    check_error(
        ".text\n.option arch, rv32i\nc.nop\n",
        "rv32imac",
        "compressed instruction",
    );
    check_error(
        ".text\n.option arch, rv32i\nlr.w a0, (a1)\n",
        "rv32ia",
        "requires the `A`",
    );

    // As in LLVM, removing an extension keeps the subsets it implied.
    let output = assemble(
        ".text\n.option arch, -m, -a, -c\nmul a0, a0, a1\nlr.w a0, (a1)\n\
         amoadd.w a0, a2, (a1)\nc.nop\n",
        &config("rv32imac", 0),
    )
    .unwrap();
    assert_eq!(
        output.text_bytes(),
        [
            0x33, 0x05, 0xb5, 0x02, 0x2f, 0xa5, 0x05, 0x10, 0x2f, 0xa5, 0xc5, 0x00, 0x01, 0x00
        ]
    );
    check_error(
        ".text\n.option arch, -m\ndiv a0, a0, a1\n",
        "rv32im",
        "requires the `M`",
    );
    // ...and a subset cannot be removed while its superset is enabled.
    for (march, subset) in [("rv32im", "zmmul"), ("rv32ic", "zca"), ("rv32ia", "zaamo")] {
        check_error(
            &format!(".text\n.option arch, -{subset}\nnop\n"),
            march,
            "cannot disable a subset",
        );
    }

    // Zmmul provides multiplication but not division; Zalrsc and Zaamo
    // split the A extension the same way.
    let output = assemble(
        ".text\n.option arch, +zmmul\nmul a0, a0, a1\n",
        &config("rv32i", 0),
    )
    .unwrap();
    assert_eq!(output.text_bytes(), [0x33, 0x05, 0xb5, 0x02]);
    check_error(
        ".text\n.option arch, +zmmul\ndiv a0, a0, a1\n",
        "rv32i",
        "requires the `M`",
    );
    check_error(
        ".text\n.option arch, +zalrsc\namoadd.w a0, a2, (a1)\n",
        "rv32i",
        "`Zaamo`",
    );
    check_error(
        ".text\n.option arch, +zaamo\nlr.w a0, (a1)\n",
        "rv32i",
        "`Zalrsc`",
    );

    // `.option rvc` state survives push/pop alongside the other extensions.
    let output = assemble(
        ".text\n.option push\n.option norvc\nunimp\n.option pop\nunimp\n",
        &config("rv32imac", 0),
    )
    .unwrap();
    assert_eq!(output.text_bytes(), [0x73, 0x10, 0x00, 0xc0, 0x00, 0x00]);
}

#[test]
fn fill_value_accepts_label_differences() {
    check_raw(
        r#"
.text
.option norvc
a:
nop
nop
b:
.fill 2, 4, b - a
.fill 1, 2, (b - a) * 3
"#,
        "rv32i",
    );
}

#[test]
fn sfence_vma_and_rv32_high_half_csrs_match_llvm() {
    check_raw(
        r#"
.text
sfence.vma
sfence.vma a0
sfence.vma a0, a1
sfence.vma zero, a1
csrr a0, mseccfgh
csrr a0, stimecmph
csrr a1, pmpcfg1
csrr a1, pmpcfg15
csrr a2, henvcfgh
csrr a2, mstateen0h
csrr a2, vstimecmph
"#,
        "rv32i",
    );
    check_raw(
        r#"
.text
dret
csrr a2, hstatus
csrr a2, scountovf
csrr a2, sstateen0
csrr a2, mstateen0
csrr a2, scontext
csrr a2, mnscratch
csrr a2, vstimecmp
"#,
        "rv64i",
    );
    check_raw(".text\ncsrr a1, pmpcfg0\ncsrr a1, pmpcfg14\n", "rv64i");
    // `pause` needs Zihintpause in LLVM, which not every reference target has.
    let output = assemble(".text\npause\n", &config("rv64i", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x0f, 0x00, 0x00, 0x01]);
    for name in ["mseccfgh", "stimecmph", "pmpcfg1", "pmpcfg15"] {
        check_error(&format!(".text\ncsrr a0, {name}\n"), "rv64i", "unknown CSR");
    }
}

#[test]
fn branches_relax_like_llvm() {
    for source in [
        ".text\nbeq a0, a1, 1f\n.space 4088\n1: nop\n",
        ".text\nbeq a0, a1, 1f\n.space 4092\n1: nop\n",
        ".text\nbne a0, a1, 1f\n.space 0x10000\n1: nop\n",
        ".text\n1: nop\n.space 4092\nbne a0, a1, 1b\n",
        ".text\n1: nop\n.space 4096\nbeq a0, a1, 1b\n",
        ".text\nblt a0, a1, 1f\nbge a0, a1, 1f\nbltu a0, a1, 1f\nbgeu a0, a1, 1f\n.space 0x1000\n1: nop\n",
        ".text\nbeqz a0, 1f\nbnez a0, 1f\nblez a0, 1f\nbgez a0, 1f\nbltz a0, 1f\nbgtz a0, 1f\n.space 0x1000\n1: nop\n",
        ".text\nbgt a0, a1, 1f\nble a0, a1, 1f\nbgtu a0, a1, 1f\nbleu a0, a1, 1f\n.space 0x1000\n1: nop\n",
        // Relaxing one branch can push another out of range.
        ".text\nbeq a0, a1, 1f\nbeq a0, a1, 1f\n.space 4084\n1: nop\n",
    ] {
        check_raw(source, "rv32i");
        check_linked(source, "rv64i", 0x8000_0000, &[]);
    }
    for source in [
        ".text\nc.beqz a0, 1f\n.space 252\n1: c.nop\n",
        ".text\nc.beqz a0, 1f\n.space 254\n1: c.nop\n",
        ".text\nc.bnez a0, 1f\n.space 0x1000\n1: c.nop\n",
        ".text\nc.j 1f\n.space 2046\n1: c.nop\n",
        ".text\nc.j 1f\n.space 2048\n1: c.nop\n",
        ".text\nc.jal 1f\n.space 2048\n1: c.nop\n",
        ".text\n1: c.nop\n.space 2048\nc.j 1b\nc.beqz a0, 1b\n",
    ] {
        check_raw(source, "rv32ic");
    }
}

#[test]
fn llvm_lexical_conventions() {
    check_raw(
        ".text\nli a0, 010\nli a1, 0777\nli a2, '\\n'\nli a3, '\\0'\nli a4, '\\e'\nli a5, '\\''\n\
         li a6, 1 ! 2\nli a7, (1 ! 0) & 0xff\n",
        "rv64i",
    );
    check_error(".text\nli a0, 08\n", "rv32i", "invalid numeric literal");
    check_error(".text\nli a0, '\\x41'\n", "rv32i", "exactly one character");
    check_raw(
        ".text\n.option arch, rv32i2p1_m2p0\nmul a0, a0, a1\n",
        "rv32i",
    );
}

#[test]
fn ordinary_instructions_are_compressed_like_llvm() {
    let common = r#"
.text
addi sp, sp, 16
addi sp, sp, 32
addi sp, sp, 0
addi a0, a0, 0
addi a0, zero, 0
addi zero, zero, 0
addi a0, a1, 0
addi s0, sp, 4
add a0, a0, a1
add a0, a1, a0
add a0, zero, a1
add a0, a0, zero
and a0, a1, a0
or a0, a0, a1
xor a0, a1, a0
sub a0, a1, a0
sub a0, a0, a1
lui a0, 1
lui a0, 0
lui sp, 1
lui a0, 0xfffff
slli a0, a0, 0
slli a0, a0, 3
srli a0, a0, 3
srai s1, s1, 1
andi a0, a0, -1
andi a0, a0, 0
lw a0, 4(a1)
lw a0, 4(sp)
lw zero, 4(sp)
lw a0, 128(a1)
sw a0, 0(a1)
sw a0, 252(sp)
jalr zero, 0(a0)
jalr ra, 0(a0)
jalr ra, 4(a0)
ebreak
ecall
li a0, 5
li a0, 0x12345
li a0, -1
mv a0, a1
not a0, a1
nop
ret
unimp
.equ K, 5
addi a0, a0, K
addi a0, a0, %lo(K)
lui a0, %hi(K)
1:
beqz a0, 1b
bnez s1, 1b
beq zero, s1, 1b
bne a0, zero, 1b
beqz a6, 1b
j 1b
"#;
    check_raw(common, "rv32imac");
    check_raw(&format!("{common}jal 1b\n"), "rv32imac");
    check_raw(
        &format!(
            "{common}addiw a0, a0, 0\naddiw a0, zero, 1\naddw a0, a1, a0\nsubw a0, a0, a1\n\
             ld a0, 8(a1)\nld a0, 8(sp)\nsd a0, 8(sp)\nslli a0, a0, 40\nli a0, 0x123456789\n\
             sext.w a0, a0\nnegw a0, a0\njal 1b\n"
        ),
        "rv64imac",
    );
    // Branches start compressed and relax as targets move out of range.
    check_raw(
        ".text\nbeqz a0, 1f\nj 1f\n.space 252\n1: nop\nbeqz a0, 2f\n.space 0x1000\n2: nop\n",
        "rv32imac",
    );
}

#[test]
fn compression_can_be_turned_off() {
    // `.option norvc` (or a target without C) keeps every instruction
    // 32 bits wide; `.option push`/`pop` scopes it.
    let source = ".text\naddi a0, a0, 1\n.option push\n.option norvc\naddi a0, a0, 1\n\
                  .option pop\naddi a0, a0, 1\n";
    let output = assemble(source, &config("rv32imac", 0)).unwrap();
    assert_eq!(
        output.text_bytes(),
        [0x05, 0x05, 0x13, 0x05, 0x15, 0x00, 0x05, 0x05]
    );
    let output = assemble(".text\naddi a0, a0, 1\n", &config("rv32ima", 0)).unwrap();
    assert_eq!(output.text_bytes(), [0x13, 0x05, 0x15, 0x00]);
    check_raw(source, "rv32imac");
}

#[test]
fn compressed_register_operands_are_checked() {
    check_error(".text\nc.lw ra, 4(a1)\n", "rv32imac", "x8..x15");
    check_error(".text\nc.lw a0, 4(ra)\n", "rv32imac", "x8..x15");
    check_error(".text\nc.sub a0, t6\n", "rv32imac", "x8..x15");
}

#[test]
fn oversized_sections_are_errors() {
    // Rejected before anything is allocated.
    let error = assemble(".text\n.fill 0xffffffff, 8, 1\n", &config("rv64i", 0)).unwrap_err();
    assert!(error.message.contains("too large"), "{error}");
    let error = assemble(".text\n.space 0x40000001\n", &config("rv32i", 0)).unwrap_err();
    assert!(error.message.contains("too large"), "{error}");
}

#[test]
fn review_findings_match_llvm() {
    // Only bare symbols and constant offsets that fit are compressed.
    for source in [
        ".text\nbeqz a0, . + 4\n",
        ".text\nj . + 4\n",
        ".text\nx:\nbeqz a0, x + 2\n",
        ".text\nbeqz a0, 8\nbnez a0, -8\nj 8\njal 8\njal ra, 8\njal zero, 8\n",
        ".text\nbeqz a0, 300\nj 4000\n",
        ".text\n0: j 0b\n0: nop\nbeqz a0, 0b\n",
        // Relaxation checks every branch against the same layout.
        ".text\nbeqz a0, 1f\nbeqz a0, 1f\n.space 250\n1: nop\n",
    ] {
        check_raw(source, "rv32imac");
    }
    check_error(".text\nla a0, 0x123456789\n", "rv32i", "out of range");
}

// ---------------------------------------------------------------------------
// Accept/reject edges found by the spec sweep
// ---------------------------------------------------------------------------

/// Assert this assembler and LLVM both reject `source`.
fn check_both_reject(source: &str, march: &str) {
    let full = format!(".text\n{source}\n");
    assert!(
        assemble(&full, &config(march, 0)).is_err(),
        "{source:?} was accepted for {march}"
    );
    let c_enabled = target(march)
        .extensions
        .contains(any_assembler::Extensions::C);
    let llvm_source = llvm_asm_source(&full, c_enabled);
    let llvm_target = llvm_target(march);
    let llvm_rejects =
        std::panic::catch_unwind(move || llvm_bytes(&llvm_source, &llvm_target, 0, &[])).is_err();
    assert!(llvm_rejects, "LLVM accepted {source:?} for {march}");
}

#[test]
fn register_names_are_lowercase_without_padding() {
    for source in [
        "addi A0, a1, 1",
        "addi a0, A1, 1",
        "addi X10, x11, 1",
        "addi x08, x9, 1",
        "addi ZERO, sp, 1",
        "addi s0, FP, 1",
        "lw a0, 0(A1)",
        ".option arch, +d\nfadd.s FA0, fa1, fa2",
        ".option arch, +d\nfadd.s F10, f11, f12",
    ] {
        check_both_reject(source, "rv64gc");
    }
    check_both_reject(".option arch, +v\nvle8.v v1, (A0)", "rv64gcv");
    check_both_reject(".option arch, +v\nvadd.vv v1, v2, V3", "rv64gcv");
    check_raw(
        ".text\n.option arch, +v\nADDI s0, fp, 1\nvle8.v v1, (a0)\nCSRR a0, MSTATUS\n",
        "rv64gcv_zicsr",
    );
}

#[test]
fn integer_literals_have_no_digit_separator() {
    for source in [
        "addi a0, a1, 1_0",
        "addi a0, a1, 1_",
        "addi a0, a1, 0x_1",
        "addi a0, a1, 0b1_1",
        "addi a0, a1, 0_7",
        ".word 1_0",
        "li a0, 1_0",
    ] {
        check_both_reject(source, "rv64gc");
    }
}

#[test]
fn fence_operands_are_ordered_letters_or_zero() {
    check_raw(
        r#"
.text
fence
fence.tso
fence iorw, iorw
fence rw, rw
fence ior, w
fence iw, r
fence io, iorw
fence orw, w
fence ow, 0
fence w, 0
fence i, 0
fence 0, 0
fence 0, rw
fence 0x0, 0
fence ir, w
"#,
        "rv32i",
    );
    for source in [
        "fence wr, rw",
        "fence ro, rw",
        "fence oi, rw",
        "fence wi, rw",
        "fence rr, w",
        "fence irow, w",
        "fence IORW, RW",
        "fence 15, 15",
        "fence 1, 1",
        "fence rw, 15",
        "fence rw",
        "fence x1, rw",
        "fence a, a",
        "fence.tso rw",
    ] {
        check_both_reject(source, "rv64gc");
    }
}

#[test]
fn branch_offsets_need_only_two_byte_alignment_without_c() {
    for march in ["rv32i", "rv64i"] {
        check_raw(
            r#"
.text
beq a0, a1, 2
bne a0, a1, 6
beq a0, a1, -2
beqz a0, 2
bgt a0, a1, 2
jal 2
jal a0, -2
jal a0, 6
j 2
j 4094
beq a0, a1, 4094
beq a0, a1, -4096
beq a0, a1, .+2
j .+6
"#,
            march,
        );
        check_raw(
            r#"
.text
.2byte 1
beq a0, a1, m
.2byte 1
m:
j m
l:
.2byte 1
bnez a0, l
bgt a0, a1, n
.2byte 1
n:
"#,
            march,
        );
        // Instructions need no alignment either.
        check_raw(".text\n.byte 1\nnop\nj 4\n.byte 2\nlui a0, 1\n", march);
    }
    check_raw(".text\n.byte 1\nnop\nc.nop\nbeq a0, a1, 2\n", "rv64gc");
    for source in [
        "beq a0, a1, 3",
        "jal a0, 3",
        "j 3",
        "beq a0, a1, 4096",
        "jal a0, 1048576",
    ] {
        check_both_reject(source, "rv32i");
    }
}

#[test]
fn hint_forms_of_c_nop_and_c_lui() {
    check_raw(
        r#"
.text
c.nop 1
c.nop 5
c.nop 31
c.nop -1
c.nop -32
c.lui x0, 1
c.lui x0, 5
c.lui x0, 31
c.lui zero, 0xfffe0
c.lui x0, 0xfffff
c.nop
"#,
        "rv64gc",
    );
    for source in [
        "c.nop 0",
        "c.nop 32",
        "c.nop -33",
        "c.nop 5, 6",
        "c.nop a0",
        "c.lui x0, 0",
        "c.lui x0, 32",
        "c.lui x0, -1",
        "c.lui x0, 0xfffdf",
        "c.lui sp, 1",
        "c.lui a0, 0",
    ] {
        check_both_reject(source, "rv64gc");
    }
    check_both_reject("c.nop 5", "rv64i");
}

#[test]
fn legacy_scall_and_sbreak_aliases() {
    check_raw(".text\nscall\nsbreak\nSCALL\necall\n", "rv64gc");
    check_raw(".text\nscall\nsbreak\n", "rv32i");
    check_both_reject("scall 1", "rv64gc");
    check_both_reject("sbreak a0", "rv64gc");
}

#[test]
fn wrapped_64_bit_literals_follow_llvm() {
    // On both widths a literal above `i64::MAX` is the wrapped 64-bit value.
    for march in ["rv32gc", "rv64gc"] {
        check_raw(
            r#"
.text
.option arch, +d
addi a0, a1, 0xffffffffffffffff
addi a0, a1, 0xfffffffffffff800
addi a0, a1, 18446744073709551615
addi a0, a1, 1 + 0xffffffffffffffff
addi a0, a1, 0xffffffffffffffff >> 60
lw a0, 0xffffffffffffffff(a1)
sw a0, 0xfffffffffffffff0(a1)
ori a0, a1, 0xffffffffffffffff
c.addi a0, 0xffffffffffffffff
c.li a0, 0xffffffffffffffe0
c.andi a0, 0xffffffffffffffff
li a0, 0xffffffffffffffff
li a0, 0xfffffffffffffff0
li a0, -0xffffffffffffffff
fld fa0, 0xffffffffffffffff(a1)
beq a0, a1, 0xfffffffffffffffe
jal a0, 0xfffffffffffffffe
.word 0xffffffffffffffff
.byte 0xffffffffffffffff
"#,
            march,
        );
    }
    // RV32 also takes 32-bit patterns as sign-extended 12-bit values.
    check_raw(
        r#"
.text
addi a0, a1, 0xffffffff
addi a0, a1, 0xfffff800
addi sp, sp, 0xfffffff0
ori a0, a1, 0xffffffe0
lw a0, 0xffffffff(a1)
sw a0, 0xfffff800(a1)
jalr a0, a1, 0xffffffff
c.addi a0, 0xffffffff
c.addi16sp sp, 0xfffffff0
jal 0xfffffffe
j 0xfffffffe
c.j 0xfffffffe
c.beqz a0, 0xfffffffe
beq a0, a1, 0xfffffffe
li a0, 0xffffffff80000000
li a0, 0xffffffff
"#,
        "rv32gc",
    );
    check_raw(
        ".text\n.option arch, +v\nvadd.vi v1, v2, 0xffffffff\nvmseq.vi v1, v2, 0xfffffff0\nvadd.vi v1, v2, 0xffffffffffffffff\n",
        "rv32gcv",
    );
    for source in [
        "addi a0, a1, 0x7fffffffffffffff",
        "addi a0, a1, 0x8000000000000000",
        "addi a0, a1, 0x10000000000000000",
        "addi a0, a1, -0xffffffffffffffff0",
        "addi a0, a1, 0xffffffff00000001",
        "addi a0, a1, 0x100000000",
        "addi a0, a1, 0xfffffffffffff7ff",
        "lui a0, 0xffffffffffffffff",
        "slli a0, a0, 0xffffffffffffffff",
        ".quad 0x10000000000000000",
        ".quad -0xffffffffffffffff0",
    ] {
        check_both_reject(source, "rv64gc");
    }
    for source in [
        "addi a0, a1, 0xffffffff00000001",
        "addi a0, a1, 0x100000000",
        "addi a0, a1, -0xffffffff",
        "addi a0, a1, 0xfffffffffffff7ff",
        "lui a0, 0xffffffff",
        "c.lui a0, 0xffffffff",
        "slli a0, a0, 0xffffffff",
        "li a0, 0x100000000",
        "li a0, 0xffffffff7fffffff",
        "li a0, -0x80000001",
        "li a0, 0x8000000000000000",
    ] {
        check_both_reject(source, "rv32gc");
    }
    for source in [
        "addi a0, a1, 0xffffffff",
        "lw a0, 0xfffff800(a1)",
        "li a0, 0x10000000000000000",
    ] {
        check_both_reject(source, "rv64gc");
    }
}

// ---------------------------------------------------------------------------
// Review follow-ups
// ---------------------------------------------------------------------------

#[test]
fn fence_accepts_only_a_literal_zero() {
    for source in [
        "fence 1-1, rw",
        "fence -0, rw",
        "fence (0), rw",
        "fence 0*5, rw",
        "fence rw, 0+0",
    ] {
        check_both_reject(source, "rv64gc");
    }
}

#[test]
fn symbols_named_like_uppercase_registers_are_symbols() {
    // On main these assembled `A0` as register a0: silent wrong bytes.
    check_raw(".text\n.equ A0, 4\ncsrrwi a0, mstatus, A0\n", "rv64gc");
    check_both_reject(
        ".option arch, +v\n.equ A0, 4\nvadd.vx v1, v2, A0",
        "rv64gcv",
    );
}

#[test]
fn alignment_after_misaligned_code_and_max_skip() {
    for march in ["rv32i", "rv64i", "rv64gc"] {
        check_raw(
            ".text\n.byte 1\nnop\n.p2align 3\nnop\n.balign 8\nnop\n.byte 1\n.p2align 2\nnop\n",
            march,
        );
        check_raw(
            r#"
.text
.byte 1
.p2align 2, 0, 3
nop
.byte 1
.p2align 2, 0, 2
nop
.byte 1
.balign 4, 7, 2
nop
.byte 1
.balign 4, , 3
nop
.byte 1
.p2align 2, , 2
nop
.p2align 4, 0, 4
nop
"#,
            march,
        );
    }
    for source in [
        ".byte 1\n.p2align 2, 0, -1",
        ".byte 1\n.p2align 2, 0, 0",
        ".byte 1\n.p2align 2, 0, 0xffffffffffffffff",
        ".byte 1\n.p2align 2, 0, 0x8000000000000000",
        ".byte 1\n.balign 4, 0, -1",
        ".byte 1\n.balign 4, 0, 0",
        ".byte 1\n.p2align 2, , -1",
    ] {
        check_both_reject(source, "rv64i");
    }
}

#[test]
fn byte_directive_wrapped_boundaries() {
    check_raw(
        ".text\n.byte 0xffffffffffffff80\n.byte 0xffffffffffffffff\n.byte 255, -128\n",
        "rv64i",
    );
    check_both_reject(".byte 0xffffffffffffff7f", "rv64i");
    check_both_reject(".byte 0xffffffffffffff7f", "rv32i");
}

#[test]
fn error_messages_avoid_debug_output() {
    let error = assemble(".text\naddi a0, a1, 1_0\n", &config("rv64i", 0)).unwrap_err();
    assert!(error.message.contains("`_0`"), "{error}");
    assert!(!error.message.contains("Ident"), "{error}");
}

#[test]
fn odd_base_addresses_only_matter_for_code() {
    let error = assemble(".text\nnop\n", &config("rv64i", 1)).unwrap_err();
    assert!(error.message.contains("2-byte aligned"), "{error}");
    assert!(error.line > 0, "{error}");
    let error = assemble(".text\n.byte 1\n.p2align 3\n", &config("rv64i", 1)).unwrap_err();
    assert!(error.message.contains("2-byte aligned"), "{error}");
    // An odd data section, or a data-only `.text`, is fine.
    let cfg = config("rv64i", 0).with_section_base(".data", 0x1001);
    let output = assemble(".text\nnop\n.data\n.byte 1, 2, 3\n", &cfg).unwrap();
    assert_eq!(output.text_bytes(), [0x13, 0, 0, 0]);
    let output = assemble(".byte 1\n", &config("rv64i", 0x1001)).unwrap();
    assert_eq!(output.text_bytes(), [1]);
    let error = assemble(
        ".text\n.data\n.byte 1\n.text\nnop\n",
        &config("rv64i", 0x1001).with_section_base(".data", 0x2000),
    )
    .unwrap_err();
    assert!(error.message.contains("2-byte aligned"), "{error}");
    check_raw(".text\nnop\nj .\n", "rv64i");
    check_linked(".text\nnop\nj .\n", "rv64i", 2, &[]);
}

#[test]
fn max_skip_decides_branch_relaxation() {
    for march in ["rv64i", "rv64gc"] {
        for max_skip in ["1", "2", "8"] {
            check_raw(
                &format!(".text\nbeq a0, a1, L\n.space 4090\n.p2align 4, , {max_skip}\nL:\nnop\n"),
                march,
            );
            check_raw(
                &format!(".text\nL:\n.space 4090\n.p2align 4, 0, {max_skip}\nbeq a0, a1, L\n"),
                march,
            );
        }
    }
}

#[test]
fn rv32_wide_shift_hints() {
    check_raw(
        ".text\nc.slli64 a0\nc.slli64 x0\nc.slli64 sp\nc.srli64 a5\nc.srai64 s0\n",
        "rv32gc",
    );
    check_both_reject("c.srli64 t0", "rv32gc");
}

#[test]
fn review_rejects_address_expressions_in_immediates_and_branches() {
    check_raw(
        r#"
.text
.option norvc
label:
nop
other:
nop
lui a0, %hi(label)+1
auipc a0, %pcrel_hi(label)+4
addi a0, a0, %lo(other)+4
lw a0, %lo(other)+4(sp)
li a0, other-label
.equ d, other-label
li a1, d
"#,
        "rv64i",
    );

    for source in [
        "label:\nnop\naddi a0, a0, label",
        "nop\naddi a0, a0, .",
        "label:\nnop\naddi a0, a0, %hi(label)",
        "label:\nnop\nlui a0, %lo(label)",
        "label:\nnop\nauipc a0, %hi(label)",
        "label:\nnop\nlw a0, label(sp)",
        "label:\nnop\nslli a0, a0, label",
        "label:\nnop\nli a0, label",
        "lui a0, .",
        "label:\nnop\ncsrr a0, label",
    ] {
        check_both_reject(source, "rv64i");
    }
}

#[test]
fn review_rejects_invalid_data_and_parser_expressions() {
    check_raw(
        r#"
.text
.option norvc
nop
label:
.byte 4-label
.short 4-label+1
.word label-label
.word %hi(0x12345678)
.short %lo(0x12345678)
.dword %lo(label)
"#,
        "rv64i",
    );
    check_raw(
        r#"
.text
.byte
.short
.word
.dword
.ascii
.asciz
.string
.align
.p2align
.balign 0
.byte 1
"#,
        "rv64i",
    );
    check_raw(
        ".text\n.quad 1.5\n.dword -1.5\n.quad 1e3\n.option foo\nnop\n",
        "rv64i",
    );
    check_raw(
        ".text\n.option norvc\n4294967296:\nnop\nj 4294967296b\n",
        "rv64i",
    );

    for source in [
        "label:\nnop\n.byte label",
        "label:\nnop\n.short label",
        "label:\nnop\n.word label*2",
        ".space %hi(3)",
        "label:\nnop\n.equ X, %lo(label)\n.word X",
        ".fill 1, 1, label\nlabel:\nnop",
        "label:\nnop\n.equ x 1",
        ".quad 1.5+2",
        ".section .foo, \"bad\"\nnop",
        ".section .foo, \"ax\", @foo\nnop",
    ] {
        check_both_reject(source, "rv64i");
    }
    check_both_reject("amoadd.w.a a0, a1, (a2)", "rv64ia");
}

//! Differential tests for the ARM backend against LLVM's integrated
//! assembler; see `common` for how the reference bytes are produced.

mod common;

use any_assembler::{AsmConfig, Cpu, Isa, assemble};
use common::{LlcTarget, LlvmTarget, llc_bytes, llvm_bytes, remap_text_section};

/// The Rust target whose LLVM backend assembles code for `cpu`.
///
/// The `.arm`/`.thumb` directive in each snippet selects the instruction
/// set; the target and `target-cpu` only select the available features.
fn llvm_target(cpu: Cpu) -> LlvmTarget {
    let (rust_target, target_cpu) = match cpu {
        Cpu::CortexM4 => ("thumbv7em-none-eabi", "cortex-m4"),
        Cpu::CortexA7 => ("armv7a-none-eabi", "cortex-a7"),
        Cpu::CortexR5 => ("armv7r-none-eabi", "cortex-r5"),
        // ARMv4T has no prebuilt Rust target; an ARMv7-A core library with
        // the CPU overridden gives LLVM's ARMv4T feature set.
        Cpu::Arm7Tdmi => ("armv7a-none-eabi", "arm7tdmi"),
    };
    LlvmTarget {
        rust_target,
        target_cpu: Some(target_cpu),
        emulation: "armelf",
        rustc_text_base: 0xf000_0000,
    }
}

fn check(isa: Isa, source: &str, cpu: Cpu, base: u32, section_bases: &[(&str, u32)]) {
    let directive = match isa {
        Isa::Thumb => ".thumb",
        Isa::A32 => ".arm",
    };
    let full_source = format!(".syntax unified\n{directive}\n{source}\n");
    let section_bases: Vec<(&str, u64)> = section_bases
        .iter()
        .map(|(name, address)| (*name, u64::from(*address)))
        .collect();
    let expected = llvm_bytes(
        &remap_text_section(&full_source),
        &llvm_target(cpu),
        u64::from(base),
        &section_bases,
    );
    let mut config = AsmConfig::arm(cpu, isa).with_base_address(u64::from(base));
    for (name, section_base) in &section_bases {
        config = config.with_section_base(*name, *section_base);
    }
    let output = assemble(&full_source, &config)
        .unwrap_or_else(|error| panic!("{isa:?} source failed to assemble: {error}\n{source}"));
    let actual = output.text_bytes();
    assert_eq!(
        actual,
        &expected[..],
        "mismatch for {isa:?} at base {base:#010x}:\n  source: {source}\n  expected: {expected:02x?}\n  actual:   {actual:02x?}"
    );
}

/// Many single-instruction snippets checked with one LLVM run per CPU.
///
/// Spawning the reference toolchain once per instruction makes the register
/// sweeps very slow, so they collect their instructions here instead.  Each
/// line is still assembled separately by this crate, which lets a mismatch
/// be reported against the exact line that caused it.
struct Batch {
    isa: Isa,
    lines: Vec<(Cpu, String)>,
}

impl Batch {
    fn new(isa: Isa) -> Self {
        Self {
            isa,
            lines: Vec::new(),
        }
    }

    fn add(&mut self, source: &str, cpu: Cpu) {
        self.lines.push((cpu, source.to_string()));
    }

    fn check(self) {
        let directive = match self.isa {
            Isa::Thumb => ".thumb",
            Isa::A32 => ".arm",
        };
        let mut cpus: Vec<Cpu> = self.lines.iter().map(|(cpu, _)| *cpu).collect();
        cpus.dedup();
        for cpu in cpus {
            let lines: Vec<&str> = self
                .lines
                .iter()
                .filter(|(line_cpu, _)| *line_cpu == cpu)
                .map(|(_, line)| line.as_str())
                .collect();
            let source = format!(".syntax unified\n{directive}\n{}\n", lines.join("\n"));
            let expected = llvm_bytes(&remap_text_section(&source), &llvm_target(cpu), 0, &[]);
            let mut offset = 0;
            for line in &lines {
                let single = format!(".syntax unified\n{directive}\n{line}\n");
                let output = assemble(&single, &AsmConfig::arm(cpu, self.isa))
                    .unwrap_or_else(|error| panic!("{line}: {error}"));
                let actual = output.text_bytes();
                let reference = expected.get(offset..offset + actual.len());
                assert_eq!(
                    Some(actual),
                    reference,
                    "mismatch for {:?} on {cpu:?}: {line}\n  expected: {reference:02x?}\n  actual:   {actual:02x?}",
                    self.isa
                );
                offset += actual.len();
            }
            assert_eq!(offset, expected.len(), "LLVM emitted extra bytes");
        }
    }
}

fn check_thumb(source: &str, cpu: Cpu) {
    check(Isa::Thumb, source, cpu, 0, &[]);
}

fn check_a32(source: &str, cpu: Cpu) {
    check(Isa::A32, source, cpu, 0, &[]);
}

fn check_thumb_base(source: &str, cpu: Cpu, base: u32) {
    check(Isa::Thumb, source, cpu, base, &[]);
}

fn check_thumb_base_sections(source: &str, cpu: Cpu, base: u32, section_bases: &[(&str, u32)]) {
    check(Isa::Thumb, source, cpu, base, section_bases);
}

fn check_a32_base(source: &str, cpu: Cpu, base: u32) {
    check(Isa::A32, source, cpu, base, &[]);
}

fn check_a32_base_sections(source: &str, cpu: Cpu, base: u32, section_bases: &[(&str, u32)]) {
    check(Isa::A32, source, cpu, base, section_bases);
}

// ---------------------------------------------------------------------------
// Thumb tests
// ---------------------------------------------------------------------------

#[test]
fn thumb_movs_imm() {
    check_thumb("movs r0, #0", Cpu::CortexM4);
    check_thumb("movs r0, #42", Cpu::CortexM4);
    check_thumb("movs r7, #255", Cpu::CortexM4);
}

#[test]
fn thumb_mov_reg() {
    check_thumb("mov r0, r1", Cpu::CortexM4);
    check_thumb("mov r8, r3", Cpu::CortexM4);
    check_thumb("mov r0, r12", Cpu::CortexM4);
}

#[test]
fn thumb_adds_imm() {
    check_thumb("adds r0, r1, #3", Cpu::CortexM4);
    check_thumb("adds r2, #100", Cpu::CortexM4);
}

#[test]
fn thumb_adds_reg() {
    check_thumb("adds r0, r1, r2", Cpu::CortexM4);
}

#[test]
fn thumb_subs() {
    check_thumb("subs r0, r1, #3", Cpu::CortexM4);
    check_thumb("subs r3, #50", Cpu::CortexM4);
    check_thumb("subs r0, r1, r2", Cpu::CortexM4);
}

#[test]
fn thumb_cmp() {
    check_thumb("cmp r0, #10", Cpu::CortexM4);
    check_thumb("cmp r3, r5", Cpu::CortexM4);
}

#[test]
fn thumb_alu() {
    check_thumb("ands r0, r1", Cpu::CortexM4);
    check_thumb("eors r0, r1", Cpu::CortexM4);
    check_thumb("orrs r0, r1", Cpu::CortexM4);
    check_thumb("bics r2, r3", Cpu::CortexM4);
    check_thumb("mvns r4, r5", Cpu::CortexM4);
    check_thumb("tst r0, r1", Cpu::CortexM4);
    check_thumb("muls r0, r1, r0", Cpu::CortexM4);
}

#[test]
fn thumb_shifts() {
    check_thumb("lsls r0, r1, #3", Cpu::CortexM4);
    check_thumb("lsrs r2, r3, #8", Cpu::CortexM4);
    check_thumb("asrs r4, r5, #1", Cpu::CortexM4);
    check_thumb("lsls r0, r1", Cpu::CortexM4);
}

#[test]
fn thumb_ldr_str_imm() {
    check_thumb("ldr r0, [r1, #0]", Cpu::CortexM4);
    check_thumb("ldr r0, [r1, #4]", Cpu::CortexM4);
    check_thumb("ldr r0, [r1, #124]", Cpu::CortexM4);
    check_thumb("str r0, [r1, #0]", Cpu::CortexM4);
    check_thumb("str r2, [r3, #8]", Cpu::CortexM4);
}

#[test]
fn thumb_ldr_str_sp() {
    check_thumb("ldr r0, [sp, #0]", Cpu::CortexM4);
    check_thumb("ldr r0, [sp, #1020]", Cpu::CortexM4);
    check_thumb("str r0, [sp, #4]", Cpu::CortexM4);
}

#[test]
fn thumb_ldrb_strb() {
    check_thumb("ldrb r0, [r1, #0]", Cpu::CortexM4);
    check_thumb("ldrb r0, [r1, #31]", Cpu::CortexM4);
    check_thumb("strb r2, [r3, #5]", Cpu::CortexM4);
}

#[test]
fn thumb_ldrh_strh() {
    check_thumb("ldrh r0, [r1, #0]", Cpu::CortexM4);
    check_thumb("ldrh r0, [r1, #62]", Cpu::CortexM4);
    check_thumb("strh r2, [r3, #4]", Cpu::CortexM4);
}

#[test]
fn thumb_push_pop() {
    check_thumb("push {r0, r1, r2, lr}", Cpu::CortexM4);
    check_thumb("push {r4, r5, r6, r7, lr}", Cpu::CortexM4);
    check_thumb("pop {r0, r1, r2, pc}", Cpu::CortexM4);
    check_thumb("pop {r4, r5, r6, r7, pc}", Cpu::CortexM4);
}

#[test]
fn thumb_branch_cond() {
    check_thumb("beq target\nnop\ntarget:\nnop", Cpu::CortexM4);
    check_thumb("bne target\nnop\ntarget:\nnop", Cpu::CortexM4);
}

#[test]
fn thumb_branch_uncond() {
    check_thumb("b target\nnop\ntarget:\nnop", Cpu::CortexM4);
    // Backward branch
    check_thumb("target:\nnop\nb target", Cpu::CortexM4);
    // Backward branch over multiple instructions
    check_thumb("loop:\nnop\nnop\nnop\nb loop", Cpu::CortexM4);
    // Conditional backward branch (typical loop)
    check_thumb("loop:\nsubs r0, #1\nbne loop", Cpu::CortexM4);
}

#[test]
fn thumb_bl() {
    check_thumb("bl target\nnop\ntarget:\nnop", Cpu::CortexM4);
    // Backward bl
    check_thumb("target:\nnop\nbl target", Cpu::CortexM4);
}

#[test]
fn thumb_bx() {
    check_thumb("bx lr", Cpu::CortexM4);
    check_thumb("bx r0", Cpu::CortexM4);
}

#[test]
fn thumb_nop() {
    check_thumb("nop", Cpu::CortexM4);
}

#[test]
fn thumb_svc() {
    check_thumb("svc #0", Cpu::CortexM4);
    check_thumb("svc #255", Cpu::CortexM4);
}

#[test]
fn thumb_sub_sp() {
    check_thumb("sub sp, sp, #8", Cpu::CortexM4);
    check_thumb("sub sp, sp, #128", Cpu::CortexM4);
    check_thumb("add sp, sp, #16", Cpu::CortexM4);
}

#[test]
fn thumb_misc() {
    check_thumb("rev r0, r1", Cpu::CortexM4);
    check_thumb("rev16 r2, r3", Cpu::CortexM4);
    check_thumb("uxtb r0, r1", Cpu::CortexM4);
    check_thumb("uxth r0, r1", Cpu::CortexM4);
    check_thumb("sxtb r0, r1", Cpu::CortexM4);
    check_thumb("sxth r0, r1", Cpu::CortexM4);
}

#[test]
fn thumb_add_sp_rd() {
    check_thumb("add r0, sp, #0", Cpu::CortexM4);
    check_thumb("add r3, sp, #1020", Cpu::CortexM4);
}

// ---------------------------------------------------------------------------
// A32 tests
// ---------------------------------------------------------------------------

#[test]
fn a32_mov_imm() {
    check_a32("mov r5, #0", Cpu::CortexA7);
    check_a32("mov r3, #42", Cpu::CortexA7);
    check_a32("mov r10, #0xFF", Cpu::CortexA7);
}

#[test]
fn a32_mov_reg() {
    check_a32("mov r5, r8", Cpu::CortexA7);
    check_a32("mov r3, r12", Cpu::CortexA7);
}

#[test]
fn a32_add_sub() {
    check_a32("add r4, r7, #1", Cpu::CortexA7);
    check_a32("add r5, r8, r10", Cpu::CortexA7);
    check_a32("sub r3, r9, #10", Cpu::CortexA7);
    check_a32("subs r6, r4, r7", Cpu::CortexA7);
}

#[test]
fn a32_cmp() {
    check_a32("cmp r5, #10", Cpu::CortexA7);
    check_a32("cmp r8, r10", Cpu::CortexA7);
}

#[test]
fn a32_logic() {
    check_a32("and r4, r7, #0xFF", Cpu::CortexA7);
    check_a32("orr r5, r8, r10", Cpu::CortexA7);
    check_a32("eor r3, r9, #1", Cpu::CortexA7);
    check_a32("bic r6, r4, r7", Cpu::CortexA7);
    check_a32("tst r5, #0xFF", Cpu::CortexA7);
    check_a32("teq r8, r10", Cpu::CortexA7);
    check_a32("mvn r3, r9", Cpu::CortexA7);
    check_a32("rsb r4, r7, #0", Cpu::CortexA7);
}

#[test]
fn a32_ldr_str() {
    check_a32("ldr r5, [r8]", Cpu::CortexA7);
    check_a32("ldr r3, [r9, #4]", Cpu::CortexA7);
    check_a32("ldr r7, [r4, #-4]", Cpu::CortexA7);
    check_a32("str r10, [r6]", Cpu::CortexA7);
    check_a32("str r4, [r9, #8]", Cpu::CortexA7);
    check_a32("ldrb r5, [r8, #0]", Cpu::CortexA7);
    check_a32("strb r3, [r7, #10]", Cpu::CortexA7);
}

#[test]
fn a32_ldr_str_reg() {
    check_a32("ldr r5, [r8, r3]", Cpu::CortexA7);
    check_a32("str r4, [r9, r7]", Cpu::CortexA7);
    check_a32("ldr r3, [r6, r10, lsl #2]", Cpu::CortexA7);
}

#[test]
fn a32_ldrh_strh() {
    check_a32("ldrh r5, [r8]", Cpu::CortexA7);
    check_a32("ldrh r3, [r9, #10]", Cpu::CortexA7);
    check_a32("strh r7, [r4]", Cpu::CortexA7);
    check_a32("strh r10, [r6, #20]", Cpu::CortexA7);
    check_a32("ldrsh r5, [r8]", Cpu::CortexA7);
    check_a32("ldrsb r3, [r9, #5]", Cpu::CortexA7);
}

#[test]
fn a32_ldrd_strd() {
    check_a32("ldrd r4, r5, [r8]", Cpu::CortexA7);
    check_a32("ldrd r2, r3, [r9, #8]", Cpu::CortexA7);
    check_a32("strd r6, r7, [r4]", Cpu::CortexA7);
    check_a32("strd r8, r9, [r3, #16]", Cpu::CortexA7);
}

#[test]
fn a32_ldm_stm() {
    check_a32("ldm r5!, {r0, r1, r2}", Cpu::CortexA7);
    check_a32("stm r4!, {r0, r1, r2}", Cpu::CortexA7);
    check_a32("ldmdb r8!, {r3, r4, r5}", Cpu::CortexA7);
    check_a32("stmdb r9!, {r3, r4, r5}", Cpu::CortexA7);
}

#[test]
fn a32_branch() {
    // Forward branches
    check_a32("b target\nnop\ntarget:\nnop", Cpu::CortexA7);
    check_a32("bl target\nnop\ntarget:\nnop", Cpu::CortexA7);
    check_a32("beq target\nnop\ntarget:\nnop", Cpu::CortexA7);
    // Backward branches
    check_a32("target:\nnop\nb target", Cpu::CortexA7);
    check_a32("target:\nnop\nbl target", Cpu::CortexA7);
    check_a32("target:\nnop\nbeq target", Cpu::CortexA7);
    // Backward branch over multiple instructions
    check_a32("loop:\nnop\nnop\nnop\nb loop", Cpu::CortexA7);
    // Conditional backward branch (typical loop)
    check_a32("loop:\nsubs r0, r0, #1\nbne loop", Cpu::CortexA7);
}

#[test]
fn a32_bx_blx() {
    check_a32("bx lr", Cpu::CortexA7);
    check_a32("bx r5", Cpu::CortexA7);
    check_a32("blx r8", Cpu::CortexA7);
}

#[test]
fn a32_push_pop() {
    check_a32("push {r4, r5, lr}", Cpu::CortexA7);
    check_a32("pop {r4, r5, pc}", Cpu::CortexA7);
}

#[test]
fn a32_mul_family() {
    check_a32("mul r4, r7, r9", Cpu::CortexA7);
    check_a32("mla r5, r8, r3, r10", Cpu::CortexA7);
    check_a32("mls r6, r9, r4, r11", Cpu::CortexA7);
    check_a32("smull r2, r4, r6, r8", Cpu::CortexA7);
    check_a32("umull r3, r5, r7, r9", Cpu::CortexA7);
    check_a32("smlal r4, r6, r8, r10", Cpu::CortexA7);
    check_a32("umlal r5, r7, r9, r11", Cpu::CortexA7);
}

#[test]
fn a32_div() {
    check_a32("sdiv r4, r7, r9", Cpu::CortexA7);
    check_a32("udiv r5, r8, r3", Cpu::CortexA7);
}

#[test]
fn a32_movw_movt() {
    check_a32("movw r5, #1234", Cpu::CortexA7);
    check_a32("movw r10, #0xFFFF", Cpu::CortexA7);
    check_a32("movt r3, #0x1234", Cpu::CortexA7);
    check_a32("movt r8, #0", Cpu::CortexA7);
}

#[test]
fn a32_nop() {
    check_a32("nop", Cpu::CortexA7);
}

#[test]
fn a32_svc() {
    check_a32("svc #0", Cpu::CortexA7);
    check_a32("svc #42", Cpu::CortexA7);
}

#[test]
fn a32_shifts() {
    check_a32("lsl r5, r8, #3", Cpu::CortexA7);
    check_a32("lsr r3, r9, #8", Cpu::CortexA7);
    check_a32("asr r7, r4, #1", Cpu::CortexA7);
    check_a32("ror r10, r6, #12", Cpu::CortexA7);
    check_a32("lsl r5, r8, r3", Cpu::CortexA7);
    check_a32("lsr r4, r9, r7", Cpu::CortexA7);
}

#[test]
fn a32_shifted_operand() {
    check_a32("add r5, r8, r3, lsl #3", Cpu::CortexA7);
    check_a32("mov r4, r9, asr #5", Cpu::CortexA7);
    check_a32("sub r7, r4, r10, lsr #2", Cpu::CortexA7);
}

#[test]
fn a32_clz_rbit() {
    check_a32("clz r5, r8", Cpu::CortexA7);
    check_a32("clz r3, r10", Cpu::CortexA7);
    check_a32("rbit r7, r4", Cpu::CortexA7);
    check_a32("rbit r9, r6", Cpu::CortexA7);
}

#[test]
fn a32_bfi_bfc_bfx() {
    check_a32("bfi r5, r8, #4, #8", Cpu::CortexA7);
    check_a32("bfi r10, r3, #0, #16", Cpu::CortexA7);
    check_a32("bfc r7, #0, #16", Cpu::CortexA7);
    check_a32("ubfx r4, r9, #4, #8", Cpu::CortexA7);
    check_a32("sbfx r6, r10, #4, #8", Cpu::CortexA7);
}

#[test]
fn a32_extend() {
    check_a32("sxth r5, r8", Cpu::CortexA7);
    check_a32("sxtb r3, r10", Cpu::CortexA7);
    check_a32("uxth r7, r4", Cpu::CortexA7);
    check_a32("uxtb r9, r6", Cpu::CortexA7);
}

#[test]
fn a32_extend_add() {
    check_a32("sxtah r4, r7, r9", Cpu::CortexA7);
    check_a32("sxtab r5, r8, r10", Cpu::CortexA7);
    check_a32("uxtah r3, r6, r11", Cpu::CortexA7);
    check_a32("uxtab r8, r4, r7", Cpu::CortexA7);
}

#[test]
fn a32_rev() {
    check_a32("rev r5, r8", Cpu::CortexA7);
    check_a32("rev16 r3, r10", Cpu::CortexA7);
    check_a32("revsh r7, r4", Cpu::CortexA7);
}

#[test]
fn a32_exclusive() {
    check_a32("ldrex r5, [r8]", Cpu::CortexA7);
    check_a32("strex r4, r7, [r10]", Cpu::CortexA7);
    check_a32("ldrexb r5, [r9]", Cpu::CortexA7);
    check_a32("strexb r4, r7, [r10]", Cpu::CortexA7);
    check_a32("ldrexh r3, [r8]", Cpu::CortexA7);
    check_a32("strexh r6, r9, [r11]", Cpu::CortexA7);
    check_a32("clrex", Cpu::CortexA7);
}

#[test]
fn a32_mrs_msr() {
    check_a32("mrs r5, APSR", Cpu::CortexA7);
    check_a32("msr APSR_nzcvq, r7", Cpu::CortexA7);
    // A-profile CPSR/SPSR
    check_a32("mrs r0, CPSR", Cpu::CortexA7);
    check_a32("mrs r2, SPSR", Cpu::CortexA7);
    check_a32("msr CPSR_f, r0", Cpu::CortexA7);
    check_a32("msr CPSR_c, r3", Cpu::CortexA7);
    check_a32("msr CPSR_fs, r4", Cpu::CortexA7);
    check_a32("msr CPSR_cxsf, r5", Cpu::CortexA7);
    check_a32("msr SPSR_f, r6", Cpu::CortexA7);
    check_a32("msr SPSR_cxsf, r7", Cpu::CortexA7);
}

#[test]
fn a32_ssat_usat() {
    check_a32("ssat r5, #16, r8", Cpu::CortexA7);
    check_a32("usat r7, #16, r4", Cpu::CortexA7);
}

#[test]
fn a32_sat_arith() {
    check_a32("qadd r4, r7, r9", Cpu::CortexA7);
    check_a32("qdadd r5, r8, r3", Cpu::CortexA7);
    check_a32("qsub r6, r10, r4", Cpu::CortexA7);
    check_a32("qdsub r3, r9, r7", Cpu::CortexA7);
}

#[test]
fn a32_packing() {
    check_a32("pkhbt r4, r7, r9", Cpu::CortexA7);
    check_a32("pkhbt r5, r8, r3, lsl #4", Cpu::CortexA7);
    check_a32("sel r6, r10, r4", Cpu::CortexA7);
}

#[test]
fn a32_dsp_mul() {
    check_a32("smulbb r4, r7, r9", Cpu::CortexA7);
    check_a32("smulbt r5, r8, r3", Cpu::CortexA7);
    check_a32("smultb r6, r10, r4", Cpu::CortexA7);
    check_a32("smultt r3, r9, r7", Cpu::CortexA7);
    check_a32("smmul r8, r5, r10", Cpu::CortexA7);
    check_a32("smuad r4, r6, r3", Cpu::CortexA7);
    check_a32("smusd r7, r9, r5", Cpu::CortexA7);
}

#[test]
fn a32_dsp_mul_acc() {
    check_a32("smlabb r4, r7, r9, r3", Cpu::CortexA7);
    check_a32("smmla r5, r8, r3, r10", Cpu::CortexA7);
    check_a32("smmls r6, r9, r4, r11", Cpu::CortexA7);
    check_a32("smlad r3, r10, r5, r7", Cpu::CortexA7);
    check_a32("smlsd r8, r4, r6, r9", Cpu::CortexA7);
    check_a32("usad8 r5, r7, r10", Cpu::CortexA7);
    check_a32("usada8 r4, r8, r3, r6", Cpu::CortexA7);
}

#[test]
fn a32_dsp_long_mul() {
    check_a32("smlalbb r4, r6, r8, r10", Cpu::CortexA7);
    check_a32("smlalbt r3, r5, r7, r9", Cpu::CortexA7);
    check_a32("smlaltb r2, r8, r4, r10", Cpu::CortexA7);
    check_a32("smlaltt r5, r7, r9, r11", Cpu::CortexA7);
    check_a32("smlald r4, r6, r8, r3", Cpu::CortexA7);
    check_a32("smlsld r3, r5, r7, r10", Cpu::CortexA7);
}

#[test]
fn a32_parallel_arith() {
    check_a32("sadd16 r4, r7, r9", Cpu::CortexA7);
    check_a32("sadd8 r5, r8, r3", Cpu::CortexA7);
    check_a32("uadd16 r8, r5, r10", Cpu::CortexA7);
    check_a32("uadd8 r4, r6, r3", Cpu::CortexA7);
    check_a32("qadd16 r5, r7, r10", Cpu::CortexA7);
    check_a32("sasx r4, r8, r5", Cpu::CortexA7);
    check_a32("usax r3, r5, r8", Cpu::CortexA7);
}

#[test]
fn a32_barriers() {
    check_a32("dmb sy", Cpu::CortexA7);
    check_a32("dsb sy", Cpu::CortexA7);
    check_a32("isb sy", Cpu::CortexA7);
}

#[test]
fn a32_hints() {
    check_a32("wfi", Cpu::CortexA7);
    check_a32("wfe", Cpu::CortexA7);
    check_a32("sev", Cpu::CortexA7);
}

#[test]
fn a32_bkpt() {
    check_a32("bkpt #0", Cpu::CortexA7);
    check_a32("bkpt #42", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// Multi-instruction / realistic sequences
// ---------------------------------------------------------------------------

#[test]
fn thumb_fibonacci_like() {
    let src = "\
        movs r0, #0
        movs r1, #1
        movs r2, #10
    loop:
        adds r3, r0, r1
        mov r0, r1
        mov r1, r3
        subs r2, #1
        bne loop
    ";
    check_thumb(src, Cpu::CortexM4);
}

#[test]
fn a32_function_prologue() {
    let src = "\
        push {r4, r5, r6, r7, lr}
        sub sp, sp, #16
        mov r4, r0
        mov r5, r1
    ";
    check_a32(src, Cpu::CortexR5);
}

// ---------------------------------------------------------------------------
// Thumb-2 (32-bit) tests
// ---------------------------------------------------------------------------

#[test]
fn thumb2_movw_movt() {
    check_thumb("movw r0, #0", Cpu::CortexM4);
    check_thumb("movw r5, #1234", Cpu::CortexM4);
    check_thumb("movw r10, #0xFFFF", Cpu::CortexM4);
    check_thumb("movt r3, #0", Cpu::CortexM4);
    check_thumb("movt r9, #0x1234", Cpu::CortexM4);
}

#[test]
fn thumb2_wide_data_proc_imm() {
    check_thumb("add.w r3, r7, #0", Cpu::CortexM4);
    check_thumb("add.w r8, r8, #255", Cpu::CortexM4);
    check_thumb("sub.w r5, r9, #100", Cpu::CortexM4);
    check_thumb("and.w r4, r6, #0xFF00FF", Cpu::CortexM4);
    check_thumb("orr.w r10, r3, #0xFF00FF00", Cpu::CortexM4);
    check_thumb("eor.w r2, r11, #0x10001", Cpu::CortexM4);
    check_thumb("bic.w r7, r4, #0xFF", Cpu::CortexM4);
    check_thumb("orn r6, r8, #0xFF", Cpu::CortexM4);
}

#[test]
fn thumb2_wide_data_proc_reg() {
    check_thumb("add.w r3, r5, r7", Cpu::CortexM4);
    check_thumb("sub.w r8, r9, r10", Cpu::CortexM4);
    check_thumb("and.w r4, r6, r11", Cpu::CortexM4);
    check_thumb("orr.w r2, r7, r3", Cpu::CortexM4);
    check_thumb("eor.w r5, r10, r1", Cpu::CortexM4);
    check_thumb("add.w r6, r8, r3, lsl #3", Cpu::CortexM4);
    check_thumb("sub.w r9, r4, r7, lsr #4", Cpu::CortexM4);
}

#[test]
fn thumb2_cmp_wide() {
    check_thumb("cmp.w r5, #256", Cpu::CortexM4);
    check_thumb("cmp.w r8, r10", Cpu::CortexM4);
}

#[test]
fn thumb2_shifts_wide() {
    check_thumb("lsl.w r3, r7, #5", Cpu::CortexM4);
    check_thumb("lsr.w r8, r4, #16", Cpu::CortexM4);
    check_thumb("asr.w r5, r9, #8", Cpu::CortexM4);
    check_thumb("ror.w r10, r2, #12", Cpu::CortexM4);
    check_thumb("lsl.w r6, r3, r8", Cpu::CortexM4);
    check_thumb("lsr.w r4, r9, r7", Cpu::CortexM4);
}

#[test]
fn thumb2_mul_div() {
    check_thumb("mul r4, r7, r9", Cpu::CortexM4);
    check_thumb("mla r5, r8, r3, r10", Cpu::CortexM4);
    check_thumb("mls r6, r9, r4, r11", Cpu::CortexM4);
    check_thumb("sdiv r3, r7, r10", Cpu::CortexM4);
    check_thumb("udiv r8, r4, r6", Cpu::CortexM4);
    check_thumb("smull r2, r4, r6, r8", Cpu::CortexM4);
    check_thumb("umull r3, r5, r7, r9", Cpu::CortexM4);
    check_thumb("smlal r4, r6, r8, r10", Cpu::CortexM4);
    check_thumb("umlal r5, r7, r9, r11", Cpu::CortexM4);
}

#[test]
fn thumb2_ldr_str_wide() {
    check_thumb("ldr.w r5, [r8]", Cpu::CortexM4);
    check_thumb("ldr.w r3, [r9, #100]", Cpu::CortexM4);
    check_thumb("str.w r7, [r4]", Cpu::CortexM4);
    check_thumb("str.w r10, [r6, #100]", Cpu::CortexM4);
    check_thumb("ldr.w r8, [r3, r5]", Cpu::CortexM4);
    check_thumb("str.w r4, [r9, r7]", Cpu::CortexM4);
}

#[test]
fn thumb2_clz_rbit() {
    check_thumb("clz r3, r7", Cpu::CortexM4);
    check_thumb("clz r8, r10", Cpu::CortexM4);
    check_thumb("rbit r5, r9", Cpu::CortexM4);
    check_thumb("rbit r4, r11", Cpu::CortexM4);
}

#[test]
fn thumb2_bfi_bfc_bfx() {
    check_thumb("bfi r5, r8, #4, #8", Cpu::CortexM4);
    check_thumb("bfi r10, r3, #0, #16", Cpu::CortexM4);
    check_thumb("bfc r7, #0, #16", Cpu::CortexM4);
    check_thumb("ubfx r4, r9, #4, #8", Cpu::CortexM4);
    check_thumb("ubfx r8, r3, #0, #12", Cpu::CortexM4);
    check_thumb("sbfx r6, r10, #4, #8", Cpu::CortexM4);
}

#[test]
fn thumb2_exclusive() {
    check_thumb("ldrex r5, [r8]", Cpu::CortexM4);
    check_thumb("ldrex r3, [r9, #4]", Cpu::CortexM4);
    check_thumb("strex r4, r7, [r10]", Cpu::CortexM4);
    check_thumb("strex r3, r8, [r6]", Cpu::CortexM4);
    check_thumb("ldrexb r5, [r9]", Cpu::CortexM4);
    check_thumb("strexb r4, r7, [r10]", Cpu::CortexM4);
    check_thumb("ldrexh r3, [r8]", Cpu::CortexM4);
    check_thumb("strexh r6, r9, [r11]", Cpu::CortexM4);
}

#[test]
fn thumb2_cbz_cbnz() {
    check_thumb("cbz r3, target\nnop\ntarget:", Cpu::CortexM4);
    check_thumb("cbz r7, target\nnop\ntarget:", Cpu::CortexM4);
    check_thumb("cbnz r5, target\nnop\ntarget:", Cpu::CortexM4);
}

#[test]
fn thumb2_it_block() {
    check_thumb("it eq\nmoveq r0, r1", Cpu::CortexM4);
    check_thumb("ite ne\nmovne r3, r5\nmoveq r3, r7", Cpu::CortexM4);
    check_thumb(
        "itte ge\nmovge r4, r5\nmovge r6, r7\nmovlt r8, r9",
        Cpu::CortexM4,
    );
}

#[test]
fn thumb2_branch_wide() {
    check_thumb("b.w target\ntarget:", Cpu::CortexM4);
}

#[test]
fn thumb2_ssat_usat() {
    check_thumb("ssat r5, #16, r8", Cpu::CortexM4);
    check_thumb("ssat r3, #8, r10", Cpu::CortexM4);
    check_thumb("usat r7, #16, r4", Cpu::CortexM4);
    check_thumb("usat r9, #24, r6", Cpu::CortexM4);
}

#[test]
fn thumb2_ldrd_strd() {
    check_thumb("ldrd r4, r5, [r8]", Cpu::CortexM4);
    check_thumb("ldrd r3, r7, [r9, #8]", Cpu::CortexM4);
    check_thumb("strd r6, r10, [r4]", Cpu::CortexM4);
    check_thumb("strd r8, r9, [r3, #8]", Cpu::CortexM4);
}

#[test]
fn thumb2_push_pop_wide() {
    check_thumb("push.w {r0, r1, r2, r3, r4, r5, r6, r7, r8}", Cpu::CortexM4);
    check_thumb("pop.w {r0, r1, r2, r3, r4, r5, r6, r7, r8}", Cpu::CortexM4);
}

#[test]
fn thumb2_mrs_msr() {
    check_thumb("mrs r0, APSR", Cpu::CortexM4);
    check_thumb("mrs r5, PRIMASK", Cpu::CortexM4);
    check_thumb("msr APSR_nzcvq, r3", Cpu::CortexM4);
    check_thumb("msr PRIMASK, r7", Cpu::CortexM4);
}

#[test]
fn thumb2_tbb_tbh() {
    check_thumb("tbb [pc, r3]", Cpu::CortexM4);
    check_thumb("tbb [r4, r7]", Cpu::CortexM4);
    check_thumb("tbh [pc, r5, lsl #1]", Cpu::CortexM4);
    check_thumb("tbh [r6, r8, lsl #1]", Cpu::CortexM4);
}

#[test]
fn thumb2_extend() {
    check_thumb("sxth.w r5, r8", Cpu::CortexM4);
    check_thumb("sxtb.w r3, r10", Cpu::CortexM4);
    check_thumb("uxth.w r7, r4", Cpu::CortexM4);
    check_thumb("uxtb.w r9, r6", Cpu::CortexM4);
}

#[test]
fn thumb2_extend_add() {
    check_thumb("sxtah r4, r7, r9", Cpu::CortexM4);
    check_thumb("sxtab r5, r8, r10", Cpu::CortexM4);
    check_thumb("uxtah r3, r6, r11", Cpu::CortexM4);
    check_thumb("uxtab r8, r4, r7", Cpu::CortexM4);
}

#[test]
fn thumb2_dsp_mul() {
    check_thumb("smulbb r4, r7, r9", Cpu::CortexM4);
    check_thumb("smulbt r5, r8, r3", Cpu::CortexM4);
    check_thumb("smultb r6, r10, r4", Cpu::CortexM4);
    check_thumb("smultt r3, r9, r7", Cpu::CortexM4);
    check_thumb("smmul r8, r5, r10", Cpu::CortexM4);
    check_thumb("smuad r4, r6, r3", Cpu::CortexM4);
    check_thumb("smusd r7, r9, r5", Cpu::CortexM4);
}

#[test]
fn thumb2_dsp_mul_acc() {
    check_thumb("smlabb r4, r7, r9, r3", Cpu::CortexM4);
    check_thumb("smmla r5, r8, r3, r10", Cpu::CortexM4);
    check_thumb("smmls r6, r9, r4, r11", Cpu::CortexM4);
    check_thumb("smlad r3, r10, r5, r7", Cpu::CortexM4);
    check_thumb("smlsd r8, r4, r6, r9", Cpu::CortexM4);
    check_thumb("usad8 r5, r7, r10", Cpu::CortexM4);
    check_thumb("usada8 r4, r8, r3, r6", Cpu::CortexM4);
}

#[test]
fn thumb2_dsp_long_mul() {
    check_thumb("smlalbb r4, r6, r8, r10", Cpu::CortexM4);
    check_thumb("smlalbt r3, r5, r7, r9", Cpu::CortexM4);
    check_thumb("smlaltb r2, r8, r4, r10", Cpu::CortexM4);
    check_thumb("smlaltt r5, r7, r9, r11", Cpu::CortexM4);
    check_thumb("smlald r4, r6, r8, r3", Cpu::CortexM4);
    check_thumb("smlsld r3, r5, r7, r10", Cpu::CortexM4);
}

#[test]
fn thumb2_parallel_arith() {
    check_thumb("sadd16 r4, r7, r9", Cpu::CortexM4);
    check_thumb("sadd8 r5, r8, r3", Cpu::CortexM4);
    check_thumb("ssub16 r6, r10, r4", Cpu::CortexM4);
    check_thumb("ssub8 r3, r9, r7", Cpu::CortexM4);
    check_thumb("uadd16 r8, r5, r10", Cpu::CortexM4);
    check_thumb("uadd8 r4, r6, r3", Cpu::CortexM4);
    check_thumb("usub16 r7, r9, r5", Cpu::CortexM4);
    check_thumb("usub8 r3, r8, r4", Cpu::CortexM4);
    check_thumb("qadd16 r5, r7, r10", Cpu::CortexM4);
    check_thumb("qadd8 r6, r3, r9", Cpu::CortexM4);
    check_thumb("sasx r4, r8, r5", Cpu::CortexM4);
    check_thumb("ssax r7, r10, r3", Cpu::CortexM4);
    check_thumb("uasx r9, r4, r6", Cpu::CortexM4);
    check_thumb("usax r3, r5, r8", Cpu::CortexM4);
}

#[test]
fn thumb2_sat_arith() {
    check_thumb("qadd r4, r7, r9", Cpu::CortexM4);
    check_thumb("qdadd r5, r8, r3", Cpu::CortexM4);
    check_thumb("qsub r6, r10, r4", Cpu::CortexM4);
    check_thumb("qdsub r3, r9, r7", Cpu::CortexM4);
}

#[test]
fn thumb2_packing() {
    check_thumb("pkhbt r4, r7, r9", Cpu::CortexM4);
    check_thumb("pkhbt r5, r8, r3, lsl #4", Cpu::CortexM4);
    check_thumb("pkhtb r0, r1, r2, asr #16", Cpu::CortexM4);
    check_thumb("pkhtb r5, r8, r3, asr #32", Cpu::CortexM4);
    check_thumb("pkhtb r4, r8, r3, asr #32", Cpu::CortexM4);
    check_thumb("sel r6, r10, r4", Cpu::CortexM4);
}

#[test]
fn thumb2_barriers() {
    check_thumb("dmb sy", Cpu::CortexM4);
    check_thumb("dsb sy", Cpu::CortexM4);
    check_thumb("isb sy", Cpu::CortexM4);
    // Barrier options
    check_thumb("dmb ish", Cpu::CortexM4);
    check_thumb("dmb ishst", Cpu::CortexM4);
    check_thumb("dmb nsh", Cpu::CortexM4);
    check_thumb("dmb nshst", Cpu::CortexM4);
    check_thumb("dmb osh", Cpu::CortexM4);
    check_thumb("dmb oshst", Cpu::CortexM4);
    check_thumb("dmb st", Cpu::CortexM4);
    check_thumb("dsb ish", Cpu::CortexM4);
    check_thumb("dsb ishst", Cpu::CortexM4);
    check_thumb("dsb st", Cpu::CortexM4);
    check_thumb("isb", Cpu::CortexM4);
}

#[test]
fn thumb2_rsb() {
    check_thumb("rsb.w r5, r8, #0", Cpu::CortexM4);
    check_thumb("rsb r4, r7, r10", Cpu::CortexM4);
}

#[test]
fn thumb2_mvn_wide() {
    check_thumb("mvn.w r5, r8", Cpu::CortexM4);
    check_thumb("mvn.w r3, r10", Cpu::CortexM4);
    check_thumb("mvn.w r7, #0xFF", Cpu::CortexM4);
}

#[test]
fn thumb2_neg_wide() {
    // NEG is alias for RSB Rd, Rn, #0
    check_thumb("rsb r5, r8, #0", Cpu::CortexM4);
}

#[test]
fn thumb2_ldrb_strb_wide() {
    check_thumb("ldrb.w r5, [r8]", Cpu::CortexM4);
    check_thumb("ldrb.w r3, [r9, #100]", Cpu::CortexM4);
    check_thumb("strb.w r7, [r4]", Cpu::CortexM4);
    check_thumb("strb.w r10, [r6, #100]", Cpu::CortexM4);
}

#[test]
fn thumb2_ldrh_strh_wide() {
    check_thumb("ldrh.w r5, [r8]", Cpu::CortexM4);
    check_thumb("ldrh.w r3, [r9, #100]", Cpu::CortexM4);
    check_thumb("strh.w r7, [r4]", Cpu::CortexM4);
    check_thumb("strh.w r10, [r6, #100]", Cpu::CortexM4);
}

#[test]
fn thumb2_ldm_stm_wide() {
    check_thumb("ldm.w r4, {r1, r2, r3, r8}", Cpu::CortexM4);
    check_thumb("stm.w r5!, {r1, r2, r3, r8}", Cpu::CortexM4);
    check_thumb("ldm.w r9!, {r0, r1, r2}", Cpu::CortexM4);
}

#[test]
fn thumb2_ldr_str_signed() {
    check_thumb("ldrsb.w r5, [r8]", Cpu::CortexM4);
    check_thumb("ldrsh.w r3, [r9]", Cpu::CortexM4);
    check_thumb("ldrsb.w r7, [r4, #10]", Cpu::CortexM4);
    check_thumb("ldrsh.w r10, [r6, #10]", Cpu::CortexM4);
}

#[test]
fn thumb2_clrex() {
    check_thumb("clrex", Cpu::CortexM4);
}

#[test]
fn thumb2_bl() {
    check_thumb("bl target\ntarget:", Cpu::CortexM4);
}

#[test]
fn thumb2_high_reg_ops() {
    // Operations on high registers require wide encoding
    check_thumb("add.w r8, r9, r10", Cpu::CortexM4);
    check_thumb("sub.w r10, r11, #1", Cpu::CortexM4);
    check_thumb("cmp.w r9, #0", Cpu::CortexM4);
    check_thumb("and.w r8, r10, r11", Cpu::CortexM4);
}

#[test]
fn thumb2_modified_imm_patterns() {
    // Test different modified immediate encoding patterns
    check_thumb("mov.w r5, #0x00FF00FF", Cpu::CortexM4); // pattern 01: 0x00XY00XY
    check_thumb("mov.w r8, #0xFF00FF00", Cpu::CortexM4); // pattern 10: 0xXY00XY00
    check_thumb("mov.w r3, #0xFFFFFFFF", Cpu::CortexM4); // pattern 11: 0xXYXYXYXY
    check_thumb("mov.w r10, #0x1F000000", Cpu::CortexM4); // rotated byte
}

// ---------------------------------------------------------------------------
// A32 additional instruction tests
// ---------------------------------------------------------------------------

#[test]
fn a32_adr() {
    check_a32("adr r5, target\nnop\ntarget:", Cpu::CortexA7);
}

#[test]
fn a32_neg() {
    check_a32("neg r4, r7", Cpu::CortexA7);
    check_a32("negs r8, r11", Cpu::CortexA7);
}

#[test]
fn a32_sxtb16_uxtb16() {
    check_a32("sxtb16 r5, r9", Cpu::CortexA7);
    check_a32("uxtb16 r8, r3", Cpu::CortexA7);
}

#[test]
fn a32_sxtab16_uxtab16() {
    check_a32("sxtab16 r4, r7, r10", Cpu::CortexA7);
    check_a32("uxtab16 r8, r2, r11", Cpu::CortexA7);
}

#[test]
fn a32_pld() {
    check_a32("pld [r5, #100]", Cpu::CortexA7);
    check_a32("pld [r9, #-32]", Cpu::CortexA7);
    check_a32("pld [r0]", Cpu::CortexA7);
}

#[test]
fn a32_pli() {
    check_a32("pli [r7, #64]", Cpu::CortexA7);
    check_a32("pli [r3, #-16]", Cpu::CortexA7);
}

#[test]
fn a32_ldrt_strt() {
    check_a32("ldrt r4, [r7]", Cpu::CortexA7);
    check_a32("strt r8, [r3]", Cpu::CortexA7);
    check_a32("ldrbt r5, [r9]", Cpu::CortexA7);
    check_a32("strbt r10, [r2]", Cpu::CortexA7);
}

#[test]
fn a32_ldrht_strht() {
    check_a32("ldrht r4, [r7]", Cpu::CortexA7);
    check_a32("strht r8, [r3], #0", Cpu::CortexA7);
    check_a32("ldrsbt r5, [r9]", Cpu::CortexA7);
    check_a32("ldrsht r10, [r2]", Cpu::CortexA7);
}

#[test]
fn a32_register_shift_dp() {
    check_a32("add r4, r7, r9, lsl r3", Cpu::CortexA7);
    check_a32("sub r8, r10, r2, asr r5", Cpu::CortexA7);
    check_a32("and r1, r6, r11, lsr r4", Cpu::CortexA7);
    check_a32("orr r3, r8, r5, ror r2", Cpu::CortexA7);
}

#[test]
fn a32_register_shift_mov() {
    check_a32("mov r4, r7, lsl r9", Cpu::CortexA7);
    check_a32("mov r8, r3, asr r5", Cpu::CortexA7);
}

#[test]
fn a32_register_shift_cmp() {
    check_a32("cmp r4, r7, lsl r9", Cpu::CortexA7);
    check_a32("tst r8, r3, asr r5", Cpu::CortexA7);
}

#[test]
fn a32_post_index_ldr_str() {
    check_a32("ldr r4, [r7], #8", Cpu::CortexA7);
    check_a32("str r8, [r3], #-4", Cpu::CortexA7);
    check_a32("ldrb r5, [r9], #1", Cpu::CortexA7);
}

#[test]
fn a32_pre_index_writeback() {
    check_a32("ldr r0, [r1, #4]!", Cpu::CortexA7);
    check_a32("str r2, [r3, #-8]!", Cpu::CortexA7);
    check_a32("ldrb r4, [r5, #1]!", Cpu::CortexA7);
    check_a32("strb r6, [r7, #-2]!", Cpu::CortexA7);
}

#[test]
fn a32_register_offset_post_index() {
    check_a32("ldr r4, [r5], r6", Cpu::CortexA7);
    check_a32("str r7, [r8], r9", Cpu::CortexA7);
}

#[test]
fn a32_negative_register_offset() {
    check_a32("ldr r7, [r8, -r9]", Cpu::CortexA7);
    check_a32("str r4, [r5, -r6]", Cpu::CortexA7);
}

#[test]
fn a32_rrx() {
    check_a32("rrx r0, r1", Cpu::CortexA7);
    check_a32("rrxs r5, r8", Cpu::CortexA7);
}

#[test]
fn a32_blx_label() {
    check_a32("blx target\ntarget:\nnop", Cpu::CortexA7);
}

#[test]
fn a32_cpsie_cpsid() {
    check_a32("cpsie if", Cpu::CortexA7);
    check_a32("cpsid if", Cpu::CortexA7);
    check_a32("cpsie i", Cpu::CortexA7);
    check_a32("cpsid a", Cpu::CortexA7);
    check_a32("cpsie aif", Cpu::CortexA7);
}

#[test]
fn a32_dbg() {
    check_a32("dbg #0", Cpu::CortexA7);
    check_a32("dbg #5", Cpu::CortexA7);
    check_a32("dbg #15", Cpu::CortexA7);
}

#[test]
fn a32_halfword_writeback() {
    check_a32("ldrh r0, [r1, #4]!", Cpu::CortexA7);
    check_a32("strh r2, [r3, #-6]!", Cpu::CortexA7);
    check_a32("ldrh r4, [r5], #8", Cpu::CortexA7);
    check_a32("strh r6, [r7], #-2", Cpu::CortexA7);
}

#[test]
fn a32_halfword_neg_reg() {
    check_a32("ldrh r0, [r1, -r2]", Cpu::CortexA7);
    check_a32("strh r3, [r4, -r5]", Cpu::CortexA7);
    check_a32("ldrsh r6, [r7, -r8]", Cpu::CortexA7);
    check_a32("ldrsb r9, [r10, -r11]", Cpu::CortexA7);
}

#[test]
fn a32_ldrd_strd_writeback() {
    check_a32("ldrd r4, r5, [r8, #8]!", Cpu::CortexA7);
    check_a32("strd r6, r7, [r3, #-16]!", Cpu::CortexA7);
    check_a32("ldrd r2, r3, [r9], #8", Cpu::CortexA7);
    check_a32("strd r0, r1, [r4], #-8", Cpu::CortexA7);
}

#[test]
fn a32_conditional_misc() {
    check_a32("addeq r0, r1, #5", Cpu::CortexA7);
    check_a32("subne r2, r3, r4", Cpu::CortexA7);
    check_a32("moveq r5, #42", Cpu::CortexA7);
}

#[test]
fn a32_mov_rrx_shift() {
    check_a32("mov r4, r9, rrx", Cpu::CortexA7);
}

#[test]
fn a32_pkhtb() {
    check_a32("pkhtb r5, r8, r3, asr #4", Cpu::CortexA7);
}

#[test]
fn a32_neg_shifted_reg_offset() {
    check_a32("ldr r0, [r1, -r2, lsl #3]", Cpu::CortexA7);
    check_a32("str r3, [r4, -r5, lsr #2]", Cpu::CortexA7);
}

#[test]
fn a32_ldm_stm_ib_da() {
    check_a32("ldmib r5!, {r0, r1, r2}", Cpu::CortexA7);
    check_a32("stmib r4!, {r0, r1, r2}", Cpu::CortexA7);
    check_a32("ldmda r8!, {r3, r4, r5}", Cpu::CortexA7);
    check_a32("stmda r9!, {r3, r4, r5}", Cpu::CortexA7);
}

#[test]
fn a32_barrier_options() {
    check_a32("dmb sy", Cpu::CortexA7);
    check_a32("dmb st", Cpu::CortexA7);
    check_a32("dmb ish", Cpu::CortexA7);
    check_a32("dmb ishst", Cpu::CortexA7);
    check_a32("dsb sy", Cpu::CortexA7);
    check_a32("dsb ish", Cpu::CortexA7);
    check_a32("isb sy", Cpu::CortexA7);
}

#[test]
fn a32_register_writeback() {
    check_a32("ldr r0, [r1, r2]!", Cpu::CortexA7);
    check_a32("str r3, [r4, -r5]!", Cpu::CortexA7);
    check_a32("ldrh r6, [r7, r8]!", Cpu::CortexA7);
    check_a32("strh r9, [r10, -r11]!", Cpu::CortexA7);
}

#[test]
fn a32_ldrt_strt_reg() {
    check_a32("ldrt r4, [r7], r2", Cpu::CortexA7);
    check_a32("strt r8, [r3], -r5", Cpu::CortexA7);
    check_a32("ldrt r4, [r7], r2, lsl #2", Cpu::CortexA7);
}

#[test]
fn a32_post_index_reg() {
    // Post-index with register and shifted register
    check_a32("ldr r0, [r1], r2", Cpu::CortexA7);
    check_a32("str r3, [r4], -r5", Cpu::CortexA7);
    check_a32("ldr r6, [r7], r8, lsl #2", Cpu::CortexA7);
    check_a32("str r9, [r10], -r11, asr #3", Cpu::CortexA7);
}

#[test]
fn a32_ldr_literal() {
    // PC-relative loads with labels
    check_a32("ldr r0, target\ntarget:\n.word 0x12345678", Cpu::CortexA7);
}

#[test]
fn a32_shifted_writeback() {
    // Pre-index shifted register with writeback
    check_a32("ldr r0, [r1, r2, lsl #2]!", Cpu::CortexA7);
    check_a32("str r3, [r4, r5, lsr #1]!", Cpu::CortexA7);
}

#[test]
fn a32_adr_backward() {
    check_a32("nop\nadr r0, back\nback:\nnop", Cpu::CortexA7);
}

#[test]
fn thumb_adr_forward() {
    check_thumb("adr r0, label\nnop\nlabel:\nnop", Cpu::CortexM4);
}

#[test]
fn thumb_adr_backward() {
    // Backward ADR requires .w suffix (no relaxation pass)
    check_thumb("label:\nnop\nadr.w r0, label", Cpu::CortexM4);
}

#[test]
fn thumb_adr_wide_forward() {
    check_thumb("adr.w r0, label\nnop\nlabel:\nnop", Cpu::CortexM4);
}

#[test]
fn thumb_adr_high_reg() {
    check_thumb("adr r8, label\nnop\nlabel:\nnop", Cpu::CortexM4);
    check_thumb("adr r12, label\nnop\nlabel:\nnop", Cpu::CortexM4);
}

#[test]
fn thumb_adr_high_reg_backward() {
    check_thumb("label:\nnop\nadr r12, label", Cpu::CortexM4);
    check_thumb("label:\nnop\nadr r8, label", Cpu::CortexM4);
}

#[test]
fn a32_conditional_blx_reg() {
    check_a32("blxne r5", Cpu::CortexA7);
}

#[test]
fn a32_conditional_ldrex() {
    check_a32("ldrexeq r0, [r1]", Cpu::CortexA7);
}

#[test]
fn a32_conditional_svc() {
    check_a32("svceq #0", Cpu::CortexA7);
}

#[test]
fn a32_bkpt_large() {
    check_a32("bkpt #255", Cpu::CortexA7);
}

#[test]
fn a32_rotated_immediates() {
    check_a32("and r0, r1, #0xFF000000", Cpu::CortexA7);
    check_a32("orr r2, r3, #0x00FF0000", Cpu::CortexA7);
    check_a32("eor r4, r5, #0xFF00", Cpu::CortexA7);
    check_a32("mov r6, #0xC000003F", Cpu::CortexA7);
}

#[test]
fn a32_movw_movt_full() {
    check_a32("movw r0, #0xABCD", Cpu::CortexA7);
    check_a32("movt r0, #0x1234", Cpu::CortexA7);
}

#[test]
fn a32_ldr_str_large_offset() {
    check_a32("ldr r0, [r1, #4095]", Cpu::CortexA7);
    check_a32("str r2, [r3, #-4095]", Cpu::CortexA7);
    check_a32("ldrh r4, [r5, #255]", Cpu::CortexA7);
    check_a32("strh r6, [r7, #-255]", Cpu::CortexA7);
}

#[test]
fn a32_adc_sbc_rsc() {
    check_a32("adc r0, r1, #5", Cpu::CortexA7);
    check_a32("sbc r2, r3, r4", Cpu::CortexA7);
    check_a32("rsc r5, r6, #10", Cpu::CortexA7);
    check_a32("adcs r7, r8, r9", Cpu::CortexA7);
    check_a32("sbcs r10, r11, #1", Cpu::CortexA7);
}

#[test]
fn a32_cmn() {
    check_a32("cmn r0, #5", Cpu::CortexA7);
    check_a32("cmn r1, r2", Cpu::CortexA7);
    check_a32("cmn r3, r4, lsl #2", Cpu::CortexA7);
}

#[test]
fn a32_conditional_data_proc() {
    check_a32("addeq r0, r1, r2", Cpu::CortexA7);
    check_a32("subne r3, r4, #10", Cpu::CortexA7);
    check_a32("andgt r5, r6, r7", Cpu::CortexA7);
    check_a32("orrle r8, r9, #0xFF", Cpu::CortexA7);
    check_a32("eorcs r10, r11, r12", Cpu::CortexA7);
    check_a32("biccc r0, r1, #0xF0", Cpu::CortexA7);
}

#[test]
fn a32_conditional_ldr_str() {
    check_a32("ldreq r0, [r1, #4]", Cpu::CortexA7);
    check_a32("strne r2, [r3]", Cpu::CortexA7);
    check_a32("ldrbeq r4, [r5, #1]", Cpu::CortexA7);
    check_a32("ldrheq r6, [r7, #2]", Cpu::CortexA7);
}

#[test]
fn a32_conditional_branch() {
    check_a32("bgt target\nnop\ntarget:\nnop", Cpu::CortexA7);
    check_a32("ble target\nnop\ntarget:\nnop", Cpu::CortexA7);
    check_a32("bls target\nnop\ntarget:\nnop", Cpu::CortexA7);
    check_a32("bhi target\nnop\ntarget:\nnop", Cpu::CortexA7);
}

#[test]
fn a32_mul_set_flags() {
    check_a32("muls r4, r7, r9", Cpu::CortexA7);
    check_a32("mlas r5, r8, r3, r10", Cpu::CortexA7);
}

#[test]
fn a32_mvn_imm() {
    check_a32("mvn r0, #0", Cpu::CortexA7);
    check_a32("mvn r1, #0xFF", Cpu::CortexA7);
}

#[test]
fn a32_neg_set_flags() {
    check_a32("negs r0, r1", Cpu::CortexA7);
}

#[test]
fn a32_rrx_in_dp() {
    // RRX as shift operand in data processing
    check_a32("add r0, r1, r2, rrx", Cpu::CortexA7);
    check_a32("sub r3, r4, r5, rrx", Cpu::CortexA7);
    check_a32("cmp r6, r7, rrx", Cpu::CortexA7);
}

#[test]
fn a32_extend_with_rotation() {
    check_a32("sxth r0, r1, ror #8", Cpu::CortexA7);
    check_a32("uxtb r2, r3, ror #16", Cpu::CortexA7);
    check_a32("sxtb r4, r5, ror #24", Cpu::CortexA7);
    check_a32("uxth r6, r7, ror #8", Cpu::CortexA7);
}

#[test]
fn a32_extend_add_with_rotation() {
    check_a32("sxtah r0, r1, r2, ror #8", Cpu::CortexA7);
    check_a32("uxtab r3, r4, r5, ror #16", Cpu::CortexA7);
}

#[test]
fn a32_realistic_memcpy() {
    let src = "\
        push {r4, lr}
        mov r4, r2
    loop:
        subs r4, r4, #1
        ldrb r3, [r1], #1
        strb r3, [r0], #1
        bne loop
        pop {r4, pc}
    ";
    check_a32(src, Cpu::CortexA7);
}

#[test]
fn a32_ssat_with_shift() {
    check_a32("ssat r0, #16, r1, lsl #4", Cpu::CortexA7);
    check_a32("usat r2, #8, r3, asr #7", Cpu::CortexA7);
}

#[test]
fn a32_realistic_atomic_add() {
    let src = "\
    retry:
        ldrex r2, [r0]
        add r2, r2, r1
        strex r3, r2, [r0]
        cmp r3, #0
        bne retry
        bx lr
    ";
    check_a32(src, Cpu::CortexA7);
}

// --- DSP multiply variants ---

#[test]
fn a32_smlaxy_variants() {
    check_a32("smlabb r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlabt r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlatb r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlatt r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_smulxy_variants() {
    check_a32("smulbb r0, r1, r2", Cpu::CortexA7);
    check_a32("smulbt r0, r1, r2", Cpu::CortexA7);
    check_a32("smultb r0, r1, r2", Cpu::CortexA7);
    check_a32("smultt r0, r1, r2", Cpu::CortexA7);
}

#[test]
fn a32_smlalxy_variants() {
    check_a32("smlalbb r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlalbt r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlaltb r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlaltt r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_smlsld() {
    check_a32("smlsld r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_smuad_smusd() {
    check_a32("smuad r0, r1, r2", Cpu::CortexA7);
    check_a32("smusd r0, r1, r2", Cpu::CortexA7);
    check_a32("smlad r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlsd r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlald r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_smmul_smmla_smmls() {
    check_a32("smmul r0, r1, r2", Cpu::CortexA7);
    check_a32("smmla r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smmls r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_usad8_usada8() {
    check_a32("usad8 r0, r1, r2", Cpu::CortexA7);
    check_a32("usada8 r0, r1, r2, r3", Cpu::CortexA7);
}

// --- Parallel arithmetic (signed) ---

#[test]
fn a32_parallel_signed() {
    check_a32("sadd16 r0, r1, r2", Cpu::CortexA7);
    check_a32("sadd8 r0, r1, r2", Cpu::CortexA7);
    check_a32("ssub16 r0, r1, r2", Cpu::CortexA7);
    check_a32("ssub8 r0, r1, r2", Cpu::CortexA7);
    check_a32("sasx r0, r1, r2", Cpu::CortexA7);
    check_a32("ssax r0, r1, r2", Cpu::CortexA7);
}

#[test]
fn a32_parallel_unsigned() {
    check_a32("uadd16 r0, r1, r2", Cpu::CortexA7);
    check_a32("uadd8 r0, r1, r2", Cpu::CortexA7);
    check_a32("usub16 r0, r1, r2", Cpu::CortexA7);
    check_a32("usub8 r0, r1, r2", Cpu::CortexA7);
    check_a32("uasx r0, r1, r2", Cpu::CortexA7);
    check_a32("usax r0, r1, r2", Cpu::CortexA7);
}

#[test]
fn a32_parallel_saturating() {
    check_a32("qadd16 r0, r1, r2", Cpu::CortexA7);
    check_a32("qadd8 r0, r1, r2", Cpu::CortexA7);
    check_a32("qsub16 r0, r1, r2", Cpu::CortexA7);
    check_a32("qsub8 r0, r1, r2", Cpu::CortexA7);
    check_a32("qasx r0, r1, r2", Cpu::CortexA7);
    check_a32("qsax r0, r1, r2", Cpu::CortexA7);
}

#[test]
fn a32_parallel_signed_halving() {
    check_a32("shadd16 r0, r1, r2", Cpu::CortexA7);
    check_a32("shadd8 r0, r1, r2", Cpu::CortexA7);
    check_a32("shsub16 r0, r1, r2", Cpu::CortexA7);
    check_a32("shsub8 r0, r1, r2", Cpu::CortexA7);
    check_a32("shasx r0, r1, r2", Cpu::CortexA7);
    check_a32("shsax r0, r1, r2", Cpu::CortexA7);
}

#[test]
fn a32_parallel_unsigned_saturating() {
    check_a32("uqadd16 r0, r1, r2", Cpu::CortexA7);
    check_a32("uqadd8 r0, r1, r2", Cpu::CortexA7);
    check_a32("uqsub16 r0, r1, r2", Cpu::CortexA7);
    check_a32("uqsub8 r0, r1, r2", Cpu::CortexA7);
    check_a32("uqasx r0, r1, r2", Cpu::CortexA7);
    check_a32("uqsax r0, r1, r2", Cpu::CortexA7);
}

#[test]
fn a32_parallel_unsigned_halving() {
    check_a32("uhadd16 r0, r1, r2", Cpu::CortexA7);
    check_a32("uhadd8 r0, r1, r2", Cpu::CortexA7);
    check_a32("uhsub16 r0, r1, r2", Cpu::CortexA7);
    check_a32("uhsub8 r0, r1, r2", Cpu::CortexA7);
    check_a32("uhasx r0, r1, r2", Cpu::CortexA7);
    check_a32("uhsax r0, r1, r2", Cpu::CortexA7);
}

// --- Exclusive load/store ---

#[test]
fn a32_exclusive_byte_halfword() {
    check_a32("ldrexb r0, [r1]", Cpu::CortexA7);
    check_a32("strexb r0, r1, [r2]", Cpu::CortexA7);
    check_a32("ldrexh r0, [r1]", Cpu::CortexA7);
    check_a32("strexh r0, r1, [r2]", Cpu::CortexA7);
    check_a32("clrex", Cpu::CortexA7);
}

// --- Bit manipulation ---

#[test]
fn a32_bfi_bfc() {
    check_a32("bfi r0, r1, #4, #8", Cpu::CortexA7);
    check_a32("bfc r0, #0, #16", Cpu::CortexA7);
}

#[test]
fn a32_ubfx_sbfx() {
    check_a32("ubfx r0, r1, #8, #4", Cpu::CortexA7);
    check_a32("sbfx r2, r3, #0, #16", Cpu::CortexA7);
}

// --- Byte reversal ---

#[test]
fn a32_rev_rev16_revsh() {
    check_a32("rev r0, r1", Cpu::CortexA7);
    check_a32("rev16 r2, r3", Cpu::CortexA7);
    check_a32("revsh r4, r5", Cpu::CortexA7);
}

// --- CLZ / RBIT ---

#[test]
fn a32_clz_rbit_regs() {
    check_a32("clz r0, r1", Cpu::CortexA7);
    check_a32("rbit r2, r3", Cpu::CortexA7);
}

// --- Extend (plain, no rotation) ---

#[test]
fn a32_extend_plain() {
    check_a32("sxth r0, r1", Cpu::CortexA7);
    check_a32("sxtb r0, r1", Cpu::CortexA7);
    check_a32("uxth r0, r1", Cpu::CortexA7);
    check_a32("uxtb r0, r1", Cpu::CortexA7);
    check_a32("sxtb16 r0, r1", Cpu::CortexA7);
    check_a32("uxtb16 r0, r1", Cpu::CortexA7);
}

// --- Extend and add (plain) ---

#[test]
fn a32_extend_add_plain() {
    check_a32("sxtab r0, r1, r2", Cpu::CortexA7);
    check_a32("sxtah r0, r1, r2", Cpu::CortexA7);
    check_a32("uxtab r0, r1, r2", Cpu::CortexA7);
    check_a32("uxtah r0, r1, r2", Cpu::CortexA7);
    check_a32("sxtab16 r0, r1, r2", Cpu::CortexA7);
    check_a32("uxtab16 r0, r1, r2", Cpu::CortexA7);
}

// --- Saturating arithmetic ---

#[test]
fn a32_qadd_qsub() {
    check_a32("qadd r0, r1, r2", Cpu::CortexA7);
    check_a32("qdadd r0, r1, r2", Cpu::CortexA7);
    check_a32("qsub r0, r1, r2", Cpu::CortexA7);
    check_a32("qdsub r0, r1, r2", Cpu::CortexA7);
}

// --- Packing ---

#[test]
fn a32_pkhbt_pkhtb_sel() {
    check_a32("pkhbt r0, r1, r2", Cpu::CortexA7);
    check_a32("pkhbt r0, r1, r2, lsl #16", Cpu::CortexA7);
    check_a32("pkhtb r0, r1, r2, asr #16", Cpu::CortexA7);
    check_a32("pkhtb r5, r8, r3, asr #32", Cpu::CortexA7);
    check_a32("pkhtb r4, r8, r3, asr #32", Cpu::CortexA7);
    check_a32("sel r0, r1, r2", Cpu::CortexA7);
}

// --- Unprivileged load/store ---

#[test]
fn a32_ldrt_strt_variants() {
    check_a32("ldrt r0, [r1]", Cpu::CortexA7);
    check_a32("strt r0, [r1]", Cpu::CortexA7);
    check_a32("ldrbt r0, [r1]", Cpu::CortexA7);
    check_a32("strbt r0, [r1]", Cpu::CortexA7);
    check_a32("ldrht r0, [r1]", Cpu::CortexA7);
    check_a32("strht r0, [r1], #0", Cpu::CortexA7);
    check_a32("ldrsbt r0, [r1]", Cpu::CortexA7);
    check_a32("ldrsht r0, [r1]", Cpu::CortexA7);
}

// --- System instructions ---

#[test]
fn a32_wfi_wfe_sev() {
    check_a32("wfi", Cpu::CortexA7);
    check_a32("wfe", Cpu::CortexA7);
    check_a32("sev", Cpu::CortexA7);
}

#[test]
fn a32_mrs_msr_apsr() {
    check_a32("mrs r0, apsr", Cpu::CortexA7);
    check_a32("msr apsr_nzcvq, r0", Cpu::CortexA7);
}

// --- LDRD / STRD ---

#[test]
fn a32_ldrd_strd_imm() {
    check_a32("ldrd r0, r1, [r2]", Cpu::CortexA7);
    check_a32("ldrd r0, r1, [r2, #8]", Cpu::CortexA7);
    check_a32("strd r0, r1, [r2]", Cpu::CortexA7);
    check_a32("strd r0, r1, [r2, #-8]", Cpu::CortexA7);
}

// --- PLD / PLI ---

#[test]
fn a32_pld_pli() {
    check_a32("pld [r0]", Cpu::CortexA7);
    check_a32("pld [r0, #64]", Cpu::CortexA7);
    check_a32("pli [r0]", Cpu::CortexA7);
    check_a32("pli [r0, #32]", Cpu::CortexA7);
}

// ===========================================================================
// Systematic register coverage tests
// ===========================================================================

/// Interesting register indices for systematic testing.
/// Covers low regs (0,1,5,7), the narrow/wide Thumb boundary (7→8),
/// high regs (8,12), and LR (14). Excludes SP(13) and PC(15) which
/// have special restrictions in most instructions.
const TEST_REGS: &[u8] = &[0, 1, 5, 7, 8, 12, 14];

/// Smaller set for 4-operand instructions to keep runtime reasonable.
const TEST_REGS_4OP: &[u8] = &[0, 5, 8, 12];

fn rn(r: u8) -> String {
    format!("r{r}")
}

/// Iterate all distinct pairs from `regs`.
fn test_2_args(regs: &[u8], mut f: impl FnMut(u8, u8)) {
    for &a in regs {
        for &b in regs {
            if a != b {
                f(a, b);
            }
        }
    }
}

/// Iterate all distinct triples from `regs`.
fn test_3_args(regs: &[u8], mut f: impl FnMut(u8, u8, u8)) {
    for &a in regs {
        for &b in regs {
            for &c in regs {
                if a != b && a != c && b != c {
                    f(a, b, c);
                }
            }
        }
    }
}

/// Iterate all distinct quads from `regs`.
fn test_4_args(regs: &[u8], mut f: impl FnMut(u8, u8, u8, u8)) {
    for &a in regs {
        for &b in regs {
            for &c in regs {
                for &d in regs {
                    if a != b && a != c && a != d && b != c && b != d && c != d {
                        f(a, b, c, d);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// A32: Systematic register tests
// ---------------------------------------------------------------------------

#[test]
fn a32_regs_2op_unary() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["rev", "rev16", "revsh", "clz", "rbit"] {
        test_2_args(TEST_REGS, |rd, rm| {
            batch.add(&format!("{mn} {}, {}", rn(rd), rn(rm)), Cpu::CortexA7);
        });
    }
    batch.check();
}

#[test]
fn a32_regs_2op_extend() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["sxth", "sxtb", "uxth", "uxtb", "sxtb16", "uxtb16"] {
        test_2_args(TEST_REGS, |rd, rm| {
            batch.add(&format!("{mn} {}, {}", rn(rd), rn(rm)), Cpu::CortexA7);
        });
    }
    batch.check();
}

#[test]
fn a32_regs_2op_mov() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["mov", "mvn"] {
        test_2_args(TEST_REGS, |rd, rm| {
            batch.add(&format!("{mn} {}, {}", rn(rd), rn(rm)), Cpu::CortexA7);
        });
    }
    batch.check();
}

#[test]
fn a32_regs_2op_test() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["cmp", "cmn", "tst", "teq"] {
        test_2_args(TEST_REGS, |rn_reg, rm| {
            batch.add(&format!("{mn} {}, {}", rn(rn_reg), rn(rm)), Cpu::CortexA7);
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_dp() {
    let mut batch = Batch::new(Isa::A32);
    for mn in [
        "add", "sub", "and", "orr", "eor", "bic", "adc", "sbc", "rsb", "rsc",
    ] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_shift() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["lsl", "lsr", "asr", "ror"] {
        test_3_args(TEST_REGS, |rd, rm, rs| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rm), rn(rs)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_mul() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["mul", "smmul", "smuad", "smusd", "usad8"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_dsp_mul() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["smulbb", "smulbt", "smultb", "smultt"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_div() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["sdiv", "udiv"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_parallel() {
    let mut batch = Batch::new(Isa::A32);
    for mn in [
        "sadd16", "sadd8", "ssub16", "ssub8", "uadd16", "uadd8", "usub16", "usub8", "qadd16",
        "qadd8", "qsub16", "qsub8", "shadd16", "shadd8", "shsub16", "shsub8", "uhadd16", "uhadd8",
        "uhsub16", "uhsub8", "uqadd16", "uqadd8", "uqsub16", "uqsub8", "sasx", "ssax", "uasx",
        "usax", "qasx", "qsax", "shasx", "shsax", "uhasx", "uhsax", "uqasx", "uqsax",
    ] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_sat_arith() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["qadd", "qdadd", "qsub", "qdsub"] {
        test_3_args(TEST_REGS, |rd, rm, rn_reg| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rm), rn(rn_reg)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_extend_add() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["sxtab", "sxtah", "uxtab", "uxtah", "sxtab16", "uxtab16"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_3op_packing() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["sel", "pkhbt"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_4op_mla() {
    let mut batch = Batch::new(Isa::A32);
    for mn in [
        "mla", "mls", "smmla", "smmls", "smlad", "smlsd", "usada8", "smlabb", "smlabt", "smlatb",
        "smlatt",
    ] {
        test_4_args(TEST_REGS_4OP, |rd, rn_reg, rm, ra| {
            batch.add(
                &format!("{mn} {}, {}, {}, {}", rn(rd), rn(rn_reg), rn(rm), rn(ra)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_4op_long_mul() {
    let mut batch = Batch::new(Isa::A32);
    for mn in [
        "umull", "smull", "umlal", "smlal", "smlalbb", "smlalbt", "smlaltb", "smlaltt", "smlald",
        "smlsld",
    ] {
        test_4_args(TEST_REGS_4OP, |rdlo, rdhi, rn_reg, rm| {
            batch.add(
                &format!(
                    "{mn} {}, {}, {}, {}",
                    rn(rdlo),
                    rn(rdhi),
                    rn(rn_reg),
                    rn(rm)
                ),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

#[test]
fn a32_regs_ldr_str_reg() {
    let mut batch = Batch::new(Isa::A32);
    for mn in ["ldr", "ldrb", "ldrh", "str", "strb", "strh"] {
        test_3_args(TEST_REGS, |rt, base, rm| {
            batch.add(
                &format!("{mn} {}, [{}, {}]", rn(rt), rn(base), rn(rm)),
                Cpu::CortexA7,
            );
        });
    }
    batch.check();
}

// ---------------------------------------------------------------------------
// Thumb: Systematic register tests
// ---------------------------------------------------------------------------

#[test]
fn thumb_regs_2op_unary() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["rev", "rev16", "revsh", "sxth", "sxtb", "uxth", "uxtb"] {
        test_2_args(TEST_REGS, |rd, rm| {
            batch.add(&format!("{mn} {}, {}", rn(rd), rn(rm)), Cpu::CortexM4);
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_2op_mov() {
    let mut batch = Batch::new(Isa::Thumb);
    // MOV (no flags) works with any regs via Format 5
    test_2_args(TEST_REGS, |rd, rm| {
        batch.add(&format!("mov {}, {}", rn(rd), rn(rm)), Cpu::CortexM4);
    });
    batch.check();
}

#[test]
fn thumb_regs_2op_test() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["cmp", "cmn", "tst"] {
        test_2_args(TEST_REGS, |rn_reg, rm| {
            batch.add(&format!("{mn}.w {}, {}", rn(rn_reg), rn(rm)), Cpu::CortexM4);
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_dp() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["add", "sub", "and", "orr", "eor", "bic", "adc", "sbc"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn}.w {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_dp_narrow_collapse() {
    let mut batch = Batch::new(Isa::Thumb);
    // Test that 3-reg form with Rd==Rn produces correct narrow encoding
    for mn in ["and", "orr", "eor", "bic", "adc", "sbc"] {
        for &rd in &[0u8, 1, 5, 7] {
            for &rm in &[0u8, 1, 5, 7] {
                if rd != rm {
                    batch.add(
                        &format!("{mn}s {}, {}, {}", rn(rd), rn(rd), rn(rm)),
                        Cpu::CortexM4,
                    );
                }
            }
        }
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_shift() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["lsl", "lsr", "asr"] {
        test_3_args(TEST_REGS, |rd, rm, rs| {
            batch.add(
                &format!("{mn}.w {}, {}, {}", rn(rd), rn(rm), rn(rs)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_mul() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["mul", "smmul", "smuad", "smusd", "usad8"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_dsp_mul() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["smulbb", "smulbt", "smultb", "smultt"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_div() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["sdiv", "udiv"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_parallel() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in [
        "sadd16", "sadd8", "ssub16", "ssub8", "uadd16", "uadd8", "usub16", "usub8", "qadd16",
        "qadd8", "qsub16", "qsub8", "shadd16", "shadd8", "shsub16", "shsub8", "uhadd16", "uhadd8",
        "uhsub16", "uhsub8", "uqadd16", "uqadd8", "uqsub16", "uqsub8", "sasx", "ssax", "uasx",
        "usax", "qasx", "qsax", "shasx", "shsax", "uhasx", "uhsax", "uqasx", "uqsax",
    ] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_sat_arith() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["qadd", "qdadd", "qsub", "qdsub"] {
        test_3_args(TEST_REGS, |rd, rm, rn_reg| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rm), rn(rn_reg)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_extend_add() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["sxtab", "sxtah", "uxtab", "uxtah", "sxtab16", "uxtab16"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_3op_packing() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["sel", "pkhbt"] {
        test_3_args(TEST_REGS, |rd, rn_reg, rm| {
            batch.add(
                &format!("{mn} {}, {}, {}", rn(rd), rn(rn_reg), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_2op_clz_rbit() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["clz", "rbit"] {
        test_2_args(TEST_REGS, |rd, rm| {
            batch.add(&format!("{mn} {}, {}", rn(rd), rn(rm)), Cpu::CortexM4);
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_4op_mla() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in [
        "mla", "mls", "smmla", "smmls", "smlad", "smlsd", "usada8", "smlabb", "smlabt", "smlatb",
        "smlatt",
    ] {
        test_4_args(TEST_REGS_4OP, |rd, rn_reg, rm, ra| {
            batch.add(
                &format!("{mn} {}, {}, {}, {}", rn(rd), rn(rn_reg), rn(rm), rn(ra)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_4op_long_mul() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in [
        "umull", "smull", "umlal", "smlal", "smlalbb", "smlalbt", "smlaltb", "smlaltt", "smlald",
        "smlsld",
    ] {
        test_4_args(TEST_REGS_4OP, |rdlo, rdhi, rn_reg, rm| {
            batch.add(
                &format!(
                    "{mn} {}, {}, {}, {}",
                    rn(rdlo),
                    rn(rdhi),
                    rn(rn_reg),
                    rn(rm)
                ),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

#[test]
fn thumb_regs_ldr_str_reg() {
    let mut batch = Batch::new(Isa::Thumb);
    for mn in ["ldr", "ldrb", "ldrh", "str", "strb", "strh"] {
        test_3_args(TEST_REGS, |rt, base, rm| {
            batch.add(
                &format!("{mn}.w {}, [{}, {}]", rn(rt), rn(base), rn(rm)),
                Cpu::CortexM4,
            );
        });
    }
    batch.check();
}

// ---------------------------------------------------------------------------
// Bug-targeted tests
// ---------------------------------------------------------------------------

#[test]
fn thumb_pld_pli_negative_offset() {
    check_thumb("pld [r0, #-32]", Cpu::CortexM4);
    check_thumb("pld [r5, #-1]", Cpu::CortexM4);
    check_thumb("pld [r0, #-255]", Cpu::CortexM4);
    check_thumb("pli [r0, #-16]", Cpu::CortexM4);
    check_thumb("pli [r3, #-128]", Cpu::CortexM4);
}

#[test]
fn thumb_pld_pli_positive_offset() {
    check_thumb("pld [r0]", Cpu::CortexM4);
    check_thumb("pld [r5, #100]", Cpu::CortexM4);
    check_thumb("pld [r0, #4095]", Cpu::CortexM4);
    check_thumb("pli [r0]", Cpu::CortexM4);
    check_thumb("pli [r7, #64]", Cpu::CortexM4);
}

#[test]
fn thumb_misc_high_regs() {
    // These require wide encoding (was silently truncating high regs before fix)
    for mn in ["rev", "rev16", "revsh", "sxth", "sxtb", "uxth", "uxtb"] {
        check_thumb(&format!("{mn} r8, r9"), Cpu::CortexM4);
        check_thumb(&format!("{mn} r0, r8"), Cpu::CortexM4);
        check_thumb(&format!("{mn} r12, r0"), Cpu::CortexM4);
    }
}

#[test]
fn thumb_alu_narrow_collapse() {
    // 3-reg form where Rd==Rn should produce narrow encoding
    check_thumb("ands r0, r0, r1", Cpu::CortexM4);
    check_thumb("orrs r3, r3, r5", Cpu::CortexM4);
    check_thumb("eors r2, r2, r4", Cpu::CortexM4);
    check_thumb("bics r1, r1, r6", Cpu::CortexM4);
    check_thumb("adcs r0, r0, r3", Cpu::CortexM4);
    check_thumb("sbcs r2, r2, r7", Cpu::CortexM4);
}

#[test]
fn thumb_adc_sbc_narrow() {
    // ADC/SBC narrow 2-reg form
    check_thumb("adcs r0, r1", Cpu::CortexM4);
    check_thumb("adcs r3, r5", Cpu::CortexM4);
    check_thumb("sbcs r2, r4", Cpu::CortexM4);
    check_thumb("sbcs r7, r0", Cpu::CortexM4);
}

#[test]
fn thumb_push_pop_high_regs() {
    // PUSH/POP with high registers require wide encoding
    check_thumb("push {r4-r11, lr}", Cpu::CortexM4);
    check_thumb("pop {r4-r11, pc}", Cpu::CortexM4);
    check_thumb("push {r4-r8, lr}", Cpu::CortexM4);
    check_thumb("pop {r4-r8, pc}", Cpu::CortexM4);
}

#[test]
fn thumb_neg_regs() {
    // NEGS (RSBS Rd, Rm, #0) - narrow for low regs
    check_thumb("negs r0, r1", Cpu::CortexM4);
    check_thumb("negs r7, r5", Cpu::CortexM4);
    // NEG with high regs needs wide encoding (LLVM has no `neg.w` spelling)
    check_thumb("neg r8, r0", Cpu::CortexM4);
    check_thumb("neg r0, r8", Cpu::CortexM4);
}

// ---------------------------------------------------------------------------
// Boundary value tests
// ---------------------------------------------------------------------------

#[test]
fn a32_imm_boundaries() {
    // Maximum encodable immediate values
    check_a32("mov r0, #0", Cpu::CortexA7);
    check_a32("mov r0, #255", Cpu::CortexA7);
    check_a32("mov r0, #0xFF00", Cpu::CortexA7);
    check_a32("mov r0, #0xFF000000", Cpu::CortexA7);
    // Large rotated immediates
    check_a32("add r0, r1, #0x3FC00", Cpu::CortexA7);
}

#[test]
fn thumb_imm_boundaries() {
    // Narrow immediate boundaries
    check_thumb("movs r0, #0", Cpu::CortexM4);
    check_thumb("movs r0, #255", Cpu::CortexM4);
    // Wide immediate patterns
    check_thumb("mov.w r0, #256", Cpu::CortexM4);
    check_thumb("mov.w r0, #0x00FF00FF", Cpu::CortexM4);
    check_thumb("mov.w r0, #0xFF00FF00", Cpu::CortexM4);
    check_thumb("mov.w r0, #0xFFFFFFFF", Cpu::CortexM4);
}

#[test]
fn thumb_ldr_str_imm_boundaries() {
    // Narrow LDR/STR boundary: max word offset = 124
    check_thumb("ldr r0, [r1, #0]", Cpu::CortexM4);
    check_thumb("ldr r0, [r1, #124]", Cpu::CortexM4);
    // Beyond narrow → wide
    check_thumb("ldr r0, [r1, #128]", Cpu::CortexM4);
    check_thumb("ldr r0, [r1, #4095]", Cpu::CortexM4);
    // Narrow byte: max 31
    check_thumb("ldrb r0, [r1, #0]", Cpu::CortexM4);
    check_thumb("ldrb r0, [r1, #31]", Cpu::CortexM4);
    check_thumb("ldrb r0, [r1, #32]", Cpu::CortexM4);
    // Narrow half: max 62
    check_thumb("ldrh r0, [r1, #0]", Cpu::CortexM4);
    check_thumb("ldrh r0, [r1, #62]", Cpu::CortexM4);
    check_thumb("ldrh r0, [r1, #64]", Cpu::CortexM4);
    // SP-relative: max 1020
    check_thumb("ldr r0, [sp, #0]", Cpu::CortexM4);
    check_thumb("ldr r0, [sp, #1020]", Cpu::CortexM4);
    check_thumb("ldr r0, [sp, #1024]", Cpu::CortexM4);
    // Negative offset → wide
    check_thumb("ldr r0, [r1, #-1]", Cpu::CortexM4);
    check_thumb("str r0, [r1, #-255]", Cpu::CortexM4);
}

#[test]
fn a32_ldr_str_imm_boundaries() {
    check_a32("ldr r0, [r1, #0]", Cpu::CortexA7);
    check_a32("ldr r0, [r1, #4095]", Cpu::CortexA7);
    check_a32("ldr r0, [r1, #-4095]", Cpu::CortexA7);
    check_a32("ldrh r0, [r1, #0]", Cpu::CortexA7);
    check_a32("ldrh r0, [r1, #255]", Cpu::CortexA7);
    check_a32("ldrh r0, [r1, #-255]", Cpu::CortexA7);
}

#[test]
fn a32_shift_imm_boundaries() {
    // Shift amount boundaries
    check_a32("lsl r0, r1, #0", Cpu::CortexA7);
    check_a32("lsl r0, r1, #1", Cpu::CortexA7);
    check_a32("lsl r0, r1, #31", Cpu::CortexA7);
    check_a32("lsr r0, r1, #1", Cpu::CortexA7);
    check_a32("lsr r0, r1, #32", Cpu::CortexA7);
    check_a32("asr r0, r1, #1", Cpu::CortexA7);
    check_a32("asr r0, r1, #32", Cpu::CortexA7);
    check_a32("ror r0, r1, #1", Cpu::CortexA7);
    check_a32("ror r0, r1, #31", Cpu::CortexA7);
}

#[test]
fn thumb_shift_imm_boundaries() {
    check_thumb("lsls r0, r1, #0", Cpu::CortexM4);
    check_thumb("lsls r0, r1, #1", Cpu::CortexM4);
    check_thumb("lsls r0, r1, #31", Cpu::CortexM4);
    check_thumb("lsrs r0, r1, #1", Cpu::CortexM4);
    check_thumb("lsrs r0, r1, #32", Cpu::CortexM4);
    check_thumb("asrs r0, r1, #1", Cpu::CortexM4);
    check_thumb("asrs r0, r1, #32", Cpu::CortexM4);
}

#[test]
fn thumb_add_sub_imm_boundaries() {
    // Narrow ADD imm3: 0-7
    check_thumb("adds r0, r1, #0", Cpu::CortexM4);
    check_thumb("adds r0, r1, #7", Cpu::CortexM4);
    // Narrow ADD imm8: 0-255
    check_thumb("adds r0, #0", Cpu::CortexM4);
    check_thumb("adds r0, #255", Cpu::CortexM4);
    // Wide: larger immediates
    check_thumb("add.w r0, r1, #256", Cpu::CortexM4);
}

// ---------------------------------------------------------------------------
// Multi-instruction / integration tests
// ---------------------------------------------------------------------------

#[test]
fn thumb_realistic_isr() {
    check_thumb(
        "push {r4-r7, lr}\n\
         mov r4, r0\n\
         ldr r0, [r4, #0]\n\
         adds r0, #1\n\
         str r0, [r4, #0]\n\
         pop {r4-r7, pc}",
        Cpu::CortexM4,
    );
}

#[test]
fn a32_realistic_loop() {
    check_a32(
        "mov r0, #0\n\
         mov r1, #10\n\
         loop:\n\
         add r0, r0, #1\n\
         cmp r0, r1\n\
         blt loop",
        Cpu::CortexA7,
    );
}

// ---------------------------------------------------------------------------
// Bugs found via snippet comparison testing
// ---------------------------------------------------------------------------

// A32 PUSH/POP single register: should use STR/LDR encoding, not STMDB/LDMIA
#[test]
fn a32_push_single_register() {
    check_a32("push {r1}", Cpu::CortexA7);
    check_a32("push {r0}", Cpu::CortexA7);
    check_a32("push {lr}", Cpu::CortexA7);
    check_a32("pop {r1}", Cpu::CortexA7);
    check_a32("pop {r0}", Cpu::CortexA7);
    check_a32("pop {pc}", Cpu::CortexA7);
}

#[test]
fn a32_push_multi_register() {
    // Multi-register should still use STMDB/LDMIA
    check_a32("push {r0-r12, r14}", Cpu::CortexA7);
    check_a32("pop {r0-r12, r14}", Cpu::CortexA7);
    check_a32("push {r1, r12}", Cpu::CortexA7);
    check_a32("pop {r1, r12}", Cpu::CortexA7);
}

// Thumb ADDS Rd, Rd, #imm uses the 3-bit form for #0..#7 (as LLVM does) and
// format 3 (ADDS Rd, #imm8) above that
#[test]
fn thumb_adds_rd_rd_imm_format3() {
    check_thumb("adds r1, r1, #0", Cpu::CortexM4);
    check_thumb("adds r1, r1, #4", Cpu::CortexM4);
    check_thumb("adds r1, r1, #7", Cpu::CortexM4);
    check_thumb("adds r1, r1, #8", Cpu::CortexM4);
    check_thumb("adds r1, #4", Cpu::CortexM4);
    check_thumb("adds r0, r0, #100", Cpu::CortexM4);
    check_thumb("adds r7, r7, #255", Cpu::CortexM4);
    // Different Rd/Rn should still use format-2
    check_thumb("adds r0, r1, #3", Cpu::CortexM4);
}

// Thumb SUBS Rd, Rd, #imm: 3-bit form for #0..#7, format 3 above
#[test]
fn thumb_subs_rd_rd_imm_format3() {
    check_thumb("subs r1, r1, #4", Cpu::CortexM4);
    check_thumb("subs r1, r1, #7", Cpu::CortexM4);
    check_thumb("subs r1, r1, #8", Cpu::CortexM4);
    check_thumb("subs r1, #4", Cpu::CortexM4);
    check_thumb("it eq\naddeq r1, r1, #4", Cpu::CortexM4);
    check_thumb("subs r2, r2, #100", Cpu::CortexM4);
    check_thumb("subs r0, r1, #3", Cpu::CortexM4);
}

// Thumb MOV without S (outside IT block): must use wide encoding to avoid setting flags
#[test]
fn thumb_mov_no_flags_wide() {
    check_thumb("mov r0, #4", Cpu::CortexM4);
    check_thumb("mov r0, #0", Cpu::CortexM4);
    check_thumb("mov r1, #255", Cpu::CortexM4);
    // MOVS should still be narrow
    check_thumb("movs r0, #4", Cpu::CortexM4);
    check_thumb("movs r1, #255", Cpu::CortexM4);
}

// Thumb MOV inside IT block: narrow is OK (IT suppresses flag setting)
#[test]
fn thumb_mov_in_it_block() {
    check_thumb("cmp r0, #0\nit eq\nmoveq r1, #1", Cpu::CortexM4);
    check_thumb("cmp r0, #1\nit ne\nmovne r1, #0", Cpu::CortexM4);
}

// Thumb DBG instruction: always 32-bit
#[test]
fn thumb_dbg() {
    check_thumb("dbg #0", Cpu::CortexM4);
    check_thumb("dbg #5", Cpu::CortexM4);
}

// Thumb RRX instruction: always 32-bit
#[test]
fn thumb_rrx() {
    check_thumb("rrx r0, r1", Cpu::CortexM4);
    check_thumb("rrx r8, r9", Cpu::CortexM4);
}

// DBG/RRX size prediction affects subsequent label offsets
#[test]
fn thumb_dbg_then_branch() {
    check_thumb("dbg #0\nb target\nnop\ntarget:\nnop", Cpu::CortexM4);
}

#[test]
fn thumb_rrx_then_branch() {
    check_thumb("rrx r0, r1\nb target\nnop\ntarget:\nnop", Cpu::CortexM4);
}

// Thumb CBZ/CBNZ
#[test]
fn thumb_cbz_cbnz() {
    check_thumb("cbz r0, target\nnop\ntarget:\nnop", Cpu::CortexM4);
    check_thumb("cbnz r1, target\nnop\nnop\ntarget:\nnop", Cpu::CortexM4);
}

// Thumb CPSIE/CPSID with flag identifiers
#[test]
fn thumb_cpsie_cpsid() {
    check_thumb("cpsie i", Cpu::CortexM4);
    check_thumb("cpsie f", Cpu::CortexM4);
    check_thumb("cpsid i", Cpu::CortexM4);
    check_thumb("cpsid f", Cpu::CortexM4);
}

// Thumb LDMIA SP! stays an LDM: as in LLVM, only POP uses the 16-bit form
#[test]
fn thumb_ldmia_sp_stays_ldm() {
    check_thumb("ldmia sp!, {r0, r3}", Cpu::CortexM4);
    check_thumb("ldmia sp!, {r0-r7}", Cpu::CortexM4);
    check_thumb("ldmia sp!, {r4-r11, pc}", Cpu::CortexM4);
}

// Thumb ADD/SUB SP large immediate (> 508) needs wide encoding
#[test]
fn thumb_add_sub_sp_large_imm() {
    check_thumb("add sp, sp, #512", Cpu::CortexM4);
    check_thumb("sub sp, sp, #512", Cpu::CortexM4);
    // Narrow range still works
    check_thumb("add sp, sp, #4", Cpu::CortexM4);
    check_thumb("sub sp, sp, #508", Cpu::CortexM4);
}

// Multi-instruction sequences that exercise label offset accuracy
#[test]
fn thumb_sha_style_loop() {
    check_thumb(
        "sha_loop:\n\
         eors r0, r4\n\
         eors r1, r5\n\
         eors r2, r6\n\
         eors r3, r7\n\
         cmp r0, r1\n\
         bne sha_loop",
        Cpu::CortexM4,
    );
}

#[test]
fn thumb_context_switch_pattern() {
    check_thumb(
        "mrs r0, psp\n\
         isb\n\
         stmdb r0!, {r4-r11, r14}\n\
         str r0, [r2]\n\
         stmdb sp!, {r0, r3}\n\
         mov r0, #4\n\
         msr basepri, r0\n\
         dsb\n\
         isb\n\
         mov r0, #0\n\
         msr basepri, r0\n\
         ldmia sp!, {r0, r3}\n\
         ldr r1, [r3]\n\
         ldr r0, [r1]\n\
         ldmia r0!, {r4-r11, r14}\n\
         msr psp, r0\n\
         isb\n\
         bx r14",
        Cpu::CortexM4,
    );
}

#[test]
fn a32_sha_compress_pattern() {
    check_a32(
        "sha_loop:\n\
         mov r11, r6, ror #6\n\
         eor r11, r11, r6, ror #11\n\
         eor r11, r11, r6, ror #25\n\
         add r10, r10, r11\n\
         ldr r11, [r0], #4\n\
         add r10, r10, r11\n\
         and r11, r6, r7\n\
         bic r1, r8, r6\n\
         eor r11, r11, r1\n\
         add r10, r10, r11\n\
         cmp r0, r12\n\
         blt sha_loop",
        Cpu::CortexA7,
    );
}

#[test]
fn a32_context_switch_pattern() {
    check_a32(
        "push {r1}\n\
         ldr r0, [r0, #4]\n\
         ldr r1, [r0]\n\
         str sp, [r1]\n\
         ldr r0, [r0]\n\
         ldr r1, [r0]\n\
         ldr sp, [r1]\n\
         pop {r1}\n\
         str r1, [r0]\n\
         pop {r0-r12, r14}",
        Cpu::CortexA7,
    );
}

// ---------------------------------------------------------------------------
// New A32 instructions
// ---------------------------------------------------------------------------

#[test]
fn a32_umaal() {
    check_a32("umaal r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("umaal r4, r5, r6, r7", Cpu::CortexA7);
}

#[test]
fn a32_smulwy() {
    check_a32("smulwb r0, r1, r2", Cpu::CortexA7);
    check_a32("smulwt r0, r1, r2", Cpu::CortexA7);
    check_a32("smulwb r3, r4, r5", Cpu::CortexA7);
    check_a32("smulwt r6, r7, r8", Cpu::CortexA7);
}

#[test]
fn a32_smlawy() {
    check_a32("smlawb r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlawt r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlawb r4, r5, r6, r7", Cpu::CortexA7);
    check_a32("smlawt r8, r9, r10, r11", Cpu::CortexA7);
}

#[test]
fn a32_smmul_round() {
    check_a32("smmulr r0, r1, r2", Cpu::CortexA7);
    check_a32("smmlar r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smmlsr r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_smuad_exchange() {
    check_a32("smuadx r0, r1, r2", Cpu::CortexA7);
    check_a32("smusdx r0, r1, r2", Cpu::CortexA7);
    check_a32("smladx r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlsdx r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_smlald_exchange() {
    check_a32("smlaldx r0, r1, r2, r3", Cpu::CortexA7);
    check_a32("smlsldx r0, r1, r2, r3", Cpu::CortexA7);
}

#[test]
fn a32_ssat16_usat16() {
    check_a32("ssat16 r0, #1, r1", Cpu::CortexA7);
    check_a32("ssat16 r2, #8, r3", Cpu::CortexA7);
    check_a32("usat16 r0, #0, r1", Cpu::CortexA7);
    check_a32("usat16 r4, #15, r5", Cpu::CortexA7);
}

#[test]
fn a32_yield() {
    check_a32("yield", Cpu::CortexA7);
}

#[test]
fn a32_swp() {
    check_a32("swp r0, r1, [r2]", Cpu::Arm7Tdmi);
    check_a32("swpb r3, r4, [r5]", Cpu::Arm7Tdmi);
}

#[test]
fn a32_ldrexd_strexd() {
    check_a32("ldrexd r0, r1, [r2]", Cpu::CortexA7);
    check_a32("strexd r0, r2, r3, [r4]", Cpu::CortexA7);
}

#[test]
fn a32_pldw() {
    check_a32("pldw [r0]", Cpu::CortexA7);
    check_a32("pldw [r1, #100]", Cpu::CortexA7);
}

#[test]
fn a32_setend() {
    check_a32("setend be", Cpu::CortexA7);
    check_a32("setend le", Cpu::CortexA7);
}

#[test]
fn balign() {
    // .balign takes a byte count, not a power of two
    check_a32(".byte 0xff\n.balign 4\nmov r0, r0", Cpu::CortexA7);
    check_thumb(".byte 0xff\n.balign 2\nmovs r0, #0", Cpu::CortexM4);
    check_a32(".balign 4\nmov r0, r0", Cpu::CortexA7);
    check_a32(".byte 0xff\n.balign 4, 0xab\nmov r0, r0", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// Expression tests
// ---------------------------------------------------------------------------

#[test]
fn expr_label_plus_const() {
    // ADR with label + offset (used for Thumb interworking: set bit[0])
    check_a32("adr r0, 1f + 1\n1: nop", Cpu::CortexA7);
    check_a32("adr r0, 1f + 4\n1: nop", Cpu::CortexA7);
}

#[test]
fn expr_label_minus_const() {
    check_a32("nop\n1: adr r0, 1b - 4", Cpu::CortexA7);
}

#[test]
fn expr_label_diff_in_byte() {
    // .byte with label difference (used for TBB branch tables)
    check_a32("1:\nnop\n2:\n.byte (2b - 1b)\n.balign 4", Cpu::CortexA7);
}

#[test]
fn expr_label_diff_div() {
    // (label - label) / 2 — typical TBB table entry
    check_a32(
        "1:\nnop\nnop\n2:\n.byte (2b - 1b) / 2\n.balign 4",
        Cpu::CortexA7,
    );
}

#[test]
fn expr_word_with_label() {
    // .word with a label reference
    check_a32("1: nop\n.word 1b", Cpu::CortexA7);
}

#[test]
fn expr_word_arithmetic() {
    // .word with arithmetic on labels
    check_a32("1: nop\n2: nop\n.word 2b - 1b", Cpu::CortexA7);
}

#[test]
fn expr_mul() {
    check_a32(".word 3 * 4", Cpu::CortexA7);
    check_a32(".byte 5 * 2", Cpu::CortexA7);
}

#[test]
fn expr_complex() {
    // Parenthesized expressions
    check_a32(".word (2 + 3) * 4", Cpu::CortexA7);
    check_a32(".byte (10 - 2) / 4", Cpu::CortexA7);
}

#[test]
fn expr_branch_label_offset() {
    // B to label + offset
    check_a32("b 1f + 4\nnop\n1: nop\nnop", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// .fpu directive
// ---------------------------------------------------------------------------

#[test]
fn fpu_directive() {
    // .fpu directive should be accepted and not affect instruction encoding
    check_a32(".fpu vfpv3-d16\nnop", Cpu::CortexA7);
    check_a32(".fpu vfpv4-d16\nmov r0, #1", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// Negative register offset in memory operands
// ---------------------------------------------------------------------------

#[test]
fn ldr_negative_register_offset() {
    // LDR with -Rm (subtract register)
    check_a32("ldr r0, [r1, -r2]", Cpu::CortexA7);
    check_a32("ldr r0, [r1, -r2, lsl #2]", Cpu::CortexA7);
    check_a32("str r0, [r1, -r2]", Cpu::CortexA7);
    check_a32("ldrb r0, [r1, -r2]", Cpu::CortexA7);
    check_a32("ldrh r0, [r1, -r2]", Cpu::CortexA7);
}

#[test]
fn ldr_negative_register_pre_indexed() {
    check_a32("ldr r0, [r1, -r2]!", Cpu::CortexA7);
    check_a32("ldr r0, [r1, -r2, lsl #2]!", Cpu::CortexA7);
}

#[test]
fn ldr_negative_register_post_indexed() {
    check_a32("ldr r0, [r1], -r2", Cpu::CortexA7);
    check_a32("ldr r0, [r1], -r2, lsl #2", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// .thumb / .arm mid-stream ISA switching
// ---------------------------------------------------------------------------

#[test]
fn isa_switch_arm_to_thumb_and_back() {
    // Start in ARM, switch to Thumb, switch back to ARM
    check_a32(
        "nop\n.thumb\n.balign 2\nnop\n.arm\n.balign 4\nnop",
        Cpu::CortexA7,
    );
}

#[test]
fn isa_switch_thumb_to_arm() {
    // Two thumb nops (4 bytes) then switch to ARM for clean alignment
    check_thumb("nop\nnop\n.arm\nnop\n.thumb\nnop\nnop", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// Conditional assembly (.if / .else / .endif)
// ---------------------------------------------------------------------------

#[test]
fn if_true() {
    check_a32(".if 1\nmov r0, #1\n.endif", Cpu::CortexA7);
}

#[test]
fn if_false() {
    check_a32(".if 0\nmov r0, #1\n.endif\nnop", Cpu::CortexA7);
}

#[test]
fn if_else_true() {
    check_a32(
        ".if 1\nmov r0, #1\n.else\nmov r0, #2\n.endif",
        Cpu::CortexA7,
    );
}

#[test]
fn if_else_false() {
    check_a32(
        ".if 0\nmov r0, #1\n.else\nmov r0, #2\n.endif",
        Cpu::CortexA7,
    );
}

#[test]
fn if_nested() {
    check_a32(
        ".if 1\n.if 1\nmov r0, #1\n.endif\nmov r1, #2\n.endif",
        Cpu::CortexA7,
    );
}

#[test]
fn if_nested_false_outer() {
    // Outer false: nothing emitted
    check_a32(
        ".if 0\n.if 1\nmov r0, #1\n.endif\nmov r1, #2\n.endif\nnop",
        Cpu::CortexA7,
    );
}

#[test]
fn if_nested_false_inner() {
    // Inner false: only outer instruction emitted
    check_a32(
        ".if 1\n.if 0\nmov r0, #1\n.endif\nmov r1, #2\n.endif",
        Cpu::CortexA7,
    );
}

#[test]
fn if_with_labels() {
    check_a32(".if 1\n1: nop\nb 1b\n.endif", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// VFP tests
// ---------------------------------------------------------------------------

#[test]
fn vfp_vadd_f32() {
    check_a32(".fpu vfpv3-d16\nvadd.f32 s0, s1, s2", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvadd.f32 s10, s20, s30", Cpu::CortexA7);
}

#[test]
fn vfp_vadd_f64() {
    check_a32(".fpu vfpv3-d16\nvadd.f64 d0, d1, d2", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvadd.f64 d10, d5, d15", Cpu::CortexA7);
}

#[test]
fn vfp_vsub_f32() {
    check_a32(".fpu vfpv3-d16\nvsub.f32 s0, s1, s2", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvsub.f32 s31, s0, s1", Cpu::CortexA7);
}

#[test]
fn vfp_vsub_f64() {
    check_a32(".fpu vfpv3-d16\nvsub.f64 d0, d1, d2", Cpu::CortexA7);
}

#[test]
fn vfp_vmul_f32() {
    check_a32(".fpu vfpv3-d16\nvmul.f32 s0, s1, s2", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmul.f32 s15, s16, s17", Cpu::CortexA7);
}

#[test]
fn vfp_vmul_f64() {
    check_a32(".fpu vfpv3-d16\nvmul.f64 d0, d1, d2", Cpu::CortexA7);
}

#[test]
fn vfp_vdiv_f32() {
    check_a32(".fpu vfpv3-d16\nvdiv.f32 s0, s1, s2", Cpu::CortexA7);
}

#[test]
fn vfp_vdiv_f64() {
    check_a32(".fpu vfpv3-d16\nvdiv.f64 d0, d1, d2", Cpu::CortexA7);
}

#[test]
fn vfp_vabs_f32() {
    check_a32(".fpu vfpv3-d16\nvabs.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvabs.f32 s31, s30", Cpu::CortexA7);
}

#[test]
fn vfp_vabs_f64() {
    check_a32(".fpu vfpv3-d16\nvabs.f64 d0, d1", Cpu::CortexA7);
}

#[test]
fn vfp_vneg_f32() {
    check_a32(".fpu vfpv3-d16\nvneg.f32 s0, s1", Cpu::CortexA7);
}

#[test]
fn vfp_vneg_f64() {
    check_a32(".fpu vfpv3-d16\nvneg.f64 d0, d1", Cpu::CortexA7);
}

#[test]
fn vfp_vsqrt_f32() {
    check_a32(".fpu vfpv3-d16\nvsqrt.f32 s0, s1", Cpu::CortexA7);
}

#[test]
fn vfp_vsqrt_f64() {
    check_a32(".fpu vfpv3-d16\nvsqrt.f64 d0, d1", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_reg_single() {
    check_a32(".fpu vfpv3-d16\nvmov.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov.f32 s31, s0", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_reg_double() {
    check_a32(".fpu vfpv3-d16\nvmov.f64 d0, d1", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_imm_f32() {
    check_a32(".fpu vfpv3-d16\nvmov.f32 s0, #1.0", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov.f32 s0, #-1.0", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov.f32 s0, #0.5", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_imm_f64() {
    check_a32(".fpu vfpv3-d16\nvmov.f64 d0, #1.0", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov.f64 d0, #-1.0", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_core_to_single() {
    check_a32(".fpu vfpv3-d16\nvmov s0, r0", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov s1, r3", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov s31, r7", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_single_to_core() {
    check_a32(".fpu vfpv3-d16\nvmov r0, s0", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov r3, s1", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_core_pair_to_double() {
    check_a32(".fpu vfpv3-d16\nvmov d0, r0, r1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov d7, r2, r3", Cpu::CortexA7);
}

#[test]
fn vfp_vmov_double_to_core_pair() {
    check_a32(".fpu vfpv3-d16\nvmov r0, r1, d0", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmov r2, r3, d7", Cpu::CortexA7);
}

#[test]
fn vfp_vcmp_f32() {
    check_a32(".fpu vfpv3-d16\nvcmp.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcmp.f32 s0, #0", Cpu::CortexA7);
}

#[test]
fn vfp_vcmp_f64() {
    check_a32(".fpu vfpv3-d16\nvcmp.f64 d0, d1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcmp.f64 d0, #0", Cpu::CortexA7);
}

#[test]
fn vfp_vcmpe_f32() {
    check_a32(".fpu vfpv3-d16\nvcmpe.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcmpe.f32 s0, #0", Cpu::CortexA7);
}

#[test]
fn vfp_vcmpe_f64() {
    check_a32(".fpu vfpv3-d16\nvcmpe.f64 d0, d1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcmpe.f64 d0, #0", Cpu::CortexA7);
}

#[test]
fn vfp_vcvt_f32_f64() {
    check_a32(".fpu vfpv3-d16\nvcvt.f64.f32 d0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvt.f32.f64 s0, d1", Cpu::CortexA7);
}

#[test]
fn vfp_vcvt_int_float() {
    check_a32(".fpu vfpv3-d16\nvcvt.f32.s32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvt.f32.u32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvt.f64.s32 d0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvt.f64.u32 d0, s1", Cpu::CortexA7);
}

#[test]
fn vfp_vcvt_float_int() {
    check_a32(".fpu vfpv3-d16\nvcvt.s32.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvt.u32.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvt.s32.f64 s0, d1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvt.u32.f64 s0, d1", Cpu::CortexA7);
}

#[test]
fn vfp_vcvtr() {
    check_a32(".fpu vfpv3-d16\nvcvtr.s32.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvtr.u32.f32 s0, s1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvtr.s32.f64 s0, d1", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvcvtr.u32.f64 s0, d1", Cpu::CortexA7);
}

#[test]
fn vfp_vldr_f32() {
    check_a32(".fpu vfpv3-d16\nvldr s0, [r0]", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvldr s0, [r0, #4]", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvldr s0, [r0, #-4]", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvldr s0, [r0, #1020]", Cpu::CortexA7);
}

#[test]
fn vfp_vldr_f64() {
    check_a32(".fpu vfpv3-d16\nvldr d0, [r0]", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvldr d0, [r0, #8]", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvldr d0, [r0, #-8]", Cpu::CortexA7);
}

#[test]
fn vfp_vstr_f32() {
    check_a32(".fpu vfpv3-d16\nvstr s0, [r0]", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvstr s0, [r0, #4]", Cpu::CortexA7);
}

#[test]
fn vfp_vstr_f64() {
    check_a32(".fpu vfpv3-d16\nvstr d0, [r0]", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvstr d0, [r0, #8]", Cpu::CortexA7);
}

#[test]
fn vfp_vpush_single() {
    check_a32(".fpu vfpv3-d16\nvpush {s0}", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvpush {s0-s3}", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvpush {s16-s31}", Cpu::CortexA7);
}

#[test]
fn vfp_vpush_double() {
    check_a32(".fpu vfpv3-d16\nvpush {d0}", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvpush {d0-d7}", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvpush {d8-d15}", Cpu::CortexA7);
}

#[test]
fn vfp_vpop_single() {
    check_a32(".fpu vfpv3-d16\nvpop {s0}", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvpop {s0-s3}", Cpu::CortexA7);
}

#[test]
fn vfp_vpop_double() {
    check_a32(".fpu vfpv3-d16\nvpop {d0}", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvpop {d0-d7}", Cpu::CortexA7);
}

#[test]
fn vfp_vmrs() {
    check_a32(".fpu vfpv3-d16\nvmrs r0, fpscr", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmrs APSR_nzcv, fpscr", Cpu::CortexA7);
}

#[test]
fn vfp_vmsr() {
    check_a32(".fpu vfpv3-d16\nvmsr fpscr, r0", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvmsr fpscr, r3", Cpu::CortexA7);
}

#[test]
fn vfp_conditional() {
    check_a32(".fpu vfpv3-d16\nvaddeq.f32 s0, s1, s2", Cpu::CortexA7);
    check_a32(".fpu vfpv3-d16\nvsubne.f64 d0, d1, d2", Cpu::CortexA7);
}

// ---------------------------------------------------------------------------
// Local label 0b/0f (disambiguate from binary literal prefix)
// ---------------------------------------------------------------------------

#[test]
fn local_label_zero_backward() {
    // 0b must be parsed as local label 0 backward, not binary literal prefix
    check_a32("0:\nmov r0, pc\nadr r1, 0b", Cpu::CortexA7);
    check_thumb("0:\nmov r0, pc\nadr.w r1, 0b", Cpu::CortexM4);
}

#[test]
fn local_label_zero_forward() {
    check_a32("adr r0, 0f\n0: nop", Cpu::CortexA7);
    check_thumb("adr.w r0, 0f\n0: nop", Cpu::CortexM4);
}

// ---------------------------------------------------------------------------
// Literal pool (LDR Rd, =expr)
// ---------------------------------------------------------------------------

#[test]
fn ldr_pool_constant_a32() {
    check_a32("ldr r0, =0x12345678\n.pool", Cpu::CortexA7);
}

#[test]
fn ldr_pool_constant_thumb() {
    check_thumb("ldr r0, =0x12345678\n.pool", Cpu::CortexM4);
}

#[test]
fn ldr_pool_local_label_a32() {
    check_a32("ldr r0, =1f\nb 2f\n1: nop\n2:\n.pool", Cpu::CortexA7);
}

#[test]
fn ldr_pool_local_label_thumb() {
    check_thumb("ldr r0, =1f\nb 2f\n1: nop\n2:\n.pool", Cpu::CortexM4);
}

#[test]
fn ldr_pool_symbol_a32() {
    check_a32(
        "ldr r0, =mydata\nnop\nmydata: .word 42\n.pool",
        Cpu::CortexA7,
    );
}

#[test]
fn ldr_pool_auto_flush_a32() {
    // Pool auto-flushed at end of section (no explicit .pool)
    check_a32("ldr r0, =0xDEADBEEF", Cpu::CortexA7);
}

#[test]
fn ldr_pool_auto_flush_thumb() {
    check_thumb("ldr r0, =0xDEADBEEF", Cpu::CortexM4);
}

#[test]
fn ldr_pool_multiple_a32() {
    check_a32(
        "ldr r0, =0x11111111\nldr r1, =0x22222222\n.pool",
        Cpu::CortexA7,
    );
}

#[test]
fn ldr_pool_conditional_a32() {
    check_a32("ldreq r0, =0xABCD0000\n.pool", Cpu::CortexA7);
}

#[test]
fn ldr_pool_with_adr_a32() {
    // User's original snippet pattern: ldr + adr + branch + labels
    check_a32(
        "ldr r0, =1f\nadr r1, 1f\nb 2f\n1: nop\n2:\n.pool",
        Cpu::CortexA7,
    );
}

#[test]
fn ldr_pool_with_adr_thumb() {
    check_thumb(
        "ldr r0, =1f\nadr.w r1, 1f\nb 2f\n1: nop\n2:\n.pool",
        Cpu::CortexM4,
    );
}

#[test]
fn ldr_pool_high_reg_thumb() {
    // High register → wide encoding in Thumb
    check_thumb("ldr r8, =0x12345678\n.pool", Cpu::CortexM4);
}

#[test]
fn ldr_pool_large_const_a32() {
    // Constant that can't be expressed as MOV/MVN modified immediate
    check_a32("ldr r0, =0x12340000\n.pool", Cpu::CortexA7);
}

#[test]
fn ldr_pool_ltorg_a32() {
    // .ltorg is an alias for .pool
    check_a32("ldr r0, =0xFF00FF00\n.ltorg", Cpu::CortexA7);
}

#[test]
fn thumb_ldrex_add_strex_sequence() {
    let src = "\
        ldrex r1, [r0]
        add r1, r1, #10
        strex r2, r1, [r0]
    ";
    check_thumb(src, Cpu::CortexM4);
}

#[test]
fn a32_ldrex_add_strex_sequence() {
    let src = "\
        ldrex r1, [r0]
        add r1, r1, #10
        strex r2, r1, [r0]
    ";
    check_a32(src, Cpu::CortexA7);
}

// --- Thumb narrow vs wide: set_flags correctness ---
// In unified syntax, narrow Thumb data-processing encodings implicitly set flags.
// Instructions without S suffix must use wide encoding (except inside IT blocks).

#[test]
fn thumb_add_no_s_uses_wide() {
    // add (no S) with low regs and small imm must use wide encoding
    check_thumb("add r0, r1, #3", Cpu::CortexM4);
    check_thumb("add r2, r2, #100", Cpu::CortexM4);
    check_thumb("add r0, r1, r2", Cpu::CortexM4);
}

#[test]
fn thumb_adds_uses_narrow() {
    // adds (with S) should use narrow encoding when possible
    check_thumb("adds r0, r1, #3", Cpu::CortexM4);
    check_thumb("adds r2, r2, #100", Cpu::CortexM4);
    check_thumb("adds r2, #200", Cpu::CortexM4);
    check_thumb("adds r0, r1, r2", Cpu::CortexM4);
}

#[test]
fn thumb_sub_no_s_uses_wide() {
    check_thumb("sub r0, r1, #3", Cpu::CortexM4);
    check_thumb("sub r2, r2, #100", Cpu::CortexM4);
    check_thumb("sub r0, r1, r2", Cpu::CortexM4);
}

#[test]
fn thumb_subs_uses_narrow() {
    check_thumb("subs r0, r1, #3", Cpu::CortexM4);
    check_thumb("subs r2, r2, #100", Cpu::CortexM4);
    check_thumb("subs r0, r1, r2", Cpu::CortexM4);
}

#[test]
fn thumb_alu_no_s_uses_wide() {
    check_thumb("and r0, r0, r1", Cpu::CortexM4);
    check_thumb("orr r0, r0, r1", Cpu::CortexM4);
    check_thumb("eor r0, r0, r1", Cpu::CortexM4);
    check_thumb("bic r0, r0, r1", Cpu::CortexM4);
    check_thumb("adc r0, r0, r1", Cpu::CortexM4);
    check_thumb("sbc r0, r0, r1", Cpu::CortexM4);
}

#[test]
fn thumb_alu_with_s_uses_narrow() {
    check_thumb("ands r0, r0, r1", Cpu::CortexM4);
    check_thumb("orrs r0, r0, r1", Cpu::CortexM4);
    check_thumb("eors r0, r0, r1", Cpu::CortexM4);
    check_thumb("bics r0, r0, r1", Cpu::CortexM4);
    check_thumb("adcs r0, r0, r1", Cpu::CortexM4);
    check_thumb("sbcs r0, r0, r1", Cpu::CortexM4);
}

#[test]
fn thumb_shift_no_s_uses_wide() {
    check_thumb("lsl r0, r1, #4", Cpu::CortexM4);
    check_thumb("lsr r0, r1, #4", Cpu::CortexM4);
    check_thumb("asr r0, r1, #4", Cpu::CortexM4);
}

#[test]
fn thumb_shift_with_s_uses_narrow() {
    check_thumb("lsls r0, r1, #4", Cpu::CortexM4);
    check_thumb("lsrs r0, r1, #4", Cpu::CortexM4);
    check_thumb("asrs r0, r1, #4", Cpu::CortexM4);
}

#[test]
fn thumb_mov_no_s_imm_uses_wide() {
    check_thumb("mov r0, #42", Cpu::CortexM4);
}

#[test]
fn thumb_movs_imm_uses_narrow() {
    check_thumb("movs r0, #42", Cpu::CortexM4);
}

#[test]
fn thumb_neg_no_s_uses_wide() {
    check_thumb("neg r0, r1", Cpu::CortexM4);
}

#[test]
fn thumb_negs_uses_narrow() {
    check_thumb("negs r0, r1", Cpu::CortexM4);
}

// ---------------------------------------------------------------------------
// Base addresses
// ---------------------------------------------------------------------------

#[test]
fn a32_base_absolute_labels() {
    for base in [0, 0x0800_0000, 0x2000_0000] {
        check_a32_base("1: nop\n.word 1b", Cpu::CortexA7, base);
        check_a32_base(".word 1f\n1: nop", Cpu::CortexA7, base);
    }
}

#[test]
fn thumb_base_absolute_labels() {
    for base in [0, 0x0800_0000, 0x2000_0000] {
        check_thumb_base("nop\n1: nop\n.word 1b", Cpu::CortexM4, base);
        check_thumb_base(".word 1f\n1: nop", Cpu::CortexM4, base);
    }
}

#[test]
fn a32_base_ldr_pool_label() {
    check_a32_base(
        "ldr r0, =target\nb 1f\n1: nop\ntarget: .word 42\n.pool",
        Cpu::CortexA7,
        0x0800_0000,
    );
}

#[test]
fn thumb_base_ldr_pool_label() {
    check_thumb_base(
        "ldr r0, =target\nb 1f\n1: nop\nnop\ntarget: .word 42\n.pool",
        Cpu::CortexM4,
        0x0800_0000,
    );
    check_thumb_base(
        "ldr r0, =target\nb 1f\n1: nop\nnop\ntarget: .word 42\n.pool",
        Cpu::CortexM4,
        0x2000_0000,
    );
}

#[test]
fn a32_base_equ_label() {
    check_a32_base(
        ".equ FOO, target\n.word FOO\n.word target\nnop\ntarget: .word 1",
        Cpu::CortexA7,
        0x0800_0000,
    );
}

#[test]
fn base_local_labels_resolve_to_absolute_addresses() {
    let source = "1: nop\n.word 1b\n.word 1f\n1: nop";
    check_a32_base(source, Cpu::CortexA7, 0x0800_0000);
    check_thumb_base(
        "nop\n1: nop\n.word 1b\n.word 1f\n1: nop",
        Cpu::CortexM4,
        0x0800_0000,
    );
}

#[test]
fn base_keeps_relative_encodings_unchanged() {
    let a32 = "b target\nbl target\nadr r0, target\nldr r1, target\nnop\nnop\ntarget: nop";
    for base in [0, 0x0800_0000, 0x2000_0000] {
        check_a32_base(a32, Cpu::CortexA7, base);
    }

    let thumb = "b target\nbl target\nadr r0, target\nnop\nnop\ntarget: nop";
    for base in [0, 0x0800_0000, 0x2000_0000] {
        check_thumb_base(thumb, Cpu::CortexM4, base);
    }
}

#[test]
fn base_section_references_use_section_base() {
    let a32 = ".word mydata\n.section .data\nmydata: .word 7";
    check_a32_base_sections(a32, Cpu::CortexA7, 0x0800_0000, &[(".data", 0x2000_0000)]);

    let thumb = ".word mydata\n.section .data\nmydata: .word 7";
    check_thumb_base_sections(thumb, Cpu::CortexM4, 0x0800_0000, &[(".data", 0x2000_0000)]);
}

#[test]
fn base_address_is_exposed_on_symbols_and_sections() {
    let source = ".syntax unified\n.arm\nstart: nop\nnext: nop\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_base_address(0x0800_0000);
    let output = assemble(source, &config).unwrap();

    assert_eq!(output.sections[0].base_address, 0x0800_0000);
    assert_eq!(output.symbol_address("start"), Some(0x0800_0000));
    assert_eq!(output.symbol_address("next"), Some(0x0800_0004));
    assert_eq!(output.symbol_address("missing"), None);
}

#[test]
fn base_address_overflow_is_rejected() {
    let source = ".syntax unified\n.arm\n.word 0x11111111\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_base_address(0xFFFF_FFFC);
    let error = assemble(source, &config).unwrap_err();
    assert!(
        error.message.contains("end at or past 2^32"),
        "unexpected error: {error}"
    );

    let source = ".syntax unified\n.arm\n.word 0\nlabel: nop\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_base_address(0xFFFF_FFFC);
    let error = assemble(source, &config).unwrap_err();
    assert!(
        error.message.contains("end at or past 2^32"),
        "unexpected error: {error}"
    );
}

#[test]
fn unaligned_base_addresses_are_rejected() {
    let source = ".syntax unified\n.thumb\nldr r0, =0x12345678\n.pool\n";
    for base in [0x2000_0002, 0x2000_0001, 0x0000_0003] {
        let config = AsmConfig::arm(Cpu::CortexM4, Isa::Thumb).with_base_address(base);
        let error = assemble(source, &config).unwrap_err();
        assert!(
            error.message.contains("4-byte aligned"),
            "base {base:#x}: unexpected error: {error}"
        );
    }

    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_section_base(".data", 0x2000_0002);
    let error = assemble(".syntax unified\n.arm\nnop\n", &config).unwrap_err();
    assert!(
        error.message.contains("4-byte aligned"),
        "unexpected error: {error}"
    );
}

#[test]
fn top_of_address_space_pc_wraps_without_panicking() {
    let source = ".syntax unified\n.arm\ntarget: b target\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_base_address(0xFFFF_FFF8);
    let output = assemble(source, &config).unwrap();
    assert_eq!(output.text_bytes(), &[0xFE, 0xFF, 0xFF, 0xEA]);

    let source = ".syntax unified\n.thumb\ntarget: b target\n";
    let config = AsmConfig::arm(Cpu::CortexM4, Isa::Thumb).with_base_address(0xFFFF_FFFC);
    let output = assemble(source, &config).unwrap();
    assert_eq!(output.text_bytes(), &[0xFE, 0xE7]);
}

#[test]
fn cross_section_branch_reports_out_of_range() {
    let source = ".syntax unified\n.arm\nb datalabel\n.section .data\ndatalabel: .word 0\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_section_base(".data", 0x8000_0000);
    let error = assemble(source, &config).unwrap_err();
    assert!(
        error.message.contains("out of range"),
        "unexpected error: {error}"
    );
}

#[test]
fn blx_rejects_out_of_range_and_misaligned_targets() {
    let source = ".syntax unified\n.arm\nblx datalabel\n.section .data\ndatalabel: .word 0\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_section_base(".data", 0x8000_0000);
    let error = assemble(source, &config).unwrap_err();
    assert!(
        error.message.contains("BLX target out of range"),
        "unexpected error: {error}"
    );

    let source = ".syntax unified\n.arm\nblx target\n.byte 0\ntarget: nop\n";
    let error = assemble(source, &AsmConfig::arm(Cpu::CortexA7, Isa::A32)).unwrap_err();
    assert!(
        error.message.contains("BLX target not halfword-aligned"),
        "unexpected error: {error}"
    );
}

#[test]
fn section_data_symbol_address_uses_section_base() {
    let source = ".syntax unified\n.arm\n.section .data\nmydata: .word 7\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_section_base(".data", 0x2000_0000);
    let output = assemble(source, &config).unwrap();
    let data = output.sections.iter().find(|s| s.name == ".data").unwrap();
    assert_eq!(data.base_address, 0x2000_0000);
    assert_eq!(output.symbol_address("mydata"), Some(0x2000_0000));
}

#[test]
fn arm_rejects_base_addresses_above_32_bits() {
    let source = ".syntax unified\n.arm\nnop\n";
    let config = AsmConfig::arm(Cpu::CortexA7, Isa::A32).with_base_address(0x1_0000_0000);
    let error = assemble(source, &config).unwrap_err();
    assert!(
        error.message.contains("ARM 32-bit address space"),
        "unexpected error: {error}"
    );
}

// ---------------------------------------------------------------------------
// LLVM conventions: load/store multiple, literal constants, alignment
// ---------------------------------------------------------------------------

fn check_arm_error(source: &str, cpu: Cpu, isa: Isa, needle: &str) {
    let directive = match isa {
        Isa::Thumb => ".thumb",
        Isa::A32 => ".arm",
    };
    let full_source = format!(".syntax unified\n{directive}\n{source}\n");
    match assemble(&full_source, &AsmConfig::arm(cpu, isa)) {
        Ok(output) => panic!(
            "expected an error containing {needle:?} for {source:?}, got {:02x?}",
            output.text_bytes()
        ),
        Err(error) => assert!(
            error.message.contains(needle),
            "expected an error containing {needle:?} for {source:?}, got: {error}"
        ),
    }
}

#[test]
fn thumb_single_register_multiples_use_ldr_str() {
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "push {r8}",
        "pop {r8}",
        "push {lr}",
        "pop {pc}",
        "push {r0}",
        "pop {r7}",
        "push.w {r4}",
        "pop.w {r4}",
        "push.w {r4, r5}",
        "ldmia sp!, {lr}",
        "stmdb sp!, {lr}",
        "stmdb sp!, {r4}",
        "ldmia sp!, {r4}",
        "stmfd sp!, {r0, r3}",
        "ldmfd sp!, {r0, r3}",
        "ldm r8!, {r1}",
        "stmdb r0!, {r1}",
        "stmdb r8!, {r1}",
        "ldmia.w r0!, {r1}",
        "ldm r0!, {r1}",
        "stmia r8!, {r1}",
        "ldmdb r0!, {r1}",
    ] {
        batch.add(source, Cpu::CortexM4);
    }
    batch.check();
}

#[test]
fn thumb_ldm_stm_write_back_matches_the_encoding() {
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        // Without `!` the 16-bit LDM only fits when the base is in the list,
        // and the 16-bit STM never fits.
        "ldm r0, {r1}",
        "ldm r0, {r0, r1}",
        "ldm r0!, {r1, r2}",
        "stm r0, {r1}",
        "stm r0, {r1, r2}",
        "stm r0!, {r1, r2}",
        "ldmia sp, {r0, r1}",
    ] {
        batch.add(source, Cpu::CortexM4);
    }
    batch.check();
    check_arm_error(
        "ldm r0!, {r0, r1}",
        Cpu::CortexM4,
        Isa::Thumb,
        "base register in register list",
    );
    check_arm_error(
        "ldm r8!, {r1, r8}",
        Cpu::CortexM4,
        Isa::Thumb,
        "base register in register list",
    );
    check_arm_error(
        "stm r0!, {r1, pc}",
        Cpu::CortexM4,
        Isa::Thumb,
        "PC not allowed",
    );
}

#[test]
fn ldr_constants_become_moves_when_they_fit() {
    let values = [
        "0",
        "0xff",
        "0x100",
        "0x1ff",
        "0xff00",
        "0xffff",
        "0x10000",
        "0x12345",
        "0xff000000",
        "0xffffff00",
        "0xfffffffe",
        "0x00ff00ff",
        "0xab00ab00",
        "0x11111111",
        "-1",
        "-256",
        "-257",
        "0x80000000",
    ];
    for (isa, cpu) in [
        (Isa::Thumb, Cpu::CortexM4),
        (Isa::A32, Cpu::CortexA7),
        (Isa::A32, Cpu::Arm7Tdmi),
        (Isa::Thumb, Cpu::Arm7Tdmi),
    ] {
        let mut source = String::new();
        for value in values {
            source.push_str(&format!("ldr r0, ={value}\nldr r1, ={value}\n"));
        }
        source.push_str(".pool\n");
        check(isa, &source, cpu, 0, &[]);
    }
    check_thumb(
        "ldr r8, =0xff\nldr.w r1, =0xff\nldr sp, =0xff\n.pool",
        Cpu::CortexM4,
    );
    check_a32(
        "ldrne r0, =0xff\nldr sp, =0xff\nldr pc, =0xff\n.pool",
        Cpu::CortexA7,
    );
    check_thumb("it ne\nldrne r0, =0xff\n.pool", Cpu::CortexM4);
    // Only constants known at that point qualify.
    check_thumb(
        ".equ K, 0xff\nldr r0, =K\nldr r1, =L\n.pool\n.equ L, 0xff",
        Cpu::CortexM4,
    );
    check_a32("ldr r0, =label\n.pool\nlabel: nop", Cpu::CortexA7);
}

#[test]
fn literal_pool_zero_offset_is_positive() {
    check_a32("ldr r0, =0x12345678\n.byte 1\n.pool", Cpu::CortexA7);
    check_a32(
        "ldr r0, =0x11111111\nldr r1, =0x22222222\n.pool",
        Cpu::CortexA7,
    );
}

#[test]
fn code_alignment_is_filled_with_nops() {
    for padding in 1..=15 {
        let bytes = vec!["0xab"; 16 - padding].join(", ");
        let source = format!(".byte {bytes}\n.balign 16\nnop");
        check_a32(&source, Cpu::CortexA7);
        check_a32(&source, Cpu::Arm7Tdmi);
        check_thumb(&source, Cpu::CortexM4);
        check_thumb(&source, Cpu::Arm7Tdmi);
    }
    check_a32("nop\n.p2align 4\nnop", Cpu::CortexA7);
    check_thumb("nop\n.align 3\nnop", Cpu::CortexM4);
    // An explicit fill, a data section, and a maximum skip.
    check_a32(".byte 1\n.balign 4, 0xaa\nnop", Cpu::CortexA7);
    check_a32(
        ".byte 1\n.p2align 2,,2\nnop\n.byte 1\n.p2align 2,,3\nnop",
        Cpu::CortexA7,
    );
    check_a32_base_sections(
        "nop\n.section .rodata,\"a\"\n.byte 1\n.balign 8\n.byte 2\n.text\nnop",
        Cpu::CortexA7,
        0,
        &[(".rodata", 0x1000)],
    );
    check_a32_base_sections(
        "nop\n.section .init,\"ax\",%progbits\n.byte 1\n.balign 8\nnop\n.text\nnop",
        Cpu::CortexA7,
        0,
        &[(".init", 0x1000)],
    );
}

#[test]
fn llvm_lexical_conventions() {
    check_a32("mov r0, #1 ; mov r1, #2 @ comment", Cpu::CortexA7);
    check_a32("# line comment\nmov r0, #010", Cpu::CortexA7);
    check_a32(
        "mov r0, #'A'\nmov r1, #'\\n'\nmov r2, #'\\0'\nmov r3, #'\\''\nmov r4, #'\\\\'",
        Cpu::CortexA7,
    );
    check_a32(
        ".word (1 << 4) | 3, 7 % 3, ~0, 1 < 2, 2 == 2, 1 && 2, 0 || 3, -7 / 2, 5 >> 1\n\
         .word 0xff & 0x0f, 1 ^ 3, 3 < 2 == 0, 1 + 2 & 3, !0, !5, 2 != 2, 1 <> 2",
        Cpu::CortexA7,
    );
    check_a32(
        ".equ K, 5\nmov r0, #K\nmov r1, #K+1\nJ = 3\nmov r2, #J * 2\nmov r3, #(1 << 4)",
        Cpu::CortexA7,
    );
    check_a32(".set K, 1\n.set K, K + 1\nmov r0, #K", Cpu::CortexA7);
    check_a32(".word 0xffffffffffffffff, -1", Cpu::CortexA7);
}

#[test]
fn llvm_data_directives() {
    check_a32(
        ".ascii \"a\\101\\x42\\n\", \"c\"\n.asciz \"a\", \"b\"\n.string \"s\"\n\
         .quad 1, -1\n.8byte 2\n.fill 2, 3, 0x41\n.fill 3\n.fill 1, 9, -1\n.zero 3\n\
         .space 2, 0x55\n.skip 1\n.int 5\n.long 6\n.4byte 7\n.short 8\n.hword 9\n.2byte 10\n\
         .byte -128, 255\n.balign 4",
        Cpu::CortexA7,
    );
}

#[test]
fn llvm_symbol_and_section_directives() {
    check_a32(
        ".global a, b\n.weak w\n.type a, %function\n.size a, 4\n.Lloop: a: b: w: nop\nb .Lloop",
        Cpu::CortexA7,
    );
    check_a32(
        ".rept 3\nnop\n.endr\n.rept 2\n.rept 2\nadd r0, r0, #1\n.endr\n.endr",
        Cpu::CortexA7,
    );
    check_a32(".code 16\nnop\n.code 32\nnop", Cpu::CortexA7);
    check_a32(
        "nop\n.section .note.GNU-stack,\"\",%progbits\n.text\nnop\n.end\nthis is ignored",
        Cpu::CortexA7,
    );
}

#[test]
fn llvm_rejects_what_this_assembler_rejects() {
    check_arm_error(".half 7", Cpu::CortexA7, Isa::A32, "unknown directive");
    check_arm_error(
        ".macro m\n.endm",
        Cpu::CortexA7,
        Isa::A32,
        "unknown directive",
    );
    check_arm_error(".balign 3", Cpu::CortexA7, Isa::A32, "power of 2");
    check_arm_error(".byte 256", Cpu::CortexA7, Isa::A32, "out of range");
    check_arm_error(".short -32769", Cpu::CortexA7, Isa::A32, "out of range");
    check_arm_error(
        ".arm\nnop",
        Cpu::CortexM4,
        Isa::Thumb,
        "does not support ARM mode",
    );
    check_arm_error(
        ".code 32\nnop",
        Cpu::CortexM4,
        Isa::Thumb,
        "does not support ARM mode",
    );
    check_arm_error("mov r0, #K\n.equ K, 5", Cpu::CortexA7, Isa::A32, "");
    check_arm_error(
        "mov r0, #08",
        Cpu::CortexA7,
        Isa::A32,
        "invalid numeric literal",
    );
    check_arm_error(
        "mov r0, #'ab'",
        Cpu::CortexA7,
        Isa::A32,
        "exactly one character",
    );
    check_arm_error(".ascii \"open", Cpu::CortexA7, Isa::A32, "unterminated");
    check_arm_error("/* open", Cpu::CortexA7, Isa::A32, "unterminated");
    check_arm_error(".word 1 / 0", Cpu::CortexA7, Isa::A32, "division by zero");
    check_arm_error("a: nop\na: nop", Cpu::CortexA7, Isa::A32, "already defined");
    check_arm_error(".rept 2\nnop", Cpu::CortexA7, Isa::A32, ".endr");
    let error = assemble(
        ".syntax unified\n.thumb\nnop\n",
        &AsmConfig::arm(Cpu::CortexM4, Isa::A32),
    )
    .unwrap_err();
    assert!(
        error.message.contains("does not support ARM mode"),
        "{error}"
    );
}

#[test]
fn llvm_immediate_aliases_and_preferred_thumb_forms() {
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "add r0, r1, #-1",
        "add r0, r1, #0xffffffff",
        "add r0, r1, #-256",
        "add r0, r1, #0xfff",
        "sub r0, r1, #0xfff",
        "sub r0, r1, #-1",
        "add r0, r0, #-1",
        "add r0, #-8",
        "add r0, r1, #0xffffff00",
        "adds r0, r1, #-1",
        "subs r0, r1, #-1",
        "subs r0, #-8",
        "subs r0, r0, #-8",
        "adds r0, #-1",
        "adds r0, r1, #-256",
        "adc r0, r1, #-256",
        "sbc r0, r1, #-256",
        "and r0, r1, #-256",
        "bic r0, r1, #-256",
        "orr r0, r1, #-256",
        "orn r0, r1, #-256",
        "orr r0, r1, #-0x1001",
        "cmp r0, #-8",
        "cmn r0, #-8",
        "cmp r0, #-1",
        "cmn r0, #4",
        "cmn r0, #255",
        "cmn r0, r1",
        "mov r0, #-8",
        "mvn r0, #-8",
        "mov r0, #-1",
        "mov r0, #255",
        "mov r0, #256",
        "mov r8, #0x1000",
        "mov r0, #0xff00",
        "mov r0, #0xffff",
        "mov r0, #0x10000",
        "movs r0, #256",
        "mov.w r0, #256",
        "add r0, pc, #4",
        "add r0, pc, #256",
        "add r0, pc, #-4",
        "sub r0, pc, #4",
        "add r0, sp, #0xfff",
        "add sp, sp, #0xfff",
        "add sp, #-4",
        "sub sp, sp, #-256",
        "subw r0, r1, #1",
        "addw r0, r1, #0xfff",
        "subw r0, pc, #4",
        "add r0, r1",
        "add r0, r0, r1",
        "add r0, r1, r0",
        "adds r0, r1",
        "add sp, r0, sp",
        "rsbs r0, r1, #0",
        "ldrsh r0, [r1, r2]",
        "ldrsb r7, [r6, r5]",
        "ldrsb r0, [r1, r8]",
        "ldr r0, [r1, #4]!",
        "ldr r0, [r1], #4",
        "ldr r0, [r1], #-4",
        "str r0, [r1, #4]!",
        "strb r0, [r1], #1",
        "ldrh r0, [r1, #2]!",
        "ldrsb r0, [r1], #1",
        "ldr r0, [sp, #4]!",
        "bkpt",
        "udf #0",
        "udf #255",
        "udf.w #0x1234",
        "yield",
        "yield.w",
        "wfe.w",
        "wfi.w",
        "sev.w",
    ] {
        batch.add(source, Cpu::CortexM4);
    }
    batch.check();
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "mov r0, #0x1234",
        "mov r0, #-1",
        "add r0, r0, #-1",
        "cmp r0, #-1",
        "and r0, r0, #0xfffffffe",
        "sub r0, r1, #-4",
        "adc r0, r1, #-1",
        "sbc r0, r1, #-1",
        "bic r0, r1, #-256",
        "add r0, pc, #-256",
        "ror r0, r1, #0",
        "bkpt",
        "udf #0",
        "udf #0xabcd",
        "mov r0, #-0x1001",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    check_a32("mov r0, #-1\nmov r1, #-0x1001\nbkpt", Cpu::Arm7Tdmi);
    // LLVM rejects Thumb ROR #0; its encoding would mean RRX, so it is
    // assembled as the MOV it denotes.
    let output = assemble(
        ".syntax unified\n.thumb\nror r0, r1, #0\n",
        &AsmConfig::arm(Cpu::CortexM4, Isa::Thumb),
    )
    .unwrap();
    assert_eq!(output.text_bytes(), [0x08, 0x46]); // mov r0, r1
    check_arm_error(
        "ldr r0, [r1, -r2]",
        Cpu::CortexM4,
        Isa::Thumb,
        "register offsets",
    );
    check_arm_error(
        "ldr r0, [r1], r2",
        Cpu::CortexM4,
        Isa::Thumb,
        "register offsets",
    );
    check_arm_error(
        "ldr r0, [r1, r2, lsl #4]",
        Cpu::CortexM4,
        Isa::Thumb,
        "LSL #0..#3",
    );
}

#[test]
fn thumb_branches_and_literals_relax_like_llvm() {
    for source in [
        "b 1f\n.space 2046\n1: nop",
        "b 1f\n.space 2050\n1: nop",
        "beq 1f\n.space 256\n1: nop",
        "beq 1f\n.space 260\n1: nop",
        "1: nop\n.space 2044\nb 1b",
        "1: nop\n.space 254\nbeq 1b",
        "cbz r0, 1f\n1: nop",
        "cbz r0, 1f\n.space 126\n1: nop",
        "ldr r0, 1f\n.space 2\n1: .word 0",
        "ldr r0, 1f\n.space 4\n1: .word 0",
        "nop\nldr r0, 1f\n.space 1018\n1: .word 0",
        "1: .word 0\nldr r0, 1b",
        "ldrb r0, 1f\n1: .word 0",
        "ldrh r0, 1f\n1: .word 0",
        "ldrsb r0, 1f\n1: .word 0",
        "ldrsh r0, 1f\n1: .word 0",
        "1: .word 0\nldrsh r1, 1b",
        "1: nop\nadr r0, 1b",
        "adr r0, 1f\nnop\n1: .word 0",
        "b 1f\n.space 2050\n1: nop\nb 1b\nbeq 1b\nldr r0, 1b\nadr r1, 1b\n.word 0",
    ] {
        check_thumb(source, Cpu::CortexM4);
    }
    check_a32(
        "ldrb r0, 1f\nldrsb r1, 1f\nldrsh r2, 1f\n1: .word 0",
        Cpu::CortexA7,
    );
}

#[test]
fn shift_and_immediate_edges_match_llvm() {
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "mov r0, r1, lsr #0",
        "mov r0, r1, asr #0",
        "mov r0, r1, ror #0",
        "mov r0, r1, lsr #32",
        "mov r0, r1, asr #32",
        "lsr r0, r1, #0",
        "asr r0, r1, #0",
        "lsr r0, r1, #32",
        "add r0, r1, r2, lsr #32",
        "add r0, r1, r2, ror #0",
        "ldr r0, [r1, r2, asr #0]",
        "ldr r0, [r1, r2, ror #0]",
        "ldr r0, [r1, r2, lsr #32]",
        "pkhtb r0, r1, r2, asr #32",
        "ssat r0, #32, r1",
        "ssat r0, #8, r1, asr #32",
        "usat r0, #0, r1",
        "svc #0xffffff",
        "bkpt #0xffff",
        "dmb #15",
        "mov r0, #0x100000000",
        "mov r0, #-0x80000001",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "lsrs r0, r1, #32",
        "asrs r0, r1, #32",
        "add r0, r1, r2, lsl #0",
        "adds r0, r1, r2, lsl #0",
        "tbb [r0, r1]",
        "tbh [r0, r1, lsl #1]",
        "dsb #15",
    ] {
        batch.add(source, Cpu::CortexM4);
    }
    batch.check();

    for (isa, source) in [
        (Isa::A32, "mov r0, r1, lsl #32"),
        (Isa::A32, "mov r0, r1, lsr #33"),
        (Isa::A32, "mov r0, r1, ror #32"),
        (Isa::A32, "lsl r0, r1, #32"),
        (Isa::A32, "ror r0, r1, #32"),
        (Isa::A32, "add r0, r1, r2, lsl #32"),
        (Isa::A32, "ldr r0, [r1, r2, lsl #32]"),
        (Isa::A32, "pkhbt r0, r1, r2, lsl #32"),
        (Isa::A32, "svc #0x1000000"),
        (Isa::A32, "bkpt #0x10000"),
        (Isa::A32, "ssat r0, #33, r1"),
        (Isa::A32, "ssat r0, #0, r1"),
        (Isa::A32, "usat r0, #32, r1"),
        (Isa::A32, "ssat16 r0, #17, r1"),
        (Isa::A32, "usat16 r0, #16, r1"),
        (Isa::A32, "dmb #16"),
        (Isa::A32, "mrs r0, cpsr_x"),
        (Isa::A32, "ldr r0, [r1, #0x100000004]"),
        (Isa::A32, "bfc r0, #0, #0x7fff"),
        (Isa::A32, "bfi r0, r1, #4, #29"),
        (Isa::A32, "ubfx r0, r1, #31, #2"),
        (Isa::Thumb, "lsls r0, r1, #32"),
        (Isa::Thumb, "lsrs r0, r1, #0"),
        (Isa::Thumb, "asrs r0, r1, #33"),
        (Isa::Thumb, "tbb [r0, r1, lsl #1]"),
        (Isa::Thumb, "tbh [r0, r1]"),
        (Isa::Thumb, "ssat r0, #33, r1"),
        (Isa::Thumb, "usat r0, #32, r1"),
        (Isa::Thumb, "dmb #16"),
        (Isa::Thumb, "bfc r0, #0, #0x7fff"),
        (Isa::Thumb, "sbfx r0, r1, #1, #32"),
        (Isa::Thumb, "vmov.f32 s0, #-(1<<63)"),
        (Isa::Thumb, "asrs -(1<<63), r5, #1"),
    ] {
        let cpu = if isa == Isa::Thumb {
            Cpu::CortexM4
        } else {
            Cpu::CortexA7
        };
        check_arm_error(source, cpu, isa, "");
    }
}

#[test]
fn review_findings_match_llvm() {
    // Thumb: flag-setting 16-bit forms only outside IT blocks, SP forms
    // without S, PC literals, IT-block branches, single-register lists.
    for source in [
        "adds sp, #4",
        "subs sp, #8",
        "adds r0, sp, #4",
        "adds sp, sp, #8",
        "movs r8, r9",
        "ldr r0, [pc, #-4]",
        "ldrb r0, [pc, #-4]",
        "ldr r0, [pc, #4]",
        "it eq\naddseq r0, r0, r1",
        "it eq\naddeq r0, r0, r1",
        "it eq\naddeq r0, r1, r0",
        "it eq\nmovseq r0, r1",
        "it eq\nandseq r0, r1, r0",
        "it eq\nbeq z\nz: nop",
        "it eq\nbeq z\n.space 3000\nz: nop",
        "ldr r0, x\nnop\nldr r0, x\n.space 1016\nx: .word 0",
        "add.w r0, r1, #-1",
        "sub r0, pc, #-4",
        "addw r0, r1, #-1",
        "subs r0, r1",
        "lsls r0, r0, r1",
        "ands r0, r1, r0",
        "adcs r0, r1, r0",
        "movs r0, r1, lsl #2",
        "ldr r0, =0x100000000\n.pool",
        "push {r8}",
        "pop {lr}",
    ] {
        check_thumb(source, Cpu::CortexM4);
    }
    for source in [
        "msr cpsr, r0",
        "msr spsr, r1",
        "msr cpsr_c, r0",
        "mrs r0, cpsr",
        "mrs r3, spsr",
    ] {
        check_thumb(source, Cpu::CortexA7);
        check_a32(source, Cpu::CortexA7);
    }
    check_a32("movs r0, #-1\naddseq r0, r1, r2", Cpu::CortexA7);

    for (cpu, source, needle) in [
        (Cpu::Arm7Tdmi, "b x\n.space 4000\nx: nop", "out of range"),
        (
            Cpu::Arm7Tdmi,
            "ldr r0, =0x12345678\n.space 2000",
            "out of range",
        ),
        (Cpu::Arm7Tdmi, "add r0, r1, #4096", "Thumb-2"),
        (Cpu::CortexM4, "push {pc}", "PC not allowed"),
        (Cpu::CortexM4, "push {sp}", "SP not allowed"),
        (Cpu::CortexM4, "pop {sp}", "SP not allowed"),
        (Cpu::CortexM4, "ldm r0!, {r0}", "base register"),
        (Cpu::CortexM4, "pop {lr, pc}", "PC and LR"),
        (Cpu::CortexM4, "muls r0, r1, r2", "MULS"),
        (Cpu::CortexM4, "ssat r0, #1, r1, asr #32", "ASR"),
        (Cpu::CortexM4, "ite eq\nbeq z\nbne z\nz: nop", "IT block"),
        (Cpu::CortexM4, ".rept 5000000\nnop\n.endr", ".rept"),
    ] {
        check_arm_error(source, cpu, Isa::Thumb, needle);
    }
    // Thumb BL is 32-bit on ARMv4T too.
    check_thumb("bl x\n.space 4000\nx: nop", Cpu::Arm7Tdmi);
}

/// `smmul`/`smmulr` have no accumulator operand.  The four-operand form used
/// to reach an `unreachable!()` and panic; it is an ordinary operand error and
/// LLVM rejects it as well.
#[test]
fn smmul_with_accumulator_operand_is_an_error() {
    for source in [
        "smmul r3, r0, r10, r6",
        "smmulr r3, r0, r10, r6",
        "smmulreq r3, r0, r10, r6",
    ] {
        check_arm_error(source, Cpu::CortexA7, Isa::A32, "SMMUL/SMMLA/SMMLS");
        let full_source = format!(".syntax unified\n.arm\n{source}\n");
        let llvm_rejects = std::panic::catch_unwind(move || {
            llvm_bytes(
                &remap_text_section(&full_source),
                &llvm_target(Cpu::CortexA7),
                0x1000,
                &[],
            )
        })
        .is_err();
        assert!(llvm_rejects, "LLVM accepted {source:?}");
    }
}

/// Whether LLVM's assembler rejects `source` for `cpu` and `isa`, asked of
/// `llc` (much faster than going through `rustc`).
fn llvm_rejects(source: &str, cpu: Cpu, isa: Isa) -> bool {
    let directive = match isa {
        Isa::Thumb => ".thumb",
        Isa::A32 => ".arm",
    };
    let (triple, cpu_name) = (
        match isa {
            Isa::Thumb => "thumbv7-none-eabi",
            Isa::A32 => "armv7-none-eabi",
        },
        match cpu {
            Cpu::CortexM4 => "cortex-m4",
            Cpu::CortexA7 => "cortex-a7",
            Cpu::CortexR5 => "cortex-r5",
            Cpu::Arm7Tdmi => "arm7tdmi",
        },
    );
    let target = LlcTarget {
        triple,
        cpu: Some(cpu_name),
        mattr: None,
        emulation: "armelf",
    };
    let full_source = format!(".syntax unified\n{directive}\n{source}\n");
    std::panic::catch_unwind(move || llc_bytes(&full_source, &target, 0x1000, &[])).is_err()
}

/// Both this crate and LLVM reject `source`; ours with a plain error, not a panic.
fn check_rejected_like_llvm(source: &str, cpu: Cpu, isa: Isa) {
    let directive = match isa {
        Isa::Thumb => ".thumb",
        Isa::A32 => ".arm",
    };
    let full_source = format!(".syntax unified\n{directive}\n{source}\n");
    assert!(
        assemble(&full_source, &AsmConfig::arm(cpu, isa)).is_err(),
        "accepted {source:?} for {cpu:?} {isa:?}"
    );
    assert!(
        llvm_rejects(source, cpu, isa),
        "LLVM accepted {source:?} for {cpu:?} {isa:?}"
    );
}

/// An immediate offset of -2^31 used to be negated and overflow (a panic in
/// debug builds).  LLVM reads `#-0` and any negative multiple of 2^32 (and
/// -2^31 itself) as "subtract zero" (U=0, offset 0), so these assemble to the
/// same bytes as `#-0`; every other offset beyond the field is an error.
#[test]
fn extreme_negative_memory_offsets_match_llvm() {
    const OFFSETS: [&str; 6] = [
        "-0",
        "-0x80000000",
        "-2147483648",
        "-4294967296",
        "-8589934592",
        "-9223372036854775808",
    ];
    for isa in [Isa::A32, Isa::Thumb] {
        let mut batch = Batch::new(isa);
        for offset in OFFSETS {
            for template in [
                "ldr r2, [pc, #OFF]",
                "ldr r2, [r3, #OFF]",
                "ldr r2, [r3, #OFF]!",
                "str r8, [r3], #OFF",
                "ldrb r2, [r3, #OFF]",
                "strb r2, [r3], #OFF",
                "ldrh r1, [r2, #OFF]",
                "ldrsb r1, [r2], #OFF",
                "strh r1, [r2, #OFF]!",
                "ldrd r2, r3, [r1, #OFF]",
                "ldrd r2, r3, [pc, #OFF]",
                "strd r2, r3, [r1], #OFF",
                "pld [r1, #OFF]",
                "pli [r1, #OFF]",
                "pld [pc, #OFF]",
                "vldr s0, [r1, #OFF]",
                "vstr d0, [r1, #OFF]",
                "vldr d0, [pc, #OFF]",
            ] {
                batch.add(&template.replace("OFF", offset), Cpu::CortexA7);
            }
        }
        batch.check();
    }
    // `ldrt`/`pldw` have no Thumb counterpart here; check the A32 forms.
    let mut batch = Batch::new(Isa::A32);
    for offset in OFFSETS {
        for template in [
            "ldrt r1, [r2], #OFF",
            "ldrht r1, [r2], #OFF",
            "pldw [r1, #OFF]",
        ] {
            batch.add(&template.replace("OFF", offset), Cpu::CortexA7);
        }
    }
    batch.check();

    for offset in ["2147483648", "4294967296", "-2147483649", "-4294967295"] {
        for isa in [Isa::A32, Isa::Thumb] {
            for template in [
                "ldr r2, [r3, #OFF]",
                "ldr r2, [pc, #OFF]",
                "ldrd r2, r3, [r1, #OFF]",
            ] {
                check_rejected_like_llvm(&template.replace("OFF", offset), Cpu::CortexA7, isa);
            }
        }
    }
}

/// Thumb PLD/PLI literal forms encode the add/subtract bit and imm12 whatever
/// the sign; they used to reuse the register-base encoding.
#[test]
fn thumb_preload_literal_offsets_match_llvm() {
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "pld [pc, #8]",
        "pld [pc, #-8]",
        "pld [pc, #-4095]",
        "pld [pc, #4095]",
        "pli [pc, #-4095]",
        "pli [pc, #4]",
        "pli [pc, #-0]",
        "pld [r1, #-255]",
        "pld [r1, #-0]",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    for source in ["pld [pc, #4096]", "pld [r1, #-256]"] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
}

/// `AsmOutput::symbols` used to be filled from a `HashMap`, so its order
/// changed from run to run.  Symbols are listed in definition order, like the
/// other backends do; the names here are deliberately neither sorted nor
/// related to the order a hash map would visit them in.
#[test]
fn symbols_are_listed_in_definition_order() {
    let mut source = String::from(".syntax unified\n.arm\n.global sym_7, sym_190\n");
    let mut expected = Vec::new();
    for i in 0..300u32 {
        let name = format!("sym_{}", (i * 211 + 7) % 300);
        if i % 3 == 0 {
            source.push_str(".data\n");
        } else {
            source.push_str(".text\n");
        }
        source.push_str(&format!("{name}:\n.word {i}\n"));
        expected.push(name);
    }
    let output = assemble(&source, &AsmConfig::arm(Cpu::CortexA7, Isa::A32)).unwrap();
    let actual: Vec<&str> = output.symbols.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(actual, expected);
    for (index, symbol) in output.symbols.iter().enumerate() {
        let global = symbol.name == "sym_7" || symbol.name == "sym_190";
        assert_eq!(symbol.global, global, "{}", symbol.name);
        assert_eq!(symbol.section_index == 0, index % 3 != 0, "{}", symbol.name);
    }
}

/// Instructions without operands used to accept and drop any operands
/// (`yield [r9, r1, lsl #1]`, `wfe {r1-r6}`), and several instructions with a
/// fixed operand count silently ignored or misread extra operands
/// (`mov r0, r0, #1` assembled as `mov r0, #1`, `usad8` with an accumulator
/// as `usad8` without).  LLVM rejects all of these.
#[test]
fn extra_operands_are_rejected_like_llvm() {
    let extras = [
        "r0",
        "#1",
        "[r1]",
        "{r1}",
        "[r9, r1, lsl #1]",
        "{r1-r6}",
        "r0, r1",
        "#1, #2",
        "r1, lsl #1",
    ];
    for (cpu, isa) in [
        (Cpu::CortexA7, Isa::A32),
        (Cpu::CortexA7, Isa::Thumb),
        (Cpu::CortexM4, Isa::Thumb),
    ] {
        for mnemonic in ["nop", "yield", "wfe", "wfi", "sev", "clrex"] {
            // The bare forms are fine.
            let mut batch = Batch::new(isa);
            batch.add(mnemonic, cpu);
            batch.check();
            for extra in extras {
                check_rejected_like_llvm(&format!("{mnemonic} {extra}"), cpu, isa);
            }
        }
    }
    for (isa, cpu, source) in [
        (Isa::A32, Cpu::CortexA7, "mov r0, r0, r0"),
        (Isa::A32, Cpu::CortexA7, "mov r0, r0, #1"),
        (Isa::A32, Cpu::CortexA7, "mvn r0, r1, #1"),
        (Isa::A32, Cpu::CortexA7, "cmp r0, r1, #1"),
        (Isa::A32, Cpu::CortexA7, "cmn r0, r0, r1"),
        (Isa::A32, Cpu::CortexA7, "tst r0, r1, r2"),
        (Isa::A32, Cpu::CortexA7, "teq r0, r1, #1"),
        (Isa::Thumb, Cpu::CortexM4, "mov r0, r0, #1"),
        (Isa::Thumb, Cpu::CortexM4, "cmp r0, r1, #1"),
        (Isa::Thumb, Cpu::CortexM4, "tst r0, r1, r2"),
        (Isa::A32, Cpu::CortexA7, "usad8 r0, r1, r2, r3"),
        (Isa::A32, Cpu::CortexA7, "mul r0, r1, r2, r3"),
        (Isa::A32, Cpu::CortexA7, "clz r0, r1, r2"),
        (Isa::A32, Cpu::CortexA7, "rev r0, r1, r2"),
        (Isa::A32, Cpu::CortexA7, "ldrexb r0, r1, [r2]"),
        (Isa::A32, Cpu::CortexA7, "strexh r0, r1, r2, [r3]"),
        (Isa::A32, Cpu::CortexA7, "strex r0, r1, r2, [r3]"),
        (Isa::A32, Cpu::CortexA7, "bx r0, r1"),
        (Isa::A32, Cpu::CortexA7, "svc #1, #2"),
        (Isa::A32, Cpu::CortexA7, "bkpt #1, #2"),
        (Isa::A32, Cpu::CortexA7, "push {r0}, {r1}"),
        (Isa::A32, Cpu::CortexA7, "ldr r0, [r1], r2, r3"),
        (Isa::A32, Cpu::CortexA7, "ldrd r0, r1, [r2], r3, r4"),
        (Isa::A32, Cpu::CortexA7, "umull r0, r1, r2, r3, r4"),
        (Isa::A32, Cpu::CortexA7, "add r0, r1, r2, r3"),
        (Isa::Thumb, Cpu::CortexM4, "add r0, r1, r2, r3"),
        (Isa::Thumb, Cpu::CortexM4, "sdiv r0, r1, r2, r3"),
        (Isa::Thumb, Cpu::CortexM4, "bfi r0, r1, #1, #2, #3"),
        (Isa::Thumb, Cpu::CortexM4, "ldrexb r0, r1, [r2]"),
    ] {
        check_rejected_like_llvm(source, cpu, isa);
    }
}

/// Operand shapes the encoders used to misread: a long multiply with equal
/// halves, the wrong PKH shift, a shift of an immediate, post-indexed
/// exclusives and preloads, and write-back into the transferred register.
#[test]
fn invalid_operand_shapes_are_rejected_like_llvm() {
    for source in [
        "umull r0, r0, r1, r2",
        "smlal r2, r2, r1, r0",
        "umaal r0, r0, r1, r2",
        "smlald r3, r3, r1, r0",
        "pkhbt r0, r1, r2, asr #2",
        "pkhtb r0, r1, r2, lsl #2",
        "pkhtb r0, r1, r2, asr #0",
        "asr r0, #1, #2",
        "lsr r0, #1, #2",
        "ldrex r0, [r1], #0",
        "ldrexb r0, [r1], #0",
        "pld [r1], #1",
        "pli [r1, #1]!",
        "ldr r1, [r1, #4]!",
        "ldr r1, [r1], #4",
        "str r1, [r1], #4",
        "ldrb r1, [r1, #4]!",
        "ldrh r1, [r1], #2",
        "ldrh r1, [r1], r0",
        "ldr r1, [r1, r2]!",
        "ldrd r2, r3, [r2, #8]!",
        "strd r2, r3, [r3], #8",
        "ldrd r0, r2, [r3]",
        "ldrd r1, r2, [r3]",
        "ldrexd r0, r2, [r3]",
        "strexd r0, r2, r4, [r5]",
        "ldmed r0, {r1}",
        "ldmfa r0, {r1}",
        "stmed r0, {r1}",
        "stmfa r0, {r1}",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::A32);
    }
    for source in [
        "umull r0, r0, r1, r2",
        "pkhtb r0, r1, r2, lsl #2",
        "ldr r1, [r1, #4]!",
        "str r1, [r1], #4",
        "ldrd r2, r3, [r3], #8",
        "ldrd r0, r0, [r3]",
        "ldrt r0, [r1], #1",
        "strbt r0, [r1], #1",
        "ldrexb r0, [r1, #4]",
        "strexh r0, r1, [r2, #4]",
        "tbb [r1], r0",
        "tbh [r1], r0, lsl #1",
        "neg r0, #1",
        "pld [r1], #1",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexM4, Isa::Thumb);
    }
}

/// `smmuls` (and every other `s` spelling of an instruction with no
/// flag-setting form) is not an instruction; it used to assemble as `smmul`.
#[test]
fn flag_suffix_on_instructions_without_one_is_rejected_like_llvm() {
    for (cpu, isa) in [
        (Cpu::CortexA7, Isa::A32),
        (Cpu::CortexR5, Isa::A32),
        (Cpu::Arm7Tdmi, Isa::A32),
        (Cpu::CortexA7, Isa::Thumb),
        (Cpu::CortexM4, Isa::Thumb),
    ] {
        for source in [
            "smmuls r0, r1, r2",
            "smmlas r0, r1, r2, r3",
            "smmulrs r0, r1, r2",
            "cmps r0, r1",
            "tsts r0, #1",
            "ldms r0, {r1}",
            "pushs {r0}",
            "clzs r0, r1",
            "sdivs r0, r1, r2",
            "qadds r0, r1, r2",
            "movws r0, #1",
            "nops",
        ] {
            check_rejected_like_llvm(source, cpu, isa);
        }
    }
    // The real flag-setting spellings are untouched.
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "adds r0, r1, r2",
        "movs r0, r1",
        "muls r0, r1, r2",
        "mlas r0, r1, r2, r3",
        "umulls r0, r1, r2, r3",
        "smlals r0, r1, r2, r3",
        "negs r0, r1",
        "rsbs r0, r1, #1",
        "rscs r0, r1, #1",
        "mvns r0, r1",
        "lsls r0, r1, #2",
        "rrxs r0, r1",
        "addseq r0, r1, r2",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    // Unified syntax has the `s` before the condition only.
    check_rejected_like_llvm("addeqs r0, r1, r2", Cpu::CortexA7, Isa::A32);
}

/// The ARMv4T core (ARM7TDMI) has none of the ARMv5+ instructions; they used
/// to assemble regardless of the CPU.  Instructions LLVM does accept on it
/// (`ldrex`, `qadd`, `pld`, ... despite being newer) stay accepted.
#[test]
fn arm7tdmi_rejects_newer_instructions_like_llvm() {
    for source in [
        "blx r0",
        "clz r0, r1",
        "smlabb r0, r1, r2, r3",
        "smulbb r0, r1, r2",
        "smulwt r0, r1, r2",
        "smlalbb r0, r1, r2, r3",
        "ldrd r0, r1, [r2]",
        "strd r0, r1, [r2, #8]",
        "pkhbt r0, r1, r2",
        "sel r0, r1, r2",
        "smlad r0, r1, r2, r3",
        "smuad r0, r1, r2",
        "smmul r0, r1, r2",
        "smmulr r0, r1, r2",
        "smmla r0, r1, r2, r3",
        "ssat16 r0, #8, r1",
        "usat16 r0, #8, r1",
        "ssat r0, #8, r1, lsl #2",
        "umaal r0, r1, r2, r3",
        "usad8 r0, r1, r2",
        "usada8 r0, r1, r2, r3",
        "rev r0, r1",
        "rev16 r0, r1",
        "revsh r0, r1",
        "clrex",
        "sev",
        "wfe",
        "wfi",
        "yield",
        "movw r0, #1",
        "movt r0, #1",
        "bfc r0, #1, #2",
        "bfi r0, r1, #1, #2",
        "sbfx r0, r1, #1, #2",
        "ubfx r0, r1, #1, #2",
        "rbit r0, r1",
        "mls r0, r1, r2, r3",
        "dmb",
        "dsb ish",
        "isb",
        "dbg #1",
        "sdiv r0, r1, r2",
        "udiv r0, r1, r2",
        "pli [r0]",
        "pldw [r0]",
        "vldr s0, [r0]",
        "vadd.f32 s0, s1, s2",
        "vmov s0, r0",
        "vpush {d8}",
    ] {
        check_rejected_like_llvm(source, Cpu::Arm7Tdmi, Isa::A32);
    }
    for source in [
        "blx r0",
        "rev r0, r1",
        "rev16 r0, r1",
        "revsh r0, r1",
        "sxtb r0, r1",
        "sxth r0, r1",
        "uxtb r0, r1",
        "uxth r0, r1",
        "sev",
        "wfe",
        "wfi",
        "yield",
        "mov r0, r1",
        "add r0, r1",
    ] {
        check_rejected_like_llvm(source, Cpu::Arm7Tdmi, Isa::Thumb);
    }
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "mul r0, r1, r2",
        "smull r0, r1, r2, r3",
        "umlal r0, r1, r2, r3",
        "ldrh r0, [r1, #2]",
        "ldrsb r0, [r1]",
        "swp r0, r1, [r2]",
        "bx lr",
        "bkpt #1",
        "nop",
        "ldrex r0, [r1]",
        "strex r0, r1, [r2]",
        "qadd r0, r1, r2",
        "pld [r0]",
        "ssat r0, #8, r1",
        "ldrexd r0, r1, [r2]",
        "uxtb r0, r1",
        "ldrht r0, [r1], #2",
    ] {
        batch.add(source, Cpu::Arm7Tdmi);
    }
    batch.check();
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "mov r8, r1",
        "mov r0, r8",
        "movs r0, r1",
        "add r0, r8",
        "bx r0",
        "bkpt #1",
    ] {
        batch.add(source, Cpu::Arm7Tdmi);
    }
    batch.check();
}

/// The Cortex-M4's FPU is single precision with 16 double-word registers,
/// the Cortex-R5's has no D16-D31 and no NEON, and PLDW needs the
/// multiprocessing extensions the Cortex-A7 has and the Cortex-R5 lacks.
#[test]
fn fpu_and_extension_gating_matches_llvm() {
    for source in [
        "vadd.f64 d0, d1, d2",
        "vsub.f64 d0, d1, d2",
        "vmul.f64 d0, d1, d2",
        "vdiv.f64 d0, d1, d2",
        "vsqrt.f64 d0, d1",
        "vabs.f64 d0, d1",
        "vneg.f64 d0, d1",
        "vmov.f64 d0, d1",
        "vmov.f64 d0, #1.0",
        "vcmp.f64 d0, d1",
        "vcmpe.f64 d0, #0",
        "vcvt.f64.f32 d0, s1",
        "vcvt.f64.s32 d0, s1",
        "vldr d16, [r0]",
        "vpush {d16}",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexM4, Isa::Thumb);
    }
    // Loads, stores and moves of double registers are fine on the M4.
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "vldr d0, [r0]",
        "vstr d15, [r0, #8]",
        "vpush {d8, d9}",
        "vmov d0, r0, r1",
        "vmov r0, r1, d2",
        "vadd.f32 s0, s1, s2",
        "vsqrt.f32 s0, s1",
    ] {
        batch.add(source, Cpu::CortexM4);
    }
    batch.check();
    for (isa, source) in [
        (Isa::A32, "vadd.f64 d16, d0, d1"),
        (Isa::A32, "vldr d31, [r0]"),
        (Isa::A32, "vmov d0, d1"),
        (Isa::Thumb, "vadd.f64 d0, d1, d17"),
        (Isa::A32, "pldw [r0]"),
    ] {
        check_rejected_like_llvm(source, Cpu::CortexR5, isa);
    }
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "vadd.f64 d15, d0, d1",
        "vmov.f64 d0, d1",
        "vldr d0, [r0]",
        "pld [r0]",
    ] {
        batch.add(source, Cpu::CortexR5);
    }
    batch.check();
    let mut batch = Batch::new(Isa::A32);
    for source in ["pldw [r0]", "vadd.f64 d16, d0, d1"] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
}

/// A Thumb instruction with a condition outside an IT block used to be
/// assembled unconditionally, and one inside an IT block was not checked
/// against its slot.  LLVM rejects both.
#[test]
fn thumb_conditions_must_match_the_it_block_like_llvm() {
    for cpu in [Cpu::CortexA7, Cpu::CortexM4, Cpu::CortexR5] {
        for source in [
            "bxeq lr",
            "addeq r0, r1, r2",
            "moveq r0, r1",
            "ldreq r0, [r1]",
            "nopeq",
            "bleq l\nl:",
            "blxeq r0",
            "svceq #1",
            "bkpteq #1",
            "addseq r0, r1, r2",
            "umullsal r0, r1, r2, r3",
            // Wrong, missing or surplus conditions inside IT blocks.
            "it eq\nadd r0, r1, r2",
            "it eq\naddne r0, r1, r2",
            "ite eq\naddeq r0, r1, r2\naddeq r0, r1, r2",
            "itt ne\naddne r0, r1, r2\nadd r0, r1, r2",
            "itet hi\naddhi r0, r1, r2\naddhi r0, r1, r2\naddhi r0, r1, r2",
            "it eq\nbkpteq #1",
            "it eq\ncbz r0, l\nl:",
            "it eq\nit ne\nnop",
            // Branches and PC writes must end the block.
            "itt eq\nbeq l\nnopeq\nl:",
            "itt eq\nbxeq lr\nnopeq",
            "itt eq\npopeq {pc}\nnopeq",
            "itt eq\nmoveq pc, r0\nnopeq",
            "itt eq\nldreq pc, [r0]\nnopeq",
            "itt eq\ntbbeq [pc, r0]\nnopeq",
            // The long multiplies and MLA have no flag-setting Thumb form.
            "umulls r0, r1, r2, r3",
            "smlals r0, r1, r2, r3",
            "mlas r0, r1, r2, r3",
            // These S forms with PC or SP would be other instructions.
            "adds pc, r0, #1",
            "ands pc, r0, #1",
            "subs pc, r0, #1",
            "orrs r0, sp, #4",
        ] {
            check_rejected_like_llvm(source, cpu, Isa::Thumb);
        }
        let mut batch = Batch::new(Isa::Thumb);
        for source in [
            "beq l1\nl1:",
            "bal l2\nl2:",
            "addal r0, r1, r2",
            "lslsal r0, r0, r1",
            "lslal r0, r1",
            "asr r0, r1",
            "lsl r8, r1",
            "it eq\nlsleq r0, r1",
            "it eq\naddeq r0, r1, r2",
            "ite eq\naddeq r0, r1, r2\naddne r0, r1, r2",
            "itet hi\nmovhi r0, r1\nmovls r0, r1\nmovhi r0, r1",
            "itt eq\nnopeq\nwfeeq",
            "it eq\nbeq l3\nl3:",
            "it eq\nbxeq lr",
            "it eq\nbleq l4\nl4:",
            "it eq\npopeq {pc}",
            "it eq\nbkpt #1",
            "it eq\ndmbeq",
            "it eq\nl5:\naddeq r0, r1, r2",
            "mvns r0, #1",
            "it eq\nmvneq r0, #1",
            "it eq\nmvnseq r0, #1",
            "pkhtb r0, r1, r2",
        ] {
            batch.add(source, cpu);
        }
        batch.check();
    }
    // Thumb-1 has no IT blocks, so only `b<cond>` may carry a condition.
    for source in [
        "bxeq lr",
        "nopeq",
        "bleq l\nl:",
        "bkpteq #1",
        "it eq\nnop",
        "cbz r0, l\nl:",
    ] {
        check_rejected_like_llvm(source, Cpu::Arm7Tdmi, Isa::Thumb);
    }
    let mut batch = Batch::new(Isa::Thumb);
    batch.add("bne l\nl:", Cpu::Arm7Tdmi);
    batch.check();
}

/// Instructions with no condition field assembled to their unconditional
/// encoding, silently dropping a condition; `pkhtb` without a shift was
/// encoded as a different instruction than LLVM's `pkhbt` alias; and the
/// `=constant` form was accepted on loads that cannot have it.
#[test]
fn unpredicable_and_alias_forms_match_llvm() {
    for source in [
        "clrexeq",
        "dmbeq",
        "dsbeq #1",
        "isbeq",
        "pldeq [r0]",
        "pldweq [r0]",
        "plieq [r0]",
        "bkpteq #1",
        "ldrb r0, =1",
        "ldrh r0, =1",
        "ldrsb r0, =1",
        "adr r0, =1",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::A32);
    }
    for source in ["ldrb r0, =1", "ldrsh r0, =1", "adr r0, =1", "cbz r0, =1"] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "pkhtb r0, r1, r2",
        "pkhtb r0, r1, r2, asr #3",
        "ldr r0, =1",
        "dmbal",
        "clrexal",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
}

/// Thumb forms LLVM accepts that were rejected or mis-assembled: `it al`
/// blocks, `.w` byte/halfword writeback to Rt, `ldr pc, =value` inside an IT
/// block, `lsl Rd, Rm, #0` with SP, and exception return.
#[test]
fn thumb_accepted_edge_forms_match_llvm() {
    for cpu in [Cpu::CortexA7, Cpu::CortexM4] {
        let mut batch = Batch::new(Isa::Thumb);
        for source in [
            "it al\nnop",
            "itt al\nnop\nnop",
            "ittt al\nnop\nnop\nnop",
            "it al\nadd r0, r1",
            "ldrb.w r1, [r1, #4]!",
            "ldrh.w r1, [r1, #4]!",
            "ldrsb.w r1, [r1, #4]!",
            "ldrsh.w r1, [r1], #4",
            "strb.w r1, [r1, #4]!",
            "strh.w r1, [r1], #4",
            "lsl sp, r1, #0",
            "lsl r0, sp, #0",
            "ldr.w r0, [r1, #-0]!",
            "ldr r3, [r9, #-4294967296]",
        ] {
            batch.add(source, cpu);
        }
        if cpu == Cpu::CortexA7 {
            for source in [
                "subs pc, lr, #4",
                "subs pc, lr, #0",
                "movs pc, lr",
                "it eq\nsubseq pc, lr, #4",
            ] {
                batch.add(source, cpu);
            }
        }
        batch.check();
        let mut batch = Batch::new(Isa::Thumb);
        batch.add("itt eq\nldreq pc, =0x12345678\nnopeq", cpu);
        batch.check();
        for source in [
            "ite al\nnop\nnop",
            "ldr.w r1, [r1, #4]!",
            "ldrb r1, [r1, #4]!",
            "lsl sp, sp, #0",
            "lsl pc, r1, #0",
            "subs pc, lr, #256",
            "subs pc, r0, #4",
            "movs pc, r0",
            "ldr.w r3, [r9, #-4294967296]",
            "ldr.w r0, [r1, #-0]",
            "ldr.w r0, [r1], #-0",
            "str.w r3, [r9], #-4294967296",
        ] {
            check_rejected_like_llvm(source, cpu, Isa::Thumb);
        }
    }
}

/// 16-bit data-processing encodings set the flags outside an IT block and
/// not inside it, so `adds` in an IT block must be wide; and SP and PC
/// operands that LLVM rejects must not assemble to some other instruction.
#[test]
fn thumb_flag_setting_and_sp_pc_operand_forms_match_llvm() {
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "it eq\naddeq r0, r1",
        "it eq\naddseq r0, r1",
        "it eq\naddseq r0, r0, r1",
        "it eq\nsubseq r0, #1",
        "adds r0, r1",
        "add r0, r0, sp",
        "add r0, sp",
        "add r0, sp, r1",
        "add sp, sp, r1",
        "sub r0, sp, r1",
        "cmn sp, #1",
        "cmn sp, r0",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    for source in [
        "adds r0, sp",
        "adds r0, r1, sp",
        "add r0, r1, sp",
        "add r0, pc, r1",
        "sub r0, sp",
        "sub r0, r1, sp",
        "mvn sp, r1",
        "mvn r0, sp",
        "neg sp, r1",
        "rrx sp, r1",
        "mul r0, sp, r1",
        "cmn r0, sp",
        "tst sp, r1",
        "teq r0, sp",
        "tst sp, #1",
        "movs pc, r0",
        "movs r0, sp",
        "mvns r0, pc",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
}

/// Descending register ranges were silently emptied, and PC (or SP) in
/// register fields where the encoding means a different instruction (the
/// Ra field of the multiply-accumulates, Rn of the extend-and-adds and
/// BFI, Rt of the byte and halfword loads, the PC-based register offsets)
/// assembled to that other instruction.  LLVM rejects all of them.
#[test]
fn register_lists_and_pc_sp_operands_match_llvm() {
    for isa in [Isa::Thumb, Isa::A32] {
        for source in [
            "push {r11-r8, lr}",
            "push {r1-r0}",
            "ldmia r0!, {r7-r4}",
            "ldm r0, {r4-r1}",
            "stmdb sp!, {r5-r4}",
        ] {
            check_rejected_like_llvm(source, Cpu::CortexA7, isa);
        }
        let mut batch = Batch::new(isa);
        for source in ["push {r3-r3}", "push {r0-r2, r1}", "push {r0, r1}"] {
            batch.add(source, Cpu::CortexA7);
        }
        batch.check();
    }
    for source in [
        "sxtah r0, pc, r1",
        "sxtab r0, pc, r1",
        "uxtab16 r0, pc, r1",
        "uxtah r0, r1, pc",
        "bfi r5, pc, #1, #2",
        "bfi pc, r1, #1, #2",
        "bfc pc, #1, #2",
        "mla r0, r1, r2, pc",
        "mla pc, r1, r2, r3",
        "smlabb r0, r1, r2, pc",
        "smlad r0, r1, r2, pc",
        "smlsd r0, r1, r2, pc",
        "smmla r0, r1, r2, pc",
        "usada8 r0, r1, r2, pc",
        "smlald r0, r1, r2, pc",
        "mls r0, r1, r2, pc",
        "umlal pc, r1, r2, r3",
        "smull r0, r1, pc, r2",
        "sdiv r0, r1, pc",
        "sbfx r0, pc, #1, #2",
        "ubfx pc, r0, #1, #2",
        "rev r0, pc",
        "clz pc, r0",
        "rbit r0, pc",
        "movw pc, #1",
        "movt pc, #1",
        "ssat r0, #1, pc",
        "pkhbt r0, pc, r1",
        "uadd8 r0, pc, r1",
        "qadd r0, r1, pc",
        "smuad r0, r1, pc",
        "sxtb r0, pc",
        "uxtb16 r0, pc",
        "ldrsb pc, [r1, r8]",
        "ldrb pc, [r1, #4]",
        "ldrh pc, [r1]",
        "ldrsb r0, [pc, r8]",
        "ldr r0, [pc, r1]",
        "ldrb r0, [pc, r1]",
        "ldrsh r0, [pc, r1]",
        "str r0, [pc, #-255]",
        "strb r6, [pc, #-2]!",
        "tbb [r0, pc]",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
    for source in [
        "uxtah r0, r1, pc",
        "bfi pc, r1, #1, #2",
        "mla r0, r1, r2, pc",
        "mul r0, r1, pc",
        "smlald r0, r1, r2, pc",
        "sbfx r0, pc, #1, #2",
        "ubfx pc, r0, #1, #2",
        "movt pc, #1",
        "ssat r0, #1, pc",
        "pkhbt r0, pc, r1",
        "uadd8 r0, pc, r1",
        "qadd r0, r1, pc",
        "smuad r0, r1, pc",
        "sxtb r0, pc",
        "uxtb16 r0, pc",
        "mrs pc, apsr",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::A32);
    }
    // The same registers where LLVM does accept them.
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "sxtah r0, pc, r1",
        "bfi r5, pc, #1, #2",
        "smlabb r0, r1, r2, pc",
        "mls r0, r1, r2, pc",
        "rev r0, pc",
        "clz pc, r0",
        "movw pc, #1",
        "ldr pc, [sp], #4",
        "ldr r0, [pc, #4]",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "add sp, sp, #4",
        "ldr r0, [sp, r1]",
        "ldr r0, [pc, #4]",
        "ldr r0, [pc, #-4]",
        "mrs pc, apsr",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
}

/// The M-profile system registers assembled on the A and R profiles to a
/// CPSR access, and the A-profile CPSR and SPSR forms on the Cortex-M4.
#[test]
fn system_registers_are_gated_by_profile_like_llvm() {
    for (cpu, isa) in [
        (Cpu::CortexA7, Isa::A32),
        (Cpu::CortexA7, Isa::Thumb),
        (Cpu::CortexR5, Isa::A32),
    ] {
        for source in [
            "msr primask, r7",
            "mrs r0, psp",
            "msr basepri, r0",
            "msr control, r0",
            "mrs r0, ipsr",
            "mrs r0, cpsr_fsxc",
        ] {
            check_rejected_like_llvm(source, cpu, isa);
        }
        let mut batch = Batch::new(isa);
        for source in [
            "mrs r0, apsr",
            "mrs r0, cpsr",
            "mrs r0, spsr",
            "msr cpsr_c, r0",
            "msr apsr_nzcvq, r0",
            "msr spsr, r1",
        ] {
            batch.add(source, cpu);
        }
        batch.check();
    }
    for source in [
        "msr cpsr_c, r3",
        "mrs r2, spsr",
        "msr cpsr, r0",
        "msr spsr, r0",
        "mrs r0, cpsr_fsxc",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexM4, Isa::Thumb);
    }
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "msr primask, r7",
        "mrs r0, psp",
        "msr basepri_max, r0",
        "mrs r0, apsr",
        "mrs r0, cpsr",
    ] {
        batch.add(source, Cpu::CortexM4);
    }
    batch.check();
    check_rejected_like_llvm("mrs pc, apsr", Cpu::CortexA7, Isa::A32);
}

/// Mode switches align the code, IT blocks carry over them, Thumb modified
/// immediates treat a negative multiple of 2^32 as 0x80000000, and some
/// out-of-range values and unpredictable forms that used to assemble.
#[test]
fn mode_switches_and_wrapped_values_match_llvm() {
    for source in [
        "nop\n.arm\nnop",
        ".byte 1\n.arm\nnop",
        ".byte 1\n.thumb\nnop",
        "nop\n.arm\n.thumb\nnop",
        "nop\n.arm\n.arm\nnop",
        "nop\n.arm\n.align 3\nnop",
        ".arm\nnop\n.thumb\n.byte 1\n.thumb\nnop",
        "it eq\n.arm\naddeq r0, r1, r2",
        "itt eq\n.arm\nmoveq r0, r1\nmoveq r0, r1",
        "it eq\n.arm\nbeq l\nl:",
        "mov r0, #-4294967296",
        "mvn r0, #-4294967296",
        "add r0, r1, #-4294967296",
        "cmp r0, #-4294967296",
        "orr r0, r1, #-4294967296",
        "movs r0, #-8589934592",
        "mov r0, #-4294967297",
        "mov r0, #4294967296",
        "udf.w #0xabcd",
        "udf #255",
    ] {
        let mut batch = Batch::new(Isa::Thumb);
        batch.add(source, Cpu::CortexA7);
        batch.check();
    }
    for (source, isa) in [
        ("itee ls\nlslsls r1, r1\n.arm\nnop", Isa::Thumb),
        ("it eq\n.arm\nnop", Isa::Thumb),
        ("it eq\n.code 32\nnop", Isa::Thumb),
        ("ittt eq\nmoveq r0, r1\n.arm\nmovne r0, r1", Isa::Thumb),
        ("movw r0, #-4294967296", Isa::Thumb),
        ("movw r0, #4294967296", Isa::A32),
        ("movt r0, #-4294967295", Isa::Thumb),
        ("udf #0xabcd", Isa::Thumb),
        ("udf #256", Isa::Thumb),
        ("udf.n #256", Isa::Thumb),
        ("ldrb pc, l\nl:", Isa::Thumb),
        ("ldrh pc, l\nl:", Isa::Thumb),
        ("ldrsb sp, l\nl:", Isa::Thumb),
        ("ldrsbt.w r3, [pc]", Isa::Thumb),
        ("ldrbt.w lr, [pc, #4]", Isa::Thumb),
        ("strht.w r0, [pc, #4]", Isa::Thumb),
        ("udf.n #5", Isa::A32),
        ("nop.n", Isa::A32),
        ("add.n r0, r1, r2", Isa::A32),
        ("ldm r0!, {r0, r1}", Isa::A32),
        ("ldmdb r0!, {r0, r1}", Isa::A32),
        ("pop {sp}", Isa::A32),
        ("pop {r0, sp}", Isa::A32),
        ("ldr r0, =0x1234abcd1", Isa::A32),
        ("ldr r0, =0x1234abcd1", Isa::Thumb),
        ("ldr r0, =0x123456789abc", Isa::A32),
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, isa);
    }
    for source in [
        "ldr r0, =0x100000000",
        "ldr r0, =-2147483649",
        "ldr r0, =-4294967296",
        "ldr r0, =0x1234abcd1",
        "nop.n",
    ] {
        let isa = Isa::Thumb;
        if source != "nop.n" {
            check_rejected_like_llvm(source, Cpu::Arm7Tdmi, isa);
        }
    }
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "udf #0xabcd",
        "ldm r0!, {r1, r2}",
        "stm r0!, {r0, r1}",
        "push {sp}",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
}

/// Byte and halfword loads into SP/PC, two-operand MUL, and pair/list forms
/// that LLVM accepts and a stricter table once rejected.
#[test]
fn sp_pc_loads_and_two_operand_mul_match_llvm() {
    let mut batch = Batch::new(Isa::Thumb);
    for (index, source) in [
        "ldrb pc, [r5, #4]!",
        "ldrb pc, [r5], #4",
        "ldrh sp, [r5], #1",
        "ldrb sp, [r1, #-4]",
        "ldrb.w sp, [r1, #-4]",
        "ldrh.w sp, [r6]",
        "ldrsb.w sp, [r1, #4095]",
        "ldrsh sp, [pc, #4]",
        "ldrh.w r2, [pc, #-0]",
        "mul r0, r1",
        "mul r8, r1",
        "add r0, sp, pc",
        "add r0, sp, sp",
        "mulal r0, r1",
        "it eq\nmuleq r0, r1",
    ]
    .into_iter()
    .enumerate()
    {
        batch.add(&format!("{source}\nl{index}:"), Cpu::CortexA7);
    }
    batch.check();
    for source in [
        "ldrb sp, [r1, #4]",
        "ldrb sp, [r1]",
        "ldrb sp, [r1, r2]",
        "ldrb pc, [r1, #-4]",
        "ldrb.w pc, [r5, #4]!",
        "ldrb.w sp, [pc, r2]",
        "mul.w r0, r1",
        "muls lr, r1",
        "muls r0, r8",
        "movs r0, sp, lsl #2",
        "mov sp, r0, lsl #2",
        "mvn r0, pc, lsl #2",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
    let mut batch = Batch::new(Isa::A32);
    for (index, source) in [
        "ldrdeq r12, sp, [r7, #4]!",
        "ldrsb r0, [pc, #0]",
        "mul r0, r1",
        "muls r0, r1",
    ]
    .into_iter()
    .enumerate()
    {
        batch.add(&format!("{source}\nl{index}:"), Cpu::CortexA7);
    }
    batch.check();
    let mut batch = Batch::new(Isa::A32);
    for source in ["ldm r0!, {r0, r1}", "pop {sp}", "ldmdb r0!, {r0, r1}"] {
        batch.add(source, Cpu::Arm7Tdmi);
    }
    batch.check();
    check_rejected_like_llvm("mul r0, r1", Cpu::Arm7Tdmi, Isa::A32);
}

/// Round-2 review: the commuted 16-bit `add Rd, pc, Rd`, shifted and rotated
/// operands, exception-return forms, literal pools across sections, IT
/// masks and the remaining spellings LLVM accepts.
#[test]
fn commuted_add_and_shifted_operands_match_llvm() {
    for cpu in [Cpu::CortexA7, Cpu::Arm7Tdmi] {
        let mut batch = Batch::new(Isa::Thumb);
        for source in [
            "add r0, pc, r0",
            "add r1, pc, r1",
            "add r8, pc, r8",
            "add pc, pc, r1",
            "add sp, pc, sp",
        ] {
            batch.add(source, cpu);
        }
        batch.check();
        check_rejected_like_llvm("add r0, pc, r1", cpu, Isa::Thumb);
    }
    for source in [
        "sxtah r0, pc, r2, ror #8",
        "sxtab16 r0, pc, r2, ror #8",
        "uxtab16 r0, pc, r2, ror #16",
        "uxtah r0, pc, r2, ror #8",
        "uxtab r0, pc, r2, ror #8",
        "add.w r0, pc, r1, lsl #2",
        "add r0, r1, pc, lsl #2",
        "orr r0, r1, pc, lsr #1",
        "cmp pc, r1, lsl #2",
        "tst r0, pc, lsl #2",
        "ssat r0, #8, pc, lsl #2",
        "pkhbt r0, r1, pc, lsl #4",
        "uxtah r0, r1, pc, ror #8",
        "vmsr fpscr, pc",
        "vmrs pc, fpscr",
        "vmsr fpscr, sp",
        "msr apsr_nzcvq, pc",
        "adr pc, l\nl:",
        "adr sp, l\nl:",
        "mov sp, r5, lsl r9",
        "sxtb16 r0, r1, ror #4",
        "movs r0, sp, lsl #2",
        // RRX is not a rotation: it must not be read as `ror #0`.
        "sxtb16 r6, r2, rrx",
        "uxtb16 r6, r2, rrx",
        "sxtah r0, r1, r2, rrx",
        "uxtab r0, r1, r2, rrx",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
    for source in [
        "uxtah r0, r1, r2, ror #4",
        "sxtb r0, r1, ror #4",
        "uxtab16 r0, r1, r2, ror #1",
        "cmp pc, r1, lsl r2",
        "pkhbt r0, r1, pc, lsl #4",
        "ssat r0, #8, pc, lsl #2",
        "vmsr fpscr, pc",
        "vmrs pc, fpscr",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::A32);
    }
    let mut batch = Batch::new(Isa::Thumb);
    for source in [
        "add r0, sp, r1, lsl #2",
        "add sp, sp, r1, lsl #2",
        "sub r0, sp, r1, lsl #2",
        "cmp sp, r1, lsl #2",
        "sxtah r0, r1, r2, ror #8",
        "sxth r0, r1, ror #8",
        "sxtb r0, r1, ror #16",
        "uxth r0, r8, ror #8",
        "sxtb16 r0, r1, ror #8",
        "uxtb16 r0, r1, ror #24",
        "mov r4, sp, lsl r9",
        "mov r4, r5, lsl r9",
        "mov r4, r5, ror r9",
        "movs r4, r5, asr r9",
        "movs r0, r0, lsl r2",
        "it eq\nmoveq r0, r0, lsl r2",
        "pop {sp}",
        "pop {r0, sp}",
        "pop {sp, pc}",
        "ldr.w r3, [r2, #-4294967296]!",
        "str.w r3, [r2, #-0]!",
        "ldrh.w r2, [pc, #-0]",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    let mut batch = Batch::new(Isa::A32);
    for source in [
        "add r0, r1, pc, lsl r2",
        "mov r0, pc, lsl r1",
        "cmp sp, r1, lsl r2",
        "sxtah r0, pc, r2, ror #8",
        "vmsr fpscr, sp",
        "vmrs sp, fpscr",
        "msr apsr_nzcvq, pc",
        "adr pc, l\nl:",
    ] {
        batch.add(source, Cpu::CortexA7);
    }
    batch.check();
    check_rejected_like_llvm("pop {sp}", Cpu::CortexM4, Isa::Thumb);
    check_rejected_like_llvm("pop {r0, sp}", Cpu::CortexM4, Isa::Thumb);
    check_rejected_like_llvm("pop.w {sp}", Cpu::CortexA7, Isa::Thumb);
}

#[test]
fn exception_returns_and_it_masks_match_llvm() {
    check_rejected_like_llvm("subs pc, lr, #4", Cpu::CortexM4, Isa::Thumb);
    check_rejected_like_llvm("subs pc, lr, #0", Cpu::CortexM4, Isa::Thumb);
    check_rejected_like_llvm("subs.w pc, lr, #0", Cpu::CortexA7, Isa::Thumb);
    check_rejected_like_llvm("subs.w pc, lr, #4", Cpu::CortexM4, Isa::Thumb);
    for source in [
        "itte al\nnop\nnop\nnop",
        "ITte al\nnop\nnop\nnop",
        "itet al\nnop\nnop\nnop",
        "itee al\nnop\nnop\nnop",
        "ittte al\nnop\nnop\nnop\nnop",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
    let mut batch = Batch::new(Isa::Thumb);
    batch.add("ittt al\nnop\nnop\nnop", Cpu::CortexA7);
    batch.add("itttt al\nnop\nnop\nnop\nnop", Cpu::CortexA7);
    batch.check();
    for source in [
        "ldrb.w r1, [r2, #-4294967296]!",
        "ldrh.w r1, [r2, #-4294967296]!",
        "ldrsb.w r1, [r2, #-4294967296]!",
        "strb.w r1, [r2, #-4294967296]!",
        "strb.w r1, [r2, #-0]!",
        "str.w r3, [pc], #-4294967296",
        "ldr.w r3, [pc], #-0",
        "ldrb.w r3, [r2], #-0",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
    // IT in ARM state emits nothing and keeps its conditions.
    for cpu in [Cpu::CortexA7, Cpu::CortexR5, Cpu::Arm7Tdmi] {
        let mut batch = Batch::new(Isa::A32);
        for source in [
            "it eq\nnopeq",
            "it eq\naddeq r0, r1, r2",
            "it al\nnop",
            "itt ne\nmovne r0, r1\nmovne r0, r1",
            "ite eq\nmoveq r0, r1\nmovne r0, r1",
            "it eq\naddeq r0, r1, r2\nit ne\naddne r0, r1, r2",
        ] {
            batch.add(source, cpu);
        }
        batch.check();
    }
    check_rejected_like_llvm("it eq\nnop", Cpu::CortexA7, Isa::A32);
}

/// Literal pools belong to their section: a section switch does not flush
/// them (LLVM emits a pool at `.ltorg` or at the end of its own section).
#[test]
fn literal_pools_across_sections_match_llvm() {
    for isa in [Isa::A32, Isa::Thumb] {
        for source in [
            ".data\n.word 5\n.text\nldr r1, =0x12345678",
            ".section .data\n.text\nldr r1, =0x12345678",
            ".text\nnop\nldr r1, =0x12345678\n.data\n.word 5\n.text\nnop\nldr r2, =0x1234567",
            ".text\nldr r1, =0x12345678\n.data\n.word 5\n.text\nnop\n.ltorg\nnop",
            ".text\nldr r1, =0x12345678\n.section .foo,\"aw\"\n.word 1\n.text\nldr r2, =0x12345678\nnop",
            ".text\nnop\n.data\n.word 1\n.text\nldr r1, =0x12345678\n.bss\n.text\nnop",
        ] {
            check(isa, source, Cpu::CortexA7, 0, &[]);
        }
        check(
            isa,
            ".data\nsym: .word 1\n.text\nldr r1, =sym\n.data\n.word 2\n.text\nldr r2, =sym\n.ltorg\nnop",
            Cpu::CortexA7,
            0x0800_0000,
            &[(".data", 0x2000_0000)],
        );
    }
}

// ---------------------------------------------------------------------------
// The gap-filling round: system instructions, Thumb DSP, and the bugs the
// probes against LLVM found.
// ---------------------------------------------------------------------------

/// Assembles each line for each CPU and compares with LLVM.
fn check_lines(isa: Isa, cpus: &[Cpu], lines: &[&str]) {
    for &cpu in cpus {
        let mut batch = Batch::new(isa);
        for line in lines {
            batch.add(line, cpu);
        }
        batch.check();
    }
}

fn check_rejected_all(isa: Isa, cpus: &[Cpu], lines: &[&str]) {
    for &cpu in cpus {
        for line in lines {
            check_rejected_like_llvm(line, cpu, isa);
        }
    }
}

const THUMB_CPUS: [Cpu; 4] = [Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5, Cpu::Arm7Tdmi];
const A32_CPUS: [Cpu; 3] = [Cpu::CortexA7, Cpu::CortexR5, Cpu::Arm7Tdmi];

#[test]
fn cps_forms_match_llvm() {
    // The flag forms exist everywhere; Thumb has narrow encodings of them.
    let flags = [
        "cpsie i",
        "cpsie f",
        "cpsie if",
        "cpsie aif",
        "cpsid i",
        "cpsid af",
        "cpsid aif",
        "cpsie I",
    ];
    check_lines(Isa::Thumb, &THUMB_CPUS, &flags);
    check_lines(Isa::Thumb, &THUMB_CPUS, &["cpsie.n i", "cpsid.n aif"]);
    check_lines(Isa::A32, &A32_CPUS, &flags);
    // Modes, the bare spellings (`cps #2` and `cps #3`) and `.w` need ARMv6T2
    // in Thumb state.
    let wide = [
        "cps #0",
        "cps #19",
        "cps #31",
        "cps.w #16",
        "cpsie",
        "cpsid",
        "cpsie.n",
        "cpsie i, #19",
        "cpsid aif, #0x13",
        "cpsie.w i",
        "cpsid.w af",
        "cpsie.w if, #16",
    ];
    check_lines(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexR5], &wide);
    let arm = [
        "cps #0",
        "cps #19",
        "cps #31",
        "cpsie",
        "cpsid",
        "cpsie.w",
        "cpsie i, #19",
        "cpsid aif, #0x13",
        "cpsid.w f, #31",
    ];
    check_lines(Isa::A32, &A32_CPUS, &arm);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::Arm7Tdmi],
        &["cps #19", "cpsie", "cpsie.w i", "cpsie i, #19"],
    );
    check_rejected_all(
        Isa::A32,
        &A32_CPUS,
        &[
            "cpsie iif",
            "cpsie ii",
            "cpsie x",
            "cpsie #19",
            "cpsid #0",
            "cps #32",
            "cps #-1",
            "cps i",
            "cps i, #19",
            "cpsie i, #32",
            "cpsieeq i",
            "cpseq #19",
            "cpsie i, #19, #1",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "cpsie iif",
            "cpsie #19",
            "cpsid.w",
            "cps #32",
            "cps #-1",
            "cps i",
            "cpsid x",
        ],
    );
}

/// LLVM masks the mode of a Thumb `cpsie i, #mode` to five bits, so that
/// `#32` assembles as mode 0.  Here it is an error, as it is in ARM state.
#[test]
fn thumb_cps_mode_out_of_range_is_rejected() {
    for source in ["cpsie i, #32", "cpsid aif, #-1", "cpsie.w f, #100"] {
        let full = format!(".syntax unified\n.thumb\n{source}\n");
        assert!(assemble(&full, &AsmConfig::arm(Cpu::CortexA7, Isa::Thumb)).is_err());
        assert!(!llvm_rejects(source, Cpu::CortexA7, Isa::Thumb));
    }
}

#[test]
fn rfe_srs_match_llvm() {
    let both = [
        "rfe sp",
        "rfe sp!",
        "rfe r0",
        "rfe lr!",
        "rfeia r1",
        "rfeia r12!",
        "rfefd sp!",
        "rfedb sp",
        "rfedb r3!",
        "rfeea r0",
        "srs #19",
        "srs #19!",
        "srs sp, #19",
        "srs sp!, #16",
        "srsia #0",
        "srsdb #31",
        "srsdb sp!, #17",
        "srsfd #19!",
        "srsea sp, #19",
    ];
    check_lines(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexR5], &both);
    let mut arm = both.to_vec();
    arm.extend([
        "rfeda r0",
        "rfeib r0!",
        "rfefa sp",
        "rfeed sp!",
        "srsda #19",
        "srsib sp!, #19",
        "srsfa #19",
        "srsed sp, #31",
        "rfe.w sp",
        "srs.w #19",
    ]);
    check_lines(Isa::A32, &A32_CPUS, &arm);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexR5],
        &[
            "rfeda sp",
            "rfeib sp",
            "srsda #19",
            "srsib #19",
            "rfe.w sp",
            "srs.w #19",
            "srs r0, #19",
            "srs sp, #32",
            "rfe",
            "rfe #1",
            "rfeeq sp",
            "srs #19, sp",
        ],
    );
    check_rejected_all(Isa::Thumb, &[Cpu::CortexM4, Cpu::Arm7Tdmi], &["rfe sp"]);
    // LLVM assembles `srs #mode` (but not `srs sp, #mode`) for the Cortex-M4,
    // which has no SRS (ARMv7-M leaves it undefined); this crate rejects it.
    for source in ["srs #19", "srsdb #19!"] {
        let full = format!(".syntax unified\n.thumb\n{source}\n");
        assert!(assemble(&full, &AsmConfig::arm(Cpu::CortexM4, Isa::Thumb)).is_err());
        assert!(!llvm_rejects(source, Cpu::CortexM4, Isa::Thumb));
    }
    check_rejected_all(
        Isa::A32,
        &A32_CPUS,
        &[
            "srs r0, #19",
            "srs sp, #32",
            "srs #-1",
            "rfe",
            "rfeeq sp",
            "srseq #19",
            "rfe r0!!",
        ],
    );
}

#[test]
fn hvc_smc_eret_bxj_match_llvm() {
    let a7 = [
        "hvc #0",
        "hvc #1",
        "hvc #0xffff",
        "smc #0",
        "smc #15",
        "eret",
        "bxj r0",
        "bxj lr",
    ];
    check_lines(Isa::Thumb, &[Cpu::CortexA7], &a7);
    let mut arm = a7.to_vec();
    arm.extend([
        "ereteq", "smceq #1", "bxjeq r2", "bxj sp", "bxj pc", "eret.w",
    ]);
    check_lines(Isa::A32, &[Cpu::CortexA7], &arm);
    check_lines(Isa::Thumb, &[Cpu::CortexR5], &["bxj r0"]);
    check_lines(
        Isa::A32,
        &[Cpu::CortexR5, Cpu::Arm7Tdmi],
        &["bxj r0", "bxjeq r1"],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexR5, Cpu::Arm7Tdmi],
        &["hvc #0", "smc #0", "eret"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexR5, Cpu::Arm7Tdmi],
        &["hvc #0", "smc #0", "eret"],
    );
    check_rejected_all(Isa::Thumb, &[Cpu::CortexM4, Cpu::Arm7Tdmi], &["bxj r0"]);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "bxj sp",
            "bxj pc",
            "eret.w",
            "hvc #0x10000",
            "hvc #-1",
            "smc #16",
            "hvc",
            "smc",
            "eret r0",
            "bxj",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["hvceq #1", "hvc #0x10000", "smc #16", "bxj", "eret r0"],
    );
}

#[test]
fn speculation_barriers_match_llvm() {
    let lines = ["ssbb", "pssbb", "csdb"];
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &lines,
    );
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines);
    check_rejected_all(Isa::Thumb, &[Cpu::Arm7Tdmi], &lines);
    check_rejected_all(Isa::A32, &[Cpu::Arm7Tdmi], &lines);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["csdbeq", "ssbb r0", "pssbbeq"],
    );
}

#[test]
fn setend_in_thumb_matches_llvm() {
    let lines = ["setend be", "setend le", "setend BE"];
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexR5, Cpu::Arm7Tdmi],
        &lines,
    );
    check_lines(Isa::A32, &A32_CPUS, &lines);
    check_rejected_all(Isa::Thumb, &[Cpu::CortexM4], &lines);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["setend", "setend r0", "setend xe"],
    );
}

#[test]
fn thumb_dsp_extensions_match_llvm() {
    let lines = [
        "ssat16 r0, #1, r1",
        "ssat16 r2, #16, r3",
        "usat16 r0, #0, r1",
        "usat16 r2, #15, r3",
        "umaal r0, r1, r2, r3",
        "smlaldx r0, r1, r2, r3",
        "smlsldx r0, r1, r2, r3",
        "smuadx r0, r1, r2",
        "smusdx r0, r1, r2",
        "smladx r0, r1, r2, r3",
        "smlsdx r0, r1, r2, r3",
        "smmulr r0, r1, r2",
        "smmlar r0, r1, r2, r3",
        "smmlsr r0, r1, r2, r3",
        "smulwb r0, r1, r2",
        "smulwt r0, r1, r2",
        "smlawb r0, r1, r2, r3",
        "smlawt r0, r1, r2, r3",
    ];
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &lines,
    );
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines);
    check_rejected_all(Isa::Thumb, &[Cpu::Arm7Tdmi], &lines);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ssat16 r0, #0, r1",
            "ssat16 r0, #17, r1",
            "usat16 r0, #16, r1",
            "usat16 r0, #-1, r1",
        ],
    );
}

#[test]
fn barrier_option_names_match_llvm() {
    let mut lines = Vec::new();
    for mnemonic in ["dmb", "dsb"] {
        for option in [
            "sy", "st", "ish", "ishst", "nsh", "nshst", "osh", "oshst", "sh", "shst", "un", "unst",
            "SY", "Ish", "#0", "#15", "", "#-0",
        ] {
            lines.push(format!("{mnemonic} {option}"));
        }
    }
    for option in ["sy", "SY", "#0", "#15", "", "#-0"] {
        lines.push(format!("isb {option}"));
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &lines,
    );
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines);
    // The load-barrier options and ISB's other names came later than this LLVM.
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "dmb ld",
            "dmb ishld",
            "dsb nshld",
            "dmb oshld",
            "isb ish",
            "isb st",
            "isb nsh",
            "dmb #16",
            "dsb #-1",
            "dmb foo",
            "isb #16",
            "dbg #16",
            "dbg #-1",
            "dbg #19",
            "dbg",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "dmb ishld",
            "dsb ld",
            "isb ish",
            "dmb #16",
            "dbg #16",
            "dbg #19",
            "dbg #-1",
        ],
    );
    check_lines(Isa::Thumb, &[Cpu::CortexA7], &["dbg #0", "dbg #15"]);
    check_lines(Isa::A32, &[Cpu::CortexA7], &["dbg #0", "dbg #15"]);
}

#[test]
fn bug_fixes_from_the_gap_round_match_llvm() {
    // Thumb ADD/SUB with SP as the destination only when the source is SP too.
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7],
        &[
            "add.w sp, r0, #1",
            "adds sp, r0, #1",
            "sub.w sp, r0, #1",
            "addw sp, r0, #1",
        ],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7],
        &[
            "add.w sp, sp, #1",
            "add sp, #8",
            "sub.w sp, sp, #4",
            "addw sp, sp, #1",
            "add.w r0, sp, #4",
        ],
    );
    // `ldr.w pc, =X` is not an instruction (a constant becomes a MOV).
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7],
        &["ldr.w pc, =0x12345678", "ldr.w pc, =sym"],
    );
    // A rotation by zero is accepted by the extends; `rrx` is not.
    let extends = [
        "sxth r0, r1, ror #0",
        "sxtb r2, r3, ror #0",
        "uxth r0, r1, ror #0",
        "uxtb r4, r5, ror #0",
        "sxth r8, r1, ror #0",
        "sxtb.w r0, r1, ror #0",
        "sxtah r0, r1, r2, ror #0",
        "uxtab16 r0, r1, r2, ror #0",
        "sxtb16 r0, r1, ror #0",
    ];
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &extends,
    );
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &extends);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "sxth r0, r1, rrx",
            "sxth r0, r1, ror #1",
            "sxth r0, r1, lsl #8",
        ],
    );
    // Narrow shifts with an implied first source.
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::Arm7Tdmi],
        &[
            "lsls r0, #1",
            "lsrs r1, #32",
            "asrs r2, #5",
            "lsls r0, #0",
            "asrs r7, #32",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["lsls r0, #32", "lsrs r0, #33", "asrs r0, #0"],
    );
    // `!` belongs to the base register of a block transfer only.
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "add sp!, #19",
            "bx r0!",
            "mov r0!, r1",
            "push {r0}!",
            "ldr r0!, [r1]",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["add sp!, #19", "bx r0!", "mov r0!, r1"],
    );
    // Untyped VMOV between D registers is NEON's VORR; an immediate needs a type.
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7],
        &["vmov.f64 d0, d1", "vmov.f64 d0, #1.0", "vmov.f32 s0, #1.0"],
    );
    check_lines(Isa::Thumb, &[Cpu::CortexA7], &["vmov.f64 d0, d1"]);
    // (Bytes from `llc -mcpu=cortex-a7`; the rustc target of the other tests
    // has no NEON.)
    for (isa, source, expected) in [
        (
            Isa::A32,
            "vmov d17, d3\nvmov d0, d1\nvmov d3, d17",
            "131163f2110121f2b13121f2",
        ),
        (Isa::Thumb, "vmov d17, d3\nvmov d0, d1", "63ef131121ef1101"),
    ] {
        let directive = if isa == Isa::Thumb { ".thumb" } else { ".arm" };
        let output = assemble(
            &format!(".syntax unified\n{directive}\n{source}\n"),
            &AsmConfig::arm(Cpu::CortexA7, isa),
        )
        .unwrap();
        let hex: String = output
            .text_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hex, expected);
    }
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7, Cpu::CortexR5],
        &["vmov d0, #1.0", "vmov s0, #1.0"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["vmov d0, #1.0", "vmov s0, #1.0"],
    );
    // ARMv4T has no extend rotation in ARM state.
    check_rejected_all(
        Isa::A32,
        &[Cpu::Arm7Tdmi],
        &[
            "sxtb r0, r1, ror #8",
            "uxtah r0, r1, r2, ror #16",
            "uxtb16 r0, r1, ror #24",
        ],
    );
    // No two-operand shifted `add.w`, `sub.w` or `rsb.w`.
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7],
        &[
            "add.w r0, r1, lsl #1",
            "rsb.w r0, r1, ror #8",
            "adds.w r0, r1, lsl #1",
        ],
    );
}

/// `.w` spellings that LLVM does not know for Thumb instructions that have
/// only a 32-bit encoding.
#[test]
fn rejected_wide_spellings_match_llvm() {
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "adc.w r0, r1, #1",
            "mul.w r0, r1, r2",
            "sdiv.w r0, r1, r2",
            "ldrd.w r0, r1, [r2]",
            "strd.w r0, r1, [r2]",
            "ldrex.w r0, [r1]",
            "smmul.w r0, r1, r2",
            "uxtab.w r0, r1, r2",
            "ldrt.w r0, [r1]",
        ],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "adc.w r0, r1, r2",
            "adc.w r0, r1, r2, lsl #1",
            "ldr.w r0, [r1, #4]!",
            "add.w r0, r1, r2",
        ],
    );
}

#[test]
fn two_operand_data_processing_matches_llvm() {
    let lines = [
        "add r1, r2",
        "adds r1, r2",
        "add r1, #3",
        "and r1, #3",
        "orr r1, r2",
        "eor r1, r2, lsl #3",
        "bic r1, r2",
        "bic r1, #0xff00",
        "sub r1, r2, asr #4",
        "sbc r1, r2",
        "adc r1, #1",
        "rsb r1, r2",
        "rsb r1, #0",
        "lsl r1, r2",
        "lsr r1, #3",
        "asr r1, r2",
        "ror r1, #3",
        "sdiv r1, r2",
        "udiv r1, r2",
        "addeq r1, r2",
        "orr r1, r2, ror r3",
    ];
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines);
    check_lines(
        Isa::A32,
        &[Cpu::Arm7Tdmi],
        &lines
            .iter()
            .copied()
            .filter(|l| !l.contains("div"))
            .collect::<Vec<_>>(),
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7],
        &[
            "sdiv r1, r2",
            "udiv r1, r2",
            "orr r1, r2, lsl #3",
            "and r1, r2, lsl #1",
            "adc r1, r2, lsl #1",
            "eor.w r1, r2, lsl #3",
            "bic r1, r2",
            "add r1, r2",
            "orn r1, r2",
            "orn r1, r2, lsl #1",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["rsc r1, r2", "sdiv.w r1, r2"],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["add r1", "add r1, r2, r3, r4", "sdiv r1", "orn r1, r2"],
    );
}

/// The 3-byte pad before `.arm` is the A32 NOP's low bytes (00 00 a0), and
/// `#-0` differs between the instruction sets (a known difference, below).
#[test]
fn arm_directive_after_odd_thumb_code_pads_like_llvm() {
    for source in [
        ".thumb\nnop\n.byte 1\n.arm\nnop",
        ".thumb\n.byte 1\n.arm\nnop",
        ".thumb\n.byte 1, 2\n.arm\nnop",
        ".thumb\n.byte 1, 2, 3\n.arm\nnop",
        ".thumb\n.byte 1\n.arm\n.byte 2\n.thumb\nnop",
    ] {
        check(Isa::Thumb, source, Cpu::CortexA7, 0, &[]);
    }
}

/// Known difference: in Thumb state LLVM reads `#-0` of a modified-immediate
/// operand as 0x80000000 (so `add r0, #-0` is `add r0, r0, #0x80000000`),
/// where ARM state and this crate read it as 0.  The source says "subtract
/// zero", so this crate keeps that meaning.
#[test]
fn negative_zero_immediate_is_zero() {
    for (source, expected) in [
        (".arm\nadd r0, r1, #-0", [0x00, 0x00, 0x81, 0xe2]),
        (".arm\nmov r0, #-0", [0x00, 0x00, 0xa0, 0xe3]),
    ] {
        let output = assemble(
            &format!(".syntax unified\n{source}\n"),
            &AsmConfig::arm(Cpu::CortexA7, Isa::A32),
        )
        .unwrap();
        assert_eq!(output.text_bytes(), expected);
        check(Isa::A32, source, Cpu::CortexA7, 0, &[]);
    }
}

#[test]
fn register_pair_shorthand_and_dual_register_offsets_match_llvm() {
    // `ldrd r0, [r1]` names the pair r0, r1.
    let a32 = [
        "ldrd r0, [r1]",
        "ldrd r2, [r3, #-8]",
        "strd r10, [sp, #8]",
        "ldrd r0, [pc, #4]",
        "ldrdeq r4, [r1]",
        "ldrd.w r0, [r1]",
        "ldrexd r0, [r1]",
        "ldrexd r2, [r3]",
        "strexd r4, r0, [r1]",
        "strexd r0, r2, [r1]",
        // Register offsets (both addressing modes) of the dual loads and stores.
        "ldrd r0, r1, [r2, r3]",
        "ldrd r0, r1, [r2, -r3]",
        "ldrd r0, r1, [r2, +r3]",
        "ldrd r0, r1, [r2, r3]!",
        "ldrd r0, r1, [r2], r3",
        "ldrd r0, r1, [r2], -r3",
        "strd r2, r3, [r4], r5",
        "strd r0, r1, [r2, r3]",
        "ldrd r0, r1, [r2, pc]",
    ];
    // (`ldrd r0, [r1, r2]` needs a register offset form: also checked.)
    let mut lines = a32.to_vec();
    lines.extend(["ldrd r0, [r1, r2]", "strd r0, [r1, r2]"]);
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "ldrd r1, [r2]",
            "ldrd r12, [r1]",
            "ldrd r14, [r1]",
            "ldrd r0, [r1], #4",
            "ldrd r0, r1, [r0, r3]!",
            "ldrd r0, r1, [r2, r3, lsl #1]",
            "ldrexd r1, [r2]",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::Arm7Tdmi],
        &["ldrd r0, [r1]", "ldrd r0, r1, [r2, r3]"],
    );
    let thumb = [
        "ldrd r0, [r1]",
        "ldrd r1, [r2]",
        "ldrd r2, [r3, #-8]",
        "ldrd r10, [sp, #8]",
        "strd r11, [r1]",
        "ldrd r0, [pc, #4]",
    ];
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &thumb,
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ldrd.w r0, [r1]",
            "ldrd r12, [r1]",
            "ldrd r0, [r1], #4",
            "ldrd r0, [r1, r2]",
        ],
    );
    // LDREXD and STREXD in Thumb state.
    let exclusive = [
        "ldrexd r0, r1, [r2]",
        "ldrexd r0, [r1]",
        "ldrexd r1, [r2]",
        "ldrexd r2, r0, [r1]",
        "strexd r2, r0, r1, [r3]",
        "strexd r2, r0, [r1]",
        "strexd r0, r2, [r1]",
    ];
    check_lines(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexR5], &exclusive);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4],
        &["ldrexd r0, r1, [r2]", "strexd r2, r0, r1, [r3]"],
    );
}

#[test]
fn ldmea_pc_relative_offsets_and_adr_immediates_match_llvm() {
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &[
            "ldmea r0, {r1}",
            "ldmea r0!, {r1, r2}",
            "ldmea sp!, {r4, lr}",
            "ldmea.w r0, {r1-r3}",
        ],
    );
    // `adr rd, #offset` and `ldr rt, #offset` are PC-relative with a literal offset.
    let thumb = [
        "adr r0, #0",
        "adr r0, #4",
        "adr r0, #1020",
        "adr r0, #1",
        "adr r0, #1024",
        "adr r0, #-4",
        "adr r0, #-1",
        "adr r8, #4",
        "adr.w r0, #4",
        "adr.w r0, #0",
        "adr r0, #4095",
        "adr r0, #-4095",
        "ldr r0, #0",
        "ldr r0, #4",
        "ldr r0, #1020",
        "ldr r0, #1",
        "ldr r0, #-4",
        "ldr r8, #4",
        "ldr.w r0, #4",
        "ldr.n r0, #1",
        "ldrb r0, #4",
        "ldrh r0, #-4",
        "ldrsb r0, #1020",
        "ldrsh r0, #1",
    ];
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &thumb,
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["adr r0, #0", "adr r0, #4", "adr r0, #1020", "ldr r0, #4"],
    );
    let a32 = [
        "adr r0, #0",
        "adr r0, #4",
        "adr r0, #-4",
        "adr r0, #1024",
        "adr r0, #-4096",
        "adr r8, #0x100000",
        "adreq r0, #4",
        "adr sp, #4",
    ];
    check_lines(Isa::A32, &A32_CPUS, &a32);
    check_rejected_all(Isa::A32, &[Cpu::CortexA7], &["ldr r0, #4", "ldrb r0, #1"]);
    // LLVM truncates offsets beyond 12 bits without a diagnostic; here they are errors.
    for source in [
        "adr r0, #4096",
        "adr r0, #-5000",
        "ldr r0, #4096",
        "ldrh r0, #-4096",
    ] {
        let full = format!(".syntax unified\n.thumb\n{source}\n");
        assert!(assemble(&full, &AsmConfig::arm(Cpu::CortexA7, Isa::Thumb)).is_err());
        assert!(!llvm_rejects(source, Cpu::CortexA7, Isa::Thumb));
    }
}

#[test]
fn plus_register_offsets_and_untyped_vsqrt_match_llvm() {
    let lines = [
        "ldr r0, [r1, +r2]",
        "ldr r0, [r1], +r2",
        "ldrh r0, [r1, +r2]",
        "ldr r0, [r1, +r2, lsl #2]",
        "str r0, [r1, +r2]!",
    ];
    check_lines(Isa::A32, &[Cpu::CortexA7], &lines);
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ldr r0, [r1, +r2]",
            "ldrh r0, [r1, +r2]",
            "ldr r0, [r1, +r2, lsl #2]",
        ],
    );
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7],
        &["vsqrt s0, s1", "vsqrt d0, d1", "vsqrteq s0, s1"],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7],
        &["vsqrt s0, s1"],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["vabs s0, s1", "vneg d0, d1", "vadd s0, s1, s2"],
    );
}

/// ARM state takes an `it` with an else after `al` (and ignores it); Thumb
/// state calls it unpredictable.
#[test]
fn it_al_with_else_in_arm_state_matches_llvm() {
    for source in ["ite al\nnop", "ittee al\nnop", "itt al\nnop\nnop"] {
        check(Isa::A32, source, Cpu::CortexA7, 0, &[]);
    }
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ite al\nnop\nnop",
            "ittee al\nnop\nnop\nnop\nnop",
            "itee al\nnop\nnop\nnop",
        ],
    );
}

#[test]
fn coprocessor_instructions_match_llvm() {
    let mut lines: Vec<String> = Vec::new();
    for mnemonic in ["mcr", "mrc"] {
        for operands in [
            "p15, #0, r0, c1, c2, #3",
            "p15, #7, r1, c15, c15, #7",
            "p15, #0, r0, c1, c2",
            "p15, 0, r0, c1, c2",
            "p15, #0, r0, cr1, c2",
            "P15, #0, R0, C1, C2",
            "p0, #0, r0, c0, c0, #0",
            "p15, #0, r12, c1, c2",
        ] {
            lines.push(format!("{mnemonic} {operands}"));
            lines.push(format!("{mnemonic}2 {operands}"));
        }
    }
    lines.push("mrc p15, #0, apsr_nzcv, c1, c2".into());
    lines.push("mrc2 p15, #0, apsr_nzcv, c1, c2, #5".into());
    for mnemonic in ["mcrr", "mrrc"] {
        for operands in [
            "p15, #0, r0, r1, c2",
            "p15, #15, r0, r1, c15",
            "p15, #0, r1, r0, c2",
            "p15, #0, r0, r0, c2",
        ] {
            lines.push(format!("{mnemonic} {operands}"));
            lines.push(format!("{mnemonic}2 {operands}"));
        }
    }
    for operands in [
        "p15, #0, c1, c2, c3, #0",
        "p15, #15, c1, c2, c3, #7",
        "p0, #3, c15, c0, c9, #1",
    ] {
        lines.push(format!("cdp {operands}"));
        lines.push(format!("cdp2 {operands}"));
    }
    for mnemonic in [
        "ldc", "ldcl", "ldc2", "ldc2l", "stc", "stcl", "stc2", "stc2l",
    ] {
        for operands in [
            "p14, c1, [r0]",
            "p14, c1, [r0, #4]",
            "p14, c1, [r0, #-4]",
            "p14, c1, [r0, #1020]",
            "p14, c1, [r0, #-1020]",
            "p14, c1, [r0, #4]!",
            "p14, c1, [r0], #4",
            "p14, c1, [r0], #-4",
            "p14, c1, [r0], {5}",
            "p14, c1, [r0], {255}",
            "p14, c15, [pc, #4]",
            "p14, c1, [sp, #8]",
            "p14, c1, [r0, #-0]",
            "p14, c1, [r0, #0]!",
        ] {
            lines.push(format!("{mnemonic} {operands}"));
        }
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    // Every CPU has them in ARM state, and all but the ARMv4T core in Thumb state.
    check_lines(Isa::A32, &A32_CPUS, &lines);
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &lines,
    );
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "mcreq p15, #0, r0, c1, c2",
            "ldceq p14, c1, [r0]",
            "ldcleq p14, c1, [r0]",
            "cdpeq p1, #0, c1, c2, c3, #0",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["mcr p15, #0, r0, c1, c2", "ldc p14, c1, [r0]"],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "mcr p16, #0, r0, c1, c2",
            "mcr p15, #8, r0, c1, c2",
            "mcr p15, #0, r0, c16, c2",
            "mcr p15, #0, r0, c1, c2, #8",
            "mcr p15, #0, r0, c1, c2, #-1",
            "mcr p15, #0, apsr_nzcv, c1, c2",
            "mrc p15, #0, pc, c1, c2",
            "mcr2eq p15, #0, r0, c1, c2",
            "cdp p15, #0, c1, c2, c3",
            "mcrr p15, #16, r0, r1, c2",
            "mcrr p15, #0, r0, pc, c2",
            "ldc p14, c1, [r0, #2]",
            "ldc p14, c1, [r0, #1024]",
            "ldc p14, c1, [r0, r1]",
            "ldc p14, c1, [r0], {256}",
            "ldc p14, c16, [r0]",
            "ldc2eq p14, c1, [r0]",
            "stc p14, c1, [r0], -r1",
            "mcr p15, #0, r0",
        ],
    );
}

/// `sub rd, #-n` has no negated alias in LLVM (only the 16-bit `subs` turns
/// into `adds`, when the immediate is no modified immediate as it stands),
/// and the DSP forms have no `.w` spelling.
#[test]
fn two_operand_sub_with_negative_immediates_matches_llvm() {
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &[
            "sub r1, #-1",
            "subs r1, #-1",
            "subs r1, #-255",
            "sub r1, r1, #-1",
            "sub r1, r2, #-1",
            "sub r1, r1, #-257",
            "subw r1, r1, #-1",
            "subs r1, #3",
            "sub r9, #-1",
        ],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["subs r1, #-255", "subs r1, #3"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4],
        &[
            "sub r1, #-256",
            "sub r1, #-4095",
            "subs r1, #-256",
            "subw r1, #-1",
        ],
    );
    check_rejected_all(Isa::Thumb, &[Cpu::Arm7Tdmi], &["subs r1, #-1"]);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "smlaldx.w r1, r2, r3, r4",
            "smulwb.w r1, r2, r3",
            "smuadx.w r1, r2, r3",
            "smmulr.w r1, r2, r3",
            "umaal.w r1, r2, r3, r4",
            "ldrexd.w r1, r3, [r2]",
            "orn.w r1, r2, lsl #1",
            "orns.w r1, r2, ror #8",
        ],
    );
}

#[test]
fn location_counter_symbol_matches_llvm() {
    // Each snippet is a whole program: `.` depends on where it stands.
    for source in [
        "b .",
        "nop\nb .+8\nnop\nnop",
        "nop\nbl .\nbeq .\nldr r0, .\nnop",
        "adr r0, .\nadr r1, .+8\nnop\nnop\nnop",
    ] {
        for cpu in [Cpu::CortexA7, Cpu::CortexR5] {
            check_a32(source, cpu);
        }
    }
    for source in [
        "b .",
        "nop\nb .\nnop",
        "nop\nbeq .\nnop",
        "nop\nbl .+8\nnop\nnop\nnop",
        "nop\nldr r0, .+8\nnop\nnop\nnop",
    ] {
        for cpu in [Cpu::CortexA7, Cpu::CortexM4, Cpu::CortexR5] {
            check_thumb(source, cpu);
        }
    }
}

#[test]
fn thumb_branches_to_an_expression_are_32_bit_like_llvm() {
    // LLVM leaves the distance to `symbol + offset` to the linker, so those
    // branches (and `adr`) are always the 32-bit forms; `.n` makes no difference.
    for source in [
        "nop\nb .+0\nnop",
        "nop\nb .+2\nnop",
        "nop\nb .+4\nnop",
        "nop\nb .+8\nnop\nnop\nnop",
        "nop\nb .-2\nnop",
        "nop\nb .-4\nnop",
        "nop\nit eq\nbeq .+4\nnop",
        "nop\nb.n .+4\nnop",
        "nop\nb L+0\nnop\nL: nop",
        "nop\nb L+2\nnop\nnop\nL: nop",
        "nop\nb L-2\nnop\nnop\nL: nop",
        "nop\nL: nop\nb L+0\nnop",
        "nop\nb 1f+2\nnop\nnop\n1: nop",
        "nop\nb L\nnop\nL: nop",
        "nop\nb.w L\nnop\nL: nop",
        "nop\nadr r0, L+4\nnop\nnop\nnop\nnop\nL: nop",
        "nop\nadr r0, L\nnop\nnop\nnop\nnop\nL: nop",
        "nop\nldr r0, L+4\nnop\nnop\nnop\nL: nop",
    ] {
        for cpu in [Cpu::CortexA7, Cpu::CortexM4, Cpu::CortexR5] {
            check_thumb(source, cpu);
        }
    }
    // The 16-bit conditional branch and CBZ cannot take such a target at all.
    for source in [
        "nop\nbeq .+4\nnop",
        "nop\nbeq .-4\nnop",
        "nop\nbeq .+8\nnop\nnop\nnop",
        "nop\nbeq L+0\nnop\nL: nop",
        "nop\nbeq L+2\nnop\nnop\nL: nop",
        "nop\ncbz r0, .+2\nnop",
        "nop\ncbnz r0, .+6\nnop",
        "nop\ncbz r0, L+0\nnop\nnop\nL: nop",
    ] {
        check_rejected_all(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexM4], &[source]);
    }
}

#[test]
fn thumb_ldr_pc_without_offset_is_32_bit_like_llvm() {
    // `[pc]` is the wide load, `[pc, #0]` the narrow one.
    for cpu in [Cpu::CortexA7, Cpu::CortexM4, Cpu::CortexR5] {
        check_lines(
            Isa::Thumb,
            &[cpu],
            &[
                "ldr r0, [pc]",
                "ldr r7, [pc]",
                "ldr.n r0, [pc]",
                "ldr r0, [pc, #0]",
                "ldr r0, [pc, #4]",
            ],
        );
    }
    check_rejected_all(Isa::Thumb, &[Cpu::Arm7Tdmi], &["ldr r0, [pc]"]);
}

#[test]
fn two_operand_wide_add_and_sub_follow_llvm_exactly() {
    // `add.w sp, #4` and `sub.w sp, #8` are real forms (the usual prologue),
    // `add.w r1, #-4` is `sub.w r1, r1, #4`, `ldr.w r1, [pc, #-4]` is the
    // negative literal load.  The two-operand `add.w r1, #4` has no spelling.
    let accepted = [
        "add.w sp, #4",
        "add.w sp, #0",
        "add.w sp, #256",
        "add.w sp, #0xff00",
        "add.w sp, #-4",
        "add.w sp, #-0x1fe00",
        "sub.w sp, #8",
        "sub.w sp, #4096",
        "sub.w sp, #-1",
        "adds.w sp, #4",
        "subs.w sp, #8",
        "adds.w sp, #-4",
        "add.w r1, #-4",
        "add.w r8, #-255",
        "add.w r0, #-256",
        "add.w lr, #-4096",
        "add.w r7, #-0xff00",
        "adds.w r1, #-4",
        "adds.w r0, #-0x1fe00",
        "ldr.w r1, [pc, #-4]",
        "ldr.w r8, [pc, #-255]",
        "ldr.w sp, [pc, #-256]",
        "ldr.w pc, [pc, #-4095]",
        "ldr.w r0, [pc, #-0]",
    ];
    for cpu in [Cpu::CortexA7, Cpu::CortexM4, Cpu::CortexR5] {
        check_lines(Isa::Thumb, &[cpu], &accepted);
    }
    let rejected = [
        "add.w r1, #4",
        "add.w r1, #-1",
        "add.w r1, #0xffffffff",
        "add.w pc, #-4",
        "add.w sp, #4095",
        "add.w sp, #-4095",
        "sub.w r1, #4",
        "sub.w r1, #-4",
        "subs.w r1, #8",
        "ldr.w r1, [r2, #-4]",
        "ldr.w r1, [sp, #-4]",
    ];
    check_rejected_all(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexM4], &rejected);
}

#[test]
fn thumb_subs_with_a_small_negative_immediate_follows_llvm() {
    // `subs r1, #-n` is `adds r1, #n` only for 8 <= n <= 255 (n = 1 is the
    // wide form with the modified immediate 0xffffffff); n = 2..=7 does not exist.
    for cpu in [Cpu::CortexA7, Cpu::CortexM4] {
        check_lines(
            Isa::Thumb,
            &[cpu],
            &[
                "subs r1, #-1",
                "subs r1, #-8",
                "subs r1, #-255",
                "subs r1, r1, #-3",
            ],
        );
    }
    check_lines(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["subs r1, #-8", "subs r1, #-255"],
    );
    let rejected = [
        "subs r1, #-2",
        "subs r1, #-3",
        "subs r1, #-4",
        "subs r1, #-7",
    ];
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4, Cpu::Arm7Tdmi],
        &rejected,
    );
}

#[test]
fn negative_zero_in_adr_ldr_barriers_and_bitfields_matches_llvm() {
    // The memory-style offsets keep the "subtract zero" form LLVM gives them.
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4],
        &[
            "adr r0, #-0",
            "adr r8, #-0",
            "ldr r0, #-0",
            "ldr r8, #-0",
            "ldrb r0, #-0",
            "ldrh r8, #-0",
            "ldrsb r0, #-0",
            "ldrsh r0, #-0",
            "ldr r0, [pc, #-0]",
            "dmb #-0",
            "dsb #-0",
            "isb #-0",
            "bfc r0, #-0, #1",
            "bfi r0, r1, #-0, #1",
            "add sp, #-0",
            "add sp, sp, #-0",
            "sub sp, #-0",
            "sub sp, sp, #-0",
            "add r0, sp, #-0",
        ],
    );
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7, Cpu::CortexR5],
        &[
            "adr r0, #-0",
            "adr r8, #-0",
            "dmb #-0",
            "dsb #-0",
            "isb #-0",
            "bfc r0, #-0, #1",
            "bfi r0, r1, #-0, #1",
            "add r0, r1, #-0",
            "subs r0, #-0",
            "mov r0, #-0",
            "cmp r0, #-0",
        ],
    );
    // ARMv4T has no such forms; its narrow ADD and SUB with SP take #-0.
    check_lines(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["add sp, #-0", "sub sp, #-0", "add r0, sp, #-0"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &[
            "adr r0, #-0",
            "ldr r0, #-0",
            "adds r0, #-0",
            "movs r0, #-0",
            "cmp r0, #-0",
        ],
    );
    // LLVM rejects #-0 where the field is a plain number.
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "dbg #-0",
            "movw r0, #-0",
            "movt r0, #-0",
            "ubfx r0, r1, #-0, #1",
            "vcmp.f32 s0, #-0",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "dbg #-0",
            "movw r0, #-0",
            "ubfx r0, r1, #-0, #1",
            "vcmp.f32 s0, #-0",
        ],
    );
}

#[test]
fn negative_zero_in_thumb_data_processing_is_rejected() {
    // LLVM reads `#-0` as 0x80000000 in Thumb data processing (and the
    // 16-bit forms become 32-bit ones), which is not what the source says.
    // This crate rejects it where LLVM assembles it: write `#0`.
    for source in [
        "add r0, #-0",
        "adds r0, #-0",
        "add r0, r1, #-0",
        "add.w r0, r1, #-0",
        "sub r0, #-0",
        "subs r0, #-0",
        "mov r0, #-0",
        "movs r0, #-0",
        "mvn r0, #-0",
        "cmp r0, #-0",
        "cmn r0, #-0",
        "tst r0, #-0",
        "and r0, #-0",
        "orr r0, r1, #-0",
        "orn r0, r1, #-0",
        "eor r0, #-0",
        "bic r0, #-0",
        "adc r0, #-0",
        "sbc r0, #-0",
        "rsb r0, r1, #-0",
    ] {
        let error = assemble(
            &format!(".syntax unified\n.thumb\n{source}\n"),
            &AsmConfig::arm(Cpu::CortexA7, Isa::Thumb),
        )
        .expect_err(source);
        assert!(error.to_string().contains("#-0"), "{source}: {error}");
        // (LLVM accepts them, with the 0x80000000 immediate.)
    }
    // `#-2147483648` and `#0x80000000` are what LLVM's encoding means.
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "mov r0, #0x80000000",
            "add r0, r1, #0x80000000",
            "mov r0, #-2147483648",
        ],
    );
}

#[test]
fn adr_offsets_beyond_32_bits_are_rejected() {
    // LLVM truncates these to 0 (and so assembles `adr r0, #-2147483648` as
    // `sub r0, pc, #0`); this crate rejects them instead.
    for (isa, directive) in [(Isa::A32, ".arm"), (Isa::Thumb, ".thumb")] {
        for operand in ["#-2147483648", "#2147483648", "#-4294967296", "#4294967296"] {
            let error = assemble(
                &format!(".syntax unified\n{directive}\nadr r0, {operand}\n"),
                &AsmConfig::arm(Cpu::CortexA7, isa),
            )
            .expect_err(operand);
            assert!(error.to_string().contains("ADR"), "{operand}: {error}");
        }
    }
}

#[test]
fn vfp_accumulate_family_and_system_registers_match_llvm() {
    let mut lines: Vec<String> = Vec::new();
    for mnemonic in ["vmla", "vmls", "vnmla", "vnmls", "vnmul"] {
        lines.push(format!("{mnemonic}.f32 s0, s1, s2"));
        lines.push(format!("{mnemonic}.f64 d3, d4, d5"));
        lines.push(format!("{mnemonic}.f32 s31, s30, s29"));
    }
    for mnemonic in ["vfma", "vfms", "vfnma", "vfnms"] {
        lines.push(format!("{mnemonic}.f32 s0, s1, s2"));
        lines.push(format!("{mnemonic}.f64 d3, d4, d5"));
    }
    for line in [
        "vadd.f32 s0, s1",
        "vsub.f64 d0, d1",
        "vmul.f32 s0, s1",
        "vdiv.f64 d3, d4",
        "vnmul.f64 d0, d1",
    ] {
        lines.push(line.to_string());
    }
    for register in [
        "fpexc", "fpsid", "mvfr0", "mvfr1", "fpinst", "fpinst2", "FPEXC",
    ] {
        lines.push(format!("vmrs r0, {register}"));
        lines.push(format!("vmrs r1, {register}"));
    }
    for register in ["fpexc", "fpsid", "fpinst", "fpinst2"] {
        lines.push(format!("vmsr {register}, r0"));
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    check_lines(Isa::A32, &[Cpu::CortexA7], &lines);
    check_lines(Isa::Thumb, &[Cpu::CortexA7], &lines);
    let plain: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !line.contains("vf") && !line.contains("f64") && !line.contains("d3"))
        .collect();
    check_lines(Isa::Thumb, &[Cpu::CortexM4], &plain);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["vmsr mvfr0, r0", "vadd.f32 s0", "vmla.f32 s0, s1"],
    );
}

#[test]
fn swi_msr_immediate_unprivileged_halfwords_and_caret_match_llvm() {
    let lines = [
        "swi #5",
        "swieq #0xffffff",
        "msr cpsr_c, #0x13",
        "msr cpsr_fc, #0xf0000000",
        "msr spsr_fsxc, #0xf0000000",
        "msr cpsr, #0x13",
        "msr apsr_nzcvq, #0xf0000000",
        "msr apsr_g, #0xf",
        "msr apsr_g, r0",
        "msr apsr_nzcvqg, r0",
        "msreq cpsr_c, #1",
        "ldrht r0, [r1], r2",
        "ldrht r0, [r1], -r2",
        "strht r0, [r1], r2",
        "ldrsbt r0, [r1], r2",
        "ldrsht r0, [r1], -r2",
        "ldrhteq r0, [r1], r2",
        "ldm sp!, {r0, pc}^",
        "ldm r0, {r1, r2}^",
        "stm r0, {r1}^",
        "ldmia r0, {r1, pc}^",
        "ldmdb r0!, {r1, pc}^",
        "ldmfd sp!, {r0-r3, pc}^",
        "ldmeq sp!, {r0, pc}^",
        "stmdb sp, {r0-r12}^",
    ];
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines[..8]);
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7, Cpu::CortexR5, Cpu::Arm7Tdmi],
        &[lines[0], lines[1]],
    );
    check_lines(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines[8..]);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "msr cpsr_c, #0x12345",
            "ldrht r0, [r1], r2, lsl #1",
            "ldrht r0, [r1, r2]",
            "ldm r0!, {r1}^",
            "stm r0!, {r1}^",
        ],
    );
    // `^` has no Thumb encoding.
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4],
        &["ldm sp!, {r0, pc}^", "stm r0, {r1}^"],
    );
}

#[test]
fn coprocessor_operand_kinds_are_checked() {
    // Only `pN` names a coprocessor, `cN` or `crN` a coprocessor register,
    // and the opcodes are plain numbers.
    let rejected = [
        "mcr 15, 0, r0, c1, c0, 0",
        "mcr p15, 0, r0, 1, 0, 0",
        "mcr p15, c0, r0, c1, c0, 0",
        "mcr p15, 0, r0, p1, c0, 0",
        "mcr p15, 0, r0, c1, c0, c0",
        "mrc p15, 0, r0, c1, p0, 0",
        "mcr2 15, 0, r0, c1, c0, 0",
        "mrc2 p15, 0, r0, c1, c0, c0",
        "mcrr 15, 0, r0, r1, c0",
        "mcrr p15, 0, r0, r1, 0",
        "mrrc p15, 0, r0, r1, p0",
        "cdp p1, 2, 3, c4, c5, 6",
        "cdp p1, 2, c3, c4, 5, 6",
        "cdp c1, 2, c3, c4, c5, 6",
        "ldc 1, c2, [r0]",
        "ldc p1, 2, [r0]",
        "stc p1, p2, [r0]",
        "ldc2l c1, c2, [r0]",
    ];
    check_rejected_all(Isa::A32, &[Cpu::CortexA7], &rejected);
    check_rejected_all(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexM4], &rejected);
    // PC is no register of MCRR and MRRC in ARM state.
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "mcrr p15, #0, pc, r1, c0",
            "mrrc p15, #0, pc, r1, c0",
            "mcrr p15, #0, r0, pc, c0",
            "mcrr2 p15, #0, pc, r1, c0",
        ],
    );
}

#[test]
fn thumb_w_spellings_that_do_not_exist_are_rejected() {
    let lines = [
        "mcr.w p15, #0, r0, c1, c2, #3",
        "mrc.w p15, #0, r0, c1, c2, #3",
        "mcr2.w p15, #0, r0, c1, c2, #3",
        "mrc2.w p15, #0, r0, c1, c2",
        "mcrr.w p15, #0, r0, r1, c2",
        "mrrc2.w p15, #0, r0, r1, c2",
        "cdp.w p15, #0, c1, c2, c3, #0",
        "cdp2.w p15, #0, c1, c2, c3, #0",
        "ldc.w p14, c1, [r0]",
        "ldc2.w p14, c1, [r0]",
        "ldcl.w p14, c1, [r0]",
        "stcl.w p14, c1, [r0]",
        "stc2l.w p14, c1, [r0]",
        "ssbb.w",
        "pssbb.w",
        "vmrs.w r0, fpexc",
        "vmsr.w fpexc, r0",
        "vmrs.w apsr_nzcv, fpscr",
        "vmsr.w fpscr, r1",
        "vmov.w d0, d1",
        "vldr.w s0, [r0]",
        "vpush.w {s0}",
        "vpop.w {d0}",
        "clrex.w",
        "mrs.w r0, apsr",
        "msr.w apsr_nzcvq, r0",
        "tbb.w [r0, r1]",
        "tbh.w [r0, r1, lsl #1]",
        "bfc.w r0, #1, #2",
    ];
    check_rejected_all(Isa::Thumb, &[Cpu::CortexA7], &lines);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexR5],
        &["bxj.w r0", "ldrexd.w r0, r1, [r2]"],
    );
    check_rejected_all(Isa::Thumb, &[Cpu::CortexA7], &["smc.w #1"]);
    // `pli.w` does exist.
    check_lines(Isa::Thumb, &[Cpu::CortexA7], &["pli.w [r0]"]);
}

#[test]
fn vfp_system_registers_other_than_fpscr_take_no_pc() {
    let lines = [
        "vmrs pc, fpsid",
        "vmrs pc, fpexc",
        "vmrs pc, fpinst",
        "vmrs pc, fpinst2",
        "vmrs pc, mvfr0",
        "vmrs pc, mvfr1",
        "vmsr fpsid, pc",
        "vmsr fpexc, pc",
        "vmsr fpinst, pc",
        "vmsr fpinst2, pc",
    ];
    check_rejected_all(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines);
    check_rejected_all(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexM4], &lines);
    // FPSCR does: `vmrs pc, fpscr` is `vmrs apsr_nzcv, fpscr`.
    check_lines(Isa::A32, &[Cpu::CortexA7], &["vmrs apsr_nzcv, fpscr"]);
}

#[test]
fn unpredicable_instructions_in_it_blocks_follow_llvm() {
    // In Thumb state these take no condition and cannot be inside a block.
    let thumb_rejected = [
        "it eq\ncpsieeq i",
        "it al\ncpsie i",
        "it al\ncps #19",
        "it al\ncpsid if, #19",
        "it eq\nhvceq #1",
        "it al\nhvc #1",
        "it eq\nsetendeq be",
        "it al\nsetend be",
        "it eq\nssbbeq",
        "it eq\npssbbeq",
        "it eq\ncsdbeq",
    ];
    check_rejected_all(Isa::Thumb, &[Cpu::CortexA7], &thumb_rejected);
    // The ones with a predicate operand are fine.
    for source in [
        "it eq\nmcr2eq p15, #0, r0, c1, c2",
        "it al\ncdp2 p1, #2, c3, c4, c5, #6",
        "it eq\nldc2eq p1, c2, [r0]",
        "it eq\nrfeeq r0",
        "it al\nrfe r0",
        "it eq\nsrsdbeq sp, #19",
        "it al\nssbb",
        "it al\npssbb",
        "it al\ncsdb",
    ] {
        check_thumb(source, Cpu::CortexA7);
    }
    // The IT block of Thumb code outlives a switch to ARM state, where these
    // do not take it.
    let a32_rejected = [
        "it al\ncps #19",
        "it al\ncpsie i",
        "it al\nrfe r0",
        "it al\nsrs #19",
        "it al\nmcr2 p15, #0, r0, c1, c2",
        "it al\ncdp2 p1, #2, c3, c4, c5, #6",
        "it al\nldc2 p1, c2, [r0]",
        "it al\nhvc #1",
        "it al\nssbb",
        "it al\npssbb",
        "it al\nsetend be",
        "it al\ndmb ish",
        "it al\nbl .+4",
    ];
    check_rejected_all(Isa::A32, &[Cpu::CortexA7], &a32_rejected);
    for source in ["it al\ncsdb", "it eq\nbleq .+4", "it al\nbkpt #1"] {
        check_a32(source, Cpu::CortexA7);
    }
}

#[test]
fn thumb_rrx_operands_follow_llvm_register_rules() {
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4],
        &[
            "add r1, r2, rrx",
            "add r8, r2, rrx",
            "add sp, r1, rrx",
            "add r1, sp, r2, rrx",
            "add sp, sp, r1, rrx",
            "adds sp, sp, r1, rrx",
            "sub sp, sp, r1, rrx",
            "sub r1, sp, r2, rrx",
            "cmp sp, r1, rrx",
            "cmn sp, r1, rrx",
            "adc r1, r2, rrx",
            "and r1, r2, rrx",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4],
        &[
            "add pc, r2, rrx",
            "sub pc, r2, rrx",
            "add pc, r1, r2, rrx",
            "add sp, r1, r2, rrx",
            "add r1, r2, sp, rrx",
            "add r1, sp, sp, rrx",
            "add r1, pc, r2, rrx",
            "sub sp, r1, r2, rrx",
            "and sp, r1, r2, rrx",
            "adc r1, sp, r2, rrx",
            "mov sp, r1, rrx",
            "cmp sp, sp, rrx",
        ],
    );
}

#[test]
fn register_pairs_and_exclusives_follow_llvm_rules() {
    // The one-register shorthand does not take a register offset after the access.
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "ldrd r6, [r8], r3",
            "ldrd r0, [r4], -r0",
            "ldrd r6, [r0], +r1",
            "strd r2, [r8], r3",
            "strd r10, [r8], -r3",
            "ldrexd r0, r1, [r2, #0]",
            "ldrexd r0, [r2, #0]",
            "strexd r6, r0, r1, [r2, #0]",
            "ldrexd r12, [r2]",
            "strexd r2, r12, [r4]",
            "ldrexd r1, r2, [r2]",
        ],
    );
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "ldrd r6, r7, [r8], r3",
            "ldrd r6, [r8, r3]",
            "ldrexd r12, sp, [r2]",
            "strexd pc, r0, r1, [r2]",
            "ldrexd r10, [r2]",
            "strexd r6, r0, [r4]",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ldrexd r0, r1, [r2, #0]",
            "strexd r6, r0, r1, [r2, #0]",
            "strexd r6, r14, r15, [r0]",
            "ldrexd r12, sp, [r2]",
            "ldrexd sp, lr, [r2]",
            "strexd pc, r0, r1, [r2]",
            "strexd sp, r0, r1, [r2]",
        ],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ldrexd r6, r6, [r0]",
            "ldrexd r0, r1, [r2]",
            "strexd r6, r0, r1, [r2]",
        ],
    );
}

#[test]
fn location_counter_is_a_relocatable_value() {
    // `.` and labels are addresses: they can be added to and subtracted from,
    // but not multiplied.
    for source in [".word .*2", ".word .<<1", ".word -.", "L: .word L*2"] {
        check_rejected_all(Isa::A32, &[Cpu::CortexA7], &[source]);
    }
    for source in [
        ".word .\n.word .+4",
        "L1: nop\nL2: .word L2-L1\n.word (L2-L1)*2",
        ".word 1+.",
        ".word .-.",
    ] {
        check_a32(source, Cpu::CortexA7);
    }
}

#[test]
fn pc_base_with_and_without_an_explicit_zero_offset_follow_llvm() {
    // `[pc]` and `[pc, #0]` are different forms to LLVM.
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "ldrh r1, [pc]",
            "ldrsb r1, [pc]",
            "ldrsh r8, [pc]",
            "ldrex r0, [pc, #0]",
            "ldrt r0, [pc, #0]",
            "ldrbt r0, [pc, #0]",
            "ldrht r0, [pc, #0]",
            "ldrsbt r0, [pc, #0]",
        ],
    );
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "ldrh r1, [pc, #0]",
            "ldrsb r1, [pc, #0]",
            "ldrh pc, [pc]",
            "ldrex r0, [pc]",
            "ldrt r0, [pc]",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ldrexb r0, [pc, #0]",
            "ldrexh r0, [pc, #0]",
            "strexb r2, r0, [pc, #0]",
            "ldrb sp, [pc]",
            "ldrh sp, [pc]",
        ],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "ldrex r0, [pc, #0]",
            "ldrexb r0, [pc]",
            "ldrb sp, [pc, #0]",
            "ldrh sp, [pc, #0]",
            "ldrsb sp, [pc, #0]",
            "ldrsh sp, [pc, #0]",
        ],
    );
}

#[test]
fn error_messages_do_not_show_rust_debug_output() {
    for (source, isa) in [
        ("ldr.w r0, r1, r2, r3", Isa::Thumb),
        ("cbz r0, 1f\n1: nop", Isa::A32),
        ("add r0, [", Isa::Thumb),
        ("add r0, ,", Isa::A32),
        ("vadd.f32 s0, ?", Isa::A32),
        ("ldr r0, [r1, ]", Isa::A32),
        (".section ,\nnop", Isa::A32),
    ] {
        let directive = if isa == Isa::Thumb { ".thumb" } else { ".arm" };
        let result = assemble(
            &format!(".syntax unified\n{directive}\n{source}\n"),
            &AsmConfig::arm(Cpu::CortexA7, isa),
        );
        if let Err(error) = result {
            let message = error.to_string();
            for debug in [
                "Ldr", "Cbz", "Comma", "RBracket", "Ident(", "Number(", "Newline",
            ] {
                assert!(!message.contains(debug), "{source}: {message}");
            }
        }
    }
}

#[test]
fn label_arithmetic_through_equ_symbols_matches_llvm() {
    for source in [
        "L1: nop\n.equ x, L1+4\n.word x - L1",
        "L1: nop\nL2: nop\n.equ x, L2\n.equ y, x\n.word y - L1",
        "L1: nop\n.set x, L1\n.word x - L1 + 8",
        "L1: nop\n.set x, L1\n.set x, 5\n.word x + 1",
        ".word L2-L1\nL1: nop\n.equ x, L1\nL2: nop\n.word x - L2",
        "L1: nop\n.equ x, L1\nldr r0, =x - L1\n.word (x - L1)/2",
    ] {
        check_a32(source, Cpu::CortexA7);
        check_thumb(source, Cpu::CortexA7);
    }
    for source in [
        "L1: nop\n.equ x, L1\n.word x + L1",
        "L1: nop\n.equ x, L1\n.word x * 2",
        "L1: nop\n.equ x, L1+4\n.word -x",
        "L1: nop\n.set x, L1\n.set x, x + 4\n.word x + L1",
        // Labels in different sections have no difference.
        ".section .a,\"ax\"\nL1: nop\n.section .b,\"ax\"\nL2: nop\n.word L2 - L1",
    ] {
        check_rejected_all(Isa::A32, &[Cpu::CortexA7], &[source]);
        check_rejected_all(Isa::Thumb, &[Cpu::CortexA7], &[source]);
    }
}

#[test]
fn thumb_pld_w_exists_like_llvm() {
    for cpu in [Cpu::CortexA7, Cpu::CortexM4, Cpu::CortexR5] {
        check_lines(
            Isa::Thumb,
            &[cpu],
            &[
                "pld.w [r0]",
                "pld.w [r0, #-4]",
                "pld.w [pc, #8]",
                "pld.w [sp, #4]",
                "pld.w [r1, #4095]",
            ],
        );
    }
}

#[test]
fn it_block_terminators_must_be_last_like_llvm() {
    // Thumb: these end an IT block.
    for line in ["rfeiaeq r0", "smceq #1", "ereteq", "bxjeq r0", "bxeq lr"] {
        let source = format!("itt eq\n{line}\nnopeq");
        check_rejected_all(Isa::Thumb, &[Cpu::CortexA7], &[&source]);
    }
    check_thumb("it al\nbx lr", Cpu::CortexA7);
    check_thumb("it eq\nbxeq lr", Cpu::CortexA7);
    check_thumb("itt eq\nsvceq #1\nnopeq", Cpu::CortexA7);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["it al\nudf #1", "itt eq\nudfeq #1\nnopeq"],
    );
    // ARM state: SVC does too, SMC does not, and BX/BLX/UDF take no `it al`.
    for line in ["svceq #1", "ereteq", "bxjeq r0", "bxeq lr"] {
        let source = format!("itt eq\n{line}\nnopeq");
        check_rejected_all(Isa::A32, &[Cpu::CortexA7], &[&source]);
    }
    check_a32("itt eq\nsmceq #1\nnopeq", Cpu::CortexA7);
    check_a32("ite eq\nnopeq\nsvcne #1", Cpu::CortexA7);
    check_a32("it eq\nbxeq lr", Cpu::CortexA7);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["it al\nbx lr", "it al\nblx .+8", "it al\nudf #1"],
    );
}

#[test]
fn thumb_literal_load_from_an_expression_is_32_bit_like_llvm() {
    for cpu in [Cpu::CortexA7, Cpu::CortexM4] {
        check_thumb("nop\nldr r0, 1f+4\nnop\n1: nop\n.word 0", cpu);
        check_thumb("ldr r8, L+4\nnop\nnop\nL: nop", cpu);
        check_thumb("ldr r0, .+4\nnop\nnop\nnop", cpu);
    }
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &[
            "nop\nldr r0, 1f+4\nnop\n1: nop\n.word 0",
            "ldr r8, L+4\nnop\nnop\nL: nop",
        ],
    );
}

#[test]
fn set_symbols_read_the_definition_in_effect_like_llvm() {
    for cpu in [Cpu::CortexA7, Cpu::CortexM4] {
        for source in [
            ".word x\n.set x, 1\n.word x\n.set x, 2\n.word x",
            "ldr r0, =x\n.set x, 1\n.set x, 2",
            "ldr r0, =x\n.set x, 1\nldr r1, =x\n.set x, 2\nldr r2, =x",
            "L1: nop\n.word y\n.set y, L1+2\n.set y, L1+6\n.word y",
            ".set x, 1\n.set x, x+1\n.word x\n.set x, x+1\n.word x",
            "b tgt\n.set tgt, L1\nnop\nL1: nop\n.set tgt, L2\nL2: nop",
            "nop\nb tgt\n.set tgt, L1\nnop\nL1: nop\n.set tgt, L2\nL2: nop\nb tgt",
        ] {
            if cpu == Cpu::CortexA7 {
                check_a32(source, cpu);
            }
            check_thumb(source, cpu);
        }
    }
}

#[test]
fn thumb_references_to_another_section_are_32_bit_like_llvm() {
    let sections = [(".data", 0x1400)];
    for cpu in [Cpu::CortexA7, Cpu::CortexM4] {
        for body in [
            "ldr r0, lab",
            "ldr r1, lab+4",
            "ldr r8, lab",
            "b lab",
            "b lab+4",
            "bl lab",
            "adr r0, lab",
            "adr r0, lab+4",
            "ldr r0, lab\nldr r1, lab+4\nb lab",
        ] {
            let source = format!("{body}\n.section .data\nlab: .word 7\n.word 8");
            check_thumb_base_sections(&source, cpu, 0x1000, &sections);
        }
    }
    // The same section keeps the short forms.
    check_thumb_base_sections("ldr r0, lab\nb lab\nlab: nop", Cpu::CortexM4, 0x1000, &[]);
}

#[test]
fn thumb_references_through_aliases_to_another_section_are_32_bit_like_llvm() {
    let sections = [(".other", 0x1800)];
    for cpu in [Cpu::CortexA7, Cpu::CortexM4] {
        for head in [
            ".equ s, lab\nb s",
            ".set s, lab\nb s",
            "b s\n.set s, lab",
            "b s\n.equ s, lab",
            ".equ s, lab+4\nb s",
            ".equ t, lab\n.equ s, t\nb s",
            ".set s, lab\nb s\n.set s, 0\nnop",
            "it eq\nbeq s\n.equ s, lab",
            ".equ s, lab\nbl s",
            ".equ s, lab\nadr r0, s",
            ".equ s, lab\nldr r0, s",
        ] {
            let source = format!("{head}\n.section .other,\"ax\",%progbits\nlab: nop\n.word 0");
            check_thumb_base_sections(&source, cpu, 0x1000, &sections);
        }
    }
}

// ---------------------------------------------------------------------------
// Fixes from the AArch32 specification sweep
// ---------------------------------------------------------------------------

#[test]
fn it_block_add_registers_use_the_16_bit_form_like_llvm() {
    let lines = [
        "it eq\naddeq r1, r1, lr",
        "it eq\naddeq.n r1, r1, lr",
        "it eq\naddeq sp, sp, r0",
        "it eq\naddeq r0, r0, r8",
        "it eq\naddeq r0, r8, r0",
        "it eq\naddeq pc, pc, r0",
        "it eq\naddeq r0, sp, r0",
        "it eq\naddeq sp, r1, sp",
        "it eq\naddeq r1, r1, r2",
        "it eq\naddeq r1, r2, r1",
        "it eq\naddeq r1, r2, r3",
        "it eq\naddeq.n r1, r2, lr",
        "it eq\naddeq.w r1, r1, lr",
        "it eq\naddseq r1, r1, r2",
    ];
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4, Cpu::CortexR5],
        &lines,
    );
}

#[test]
fn it_block_flag_setting_negative_immediates_match_llvm() {
    let lines = [
        "it eq\naddseq r7, r7, #-1",
        "it eq\nsubseq r1, r4, #-1",
        "it eq\naddseq r1, r4, #0xffffffff",
        "it eq\naddseq r1, r1, #-1",
        "it eq\naddseq r1, #-1",
        "it eq\nsubseq r1, #-1",
        "it eq\naddseq r1, r1, #-2",
        "it eq\naddseq r1, r4, #-7",
        "it eq\naddseq r1, r4, #-255",
        "it eq\nsubseq r1, r1, #-255",
        "it eq\nsubseq r1, r1, #-1",
        "it eq\nsubseq r1, r1, #-3",
        "it eq\naddeq r1, r4, #-1",
        "it eq\nsubeq r1, r4, #-1",
        "adds r1, r4, #-1",
        "adds r1, r4, #-7",
    ];
    check_lines(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexM4], &lines);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4],
        &["it eq\nsubseq r1, #-8", "it eq\nsubseq r1, #-300"],
    );
}

#[test]
fn thumb_register_validation_matches_llvm() {
    let both = [Cpu::CortexA7, Cpu::CortexM4];
    check_rejected_all(
        Isa::Thumb,
        &both,
        &[
            "ldrb.w sp, [r1, pc, lsl #1]",
            "ldrb.w sp, [r1, sp, lsl #1]",
            "ldrh.w sp, [r1, pc, lsl #1]",
            "ldrsb.w sp, [r1, pc, lsl #1]",
            "ldrsh.w sp, [r1, sp, lsl #1]",
            "ldrb.w sp, [r1, pc]",
            "strd.w r1, r1, [pc, #4]!",
            "strd.w r1, r2, [pc], #4",
            "ldrd.w r1, r2, [pc], #4",
            "ldrd.w r1, r2, [pc, #4]!",
            "ldrd.w r1, r2, [r3, #4]!",
            "strd.w r1, r2, [r3], #4",
            "tbb [sp, r1]",
            "tbh [sp, r1, lsl #1]",
            "usat r7, #1, lr, asr #0",
            "ssat r7, #1, lr, asr #0",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["usat r7, #1, lr, asr #0", "ssat r7, #1, lr, asr #0"],
    );
    // What stays accepted.
    check_lines(
        Isa::Thumb,
        &both,
        &[
            "ldrb.w sp, [r1, r2, lsl #1]",
            "ldrb.w r0, [r1, r2, lsl #1]",
            "strd r1, r1, [pc, #4]!",
            "strd r1, r2, [pc], #4",
            "ldrd r1, r2, [pc], #4",
            "ldrd r1, r2, [pc, #4]",
            "tbb [pc, r1]",
            "tbb [r0, r1]",
            "usat r7, #1, r1, lsl #0",
            "ssat r7, #32, r1, asr #31",
            "mrs r0, apsr",
        ],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["mrs sp, apsr", "mrs pc, apsr"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4],
        &["mrs sp, apsr", "mrs pc, iapsr"],
    );
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7],
        &["usat r7, #1, r1, asr #1", "ssat r1, #5, r2, asr #32"],
    );
}

#[test]
fn wide_immediate_spellings_that_llvm_rejects_are_rejected() {
    let both = [Cpu::CortexA7, Cpu::CortexM4];
    check_rejected_all(
        Isa::Thumb,
        &both,
        &[
            "add.w lr, sp, #0x101",
            "add.w r0, r1, #0x101",
            "add.w sp, sp, #0x101",
            "add.w r0, r1, #-4095",
            "add.w r0, r1, #-257",
            "sub.w r0, sp, #0x101",
            "sub.w r0, sp, #-0x101",
            "addw lr, sp, #0xffffffff",
            "addw r0, sp, #-4",
            "addw r0, pc, #-4",
            "cmp.w fp, #-4096",
            "cmp.w r0, #-4096",
            "cmn.w fp, #-4096",
            "mov.w lr, #-256",
            "mov.w r0, #-2",
            "mov.w r0, #0x101",
            "mvn.w r0, #-2",
            "orr.w r0, r1, #-2",
            "orn.w r0, r1, #-4",
            "cmp sp, #-2",
            "cmn sp, #-2",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "mov sp, #-2",
            "mov pc, #-2",
            "mvn sp, #-256",
            "mvn pc, #-256",
            "cmp sp, #-2",
            "cmp pc, #-2",
            "cmn sp, #-2",
            "movs sp, #-2",
            "mvns pc, #-256",
            "vcvtr.f32.s32 s0, s1",
            "vcvtr.f64.s32 d0, s1",
        ],
    );
    check_lines(
        Isa::Thumb,
        &both,
        &[
            "add.w r0, r1, #-4",
            "add.w r0, sp, #-4",
            "add.w r8, r8, #-4096",
            "addw r0, r1, #-1",
            "addw r0, r1, #-4095",
            "addw sp, sp, #-4",
            "addw r0, r1, #0x101",
            "addw r0, sp, #0x101",
            "subw r0, sp, #-4",
            "subw r0, pc, #-4",
            "cmp.w r0, #-1",
            "mov.w r0, #-1",
            "and.w r0, r1, #-2",
            "and.w r0, r1, #-257",
            "orn r0, r1, #-4",
            "cmp r0, #-4096",
        ],
    );
    check_lines(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "mov r0, #-2",
            "mvn r0, #-256",
            "cmp r0, #-2",
            "cmn r0, #-2",
            "mov lr, #-2",
        ],
    );
}

/// Like `check_lines`, but with reference bytes from `llc` (with the CPU's
/// own feature set, so VFP and NEON are available as the CPU has them).
fn check_lines_llc(isa: Isa, cpus: &[Cpu], lines: &[&str]) {
    let directive = match isa {
        Isa::Thumb => ".thumb",
        Isa::A32 => ".arm",
    };
    for &cpu in cpus {
        let triple = match isa {
            Isa::Thumb => "thumbv7-none-eabi",
            Isa::A32 => "armv7-none-eabi",
        };
        let cpu_name = match cpu {
            Cpu::CortexM4 => "cortex-m4",
            Cpu::CortexA7 => "cortex-a7",
            Cpu::CortexR5 => "cortex-r5",
            Cpu::Arm7Tdmi => "arm7tdmi",
        };
        let target = LlcTarget {
            triple,
            cpu: Some(cpu_name),
            mattr: None,
            emulation: "armelf",
        };
        let source = format!(".syntax unified\n{directive}\n{}\n", lines.join("\n"));
        let expected = llc_bytes(&source, &target, 0, &[]);
        let mut offset = 0;
        for line in lines {
            let single = format!(".syntax unified\n{directive}\n{line}\n");
            let output = assemble(&single, &AsmConfig::arm(cpu, isa))
                .unwrap_or_else(|error| panic!("{line} on {cpu:?} {isa:?}: {error}"));
            let actual = output.text_bytes();
            let reference = expected.get(offset..offset + actual.len());
            assert_eq!(
                Some(actual),
                reference,
                "mismatch for {isa:?} on {cpu:?}: {line}\n  expected: {reference:02x?}\n  actual:   {actual:02x?}"
            );
            offset += actual.len();
        }
        assert_eq!(
            offset,
            expected.len(),
            "LLVM emitted extra bytes on {cpu:?}"
        );
    }
}

#[test]
fn register_aliases_and_branch_targets_like_llvm() {
    let lines = [
        "mov r0, sb",
        "mov r0, sl",
        "mov r0, SB",
        "mov a1, v1",
        "mov a2, v2",
        "mov a3, v3",
        "mov a4, v4",
        "mov v5, v6",
        "mov v7, v8",
        "ldr r0, [sb, sl]",
        "push {a1, v8, sb, sl}",
        "ldm sb, {r0, sl}",
    ];
    check_lines_llc(Isa::A32, &A32_CPUS, &lines);
    check_lines_llc(
        Isa::Thumb,
        &THUMB_CPUS,
        &["mov r0, sb", "mov r1, sl", "mov v8, sb"],
    );
    // A branch target is a symbol even when it is spelled like a register.
    for target in ["sb", "sl", "a1", "v1", "r1", "sp", "fp", "s0"] {
        check_a32(&format!("b {target}\nnop\n{target}: nop"), Cpu::CortexA7);
        check_a32(&format!("bl {target}\n{target}: nop"), Cpu::CortexA7);
        check_thumb(&format!("bne {target}\nnop\n{target}: nop"), Cpu::CortexA7);
        check_thumb(&format!("bl {target}\n{target}: nop"), Cpu::CortexM4);
    }
}

#[test]
fn a32_rrx_register_offsets_like_llvm() {
    let lines = [
        "ldr r0, [r1, r2, rrx]",
        "ldr r0, [r1, -r2, rrx]",
        "ldr r0, [r1, r2, rrx]!",
        "ldr r0, [r1], r2, rrx",
        "ldr r0, [r1], -r2, rrx",
        "ldrb r0, [r1, r2, rrx]",
        "str r0, [r1, r2, rrx]",
        "str r0, [r1, -r2, rrx]!",
        "strb r0, [r1], r2, rrx",
        "ldrt r0, [r1], r2, rrx",
        "ldrbt r0, [r1], -r2, rrx",
        "strt r0, [r1], r2, rrx",
        "strbt r0, [r1], r2, rrx",
        "ldreq r0, [r1, r2, rrx]",
        "ldr r0, [r1, r2, ror #0]",
        "ldr r0, [r1, r2, ror #1]",
    ];
    check_lines(Isa::A32, &A32_CPUS, &lines);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "ldr r0, [r1, r2, rrx #1]",
            "ldrh r0, [r1, r2, rrx]",
            "ldrd r0, r2, [r1, r2, rrx]",
        ],
    );
    check_rejected_all(Isa::Thumb, &[Cpu::CortexA7], &["ldr r0, [r1, r2, rrx]"]);
}

#[test]
fn vfp_load_store_multiple_like_llvm() {
    let lines = [
        "vldm r0, {d0-d3}",
        "vldm r0!, {d0-d3}",
        "vldmia r0, {d0-d3}",
        "vldmia r0!, {s0-s3}",
        "vldmia r0!, {s0}",
        "vldmia r0, {d0}",
        "vldmdb r0!, {d0-d3}",
        "vldmdb sp!, {s0-s3}",
        "vstm r0, {d0-d3}",
        "vstmia r0!, {s0-s3}",
        "vstmdb r0!, {d0-d3}",
        "vstmdb r0!, {s0-s3}",
        "vstmdb sp!, {d8-d15}",
        "vldm sp!, {d8-d15}",
        "vldm pc, {d8-d15}",
        "vldm pc!, {d8-d15}",
        "vldmdb pc!, {s0}",
        "vldm r0, {d0-d15}",
        "vldm r0, {s0-s31}",
        "vldm r0, {s31}",
        "vldm r0, {s1, s2}",
        "vldm r0, {d0-d1, d2}",
        "vldm r0, {d0, d1, d2}",
        "vldm r0, {s0-s1, s2-s3}",
        "vldm r0, {d0-d1, d2-d3}",
        "vldm r0, {d1-d3}",
        "vldm.32 r0, {s0-s3}",
        "vldm.64 r0, {d0-d3}",
        "vldm.32 r0, {d0-d3}",
        "vldm.64 r0, {s0-s3}",
        "vldm.f64 r0, {d0}",
        "vldm.8 r0, {d0}",
        "vldmia.16 r0, {d0}",
        "vldm.s32 r0, {d0}",
        "vldm.i32 r0, {d0}",
        "vstmdb.u64 r0!, {d0}",
        "vldmia.64 r0!, {d0-d3}",
        "fldmiax r0, {d0-d3}",
        "fldmiax r0!, {d0-d3}",
        "fldmdbx r0!, {d0-d3}",
        "fstmiax r0, {d0}",
        "fstmiax r0!, {d0-d15}",
        "fstmdbx r0!, {d0-d3}",
        "vpush {d0-d1, d2}",
        "vpush {s0-s3, s4}",
        "vpush.32 {s0}",
        "vpop.64 {d0}",
        "vpush.i32 {s0}",
    ];
    check_lines_llc(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &lines);
    check_lines_llc(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexM4], &lines);
    let upper = [
        "vldm r0, {d16-d31}",
        "vldm r0, {d15-d16}",
        "vstmdb r0!, {d16}",
        "vldm r0!, {d8-d23}",
    ];
    check_lines_llc(Isa::A32, &[Cpu::CortexA7], &upper);
    check_rejected_all(Isa::A32, &[Cpu::CortexR5], &upper);
    check_lines_llc(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "vldmeq r0, {d0-d3}",
            "vldmiaeq r0!, {d0-d3}",
            "vldmne.32 r0, {s0}",
            "vstmdbeq r0!, {d0-d1}",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7, Cpu::CortexR5, Cpu::Arm7Tdmi],
        &[
            "vldmdb r0, {d0-d3}",
            "vstmdb r0, {s0}",
            "vldm r0, {d0-d16}",
            "vstm r0, {d0-d31}",
            "vldm r0, {s0, s2}",
            "vldm r0, {d1, d0}",
            "vldm r0, {d0, d0}",
            "vldm r0, {d0, s1}",
            "vldm r0, {}",
            "vldm r0",
            "vldm {d0}",
            "vldm r0, {r1}",
            "vldm r0, {s0}, {s1}",
            "vldm r0!, {s0}!",
            "vldm.f16 r0, {d0}",
            "vldmeqia r0!, {d0}",
            "fldmiax r0, {s0-s3}",
            "fldmiax.32 r0, {d0}",
            "fldmdbx r0, {d0}",
            "vldr.32 d0, [r0]",
            "vldr.64 s0, [r0]",
            "vldr.f32 d0, [r0]",
            "vldr.f64 s0, [r0]",
            "vldr.16 s0, [r0]",
            "vldr.8 s0, [r0]",
            "vadd.32 s0, s1, s2",
            "vpush.f16 {s0}",
        ],
    );
    check_lines_llc(
        Isa::A32,
        &[Cpu::CortexA7, Cpu::CortexR5],
        &[
            "vldr.32 s0, [r0]",
            "vldr.64 d0, [r0, #8]",
            "vstr.32 s1, [r0, #8]",
            "vstr.64 d3, [r0, #-8]",
            "vldr.i32 s0, [r0]",
            "vldr.s64 d0, [r0]",
            "vldr.u32 s0, [r0]",
            "vldr.f32 s0, [r0]",
            "vldr.f64 d0, [r0]",
        ],
    );
}

#[test]
fn vfp_conversions_and_moves_like_llvm() {
    let fixed = [
        "vcvt.s32.f32 s0, s0, #1",
        "vcvt.f32.s32 s1, s1, #1",
        "vcvt.s32.f32 s0, s0, #32",
        "vcvt.f32.u32 s1, s1, #31",
        "vcvt.u32.f32 s0, s0, #16",
        "vcvt.s16.f32 s0, s0, #1",
        "vcvt.f32.s16 s1, s1, #2",
        "vcvt.u16.f32 s0, s0, #16",
        "vcvt.f32.u16 s1, s1, #0",
        "vcvt.s16.f32 s0, s0, #0",
        "vcvt.s32.f32 s0, s0, #0x10",
        "vcvt.s32.f32 s0, s0, 3",
        "vcvt.s32.f64 d0, d0, #1",
        "vcvt.f64.s32 d1, d1, #31",
        "vcvt.u16.f64 d0, d0, #16",
        "vcvt.f64.u16 d1, d1, #1",
        "vcvt.f64.s16 d1, d1, #0",
        "vmov s28, s29, r0, r1",
        "vmov r0, r1, s28, s29",
        "vmov s0, s1, r0, r1",
        "vmov s30, s31, r0, r1",
        "vmov s0, s1, pc, r1",
        "vmov s0, s1, r0, r0",
        "vmov r0, r0, s0, s1",
        "vmoveq s2, s3, r4, r5",
        "vmov.32 d1[0], r0",
        "vmov.32 d1[1], r0",
        "vmov.32 r0, d1[0]",
        "vmov.32 r0, d1[1]",
        "vmov.s32 r0, d1[1]",
        "vmov.u32 r0, d1[1]",
        "vmov.f32 d1[0], r0",
        "vmov d1[0], r0",
        "vmov.32 d1[0], sp",
        "vmoveq.32 d1[0], r0",
        "vmov.32 d0[1+0], r0",
        "vmov.32 d1 [0], r0",
    ];
    check_lines_llc(Isa::A32, &[Cpu::CortexA7, Cpu::CortexR5], &fixed);
    check_lines_llc(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "vcvtb.f32.f16 s2, s4",
            "vcvtt.f32.f16 s2, s4",
            "vcvtb.f16.f32 s2, s4",
            "vcvtt.f16.f32 s0, s2",
            "vcvtb.f32.f16 s31, s31",
            "vcvtbeq.f32.f16 s0, s1",
        ],
    );
    let thumb: Vec<&str> = fixed
        .iter()
        .copied()
        .filter(|line| !line.starts_with("vmoveq"))
        .collect();
    let m4: Vec<&str> = thumb
        .iter()
        .copied()
        .filter(|line| !line.contains("d0,") && !line.contains("d1,"))
        .collect();
    check_lines_llc(Isa::Thumb, &[Cpu::CortexA7], &thumb);
    check_lines_llc(Isa::Thumb, &[Cpu::CortexM4], &m4);
    // Byte and halfword lanes are Advanced SIMD, and D16-D31 need the A7's FPU.
    let neon = [
        "vmov.8 d1[0], r0",
        "vmov.8 d1[7], r0",
        "vmov.16 d1[0], r0",
        "vmov.16 d1[3], r0",
        "vmov.s8 r0, d1[7]",
        "vmov.u8 r0, d1[3]",
        "vmov.s16 r0, d1[3]",
        "vmov.u16 r0, d1[1]",
        "vmov.s8 d1[0], r0",
        "vmov.32 d16[0], r0",
        "vmov.32 d31[1], r0",
        "vmov.32 r0, d31[1]",
    ];
    check_lines_llc(Isa::A32, &[Cpu::CortexA7], &neon);
    check_lines_llc(Isa::Thumb, &[Cpu::CortexA7], &neon);
    check_rejected_all(Isa::A32, &[Cpu::CortexR5], &neon);
    check_rejected_all(Isa::Thumb, &[Cpu::CortexM4], &neon);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "vcvt.s32.f32 s0, s0, #0",
            "vcvt.f32.u32 s0, s0, #-1",
            "vcvt.s32.f32 s0, s1, #1",
            "vcvt.s32.f64 s0, d0, #1",
            "vcvt.s16.f32 s0, s0, #31",
            "vcvtb.f32.f16 d0, s1",
            "vcvtb.f16.f16 s0, s1",
            "vcvtb.s32.f32 s0, s1",
            "vcvtb.f32 s0, s1",
            "vcvtb s0, s1",
            "vcvteq.f32.f16 s0, s1",
            "vcvt.f32.f16 s0, s1",
            "vcvtb.f64.f16 d0, s1",
            "vmov s0, s2, r0, r1",
            "vmov s1, s0, r0, r1",
            "vmov s31, s32, r0, r1",
            "vmov r0, r1, s1, s0",
            "vmov.f32 s0, s1, r0, r1",
            "vmov.32 s0, s1",
            "vmov.32 d1[2], r0",
            "vmov.16 d1[4], r0",
            "vmov.8 d1[8], r0",
            "vmov.8 r0, d1[0]",
            "vmov.16 r0, d1[1]",
            "vmov.64 d1[0], r0",
            "vmov.32 d1[0], r0, r1",
            "vmov.32 s1[0], r0",
            "vcmp.f32 s0, #-0.0",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexR5],
        &["vcvtb.f32.f16 s2, s4", "vcvtt.f16.f32 s0, s2"],
    );
    check_lines_llc(
        Isa::Thumb,
        &[Cpu::CortexM4],
        &["vcvtb.f32.f16 s2, s4", "vcvtt.f16.f32 s0, s2"],
    );
}

#[test]
fn vfp_immediates_with_exponents_like_llvm() {
    let mut lines: Vec<String> = Vec::new();
    for literal in [
        "3.500000e+00",
        "1.0e+0",
        "-1.000000e+00",
        "1e0",
        "1E0",
        ".5",
        "-.5",
        "0x1p0",
        "1e+0",
        "2.5E-1",
        "2.5e-1",
        "25e-2",
        "15e-1",
        "1.0e",
        "1.0e+",
        "1.0e+01",
        "1.0e+000",
        "12.5e-1",
        "0.125e1",
        "4.0e-1",
        "31.0",
        "0.25",
        "1.5e0",
        "3",
        "-3",
        "0.0",
    ] {
        lines.push(format!("vmov.f32 s2, #{literal}"));
        lines.push(format!("vmov.f64 d2, #{literal}"));
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    // llc has no immediates for a handful of these; keep the ones it takes.
    let accepted: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !llvm_rejects(line, Cpu::CortexA7, Isa::A32))
        .collect();
    assert!(
        accepted.len() > 40,
        "llc rejected too many: {}",
        accepted.len()
    );
    check_lines_llc(Isa::A32, &[Cpu::CortexA7], &accepted);
    let rejected: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !accepted.contains(line))
        .collect();
    check_rejected_all(Isa::A32, &[Cpu::CortexA7], &rejected);
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["vmov.f32 s2, #+1.0", "vmov.f32 s2, #1.0f"],
    );
}

#[test]
fn thumb_pldw_like_llvm() {
    let lines = [
        "pldw [r2, #8]",
        "pldw [r2, #-254]",
        "pldw [r2, #4095]",
        "pldw [r2, #-255]",
        "pldw [r2]",
        "pldw [sp, #4]",
        "pldw.w [r2, #8]",
        "pldw [r2, #-0]",
        "pld [r2, #8]",
        "pli [r2, #-8]",
    ];
    check_lines_llc(Isa::Thumb, &[Cpu::CortexA7], &lines);
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexR5, Cpu::Arm7Tdmi],
        &["pldw [r2, #8]", "pldw [r2]", "pldw [sp, #4]"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["pldw [r2, #-256]", "pldw [r2, #4096]"],
    );
}

#[test]
fn literal_forms_of_vldr_pld_pli_and_ldrd_like_llvm() {
    // Forward and backward, at distances up to and past the reach of each
    // form (a word-aligned gap; the misaligned ones LLVM encodes wrongly).
    let gaps = [
        0, 4, 8, 12, 252, 256, 1016, 1020, 1024, 4088, 4092, 4096, 4100,
    ];
    let a32 = [
        "vldr s0, L",
        "vldr d0, L",
        "vldr.32 s1, L",
        "vldr.64 d1, L",
        "vstr s0, L",
        "vldreq s0, L",
        "vldr s0, L+4",
        "pld L",
        "pli L",
        "pld L+8",
        "ldrd r0, r1, L",
        "ldrd r2, r3, L-4",
        "ldrdne r0, r1, L",
    ];
    for insn in a32 {
        for gap in gaps {
            let forward = format!("{insn}\n.space {gap}\nL: nop");
            let backward = format!("L: nop\n.space {gap}\n{insn}");
            for source in [forward, backward] {
                if llvm_rejects(&source, Cpu::CortexA7, Isa::A32) {
                    check_rejected_like_llvm(&source, Cpu::CortexA7, Isa::A32);
                } else {
                    check_a32(&source, Cpu::CortexA7);
                }
            }
        }
    }
    let thumb = [
        "vldr s0, L",
        "vldr d0, L",
        "vldr.32 s0, L",
        "vstr d0, L",
        "vldr s0, L+4",
        "pld L",
        "pli L",
        "pld L+8",
        "pli L-4",
    ];
    for insn in thumb {
        for gap in gaps {
            let forward = format!("{insn}\n.space {gap}\nL: nop");
            let backward = format!("L: nop\n.space {gap}\n{insn}");
            for source in [forward, backward] {
                if llvm_rejects(&source, Cpu::CortexA7, Isa::Thumb) {
                    check_rejected_like_llvm(&source, Cpu::CortexA7, Isa::Thumb);
                } else {
                    check_thumb(&source, Cpu::CortexA7);
                }
            }
        }
    }
    check_rejected_all(Isa::A32, &[Cpu::Arm7Tdmi], &["ldrd r0, r1, L\nL: nop"]);
}

#[test]
fn armv4t_thumb_forms_and_hints_like_llvm() {
    let t1 = [
        "ands r0, r7, r0",
        "eors r1, r2, r1",
        "orrs r1, r2, r1",
        "adcs r0, r6, r0",
        "rsbs r0, r0, #0",
        "rsbs r1, r2, #0",
        "add sp, #-256",
        "add sp, #-4",
        "add sp, sp, #-508",
        "lsrs r0, r0, r1",
        "asrs r0, r0, r1",
        "add pc, r1, pc",
        "add pc, pc, r1",
        "add r1, pc, r1",
    ];
    check_lines(Isa::Thumb, &THUMB_CPUS, &t1);
    check_lines(
        Isa::Thumb,
        &THUMB_CPUS,
        &["subs r1, r2", "adds r1, r2", "subs r1, #3"],
    );
    check_lines(
        Isa::A32,
        &A32_CPUS[..1],
        &["mov sp, #65535", "mov sp, #510", "mov pc, #510"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["movs r2, r2, lsl r3", "movs r2, r2, ror r0"],
    );
    check_lines(
        Isa::Thumb,
        &[Cpu::CortexM4, Cpu::CortexA7, Cpu::CortexR5],
        &[
            "mvns r1, #-8",
            "mvns r8, #-8",
            "mvns r1, #-256",
            "mvns r1, #-9",
            "mvns.n r1, #-8",
        ],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &[
            "add sp, #-2",
            "add sp, #-512",
            "sub sp, #-8",
            "add pc, r1, r2",
            "add r1, pc, r2",
        ],
    );
    let hints: Vec<String> = [0, 1, 4, 5, 7, 8, 15, 16, 127, 128, 200, 239]
        .iter()
        .map(|n| format!("hint #{n}"))
        .collect();
    let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
    check_lines_llc(Isa::Thumb, &[Cpu::CortexA7, Cpu::CortexM4], &hints);
    check_lines_llc(Isa::A32, &[Cpu::CortexA7], &hints);
    check_lines_llc(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &["hint.w #5", "hint.n #1", "hint.n #5", "trap", "trap.n"],
    );
    check_lines_llc(Isa::A32, &[Cpu::CortexA7], &["trap", "hinteq #5"]);
    for isa in [Isa::A32, Isa::Thumb] {
        check_rejected_all(
            isa,
            &[Cpu::CortexA7],
            &["hint #240", "hint #255", "hint #256", "hint #-1", "trapeq"],
        );
    }
    check_rejected_all(Isa::A32, &[Cpu::Arm7Tdmi], &["hint #1", "hinteq #5"]);
}

#[test]
fn a32_immediates_spelled_as_value_and_rotation_like_llvm() {
    check_lines_llc(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "mov r1, #0x81, #2",
            "mov r1, #0xff, #8",
            "mov r1, #1, #2",
            "mov r1, #1, #30",
            "add r1, r2, #0xff, #8",
            "and r1, r2, #1, #30",
            "cmp r1, #0xff, #24",
            "mvn r1, #0x10, #4",
            "tst r1, #3, #28",
        ],
    );
    check_rejected_all(
        Isa::A32,
        &[Cpu::CortexA7],
        &["mov r1, #256, #2", "mov r1, #1, #1", "mov r1, #1, #32"],
    );
    check_rejected_all(
        Isa::Thumb,
        &THUMB_CPUS,
        &["mov r1, #1, #2", "add r1, r2, #1, #2"],
    );
}

#[test]
fn review_fixes_match_llvm() {
    // add rd, pc, #imm8, #rot is ADR and gets the canonical encoding.
    check_lines_llc(
        Isa::A32,
        &[Cpu::CortexA7],
        &[
            "add r7, pc, #128, #12",
            "add r8, pc, #0, #26",
            "addeq r5, pc, #0, #28",
            "add r7, pc, #1, #30",
            "add pc, pc, #1, #30",
            "adds r7, pc, #128, #12",
            "sub r7, pc, #128, #12",
            "sub r7, pc, #1, #2",
            "adc r7, pc, #1, #30",
            "and r7, pc, #1, #30",
            "msr cpsr_c, #1, #2",
            "msr cpsr, #0xff, #4",
            "msr spsr_fc, #1, #2",
            "vmov.32 r0, s1",
            "vmov.32 s1, r0",
            "vmov.u8 s1, r0",
            "vmov.s16 r0, s1",
            "vmov.p8 d1[0], r0",
            "vmov.p16 d1[1], r0",
            "vmov.f32 d2, #2.0",
            "vmov.f32 d21, #2.0",
            "vmov.f32 d31, #-1.0",
            "vmov.f32 d8, #1.5",
            "vmov.f32 d2, #0.0",
            "vmov.f32 d2, #-0.0",
            "sub r2, pc, #4",
        ],
    );
    check_lines_llc(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            "vmov.f32 d2, #2.0",
            "vmov.f32 d21, #-1.0",
            "vmov.f32 d3, #0.0",
            "vmov.f32 d3, #-0.0",
        ],
    );
    check_lines_llc(
        Isa::Thumb,
        &[Cpu::CortexA7, Cpu::CortexM4],
        &[
            "sub r2, sp, #-4",
            "sub r2, sp, #-8",
            "sub r2, sp, #-256",
            "sub r2, sp, #-1020",
            "sub.n r2, sp, #-8",
            "sub r8, sp, #-8",
        ],
    );
    check_lines_llc(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["adds r0, r1, #-1", "subs r0, r1, #-7", "adds r2, r3, #-4"],
    );
    check_rejected_all(
        Isa::Thumb,
        &[Cpu::Arm7Tdmi],
        &["adds r0, r0, #-3", "subs r0, r1, #-8"],
    );
    // Rejected like LLVM.
    for source in [
        "vmov.f64 s2, #1.0",
        "vmov.f32 s2, #00001.5",
        "vmov.f32 s2, #01.5",
        "vmov.64 r0, s1",
        "vmov.p32 r0, s1",
        "vmov.f16 r0, s1",
        "vmov.p8 r0, d1[0]",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::A32);
    }
    check_rejected_all(Isa::A32, &[Cpu::CortexR5], &["vmov.f32 d2, #2.0"]);
    check_rejected_all(Isa::Thumb, &[Cpu::CortexM4], &["vmov.f32 d2, #2.0"]);
    // pldw with PC as the base is unpredictable (LLVM encodes it anyway).
    for source in ["pldw [pc, #8]", "pldw L\nL: nop"] {
        check_arm_error(source, Cpu::CortexA7, Isa::A32, "PLDW");
    }
    // strd label forms.
    check_lines_llc(
        Isa::A32,
        &[Cpu::CortexA7],
        &["M: nop\nstrd r0, r1, M", "strdeq r0, r1, N\nnop\nN: nop"],
    );
    // A constant where an address goes.
    check_lines_llc(
        Isa::Thumb,
        &[Cpu::CortexA7],
        &[
            ".equ K, 8\npld K",
            ".equ K, 8\npli K",
            ".equ K, 8\nldr r0, K",
            ".equ K, 8\nldrb r0, K",
            ".equ K, 8\nadr r0, K",
            ".equ K, -8\npld K",
        ],
    );
    check_lines_llc(
        Isa::A32,
        &[Cpu::CortexA7],
        &[".equ K, 8\nadr r0, K", ".equ J, -4\nadr r1, J"],
    );
    for source in [
        ".equ K, 8\npld K",
        ".equ K, 8\npli K",
        ".equ K, 8\nvldr s0, K",
        ".equ K, 8\nldrd r0, r1, K",
        ".equ K, 8\nldr r0, K",
        ".equ K, 8\nldrb r0, K",
    ] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::A32);
    }
    for source in [".equ K, 8\nvldr s0, K", ".equ K, 8\nldrd r0, r1, K"] {
        check_rejected_like_llvm(source, Cpu::CortexA7, Isa::Thumb);
    }
}

#[test]
fn constants_defined_after_their_use_are_addresses_like_llvm() {
    // Bytes from llc (which leaves a fixup for the constant, so the objects
    // cannot be linked and compared the usual way).
    let a32: [(&str, [u8; 4]); 7] = [
        ("pld K", [0x00, 0xf0, 0xdf, 0xf5]),
        ("pli K", [0x00, 0xf0, 0xdf, 0xf4]),
        ("ldr r0, K", [0x00, 0x00, 0x9f, 0xe5]),
        ("ldr r8, K", [0x00, 0x80, 0x9f, 0xe5]),
        ("ldrb r0, K", [0x00, 0x00, 0xdf, 0xe5]),
        ("adr r0, K", [0x00, 0x00, 0x8f, 0xe2]),
        ("adr r0, K\n.equ K, 400", [0x62, 0x0f, 0x8f, 0xe2]),
    ];
    for (insn, bytes) in a32 {
        let source = if insn.contains(".equ") {
            format!(".syntax unified\n.arm\n{insn}\n")
        } else {
            format!(".syntax unified\n.arm\n{insn}\n.equ K, 8\n")
        };
        let output = assemble(&source, &AsmConfig::arm(Cpu::CortexA7, Isa::A32)).unwrap();
        assert_eq!(output.text_bytes(), bytes, "{insn}");
    }
    let thumb: [(&str, [u8; 4]); 7] = [
        ("pld K", [0x9f, 0xf8, 0x04, 0xf0]),
        ("pli K", [0x9f, 0xf9, 0x04, 0xf0]),
        ("ldr r0, K", [0xdf, 0xf8, 0x04, 0x00]),
        ("ldr r8, K", [0xdf, 0xf8, 0x04, 0x80]),
        ("ldrb r0, K", [0x9f, 0xf8, 0x04, 0x00]),
        ("adr r0, K", [0x0f, 0xf2, 0x04, 0x00]),
        ("adr r0, K\n.equ K, 400", [0x0f, 0xf2, 0x8c, 0x10]),
    ];
    for cpu in [Cpu::CortexA7, Cpu::CortexM4] {
        for (insn, bytes) in thumb {
            let source = if insn.contains(".equ") {
                format!(".syntax unified\n.thumb\n{insn}\n")
            } else {
                format!(".syntax unified\n.thumb\n{insn}\n.equ K, 8\n")
            };
            let output = assemble(&source, &AsmConfig::arm(cpu, Isa::Thumb)).unwrap();
            assert_eq!(output.text_bytes(), bytes, "{insn} on {cpu:?}");
        }
    }
    // Label differences are not offsets: rejected.
    for isa in [Isa::A32, Isa::Thumb] {
        for insn in ["ldr r0, L2 - L1", "pld L2 - L1", "adr r0, L2 - L1"] {
            let source = format!("L1: nop\nL2: nop\n{insn}");
            assert!(
                assemble(
                    &format!(
                        ".syntax unified\n{}\n{source}\n",
                        if isa == Isa::A32 { ".arm" } else { ".thumb" }
                    ),
                    &AsmConfig::arm(Cpu::CortexA7, isa)
                )
                .is_err(),
                "accepted {source:?}"
            );
        }
    }
}

#[test]
fn label_differences_through_equ_are_not_addresses() {
    for isa in [Isa::A32, Isa::Thumb] {
        let mut insns = vec![
            "pld D",
            "pli D",
            "pld D+4",
            "ldr r0, D",
            "ldrb r0, D",
            "ldrh r0, D",
            "adr r0, D",
            "vldr s0, D",
            "vstr s0, D",
        ];
        if isa == Isa::A32 {
            insns.extend(["ldrd r0, r1, D", "strd r0, r1, D"]);
        }
        for insn in insns {
            for source in [
                format!("L1: nop\nL2: nop\n.equ D, L2-L1\n{insn}"),
                format!("L1: nop\nL2: nop\n{insn}\n.equ D, L2-L1"),
                // Through a second constant, and with .set.
                format!(
                    "L1: nop\nL2: nop\n.equ E, D\n{}\n.equ D, L2-L1",
                    insn.replace('D', "E")
                ),
                format!("L1: nop\nL2: nop\n.set D, L2-L1\n{insn}"),
            ] {
                assert!(
                    assemble(
                        &format!(
                            ".syntax unified\n{}\n{source}\n",
                            if isa == Isa::A32 { ".arm" } else { ".thumb" }
                        ),
                        &AsmConfig::arm(Cpu::CortexA7, isa)
                    )
                    .is_err(),
                    "accepted {source:?} for {isa:?}"
                );
            }
        }
    }
}

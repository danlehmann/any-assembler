//! Which instructions each supported CPU implements.
//!
//! The tables follow LLVM's assembler (checked against `llc -mcpu=...` for
//! every mnemonic): an instruction LLVM rejects for the CPU is rejected here
//! with the architecture it needs.  The ARMv4T core is the one that lacks the
//! most; the Cortex-M4's FPU is single precision only, and `PLDW` needs the
//! multiprocessing extensions that only the Cortex-A7 of the supported CPUs
//! has.  Differences in which *forms* of an instruction a CPU accepts, rather
//! than whether it has the instruction at all, are the encoders' business.
//!
//! # Known differences from LLVM
//!
//! Where LLVM's bytes are wrong or its acceptance is an accident, this crate
//! does something else on purpose:
//!
//! * `#-0` of a Thumb modified immediate (`add r0, #-0`) is 0.  LLVM reads it
//!   as 0x80000000 in Thumb state (and as 0 in ARM state).  Range-checked
//!   fields (shift amounts, `movw`, `svc`, ...) accept `#-0` as 0, where LLVM
//!   rejects it.
//! * `cpsie i, #mode` in Thumb state with a mode outside 0..31 is an error;
//!   LLVM masks the mode to five bits.  `cpsie.w`/`cpsid.w` with a mode are
//!   not accepted for the Cortex-M4 (LLVM emits an encoding ARMv7-M does not
//!   have), and nor is `srs #mode` there (it is undefined in ARMv7-M).
//! * `b`/`bl`/`blx` with an immediate (or with a register name, which LLVM
//!   reads as a symbol) are not accepted.
//! * NEON is not covered (apart from `vmov dD, dM`, which is NEON's VORR).
//! * The `label` form of `ldc` and `stc` is not accepted.
//! * `mrs r0, apsr_nzcvq` is accepted (LLVM rejects it); `msr apsr_g, r0` and
//!   `mrs r0, apsr_g` are rejected on the Cortex-M4 (LLVM accepts them);
//!   banked registers (`r8_usr`) and `pld`/`pldw` register forms are not
//!   covered.

use super::regrules;
use crate::arm::ast::*;
use crate::error::AsmError;

/// Rejects `inst` if `cpu` does not implement it in `isa`.
pub(super) fn check_architecture(inst: &Instruction, isa: Isa, cpu: Cpu) -> Result<(), AsmError> {
    check_instruction_set(inst, isa, cpu)?;
    if isa == Isa::Thumb
        && inst.set_flags
        && matches!(inst.operands.last(), Some(Operand::RegList(_)))
    {
        return Err(AsmError::new(
            inst.line,
            format!("{}: `^` exists only in ARM state", inst.mnemonic.name()),
        ));
    }
    check_system_register(inst, isa, cpu)?;
    check_conditions_and_forms(inst, isa, cpu)
}

/// MRS and MSR: the M-profile registers (PRIMASK, PSP, ...) exist only on
/// the Cortex-M4, whose CPSR and SPSR forms are in turn those of the A and R
/// profiles.  Where the others would encode them as CPSR accesses.
fn check_system_register(inst: &Instruction, isa: Isa, cpu: Cpu) -> Result<(), AsmError> {
    use Mnemonic::*;
    if !matches!(inst.mnemonic, Mrs | Msr) {
        return Ok(());
    }
    let fail = |message: &str| {
        Err(AsmError::new(
            inst.line,
            format!("{}: {message}", inst.mnemonic.name()),
        ))
    };
    if isa == Isa::A32
        && inst.mnemonic == Mrs
        && matches!(inst.operands.first(), Some(Operand::Reg(15)))
    {
        return fail("PC is not a valid destination");
    }
    let Some(Operand::SysReg(code)) = inst
        .operands
        .iter()
        .find(|o| matches!(o, Operand::SysReg(_)))
    else {
        return Ok(());
    };
    let m_profile_register = *code < 0x80 && *code != 0;
    match cpu {
        Cpu::CortexM4 => {
            // CPSR is only readable (as APSR), and SPSR not at all.
            if *code >= 0x80 && (inst.mnemonic == Msr || code & 0x10 != 0) {
                return fail("CPSR and SPSR are not available on this CPU");
            }
        }
        _ if m_profile_register => {
            return fail("M-profile system register on a CPU without the M profile");
        }
        _ => {}
    }
    Ok(())
}

/// Instructions that have no condition field, or no flag-setting form, in the
/// given instruction set: LLVM rejects them, where the encoders would
/// silently drop the condition or the `s`.
fn check_conditions_and_forms(inst: &Instruction, isa: Isa, cpu: Cpu) -> Result<(), AsmError> {
    use Mnemonic::*;
    check_register_rules(inst, isa)?;
    let fail = |message: &str| {
        Err(AsmError::new(
            inst.line,
            format!("{}: {message}", inst.mnemonic.name()),
        ))
    };
    let conditional = inst.condition.is_some_and(|c| c != Condition::Al);
    // These always assemble to the unconditional encoding space in A32.
    if isa == Isa::A32
        && conditional
        && matches!(
            inst.mnemonic,
            Clrex
                | Dmb
                | Dsb
                | Isb
                | Pld
                | Pldw
                | Pli
                | Bkpt
                | Setend
                | Cps
                | Cpsie
                | Cpsid
                | Rfe
                | Rfeia
                | Rfeib
                | Rfeda
                | Rfedb
                | Srs
                | Srsia
                | Srsib
                | Srsda
                | Srsdb
                | Hvc
                | Ssbb
                | Pssbb
                | Csdb
                | Mcr2
                | Mrc2
                | Mcrr2
                | Mrrc2
                | Cdp2
                | Ldc2
                | Ldc2l
                | Stc2
                | Stc2l
        )
    {
        return fail("instruction is not predicable, but a condition code was specified");
    }
    // `vmsr fpscr, pc`, and `vmrs pc, fpscr` (which is `vmrs apsr_nzcv, fpscr`).
    match (inst.mnemonic, inst.operands.as_slice()) {
        (Vmsr, [Operand::Fpscr, Operand::Reg(15)]) | (Vmrs, [Operand::Reg(15), Operand::Fpscr]) => {
            return fail("PC is not a valid operand here");
        }
        _ => {}
    }
    if isa == Isa::A32 {
        let strict_lists = cpu != Cpu::Arm7Tdmi;
        // Before ARMv6 the destination of MUL had to differ from Rm, so
        // the two-operand spelling does not exist there.
        if cpu == Cpu::Arm7Tdmi && inst.mnemonic == Mul && inst.operands.len() == 2 {
            return fail("MUL needs three registers");
        }
        if inst.narrow {
            return fail("the .n (narrow) qualifier is not allowed in ARM mode");
        }
        // A load that writes back to a base register it also loads, and a
        // POP that loads SP, are unpredictable.
        if let (Ldm | Ldmia | Ldmfd | Ldmib | Ldmda | Ldmdb | Ldmea, true, true) =
            (inst.mnemonic, inst.writeback, strict_lists)
            && let [Operand::Reg(base), Operand::RegList(mask)] = inst.operands.as_slice()
            && mask & (1 << base) != 0
        {
            return fail("the writeback register is in the register list");
        }
        if inst.mnemonic == Pop
            && strict_lists
            && matches!(inst.operands.as_slice(), [Operand::RegList(mask)] if mask & (1 << 13) != 0)
        {
            return fail("the writeback register is in the register list");
        }
    }
    if isa == Isa::Thumb {
        // SUBS PC, LR, #imm is exception return, which v7-M does not have
        // (MOVS PC, LR assembles there), and it has no `.w` spelling.
        if inst.mnemonic == Sub
            && super::thumb::exception_return(inst).is_some()
            && (inst.wide || cpu == Cpu::CortexM4)
        {
            return fail("SUBS PC, LR, #imm is not available in this form");
        }
        // SP and PC are not valid operands of these in Thumb state.
        match (inst.mnemonic, inst.operands.as_slice()) {
            (Vmsr, [Operand::Fpscr, Operand::Reg(13)])
            | (Vmrs, [Operand::Reg(13), Operand::Fpscr])
            | (Msr, [_, Operand::Reg(13 | 15)])
            | (Adr, [Operand::Reg(13 | 15), _]) => {
                return fail("SP and PC are not valid operands of this instruction");
            }
            _ => {}
        }
        // v7-M does not take SP in a POP list.
        if inst.mnemonic == Pop
            && cpu == Cpu::CortexM4
            && matches!(inst.operands.as_slice(), [Operand::RegList(mask)] if mask & (1 << 13) != 0)
        {
            return fail("SP not allowed in register list");
        }
        // These have only a 32-bit encoding, and LLVM knows no `.w` spelling.
        if inst.wide
            && matches!(
                inst.mnemonic,
                Smlaldx
                    | Smlsldx
                    | Smulwb
                    | Smulwt
                    | Smlawb
                    | Smlawt
                    | Smuadx
                    | Smusdx
                    | Smladx
                    | Smlsdx
                    | Smmulr
                    | Smmlar
                    | Smmlsr
                    | Umaal
                    | Ssat16
                    | Usat16
                    | Ldrexd
                    | Strexd
            )
        {
            return fail("there is no .w spelling of this instruction");
        }
        // The 16-bit UDF takes an 8-bit immediate; `udf.w` the full 16 bits.
        if inst.mnemonic == Udf
            && !inst.wide
            && matches!(inst.operands.as_slice(), [Operand::Imm(imm)] if !(0..=255).contains(imm))
        {
            return fail("immediate must be 0..255 without .w");
        }
        // The Thumb long multiplies and MLA cannot set the flags.
        if inst.set_flags && matches!(inst.mnemonic, Umull | Smull | Umlal | Smlal | Mla) {
            return fail("instruction cannot set flags, but an `s` suffix was specified");
        }
        let uses = |wanted: &dyn Fn(u8) -> bool| {
            inst.operands
                .iter()
                .any(|operand| matches!(operand, Operand::Reg(r) if wanted(*r)))
        };
        // SP and PC are not valid operands of these data-processing
        // instructions (the S forms with Rd = PC would even be CMP, CMN,
        // TST and TEQ).
        if matches!(
            inst.mnemonic,
            Adc | And | Asr | Bic | Eor | Lsl | Lsr | Orn | Orr | Ror | Sbc | Rsb
        ) && uses(&|r| r == 13 || r == 15)
            // `lsl Rd, Rm, #0` is `mov.w Rd, Rm`, which may use SP.
            && !(inst.mnemonic == Lsl
                && !inst.set_flags
                && matches!(
                    inst.operands.as_slice(),
                    [Operand::Reg(rd), Operand::Reg(rm), Operand::Imm(0)] if rd != rm && *rd != 15 && *rm != 15
                ))
        {
            return fail("SP and PC are not valid operands of this instruction");
        }
        if matches!(inst.mnemonic, Tbb | Tbh)
            && inst.operands.iter().any(|operand| {
                matches!(
                    operand,
                    Operand::Memory {
                        offset: MemOffset::Reg(13 | 15, _) | MemOffset::RegShift(13 | 15, ..),
                        ..
                    }
                )
            })
        {
            return fail("SP and PC are not valid table index registers");
        }
        // A byte or halfword load into PC is a preload or undefined, and
        // LLVM accepts SP only in some spellings (the 16-bit forms cannot
        // hold it).  What it accepts is the wide form, the writeback and
        // post-indexed immediates, and the others it can express some other way.
        if matches!(inst.mnemonic, Ldrb | Ldrh | Ldrsb | Ldrsh)
            && let Some(&Operand::Reg(rt @ (13 | 15))) = inst.operands.first()
        {
            let indexed_immediate = matches!(
                inst.operands.get(1),
                Some(Operand::Memory { offset: MemOffset::Imm(_), pre_index, writeback, .. })
                    if *writeback || !*pre_index
            );
            let accepted = if inst.wide {
                rt == 13
                    && !matches!(
                        inst.operands.get(1),
                        Some(Operand::Memory { base: 15, offset, .. })
                            if !matches!(offset, MemOffset::Imm(_))
                    )
            } else if rt == 15 {
                indexed_immediate
            } else {
                indexed_immediate
                    || matches!(
                        inst.operands.get(1),
                        Some(Operand::Memory { base, offset: MemOffset::Imm(imm), .. })
                            if *imm < 0 || *base == 15
                    )
            };
            if !accepted {
                return fail("SP and PC are not valid destinations of this load");
            }
        }
        // The wide unprivileged loads and stores have no PC-relative form.
        if inst.wide
            && matches!(
                inst.mnemonic,
                Ldrt | Strt | Ldrbt | Strbt | Ldrht | Strht | Ldrsbt | Ldrsht
            )
            && inst
                .operands
                .iter()
                .any(|operand| matches!(operand, Operand::Memory { base: 15, .. }))
        {
            return fail("PC is not a valid base register");
        }
        // These have no SP or PC form at all.
        if matches!(inst.mnemonic, Mvn | Neg | Rrx | Mul | Tst | Teq)
            && uses(&|r| r == 13 || r == 15)
        {
            return fail("SP and PC are not valid operands of this instruction");
        }
        let register_last = matches!(inst.operands.last(), Some(Operand::Reg(13 | 15)));
        let register_form = inst.operands.len() >= 2
            && !matches!(
                inst.operands.last(),
                Some(Operand::Imm(_) | Operand::Expr(_))
            );
        if register_form
            && register_last
            && !is_commuted_pc_add(inst)
            && match inst.mnemonic {
                Cmn | Sub | Subw => true,
                Add => {
                    inst.set_flags
                        || matches!(inst.operands.as_slice(), [rd, rn, _] if rd != rn && *rd != Operand::Reg(13) && *rn != Operand::Reg(13))
                }
                _ => false,
            }
        {
            return fail("SP and PC are not valid operands of this instruction");
        }
        if matches!(inst.mnemonic, Add | Sub)
            && !is_commuted_pc_add(inst)
            && matches!(
                inst.operands.as_slice(),
                [Operand::Reg(_), Operand::Reg(15), Operand::Reg(_)]
            )
        {
            return fail("PC is not a valid base of this instruction");
        }
        // A shifted register of MOV or MVN is a shift instruction, which has
        // no SP or PC form.
        if matches!(inst.mnemonic, Mov | Mvn)
            && matches!(inst.operands.as_slice(), [Operand::Reg(rd), Operand::Shifted(rm, _, amount)] if matches!(**amount, Operand::Imm(_)) && [*rd, *rm].iter().any(|r| *r == 13 || *r == 15))
        {
            return fail("SP and PC are not valid operands of a shifted move");
        }
        // The destination of a register-shifted MOV is neither SP nor PC.
        if inst.mnemonic == Mov
            && matches!(inst.operands.as_slice(), [Operand::Reg(13 | 15), Operand::Shifted(_, _, amount)] if matches!(**amount, Operand::Reg(_)))
        {
            return fail("SP and PC are not valid destinations of a shifted move");
        }
        // MOVS and MVNS with SP or PC would be other (unpredictable) forms.
        if matches!(inst.mnemonic, Mov | Mvn)
            && inst.set_flags
            && uses(&|r| r == 13 || r == 15)
            && super::thumb::exception_return(inst).is_none()
        {
            return fail("SP and PC are not valid operands of the flag-setting form");
        }
        if matches!(inst.mnemonic, Add | Sub | Addw | Subw)
            && super::thumb::exception_return(inst).is_none()
            && matches!(inst.operands.first(), Some(Operand::Reg(15)))
            && (inst.set_flags || matches!(inst.operands.last(), Some(Operand::Imm(_))))
        {
            return fail("PC is not a valid destination of this instruction");
        }
    }
    Ok(())
}

fn check_instruction_set(inst: &Instruction, isa: Isa, cpu: Cpu) -> Result<(), AsmError> {
    use Mnemonic::*;
    let requirement = system_requirement(inst, isa, cpu).or(match cpu {
        Cpu::Arm7Tdmi => match inst.mnemonic {
            Blx | Clz => Some("ARMv5T"),
            Smlabb | Smlabt | Smlatb | Smlatt | Smlawb | Smlawt | Smlalbb | Smlalbt | Smlaltb
            | Smlaltt | Smulbb | Smulbt | Smultb | Smultt | Smulwb | Smulwt => Some("ARMv5TE"),
            Pkhbt | Pkhtb | Sel | Smlad | Smladx | Smlald | Smlaldx | Smlsd | Smlsdx | Smlsld
            | Smlsldx | Smmla | Smmlar | Smmls | Smmlsr | Smmul | Smmulr | Smuad | Smuadx
            | Smusd | Smusdx | Ssat16 | Usat16 | Umaal | Usad8 | Usada8 | Rev | Rev16 | Revsh => {
                Some("ARMv6")
            }
            Sxtb | Sxth | Uxtb | Uxth if isa == Isa::Thumb => Some("ARMv6"),
            // The ARM-state extends are accepted without a rotation only.
            Sxtb | Sxth | Uxtb | Uxth | Sxtb16 | Uxtb16 | Sxtab | Sxtah | Uxtab | Uxtah
            | Sxtab16 | Uxtab16
                if inst
                    .operands
                    .iter()
                    .any(|operand| matches!(operand, Operand::Shifted(..))) =>
            {
                Some("ARMv6")
            }
            // LLVM only rejects the offset-addressed dual-register transfers:
            // the indexed forms (`!` and post-indexed) assemble on any core.
            Ldrd | Strd
                if matches!(
                    inst.operands.as_slice(),
                    [
                        _,
                        _,
                        Operand::Memory {
                            pre_index: true,
                            writeback: false,
                            ..
                        }
                    ] | [
                        _,
                        Operand::Memory {
                            pre_index: true,
                            writeback: false,
                            ..
                        }
                    ]
                ) =>
            {
                Some("ARMv5TE")
            }
            Ssat | Usat
                if inst
                    .operands
                    .iter()
                    .any(|operand| matches!(operand, Operand::Shifted(..))) =>
            {
                Some("ARMv6")
            }
            // Without the flag-setting `s`, a Thumb MOV or two-operand ADD of
            // low registers is an ARMv6 encoding.
            Mov | Add
                if isa == Isa::Thumb
                    && !inst.set_flags
                    && matches!(
                        inst.operands.as_slice(),
                        [Operand::Reg(rd), Operand::Reg(rm)] if *rd <= 7 && *rm <= 7
                    ) =>
            {
                Some("ARMv6")
            }
            Clrex | Sev | Wfe | Wfi | Yield => Some("ARMv6K"),
            Movt | Movw | Bfc | Bfi | Sbfx | Ubfx | Rbit | Mls => Some("ARMv6T2"),
            Dmb | Dsb | Isb | Dbg | Pli => Some("ARMv7"),
            Sdiv | Udiv => Some("hardware integer division"),
            Pldw => Some("the multiprocessing extensions"),
            // In ARM state IT is accepted (and emits nothing) on every core.
            It if isa == Isa::A32 => None,
            It | Cbz | Cbnz => Some("ARMv6T2"),
            m if super::vfp::is_vfp(m) => Some("a floating-point unit"),
            _ => None,
        },
        Cpu::CortexR5 => match inst.mnemonic {
            Pldw => Some("the multiprocessing extensions"),
            Vmov if untyped_double_move(inst) => Some("NEON"),
            // The fused multiply-accumulates came with VFPv4.
            Vfma | Vfms | Vfnma | Vfnms => Some("VFPv4"),
            m if super::vfp::is_vfp(m) && uses_upper_double_registers(inst) => {
                Some("the 32 double-precision registers of VFPv3-D32")
            }
            _ => None,
        },
        Cpu::CortexM4 => double_precision_requirement(inst).or_else(|| {
            uses_upper_double_registers(inst)
                .then_some("the 32 double-precision registers of VFPv3-D32")
        }),
        Cpu::CortexA7 => None,
    });
    match requirement {
        Some(requirement) => Err(AsmError::new(
            inst.line,
            format!(
                "{}: instruction requires {requirement}, which {} does not have",
                inst.mnemonic.name(),
                cpu.name()
            ),
        )),
        None => Ok(()),
    }
}

/// The system instructions (`cps`, `rfe`, `srs`, `eret`, ...) and which CPUs
/// and instruction sets have them.
fn system_requirement(inst: &Instruction, isa: Isa, cpu: Cpu) -> Option<&'static str> {
    use Mnemonic::*;
    let thumb = isa == Isa::Thumb;
    match inst.mnemonic {
        Eret | Hvc | Smc if cpu != Cpu::CortexA7 => {
            Some("the virtualization or security extensions")
        }
        Ssbb | Pssbb | Csdb if cpu == Cpu::Arm7Tdmi => Some("ARMv8"),
        Bxj if thumb && cpu != Cpu::CortexA7 && cpu != Cpu::CortexR5 => Some("ARMv5TEJ"),
        Rfe | Rfeia | Rfedb | Rfeda | Rfeib
            if cpu == Cpu::CortexM4 || (thumb && cpu == Cpu::Arm7Tdmi) =>
        {
            Some("ARMv6")
        }
        Rfeda | Rfeib | Srsda | Srsib if thumb => {
            Some("ARM state (Thumb has only the IA and DB modes)")
        }
        // LLVM assembles `srs #mode` (not `srs sp, #mode`) for the Cortex-M4,
        // which has no SRS (it is undefined in ARMv7-M); this rejects it.
        Srs | Srsia | Srsdb | Srsda | Srsib
            if thumb && matches!(cpu, Cpu::Arm7Tdmi | Cpu::CortexM4) =>
        {
            Some("ARMv6 outside the M profile")
        }
        // Only the narrow flag forms of CPS exist on the M profile and ARMv4T.
        Cps | Cpsie | Cpsid
            if thumb
                && matches!(cpu, Cpu::CortexM4 | Cpu::Arm7Tdmi)
                && (inst.mnemonic == Cps
                    || inst.wide
                    || !matches!(inst.operands.as_slice(), [Operand::Expr(_)])) =>
        {
            Some("ARMv6T2 (the CPS forms with a mode or .w)")
        }
        m if thumb && cpu == Cpu::Arm7Tdmi && super::coproc::is_coprocessor(m) => Some("ARMv6T2"),
        Ldrexd | Strexd if thumb && cpu == Cpu::CortexM4 => Some("ARMv7-A or ARMv7-R"),
        Setend if thumb && cpu == Cpu::CortexM4 => Some("ARMv6"),
        _ => None,
    }
}

/// Whether an operand names one of D16-D31, which the Cortex-R5's VFPv3-D16
/// does not have.
fn uses_upper_double_registers(inst: &Instruction) -> bool {
    inst.operands.iter().any(|operand| match operand {
        Operand::DReg(register) => *register >= 16,
        Operand::FpRegList {
            start,
            count,
            double: true,
        } => u16::from(*start) + u16::from(*count) > 16,
        _ => false,
    })
}

/// `vmov d0, d1` with no data type is the NEON VORR alias.
fn untyped_double_move(inst: &Instruction) -> bool {
    inst.fp_size.is_none()
        && matches!(
            inst.operands.as_slice(),
            [Operand::DReg(_), Operand::DReg(_)]
        )
}

/// The Cortex-M4 FPU only does single-precision arithmetic: double registers
/// can be loaded, stored, pushed and moved to or from core registers, but not
/// operated on.  And a `vmov` between two D registers with no data type is
/// the NEON VORR alias, which only the Cortex-A7 has.
fn double_precision_requirement(inst: &Instruction) -> Option<&'static str> {
    use Mnemonic::*;
    let double_operand = inst
        .operands
        .iter()
        .any(|operand| matches!(operand, Operand::DReg(_)));
    let core_operand = inst
        .operands
        .iter()
        .any(|operand| matches!(operand, Operand::Reg(_)));
    match inst.mnemonic {
        Vadd | Vsub | Vmul | Vdiv | Vmla | Vmls | Vnmla | Vnmls | Vnmul | Vfma | Vfms | Vfnma
        | Vfnms | Vsqrt | Vabs | Vneg | Vcmp | Vcmpe | Vcvt | Vcvtr
            if double_operand || inst.fp_size == Some(FpSize::F64) =>
        {
            Some("double-precision floating point")
        }
        Vmov if double_operand && !core_operand => Some("double-precision floating point"),
        _ => None,
    }
}

/// The operand-kind signature of `inst` as used by [`regrules`], or `None`
/// if it has an operand kind the tables do not cover.
fn form_signature(inst: &Instruction) -> Option<String> {
    let mut signature = String::new();
    for operand in &inst.operands {
        match operand {
            Operand::Reg(_) => signature.push('R'),
            Operand::Imm(_) => signature.push('I'),
            Operand::Shifted(_, ShiftType::Rrx, _) => return None,
            Operand::Shifted(_, shift, amount) => signature.push(match (&**amount, shift) {
                (Operand::Reg(_), _) => 'X',
                (_, ShiftType::Ror) => 'T',
                _ => 'S',
            }),
            Operand::Memory {
                base,
                offset,
                pre_index,
                writeback,
            } => {
                signature.push('M');
                signature.push_str(match (offset, *pre_index, *writeback) {
                    // `[pc]` is not a form of its own: `[pc, #0]` is accepted.
                    (MemOffset::Imm(0), true, false) if *base == 15 => "pi",
                    (MemOffset::Imm(0), true, false) => "pi0",
                    (MemOffset::Imm(i), true, false) if *i > 0 => "pi",
                    (MemOffset::Imm(_), true, false) => "pn",
                    (MemOffset::Reg(_, false), true, false) => "pr",
                    (MemOffset::Reg(_, true), true, false) => "pm",
                    (MemOffset::RegShift(..), true, false) => "ps",
                    (MemOffset::Imm(_), true, true) => "wi",
                    (MemOffset::Reg(..), true, true) => "wr",
                    (MemOffset::Imm(_), false, _) => "ti",
                    (MemOffset::Reg(..), false, _) => "tr",
                    _ => return None,
                });
            }
            _ => return None,
        }
    }
    Some(signature)
}

/// Rejects SP and PC where LLVM does not accept them for this form of
/// instruction (see `regrules.rs`).
/// `add Rd, pc, Rd`: the 16-bit ADD (register) with its operands commuted.
fn is_commuted_pc_add(inst: &Instruction) -> bool {
    inst.mnemonic == Mnemonic::Add
        && !inst.set_flags
        && !inst.wide
        && matches!(
            inst.operands.as_slice(),
            [Operand::Reg(rd), Operand::Reg(15), Operand::Reg(rm)] if rd == rm || *rd == 15
        )
}

/// One letter per register operand of `inst`: `g` for any register but SP
/// and PC, `s` for SP and `p` for PC (see `regrules::THUMB_REJECT`).
fn register_classes(inst: &Instruction) -> String {
    let class = |register: u8| match register {
        13 => 's',
        15 => 'p',
        _ => 'g',
    };
    let mut classes = String::new();
    for operand in &inst.operands {
        match operand {
            Operand::Reg(register) => classes.push(class(*register)),
            Operand::Shifted(register, _, amount) => {
                classes.push(class(*register));
                if let Operand::Reg(shift) = **amount {
                    classes.push(class(shift));
                }
            }
            Operand::Memory { base, offset, .. } => {
                classes.push(class(*base));
                if let MemOffset::Reg(index, _) | MemOffset::RegShift(index, ..) = offset {
                    classes.push(class(*index));
                }
            }
            _ => {}
        }
    }
    classes
}

/// Rejects the forms and register combinations listed in `THUMB_REJECT` and
/// `A32_REJECT`.
fn check_reject_rules(inst: &Instruction, isa: Isa, signature: &str) -> Result<(), AsmError> {
    let table = match isa {
        Isa::Thumb => regrules::THUMB_REJECT,
        Isa::A32 => regrules::A32_REJECT,
    };
    let name = inst.mnemonic.name();
    let classes = register_classes(inst);
    for (rule_name, s, wide, rule_signature, rejected) in table {
        if rule_name.eq_ignore_ascii_case(name)
            && *s == inst.set_flags
            && *wide == inst.wide
            && *rule_signature == signature
            && rejected.iter().any(|r| *r == "*" || *r == classes)
        {
            return Err(AsmError::new(
                inst.line,
                format!("{name}: this operand form does not exist"),
            ));
        }
    }
    Ok(())
}

fn check_register_rules(inst: &Instruction, isa: Isa) -> Result<(), AsmError> {
    let table = match isa {
        Isa::Thumb => regrules::THUMB,
        Isa::A32 => regrules::A32,
    };
    if let Some(signature) = form_signature(inst) {
        check_reject_rules(inst, isa, &signature)?;
    }
    // `lsl Rd, Rm, #0` is `mov.w`, which has its own register rules.
    if inst.mnemonic == Mnemonic::Lsl && matches!(inst.operands.last(), Some(Operand::Imm(0))) {
        return Ok(());
    }
    if isa == Isa::Thumb && super::thumb::exception_return(inst).is_some() {
        return Ok(());
    }
    // A register pair is one operand in effect: Rt2 follows Rt, so `ldrd r12,
    // sp, ...` is valid and probing one position at a time says nothing.
    if isa == Isa::A32
        && matches!(
            inst.mnemonic,
            Mnemonic::Ldrd | Mnemonic::Strd | Mnemonic::Ldrexd | Mnemonic::Strexd
        )
    {
        return Ok(());
    }
    // The byte and halfword loads into SP and PC have their own rule.
    if isa == Isa::Thumb
        && matches!(
            inst.mnemonic,
            Mnemonic::Ldrb | Mnemonic::Ldrh | Mnemonic::Ldrsb | Mnemonic::Ldrsh
        )
        && matches!(inst.operands.first(), Some(Operand::Reg(13 | 15)))
    {
        return Ok(());
    }
    let name = inst.mnemonic.name();
    let Some(signature) = form_signature(inst) else {
        return Ok(());
    };
    let find = |table: &'static [regrules::Rule]| {
        table
            .iter()
            .find(|(rule_name, s, rule_signature, _)| {
                rule_name.eq_ignore_ascii_case(name)
                    && *s == inst.set_flags
                    && *rule_signature == signature
            })
            .map(|rule| rule.3)
    };
    let wide_rule = if isa == Isa::Thumb && inst.wide {
        find(regrules::THUMB_WIDE)
    } else {
        None
    };
    let Some(mask) = wide_rule.or_else(|| find(table)) else {
        return Ok(());
    };
    let forbidden = |register: u8, pc_bit: u32, sp_bit: u32| {
        (register == 15 && mask & (1 << pc_bit) != 0)
            || (register == 13 && mask & (1 << sp_bit) != 0)
    };
    for (index, operand) in inst.operands.iter().enumerate() {
        let index = index as u32;
        let bad = match operand {
            Operand::Reg(register) | Operand::Shifted(register, ..) => {
                forbidden(*register, index, 4 + index)
            }
            Operand::Memory { base, offset, .. } => {
                let index_register = match offset {
                    MemOffset::Reg(register, _) | MemOffset::RegShift(register, ..) => {
                        Some(*register)
                    }
                    MemOffset::Imm(_) => None,
                };
                forbidden(*base, 8, 9) || index_register.is_some_and(|r| forbidden(r, 10, 11))
            }
            _ => false,
        };
        if bad {
            return Err(AsmError::new(
                inst.line,
                format!("{name}: SP or PC is not a valid operand here"),
            ));
        }
    }
    Ok(())
}

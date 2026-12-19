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
//! * `#-0` is INT32_MIN to LLVM.  In ARM state a data-processing `#-0` is
//!   0, as here.  In Thumb state it is 0x80000000 (and the 16-bit forms
//!   become 32-bit ones), which is never what the source means, so
//!   `add r0, #-0`, `mov r0, #-0`, `cmp r0, #-0` and the like are errors
//!   ("write `#0`").  Memory offsets, `adr`, the `ldr rt, #imm` alias keep the
//!   "subtract zero" form LLVM gives them, the 16-bit SP forms, `dmb`/`dsb`/
//!   `isb` and `bfc`/`bfi` read it as 0, as LLVM does.  Other range-checked
//!   fields (shift amounts, `movw`, `svc`, ...) accept `#-0` as 0, where LLVM
//!   rejects it.
//! * `adr rd, #imm` with an offset outside the 32-bit range (`#-2147483648`,
//!   `#4294967296`) is an error; LLVM truncates the offset.
//! * `vmov.f32 qD, #imm` (NEON) is not accepted.  `vmoveq.f32 d0, #1.0` is an
//!   error here (and in GNU as); LLVM drops the condition and assembles the
//!   unconditional NEON move.
//! * `cpsie none`, `smi #n`, and the register-offset forms of `pld` and `pli`
//!   are not accepted; on ARMv4T `subs r1, r2` (the two-register
//!   flag-setting add) is not either.
//! * A constant used as an address (`.equ K, 8` then `ldr r0, K`) is a raw
//!   PC offset only where LLVM treats it as one: Thumb `ldr`, `pld`, `pli`
//!   and `adr` and A32 `adr`, with the constant defined first.  A label
//!   difference (`ldr r0, L2 - L1`, also through an `.equ`) is an error.
//!   Thumb `adr.w r0, K`, `adr r8, K`, and `adr` of a negative, large or
//!   unaligned constant, and a bare `pld 8`, are not accepted.
//! * `ldrd r6, [r0], +r1` with a condition code (`ldrdeq`) is accepted by LLVM
//!   where the unconditional form is not; this crate rejects both.
//! * An `.equ`/`.set` symbol used as an immediate (`mov r0, #sym`) must be
//!   defined before the instruction, and one derived from labels cannot be
//!   an immediate at all; nor are `:lower16:` and `:upper16:` supported.  All
//!   of these are errors here.  Data, `ldr rt, =sym`, branch targets and `adr`
//!   may use the symbol before it is defined; they see the definition in
//!   effect at that point, or the first one if there is none yet.
//! * `cbz`/`cbnz` to a label in another section is an error here; LLVM
//!   emits a relocation for it.
//! * Branches to constant expressions (`b M-L+2`) are not accepted.
//! * `cpsie i, #mode` in Thumb state with a mode outside 0..31 is an error;
//!   LLVM masks the mode to five bits.  `cpsie.w`/`cpsid.w` with a mode are
//!   not accepted for the Cortex-M4 (LLVM emits an encoding ARMv7-M does not
//!   have), and nor is `srs #mode` there (it is undefined in ARMv7-M).
//! * `b`/`bl`/`blx` with an immediate are not accepted.
//! * `vcvt` to or from fixed point with more fraction bits than the type has
//!   (`vcvt.s16.f32 s0, s0, #17`, `vcvt.s32.f32 s0, s0, #33`) is an error;
//!   LLVM wraps the count into the wrong field.  `fldmiax`/`fstmiax` of a list
//!   starting at D16 or above is one too (LLVM drops the register's top bit);
//!   a list that only extends past D15 (`{d15-d16}`) is unpredictable in the
//!   manual but is encoded as LLVM does, like the other shared UNPREDICTABLE
//!   forms,
//!   and the `q` register lists of `vldm`/`vstm`, the NEON forms of `vcvt`
//!   (`vcvt.f32.s32 d0, d0, #1`) and the `fldmeax` aliases are not accepted.
//!   `vcmp.f32 s0, #0e0` is accepted (LLVM rejects that spelling of zero).
//! * `pldw [pc, #n]` and `pldw label` are errors in both instruction sets;
//!   LLVM emits PLD's literal encoding with its W bit cleared, which is
//!   unpredictable.
//! * NEON is not covered (apart from `vmov dD, dM`, which is NEON's VORR).
//! * The `label` form of `ldc` and `stc` is not accepted.
//! * `mrs r0, apsr_nzcvq` is accepted (LLVM rejects it); `msr apsr_g, r0` and
//!   `mrs r0, apsr_g` are rejected on the Cortex-M4 (LLVM accepts them);
//!   banked registers (`r8_usr`) and `pld`/`pldw` register forms are not
//!   covered.

use super::regrules;
use crate::arm::ast::*;
use crate::error::AsmError;

/// Instructions that take no condition code suffix.  (`bkpt` is the one
/// that can still be inside an IT block in Thumb state.)
pub(super) fn not_predicable(inst: &Instruction, isa: Isa) -> bool {
    use Mnemonic::*;
    let thumb_too = matches!(
        inst.mnemonic,
        Bkpt | Setend | Cps | Cpsie | Cpsid | Hvc | Ssbb | Pssbb | Csdb | Trap
    );
    thumb_too
        || (isa == Isa::A32
            && matches!(
                inst.mnemonic,
                Clrex
                    | Dmb
                    | Dsb
                    | Isb
                    | Pld
                    | Pldw
                    | Pli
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
                    | Mcr2
                    | Mrc2
                    | Mcrr2
                    | Mrrc2
                    | Cdp2
                    | Ldc2
                    | Ldc2l
                    | Stc2
                    | Stc2l
            ))
}

/// Instructions LLVM does not let into an IT block (see `not_predicable`
/// for those that take no suffix); in ARM state the block is a leftover of
/// Thumb code.
pub(super) fn not_allowed_in_it_block(inst: &Instruction, isa: Isa) -> bool {
    use Mnemonic::*;
    match isa {
        Isa::Thumb => matches!(inst.mnemonic, Setend | Cps | Cpsie | Cpsid | Hvc | Udf),
        Isa::A32 => {
            let unconditional = inst.condition.is_none_or(|c| c == Condition::Al);
            (not_predicable(inst, isa) && !matches!(inst.mnemonic, Bkpt | Csdb))
                || inst.mnemonic == Udf
                || (matches!(inst.mnemonic, Bl | Bx | Blx) && unconditional)
        }
    }
}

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
    if conditional && not_predicable(inst, isa) && (isa == Isa::A32 || inst.mnemonic != Bkpt) {
        return fail("instruction is not predicable, but a condition code was specified");
    }
    // The other VFP system registers take no PC.
    if matches!(
        (inst.mnemonic, inst.operands.as_slice()),
        (Vmrs, [Operand::Reg(15), Operand::SysReg(_)])
            | (Vmsr, [Operand::SysReg(_), Operand::Reg(15)])
    ) {
        return fail("PC is not a valid operand here");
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
                    | Mcr
                    | Mcr2
                    | Mrc
                    | Mrc2
                    | Mcrr
                    | Mcrr2
                    | Mrrc
                    | Mrrc2
                    | Cdp
                    | Cdp2
                    | Ldc
                    | Ldcl
                    | Ldc2
                    | Ldc2l
                    | Stc
                    | Stcl
                    | Stc2
                    | Stc2l
                    | Ssbb
                    | Pssbb
                    | Smc
                    | Bxj
                    | Vmrs
                    | Vmsr
                    | Vmov
                    | Vldr
                    | Vstr
                    | Vpush
                    | Vpop
                    | Vldm
                    | Vldmdb
                    | Vstm
                    | Vstmdb
                    | Fldmiax
                    | Fldmdbx
                    | Fstmiax
                    | Fstmdbx
                    | Clrex
                    | Mrs
                    | Msr
                    | Tbb
                    | Tbh
                    | Bfc
                    | Ldrd
                    | Strd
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
        if inst.mnemonic == Trap && inst.wide {
            return fail("TRAP has no .w form");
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
        // SP as the table base is UNPREDICTABLE before Armv8, and LLVM
        // rejects it on every CPU supported here.
        if matches!(inst.mnemonic, Tbb | Tbh)
            && inst
                .operands
                .iter()
                .any(|operand| matches!(operand, Operand::Memory { base: 13, .. }))
        {
            return fail("SP is not a valid table base register");
        }
        // M-profile MRS never writes SP or PC.
        if cpu == Cpu::CortexM4
            && inst.mnemonic == Mrs
            && matches!(inst.operands.first(), Some(Operand::Reg(13 | 15)))
        {
            return fail("SP and PC are not valid destinations of MRS");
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
                        Some(Operand::Memory {
                            offset: MemOffset::Reg(13 | 15, _) | MemOffset::RegShift(13 | 15, ..),
                            ..
                        })
                    )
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
                        || matches!(inst.operands.as_slice(), [rd, rn, rm] if rd != rn && rd != rm && *rd != Operand::Reg(13) && *rn != Operand::Reg(13))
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
                    ] | [_, _, Operand::Expr(_)]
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
            Clrex | Sev | Wfe | Wfi | Yield | Hint => Some("ARMv6K"),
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
            Vmov if untyped_double_move(inst)
                || narrow_lane_move(inst)
                || neon_immediate_move(inst) =>
            {
                Some("NEON")
            }
            Vcvtb | Vcvtt => Some("half-precision floating-point conversions"),
            // The fused multiply-accumulates came with VFPv4.
            Vfma | Vfms | Vfnma | Vfnms => Some("VFPv4"),
            m if super::vfp::is_vfp(m) && uses_upper_double_registers(inst) => {
                Some("the 32 double-precision registers of VFPv3-D32")
            }
            _ => None,
        },
        Cpu::CortexM4 => (inst.mnemonic == Mnemonic::Pldw)
            .then_some("the multiprocessing extensions")
            .or_else(|| double_precision_requirement(inst))
            .or_else(|| narrow_lane_move(inst).then_some("NEON"))
            .or_else(|| {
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
        Operand::DReg(register) | Operand::DRegLane(register, _) => *register >= 16,
        Operand::FpRegList {
            start,
            count,
            double: true,
        } => u16::from(*start) + u16::from(*count) > 16,
        _ => false,
    })
}

/// `vmov.8 d0[1], r0`: moving a byte or halfword lane is an Advanced SIMD
/// instruction (a 32-bit lane is plain VFP).
fn narrow_lane_move(inst: &Instruction) -> bool {
    inst.mnemonic == Mnemonic::Vmov
        && inst.data_type.is_some_and(|data_type| data_type.bits < 32)
        && inst
            .operands
            .iter()
            .any(|operand| matches!(operand, Operand::DRegLane(..)))
}

/// `vmov d0, d1` with no data type is the NEON VORR alias.
fn neon_immediate_move(inst: &Instruction) -> bool {
    inst.fp_size == Some(FpSize::F32)
        && matches!(
            inst.operands.as_slice(),
            [Operand::DReg(_), Operand::FpImm(_)]
        )
}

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
                    // `[pc]` and `[pc, #0]` are different to LLVM.
                    (MemOffset::Imm(0), true, false)
                        if *base == 15 && inst.explicit_zero_offset =>
                    {
                        "pi"
                    }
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

/// The two-operand `add.w`/`sub.w` (and `adds.w`/`subs.w`) with an immediate.
/// LLVM has them for SP only, apart from a negative immediate of `add.w`,
/// which becomes a `sub.w`.
fn check_two_operand_wide_immediate(inst: &Instruction, isa: Isa) -> Result<(), AsmError> {
    if isa != Isa::Thumb || !inst.wide || !matches!(inst.mnemonic, Mnemonic::Add | Mnemonic::Sub) {
        return Ok(());
    }
    let [Operand::Reg(rd), Operand::Imm(value)] = inst.operands.as_slice() else {
        return Ok(());
    };
    let bits = *value as u32;
    let fits = |v: u32| super::thumb::thumb_expand_imm_encoding(v).is_some();
    // `add.w r1, #-4` is `sub.w r1, r1, #4`, unless the immediate is a
    // modified immediate as it stands.
    let negated_add = inst.mnemonic == Mnemonic::Add && !fits(bits) && fits(bits.wrapping_neg());
    if (*rd == 13 && fits(bits)) || (*rd != 15 && negated_add) {
        return Ok(());
    }
    Err(AsmError::new(
        inst.line,
        format!("{}: this operand form does not exist", inst.mnemonic.name()),
    ))
}

/// A Thumb operation on a register shifted by `rrx` takes no PC, and SP only
/// as the first source of ADD, SUB, CMP and CMN (and not as the shifted one).
fn check_thumb_rrx_registers(inst: &Instruction, isa: Isa) -> Result<(), AsmError> {
    use Mnemonic::*;
    let Some(Operand::Shifted(shifted, ShiftType::Rrx, _)) = inst.operands.last() else {
        return Ok(());
    };
    if isa != Isa::Thumb {
        return Ok(());
    }
    let registers: Vec<u8> = inst
        .operands
        .iter()
        .filter_map(|operand| match operand {
            Operand::Reg(register) => Some(*register),
            _ => None,
        })
        .chain([*shifted])
        .collect();
    let first_source = match (inst.mnemonic, inst.operands.as_slice()) {
        (Add | Sub, [_, Operand::Reg(rn), _]) => Some(*rn),
        (Cmp | Cmn, [Operand::Reg(rn), _]) => Some(*rn),
        _ => None,
    };
    let bad = registers.contains(&15)
        || (registers.contains(&13) && !(first_source == Some(13) && *shifted != 13));
    if bad {
        return Err(AsmError::new(
            inst.line,
            format!(
                "{}: SP and PC are not valid operands here",
                inst.mnemonic.name()
            ),
        ));
    }
    Ok(())
}

/// LDREXD and STREXD: ARM state wants an even register and its successor (and
/// one below R11 in the shorthand with a single register); Thumb state any
/// two different registers but SP and PC.
fn check_exclusive_double(inst: &Instruction, isa: Isa) -> Result<(), AsmError> {
    use Mnemonic::*;
    if !matches!(inst.mnemonic, Ldrexd | Strexd) {
        return Ok(());
    }
    let registers: Vec<u8> = inst
        .operands
        .iter()
        .filter_map(|operand| match operand {
            Operand::Reg(register) => Some(*register),
            _ => None,
        })
        .collect();
    let (status, pair) = if inst.mnemonic == Strexd {
        match registers.split_first() {
            Some((status, pair)) => (Some(*status), pair),
            None => return Ok(()),
        }
    } else {
        (None, registers.as_slice())
    };
    let bad = (isa == Isa::Thumb && matches!(status, Some(13 | 15)))
        || match (isa, pair) {
            // (The one-register shorthand needs an even register below R12.)
            (Isa::A32, [rt]) => *rt % 2 != 0 || *rt > 10,
            (Isa::A32, [rt, rt2]) => *rt % 2 != 0 || *rt > 12 || *rt2 != rt + 1,
            (Isa::Thumb, [rt, rest @ ..]) => {
                matches!(*rt, 13 | 15) || rest.iter().any(|rt2| matches!(*rt2, 13 | 15))
            }
            _ => false,
        };
    if bad {
        return Err(AsmError::new(
            inst.line,
            format!("{}: invalid register pair", inst.mnemonic.name()),
        ));
    }
    Ok(())
}

fn check_register_rules(inst: &Instruction, isa: Isa) -> Result<(), AsmError> {
    check_exclusive_double(inst, isa)?;
    // LLVM takes `ldrh pc, [pc]` (and the signed loads), but no other `[pc]`
    // as the base of these.
    if isa == Isa::A32
        && matches!(
            inst.mnemonic,
            Mnemonic::Ldrh | Mnemonic::Ldrsb | Mnemonic::Ldrsh
        )
        && !inst.explicit_zero_offset
        && matches!(
            inst.operands.as_slice(),
            [
                Operand::Reg(15),
                Operand::Memory {
                    base: 15,
                    offset: MemOffset::Imm(0),
                    pre_index: true,
                    writeback: false
                }
            ]
        )
    {
        return Ok(());
    }
    // These take no `[pc, #0]` (and ARM state no `[pc, #0]` for the
    // unprivileged accesses either).
    if inst.explicit_zero_offset
        && (matches!(
            inst.mnemonic,
            Mnemonic::Ldrexb | Mnemonic::Ldrexh | Mnemonic::Strexb | Mnemonic::Strexh
        ) || (isa == Isa::A32
            && matches!(
                inst.mnemonic,
                Mnemonic::Ldrex
                    | Mnemonic::Strex
                    | Mnemonic::Ldrt
                    | Mnemonic::Ldrbt
                    | Mnemonic::Ldrht
                    | Mnemonic::Ldrsbt
                    | Mnemonic::Ldrsht
                    | Mnemonic::Strt
                    | Mnemonic::Strbt
                    | Mnemonic::Strht
            )))
        && inst
            .operands
            .iter()
            .any(|operand| matches!(operand, Operand::Memory { base: 15, .. }))
    {
        return Err(AsmError::new(
            inst.line,
            format!("{}: PC is not a valid base here", inst.mnemonic.name()),
        ));
    }
    check_two_operand_wide_immediate(inst, isa)?;
    check_thumb_rrx_registers(inst, isa)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The operands of a form (`sig`) with the registers of `classes`.
    fn operands_for(sig: &str, classes: &str) -> Option<Vec<Operand>> {
        let mut classes = classes.chars();
        let register = |classes: &mut std::str::Chars| match classes.next()? {
            'g' => Some(1u8),
            's' => Some(13),
            'p' => Some(15),
            _ => None,
        };
        let mut operands = Vec::new();
        let mut rest = sig;
        while let Some(kind) = rest.chars().next() {
            match kind {
                'R' => operands.push(Operand::Reg(register(&mut classes)?)),
                'I' => operands.push(Operand::Imm(4)),
                'S' | 'T' => operands.push(Operand::Shifted(
                    register(&mut classes)?,
                    if kind == 'S' {
                        ShiftType::Lsl
                    } else {
                        ShiftType::Ror
                    },
                    Box::new(Operand::Imm(if kind == 'S' { 2 } else { 8 })),
                )),
                'X' => {
                    let register_a = register(&mut classes)?;
                    let register_b = register(&mut classes)?;
                    operands.push(Operand::Shifted(
                        register_a,
                        ShiftType::Lsl,
                        Box::new(Operand::Reg(register_b)),
                    ));
                }
                'M' => {
                    let mode: String = rest[1..].chars().take_while(|c| *c != 'R').collect();
                    let mode = ["pi0", "pi", "pn", "pr", "pm", "ps", "wi", "wr", "ti", "tr"]
                        .into_iter()
                        .find(|m| mode.starts_with(m))?;
                    let base = register(&mut classes)?;
                    let index = if matches!(mode, "pr" | "pm" | "ps" | "wr" | "tr") {
                        register(&mut classes)?
                    } else {
                        0
                    };
                    let offset = match mode {
                        "pi0" => MemOffset::Imm(0),
                        "pi" | "wi" | "ti" => MemOffset::Imm(4),
                        "pn" => MemOffset::Imm(-4),
                        "pr" | "wr" | "tr" => MemOffset::Reg(index, false),
                        "pm" => MemOffset::Reg(index, true),
                        _ => MemOffset::RegShift(index, ShiftType::Lsl, 2, false),
                    };
                    operands.push(Operand::Memory {
                        base,
                        offset,
                        pre_index: !mode.starts_with('t'),
                        writeback: mode.starts_with('w'),
                    });
                    rest = &rest[1 + mode.len()..];
                    continue;
                }
                _ => return None,
            }
            rest = &rest[1..];
        }
        classes.next().is_none().then_some(operands)
    }

    /// Every rejected combination in the tables must be one an instruction can
    /// have: otherwise the row never matches and hides what it was meant to
    /// reject.
    #[test]
    fn every_reject_row_can_match() {
        for (isa, table) in [
            (Isa::Thumb, regrules::THUMB_REJECT),
            (Isa::A32, regrules::A32_REJECT),
        ] {
            for (name, s, wide, signature, rejected) in table {
                let mnemonic = MNEMONICS
                    .iter()
                    .find(|(candidate, _)| candidate.eq_ignore_ascii_case(name))
                    .map(|(_, mnemonic)| *mnemonic)
                    .unwrap_or_else(|| panic!("{isa:?}: unknown mnemonic {name}"));
                for classes in rejected.iter().filter(|r| **r != "*") {
                    let operands = operands_for(signature, classes).unwrap_or_else(|| {
                        panic!("{isa:?}: {name} {signature} {classes}: no such operands")
                    });
                    let inst = Instruction {
                        mnemonic,
                        condition: None,
                        set_flags: *s,
                        wide: *wide,
                        narrow: false,
                        writeback: false,
                        operands,
                        line: 1,
                        fp_size: None,
                        vcvt_kind: None,
                        explicit_zero_offset: false,
                        data_type: None,
                    };
                    assert_eq!(
                        form_signature(&inst).as_deref(),
                        Some(*signature),
                        "{isa:?}: {name} {signature} {classes}"
                    );
                    assert_eq!(register_classes(&inst), *classes, "{isa:?}: {name}");
                }
            }
        }
    }
}

mod a32;
mod arch;
mod bits;
mod coproc;
mod regrules;
mod system;
mod thumb;
mod vfp;

use std::collections::{HashMap, HashSet};

use crate::arm::ast::*;
use crate::error::AsmError;

enum EncodedInst {
    W16(u16),
    W32(u32),
}

impl EncodedInst {
    fn len(&self) -> u32 {
        match self {
            EncodedInst::W16(_) => 2,
            EncodedInst::W32(_) => 4,
        }
    }

    fn extend_into(&self, buf: &mut Vec<u8>) {
        match self {
            EncodedInst::W16(v) => buf.extend_from_slice(&v.to_le_bytes()),
            EncodedInst::W32(v) => buf.extend_from_slice(&v.to_le_bytes()),
        }
    }
}
use crate::arm::ArmTarget;
use crate::{AsmConfig, AsmOutput, Section, Symbol};

struct AsmState {
    sections: Vec<SectionBuilder>,
    current_section: usize,
    isa: Isa,
    cpu: Cpu,
    /// Instructions (by statement index) inside an IT block.
    /// For each instruction covered by an IT instruction, the condition
    /// (4-bit field) its slot requires.
    in_it_block: HashMap<usize, u8>,
    /// Instructions (by statement index) that LLVM assembles as a different
    /// instruction: `ldr Rt, =constant` that fits a move, and `nop` on cores
    /// without the NOP hint.
    replacements: HashMap<usize, Instruction>,
    symbols: HashMap<String, (usize, u32)>, // (section_index, offset)
    /// Symbol names in definition order, for a deterministic output order.
    symbol_order: Vec<String>,
    globals: Vec<String>,
    equs: Equs,
    /// The first definition of each `.equ`/`.set` symbol, which is what a
    /// reference before any definition sees (`None` if it could not be
    /// evaluated in the first pass).
    first_equs: HashMap<String, Option<(i64, Degree)>>,
    /// `.equ` symbols whose value is made of labels (a difference of two
    /// labels is a plain number, but not a constant to LLVM).
    label_equs: HashSet<String>,
    /// The value of each `ldr rt, =expr` where the load stands, which is where
    /// its `.set` symbols are read.
    pool_values: HashMap<(usize, u32), i64>,
    /// Local (numeric) labels: number → sorted list of (section_index, offset).
    local_labels: HashMap<u32, Vec<(usize, u32)>>,
    /// Pending literal pool entries not yet flushed.
    pending_pool: Vec<PendingPoolEntry>,
    /// Index of the statement being processed.
    stmt_index: usize,
    /// Maps (section_index, ldr_instruction_offset) → pool_word_offset.
    pool_map: HashMap<(usize, u32), u32>,
    /// Flushed pools ready for pass2 emission.
    pool_emissions: Vec<PoolEmission>,
    /// Index into pool_emissions for pass2 iteration.
    next_pool_emission: usize,
}

struct PendingPoolEntry {
    expr: Expr,
    line: usize,
    section: usize,
    ldr_offset: u32,
}

struct PoolEmission {
    /// The `.ltorg` statement that emits it, or `None` for the end of the
    /// assembly.
    at: Option<usize>,
    section: usize,
    padding: u32,
    entries: Vec<(Expr, usize, u32)>, // (expr, line, ldr_offset for label resolution)
}

struct SectionBuilder {
    name: String,
    base: u32,
    data: Vec<u8>,
    offset: u32,
    /// Executable section: alignment padding is filled with NOPs.
    code: bool,
}

impl SectionBuilder {
    fn new(name: &str, base: u32, code: bool) -> Self {
        Self {
            name: name.to_string(),
            base,
            data: Vec::new(),
            offset: 0,
            code,
        }
    }

    /// Advance the section by `amount` bytes, rejecting sizes past 2^32.
    fn grow(&mut self, amount: u32, line: usize) -> Result<(), AsmError> {
        self.offset = self
            .offset
            .checked_add(amount)
            .filter(|end| u64::from(self.base) + u64::from(*end) <= u64::from(u32::MAX))
            .ok_or_else(|| {
                AsmError::new(
                    line,
                    format!(
                        "section `{}` would end at or past 2^32 (base {:#010x})",
                        self.name, self.base
                    ),
                )
            })?;
        Ok(())
    }

    /// Address of the next byte to be emitted, including the section base.
    fn addr(&self) -> u32 {
        self.base.wrapping_add(self.offset)
    }
}

pub fn assemble(
    stmts: &[Statement],
    target: ArmTarget,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    for (name, base) in std::iter::once((".text", config.base_address)).chain(
        config
            .section_bases
            .iter()
            .map(|(name, base)| (name.as_str(), *base)),
    ) {
        if !base.is_multiple_of(4) {
            return Err(AsmError::new(
                0,
                format!("{name} base address {base:#010x} must be 4-byte aligned"),
            ));
        }
    }
    check_isa(target.cpu, target.isa, 0)?;

    // Thumb instructions start out in their 16-bit form where one exists.
    // Like LLVM's relaxation, any that turn out not to fit (a branch or
    // literal load whose target is out of range or misaligned) are widened
    // and the layout is redone until it is stable.
    let in_it_block = it_block_members(stmts, target.isa)?;
    let mut widened = HashSet::new();
    loop {
        let mut state = AsmState {
            sections: vec![SectionBuilder::new(
                ".text",
                config.section_base(".text") as u32,
                true,
            )],
            current_section: 0,
            isa: target.isa,
            cpu: target.cpu,
            in_it_block: in_it_block.clone(),
            replacements: HashMap::new(),
            symbols: HashMap::new(),
            symbol_order: Vec::new(),
            globals: Vec::new(),
            equs: HashMap::new(),
            first_equs: HashMap::new(),
            label_equs: HashSet::new(),
            pool_values: HashMap::new(),
            local_labels: HashMap::new(),
            pending_pool: Vec::new(),
            stmt_index: 0,
            pool_map: HashMap::new(),
            pool_emissions: Vec::new(),
            next_pool_emission: 0,
        };

        // Pass 1: collect labels, compute sizes
        pass1(stmts, &mut state, config, &widened)?;

        // A symbol used before it is defined has its first definition; the
        // directives of the second pass then redefine it in order.
        // (Definitions that needed a later label could not be evaluated yet.)
        let mut seen = HashSet::new();
        let known_init: Equs = state
            .first_equs
            .iter()
            .filter_map(|(name, value)| Some((name.clone(), value.clone()?)))
            .collect();
        let mut known = known_init;
        for stmt in stmts {
            let Statement::Directive(Directive::Equ(name, val), _) = stmt else {
                continue;
            };
            if seen.insert(name.clone())
                && state.first_equs.get(name).is_some_and(Option::is_none)
                && !expr_is_position_dependent(val)
                && let Ok(value) =
                    resolve_expr(val, &state.symbols, &known, &state.local_labels, 0, 0, 0)
            {
                let degree = label_degree(val, &state.symbols, &known, 0).unwrap_or_default();
                known.insert(name.clone(), (value, degree.clone()));
                state.first_equs.insert(name.clone(), Some((value, degree)));
            }
        }
        state.equs = std::mem::take(&mut state.first_equs)
            .into_iter()
            .filter_map(|(name, value)| Some((name, value?)))
            .collect();

        loop {
            let before = state.label_equs.len();
            for stmt in stmts {
                if let Statement::Directive(Directive::Equ(name, val), _) = stmt
                    && expr_symbol_any(val, &|symbol| {
                        symbol == "."
                            || state.symbols.contains_key(symbol)
                            || state.label_equs.contains(symbol)
                    })
                {
                    state.label_equs.insert(name.clone());
                }
            }
            if state.label_equs.len() == before {
                break;
            }
        }

        // Reset for pass 2, reserving each section's final size.
        for sec in &mut state.sections {
            if u64::from(sec.offset) > crate::MAX_SECTION_SIZE {
                return Err(AsmError::new(
                    0,
                    format!(
                        "section `{}` is too large to assemble ({} bytes, limit {})",
                        sec.name,
                        sec.offset,
                        crate::MAX_SECTION_SIZE
                    ),
                ));
            }
            sec.data
                .try_reserve_exact(sec.offset as usize)
                .map_err(|_| {
                    AsmError::new(
                        0,
                        format!(
                            "section `{}` is too large to assemble ({} bytes)",
                            sec.name, sec.offset
                        ),
                    )
                })?;
            sec.offset = 0;
        }
        state.current_section = 0;
        state.isa = target.isa;
        state.next_pool_emission = 0;

        // Pass 2: encode
        let widen = pass2(stmts, &mut state, &widened)?;
        if !widen.is_empty() {
            widened.extend(widen);
            continue;
        }

        // Build output
        let symbols = state
            .symbol_order
            .iter()
            .filter_map(|name| {
                let (sec_idx, address) = state.symbols.get(name)?;
                Some(Symbol {
                    name: name.clone(),
                    section_index: *sec_idx,
                    offset: (address - state.sections[*sec_idx].base) as u64,
                    global: state.globals.contains(name),
                })
            })
            .collect();

        let sections = state
            .sections
            .into_iter()
            .map(|sb| Section {
                name: sb.name,
                base_address: sb.base as u64,
                data: sb.data,
            })
            .collect();

        return Ok(AsmOutput { sections, symbols });
    }
}

/// The two-operand spellings of the three-operand instructions, where the
/// destination is also the first source: `add r1, r2` is `add r1, r1, r2`.
/// Thumb's encoders already take most of these; ARM state takes none, and
/// neither takes the shifted register.
fn expand_two_operand(inst: &Instruction, isa: Isa) -> Option<Instruction> {
    use Mnemonic::*;
    let [Operand::Reg(rd), source] = inst.operands.as_slice() else {
        return None;
    };
    let accepted = match inst.mnemonic {
        Add | Adc | Sub | Sbc | Rsb | Rsc | And | Orr | Eor | Bic => {
            matches!(
                source,
                Operand::Reg(_) | Operand::Imm(_) | Operand::Shifted(..)
            )
        }
        Orn => matches!(source, Operand::Shifted(..)),
        Lsl | Lsr | Asr | Ror => matches!(source, Operand::Reg(_) | Operand::Imm(_)),
        Sdiv | Udiv => matches!(source, Operand::Reg(_)),
        _ => false,
    };
    // Thumb's encoders handle the plain register and immediate spellings.
    let thumb_handles = isa == Isa::Thumb
        && !matches!(source, Operand::Shifted(..))
        && !matches!(inst.mnemonic, Sdiv | Udiv);
    // LLVM has no two-operand shifted `add.w`, `sub.w`, `rsb.w` or `orn.w` (nor, in
    // Thumb, any RSC).
    let no_wide_spelling = isa == Isa::Thumb
        && inst.wide
        && matches!(inst.mnemonic, Add | Sub | Rsb | Orn)
        && matches!(source, Operand::Shifted(..));
    if !accepted || thumb_handles || no_wide_spelling || (isa == Isa::Thumb && inst.mnemonic == Rsc)
    {
        return None;
    }
    let mut expanded = inst.clone();
    expanded.operands.insert(1, Operand::Reg(*rd));
    Some(expanded)
}

/// The instruction as assembled: LLVM's replacement if there is one, forced
/// to its 32-bit Thumb form if relaxation widened it.
fn effective_instruction(
    inst: &Instruction,
    index: usize,
    state: &AsmState,
    widened: &HashSet<usize>,
) -> Instruction {
    let normalized = normalize_immediates(inst, state.isa).ok().flatten();
    let inst = normalized.as_ref().unwrap_or(inst);
    let expanded = expand_two_operand(inst, state.isa);
    let mut inst = state
        .replacements
        .get(&index)
        .or(expanded.as_ref())
        .unwrap_or(inst)
        .clone();
    if widened.contains(&index) {
        inst.wide = true;
    }
    // A constant defined after the load or `adr` is an address with a fixup
    // to LLVM, which makes the instruction the 32-bit form.
    if state.isa == Isa::Thumb
        && has_v6t2(state.cpu)
        && matches!(inst.mnemonic, Mnemonic::Ldr | Mnemonic::Adr)
        && let Some(Operand::Expr(expr)) = inst.operands.last()
        && expr_has_symbols(expr)
        && expr_only_constants(expr, &state.symbols, &state.equs)
        && label_degree(expr, &state.symbols, &state.equs, state.current_section)
            .is_some_and(|degree| degree.is_empty())
    {
        inst.wide = true;
    }
    // A difference of labels where an address goes (also through an `.equ`)
    // is something LLVM encodes by its own rules: not accepted.
    if matches!(
        inst.mnemonic,
        Mnemonic::Ldr
            | Mnemonic::Ldrb
            | Mnemonic::Ldrh
            | Mnemonic::Ldrsb
            | Mnemonic::Ldrsh
            | Mnemonic::Pld
            | Mnemonic::Pli
            | Mnemonic::Adr
            | Mnemonic::Vldr
            | Mnemonic::Vstr
            | Mnemonic::Ldrd
            | Mnemonic::Strd
    ) && let Some(Operand::Expr(expr)) = inst.operands.last()
        && expr_symbol_any(expr, &|symbol| {
            symbol == "." || state.symbols.contains_key(symbol) || state.label_equs.contains(symbol)
        })
        && label_degree(expr, &state.symbols, &state.equs, state.current_section)
            .is_some_and(|degree| degree.is_empty())
    {
        // (An operand no instruction takes, so that encoding fails.)
        *inst.operands.last_mut().expect("an operand") = Operand::Reg(0);
    }
    // Inside an IT block the condition of a branch comes from the IT
    // instruction, so it uses the unconditional B encodings (T2/T4).
    if state.isa == Isa::A32 {
        // (A32 has conditions of its own.)
    } else if let Some(&required) = state.in_it_block.get(&index) {
        if inst.mnemonic == Mnemonic::B {
            inst.condition = None;
        } else if inst.condition.is_none() && required == Condition::Al.bits() {
            // Only `it al` lets an instruction go without a condition.
            inst.condition = Some(Condition::Al);
        }
    } else if state.isa == Isa::Thumb
        && inst.condition == Some(Condition::Al)
        && inst.mnemonic != Mnemonic::It
    {
        inst.condition = None;
    }
    inst
}

/// The instructions each IT instruction covers, with the condition each of
/// them must carry.  A branch inside an IT block must be its last
/// instruction, and IT blocks do not nest.
fn it_block_members(stmts: &[Statement], mut isa: Isa) -> Result<HashMap<usize, u8>, AsmError> {
    let mut members = HashMap::new();
    // (first condition, mask, slots left, slots in total)
    let mut block: Option<(u8, u8, u32, u32)> = None;
    for (index, stmt) in stmts.iter().enumerate() {
        let inst = match stmt {
            Statement::Instruction(inst) => inst,
            Statement::Directive(Directive::Thumb | Directive::CodeThumb, _) => {
                isa = Isa::Thumb;
                continue;
            }
            Statement::Directive(Directive::Arm | Directive::CodeArm, _) => {
                isa = Isa::A32;
                continue;
            }
            _ => continue,
        };
        if let Some((first, mask, remaining, total)) = block {
            if inst.mnemonic == Mnemonic::It {
                return Err(AsmError::new(
                    inst.line,
                    "IT: instructions in an IT block must be predicable",
                ));
            }
            let slot = total - remaining;
            let required = if slot == 0 || (mask >> (4 - slot)) & 1 == first & 1 {
                first
            } else {
                first ^ 1
            };
            members.insert(index, required);
            block = (remaining > 1).then_some((first, mask, remaining - 1, total));
            if remaining > 1 && ends_basic_block(inst, isa) {
                return Err(AsmError::new(
                    inst.line,
                    "a branch must be outside an IT block or its last instruction",
                ));
            }
        } else if inst.mnemonic == Mnemonic::It
            && let ([Operand::Imm(mask)], Some(condition)) =
                (inst.operands.as_slice(), inst.condition)
        {
            let mask = *mask as u8 & 0xF;
            let total = 4 - mask.trailing_zeros().min(4);
            block = Some((condition.bits(), mask, total, total));
        }
    }
    Ok(members)
}

/// Whether `inst` is a branch or otherwise writes the program counter, which
/// LLVM only allows as the last instruction of an IT block.
fn ends_basic_block(inst: &Instruction, isa: Isa) -> bool {
    use Mnemonic::*;
    match inst.mnemonic {
        B | Bl | Bx | Blx | Cbz | Cbnz | Tbb | Tbh | Eret | Bxj => true,
        // LLVM treats the others as terminators in one state only.
        Svc => isa == Isa::A32,
        Smc => isa == Isa::Thumb,
        Rfe | Rfeia | Rfeib | Rfeda | Rfedb => true,
        // (`ldr pc, =value` is accepted by LLVM anywhere in a block.)
        Ldr if matches!(inst.operands.get(1), Some(Operand::Pool(_))) => false,
        Mov | Add | Ldr | Sub | Mvn | And | Orr | Eor | Bic | Adc | Sbc | Rsb | Lsl | Lsr | Asr
        | Ror => matches!(inst.operands.first(), Some(Operand::Reg(15))),
        // Loads of a register list that includes PC (stores of PC are not
        // branches).
        Pop | Ldm | Ldmia | Ldmfd | Ldmib | Ldmda | Ldmdb | Ldmea => {
            inst.operands.iter().any(|operand| match operand {
                Operand::RegList(mask) => mask & (1 << 15) != 0,
                _ => false,
            })
        }
        _ => false,
    }
}

/// Rejects a Thumb instruction whose condition does not fit where it is: a
/// condition outside an IT block (except on `b`, which encodes its own), or
/// one that is not the condition the IT instruction gave its slot.
fn check_it_condition(
    inst: &Instruction,
    required: Option<u8>,
    isa: Isa,
    cpu: Cpu,
) -> Result<(), AsmError> {
    use Mnemonic::*;
    let name = inst.mnemonic.name();
    let fail = |message: String| Err(AsmError::new(inst.line, format!("{name}: {message}")));
    if inst.mnemonic == It {
        return Ok(());
    }
    let condition = inst.condition.filter(|c| *c != Condition::Al);
    if condition.is_some() && inst.mnemonic == Bkpt {
        return fail("instruction is not predicable, but a condition code was specified".into());
    }
    match required {
        Some(required) => {
            if matches!(inst.mnemonic, Cbz | Cbnz) || arch::not_allowed_in_it_block(inst, isa) {
                return fail("instructions in an IT block must be predicable".into());
            }
            let got = inst.condition.map_or(Condition::Al.bits(), Condition::bits);
            if got != required && inst.mnemonic != Bkpt {
                return fail(format!(
                    "incorrect condition in IT block; got '{}', but expected '{}'",
                    condition_name(got),
                    condition_name(required)
                ));
            }
        }
        None => {
            if condition.is_some() && inst.mnemonic != B {
                return if cpu == Cpu::Arm7Tdmi {
                    fail("conditional execution is not supported in Thumb-1".into())
                } else {
                    fail("predicated instructions must be in an IT block".into())
                };
            }
        }
    }
    Ok(())
}

fn condition_name(bits: u8) -> &'static str {
    const NAMES: [&str; 16] = [
        "eq", "ne", "hs", "lo", "mi", "pl", "vs", "vc", "hi", "ls", "ge", "lt", "gt", "le", "al",
        "nv",
    ];
    NAMES[usize::from(bits & 0xF)]
}

fn pass1(
    stmts: &[Statement],
    state: &mut AsmState,
    config: &AsmConfig,
    widened: &HashSet<usize>,
) -> Result<(), AsmError> {
    for (index, stmt) in stmts.iter().enumerate() {
        state.stmt_index = index;
        match stmt {
            Statement::Label(name, line) => {
                let sec = &state.sections[state.current_section];
                let address = sec.addr();
                if let Ok(n) = name.parse::<u32>() {
                    // Numeric (local) label — can be defined multiple times
                    state
                        .local_labels
                        .entry(n)
                        .or_default()
                        .push((state.current_section, address));
                } else if state
                    .symbols
                    .insert(name.clone(), (state.current_section, address))
                    .is_some()
                {
                    return Err(AsmError::new(
                        *line,
                        format!("symbol `{name}` is already defined"),
                    ));
                } else {
                    state.symbol_order.push(name.clone());
                }
            }
            Statement::Instruction(inst) => {
                let normalized = normalize_immediates(inst, state.isa)?;
                let inst = normalized.as_ref().unwrap_or(inst);
                let expanded = expand_two_operand(inst, state.isa);
                let inst = expanded.as_ref().unwrap_or(inst);
                check_shift_instruction(inst, state.isa)?;
                arch::check_architecture(inst, state.isa, state.cpu)?;
                // An IT block carries over a switch to ARM state, where its
                // instructions still need their slot's condition.
                // `ite al` and the like are unpredictable in Thumb state; ARM
                // state takes (and ignores) them.
                if state.isa == Isa::Thumb
                    && inst.mnemonic == Mnemonic::It
                    && inst.condition == Some(Condition::Al)
                    && matches!(inst.operands.as_slice(), [Operand::Imm(mask)] if mask.count_ones() > 1)
                {
                    return Err(AsmError::new(
                        inst.line,
                        "IT: unpredictable IT predicate sequence",
                    ));
                }
                let slot = state.in_it_block.get(&index).copied();
                if state.isa == Isa::Thumb || slot.is_some() {
                    check_it_condition(inst, slot, state.isa, state.cpu)?;
                }
                // An `al` outside an IT block is no condition at all.
                let unconditional;
                let inst = if state.isa == Isa::Thumb
                    && inst.condition == Some(Condition::Al)
                    && inst.mnemonic != Mnemonic::It
                    && !state.in_it_block.contains_key(&index)
                {
                    unconditional = Instruction {
                        condition: None,
                        ..inst.clone()
                    };
                    &unconditional
                } else {
                    inst
                };
                let replacement = thumb_expression_target(inst, state.isa, slot.is_some())?
                    .or_else(|| ldr_constant_replacement(inst, state))
                    .or_else(|| nop_replacement(inst, state.isa, state.cpu))
                    .or_else(|| llvm_alias(inst, state.isa, state.cpu));
                // LLVM has no wide `ldr.w pc, =value`: only the narrow
                // spelling (or a constant that becomes a move) assembles.
                if replacement.is_none()
                    && state.isa == Isa::Thumb
                    && inst.wide
                    && inst.mnemonic == Mnemonic::Ldr
                    && matches!(
                        inst.operands.as_slice(),
                        [Operand::Reg(15), Operand::Pool(_)]
                    )
                {
                    return Err(AsmError::new(
                        inst.line,
                        "LDR: `ldr.w pc, =value` is not an instruction",
                    ));
                }
                let size = if let Some(replacement) = replacement {
                    state.replacements.insert(index, replacement);
                    let inst = effective_instruction(inst, index, state, widened);
                    instruction_size(&inst, state.isa)
                } else {
                    // Register literal pool entries before computing size
                    if let [_, Operand::Pool(expr)] = inst.operands.as_slice() {
                        let sec = state.current_section;
                        let offset = state.sections[sec].addr();
                        state.pending_pool.push(PendingPoolEntry {
                            expr: expr.clone(),
                            line: inst.line,
                            section: sec,
                            ldr_offset: offset,
                        });
                    }
                    let inst = effective_instruction(inst, index, state, widened);
                    instruction_size(&inst, state.isa)
                };
                // In ARM state IT assembles to nothing.
                let size = if state.isa == Isa::A32 && inst.mnemonic == Mnemonic::It {
                    0
                } else {
                    size
                };
                state.sections[state.current_section].grow(size, inst.line)?;
            }
            Statement::Directive(dir, line) => {
                handle_directive_pass1(dir, *line, state, config)?;
            }
        }
    }
    // Auto-flush remaining pool entries at end of assembly
    flush_pool(state, 0, false)
}

/// Reject an instruction set the CPU does not have (M-profile cores have no
/// ARM state).
/// Whether the instruction encodes as written (ignoring symbol values).
fn encodes(inst: &Instruction, isa: Isa) -> bool {
    encode_instruction_inner(
        inst,
        isa,
        0,
        &HashMap::new(),
        &HashMap::new(),
        &HashMap::new(),
        0,
    )
    .is_ok()
}

/// The instructions LLVM assembles in place of what was written: the
/// complementary data-processing instruction when only the negated or
/// inverted immediate encodes (`add` #-1 is `sub` #1, `mov` #-1 is `mvn` #0,
/// `and` with `bic`, `adc` with `sbc`, `cmp` with `cmn`, `orr` with `orn`),
/// `movw`/`addw`/`subw` for 16-bit and 12-bit immediates, `ror` #0 as `mov`,
/// and a few 16-bit Thumb forms.
/// The spellings LLVM reads as something else: a single register naming a
/// register pair (`ldrd r0, [r1]` is `ldrd r0, r1, [r1]`), Thumb `ldmea` as
/// `ldmdb`, and a bare offset as a PC-relative one (`adr r0, #8` is
/// `add r0, pc, #8`, `ldr r0, #8` is `ldr r0, [pc, #8]`).
fn literal_and_pair_aliases(inst: &Instruction, isa: Isa) -> Option<Instruction> {
    use Mnemonic::*;
    let replace = |mnemonic: Mnemonic, operands: Vec<Operand>| {
        Some(Instruction {
            mnemonic,
            operands,
            ..inst.clone()
        })
    };
    match (inst.mnemonic, inst.operands.as_slice()) {
        // (There is no `.w` spelling of these in Thumb, and Rt2 = SP is no pair.)
        (Ldrd | Strd | Ldrexd, [Operand::Reg(rt @ 0..=11), memory @ Operand::Memory { .. }])
            if !(isa == Isa::Thumb && inst.wide)
            // (A register offset after the access has no shorthand.)
            && !matches!(
                memory,
                Operand::Memory {
                    offset: MemOffset::Reg(..),
                    pre_index: false,
                    ..
                }
            ) =>
        {
            replace(
                inst.mnemonic,
                vec![Operand::Reg(*rt), Operand::Reg(rt + 1), memory.clone()],
            )
        }
        (
            Strexd,
            [
                status,
                Operand::Reg(rt @ 0..=11),
                memory @ Operand::Memory { .. },
            ],
        ) if !(isa == Isa::Thumb && inst.wide) => replace(
            Strexd,
            vec![
                status.clone(),
                Operand::Reg(*rt),
                Operand::Reg(rt + 1),
                memory.clone(),
            ],
        ),
        (Ldmea, _) if isa == Isa::Thumb => replace(Ldmdb, inst.operands.clone()),
        (Adr, [rd @ Operand::Reg(_), Operand::Imm(offset)]) => {
            let pc = Operand::Reg(15);
            // The 16-bit ADR is kept as it is: the Thumb encoder reads the offset.
            let narrow = !inst.wide
                && matches!(rd, Operand::Reg(0..=7))
                && offset % 4 == 0
                && (0..=1020).contains(offset);
            if isa == Isa::Thumb && narrow {
                return None;
            }
            let (add, sub) = if isa == Isa::A32 {
                (Add, Sub)
            } else {
                (Addw, Subw)
            };
            match offset.checked_neg() {
                _ if *offset == NEGATIVE_ZERO => {
                    replace(sub, vec![rd.clone(), pc, Operand::Imm(0)])
                }
                Some(magnitude) if *offset < 0 => {
                    replace(sub, vec![rd.clone(), pc, Operand::Imm(magnitude)])
                }
                _ => replace(add, vec![rd.clone(), pc, Operand::Imm(*offset)]),
            }
        }
        (Ldr | Ldrb | Ldrh | Ldrsb | Ldrsh, [rt @ Operand::Reg(_), Operand::Imm(offset)])
            if isa == Isa::Thumb =>
        {
            let offset = if *offset == NEGATIVE_ZERO {
                i32::MIN
            } else {
                i32::try_from(*offset).ok()?
            };
            replace(
                inst.mnemonic,
                vec![
                    rt.clone(),
                    Operand::Memory {
                        base: 15,
                        offset: MemOffset::Imm(offset),
                        pre_index: true,
                        writeback: false,
                    },
                ],
            )
        }
        _ => None,
    }
}

fn llvm_alias(inst: &Instruction, isa: Isa, cpu: Cpu) -> Option<Instruction> {
    use Mnemonic::*;
    // BKPT's immediate defaults to 0.
    if inst.mnemonic == Bkpt && inst.operands.is_empty() {
        return Some(Instruction {
            operands: vec![Operand::Imm(0)],
            ..inst.clone()
        });
    }
    if let Some(alias) = literal_and_pair_aliases(inst, isa) {
        return Some(alias);
    }
    // `mov Rd, Rm, lsl Rs` is `lsl Rd, Rm, Rs` (and likewise for the other
    // shifts).
    if isa == Isa::Thumb
        && inst.mnemonic == Mov
        && let [Operand::Reg(rd), Operand::Shifted(rm, shift, amount)] = inst.operands.as_slice()
        && let Operand::Reg(rs) = amount.as_ref()
        && let Some(mnemonic) = match shift {
            ShiftType::Lsl => Some(Lsl),
            ShiftType::Lsr => Some(Lsr),
            ShiftType::Asr => Some(Asr),
            ShiftType::Ror => Some(Ror),
            ShiftType::Rrx => None,
        }
    {
        let shift = Instruction {
            mnemonic,
            operands: vec![Operand::Reg(*rd), Operand::Reg(*rm), Operand::Reg(*rs)],
            ..inst.clone()
        };
        // (Before Thumb-2, `movs rd, rm, lsl rs` stays the three-register
        // form, which has no 16-bit encoding; `lsls rd, rs` is the spelling.)
        if isa == Isa::Thumb && !has_v6t2(cpu) {
            return Some(shift);
        }
        return llvm_alias(&shift, isa, cpu).or(Some(shift));
    }
    if isa == Isa::Thumb && !has_v6t2(cpu) {
        // The 16-bit ADD (register) with a high register, whose Rd may be
        // either source.
        if let (Add, [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)]) =
            (inst.mnemonic, inst.operands.as_slice())
            && !inst.set_flags
            && !inst.wide
            && inst.condition.is_none()
            && (*rd > 7 || *rn > 7 || *rm > 7)
            && (rd == rn || rd == rm)
        {
            let other = if rd == rn { rm } else { rn };
            return Some(Instruction {
                operands: vec![Operand::Reg(*rd), Operand::Reg(*other)],
                ..inst.clone()
            });
        }
        // The 16-bit data-processing forms take Rd as their first source,
        // for the commutative ones either of the two.
        let low = |operand: &Operand| matches!(operand, Operand::Reg(r) if *r <= 7);
        let flags_match = inst.set_flags && inst.condition.is_none() && !inst.wide;
        if flags_match {
            match (inst.mnemonic, inst.operands.as_slice()) {
                (Lsl | Lsr | Asr | Ror | And | Orr | Eor | Adc, [rd, rn, rm])
                    if low(rd) && low(rn) && low(rm) && rd == rn =>
                {
                    return Some(Instruction {
                        operands: vec![rd.clone(), rm.clone()],
                        ..inst.clone()
                    });
                }
                (And | Orr | Eor | Adc, [rd, rn, rm])
                    if low(rd) && low(rn) && low(rm) && rd == rm =>
                {
                    return Some(Instruction {
                        operands: vec![rd.clone(), rn.clone()],
                        ..inst.clone()
                    });
                }
                // SUBS Rdn, Rm is SUBS Rd, Rn, Rm with Rn = Rd.
                (Sub, [rd, rm]) if low(rd) && low(rm) => {
                    return Some(Instruction {
                        operands: vec![rd.clone(), rd.clone(), rm.clone()],
                        ..inst.clone()
                    });
                }
                // RSBS Rd, Rm, #0 is NEGS.
                (Rsb, [rd, rm, Operand::Imm(0)]) if low(rd) && low(rm) => {
                    return Some(Instruction {
                        mnemonic: Neg,
                        operands: vec![rd.clone(), rm.clone()],
                        ..inst.clone()
                    });
                }
                _ => {}
            }
        }
        // ADD SP, #-imm is SUB SP, #imm.
        if let (Add, [Operand::Reg(13), .., Operand::Imm(imm @ -508..=-1)]) =
            (inst.mnemonic, inst.operands.as_slice())
            && !inst.set_flags
            && imm % 4 == 0
            && matches!(
                inst.operands.as_slice(),
                [_, Operand::Imm(_)] | [_, Operand::Reg(13), _]
            )
        {
            let mut operands = inst.operands.clone();
            *operands.last_mut()? = Operand::Imm(-imm);
            return Some(Instruction {
                mnemonic: Sub,
                operands,
                ..inst.clone()
            });
        }
        // ADDS/SUBS Rd, Rn, #-imm is the other one with #imm.
        if let (
            Add | Sub,
            [
                Operand::Reg(0..=7),
                Operand::Reg(0..=7),
                Operand::Imm(imm @ -7..=-1),
            ],
        ) = (inst.mnemonic, inst.operands.as_slice())
            && inst.set_flags
            && !inst.wide
            && inst.condition.is_none()
            && inst.operands[0] != inst.operands[1]
        {
            let mut operands = inst.operands.clone();
            *operands.last_mut()? = Operand::Imm(-imm);
            return Some(Instruction {
                mnemonic: if inst.mnemonic == Add { Sub } else { Add },
                operands,
                ..inst.clone()
            });
        }
        // SUBS Rd, #-imm is the 16-bit ADDS.
        if let (Sub, [Operand::Reg(rd @ 0..=7), Operand::Imm(imm @ -255..=-1)]) =
            (inst.mnemonic, inst.operands.as_slice())
            && inst.set_flags
            && !(-7..=-2).contains(imm)
            && thumb::thumb_expand_imm_encoding(*imm as u32).is_none()
        {
            return Some(Instruction {
                mnemonic: Add,
                operands: vec![Operand::Reg(*rd), Operand::Imm(-imm)],
                ..inst.clone()
            });
        }
        return None;
    }
    let replace = |mnemonic: Mnemonic, operands: Vec<Operand>| {
        Some(Instruction {
            mnemonic,
            operands,
            ..inst.clone()
        })
    };
    let reg_low = |operand: &Operand| matches!(operand, Operand::Reg(r) if *r <= 7);
    let narrow_context = (inst.set_flags != inst.condition.is_some()) && !inst.wide;

    // Register forms.
    match (inst.mnemonic, inst.operands.as_slice()) {
        // ROR #0 is MOV (the encoding of ROR #0 means RRX), and so in ARM
        // state are LSR #0 and ASR #0 (whose encodings mean a shift by 32).
        (Ror, [rd, rm, Operand::Imm(0)]) => return replace(Mov, vec![rd.clone(), rm.clone()]),
        (Lsr | Asr, [rd, rm, Operand::Imm(0)]) if isa == Isa::A32 => {
            return replace(Mov, vec![rd.clone(), rm.clone()]);
        }
        // ADD Rdn, Rdn, Rm without flags has a 16-bit form.
        // (ADD is commutative, so Rd may equal either source.)
        (Add, [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)])
            if isa == Isa::Thumb
                && !inst.set_flags
                && !inst.wide
                // Inside an IT block the low-register form is the 16-bit
                // ADDS-style Rd, Rn, Rm (which LLVM prefers); only the high
                // registers need the hi-register form.
                && (inst.condition.is_none() || [rd, rn, rm].iter().any(|r| **r > 7))
                && (rd == rn || rd == rm) =>
        {
            let other = if rd == rn { rm } else { rn };
            return replace(Add, vec![Operand::Reg(*rd), Operand::Reg(*other)]);
        }
        // RSBS Rd, Rm, #0 is the 16-bit NEGS.
        (Rsb, [rd, rm, Operand::Imm(0)])
            if isa == Isa::Thumb && narrow_context && reg_low(rd) && reg_low(rm) =>
        {
            return replace(Neg, vec![rd.clone(), rm.clone()]);
        }
        _ => {}
    }

    // 16-bit Thumb data-processing forms, which set the flags exactly when
    // outside an IT block.
    let flags_match_it = inst.set_flags == inst.condition.is_none();
    if isa == Isa::Thumb && !inst.wide && flags_match_it {
        match (inst.mnemonic, inst.operands.as_slice()) {
            // SUBS Rdn, Rm is SUBS Rd, Rn, Rm with Rn = Rd.
            (Sub, [rd, rm]) if reg_low(rd) && reg_low(rm) => {
                return replace(Sub, vec![rd.clone(), rd.clone(), rm.clone()]);
            }
            // Register shifts and the commutative ALU operations take
            // Rd as their first source.
            (Lsl | Lsr | Asr | Ror | And | Orr | Eor | Adc, [rd, rn, rm])
                if reg_low(rd) && reg_low(rn) && reg_low(rm) && rd == rn =>
            {
                return replace(inst.mnemonic, vec![rd.clone(), rm.clone()]);
            }
            (And | Orr | Eor | Adc, [rd, rn, rm])
                if reg_low(rd) && reg_low(rn) && reg_low(rm) && rd == rm =>
            {
                return replace(inst.mnemonic, vec![rd.clone(), rn.clone()]);
            }
            // MOVS Rd, Rm, <shift> #n is the 16-bit shift by immediate.
            (Mov, [rd, Operand::Shifted(rm, shift, amount)])
                if reg_low(rd)
                    && *rm <= 7
                    && matches!(shift, ShiftType::Lsl | ShiftType::Lsr | ShiftType::Asr) =>
            {
                if let Operand::Imm(n) = amount.as_ref() {
                    let mnemonic = match shift {
                        ShiftType::Lsl => Lsl,
                        ShiftType::Lsr => Lsr,
                        _ => Asr,
                    };
                    return replace(
                        mnemonic,
                        vec![rd.clone(), Operand::Reg(*rm), Operand::Imm(*n)],
                    );
                }
            }
            _ => {}
        }
    }

    let Some(Operand::Imm(value)) = inst.operands.last() else {
        return None;
    };
    // As in LLVM, only the low 32 bits of the immediate count.
    let bits = *value as u32;
    let signed = bits as i32;
    let fits = |v: u32| match isa {
        Isa::A32 => a32::encode_imm12(v).is_some(),
        Isa::Thumb => thumb::thumb_expand_imm_encoding(v).is_some(),
    };
    let with_imm = |mnemonic: Mnemonic, imm: u32| {
        let mut operands = inst.operands.clone();
        *operands.last_mut().unwrap() = Operand::Imm(i64::from(imm));
        replace(mnemonic, operands)
    };
    let flip = |m: Mnemonic| match m {
        Add => Sub,
        Sub => Add,
        Adc => Sbc,
        Sbc => Adc,
        And => Bic,
        Bic => And,
        Orr => Orn,
        Orn => Orr,
        Cmp => Cmn,
        Cmn => Cmp,
        Mov => Mvn,
        Mvn => Mov,
        other => other,
    };
    let negated = bits.wrapping_neg();
    let inverted = !bits;

    if isa == Isa::Thumb
        && matches!(inst.mnemonic, Addw | Subw)
        && (-4095..=-1).contains(&signed)
        && !(inst.mnemonic == Subw && inst.operands.len() == 2)
    {
        // LLVM has the SUBW alias of `addw rd, rn, #-imm` only for a base
        // that is neither SP nor PC (but `addw sp, sp, #-imm` exists).
        if inst.mnemonic == Addw
            && matches!(
                inst.operands.as_slice(),
                [rd, Operand::Reg(13 | 15), _] if *rd != Operand::Reg(13) || inst.operands[1] != Operand::Reg(13)
            )
        {
            return None;
        }
        let other = if inst.mnemonic == Addw { Subw } else { Addw };
        return with_imm(other, negated);
    }
    // LLVM has no negated-immediate alias for the two-operand `sub rd, #imm`
    // (only the flag-setting 16-bit form turns into `adds`, and only when the
    // immediate is no modified immediate as it stands).
    if isa == Isa::Thumb
        && inst.mnemonic == Sub
        && matches!(inst.operands.as_slice(), [Operand::Reg(_), Operand::Imm(_)])
        && signed < 0
        && (!inst.set_flags || fits(bits))
    {
        return None;
    }
    if isa == Isa::Thumb && matches!(inst.mnemonic, Add | Sub) {
        let rn = match inst.operands.as_slice() {
            [_, Operand::Reg(rn), _] | [Operand::Reg(rn), _] => *rn,
            _ => return None,
        };
        if !inst.set_flags {
            // An explicit .W form keeps an immediate that encodes as written.
            if inst.wide && fits(bits) {
                return None;
            }
            // Small negative immediates use the other instruction.
            let (mnemonic, imm) = if (-4095..=-1).contains(&signed) {
                (flip(inst.mnemonic), negated)
            } else {
                (inst.mnemonic, bits)
            };
            let wide_form = if mnemonic == Add { Addw } else { Subw };
            // ADD with PC is always ADR.W (ADDW); SUB with PC uses SUB.W
            // when the immediate allows.
            if rn == 15 && mnemonic == Add && inst.mnemonic == Add {
                return with_imm(wide_form, imm);
            }
            let mut candidate = with_imm(mnemonic, imm)?;
            // `sub rd, sp, #-imm` is the 32-bit ADD, not `add rd, sp, #imm`.
            if inst.mnemonic == Sub
                && mnemonic == Add
                && matches!(inst.operands.as_slice(), [Operand::Reg(rd), Operand::Reg(13), _] if *rd != 13)
            {
                candidate.wide = true;
            }
            if encodes(&candidate, isa) {
                return (mnemonic != inst.mnemonic).then_some(candidate);
            }
            // `.w` never falls back to the 12-bit immediate forms.
            if imm <= 0xFFF && !inst.wide {
                return with_imm(wide_form, imm);
            }
            if fits(imm.wrapping_neg()) {
                return with_imm(flip(mnemonic), imm.wrapping_neg());
            }
            return None;
        }
        // 16-bit ADDS/SUBS forms with a negated immediate.
        let three_low =
            matches!(inst.operands.as_slice(), [rd, rn, _] if reg_low(rd) && reg_low(rn));
        let two_low = matches!(inst.operands.as_slice(), [rd, _] if reg_low(rd));
        if !inst.wide
            // (Inside an IT block the flag-setting form is 32-bit, which
            // keeps an immediate that encodes as written, such as -1.)
            && inst.condition.is_none()
            && ((three_low && (-7..=-1).contains(&signed))
                || (two_low && inst.mnemonic == Sub && (-255..=-8).contains(&signed)))
        {
            return with_imm(flip(inst.mnemonic), negated);
        }
        // (Not for the two-operand SUBS, which has no wide alias.)
        if !encodes(inst, isa)
            && fits(negated)
            && !(inst.mnemonic == Sub && inst.operands.len() == 2)
        {
            return with_imm(flip(inst.mnemonic), negated);
        }
        return None;
    }

    // A Thumb MOV without flags or .W uses MOVW for 256..=65535, even when
    // the value is also a modified immediate.
    if isa == Isa::Thumb
        && inst.mnemonic == Mov
        && !inst.set_flags
        && !inst.wide
        && (256..=0xFFFF).contains(value)
    {
        return with_imm(Movw, bits);
    }
    if fits(bits) {
        return None;
    }
    // Of the aliases that change the operation, an explicit `.w` keeps only
    // AND/BIC (LLVM rejects `mov.w r0, #-2`, `orr.w r0, r1, #-2`, `cmp.w r0,
    // #-4096` and the like).
    if isa == Isa::Thumb && inst.wide && !matches!(inst.mnemonic, And | Bic) {
        return None;
    }
    // LLVM has no inverted or negated alias of these for SP or PC (`mov sp,
    // #-2`, `cmp pc, #-2`), which would be unpredictable instructions.
    // (`mov sp, #imm16` is still MOVW.)
    if matches!(inst.mnemonic, Mov | Mvn | Cmp | Cmn)
        && matches!(inst.operands.first(), Some(Operand::Reg(13 | 15)))
        && !(inst.mnemonic == Mov
            && !inst.set_flags
            && has_v6t2(cpu)
            && (0..=0xFFFF).contains(value))
    {
        return None;
    }
    match inst.mnemonic {
        // The CMN alias of CMP is the 32-bit T2 encoding.
        Cmn if isa == Isa::Thumb && fits(negated) => with_imm(Cmp, negated).map(|mut cmp| {
            cmp.wide = true;
            cmp
        }),
        Add | Sub | Cmp | Cmn if fits(negated) => with_imm(flip(inst.mnemonic), negated),
        Adc | Sbc | And | Bic if fits(inverted) => with_imm(flip(inst.mnemonic), inverted),
        Orr | Orn if isa == Isa::Thumb && fits(inverted) => with_imm(flip(inst.mnemonic), inverted),
        // (Thumb has no flag-setting `mov` alias, but `mvns` does have one.)
        Mov | Mvn
            if (isa == Isa::A32 || !inst.set_flags || inst.mnemonic == Mvn) && fits(inverted) =>
        {
            with_imm(flip(inst.mnemonic), inverted)
        }
        Mov if !inst.set_flags && has_v6t2(cpu) && (0..=0xFFFF).contains(value) => {
            with_imm(Movw, bits)
        }
        _ => None,
    }
}

/// Before the ARMv6K/ARMv6T2 NOP hint, LLVM encodes `nop` as `mov r0, r0`
/// (ARM) or `mov r8, r8` (Thumb).
fn nop_replacement(inst: &Instruction, isa: Isa, cpu: Cpu) -> Option<Instruction> {
    if inst.mnemonic != Mnemonic::Nop || has_v6t2(cpu) || !inst.operands.is_empty() {
        return None;
    }
    let reg = Operand::Reg(if isa == Isa::Thumb { 8 } else { 0 });
    Some(Instruction {
        mnemonic: Mnemonic::Mov,
        set_flags: false,
        operands: vec![reg.clone(), reg],
        ..inst.clone()
    })
}

fn check_isa(cpu: Cpu, isa: Isa, line: usize) -> Result<(), AsmError> {
    if isa == Isa::A32 && cpu == Cpu::CortexM4 {
        return Err(AsmError::new(
            line,
            format!("{} does not support ARM mode", cpu.name()),
        ));
    }
    Ok(())
}

/// Whether the CPU implements ARMv6T2 or later (MOVW and Thumb-2).
/// Rejects a single-register load or store that writes back to its own
/// transfer register, which is unpredictable and which LLVM rejects.
/// `regs` are the transfer registers; `pre_index` and `writeback` are the
/// addressing mode (post-indexed forms always write back).
pub(super) fn check_writeback_base(
    line: usize,
    regs: &[Reg],
    base: Reg,
    pre_index: bool,
    writeback: bool,
) -> Result<(), AsmError> {
    if (!pre_index || writeback) && regs.contains(&base) {
        return Err(AsmError::new(
            line,
            "unpredictable instruction: the base register is also a transfer register \
             of an instruction that writes back",
        ));
    }
    Ok(())
}

/// A32 LDRD/STRD need an even first register and the next one second.
pub(super) fn check_dual_registers(line: usize, rt: Reg, rt2: Reg) -> Result<(), AsmError> {
    if !rt.is_multiple_of(2) || rt == 14 || rt2 != rt + 1 {
        return Err(AsmError::new(
            line,
            "LDRD/STRD: registers must be an even-numbered register and its successor, \
             not LR/PC",
        ));
    }
    Ok(())
}

fn has_v6t2(cpu: Cpu) -> bool {
    cpu != Cpu::Arm7Tdmi
}

/// The replacement LLVM uses for `ldr Rt, =constant` when the constant is
/// known at that point and fits a move: `mov` or `mvn` with a modified
/// immediate, or `movw` for 16-bit values on ARMv6T2 and later.  Other
/// constants, symbols, SP and PC use the literal pool.
/// Immediates of data processing: ARM state encodes `#-0` as 0, as LLVM
/// does.  Thumb state would encode it as 0x80000000, which is not what the
/// source says, so it is an error there.  `adr` takes offsets of 32 bits at
/// most (LLVM truncates the rest to 0).
fn normalize_immediates(inst: &Instruction, isa: Isa) -> Result<Option<Instruction>, AsmError> {
    use Mnemonic::*;
    if inst.mnemonic == Adr
        && let [_, Operand::Imm(offset)] = inst.operands.as_slice()
        && *offset != NEGATIVE_ZERO
        && !(i64::from(i32::MIN) + 1..=i64::from(i32::MAX)).contains(offset)
    {
        return Err(AsmError::new(inst.line, "ADR: offset out of range"));
    }
    if !inst.operands.contains(&Operand::Imm(NEGATIVE_ZERO)) {
        return Ok(None);
    }
    // Where LLVM's encoding of `#-0` has the meaning of 0: the barriers and
    // the bit-field positions, and the 16-bit forms of ADD and SUB with SP.
    let stack_pointer_form = isa == Isa::Thumb
        && !inst.wide
        && !inst.set_flags
        && matches!(
            (inst.mnemonic, inst.operands.as_slice()),
            (Add | Sub, [Operand::Reg(13), Operand::Imm(_)])
                | (
                    Add | Sub,
                    [Operand::Reg(13), Operand::Reg(13), Operand::Imm(_)]
                )
                | (
                    Add,
                    [Operand::Reg(0..=7), Operand::Reg(13), Operand::Imm(_)]
                )
        );
    if stack_pointer_form || matches!(inst.mnemonic, Dmb | Dsb | Isb | Bfc | Bfi) {
        let mut inst = inst.clone();
        if let Some(last) = inst
            .operands
            .iter_mut()
            .find(|o| **o == Operand::Imm(NEGATIVE_ZERO))
        {
            *last = Operand::Imm(0);
        }
        return Ok(Some(inst));
    }
    if !matches!(
        inst.mnemonic,
        Add | Adc
            | And
            | Bic
            | Cmn
            | Cmp
            | Eor
            | Mov
            | Mvn
            | Orn
            | Orr
            | Rsb
            | Rsc
            | Sbc
            | Sub
            | Teq
            | Tst
            | Addw
            | Subw
    ) {
        return Ok(None);
    }
    if isa == Isa::Thumb {
        return Err(AsmError::new(
            inst.line,
            "#-0 is not supported here; write #0",
        ));
    }
    let mut inst = inst.clone();
    if let Some(last) = inst.operands.last_mut() {
        *last = Operand::Imm(0);
    }
    Ok(Some(inst))
}

/// A Thumb branch or `adr` to `symbol + offset` (anything but a bare symbol
/// or label) is always the 32-bit encoding in LLVM, which resolves the
/// distance late; the 16-bit conditional forms and `cbz` cannot take it.
fn thumb_expression_target(
    inst: &Instruction,
    isa: Isa,
    in_it_block: bool,
) -> Result<Option<Instruction>, AsmError> {
    use Mnemonic::*;
    if isa != Isa::Thumb {
        return Ok(None);
    }
    // `ldr r0, [pc]` is the 32-bit load (`[pc, #0]` is the 16-bit one).
    if inst.mnemonic == Ldr
        && !inst.wide
        && !inst.explicit_zero_offset
        && matches!(
            inst.operands.as_slice(),
            [
                Operand::Reg(_),
                Operand::Memory {
                    base: 15,
                    offset: MemOffset::Imm(0),
                    pre_index: true,
                    writeback: false
                }
            ]
        )
    {
        return Ok(Some(Instruction {
            wide: true,
            narrow: false,
            ..inst.clone()
        }));
    }
    let compound = match inst.operands.as_slice() {
        [Operand::Expr(expr)] | [Operand::Reg(_), Operand::Expr(expr)] => {
            !matches!(expr, Expr::Symbol(_) | Expr::LocalLabel(..) | Expr::Num(_))
        }
        _ => false,
    };
    if !compound {
        return Ok(None);
    }
    match inst.mnemonic {
        B if inst.condition.is_some_and(|c| c != Condition::Al) && !in_it_block => Err(
            AsmError::new(inst.line, "B: conditional branch target out of range"),
        ),
        Cbz | Cbnz => Err(AsmError::new(
            inst.line,
            format!("{}: branch target out of range", inst.mnemonic.name()),
        )),
        B | Adr | Ldr if !inst.wide => Ok(Some(Instruction {
            wide: true,
            narrow: false,
            ..inst.clone()
        })),
        _ => Ok(None),
    }
}

fn ldr_constant_replacement(inst: &Instruction, state: &AsmState) -> Option<Instruction> {
    let [Operand::Reg(rt), Operand::Pool(Expr::Num(value))] = inst.operands.as_slice() else {
        return None;
    };
    if inst.mnemonic != Mnemonic::Ldr || matches!(rt, 13 | 15) {
        return None;
    }
    // As in LLVM, only the low 32 bits of the constant count.
    let value = *value as u32;
    let fits = |value: u32| match state.isa {
        Isa::A32 => a32::encode_imm12(value).is_some(),
        Isa::Thumb => thumb::thumb_expand_imm_encoding(value).is_some(),
    };
    if state.isa == Isa::Thumb && !has_v6t2(state.cpu) {
        return None;
    }
    let (mnemonic, immediate) = if fits(value) {
        (Mnemonic::Mov, value)
    } else if fits(!value) {
        (Mnemonic::Mvn, !value)
    } else if has_v6t2(state.cpu) && value <= 0xffff {
        (Mnemonic::Movw, value)
    } else {
        return None;
    };
    Some(Instruction {
        mnemonic,
        set_flags: false,
        // Inside an IT block a 16-bit MOV fits, as LLVM picks it.
        wide: inst.wide,
        writeback: false,
        operands: vec![Operand::Reg(*rt), Operand::Imm(i64::from(immediate))],
        ..inst.clone()
    })
}

/// Flush the pending literal pool entries of one section (`.ltorg`), or of
/// all of them at the end of the assembly (`section` is `None`).  As in
/// LLVM, a pool is placed at an `.ltorg` or at the end of its own section.
fn flush_pool(state: &mut AsmState, line: usize, ltorg: bool) -> Result<(), AsmError> {
    let mut order: Vec<usize> = Vec::new();
    for entry in &state.pending_pool {
        if !order.contains(&entry.section) {
            order.push(entry.section);
        }
    }
    for sec_idx in order {
        if ltorg && sec_idx != state.current_section {
            continue;
        }
        let sec = &mut state.sections[sec_idx];

        // Align pool to 4 bytes
        let padding = (4 - (sec.offset % 4)) % 4;
        sec.grow(padding, line)?;

        let base = sec.base.wrapping_add(sec.offset);
        // As in LLVM, loads of the same constant or the same symbol share one
        // pool entry.
        let mut entries: Vec<(Expr, usize, u32)> = Vec::new();
        let (mine, others): (Vec<_>, Vec<_>) = std::mem::take(&mut state.pending_pool)
            .into_iter()
            .partition(|entry| entry.section == sec_idx);
        state.pending_pool = others;
        for entry in mine {
            let shared = matches!(entry.expr, Expr::Num(_) | Expr::Symbol(_))
                .then(|| entries.iter().position(|(expr, _, _)| *expr == entry.expr))
                .flatten();
            let index = shared.unwrap_or_else(|| {
                entries.push((entry.expr, entry.line, entry.ldr_offset));
                entries.len() - 1
            });
            state.pool_map.insert(
                (entry.section, entry.ldr_offset),
                base.wrapping_add(index as u32 * 4),
            );
        }

        let sec = &mut state.sections[sec_idx];
        sec.grow((entries.len() as u32).saturating_mul(4), line)?;
        state.pool_emissions.push(PoolEmission {
            at: ltorg.then_some(state.stmt_index),
            section: sec_idx,
            padding,
            entries,
        });
    }
    Ok(())
}

/// Encode everything.  Returns the indices of Thumb instructions that need
/// their 32-bit form but were laid out as 16 bits; the caller then redoes the
/// layout with them widened.  As in LLVM's relaxation, every instruction is
/// checked against the same layout: one that does not fit keeps its
/// predicted size for the rest of this pass.
fn pass2(
    stmts: &[Statement],
    state: &mut AsmState,
    widened: &HashSet<usize>,
) -> Result<Vec<usize>, AsmError> {
    let mut widen = Vec::new();
    for (index, stmt) in stmts.iter().enumerate() {
        state.stmt_index = index;
        match stmt {
            Statement::Label(_, _) => {}
            Statement::Instruction(inst) => {
                if state.isa == Isa::A32 && inst.mnemonic == Mnemonic::It {
                    continue;
                }
                let inst = effective_instruction(inst, index, state, widened);
                let inst = &inst;
                let offset = state.sections[state.current_section].addr();
                if let [_, Operand::Pool(expr)] = inst.operands.as_slice() {
                    let value = resolve_expr(
                        expr,
                        &state.symbols,
                        &state.equs,
                        &state.local_labels,
                        state.current_section,
                        offset,
                        inst.line,
                    )?;
                    state
                        .pool_values
                        .insert((state.current_section, offset), value);
                }
                let enc = encode_instruction(
                    inst,
                    state.isa,
                    offset,
                    &state.symbols,
                    &state.equs,
                    &state.local_labels,
                    state.current_section,
                    &state.pool_map,
                )?;
                let predicted = instruction_size(inst, state.isa);
                // LLVM cannot know how far another section is, so a Thumb
                // branch, `adr` or literal load of a label there is always
                // the 32-bit form (with a relocation).
                if state.isa == Isa::Thumb
                    && predicted == 2
                    && has_v6t2(state.cpu)
                    && targets_other_section(inst, state)
                {
                    widen.push(index);
                    let sec = &mut state.sections[state.current_section];
                    sec.data.extend_from_slice(&[0, 0]);
                    sec.offset += 2;
                    continue;
                }
                // Before ARMv6T2 only BL/BLX have a 32-bit Thumb encoding.
                if state.isa == Isa::Thumb
                    && !has_v6t2(state.cpu)
                    && enc.len() == 4
                    && !matches!(inst.mnemonic, Mnemonic::Bl | Mnemonic::Blx)
                {
                    let message = if predicted == 2 {
                        "target out of range for a 16-bit Thumb instruction (ARMv4T has no 32-bit forms)"
                    } else {
                        "instruction needs a 32-bit Thumb-2 encoding, which ARMv4T does not have"
                    };
                    return Err(AsmError::new(inst.line, message));
                }
                if state.isa == Isa::Thumb && predicted == 2 && enc.len() == 4 {
                    widen.push(index);
                    let sec = &mut state.sections[state.current_section];
                    sec.data.extend_from_slice(&[0, 0]);
                    sec.offset += 2;
                    continue;
                }
                if enc.len() != predicted {
                    return Err(AsmError::new(
                        inst.line,
                        format!(
                            "internal error: instruction predicted as {predicted} bytes but encoded as {}",
                            enc.len()
                        ),
                    ));
                }
                let sec = &mut state.sections[state.current_section];
                enc.extend_into(&mut sec.data);
                sec.offset += enc.len();
            }
            Statement::Directive(dir, line) => {
                handle_directive_pass2(dir, *line, state)?;
            }
        }
    }
    // Emit any remaining pools at end of assembly
    emit_pool(state, None)?;
    Ok(widen)
}

/// Whether the target of a branch, `adr` or literal load names a label in
/// another section.
fn targets_other_section(inst: &Instruction, state: &AsmState) -> bool {
    use Mnemonic::*;
    if !matches!(inst.mnemonic, B | Adr | Ldr | Cbz | Cbnz) {
        return false;
    }
    let Some(Operand::Expr(expr)) = inst.operands.last() else {
        return false;
    };
    // (Through `.equ` and `.set` aliases too: they carry their labels' sections.)
    label_degree(expr, &state.symbols, &state.equs, state.current_section).is_some_and(|degree| {
        degree
            .iter()
            .any(|(section, _)| *section != state.current_section)
    })
}

/// Emit the pool emissions placed at the current statement (`.ltorg`), or
/// those at the end of the assembly (`at` is `None`).
fn emit_pool(state: &mut AsmState, at: Option<usize>) -> Result<(), AsmError> {
    while state.next_pool_emission < state.pool_emissions.len() {
        let emission = &state.pool_emissions[state.next_pool_emission];
        if emission.at != at {
            break;
        }
        // Clone data to avoid borrow conflict
        let padding = emission.padding;
        let entries: Vec<(Expr, usize, u32)> = emission.entries.clone();
        let sec_idx = emission.section;
        state.next_pool_emission += 1;

        // Emit alignment padding
        let sec = &mut state.sections[sec_idx];
        for _ in 0..padding {
            sec.data.push(0);
        }
        sec.offset += padding;

        // Emit pool words
        for (expr, line, ldr_offset) in &entries {
            // Resolve expression at the LDR instruction's offset (not the pool word's offset)
            // so that local label forward/backward references work correctly
            let val = match state.pool_values.get(&(sec_idx, *ldr_offset)) {
                Some(value) => *value,
                None => resolve_expr(
                    expr,
                    &state.symbols,
                    &state.equs,
                    &state.local_labels,
                    sec_idx,
                    *ldr_offset,
                    *line,
                )?,
            };
            if !(i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&val) {
                return Err(AsmError::new(
                    *line,
                    format!("value evaluated as {val} is out of range"),
                ));
            }
            let sec = &mut state.sections[sec_idx];
            sec.data.extend_from_slice(&(val as u32).to_le_bytes());
            sec.offset += 4;
        }
    }
    Ok(())
}

fn instruction_size(inst: &Instruction, isa: Isa) -> u32 {
    match isa {
        Isa::A32 => 4,
        Isa::Thumb => {
            if inst.wide {
                return 4;
            }
            // Always 32-bit Thumb-2 instructions
            match inst.mnemonic {
                Mnemonic::Bl | Mnemonic::Movw | Mnemonic::Movt | Mnemonic::Orn
                | Mnemonic::Sdiv | Mnemonic::Udiv | Mnemonic::Mls
                | Mnemonic::Smlal | Mnemonic::Umlal | Mnemonic::Umaal
                | Mnemonic::Clz | Mnemonic::Rbit
                | Mnemonic::Bfi | Mnemonic::Bfc | Mnemonic::Ubfx | Mnemonic::Sbfx
                | Mnemonic::Ldrd | Mnemonic::Strd
                | Mnemonic::Ldrex | Mnemonic::Strex
                | Mnemonic::Ldrexb | Mnemonic::Strexb
                | Mnemonic::Ldrexh | Mnemonic::Strexh | Mnemonic::Clrex
                | Mnemonic::Mrs | Mnemonic::Msr
                | Mnemonic::Tbb | Mnemonic::Tbh
                | Mnemonic::Ssat | Mnemonic::Usat | Mnemonic::Ssat16 | Mnemonic::Usat16
                | Mnemonic::Ldrt | Mnemonic::Strt
                | Mnemonic::Ldrbt | Mnemonic::Strbt
                | Mnemonic::Ldrht | Mnemonic::Strht
                | Mnemonic::Ldrsbt | Mnemonic::Ldrsht
                | Mnemonic::Pld | Mnemonic::Pldw | Mnemonic::Pli
                | Mnemonic::Dbg | Mnemonic::Rrx
                // VFP (always 32-bit)
                | Mnemonic::Vadd | Mnemonic::Vsub | Mnemonic::Vmul | Mnemonic::Vdiv
                | Mnemonic::Vmla | Mnemonic::Vmls | Mnemonic::Vnmla | Mnemonic::Vnmls
                | Mnemonic::Vnmul | Mnemonic::Vfma | Mnemonic::Vfms | Mnemonic::Vfnma
                | Mnemonic::Vfnms
                | Mnemonic::Vsqrt | Mnemonic::Vabs | Mnemonic::Vneg
                | Mnemonic::Vmov | Mnemonic::Vcmp | Mnemonic::Vcmpe
                | Mnemonic::Vcvt | Mnemonic::Vcvtr
                | Mnemonic::Vldr | Mnemonic::Vstr
                | Mnemonic::Vpush | Mnemonic::Vpop
                | Mnemonic::Vldm | Mnemonic::Vldmdb | Mnemonic::Vstm | Mnemonic::Vstmdb
                | Mnemonic::Fldmiax | Mnemonic::Fldmdbx | Mnemonic::Fstmiax | Mnemonic::Fstmdbx
                | Mnemonic::Vmrs | Mnemonic::Vmsr
                // DSP multiply (always 32-bit)
                | Mnemonic::Smmul | Mnemonic::Smmulr
                | Mnemonic::Smmla | Mnemonic::Smmlar
                | Mnemonic::Smmls | Mnemonic::Smmlsr
                | Mnemonic::Smulbb | Mnemonic::Smulbt
                | Mnemonic::Smultb | Mnemonic::Smultt
                | Mnemonic::Smulwb | Mnemonic::Smulwt
                | Mnemonic::Smlabb | Mnemonic::Smlabt
                | Mnemonic::Smlatb | Mnemonic::Smlatt
                | Mnemonic::Smlawb | Mnemonic::Smlawt
                | Mnemonic::Smlalbb | Mnemonic::Smlalbt
                | Mnemonic::Smlaltb | Mnemonic::Smlaltt
                | Mnemonic::Smuad | Mnemonic::Smuadx
                | Mnemonic::Smusd | Mnemonic::Smusdx
                | Mnemonic::Smlad | Mnemonic::Smladx
                | Mnemonic::Smlsd | Mnemonic::Smlsdx
                | Mnemonic::Smlald | Mnemonic::Smlaldx
                | Mnemonic::Smlsld | Mnemonic::Smlsldx
                | Mnemonic::Usad8 | Mnemonic::Usada8
                // Parallel arithmetic (always 32-bit)
                | Mnemonic::Sadd16 | Mnemonic::Sadd8
                | Mnemonic::Ssub16 | Mnemonic::Ssub8
                | Mnemonic::Uadd16 | Mnemonic::Uadd8
                | Mnemonic::Usub16 | Mnemonic::Usub8
                | Mnemonic::Qadd16 | Mnemonic::Qadd8
                | Mnemonic::Qsub16 | Mnemonic::Qsub8
                | Mnemonic::Shadd16 | Mnemonic::Shadd8
                | Mnemonic::Shsub16 | Mnemonic::Shsub8
                | Mnemonic::Uhadd16 | Mnemonic::Uhadd8
                | Mnemonic::Uhsub16 | Mnemonic::Uhsub8
                | Mnemonic::Uqadd16 | Mnemonic::Uqadd8
                | Mnemonic::Uqsub16 | Mnemonic::Uqsub8
                | Mnemonic::Sasx | Mnemonic::Ssax
                | Mnemonic::Uasx | Mnemonic::Usax
                | Mnemonic::Qasx | Mnemonic::Qsax
                | Mnemonic::Shasx | Mnemonic::Shsax
                | Mnemonic::Uhasx | Mnemonic::Uhsax
                | Mnemonic::Uqasx | Mnemonic::Uqsax
                // Saturating/packing/extend-add (always 32-bit)
                | Mnemonic::Qadd | Mnemonic::Qdadd
                | Mnemonic::Qsub | Mnemonic::Qdsub
                | Mnemonic::Pkhbt | Mnemonic::Pkhtb | Mnemonic::Sel
                | Mnemonic::Sxtab | Mnemonic::Sxtah
                | Mnemonic::Uxtab | Mnemonic::Uxtah
                | Mnemonic::Sxtab16 | Mnemonic::Uxtab16
                | Mnemonic::Sxtb16 | Mnemonic::Uxtb16
                => 4,
                // Instructions that do not depend on symbols are sized by
                // encoding them.  The rest (branches, literal loads, ADR)
                // start in their 16-bit form when they have one, and
                // relaxation widens them when the target does not fit.
                _ => {
                    let no_symbols = HashMap::new();
                    match encode_instruction_inner(
                        inst,
                        Isa::Thumb,
                        0,
                        &no_symbols,
                        &HashMap::new(),
                        &HashMap::new(),
                        0,
                    ) {
                        Ok(encoded) if !references_symbols(inst) => encoded.len(),
                        _ => thumb::thumb_instruction_size(inst),
                    }
                }
            }
        }
    }
}

/// Padding needed to align `offset` to `alignment`, or zero when it would
/// exceed `max_skip`.
fn align_padding(offset: u32, alignment: u32, max_skip: Option<u32>) -> u32 {
    let padding = (alignment - offset % alignment) % alignment;
    if max_skip.is_some_and(|max| padding > max) {
        0
    } else {
        padding
    }
}

/// Alignment padding for code, as LLVM emits it: whole NOPs for the current
/// instruction set, with any remainder that cannot hold a NOP at the end.
fn code_padding(bytes: &mut Vec<u8>, padding: u32, isa: Isa, cpu: Cpu) {
    match isa {
        Isa::A32 => {
            let nop: u32 = if has_v6t2(cpu) {
                0xe320_f000
            } else {
                0xe1a0_0000 // mov r0, r0
            };
            for _ in 0..padding / 4 {
                bytes.extend_from_slice(&nop.to_le_bytes());
            }
            bytes.extend_from_slice(&[0x00, 0x00, 0xa0][..(padding % 4) as usize]);
        }
        Isa::Thumb => {
            let nop: u16 = if has_v6t2(cpu) {
                0xbf00
            } else {
                0x46c0 // mov r8, r8
            };
            for _ in 0..padding / 2 {
                bytes.extend_from_slice(&nop.to_le_bytes());
            }
            if padding % 2 == 1 {
                bytes.push(0);
            }
        }
    }
}

fn handle_directive_pass1(
    dir: &Directive,
    line: usize,
    state: &mut AsmState,
    config: &AsmConfig,
) -> Result<(), AsmError> {
    let current = state.current_section;
    match dir {
        Directive::Section { name, code } => {
            if let Some(idx) = state.sections.iter().position(|s| s.name == *name) {
                state.current_section = idx;
            } else {
                state.sections.push(SectionBuilder::new(
                    name,
                    config.section_base(name) as u32,
                    *code,
                ));
                state.current_section = state.sections.len() - 1;
            }
        }
        Directive::Global(names) => {
            state.globals.extend(names.iter().cloned());
        }
        Directive::Align {
            alignment,
            max_skip,
            ..
        } => {
            let sec = &mut state.sections[current];
            let padding = align_padding(sec.offset, *alignment, *max_skip);
            sec.grow(padding, line)?;
        }
        Directive::Word(vals) => {
            state.sections[current].grow(vals.len() as u32 * 4, line)?;
        }
        Directive::Short(vals) => {
            state.sections[current].grow(vals.len() as u32 * 2, line)?;
        }
        Directive::Byte(vals) => {
            state.sections[current].grow(vals.len() as u32, line)?;
        }
        Directive::Quad(vals) => {
            state.sections[current].grow(vals.len() as u32 * 8, line)?;
        }
        Directive::Space(size, _fill) => {
            state.sections[current].grow(*size, line)?;
        }
        Directive::Fill { count, size, .. } => {
            let total = count
                .checked_mul(*size)
                .ok_or_else(|| AsmError::new(line, ".fill size is too large"))?;
            state.sections[current].grow(total, line)?;
        }
        Directive::Bytes(bytes) => {
            let len = u32::try_from(bytes.len())
                .map_err(|_| AsmError::new(line, "string data is too large"))?;
            state.sections[current].grow(len, line)?;
        }
        // As in LLVM, `.thumb` and `.arm` align the code to the new
        // instruction set's instruction size.
        Directive::Thumb => {
            state.isa = Isa::Thumb;
            let sec = &mut state.sections[current];
            let padding = align_padding(sec.offset, 2, None);
            sec.grow(padding, line)?;
        }
        Directive::CodeThumb => {
            state.isa = Isa::Thumb;
        }
        Directive::CodeArm => {
            check_isa(state.cpu, Isa::A32, line)?;
            state.isa = Isa::A32;
        }
        Directive::Arm => {
            check_isa(state.cpu, Isa::A32, line)?;
            state.isa = Isa::A32;
            let sec = &mut state.sections[current];
            let padding = align_padding(sec.offset, 4, None);
            sec.grow(padding, line)?;
        }
        Directive::Equ(name, val) => {
            // Try to resolve; in pass1 some symbols may not exist yet, so ignore errors
            let resolved = resolve_expr(
                val,
                &state.symbols,
                &state.equs,
                &state.local_labels,
                state.current_section,
                state.sections[state.current_section].addr(),
                0,
            )
            .ok()
            .map(|v| {
                let degree = label_degree(val, &state.symbols, &state.equs, state.current_section)
                    .unwrap_or_default();
                (v, degree)
            });
            if let Some(value) = &resolved {
                state.equs.insert(name.clone(), value.clone());
            }
            state.first_equs.entry(name.clone()).or_insert(resolved);
        }
        Directive::Pool => {
            flush_pool(state, line, true)?;
        }
        Directive::Ignored => {}
    }
    Ok(())
}

/// Reject data values that fit neither the signed nor the unsigned range of
/// `bits`, as LLVM does.
fn check_data_value(value: i64, bits: u32, directive: &str, line: usize) -> Result<(), AsmError> {
    if bits >= 64 {
        return Ok(());
    }
    let min = -(1i64 << (bits - 1));
    let max = (1i64 << bits) - 1;
    if !(min..=max).contains(&value) {
        return Err(AsmError::new(
            line,
            format!("{directive} value {value:#x} is out of range"),
        ));
    }
    Ok(())
}

fn emit_values(
    vals: &[Expr],
    width: usize,
    directive: &str,
    line: usize,
    state: &mut AsmState,
) -> Result<(), AsmError> {
    for v in vals {
        let offset = state.sections[state.current_section].addr();
        let resolved = resolve_expr(
            v,
            &state.symbols,
            &state.equs,
            &state.local_labels,
            state.current_section,
            offset,
            line,
        )?;
        check_data_value(resolved, width as u32 * 8, directive, line)?;
        let sec = &mut state.sections[state.current_section];
        sec.data.extend_from_slice(&resolved.to_le_bytes()[..width]);
        sec.offset += width as u32;
    }
    Ok(())
}

fn handle_directive_pass2(
    dir: &Directive,
    line: usize,
    state: &mut AsmState,
) -> Result<(), AsmError> {
    match dir {
        Directive::Section { name, .. } => {
            if let Some(idx) = state.sections.iter().position(|s| s.name == *name) {
                state.current_section = idx;
            }
        }
        Directive::Align {
            alignment,
            fill,
            max_skip,
        } => {
            let (isa, cpu) = (state.isa, state.cpu);
            let sec = &mut state.sections[state.current_section];
            let padding = align_padding(sec.offset, *alignment, *max_skip);
            match fill {
                Some(fill) => sec
                    .data
                    .extend(std::iter::repeat_n(*fill, padding as usize)),
                None if sec.code => code_padding(&mut sec.data, padding, isa, cpu),
                None => sec.data.extend(std::iter::repeat_n(0, padding as usize)),
            }
            sec.offset += padding;
        }
        Directive::Word(vals) => emit_values(vals, 4, ".word", line, state)?,
        Directive::Short(vals) => emit_values(vals, 2, ".short", line, state)?,
        Directive::Byte(vals) => emit_values(vals, 1, ".byte", line, state)?,
        Directive::Quad(vals) => emit_values(vals, 8, ".quad", line, state)?,
        Directive::Space(size, fill) => {
            let sec = &mut state.sections[state.current_section];
            sec.data.extend(std::iter::repeat_n(*fill, *size as usize));
            sec.offset += size;
        }
        Directive::Fill { count, size, value } => {
            let sec = &mut state.sections[state.current_section];
            // As in LLVM, each copy is the low `size` bytes of the 64-bit
            // value.
            let bytes = value.to_le_bytes();
            for _ in 0..*count {
                sec.data.extend_from_slice(&bytes[..*size as usize]);
            }
            sec.offset += count * size;
        }
        Directive::Bytes(bytes) => {
            let sec = &mut state.sections[state.current_section];
            sec.data.extend_from_slice(bytes);
            sec.offset += bytes.len() as u32;
        }
        Directive::CodeThumb => state.isa = Isa::Thumb,
        Directive::CodeArm => state.isa = Isa::A32,
        Directive::Thumb | Directive::Arm => {
            let (isa, alignment) = if matches!(dir, Directive::Thumb) {
                (Isa::Thumb, 2)
            } else {
                (Isa::A32, 4)
            };
            state.isa = isa;
            let cpu = state.cpu;
            let sec = &mut state.sections[state.current_section];
            let padding = align_padding(sec.offset, alignment, None);
            if sec.code {
                code_padding(&mut sec.data, padding, isa, cpu);
            } else {
                sec.data.extend(std::iter::repeat_n(0, padding as usize));
            }
            sec.offset += padding;
        }
        Directive::Equ(name, val) => {
            let offset = state.sections[state.current_section].addr();
            let resolved = resolve_expr(
                val,
                &state.symbols,
                &state.equs,
                &state.local_labels,
                state.current_section,
                offset,
                line,
            )?;
            let degree = label_degree(val, &state.symbols, &state.equs, state.current_section)
                .unwrap_or_default();
            state.equs.insert(name.clone(), (resolved, degree));
        }
        Directive::Pool => {
            let at = Some(state.stmt_index);
            emit_pool(state, at)?;
        }
        Directive::Global(_) | Directive::Ignored => {}
    }
    Ok(())
}

/// Check the immediate of a shift instruction against LLVM's ranges: LSL
/// shifts by 0..=31, LSR and ASR by 1..=32 (0 too in ARM state, as a MOV),
/// ROR by 0..=31.
fn check_shift_instruction(inst: &Instruction, isa: Isa) -> Result<(), AsmError> {
    let amount = match inst.operands.as_slice() {
        [Operand::Reg(_), Operand::Reg(_), Operand::Imm(n)]
        | [Operand::Reg(_), Operand::Imm(n)] => *n,
        _ => return Ok(()),
    };
    let min_right = if isa == Isa::A32 { 0 } else { 1 };
    let range = match inst.mnemonic {
        Mnemonic::Lsl => 0..=31,
        Mnemonic::Lsr | Mnemonic::Asr => min_right..=32,
        Mnemonic::Ror => 0..=31,
        _ => return Ok(()),
    };
    if !range.contains(&amount) {
        return Err(AsmError::new(
            inst.line,
            format!(
                "{} shift amount #{amount} is out of range",
                inst.mnemonic.name()
            ),
        ));
    }
    Ok(())
}

/// Check a saturation bit position (SSAT/USAT/SSAT16/USAT16).
fn saturate_bits(value: i64, min: i64, max: i64, line: usize) -> Result<u8, AsmError> {
    if !(min..=max).contains(&value) {
        return Err(AsmError::new(
            line,
            format!("saturation bit position must be in the range [{min},{max}]"),
        ));
    }
    Ok(value as u8)
}

/// Check a bit-field operand pair (BFI, BFC, UBFX, SBFX): the field starts
/// at bit `0..=31` and is `1..=32 - lsb` bits wide.
fn bitfield(lsb: i64, width: i64, line: usize) -> Result<(u8, u8), AsmError> {
    if !(0..=31).contains(&lsb) || !(1..=32 - lsb).contains(&width) {
        return Err(AsmError::new(
            line,
            format!(
                "bit-field lsb #{lsb} and width #{width} must satisfy 0 <= lsb < 32 and 1 <= width <= 32 - lsb"
            ),
        ));
    }
    Ok((lsb as u8, width as u8))
}

/// Whether an instruction's encoding can depend on symbol values (and so on
/// layout).
fn references_symbols(inst: &Instruction) -> bool {
    inst.operands
        .iter()
        .any(|operand| matches!(operand, Operand::Expr(_) | Operand::Pool(_)))
}

/// Convenience: resolve expression to u32 (for label/address contexts).
pub fn resolve_expr_u32(
    expr: &Expr,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
    offset: u32,
    line: usize,
) -> Result<u32, AsmError> {
    resolve_expr(expr, symbols, equs, local_labels, section, offset, line).map(|v| v as u32)
}

#[allow(clippy::too_many_arguments)]
fn encode_instruction(
    inst: &Instruction,
    isa: Isa,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
    pool_map: &HashMap<(usize, u32), u32>,
) -> Result<EncodedInst, AsmError> {
    // A constant (`.equ K, 8`) where an address is expected: LLVM takes it as
    // the raw offset from the PC in the Thumb loads, `pld`/`pli` and `adr`
    // and in A32 `adr`, and rejects it in every other label form.
    if matches!(
        inst.mnemonic,
        Mnemonic::Ldr
            | Mnemonic::Ldrb
            | Mnemonic::Ldrh
            | Mnemonic::Ldrsb
            | Mnemonic::Ldrsh
            | Mnemonic::Pld
            | Mnemonic::Pli
            | Mnemonic::Adr
            | Mnemonic::Vldr
            | Mnemonic::Vstr
            | Mnemonic::Ldrd
            | Mnemonic::Strd
    ) && let Some(Operand::Expr(expr)) = inst.operands.last()
        && label_degree(expr, symbols, equs, section).is_some_and(|degree| degree.is_empty())
        // A constant that was known where the instruction stands; one defined
        // later is an address to LLVM.
        && (!expr_has_symbols(expr) || expr_mentions_label(expr, symbols))
    {
        let line = inst.line;
        if expr_has_symbols(expr) {
            // The difference of two labels: LLVM does something else with it.
            return Err(AsmError::new(
                line,
                format!(
                    "{}: a label difference is not a valid address",
                    inst.mnemonic.name()
                ),
            ));
        }
        let raw = resolve_expr(expr, symbols, equs, local_labels, section, offset, line)?;
        let mut rewritten = inst.clone();
        let last = rewritten.operands.len() - 1;
        let adr = inst.mnemonic == Mnemonic::Adr;
        let raw_ok = if adr {
            true
        } else {
            isa == Isa::Thumb
                && matches!(
                    inst.mnemonic,
                    Mnemonic::Ldr
                        | Mnemonic::Ldrb
                        | Mnemonic::Ldrh
                        | Mnemonic::Ldrsb
                        | Mnemonic::Ldrsh
                        | Mnemonic::Pld
                        | Mnemonic::Pli
                )
        };
        if !raw_ok {
            return Err(AsmError::new(
                line,
                format!(
                    "{}: a constant is not a valid address",
                    inst.mnemonic.name()
                ),
            ));
        }
        if adr {
            if isa == Isa::A32 {
                rewritten.mnemonic = if raw < 0 {
                    Mnemonic::Sub
                } else {
                    Mnemonic::Add
                };
                rewritten.operands[last] = Operand::Reg(15);
                rewritten.operands.push(Operand::Imm(raw.abs()));
            } else {
                rewritten.operands[last] = Operand::Imm(raw);
            }
        } else {
            rewritten.operands[last] = Operand::Memory {
                base: PC,
                offset: MemOffset::Imm(raw as i32),
                pre_index: true,
                writeback: false,
            };
        }
        return encode_instruction_inner(
            &rewritten,
            isa,
            offset,
            symbols,
            equs,
            local_labels,
            section,
        );
    }
    // Handle LDR =expr (literal pool pseudo-instruction)
    if let [Operand::Reg(rt), Operand::Pool(_)] = inst.operands.as_slice() {
        let pool_word_offset = *pool_map
            .get(&(section, offset))
            .ok_or_else(|| AsmError::new(inst.line, "internal error: pool entry not found"))?;
        // Rewrite as LDR Rt, <pool_address> (PC-relative) using the existing Expr path
        let mut rewritten = inst.clone();
        rewritten.operands[1] = Operand::Expr(Expr::Num(pool_word_offset as i64));
        // Force wide in Thumb only for high registers (low regs use narrow 2-byte encoding)
        if isa == Isa::Thumb && *rt > 7 {
            rewritten.wide = true;
        }
        return encode_instruction_inner(
            &rewritten,
            isa,
            offset,
            symbols,
            equs,
            local_labels,
            section,
        );
    }
    encode_instruction_inner(inst, isa, offset, symbols, equs, local_labels, section)
}

fn encode_instruction_inner(
    inst: &Instruction,
    isa: Isa,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    // `pld label`, `pli label` and (in ARM state) `pldw label` and `ldrd rt, rt2, label` are
    // the forms with PC as the base register.
    if let Some((reach, label)) = match (inst.mnemonic, isa, inst.operands.as_slice()) {
        (Mnemonic::Pld | Mnemonic::Pli, _, [Operand::Expr(label)]) => Some((4095, label)),
        (Mnemonic::Ldrd | Mnemonic::Strd, Isa::A32, [_, _, Operand::Expr(label)]) => {
            Some((255, label))
        }
        _ => None,
    } {
        let line = inst.line;
        let target = resolve_expr_u32(label, symbols, equs, local_labels, section, offset, line)?;
        let pc = match isa {
            Isa::A32 => offset.wrapping_add(8),
            Isa::Thumb => offset.wrapping_add(4) & !3,
        };
        let displacement = i64::from(target.wrapping_sub(pc) as i32);
        if displacement.abs() > reach {
            return Err(AsmError::new(
                line,
                format!("{}: literal offset out of range", inst.mnemonic.name()),
            ));
        }
        let mut rewritten = inst.clone();
        *rewritten.operands.last_mut().expect("a label operand") = Operand::Memory {
            base: PC,
            offset: MemOffset::Imm(displacement as i32),
            pre_index: true,
            writeback: false,
        };
        return encode_instruction_inner(
            &rewritten,
            isa,
            offset,
            symbols,
            equs,
            local_labels,
            section,
        );
    }
    // VFP instructions share the same encoding for A32 and Thumb-2
    if coproc::is_coprocessor(inst.mnemonic) {
        return coproc::encode(inst, isa);
    }
    if vfp::is_vfp(inst.mnemonic) {
        return vfp::encode_vfp(inst, isa, offset, symbols, equs, local_labels, section);
    }
    match isa {
        Isa::Thumb => thumb::encode_thumb(inst, offset, symbols, equs, local_labels, section),
        Isa::A32 => a32::encode_a32(inst, offset, symbols, equs, local_labels, section),
    }
}

/// Resolve a label name to its absolute offset.
pub fn resolve_label(
    name: &str,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    line: usize,
) -> Result<u32, AsmError> {
    if let Some((_, offset)) = symbols.get(name) {
        Ok(*offset)
    } else if let Some((val, _)) = equs.get(name) {
        Ok(*val as u32)
    } else {
        Err(AsmError::new(line, format!("undefined symbol: {name}")))
    }
}

/// Whether an expression names any symbol (as opposed to being a number).
fn expr_has_symbols(expr: &Expr) -> bool {
    match expr {
        Expr::Num(_) => false,
        Expr::Symbol(_) | Expr::LocalLabel(..) => true,
        Expr::Unary(_, value) => expr_has_symbols(value),
        Expr::Binary(_, a, b) => expr_has_symbols(a) || expr_has_symbols(b),
    }
}

/// Whether any symbol of an expression satisfies `wanted` (a numeric label
/// reference always does).
fn expr_symbol_any(expr: &Expr, wanted: &dyn Fn(&str) -> bool) -> bool {
    match expr {
        Expr::Num(_) => false,
        Expr::Symbol(name) => wanted(name),
        Expr::LocalLabel(..) => true,
        Expr::Unary(_, value) => expr_symbol_any(value, wanted),
        Expr::Binary(_, a, b) => expr_symbol_any(a, wanted) || expr_symbol_any(b, wanted),
    }
}

/// Whether every symbol of an expression is a known `.equ` constant.
fn expr_only_constants(expr: &Expr, symbols: &HashMap<String, (usize, u32)>, equs: &Equs) -> bool {
    match expr {
        Expr::Num(_) => true,
        Expr::Symbol(name) => name != "." && !symbols.contains_key(name) && equs.contains_key(name),
        Expr::LocalLabel(..) => false,
        Expr::Unary(_, value) => expr_only_constants(value, symbols, equs),
        Expr::Binary(_, a, b) => {
            expr_only_constants(a, symbols, equs) && expr_only_constants(b, symbols, equs)
        }
    }
}

/// Whether an expression names a label (rather than only constants).
fn expr_mentions_label(expr: &Expr, symbols: &HashMap<String, (usize, u32)>) -> bool {
    match expr {
        Expr::Num(_) => false,
        Expr::Symbol(name) => name == "." || symbols.contains_key(name),
        Expr::LocalLabel(..) => true,
        Expr::Unary(_, value) => expr_mentions_label(value, symbols),
        Expr::Binary(_, a, b) => expr_mentions_label(a, symbols) || expr_mentions_label(b, symbols),
    }
}

/// Whether an expression depends on where it stands (`.` or a numeric label).
fn expr_is_position_dependent(expr: &Expr) -> bool {
    match expr {
        Expr::Num(_) => false,
        Expr::Symbol(name) => name == ".",
        Expr::LocalLabel(..) => true,
        Expr::Unary(_, value) => expr_is_position_dependent(value),
        Expr::Binary(_, a, b) => expr_is_position_dependent(a) || expr_is_position_dependent(b),
    }
}

/// The label content of a value: how many more labels of each section it
/// adds than subtracts (`.` counts as a label).  Empty for a plain number.
pub type Degree = Vec<(usize, i32)>;

/// `.equ`/`.set` symbols: the value, and the labels it is made of.
pub type Equs = HashMap<String, (i64, Degree)>;

/// Evaluate an expression to an i64, resolving any symbol references.
pub fn resolve_expr(
    expr: &Expr,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
    offset: u32,
    line: usize,
) -> Result<i64, AsmError> {
    let r = |e: &Expr| resolve_expr(e, symbols, equs, local_labels, section, offset, line);
    match expr {
        Expr::Num(n) => Ok(*n),
        // `.` is the address of the instruction or directive itself.
        Expr::Symbol(name) if name == "." => Ok(i64::from(offset)),
        Expr::Symbol(name) => resolve_label(name, symbols, equs, line).map(|v| v as i64),
        Expr::LocalLabel(n, forward) => {
            resolve_local_label(*n, *forward, local_labels, section, offset, line).map(|v| v as i64)
        }
        Expr::Unary(op, value) => {
            check_relocatable(expr, symbols, equs, section, line)?;
            Ok(op.apply(r(value)?))
        }
        Expr::Binary(op, a, b) => {
            check_relocatable(expr, symbols, equs, section, line)?;
            op.apply(r(a)?, r(b)?)
                .map_err(|message| AsmError::new(line, message))
        }
    }
}

/// The labels an expression is made of (see [`Degree`]), or `None` where it
/// does arithmetic on an address that no relocation could express: a label
/// multiplied, shifted, compared, and so on.
fn label_degree(
    expr: &Expr,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    section: usize,
) -> Option<Degree> {
    let combine = |a: Degree, b: Degree, sign: i32| {
        let mut out = a;
        for (sec, degree) in b {
            match out.iter_mut().find(|(s, _)| *s == sec) {
                Some(entry) => entry.1 += sign * degree,
                None => out.push((sec, sign * degree)),
            }
        }
        out.retain(|(_, degree)| *degree != 0);
        out
    };
    let d = |e: &Expr| label_degree(e, symbols, equs, section);
    match expr {
        Expr::Num(_) => Some(Vec::new()),
        Expr::Symbol(name) if name == "." => Some(vec![(section, 1)]),
        Expr::Symbol(name) => Some(if let Some((sec, _)) = symbols.get(name) {
            vec![(*sec, 1)]
        } else if let Some((_, degree)) = equs.get(name) {
            degree.clone()
        } else {
            Vec::new()
        }),
        Expr::LocalLabel(..) => Some(vec![(section, 1)]),
        Expr::Unary(UnaryOp::Neg, value) => Some(combine(Vec::new(), d(value)?, -1)),
        Expr::Unary(_, value) => d(value)?.is_empty().then(Vec::new),
        Expr::Binary(BinaryOp::Add, a, b) => Some(combine(d(a)?, d(b)?, 1)),
        Expr::Binary(BinaryOp::Sub, a, b) => Some(combine(d(a)?, d(b)?, -1)),
        Expr::Binary(_, a, b) => (d(a)?.is_empty() && d(b)?.is_empty()).then(Vec::new),
    }
}

fn check_relocatable(
    expr: &Expr,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    section: usize,
    line: usize,
) -> Result<(), AsmError> {
    match label_degree(expr, symbols, equs, section) {
        Some(degree) if degree.is_empty() || degree == [(degree[0].0, 1)] => Ok(()),
        Some(degree) if degree.iter().map(|(_, count)| count).sum::<i32>() == 0 => Err(
            AsmError::new(line, "cannot represent a difference across sections"),
        ),
        _ => Err(AsmError::new(line, "expression is not relocatable")),
    }
}

/// Resolve a local (numeric) label reference to its absolute offset.
fn resolve_local_label(
    num: u32,
    forward: bool,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
    offset: u32,
    line: usize,
) -> Result<u32, AsmError> {
    let entries = local_labels
        .get(&num)
        .ok_or_else(|| AsmError::new(line, format!("undefined local label: {num}")))?;
    if forward {
        // First definition in the same section with offset > current
        entries
            .iter()
            .find(|(sec, off)| *sec == section && *off > offset)
            .map(|(_, off)| *off)
            .ok_or_else(|| {
                AsmError::new(line, format!("no forward definition of local label {num}"))
            })
    } else {
        // Last definition in the same section with offset <= current
        entries
            .iter()
            .rev()
            .find(|(sec, off)| *sec == section && *off <= offset)
            .map(|(_, off)| *off)
            .ok_or_else(|| {
                AsmError::new(line, format!("no backward definition of local label {num}"))
            })
    }
}

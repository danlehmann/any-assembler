/// A core register number, `0..=15`.  The parser only ever produces values in
/// that range (see `parse_register`), and the encoders place them into 4-bit
/// fields, which assert the range.
pub type Reg = u8;

/// Well-known register constants for pattern matching.
pub const SP: Reg = 13;
#[allow(dead_code)]
pub const LR: Reg = 14;
pub const PC: Reg = 15;

/// Instruction set to encode for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Isa {
    /// 16-bit Thumb + 32-bit Thumb-2 (Cortex-M, some Cortex-R)
    Thumb,
    /// 32-bit ARM (A32) instructions
    A32,
}

/// Target CPU, determines available instructions and default ISA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cpu {
    /// ARM7TDMI — ARMv4T, Thumb-1 only
    Arm7Tdmi,
    /// Cortex-M4 — ARMv7E-M, Thumb-2 (no ARM mode)
    CortexM4,
    /// Cortex-A7 — ARMv7-A, Thumb-2 + ARM
    CortexA7,
    /// Cortex-R5 — ARMv7-R, Thumb-2 + ARM
    CortexR5,
}

impl Cpu {
    /// The CPU name, as used by LLVM's `-mcpu`/`target-cpu`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Arm7Tdmi => "arm7tdmi",
            Self::CortexM4 => "cortex-m4",
            Self::CortexA7 => "cortex-a7",
            Self::CortexR5 => "cortex-r5",
        }
    }

    /// Default ISA for this CPU.
    pub fn default_isa(self) -> Isa {
        match self {
            Self::CortexM4 => Isa::Thumb,
            _ => Isa::A32,
        }
    }

    /// Parse a CPU name as used by LLVM's `-mcpu`/`target-cpu`.
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "arm7tdmi" => Some(Self::Arm7Tdmi),
            "cortex-m4" => Some(Self::CortexM4),
            "cortex-a7" => Some(Self::CortexA7),
            "cortex-r5" => Some(Self::CortexR5),
            _ => None,
        }
    }
}

/// ARM condition codes.  The discriminant is the 4-bit `cond` field value.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Eq = 0,
    Ne = 1,
    Cs = 2,
    Cc = 3,
    Mi = 4,
    Pl = 5,
    Vs = 6,
    Vc = 7,
    Hi = 8,
    Ls = 9,
    Ge = 10,
    Lt = 11,
    Gt = 12,
    Le = 13,
    Al = 14,
    /// Architecturally "never" / unconditional in some A32 instruction spaces.
    #[allow(dead_code)]
    Nv = 15,
}

impl Condition {
    /// The 4-bit condition field value.
    pub const fn bits(self) -> u8 {
        self as u8
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "EQ" => Some(Self::Eq),
            "NE" => Some(Self::Ne),
            "CS" | "HS" => Some(Self::Cs),
            "CC" | "LO" => Some(Self::Cc),
            "MI" => Some(Self::Mi),
            "PL" => Some(Self::Pl),
            "VS" => Some(Self::Vs),
            "VC" => Some(Self::Vc),
            "HI" => Some(Self::Hi),
            "LS" => Some(Self::Ls),
            "GE" => Some(Self::Ge),
            "LT" => Some(Self::Lt),
            "GT" => Some(Self::Gt),
            "LE" => Some(Self::Le),
            "AL" => Some(Self::Al),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShiftType {
    Lsl,
    Lsr,
    Asr,
    Ror,
    Rrx,
}

impl ShiftType {
    pub fn encoding(self) -> u32 {
        match self {
            Self::Lsl => 0,
            Self::Lsr => 1,
            Self::Asr => 2,
            Self::Ror => 3,
            Self::Rrx => 3, // RRX is ROR #0
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mnemonic {
    // --- Data processing ---
    Mov,
    Mvn,
    Add,
    Adc,
    Sub,
    Sbc,
    Rsb,
    Rsc,
    And,
    Orr,
    Orn,
    Eor,
    Bic,
    Cmp,
    Cmn,
    Tst,
    Teq,
    // --- Shifts ---
    Lsl,
    Lsr,
    Asr,
    Ror,
    Rrx,
    // --- Move wide ---
    /// Thumb-2 ADD/SUB with a 12-bit immediate (T4).
    Addw,
    Subw,
    Movw,
    Movt,
    // --- Multiply / divide ---
    Mul,
    Mla,
    Mls,
    Umull,
    Smull,
    Umlal,
    Smlal,
    Sdiv,
    Udiv,
    Umaal,
    // --- DSP multiply ---
    Smmul,
    Smmulr,
    Smmla,
    Smmlar,
    Smmls,
    Smmlsr,
    Smulbb,
    Smulbt,
    Smultb,
    Smultt,
    Smulwb,
    Smulwt,
    Smlabb,
    Smlabt,
    Smlatb,
    Smlatt,
    Smlawb,
    Smlawt,
    Smlalbb,
    Smlalbt,
    Smlaltb,
    Smlaltt,
    Smuad,
    Smuadx,
    Smusd,
    Smusdx,
    Smlad,
    Smladx,
    Smlsd,
    Smlsdx,
    Smlald,
    Smlaldx,
    Smlsld,
    Smlsldx,
    Usad8,
    Usada8,
    // --- Load / store ---
    Ldr,
    Ldrb,
    Ldrh,
    Ldrsb,
    Ldrsh,
    Str,
    Strb,
    Strh,
    Ldrd,
    Strd,
    // --- Load / store multiple ---
    Ldm,
    Ldmia,
    Ldmfd,
    Ldmib,
    Ldmda,
    Ldmdb,
    Ldmea,
    Stm,
    Stmia,
    Stmea,
    Stmib,
    Stmda,
    Stmdb,
    Stmfd,
    Push,
    Pop,
    // --- Exclusive load / store ---
    Ldrex,
    Strex,
    Ldrexb,
    Strexb,
    Ldrexh,
    Strexh,
    Ldrexd,
    Strexd,
    Clrex,
    // --- Unprivileged load / store ---
    Ldrt,
    Strt,
    Ldrbt,
    Strbt,
    Ldrht,
    Strht,
    Ldrsbt,
    Ldrsht,
    // --- Branch ---
    B,
    Bl,
    Bx,
    Blx,
    Cbz,
    Cbnz,
    Tbb,
    Tbh,
    // --- IT block ---
    It,
    // --- Bit manipulation ---
    Clz,
    Rbit,
    Bfi,
    Bfc,
    Ubfx,
    Sbfx,
    // --- Saturation ---
    Ssat,
    Usat,
    Ssat16,
    Usat16,
    // --- Byte reversal / extend ---
    Rev,
    Rev16,
    Revsh,
    Sxth,
    Sxtb,
    Uxth,
    Uxtb,
    Sxtb16,
    Uxtb16,
    // --- Extend and add ---
    Sxtab,
    Sxtah,
    Uxtab,
    Uxtah,
    Sxtab16,
    Uxtab16,
    // --- Parallel arithmetic (DSP) ---
    Sadd16,
    Sadd8,
    Ssub16,
    Ssub8,
    Uadd16,
    Uadd8,
    Usub16,
    Usub8,
    Qadd16,
    Qadd8,
    Qsub16,
    Qsub8,
    Shadd16,
    Shadd8,
    Shsub16,
    Shsub8,
    Uhadd16,
    Uhadd8,
    Uhsub16,
    Uhsub8,
    Uqadd16,
    Uqadd8,
    Uqsub16,
    Uqsub8,
    Sasx,
    Ssax,
    Uasx,
    Usax,
    Qasx,
    Qsax,
    Shasx,
    Shsax,
    Uhasx,
    Uhsax,
    Uqasx,
    Uqsax,
    // --- Saturating arithmetic ---
    Qadd,
    Qdadd,
    Qsub,
    Qdsub,
    // --- Packing ---
    Pkhbt,
    Pkhtb,
    Sel,
    // --- System ---
    Svc,
    Mrs,
    Msr,
    Cpsie,
    Cpsid,
    Cps,
    /// RFE and SRS in their four addressing modes; the stack-style names
    /// (`rfefd`, `srsdb`, ...) are aliases of these.
    Rfe,
    Rfeia,
    Rfeib,
    Rfeda,
    Rfedb,
    Srs,
    Srsia,
    Srsib,
    Srsda,
    Srsdb,
    Hvc,
    Smc,
    Eret,
    Bxj,
    Ssbb,
    Pssbb,
    Csdb,
    // --- Coprocessor ---
    Mcr,
    Mcr2,
    Mrc,
    Mrc2,
    Mcrr,
    Mcrr2,
    Mrrc,
    Mrrc2,
    Cdp,
    Cdp2,
    Ldc,
    Ldcl,
    Ldc2,
    Ldc2l,
    Stc,
    Stcl,
    Stc2,
    Stc2l,
    Nop,
    Yield,
    Bkpt,
    /// Permanently undefined instruction.
    Udf,
    Wfi,
    /// `hint #n`.
    Hint,
    /// LLVM's `trap`.
    Trap,
    Wfe,
    Sev,
    Dmb,
    Dsb,
    Isb,
    Dbg,
    Setend,
    Swp,
    Swpb,
    // --- Misc ---
    Adr,
    Neg,
    Pld,
    Pldw,
    Pli,
    // --- VFP / Floating-point ---
    Vadd,
    Vsub,
    Vmul,
    Vdiv,
    Vmla,
    Vmls,
    Vnmla,
    Vnmls,
    Vnmul,
    Vfma,
    Vfms,
    Vfnma,
    Vfnms,
    Vsqrt,
    Vabs,
    Vneg,
    Vmov,
    Vcmp,
    Vcmpe,
    Vcvt,
    Vcvtr,
    Vldr,
    Vstr,
    Vpush,
    Vpop,
    Vcvtb,
    Vcvtt,
    /// VLDM/VLDMIA, VLDMDB, VSTM/VSTMIA and VSTMDB.
    Vldm,
    Vldmdb,
    Vstm,
    Vstmdb,
    /// The legacy FLDMIAX, FLDMDBX, FSTMIAX and FSTMDBX (the `X` formats).
    Fldmiax,
    Fldmdbx,
    Fstmiax,
    Fstmdbx,
    Vmrs,
    Vmsr,
}

impl Mnemonic {
    /// Whether this mnemonic is a test/compare that always sets flags.
    pub fn implicit_s(self) -> bool {
        matches!(self, Self::Cmp | Self::Cmn | Self::Tst | Self::Teq)
    }

    /// Whether this mnemonic uses Rn (vs ignoring it like MOV/MVN).
    pub fn uses_rn(self) -> bool {
        !matches!(self, Self::Mov | Self::Mvn)
    }

    /// Whether the mnemonic has a flag-setting `S` form (`adds`, `movs`,
    /// `muls`, ...).  Everything else, `smmuls` and `ldrs` included, is not
    /// an instruction.
    pub fn accepts_flag_suffix(self) -> bool {
        use Mnemonic::*;
        matches!(
            self,
            Adc | Add
                | And
                | Asr
                | Bic
                | Eor
                | Lsl
                | Lsr
                | Mla
                | Mov
                | Mul
                | Mvn
                | Neg
                | Orn
                | Orr
                | Ror
                | Rrx
                | Rsb
                | Rsc
                | Sbc
                | Smlal
                | Smull
                | Sub
                | Umlal
                | Umull
        )
    }

    /// The mnemonic's name in upper case, as written in [`MNEMONICS`].
    pub fn name(self) -> &'static str {
        MNEMONICS
            .iter()
            .find(|(_, mnemonic)| *mnemonic == self)
            .map_or("INSTRUCTION", |(name, _)| *name)
    }

    /// The most operands any form of this mnemonic takes, counting a shifted
    /// register (`r1, lsl #2`) and a whole memory operand (`[r1], #4`) as one
    /// operand each.  `None` for mnemonics with their own operand syntax.
    pub fn max_operands(self) -> Option<usize> {
        use Mnemonic::*;
        Some(match self {
            Nop | Yield | Wfe | Wfi | Sev | Clrex | Eret | Ssbb | Pssbb | Csdb | Trap => 0,
            Bx | Blx | B | Bl | Svc | Bkpt | Hint | Udf | Dmb | Dsb | Isb | Dbg | Setend | Pld
            | Pldw | Pli | Push | Pop | Tbb | Tbh | Vpush | Vpop | Cps | Rfe | Rfeia | Rfeib
            | Rfeda | Rfedb | Hvc | Smc | Bxj => 1,
            Mov | Mvn | Cmp | Cmn | Tst | Teq | Rrx | Neg | Movw | Movt | Clz | Rbit | Rev
            | Rev16 | Revsh | Sxth | Sxtb | Uxth | Uxtb | Sxtb16 | Uxtb16 | Adr | Cbz | Cbnz
            | Cpsie | Cpsid | Srs | Srsia | Srsib | Srsda | Srsdb | Ldr | Ldrb | Ldrh | Ldrsb
            | Ldrsh | Str | Strb | Strh | Ldm | Ldmia | Ldmfd | Ldmib | Ldmda | Ldmdb | Ldmea
            | Stm | Stmia | Stmea | Stmib | Stmda | Stmdb | Stmfd | Ldrex | Ldrexb | Ldrexh
            | Ldrt | Strt | Ldrbt | Strbt | Ldrht | Strht | Ldrsbt | Ldrsht | Vsqrt | Vabs
            | Vneg | Vcmp | Vcmpe | Vcvtr | Vcvtb | Vcvtt | Vldr | Vstr | Vldm | Vldmdb | Vstm
            | Vstmdb | Fldmiax | Fldmdbx | Fstmiax | Fstmdbx => 2,
            Add | Adc | Sub | Sbc | Rsb | Rsc | And | Orr | Orn | Eor | Bic | Lsl | Lsr | Asr
            | Ror | Addw | Subw | Mul | Sdiv | Udiv | Smulbb | Smulbt | Smultb | Smultt
            | Smulwb | Smulwt | Smuad | Smuadx | Smusd | Smusdx | Usad8 | Ldrd | Strd | Strex
            | Strexb | Strexh | Ldrexd | Ssat | Usat | Ssat16 | Usat16 | Bfc | Pkhbt | Pkhtb
            | Sel | Qadd | Qdadd | Qsub | Qdsub | Sxtab | Sxtah | Uxtab | Uxtah | Sxtab16
            | Uxtab16 | Sadd16 | Sadd8 | Ssub16 | Ssub8 | Uadd16 | Uadd8 | Usub16 | Usub8
            | Qadd16 | Qadd8 | Qsub16 | Qsub8 | Shadd16 | Shadd8 | Shsub16 | Shsub8 | Uhadd16
            | Uhadd8 | Uhsub16 | Uhsub8 | Uqadd16 | Uqadd8 | Uqsub16 | Uqsub8 | Sasx | Ssax
            | Uasx | Usax | Qasx | Qsax | Shasx | Shsax | Uhasx | Uhsax | Uqasx | Uqsax | Swp
            | Swpb | Vadd | Vsub | Vmul | Vdiv | Vcvt | Vmla | Vmls | Vnmla | Vnmls | Vnmul
            | Vfma | Vfms | Vfnma | Vfnms => 3,
            Mla | Mls | Umull | Smull | Umlal | Smlal | Umaal | Smmla | Smmlar | Smmls | Smmlsr
            | Smlabb | Smlabt | Smlatb | Smlatt | Smlawb | Smlawt | Smlalbb | Smlalbt | Smlaltb
            | Smlaltt | Smlad | Smladx | Smlsd | Smlsdx | Smlald | Smlaldx | Smlsld | Smlsldx
            | Usada8 | Strexd | Bfi | Ubfx | Sbfx | Vmov => 4,
            // SMMUL and SMMULR check their operands themselves.
            It | Mrs | Msr | Vmrs | Vmsr | Smmul | Smmulr | Mcr | Mcr2 | Mrc | Mrc2 | Mcrr
            | Mcrr2 | Mrrc | Mrrc2 | Cdp | Cdp2 | Ldc | Ldcl | Ldc2 | Ldc2l | Stc | Stcl | Stc2
            | Stc2l => {
                return None;
            }
        })
    }

    /// Whether this mnemonic writes to Rd (vs test/compare instructions).
    #[allow(dead_code)]
    pub fn writes_rd(self) -> bool {
        !matches!(self, Self::Cmp | Self::Cmn | Self::Tst | Self::Teq)
    }
}

/// Mapping from mnemonic name to enum value. Sorted longest first for parsing.
pub const MNEMONICS: &[(&str, Mnemonic)] = &[
    // --- 7 characters ---
    ("SMLALBB", Mnemonic::Smlalbb),
    ("SMLALBT", Mnemonic::Smlalbt),
    ("SMLALTB", Mnemonic::Smlaltb),
    ("SMLALTT", Mnemonic::Smlaltt),
    ("SMLALDX", Mnemonic::Smlaldx),
    ("SMLSLDX", Mnemonic::Smlsldx),
    ("SXTAB16", Mnemonic::Sxtab16),
    ("UXTAB16", Mnemonic::Uxtab16),
    ("UQADD16", Mnemonic::Uqadd16),
    ("UQSUB16", Mnemonic::Uqsub16),
    ("UHADD16", Mnemonic::Uhadd16),
    ("UHSUB16", Mnemonic::Uhsub16),
    ("SHADD16", Mnemonic::Shadd16),
    ("SHSUB16", Mnemonic::Shsub16),
    // --- 6 characters ---
    ("LDREXB", Mnemonic::Ldrexb),
    ("STREXB", Mnemonic::Strexb),
    ("LDREXH", Mnemonic::Ldrexh),
    ("STREXH", Mnemonic::Strexh),
    ("LDREXD", Mnemonic::Ldrexd),
    ("STREXD", Mnemonic::Strexd),
    ("SMULBB", Mnemonic::Smulbb),
    ("SMULBT", Mnemonic::Smulbt),
    ("SMULTB", Mnemonic::Smultb),
    ("SMULTT", Mnemonic::Smultt),
    ("SMULWB", Mnemonic::Smulwb),
    ("SMULWT", Mnemonic::Smulwt),
    ("SMLABB", Mnemonic::Smlabb),
    ("SMLABT", Mnemonic::Smlabt),
    ("SMLATB", Mnemonic::Smlatb),
    ("SMLATT", Mnemonic::Smlatt),
    ("SMLAWB", Mnemonic::Smlawb),
    ("SMLAWT", Mnemonic::Smlawt),
    ("SMLALD", Mnemonic::Smlald),
    ("SMLSLD", Mnemonic::Smlsld),
    ("SMUADX", Mnemonic::Smuadx),
    ("SMUSDX", Mnemonic::Smusdx),
    ("SMLADX", Mnemonic::Smladx),
    ("SMLSDX", Mnemonic::Smlsdx),
    ("SMMULR", Mnemonic::Smmulr),
    ("SMMLAR", Mnemonic::Smmlar),
    ("SMMLSR", Mnemonic::Smmlsr),
    ("USADA8", Mnemonic::Usada8),
    ("SETEND", Mnemonic::Setend),
    ("SSAT16", Mnemonic::Ssat16),
    ("USAT16", Mnemonic::Usat16),
    ("SADD16", Mnemonic::Sadd16),
    ("SSUB16", Mnemonic::Ssub16),
    ("UADD16", Mnemonic::Uadd16),
    ("USUB16", Mnemonic::Usub16),
    ("QADD16", Mnemonic::Qadd16),
    ("QSUB16", Mnemonic::Qsub16),
    ("UQADD8", Mnemonic::Uqadd8),
    ("UQSUB8", Mnemonic::Uqsub8),
    ("UHADD8", Mnemonic::Uhadd8),
    ("UHSUB8", Mnemonic::Uhsub8),
    ("SHADD8", Mnemonic::Shadd8),
    ("SHSUB8", Mnemonic::Shsub8),
    ("SXTB16", Mnemonic::Sxtb16),
    ("UXTB16", Mnemonic::Uxtb16),
    ("LDRSBT", Mnemonic::Ldrsbt),
    ("LDRSHT", Mnemonic::Ldrsht),
    ("LDRSB", Mnemonic::Ldrsb),
    ("LDRSH", Mnemonic::Ldrsh),
    ("LDMIA", Mnemonic::Ldmia),
    ("LDMFD", Mnemonic::Ldmfd),
    ("LDMIB", Mnemonic::Ldmib),
    ("LDMDA", Mnemonic::Ldmda),
    ("LDMDB", Mnemonic::Ldmdb),
    ("LDMEA", Mnemonic::Ldmea),
    ("STMIA", Mnemonic::Stmia),
    ("STMEA", Mnemonic::Stmea),
    ("STMIB", Mnemonic::Stmib),
    ("STMDA", Mnemonic::Stmda),
    ("STMDB", Mnemonic::Stmdb),
    ("STMFD", Mnemonic::Stmfd),
    // --- 5 characters ---
    ("UMULL", Mnemonic::Umull),
    ("SMULL", Mnemonic::Smull),
    ("UMLAL", Mnemonic::Umlal),
    ("SMLAL", Mnemonic::Smlal),
    ("UMAAL", Mnemonic::Umaal),
    ("SMMUL", Mnemonic::Smmul),
    ("SMMLA", Mnemonic::Smmla),
    ("SMMLS", Mnemonic::Smmls),
    ("SMUAD", Mnemonic::Smuad),
    ("SMUSD", Mnemonic::Smusd),
    ("SMLAD", Mnemonic::Smlad),
    ("SMLSD", Mnemonic::Smlsd),
    ("USAD8", Mnemonic::Usad8),
    ("YIELD", Mnemonic::Yield),
    ("LDREX", Mnemonic::Ldrex),
    ("STREX", Mnemonic::Strex),
    ("CLREX", Mnemonic::Clrex),
    ("LDRBT", Mnemonic::Ldrbt),
    ("STRBT", Mnemonic::Strbt),
    ("LDRHT", Mnemonic::Ldrht),
    ("STRHT", Mnemonic::Strht),
    ("REV16", Mnemonic::Rev16),
    ("REVSH", Mnemonic::Revsh),
    ("SXTAB", Mnemonic::Sxtab),
    ("SXTAH", Mnemonic::Sxtah),
    ("UXTAB", Mnemonic::Uxtab),
    ("UXTAH", Mnemonic::Uxtah),
    ("PKHBT", Mnemonic::Pkhbt),
    ("PKHTB", Mnemonic::Pkhtb),
    ("QDADD", Mnemonic::Qdadd),
    ("QDSUB", Mnemonic::Qdsub),
    ("CPSIE", Mnemonic::Cpsie),
    ("MCR", Mnemonic::Mcr),
    ("MCR2", Mnemonic::Mcr2),
    ("MRC", Mnemonic::Mrc),
    ("MRC2", Mnemonic::Mrc2),
    ("MCRR", Mnemonic::Mcrr),
    ("MCRR2", Mnemonic::Mcrr2),
    ("MRRC", Mnemonic::Mrrc),
    ("MRRC2", Mnemonic::Mrrc2),
    ("CDP", Mnemonic::Cdp),
    ("CDP2", Mnemonic::Cdp2),
    ("LDC", Mnemonic::Ldc),
    ("LDCL", Mnemonic::Ldcl),
    ("LDC2", Mnemonic::Ldc2),
    ("LDC2L", Mnemonic::Ldc2l),
    ("STC", Mnemonic::Stc),
    ("STCL", Mnemonic::Stcl),
    ("STC2", Mnemonic::Stc2),
    ("STC2L", Mnemonic::Stc2l),
    ("SRSIA", Mnemonic::Srsia),
    ("SRSIB", Mnemonic::Srsib),
    ("SRSDA", Mnemonic::Srsda),
    ("SRSDB", Mnemonic::Srsdb),
    ("SRSFD", Mnemonic::Srsdb),
    ("SRSEA", Mnemonic::Srsia),
    ("SRSFA", Mnemonic::Srsib),
    ("SRSED", Mnemonic::Srsda),
    ("RFEIA", Mnemonic::Rfeia),
    ("RFEIB", Mnemonic::Rfeib),
    ("RFEDA", Mnemonic::Rfeda),
    ("RFEDB", Mnemonic::Rfedb),
    ("RFEFD", Mnemonic::Rfeia),
    ("RFEEA", Mnemonic::Rfedb),
    ("RFEFA", Mnemonic::Rfeda),
    ("RFEED", Mnemonic::Rfeib),
    ("PSSBB", Mnemonic::Pssbb),
    ("SSBB", Mnemonic::Ssbb),
    ("CSDB", Mnemonic::Csdb),
    ("ERET", Mnemonic::Eret),
    ("SRS", Mnemonic::Srs),
    ("RFE", Mnemonic::Rfe),
    ("HVC", Mnemonic::Hvc),
    ("SMC", Mnemonic::Smc),
    ("BXJ", Mnemonic::Bxj),
    ("CPS", Mnemonic::Cps),
    ("CPSID", Mnemonic::Cpsid),
    ("SHASX", Mnemonic::Shasx),
    ("SHSAX", Mnemonic::Shsax),
    ("UHASX", Mnemonic::Uhasx),
    ("UHSAX", Mnemonic::Uhsax),
    ("UQASX", Mnemonic::Uqasx),
    ("UQSAX", Mnemonic::Uqsax),
    ("SADD8", Mnemonic::Sadd8),
    ("SSUB8", Mnemonic::Ssub8),
    ("UADD8", Mnemonic::Uadd8),
    ("USUB8", Mnemonic::Usub8),
    ("QADD8", Mnemonic::Qadd8),
    ("QSUB8", Mnemonic::Qsub8),
    ("LDRT", Mnemonic::Ldrt), // 4 char
    ("STRT", Mnemonic::Strt),
    // --- 4 characters ---
    ("PLDW", Mnemonic::Pldw),
    ("SWPB", Mnemonic::Swpb),
    ("MOVW", Mnemonic::Movw),
    ("ADDW", Mnemonic::Addw),
    ("SUBW", Mnemonic::Subw),
    ("MOVT", Mnemonic::Movt),
    ("LDRB", Mnemonic::Ldrb),
    ("LDRH", Mnemonic::Ldrh),
    ("LDRD", Mnemonic::Ldrd),
    ("STRB", Mnemonic::Strb),
    ("STRH", Mnemonic::Strh),
    ("STRD", Mnemonic::Strd),
    ("PUSH", Mnemonic::Push),
    ("BKPT", Mnemonic::Bkpt),
    ("UDF", Mnemonic::Udf),
    ("CBNZ", Mnemonic::Cbnz),
    ("SXTH", Mnemonic::Sxth),
    ("SXTB", Mnemonic::Sxtb),
    ("UXTH", Mnemonic::Uxth),
    ("UXTB", Mnemonic::Uxtb),
    ("RBIT", Mnemonic::Rbit),
    ("UBFX", Mnemonic::Ubfx),
    ("SBFX", Mnemonic::Sbfx),
    ("SDIV", Mnemonic::Sdiv),
    ("UDIV", Mnemonic::Udiv),
    ("SSAT", Mnemonic::Ssat),
    ("USAT", Mnemonic::Usat),
    ("QADD", Mnemonic::Qadd),
    ("QSUB", Mnemonic::Qsub),
    ("SASX", Mnemonic::Sasx),
    ("SSAX", Mnemonic::Ssax),
    ("UASX", Mnemonic::Uasx),
    ("USAX", Mnemonic::Usax),
    ("QASX", Mnemonic::Qasx),
    ("QSAX", Mnemonic::Qsax),
    // --- 3 characters ---
    ("POP", Mnemonic::Pop),
    ("LDR", Mnemonic::Ldr),
    ("STR", Mnemonic::Str),
    ("LDM", Mnemonic::Ldm),
    ("STM", Mnemonic::Stm),
    ("MOV", Mnemonic::Mov),
    ("MVN", Mnemonic::Mvn),
    ("ADD", Mnemonic::Add),
    ("ADC", Mnemonic::Adc),
    ("SUB", Mnemonic::Sub),
    ("SBC", Mnemonic::Sbc),
    ("RSB", Mnemonic::Rsb),
    ("RSC", Mnemonic::Rsc),
    ("AND", Mnemonic::And),
    ("ORR", Mnemonic::Orr),
    ("ORN", Mnemonic::Orn),
    ("EOR", Mnemonic::Eor),
    ("BIC", Mnemonic::Bic),
    ("CMP", Mnemonic::Cmp),
    ("CMN", Mnemonic::Cmn),
    ("TST", Mnemonic::Tst),
    ("TEQ", Mnemonic::Teq),
    ("LSL", Mnemonic::Lsl),
    ("LSR", Mnemonic::Lsr),
    ("ASR", Mnemonic::Asr),
    ("ROR", Mnemonic::Ror),
    ("RRX", Mnemonic::Rrx),
    ("MUL", Mnemonic::Mul),
    ("MLA", Mnemonic::Mla),
    ("MLS", Mnemonic::Mls),
    ("BLX", Mnemonic::Blx),
    ("SVC", Mnemonic::Svc),
    ("SWI", Mnemonic::Svc),
    ("NOP", Mnemonic::Nop),
    ("WFI", Mnemonic::Wfi),
    ("HINT", Mnemonic::Hint),
    ("TRAP", Mnemonic::Trap),
    ("WFE", Mnemonic::Wfe),
    ("SEV", Mnemonic::Sev),
    ("DMB", Mnemonic::Dmb),
    ("DSB", Mnemonic::Dsb),
    ("ISB", Mnemonic::Isb),
    ("ADR", Mnemonic::Adr),
    ("CBZ", Mnemonic::Cbz),
    ("CLZ", Mnemonic::Clz),
    ("REV", Mnemonic::Rev),
    ("NEG", Mnemonic::Neg),
    ("BFI", Mnemonic::Bfi),
    ("BFC", Mnemonic::Bfc),
    ("MRS", Mnemonic::Mrs),
    ("MSR", Mnemonic::Msr),
    ("TBB", Mnemonic::Tbb),
    ("TBH", Mnemonic::Tbh),
    ("DBG", Mnemonic::Dbg),
    ("SEL", Mnemonic::Sel),
    ("SWP", Mnemonic::Swp),
    ("PLD", Mnemonic::Pld),
    ("PLI", Mnemonic::Pli),
    // --- VFP (parsed specially but listed here for mnemonic recognition) ---
    ("VCMPE", Mnemonic::Vcmpe),
    ("VPUSH", Mnemonic::Vpush),
    ("VPOP", Mnemonic::Vpop),
    ("VCVTB", Mnemonic::Vcvtb),
    ("VCVTT", Mnemonic::Vcvtt),
    ("VLDM", Mnemonic::Vldm),
    ("VLDMIA", Mnemonic::Vldm),
    ("VLDMDB", Mnemonic::Vldmdb),
    ("VSTM", Mnemonic::Vstm),
    ("VSTMIA", Mnemonic::Vstm),
    ("VSTMDB", Mnemonic::Vstmdb),
    ("FLDMIAX", Mnemonic::Fldmiax),
    ("FLDMDBX", Mnemonic::Fldmdbx),
    ("FSTMIAX", Mnemonic::Fstmiax),
    ("FSTMDBX", Mnemonic::Fstmdbx),
    ("VSQRT", Mnemonic::Vsqrt),
    ("VCVTR", Mnemonic::Vcvtr),
    ("VCVT", Mnemonic::Vcvt),
    ("VCMP", Mnemonic::Vcmp),
    ("VADD", Mnemonic::Vadd),
    ("VSUB", Mnemonic::Vsub),
    ("VMUL", Mnemonic::Vmul),
    ("VDIV", Mnemonic::Vdiv),
    ("VMLA", Mnemonic::Vmla),
    ("VMLS", Mnemonic::Vmls),
    ("VNMLA", Mnemonic::Vnmla),
    ("VNMLS", Mnemonic::Vnmls),
    ("VNMUL", Mnemonic::Vnmul),
    ("VFMA", Mnemonic::Vfma),
    ("VFMS", Mnemonic::Vfms),
    ("VFNMA", Mnemonic::Vfnma),
    ("VFNMS", Mnemonic::Vfnms),
    ("VABS", Mnemonic::Vabs),
    ("VNEG", Mnemonic::Vneg),
    ("VMOV", Mnemonic::Vmov),
    ("VLDR", Mnemonic::Vldr),
    ("VSTR", Mnemonic::Vstr),
    ("VMRS", Mnemonic::Vmrs),
    ("VMSR", Mnemonic::Vmsr),
    // --- 2 characters ---
    ("BL", Mnemonic::Bl),
    ("BX", Mnemonic::Bx),
    ("IT", Mnemonic::It),
    // --- 1 character ---
    ("B", Mnemonic::B),
];

#[derive(Debug, Clone, PartialEq)]
pub enum MemOffset {
    Imm(i32),
    /// Register offset with subtract flag (true = subtract, false = add).
    Reg(Reg, bool),
    /// Shifted register offset with subtract flag.
    RegShift(Reg, ShiftType, u8, bool),
}

/// An expression that may reference labels, resolved at encode time.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(i64),
    Symbol(String),
    /// Local (numeric) label reference: (label_number, is_forward).
    /// `1f` = LocalLabel(1, true), `1b` = LocalLabel(1, false).
    LocalLabel(u32, bool),
    Unary(UnaryOp, Box<Expr>),
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    LogicalNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Shl,
    Shr,
    And,
    Or,
    Xor,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    LogicalAnd,
    LogicalOr,
}

impl UnaryOp {
    pub fn apply(self, value: i64) -> i64 {
        match self {
            Self::Neg => value.wrapping_neg(),
            Self::Not => !value,
            Self::LogicalNot => i64::from(value == 0),
        }
    }
}

impl BinaryOp {
    /// Evaluate with LLVM's semantics: 64-bit wrapping arithmetic, a logical
    /// `>>`, comparisons that yield -1 for true, and logical operators that
    /// yield 1.
    pub fn apply(self, lhs: i64, rhs: i64) -> Result<i64, &'static str> {
        let truth = |value: bool| if value { -1 } else { 0 };
        Ok(match self {
            Self::Add => lhs.wrapping_add(rhs),
            Self::Sub => lhs.wrapping_sub(rhs),
            Self::Mul => lhs.wrapping_mul(rhs),
            Self::Div => {
                if rhs == 0 {
                    return Err("division by zero in expression");
                }
                lhs.wrapping_div(rhs)
            }
            Self::Mod => {
                if rhs == 0 {
                    return Err("remainder by zero in expression");
                }
                lhs.wrapping_rem(rhs)
            }
            Self::Shl => (lhs as u64).wrapping_shl(rhs as u32) as i64,
            Self::Shr => (lhs as u64).wrapping_shr(rhs as u32) as i64,
            Self::And => lhs & rhs,
            Self::Or => lhs | rhs,
            Self::Xor => lhs ^ rhs,
            Self::Eq => truth(lhs == rhs),
            Self::Ne => truth(lhs != rhs),
            Self::Lt => truth(lhs < rhs),
            Self::Gt => truth(lhs > rhs),
            Self::Le => truth(lhs <= rhs),
            Self::Ge => truth(lhs >= rhs),
            Self::LogicalAnd => i64::from(lhs != 0 && rhs != 0),
            Self::LogicalOr => i64::from(lhs != 0 || rhs != 0),
        })
    }
}

/// Floating-point precision suffix (.F32 / .F64).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpSize {
    F32,
    F64,
}

/// A data type suffix: `.32`, `.s16`, `.u8`, `.i32`, `.f32`, `.p8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataType {
    /// The class letter (`'I'`, `'S'`, `'U'`, `'F'` or `'P'`), if any.
    pub class: Option<char>,
    pub bits: u8,
}

/// VCVT conversion kind, parsed from the double-suffix (e.g. .F32.S32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VcvtKind {
    F32ToF64,
    F64ToF32,
    F32ToS32,
    F32ToU32,
    F64ToS32,
    F64ToU32,
    S32ToF32,
    U32ToF32,
    S32ToF64,
    U32ToF64,
    /// The 16-bit fixed-point conversions (which take a `#fbits` operand).
    F32ToS16,
    F32ToU16,
    F64ToS16,
    F64ToU16,
    S16ToF32,
    U16ToF32,
    S16ToF64,
    U16ToF64,
    /// Half precision to single (`.f32.f16`) and back (`.f16.f32`), for
    /// VCVTB and VCVTT.
    F32ToF16,
    F16ToF32,
}

/// The value of the immediate `#-0`.  LLVM reads it as `INT32_MIN` ("subtract
/// zero"), which Thumb data processing then encodes as 0x80000000 and ARM
/// data processing as 0.  It is far outside every range, so a field that
/// cannot take it rejects it, as LLVM does; its low 32 bits are those of
/// `INT32_MIN`.
pub const NEGATIVE_ZERO: i64 = -(1 << 40) + 0x8000_0000;

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Reg(Reg),
    Imm(i64),
    /// `#imm8, #rot`: a modified immediate spelled as its two parts (ARM state).
    RotImm(u8, u8),
    Expr(Expr),
    RegList(u16),
    Memory {
        base: Reg,
        offset: MemOffset,
        pre_index: bool,
        writeback: bool,
    },
    Shifted(Reg, ShiftType, Box<Operand>),
    SysReg(u8),
    /// Single-precision FP register S0-S31
    SReg(u8),
    /// Double-precision FP register D0-D15 (D0-D31 for VFPv3-D32)
    DReg(u8),
    /// A lane of a double-precision register: `d1[0]`.
    DRegLane(u8, u8),
    /// FP register list for VPUSH/VPOP: {Sx-Sy} or {Dx-Dy}
    FpRegList {
        start: u8,
        count: u8,
        double: bool,
    },
    /// APSR_nzcv (used in VMRS APSR_nzcv, FPSCR)
    ApsrNzcv,
    /// FPSCR system register (for VMRS/VMSR)
    Fpscr,
    /// FP immediate (8-bit encoded float)
    FpImm(f64),
    /// Literal pool reference: `ldr Rd, =expr`
    Pool(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Instruction {
    pub mnemonic: Mnemonic,
    pub condition: Option<Condition>,
    pub set_flags: bool,
    pub wide: bool,
    /// Written with a `.n` suffix (which only Thumb has).
    pub narrow: bool,
    pub writeback: bool,
    pub operands: Vec<Operand>,
    pub line: usize,
    /// FP precision suffix (.F32 / .F64) for VFP instructions.
    pub fp_size: Option<FpSize>,
    /// VCVT conversion kind (e.g. .F32.S32).
    pub vcvt_kind: Option<VcvtKind>,
    /// A data type suffix other than `.F32`/`.F64` (`.32`, `.s16`, `.i8`, ...).
    pub data_type: Option<DataType>,
    /// A memory operand was written `[Rn, #0]` rather than `[Rn]`.
    pub explicit_zero_offset: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Directive {
    /// Switch to a section; `code` is true for executable sections, whose
    /// alignment padding is filled with NOPs.
    Section {
        name: String,
        code: bool,
    },
    Global(Vec<String>),
    /// Align to `alignment` bytes (a power of two).  Without `fill`, code
    /// sections are padded with NOPs and others with zeros.  Alignment is
    /// skipped when it would need more than `max_skip` bytes.
    Align {
        alignment: u32,
        fill: Option<u8>,
        max_skip: Option<u32>,
    },
    Word(Vec<Expr>),
    Short(Vec<Expr>),
    Byte(Vec<Expr>),
    Quad(Vec<Expr>),
    Space(u32, u8),
    /// `.fill count, size, value`: `count` copies of the low `size` bytes of
    /// `value`.
    Fill {
        count: u32,
        size: u32,
        value: i64,
    },
    /// Literal bytes from `.ascii`/`.asciz`/`.string`.
    Bytes(Vec<u8>),
    /// `.thumb` and `.arm` align the code; `.code 16` and `.code 32` (and
    /// the spellings LLVM does not have) only switch.
    Thumb,
    Arm,
    CodeThumb,
    CodeArm,
    Equ(String, Expr),
    Pool,
    /// Accepted for compatibility; has no effect on the output.
    Ignored,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Label(String, usize),
    Instruction(Instruction),
    Directive(Directive, usize),
}

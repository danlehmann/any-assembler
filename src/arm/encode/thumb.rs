use std::collections::HashMap;

use super::Equs;

use crate::arm::ast::*;
use crate::error::AsmError;

use super::EncodedInst;
use super::bits::{put16, split_offset};
use super::{check_writeback_base, resolve_expr_u32};

// ---------------------------------------------------------------------------
// Thumb 16-bit instruction formats
// ---------------------------------------------------------------------------

/// Format 1: Shift by immediate (LSL/LSR/ASR Rd, Rm, #imm5)
/// Bits [15:11]=000op [10:6]=imm5 [5:3]=Rm [2:0]=Rd
#[derive(Clone, Copy)]
struct ShiftImm(u16);

impl ShiftImm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rd`: bits 0..=2.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 0, 3, v as u32))
    }

    /// Sets `rm`: bits 3..=5.
    const fn with_rm(self, v: u8) -> Self {
        Self(put16(self.0, 3, 3, v as u32))
    }

    /// Sets `imm5`: bits 6..=10.
    const fn with_imm5(self, v: u8) -> Self {
        Self(put16(self.0, 6, 5, v as u32))
    }

    /// Sets `op`: bits 11..=12.
    const fn with_op(self, v: u8) -> Self {
        Self(put16(self.0, 11, 2, v as u32))
    }
}

/// Format 2: Add/Sub register/imm3
/// Bits [15:9]=0001_1Io [8:6]=Rm_imm3 [5:3]=Rn [2:0]=Rd
#[derive(Clone, Copy)]
struct AddSubRegImm3(u16);

impl AddSubRegImm3 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rd`: bits 0..=2.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 0, 3, v as u32))
    }

    /// Sets `rn`: bits 3..=5.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 3, 3, v as u32))
    }

    /// Sets `rm_imm3`: bits 6..=8.
    const fn with_rm_imm3(self, v: u8) -> Self {
        Self(put16(self.0, 6, 3, v as u32))
    }

    /// Sets `op`: bit 9.
    const fn with_op(self, v: bool) -> Self {
        Self(put16(self.0, 9, 1, v as u32))
    }

    /// Sets `imm_flag`: bit 10.
    const fn with_imm_flag(self, v: bool) -> Self {
        Self(put16(self.0, 10, 1, v as u32))
    }

    /// Sets `prefix`: bits 11..=12.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 11, 2, v as u32))
    }
}

/// Format 3: Mov/Cmp/Add/Sub with imm8
/// Bits [15:13]=001 [12:11]=op [10:8]=Rd [7:0]=imm8
#[derive(Clone, Copy)]
struct DataImm8(u16);

impl DataImm8 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `rd`: bits 8..=10.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 8, 3, v as u32))
    }

    /// Sets `op`: bits 11..=12.
    const fn with_op(self, v: u8) -> Self {
        Self(put16(self.0, 11, 2, v as u32))
    }

    /// Sets `prefix`: bit 13.
    const fn with_prefix(self, v: bool) -> Self {
        Self(put16(self.0, 13, 1, v as u32))
    }
}

/// Format 4: ALU register-register
/// Bits [15:6]=010000_op [5:3]=Rm [2:0]=Rd
#[derive(Clone, Copy)]
struct AluOp(u16);

impl AluOp {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rd`: bits 0..=2.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 0, 3, v as u32))
    }

    /// Sets `rm`: bits 3..=5.
    const fn with_rm(self, v: u8) -> Self {
        Self(put16(self.0, 3, 3, v as u32))
    }

    /// Sets `op`: bits 6..=9.
    const fn with_op(self, v: u8) -> Self {
        Self(put16(self.0, 6, 4, v as u32))
    }

    /// Sets `prefix`: bit 14.
    const fn with_prefix(self, v: bool) -> Self {
        Self(put16(self.0, 14, 1, v as u32))
    }
}

/// Format 5: Hi register operations / BX / BLX
/// Bits [15:8]=01000110+op [7]=D [6:3]=Rm [2:0]=Rd_lo
#[derive(Clone, Copy)]
struct HiRegOp(u16);

impl HiRegOp {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rd` (R0-R15): bits 0..=2 hold the low three bits, bit 7 the high bit.
    const fn with_rd(self, v: u8) -> Self {
        assert!(v < 16, "field value out of range");
        Self(put16(
            put16(self.0, 0, 3, (v & 7) as u32),
            7,
            1,
            (v >> 3) as u32,
        ))
    }

    /// Sets `rm`: bits 3..=6.
    const fn with_rm(self, v: u8) -> Self {
        Self(put16(self.0, 3, 4, v as u32))
    }

    /// Sets `op`: bits 8..=9.
    const fn with_op(self, v: u8) -> Self {
        Self(put16(self.0, 8, 2, v as u32))
    }

    /// Sets `prefix`: bits 10..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 10, 6, v as u32))
    }
}

/// Format 7: Load/store register offset
/// Bits [15:9]=0101_ooo [8:6]=Rm [5:3]=Rn [2:0]=Rt
#[derive(Clone, Copy)]
struct LdrStrRegOff(u16);

impl LdrStrRegOff {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rt`: bits 0..=2.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 0, 3, v as u32))
    }

    /// Sets `rn`: bits 3..=5.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 3, 3, v as u32))
    }

    /// Sets `rm`: bits 6..=8.
    const fn with_rm(self, v: u8) -> Self {
        Self(put16(self.0, 6, 3, v as u32))
    }

    /// Sets `opcode`: bits 9..=11.
    const fn with_opcode(self, v: u8) -> Self {
        Self(put16(self.0, 9, 3, v as u32))
    }

    /// Sets `prefix`: bits 12..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// Format 9: Load/store word/byte immediate offset
/// Bits [15:13]=011 [12]=B [11]=L [10:6]=imm5 [5:3]=Rn [2:0]=Rt
#[derive(Clone, Copy)]
struct LdrStrImm(u16);

impl LdrStrImm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rt`: bits 0..=2.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 0, 3, v as u32))
    }

    /// Sets `rn`: bits 3..=5.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 3, 3, v as u32))
    }

    /// Sets `imm5`: bits 6..=10.
    const fn with_imm5(self, v: u8) -> Self {
        Self(put16(self.0, 6, 5, v as u32))
    }

    /// Sets `load`: bit 11.
    const fn with_load(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `byte`: bit 12.
    const fn with_byte(self, v: bool) -> Self {
        Self(put16(self.0, 12, 1, v as u32))
    }

    /// Sets `prefix`: bits 13..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 13, 3, v as u32))
    }
}

/// Format 10: Load/store halfword immediate offset
/// Bits [15:12]=1000 [11]=L [10:6]=imm5 [5:3]=Rn [2:0]=Rt
#[derive(Clone, Copy)]
struct LdrStrHalfImm(u16);

impl LdrStrHalfImm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rt`: bits 0..=2.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 0, 3, v as u32))
    }

    /// Sets `rn`: bits 3..=5.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 3, 3, v as u32))
    }

    /// Sets `imm5`: bits 6..=10.
    const fn with_imm5(self, v: u8) -> Self {
        Self(put16(self.0, 6, 5, v as u32))
    }

    /// Sets `load`: bit 11.
    const fn with_load(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `prefix`: bit 15.
    const fn with_prefix(self, v: bool) -> Self {
        Self(put16(self.0, 15, 1, v as u32))
    }
}

/// Format 11: SP-relative load/store
/// Bits [15:12]=1001 [11]=L [10:8]=Rt [7:0]=imm8
#[derive(Clone, Copy)]
struct SpRelLdrStr(u16);

impl SpRelLdrStr {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `rt`: bits 8..=10.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 8, 3, v as u32))
    }

    /// Sets `load`: bit 11.
    const fn with_load(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `prefix`: bits 12..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// Format 12: Load address from PC (ADR) or SP
/// Bits [15:12]=1010 [11]=SP [10:8]=Rd [7:0]=imm8
#[derive(Clone, Copy)]
struct LoadAddr(u16);

impl LoadAddr {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `rd`: bits 8..=10.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 8, 3, v as u32))
    }

    /// Sets `sp`: bit 11.
    const fn with_sp(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `prefix`: bits 12..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// Format 13: Adjust SP
/// Bits [15:8]=10110000 [7]=sub [6:0]=imm7
#[derive(Clone, Copy)]
struct AdjustSp(u16);

impl AdjustSp {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm7`: bits 0..=6.
    const fn with_imm7(self, v: u8) -> Self {
        Self(put16(self.0, 0, 7, v as u32))
    }

    /// Sets `sub`: bit 7.
    const fn with_sub(self, v: bool) -> Self {
        Self(put16(self.0, 7, 1, v as u32))
    }

    /// Sets `prefix`: bits 8..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 8, 8, v as u32))
    }
}

/// Format 14: Push/Pop
/// Bits [15:9]=1011x10 [8]=R [7:0]=reglist
#[derive(Clone, Copy)]
struct PushPop(u16);

impl PushPop {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `reglist`: bits 0..=7.
    const fn with_reglist(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `extra_reg`: bit 8.
    const fn with_extra_reg(self, v: bool) -> Self {
        Self(put16(self.0, 8, 1, v as u32))
    }

    /// Sets `fixed`: bit 10.
    const fn with_fixed(self, v: bool) -> Self {
        Self(put16(self.0, 10, 1, v as u32))
    }

    /// Sets `pop`: bit 11.
    const fn with_pop(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `prefix`: bits 12..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// Format 16: Conditional branch
/// Bits [15:12]=1101 [11:8]=cond [7:0]=imm8
#[derive(Clone, Copy)]
struct CondBranch(u16);

impl CondBranch {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `cond`: bits 8..=11.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put16(self.0, 8, 4, v.bits() as u32))
    }

    /// Sets `prefix`: bits 12..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// Format 17: SVC
/// Bits [15:8]=11011111 [7:0]=imm8
#[derive(Clone, Copy)]
struct Svc(u16);

impl Svc {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `prefix`: bits 8..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 8, 8, v as u32))
    }
}

/// Format 18: Unconditional branch
/// Bits [15:11]=11100 [10:0]=imm11
#[derive(Clone, Copy)]
struct UncondBranch(u16);

impl UncondBranch {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm11`: bits 0..=10.
    const fn with_imm11(self, v: u16) -> Self {
        Self(put16(self.0, 0, 11, v as u32))
    }

    /// Sets `prefix`: bits 11..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 11, 5, v as u32))
    }
}

/// Format 6: PC-relative load (LDR Rt, [PC, #imm8*4])
/// Bits [15:11]=01001 [10:8]=Rt [7:0]=imm8
#[derive(Clone, Copy)]
struct PcRelLdr(u16);

impl PcRelLdr {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `rt`: bits 8..=10.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 8, 3, v as u32))
    }

    /// Sets `prefix`: bits 11..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 11, 5, v as u32))
    }
}

/// CBZ/CBNZ: Compare and Branch on (Non-)Zero
/// Bits [15:12]=1011 [11]=op [10]=0 [9]=i [8]=1 [7:3]=imm5 [2:0]=Rn
#[derive(Clone, Copy)]
struct CbzCbnz(u16);

impl CbzCbnz {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rn`: bits 0..=2.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 0, 3, v as u32))
    }

    /// Sets `imm5`: bits 3..=7.
    const fn with_imm5(self, v: u8) -> Self {
        Self(put16(self.0, 3, 5, v as u32))
    }

    /// Sets `fixed`: bit 8.
    const fn with_fixed(self, v: bool) -> Self {
        Self(put16(self.0, 8, 1, v as u32))
    }

    /// Sets `i`: bit 9.
    const fn with_i(self, v: bool) -> Self {
        Self(put16(self.0, 9, 1, v as u32))
    }

    /// Sets `op`: bit 11.
    const fn with_op(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `prefix`: bits 12..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// IT instruction
/// Bits [15:8]=10111111 [7:4]=firstcond [3:0]=mask
#[derive(Clone, Copy)]
struct ItHint(u16);

impl ItHint {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `mask`: bits 0..=3.
    const fn with_mask(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `firstcond`: bits 4..=7.
    const fn with_firstcond(self, v: u8) -> Self {
        Self(put16(self.0, 4, 4, v as u32))
    }

    /// Sets `prefix`: bits 8..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 8, 8, v as u32))
    }
}

/// Narrow LDM/STM (Format 15) and narrow POP (via LDMIA form)
/// Bits [15:12]=1100/1011 [11]=L [10:8]=Rn/extra [7:0]=reglist
#[derive(Clone, Copy)]
struct NarrowLdmStm(u16);

impl NarrowLdmStm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `reglist`: bits 0..=7.
    const fn with_reglist(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `rn`: bits 8..=10.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 8, 3, v as u32))
    }

    /// Sets `load`: bit 11.
    const fn with_load(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `prefix`: bits 12..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

// ---------------------------------------------------------------------------
// Thumb-2 (32-bit) instruction formats
// ---------------------------------------------------------------------------

/// BL/B.W halfword 1: 11110 S [9:0]
/// For BL/B.W unconditional: [9:0]=imm10
/// For B.W conditional: [9:6]=cond [5:0]=imm6
#[derive(Clone, Copy)]
struct BranchWHw1(u16);

impl BranchWHw1 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `payload`: bits 0..=9.
    const fn with_payload(self, v: u16) -> Self {
        Self(put16(self.0, 0, 10, v as u32))
    }

    /// Sets `s`: bit 10.
    const fn with_s(self, v: bool) -> Self {
        Self(put16(self.0, 10, 1, v as u32))
    }

    /// Sets `prefix`: bits 11..=15.
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 11, 5, v as u32))
    }
}

/// BL halfword 2: 1 1 J1 1 J2 imm11
#[derive(Clone, Copy)]
struct BlHw2(u16);

impl BlHw2 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm11`: bits 0..=10.
    const fn with_imm11(self, v: u16) -> Self {
        Self(put16(self.0, 0, 11, v as u32))
    }

    /// Sets `j2`: bit 11.
    const fn with_j2(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `j1`: bit 13.
    const fn with_j1(self, v: bool) -> Self {
        Self(put16(self.0, 13, 1, v as u32))
    }
}

/// B.W unconditional halfword 2: 1 0 J1 1 J2 imm11
#[derive(Clone, Copy)]
struct BWUncondHw2(u16);

impl BWUncondHw2 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm11`: bits 0..=10.
    const fn with_imm11(self, v: u16) -> Self {
        Self(put16(self.0, 0, 11, v as u32))
    }

    /// Sets `j2`: bit 11.
    const fn with_j2(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `j1`: bit 13.
    const fn with_j1(self, v: bool) -> Self {
        Self(put16(self.0, 13, 1, v as u32))
    }
}

/// B.W conditional halfword 2: 1 0 J1 0 J2 imm11
#[derive(Clone, Copy)]
struct BWCondHw2(u16);

impl BWCondHw2 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm11`: bits 0..=10.
    const fn with_imm11(self, v: u16) -> Self {
        Self(put16(self.0, 0, 11, v as u32))
    }

    /// Sets `j2`: bit 11.
    const fn with_j2(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `j1`: bit 13.
    const fn with_j1(self, v: bool) -> Self {
        Self(put16(self.0, 13, 1, v as u32))
    }
}

/// T2 DP modified immediate hw1: 11110 i 0 op[3:0] S Rn[3:0]
#[derive(Clone, Copy)]
struct T2DpModImmHw1(u16);

impl T2DpModImmHw1 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `s`: bit 4.
    const fn with_s(self, v: bool) -> Self {
        Self(put16(self.0, 4, 1, v as u32))
    }

    /// Sets `opcode`: bits 5..=8.
    const fn with_opcode(self, v: u8) -> Self {
        Self(put16(self.0, 5, 4, v as u32))
    }

    /// Sets `i`: bit 10.
    const fn with_i(self, v: bool) -> Self {
        Self(put16(self.0, 10, 1, v as u32))
    }

    /// Sets `prefix`: bits 11..=15 (11110).
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 11, 5, v as u32))
    }
}

/// T2 DP shifted register hw1: 1110101 op[3:0] S Rn[3:0]
#[derive(Clone, Copy)]
struct T2DpShiftRegHw1(u16);

impl T2DpShiftRegHw1 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `s`: bit 4.
    const fn with_s(self, v: bool) -> Self {
        Self(put16(self.0, 4, 1, v as u32))
    }

    /// Sets `opcode`: bits 5..=8.
    const fn with_opcode(self, v: u8) -> Self {
        Self(put16(self.0, 5, 4, v as u32))
    }

    /// Sets `prefix`: bits 9..=15 (1110101).
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 9, 7, v as u32))
    }
}

/// Generic T2 hw1: prefix[15:4] Rn[3:0]
/// Used by many Thumb-2 instructions where hw1 = opcode | Rn
#[derive(Clone, Copy)]
struct T2Hw1Rn(u16);

impl T2Hw1Rn {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `prefix`: bits 4..=15.
    const fn with_prefix(self, v: u16) -> Self {
        Self(put16(self.0, 4, 12, v as u32))
    }
}

/// T2 LDRD/STRD hw1: 1110100 P U 1 W L Rn[3:0]
#[derive(Clone, Copy)]
struct T2LdrdStrdHw1(u16);

impl T2LdrdStrdHw1 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `load`: bit 4.
    const fn with_load(self, v: bool) -> Self {
        Self(put16(self.0, 4, 1, v as u32))
    }

    /// Sets `w`: bit 5.
    const fn with_w(self, v: bool) -> Self {
        Self(put16(self.0, 5, 1, v as u32))
    }

    /// Sets `fixed`: bit 6.
    const fn with_fixed(self, v: bool) -> Self {
        Self(put16(self.0, 6, 1, v as u32))
    }

    /// Sets `u`: bit 7.
    const fn with_u(self, v: bool) -> Self {
        Self(put16(self.0, 7, 1, v as u32))
    }

    /// Sets `p`: bit 8.
    const fn with_p(self, v: bool) -> Self {
        Self(put16(self.0, 8, 1, v as u32))
    }

    /// Sets `prefix`: bits 9..=15 (1110100).
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 9, 7, v as u32))
    }
}

/// T2 wide LDM/STM hw1: 1110100 dir[1:0] 0 W L Rn[3:0]
#[derive(Clone, Copy)]
struct T2LdmStmHw1(u16);

impl T2LdmStmHw1 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `load`: bit 4.
    const fn with_load(self, v: bool) -> Self {
        Self(put16(self.0, 4, 1, v as u32))
    }

    /// Sets `w`: bit 5.
    const fn with_w(self, v: bool) -> Self {
        Self(put16(self.0, 5, 1, v as u32))
    }

    /// Sets `dir`: bits 7..=8 (01=IA, 10=DB).
    const fn with_dir(self, v: u8) -> Self {
        Self(put16(self.0, 7, 2, v as u32))
    }

    /// Sets `prefix`: bits 9..=15 (1110100).
    const fn with_prefix(self, v: u8) -> Self {
        Self(put16(self.0, 9, 7, v as u32))
    }
}

/// T2 DP imm hw2: 0 imm3[14:12] Rd[11:8] imm8[7:0]
/// Also used by MOVW/MOVT hw2
#[derive(Clone, Copy)]
struct T2DpImmHw2(u16);

impl T2DpImmHw2 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `rd`: bits 8..=11.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 8, 4, v as u32))
    }

    /// Sets `imm3`: bits 12..=14.
    const fn with_imm3(self, v: u8) -> Self {
        Self(put16(self.0, 12, 3, v as u32))
    }
}

/// T2 DP shifted reg hw2: 0 imm3[14:12] Rd[11:8] imm2[7:6] stype[5:4] Rm[3:0]
/// Also used by PKHBT/PKHTB
#[derive(Clone, Copy)]
struct T2DpRegHw2(u16);

impl T2DpRegHw2 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `stype`: bits 4..=5.
    const fn with_stype(self, v: u8) -> Self {
        Self(put16(self.0, 4, 2, v as u32))
    }

    /// Sets `imm2`: bits 6..=7.
    const fn with_imm2(self, v: u8) -> Self {
        Self(put16(self.0, 6, 2, v as u32))
    }

    /// Sets `rd`: bits 8..=11.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 8, 4, v as u32))
    }

    /// Sets `imm3`: bits 12..=14.
    const fn with_imm3(self, v: u8) -> Self {
        Self(put16(self.0, 12, 3, v as u32))
    }
}

/// T2 multiply-style hw2: Ra[15:12] Rd[11:8] op[7:4] Rm[3:0]
/// Used by MUL/MLA/MLS, DIV, DSP mul, parallel, sat arith, extend,
/// CLZ/RBIT, shift-by-register, TBB/TBH
#[derive(Clone, Copy)]
struct T2MulHw2(u16);

impl T2MulHw2 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put16(self.0, 0, 4, v as u32))
    }

    /// Sets `op`: bits 4..=7.
    const fn with_op(self, v: u8) -> Self {
        Self(put16(self.0, 4, 4, v as u32))
    }

    /// Sets `rd`: bits 8..=11.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 8, 4, v as u32))
    }

    /// Sets `ra`: bits 12..=15.
    const fn with_ra(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// T2 LDR/STR T3 hw2 / preload: Rt[15:12] imm12[11:0]
#[derive(Clone, Copy)]
struct T2RtImm12(u16);

impl T2RtImm12 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm12`: bits 0..=11.
    const fn with_imm12(self, v: u16) -> Self {
        Self(put16(self.0, 0, 12, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// T2 LDR/STR T4 hw2: Rt[15:12] 1 P U W imm8[7:0]
/// Also used by unprivileged load/store (with fixed P/U/W)
#[derive(Clone, Copy)]
struct T2RtPuwImm8(u16);

impl T2RtPuwImm8 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `w`: bit 8.
    const fn with_w(self, v: bool) -> Self {
        Self(put16(self.0, 8, 1, v as u32))
    }

    /// Sets `u`: bit 9.
    const fn with_u(self, v: bool) -> Self {
        Self(put16(self.0, 9, 1, v as u32))
    }

    /// Sets `p`: bit 10.
    const fn with_p(self, v: bool) -> Self {
        Self(put16(self.0, 10, 1, v as u32))
    }

    /// Sets `fixed`: bit 11 (always 1).
    const fn with_fixed(self, v: bool) -> Self {
        Self(put16(self.0, 11, 1, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// T2 dual-register + imm8 hw2: Rt[15:12] Rt2[11:8] imm8[7:0]
/// Used by LDRD/STRD, LDREX/STREX
#[derive(Clone, Copy)]
struct T2DualRegImm8(u16);

impl T2DualRegImm8 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put16(self.0, 0, 8, v as u32))
    }

    /// Sets `rt2`: bits 8..=11.
    const fn with_rt2(self, v: u8) -> Self {
        Self(put16(self.0, 8, 4, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put16(self.0, 12, 4, v as u32))
    }
}

/// T2 bit-field hw2: 0 imm3[14:12] Rd[11:8] imm2[7:6] 0 width5[4:0]
/// Used by BFI, BFC, UBFX, SBFX, SSAT, USAT
#[derive(Clone, Copy)]
struct T2BitFieldHw2(u16);

impl T2BitFieldHw2 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u16 {
        self.0
    }

    /// Sets `width5`: bits 0..=4.
    const fn with_width5(self, v: u8) -> Self {
        Self(put16(self.0, 0, 5, v as u32))
    }

    /// Sets `imm2`: bits 6..=7.
    const fn with_imm2(self, v: u8) -> Self {
        Self(put16(self.0, 6, 2, v as u32))
    }

    /// Sets `rd`: bits 8..=11.
    const fn with_rd(self, v: u8) -> Self {
        Self(put16(self.0, 8, 4, v as u32))
    }

    /// Sets `imm3`: bits 12..=14.
    const fn with_imm3(self, v: u8) -> Self {
        Self(put16(self.0, 12, 3, v as u32))
    }
}

// ---------------------------------------------------------------------------
// Thumb-2 (32-bit) helpers
// ---------------------------------------------------------------------------

/// Emit a 32-bit Thumb-2 instruction as two little-endian halfwords.
fn emit32_thumb(hw1: u16, hw2: u16) -> EncodedInst {
    EncodedInst::W32((hw2 as u32) << 16 | hw1 as u32)
}

/// Encode a 32-bit value into the Thumb modified immediate constant (12-bit encoding).
/// Returns the 12-bit value (i:imm3:imm8) or None if not representable.
/// The modified-immediate encoding of a user immediate.  As in LLVM, a
/// negative multiple of 2^32 (the spelling of "-0" for these) is 0x80000000.
fn thumb_modified_imm(imm: i64) -> Option<u16> {
    let value = if imm < 0 && imm as u32 == 0 {
        0x8000_0000
    } else {
        imm as u32
    };
    thumb_expand_imm_encoding(value)
}

pub(super) fn thumb_expand_imm_encoding(value: u32) -> Option<u16> {
    // Case 1: plain 8-bit
    if value <= 255 {
        return Some(value as u16);
    }
    let lo = value & 0xFF;
    // Case 2: 0x00XX00XX
    if lo != 0 && value == (lo | (lo << 16)) {
        return Some(0x100 | lo as u16);
    }
    // Case 3: 0xXX00XX00
    let hi = (value >> 8) & 0xFF;
    if hi != 0 && value == ((hi << 8) | (hi << 24)) {
        return Some(0x200 | hi as u16);
    }
    // Case 4: 0xXXXXXXXX
    if lo != 0 && value == (lo | (lo << 8) | (lo << 16) | (lo << 24)) {
        return Some(0x300 | lo as u16);
    }
    // Case 5: rotated 1:imm7
    for rot in 8u32..=31 {
        let unrotated = value.rotate_left(rot);
        if (0x80..=0xFF).contains(&unrotated) {
            let imm12 = (rot << 7) | (unrotated & 0x7F);
            return Some(imm12 as u16);
        }
    }
    None
}

/// Map mnemonic to Thumb-2 data processing opcode (4-bit).
fn t2_dp_opcode(m: Mnemonic) -> u8 {
    match m {
        Mnemonic::And | Mnemonic::Tst => 0b0000,
        Mnemonic::Bic => 0b0001,
        Mnemonic::Orr | Mnemonic::Mov => 0b0010,
        Mnemonic::Orn | Mnemonic::Mvn => 0b0011,
        Mnemonic::Eor | Mnemonic::Teq => 0b0100,
        Mnemonic::Add | Mnemonic::Cmn => 0b1000,
        Mnemonic::Adc => 0b1010,
        Mnemonic::Sbc => 0b1011,
        Mnemonic::Sub | Mnemonic::Cmp => 0b1101,
        Mnemonic::Rsb | Mnemonic::Neg => 0b1110,
        _ => panic!("not a T2 DP opcode: {}", m.name()),
    }
}

/// Whether a memory operand can use a 16-bit load/store encoding: those only
/// have plain offset addressing (no write-back, no post-index) and add a
/// register offset rather than subtracting it.
fn plain_offset_addressing(inst: &Instruction) -> bool {
    inst.operands.iter().all(|operand| match operand {
        Operand::Memory {
            offset,
            pre_index,
            writeback,
            ..
        } => {
            *pre_index
                && !*writeback
                && !matches!(
                    offset,
                    MemOffset::Reg(_, true) | MemOffset::RegShift(_, _, _, true)
                )
        }
        _ => true,
    })
}

/// LLVM's canonical form of a single-register load/store multiple.
///
/// A write-back LDMIA (or POP) of one register becomes a post-indexed
/// `ldr.w Rt, [Rn], #4`, and a write-back STMDB (or PUSH) a pre-indexed
/// `str.w Rt, [Rn, #-4]!`, unless a 16-bit LDM/PUSH/POP encodes it.
fn single_register_multiple(inst: &Instruction) -> Option<Instruction> {
    use Mnemonic::*;
    let (rn, mask, load) = match (inst.mnemonic, inst.operands.as_slice()) {
        (Push, [Operand::RegList(mask)]) => (SP, *mask, false),
        (Pop, [Operand::RegList(mask)]) => (SP, *mask, true),
        (Ldm | Ldmia | Ldmfd, [Operand::Reg(rn), Operand::RegList(mask)]) if inst.writeback => {
            (*rn, *mask, true)
        }
        (Stmdb | Stmfd, [Operand::Reg(rn), Operand::RegList(mask)]) if inst.writeback => {
            (*rn, *mask, false)
        }
        _ => return None,
    };
    if mask.count_ones() != 1 {
        return None;
    }
    let rt = mask.trailing_zeros() as u8;
    // Leave invalid lists (SP; PC in a store; the base with write-back) to
    // the multiple-register encoders, which reject them.
    let base_written_back = load && rt == rn && !matches!(inst.mnemonic, Push | Pop);
    if rt == SP || (!load && rt == PC) || base_written_back || (load && rn == SP && rt == SP) {
        return None;
    }
    if !inst.wide {
        let narrow = match inst.mnemonic {
            Push => rt <= 7 || rt == 14,
            Pop => rt <= 7 || rt == 15,
            Ldm | Ldmia | Ldmfd => rn <= 7 && rt <= 7 && rt != rn,
            _ => false,
        };
        if narrow {
            return None;
        }
    }
    Some(Instruction {
        mnemonic: if load { Ldr } else { Str },
        wide: true,
        writeback: false,
        operands: vec![
            Operand::Reg(rt),
            Operand::Memory {
                base: rn,
                offset: MemOffset::Imm(if load { 4 } else { -4 }),
                pre_index: !load,
                writeback: true,
            },
        ],
        ..inst.clone()
    })
}

/// Whether a 16-bit LDM/STM (T1) encodes this instruction.  The 16-bit LDM
/// writes back exactly when the base is not in the list, and the 16-bit STM
/// always writes back.
fn narrow_ldm_stm(inst: &Instruction) -> bool {
    use Mnemonic::*;
    let [Operand::Reg(rn), Operand::RegList(mask)] = inst.operands.as_slice() else {
        return false;
    };
    if inst.wide || *rn > 7 || mask & 0xFF00 != 0 {
        return false;
    }
    let base_in_list = mask & (1 << rn) != 0;
    match inst.mnemonic {
        Ldm | Ldmia | Ldmfd => inst.writeback != base_in_list,
        Stm | Stmia | Stmea => inst.writeback,
        _ => false,
    }
}

/// `subs pc, lr, #imm8` and its alias `movs pc, lr` (exception return):
/// the immediate, if `inst` is one of them.
pub(super) fn exception_return(inst: &Instruction) -> Option<u8> {
    if !inst.set_flags {
        return None;
    }
    match (inst.mnemonic, inst.operands.as_slice()) {
        (Mnemonic::Sub, [Operand::Reg(PC), Operand::Reg(LR), Operand::Imm(imm)]) => {
            u8::try_from(*imm).ok()
        }
        (Mnemonic::Mov, [Operand::Reg(PC), Operand::Reg(LR)]) => Some(0),
        _ => None,
    }
}

/// Predict whether this instruction will need a 32-bit (wide) encoding.
/// Called from instruction_size for instructions with both narrow and wide forms.
pub fn thumb_instruction_size(inst: &Instruction) -> u32 {
    use Mnemonic::*;
    if single_register_multiple(inst).is_some() || exception_return(inst).is_some() {
        return 4;
    }
    match inst.mnemonic {
        Bl => 4,
        // LDM/STM always wide in Thumb-2 (16-bit only has PUSH/POP and LDMIA!/STMIA! for low regs)
        // As in LLVM, LDM/STM on SP are never turned into PUSH/POP.
        Ldm | Ldmia | Ldmfd | Ldmdb | Stm | Stmia | Stmea | Stmdb | Stmfd => {
            if narrow_ldm_stm(inst) { 2 } else { 4 }
        }
        // No narrow form at all
        Rsb | Teq => 4,
        // Check operands for narrow feasibility
        Mov | Mvn | Add | Adc | Sub | Sbc | And | Orr | Eor | Bic | Cmp | Cmn | Tst => {
            match inst.operands.as_slice() {
                // MVN has no narrow immediate form
                [Operand::Reg(_), Operand::Imm(_)] if inst.mnemonic == Mvn => 4,
                // High register or large immediate -> wide
                [Operand::Reg(rd), Operand::Imm(imm)] if *rd > 7 || *imm < 0 || *imm > 255 => 4,
                // Rd, #imm without S flag (outside IT): narrow sets flags, need wide
                // Applies to MOV, ADD, SUB, ADC, SBC (not CMP which always sets flags)
                [Operand::Reg(rd), Operand::Imm(_)]
                    if !inst.set_flags
                        && !matches!(inst.mnemonic, Cmp | Cmn | Tst)
                        && inst.condition.is_none()
                        && *rd <= 7 =>
                {
                    4
                }
                [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)]
                    if *rd > 7 || *rn > 7 || *imm < 0 || *imm > 7 =>
                {
                    if matches!(inst.mnemonic, Add | Sub) {
                        let v = *imm as u32;
                        if *rd == 13 && *rn == 13 {
                            // ADD/SUB SP, SP, #imm7*4 (Format 13: 0..508)
                            if v.is_multiple_of(4) && v <= 508 {
                                2
                            } else {
                                4
                            }
                        } else if *rn == 13 && *rd <= 7 && matches!(inst.mnemonic, Add) {
                            // ADD Rd, SP, #imm8*4 (Format 12: 0..1020)
                            if v.is_multiple_of(4) && v <= 1020 {
                                2
                            } else {
                                4
                            }
                        } else if (inst.set_flags != inst.condition.is_some())
                            && *rd <= 7
                            && rn == rd
                            && *imm >= 0
                            && *imm <= 255
                        {
                            // Format 3: ADDS/SUBS Rd, #imm8 (Rd == Rn)
                            2
                        } else {
                            4
                        }
                    } else if *rd <= 7
                        && rn == rd
                        && *imm >= 0
                        && *imm <= 255
                        && matches!(inst.mnemonic, Cmp)
                    {
                        // Format 3: CMP Rd, #imm8
                        2
                    } else {
                        4
                    }
                }
                // 2-reg form: only MOV, ADD, CMP have hi-reg narrow (Format 5)
                [Operand::Reg(rd), Operand::Reg(rm)]
                    if (*rd > 7 || *rm > 7) && !matches!(inst.mnemonic, Mov | Add | Cmp) =>
                {
                    4
                }
                // 3-reg form: only ADD/SUB have dedicated 3-reg narrow;
                // ALU ops (AND, ORR, etc.) need Rd == Rn to collapse to 2-reg narrow
                [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)]
                    if *rd > 7 || *rn > 7 || *rm > 7 =>
                {
                    4
                }
                [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(_)]
                    if rd != rn && !matches!(inst.mnemonic, Add | Sub) =>
                {
                    4
                }
                // Shifted register operand -> always wide
                [_, _, Operand::Shifted(..)] => 4,
                [_, Operand::Shifted(..)] => 4,
                // MOV Rd, Rm (Format 5) doesn't set flags, always narrow
                [Operand::Reg(_), Operand::Reg(_)] if matches!(inst.mnemonic, Mov) => 2,
                // All remaining narrow forms (Formats 1-4) set flags implicitly.
                // Non-flag-setting narrow forms (ADD hi-reg, ADD/SUB SP, MOV hi-reg)
                // are already matched by earlier arms. In unified syntax, require
                // set_flags (or IT block) for the rest, unless always sets flags.
                _ if !inst.set_flags
                    && inst.condition.is_none()
                    && !matches!(inst.mnemonic, Cmp | Cmn | Tst) =>
                {
                    4
                }
                _ => 2,
            }
        }
        Ldr | Str | Ldrb | Strb | Ldrh | Strh | Ldrsb | Ldrsh if !plain_offset_addressing(inst) => {
            4
        }
        Ldrsb | Ldrsh => match inst.operands.as_slice() {
            [
                Operand::Reg(rt),
                Operand::Memory {
                    base,
                    offset: MemOffset::Reg(rm, false),
                    ..
                },
            ] if *rt <= 7 && *base <= 7 && *rm <= 7 => 2,
            _ => 4,
        },
        Ldr | Str | Ldrb | Strb | Ldrh | Strh => match inst.operands.as_slice() {
            // Pool reference: narrow for low regs, wide for high regs
            [Operand::Reg(rt), Operand::Pool(_)] if *rt <= 7 => 2,
            [Operand::Reg(_), Operand::Pool(_)] => 4,
            [
                Operand::Reg(rt),
                Operand::Memory {
                    base,
                    offset: MemOffset::Imm(imm),
                    ..
                },
            ] => {
                if *rt > 7 || (*base > 7 && *base != 13) {
                    return 4;
                }
                match inst.mnemonic {
                    Ldr | Str if *base == 13 => {
                        if *imm < 0 || *imm > 1020 || !(*imm as u32).is_multiple_of(4) {
                            4
                        } else {
                            2
                        }
                    }
                    Ldr | Str => {
                        if *imm < 0 || *imm > 124 || !(*imm as u32).is_multiple_of(4) {
                            4
                        } else {
                            2
                        }
                    }
                    Ldrb | Strb => {
                        if *imm < 0 || *imm > 31 {
                            4
                        } else {
                            2
                        }
                    }
                    Ldrh | Strh if (*imm < 0 || *imm > 62 || !(*imm as u32).is_multiple_of(2)) => 4,
                    _ => 2,
                }
            }
            [
                Operand::Reg(rt),
                Operand::Memory {
                    base,
                    offset: MemOffset::Reg(rm, _),
                    ..
                },
            ] => {
                if *rt > 7 || *base > 7 || *rm > 7 {
                    4
                } else {
                    2
                }
            }
            [
                Operand::Reg(rt),
                Operand::Memory {
                    offset: MemOffset::RegShift(..),
                    ..
                },
            ] => {
                let _ = rt;
                4
            }
            _ => 2,
        },
        Lsl | Lsr | Asr | Ror => match inst.operands.as_slice() {
            [Operand::Reg(rd), Operand::Reg(rm), ..] if *rd > 7 || *rm > 7 => 4,
            // Narrow shift encodings always set flags
            _ if inst.set_flags == inst.condition.is_some() => 4,
            _ => 2,
        },
        Mul => match inst.operands.as_slice() {
            [Operand::Reg(rd), Operand::Reg(_), Operand::Reg(rd2)]
                if (inst.set_flags != inst.condition.is_some())
                    && *rd <= 7
                    && *rd2 <= 7
                    && rd == rd2 =>
            {
                2
            }
            [Operand::Reg(rd), Operand::Reg(rm)]
                if (inst.set_flags != inst.condition.is_some()) && *rd <= 7 && *rm <= 7 =>
            {
                2
            }
            _ => 4,
        },
        Mla | Mls | Umull | Smull | Umlal | Smlal | Dmb | Dsb | Isb => 4,
        Push | Pop => match inst.operands.as_slice() {
            [Operand::RegList(mask)] if (*mask & 0x1F00) != 0 => 4,
            _ => 2,
        },
        Rev | Rev16 | Revsh | Sxth | Sxtb | Uxth | Uxtb => match inst.operands.as_slice() {
            [Operand::Reg(rd), Operand::Reg(rm)] if *rd > 7 || *rm > 7 => 4,
            // A rotation has no 16-bit form, except `ror #0`.
            [Operand::Reg(rd), Operand::Shifted(rm, _, amount)]
                if *rd > 7 || *rm > 7 || !matches!(**amount, Operand::Imm(0)) =>
            {
                4
            }
            _ => 2,
        },
        Neg => match inst.operands.as_slice() {
            [Operand::Reg(rd), Operand::Reg(rm)] if *rd > 7 || *rm > 7 => 4,
            // Narrow NEG always sets flags
            _ if inst.set_flags == inst.condition.is_some() => 4,
            _ => 2,
        },
        Adr => match inst.operands.as_slice() {
            [Operand::Reg(rd), _] if *rd > 7 => 4,
            _ => 2,
        },
        _ => 2,
    }
}

// ---------------------------------------------------------------------------
// Encoding entry point
// ---------------------------------------------------------------------------

pub fn encode_thumb(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    use Mnemonic::*;

    if super::system::is_system(inst.mnemonic) {
        return super::system::encode(inst, Isa::Thumb);
    }

    if let Some(canonical) = single_register_multiple(inst) {
        return encode_thumb_wide(&canonical, offset, symbols, equs, local_labels, section);
    }

    if let Some(imm) = exception_return(inst) {
        return Ok(emit32_thumb(0xF3DE, 0x8F00 | u16::from(imm)));
    }

    // Always-wide Thumb-2 instructions dispatch directly
    if is_always_t2(inst.mnemonic) {
        return encode_thumb_wide(inst, offset, symbols, equs, local_labels, section);
    }

    // If .W suffix is set, or the addressing mode has no 16-bit form, go
    // directly to wide encoding
    if inst.wide || !plain_offset_addressing(inst) {
        return encode_thumb_wide(inst, offset, symbols, equs, local_labels, section);
    }

    // Try narrow (16-bit) encoding first
    let narrow = match inst.mnemonic {
        Mov => encode_mov(inst),
        Mvn => match inst.operands.as_slice() {
            [Operand::Reg(_), Operand::Reg(_)] => encode_alu(inst),
            // There is no 16-bit MVN with an immediate (MOV would be wrong).
            _ => Err(AsmError::new(inst.line, "MVN has no 16-bit form here")),
        },
        Add => encode_add(inst, offset, symbols, equs, local_labels, section),
        Sub => encode_sub(inst, offset),
        Cmp => encode_cmp(inst),
        // CMN has no 16-bit immediate or high-register form.
        Cmn => match inst.operands.as_slice() {
            [Operand::Reg(_), Operand::Reg(_)] => encode_alu(inst),
            _ => Err(AsmError::new(inst.line, "CMN has no 16-bit form here")),
        },
        And | Orr | Eor | Bic | Adc | Sbc | Tst | Neg | Mul => encode_alu(inst),
        Lsl | Lsr | Asr | Ror => encode_shift(inst),
        Ldr => encode_ldr(inst, offset, symbols, equs, local_labels, section),
        Str => encode_str(inst),
        Ldrb => encode_ldrb(inst),
        Strb => encode_strb(inst),
        Ldrh => encode_ldrh(inst),
        Strh => encode_strh(inst),
        Ldrsb | Ldrsh => encode_ldrs_narrow(inst),
        Push => encode_push(inst),
        Pop => encode_pop(inst),
        B => encode_branch(inst, offset, symbols, equs, local_labels, section),
        Bl => encode_bl(inst, offset, symbols, equs, local_labels, section),
        Bx => encode_bx(inst),
        Blx => encode_blx(inst),
        Nop => Ok(emit16(0xBF00)),
        Svc => encode_svc(inst),
        // A target the 16-bit ADR cannot reach (backward, too far, or
        // misaligned) uses ADR.W; relaxation accounts for the larger size.
        Adr => encode_adr(inst, offset, symbols, equs, local_labels, section)
            .or_else(|_| encode_adr_wide(inst, offset, symbols, equs, local_labels, section)),
        Rev | Rev16 | Revsh | Sxth | Sxtb | Uxth | Uxtb => encode_misc_thumb(inst),
        Wfi => Ok(emit16(0xBF30)),
        Hint => match inst.operands.as_slice() {
            [Operand::Imm(n)] if (0..=15).contains(n) => Ok(emit16(0xBF00 | (*n as u16) << 4)),
            _ => Err(AsmError::new(inst.line, "HINT: no 16-bit form")),
        },
        Trap => Ok(emit16(0xDEFE)),
        Yield => Ok(emit16(0xBF10)),
        Udf => match inst.operands.as_slice() {
            [Operand::Imm(imm)] if (0..=0xFF).contains(imm) => Ok(emit16(0xDE00 | *imm as u16)),
            _ => Err(AsmError::new(inst.line, "UDF: immediate must be 0..255")),
        },
        Wfe => Ok(emit16(0xBF20)),
        Sev => Ok(emit16(0xBF40)),
        Bkpt => encode_bkpt(inst),
        Cbz => encode_cbz_cbnz(inst, offset, symbols, equs, local_labels, section),
        Cbnz => encode_cbz_cbnz(inst, offset, symbols, equs, local_labels, section),
        It => encode_it(inst),
        Dmb => encode_barrier_thumb(inst, 0x5),
        Dsb => encode_barrier_thumb(inst, 0x4),
        Isb => encode_barrier_thumb(inst, 0x6),
        Ldm | Ldmia | Ldmfd => encode_ldm_narrow(inst),
        Stm | Stmia | Stmea | Stmdb | Stmfd => encode_stm_narrow(inst),
        Rsb => Err(AsmError::new(inst.line, "RSB requires wide encoding")),
        _ => Err(AsmError::new(
            inst.line,
            format!("{} is not supported in narrow Thumb", inst.mnemonic.name()),
        )),
    };

    match narrow {
        Ok(bytes) => Ok(bytes),
        Err(e) => {
            // Instructions where narrow failure should not fall through to wide
            if matches!(inst.mnemonic, Cbz | Cbnz | It | Bkpt)
                || (inst.mnemonic == Hint && inst.narrow)
            {
                return Err(e);
            }
            encode_thumb_wide(inst, offset, symbols, equs, local_labels, section)
        }
    }
}

/// Returns true for mnemonics that are always 32-bit in Thumb-2.
fn is_always_t2(m: Mnemonic) -> bool {
    use Mnemonic::*;
    matches!(
        m,
        Movw | Movt
            | Addw
            | Subw
            | Orn
            | Sdiv
            | Udiv
            | Mls
            | Mla
            | Smlal
            | Umlal
            | Umull
            | Smull
            | Clz
            | Rbit
            | Bfi
            | Bfc
            | Ubfx
            | Sbfx
            | Ldrd
            | Strd
            | Ldrex
            | Strex
            | Ldrexb
            | Ldrexd
            | Strexd
            | Strexb
            | Ldrexh
            | Strexh
            | Clrex
            | Mrs
            | Msr
            | Tbb
            | Tbh
            | Ssat
            | Usat
            | Ldrt
            | Strt
            | Ldrbt
            | Strbt
            | Ldrht
            | Strht
            | Ldrsbt
            | Ldrsht
            | Pld
            | Pldw
            | Pli
            | Smmul
            | Smmla
            | Smmls
            | Smulbb
            | Smulbt
            | Smultb
            | Smultt
            | Smlabb
            | Smlabt
            | Smlatb
            | Smlatt
            | Smlalbb
            | Smlalbt
            | Smlaltb
            | Smlaltt
            | Smuad
            | Smusd
            | Smlad
            | Smlsd
            | Smlald
            | Smlsld
            | Smuadx
            | Smusdx
            | Smladx
            | Smlsdx
            | Smmulr
            | Smmlar
            | Smmlsr
            | Smulwb
            | Smulwt
            | Smlawb
            | Smlawt
            | Smlaldx
            | Smlsldx
            | Umaal
            | Ssat16
            | Usat16
            | Usad8
            | Usada8
            | Sadd16
            | Sadd8
            | Ssub16
            | Ssub8
            | Uadd16
            | Uadd8
            | Usub16
            | Usub8
            | Qadd16
            | Qadd8
            | Qsub16
            | Qsub8
            | Shadd16
            | Shadd8
            | Shsub16
            | Shsub8
            | Uhadd16
            | Uhadd8
            | Uhsub16
            | Uhsub8
            | Uqadd16
            | Uqadd8
            | Uqsub16
            | Uqsub8
            | Sasx
            | Ssax
            | Uasx
            | Usax
            | Qasx
            | Qsax
            | Shasx
            | Shsax
            | Uhasx
            | Uhsax
            | Uqasx
            | Uqsax
            | Qadd
            | Qdadd
            | Qsub
            | Qdsub
            | Pkhbt
            | Pkhtb
            | Sel
            | Sxtab
            | Sxtah
            | Uxtab
            | Uxtah
            | Sxtab16
            | Uxtab16
            | Sxtb16
            | Uxtb16
            // VFP (always 32-bit)
            | Vadd | Vsub | Vmul | Vdiv
            | Vmla | Vmls | Vnmla | Vnmls | Vnmul | Vfma | Vfms | Vfnma | Vfnms
            | Vsqrt | Vabs | Vneg
            | Vmov | Vcmp | Vcmpe
            | Vcvt | Vcvtr
            | Vldr | Vstr
            | Vpush | Vpop
            | Vldm | Vldmdb | Vstm | Vstmdb
            | Fldmiax | Fldmdbx | Fstmiax | Fstmdbx
            | Vmrs | Vmsr
            | Ldmdb
            | Dbg
            | Rrx
    )
}

/// Wide (32-bit Thumb-2) encoding dispatch.
fn encode_thumb_wide(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    use Mnemonic::*;
    match inst.mnemonic {
        // Data processing (wide)
        Mov | Mvn | Add | Adc | Sub | Sbc | Rsb | Neg | And | Orr | Orn | Eor | Bic | Cmp | Cmn
        | Tst | Teq => encode_t2_data_proc(inst),
        // Move wide immediate
        Movw | Movt => encode_t2_movw_movt(inst),
        Addw | Subw => encode_t2_addw_subw(inst),
        // Shifts (wide)
        Lsl | Lsr | Asr | Ror | Rrx => encode_t2_shift(inst),
        // Multiply / divide
        Mul | Mla | Mls => encode_t2_mul(inst),
        Umull | Smull | Umlal | Smlal => encode_t2_long_mul(inst),
        Sdiv | Udiv => encode_t2_div(inst),
        // Load/store (wide)
        Ldr | Str | Ldrb | Strb | Ldrh | Strh | Ldrsb | Ldrsh => {
            encode_t2_ldr_str(inst, offset, symbols, equs, local_labels, section)
        }
        Ldrd | Strd => encode_t2_ldrd_strd(inst, offset, symbols, equs, local_labels, section),
        // Load/store multiple (wide)
        Ldm | Ldmia | Ldmfd | Ldmdb => encode_t2_ldm(inst),
        Stm | Stmia | Stmea | Stmdb | Stmfd => encode_t2_stm(inst),
        Push => encode_t2_push(inst),
        Pop => encode_t2_pop(inst),
        // Branch (wide)
        B => encode_t2_branch(inst, offset, symbols, equs, local_labels, section),
        Bl => encode_bl(inst, offset, symbols, equs, local_labels, section),
        // Bit manipulation
        Clz => encode_t2_clz_rbit(inst, 0b1011, 0b1000),
        Rbit => encode_t2_clz_rbit(inst, 0b1001, 0b1010),
        Bfi => encode_t2_bfi(inst),
        Bfc => encode_t2_bfc(inst),
        Ubfx => encode_t2_bfx(inst, false),
        Sbfx => encode_t2_bfx(inst, true),
        // Exclusive load/store
        Ldrex => encode_t2_ldrex(inst),
        Strex => encode_t2_strex(inst),
        Ldrexb | Ldrexh => encode_t2_ldrex_bh(inst),
        Ldrexd | Strexd => encode_t2_exclusive_double(inst),
        Strexb | Strexh => encode_t2_strex_bh(inst),
        Clrex => Ok(emit32_thumb(0xF3BF, 0x8F2F)),
        // System
        Mrs => encode_t2_mrs(inst),
        Msr => encode_t2_msr(inst),
        // Table branch
        Tbb => encode_t2_tb(inst, false),
        Tbh => encode_t2_tb(inst, true),
        // Saturation
        Ssat => encode_t2_ssat(inst),
        Usat => encode_t2_usat(inst),
        // Byte reversal / extend (wide forms)
        Rev | Rev16 | Revsh | Sxth | Sxtb | Uxth | Uxtb | Sxtb16 | Uxtb16 => encode_t2_extend(inst),
        // Extend and add
        Sxtab | Sxtah | Uxtab | Uxtah | Sxtab16 | Uxtab16 => encode_t2_extend_add(inst),
        // DSP multiply
        Smmul | Smmulr | Smmla | Smmlar | Smmls | Smmlsr | Smulbb | Smulbt | Smultb | Smultt
        | Smlabb | Smlabt | Smlatb | Smlatt | Smulwb | Smulwt | Smlawb | Smlawt | Smuad
        | Smuadx | Smusd | Smusdx | Smlad | Smladx | Smlsd | Smlsdx | Usad8 | Usada8 => {
            encode_t2_dsp_mul(inst)
        }
        Smlalbb | Smlalbt | Smlaltb | Smlaltt | Smlald | Smlaldx | Smlsld | Smlsldx | Umaal => {
            encode_t2_dsp_long_mul(inst)
        }
        Ssat16 | Usat16 => encode_t2_sat16(inst),
        // Parallel arithmetic
        Sadd16 | Sadd8 | Ssub16 | Ssub8 | Uadd16 | Uadd8 | Usub16 | Usub8 | Qadd16 | Qadd8
        | Qsub16 | Qsub8 | Shadd16 | Shadd8 | Shsub16 | Shsub8 | Uhadd16 | Uhadd8 | Uhsub16
        | Uhsub8 | Uqadd16 | Uqadd8 | Uqsub16 | Uqsub8 | Sasx | Ssax | Uasx | Usax | Qasx
        | Qsax | Shasx | Shsax | Uhasx | Uhsax | Uqasx | Uqsax => encode_t2_parallel(inst),
        // Saturating arithmetic
        Qadd | Qdadd | Qsub | Qdsub => encode_t2_sat_arith(inst),
        // Packing
        Pkhbt | Pkhtb => encode_t2_pkhbt(inst),
        Sel => encode_t2_sel(inst),
        // Hints / system (wide)
        Nop => Ok(emit32_thumb(0xF3AF, 0x8000)),
        Yield => Ok(emit32_thumb(0xF3AF, 0x8001)),
        Wfe => Ok(emit32_thumb(0xF3AF, 0x8002)),
        Wfi => Ok(emit32_thumb(0xF3AF, 0x8003)),
        Sev => Ok(emit32_thumb(0xF3AF, 0x8004)),
        Udf => match inst.operands.as_slice() {
            [Operand::Imm(imm)] if (0..=0xFFFF).contains(imm) => {
                let imm = *imm as u16;
                Ok(emit32_thumb(0xF7F0 | (imm >> 12), 0xA000 | (imm & 0xFFF)))
            }
            _ => Err(AsmError::new(
                inst.line,
                "UDF.W: immediate must be 0..65535",
            )),
        },
        Dmb => encode_barrier_thumb(inst, 0x5),
        Dsb => encode_barrier_thumb(inst, 0x4),
        Isb => encode_barrier_thumb(inst, 0x6),
        Dbg => encode_t2_dbg(inst),
        Hint => match inst.operands.as_slice() {
            [Operand::Imm(n)] if (0..=239).contains(n) && !inst.narrow => {
                Ok(emit32_thumb(0xF3AF, 0x8000 | *n as u16))
            }
            _ => Err(AsmError::new(
                inst.line,
                "HINT: the immediate must be 0..239",
            )),
        },
        // Unprivileged load/store
        Ldrt | Ldrbt | Ldrht | Ldrsbt | Ldrsht | Strt | Strbt | Strht => {
            encode_t2_ldr_str_unpriv(inst)
        }
        Pld | Pldw | Pli => encode_t2_preload(inst),
        Adr => encode_adr_wide(inst, offset, symbols, equs, local_labels, section),
        _ => Err(AsmError::new(
            inst.line,
            format!("{} is not supported in Thumb state", inst.mnemonic.name()),
        )),
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn emit16(hw: u16) -> EncodedInst {
    EncodedInst::W16(hw)
}

/// Narrow Thumb encodings only have 3-bit register fields.  Callers must
/// ensure r <= 7 via match guards (or `require_lo`); panics if not.
#[track_caller]
fn lo(r: Reg) -> u8 {
    assert!(r <= 7, "low register expected");
    r
}

fn require_lo(r: Reg, line: usize, ctx: &str) -> Result<u8, AsmError> {
    if r > 7 {
        Err(AsmError::new(
            line,
            format!("{ctx}: register R{} must be R0-R7", r),
        ))
    } else {
        Ok(r)
    }
}

fn imm_u8(val: i64, line: usize) -> Result<u8, AsmError> {
    if !(0..=255).contains(&val) {
        Err(AsmError::new(
            line,
            format!("immediate {val} out of range 0..255"),
        ))
    } else {
        Ok(val as u8)
    }
}

// ---------------------------------------------------------------------------
// Individual encoders
// ---------------------------------------------------------------------------

fn encode_mov(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // MOVS Rd, #imm8 (Rd low) -- narrow only when S flag set or inside IT block
        [Operand::Reg(rd), Operand::Imm(imm)]
            if *rd <= 7 && (inst.set_flags != inst.condition.is_some()) =>
        {
            let hw = DataImm8::ZERO
                .with_prefix(true)
                .with_op(0b00)
                .with_rd(require_lo(*rd, line, "MOVS")?)
                .with_imm8(imm_u8(*imm, line)?);
            Ok(emit16(hw.raw_value()))
        }
        // MOV Rd, Rm (any registers, format 5); it never sets flags
        [Operand::Reg(rd), Operand::Reg(rm)] if !inst.set_flags => {
            let hw = HiRegOp::ZERO
                .with_prefix(0b010001)
                .with_op(0b10)
                .with_rd(*rd)
                .with_rm(*rm);
            Ok(emit16(hw.raw_value()))
        }
        // MOVS Rd, Rm (low registers only, encoded as LSL Rd, Rm, #0, which
        // is not allowed inside an IT block)
        [Operand::Reg(rd), Operand::Reg(rm)]
            if *rd <= 7 && *rm <= 7 && inst.condition.is_none() =>
        {
            let hw = ShiftImm::ZERO
                .with_op(0b00)
                .with_imm5(0)
                .with_rm(require_lo(*rm, line, "MOVS")?)
                .with_rd(require_lo(*rd, line, "MOVS")?);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for MOV")),
    }
}

fn encode_add(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // ADD Rd, SP, #imm8 (Format 12); it never sets flags
        [Operand::Reg(rd), Operand::Reg(SP), Operand::Imm(imm)] if *rd <= 7 && !inst.set_flags => {
            let scaled = *imm as u32;
            if !scaled.is_multiple_of(4) || scaled > 1020 {
                return Err(AsmError::new(
                    line,
                    "ADD Rd, SP, #imm: immediate must be 0..1020, word-aligned",
                ));
            }
            let hw = LoadAddr::ZERO
                .with_prefix(0b1010)
                .with_sp(true)
                .with_rd(require_lo(*rd, line, "ADD")?)
                .with_imm8((scaled / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // ADD SP, SP, #imm7 (Format 13); it never sets flags
        [Operand::Reg(SP), Operand::Reg(SP), Operand::Imm(imm)]
        | [Operand::Reg(SP), Operand::Imm(imm)]
            if !inst.set_flags =>
        {
            let scaled = *imm as u32;
            if !scaled.is_multiple_of(4) || scaled > 508 {
                return Err(AsmError::new(
                    line,
                    "ADD SP, #imm: immediate must be 0..508, word-aligned",
                ));
            }
            let hw = AdjustSp::ZERO
                .with_prefix(0b10110000u8)
                .with_sub(false)
                .with_imm7((scaled / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // ADDS Rd, Rn, #imm8 (Format 3) when Rd == Rn
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        // LLVM prefers the 3-bit immediate form (below) for #0..#7.
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)]
            if (inst.set_flags != inst.condition.is_some())
                && *rd <= 7
                && rd == rn
                && *imm > 7
                && *imm <= 255 =>
        {
            let hw = DataImm8::ZERO
                .with_prefix(true)
                .with_op(0b10)
                .with_rd(require_lo(*rd, line, "ADDS")?)
                .with_imm8(*imm as u8);
            Ok(emit16(hw.raw_value()))
        }
        // ADDS Rd, Rn, #imm3 (Format 2)
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)]
            if (inst.set_flags != inst.condition.is_some())
                && *rd <= 7
                && *rn <= 7
                && *imm >= 0
                && *imm <= 7 =>
        {
            let hw = AddSubRegImm3::ZERO
                .with_prefix(0b11)
                .with_rd(require_lo(*rd, line, "ADD")?)
                .with_rn(require_lo(*rn, line, "ADD")?)
                .with_rm_imm3(*imm as u8)
                .with_imm_flag(true)
                .with_op(false);
            Ok(emit16(hw.raw_value()))
        }
        // ADDS Rd, Rn, Rm (Format 2)
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)]
            if (inst.set_flags != inst.condition.is_some()) && *rd <= 7 && *rn <= 7 && *rm <= 7 =>
        {
            let hw = AddSubRegImm3::ZERO
                .with_prefix(0b11)
                .with_rd(require_lo(*rd, line, "ADD")?)
                .with_rn(require_lo(*rn, line, "ADD")?)
                .with_rm_imm3(require_lo(*rm, line, "ADD")?)
                .with_imm_flag(false)
                .with_op(false);
            Ok(emit16(hw.raw_value()))
        }
        // ADDS Rd, #imm8 (Format 3)
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Imm(imm)]
            if (inst.set_flags != inst.condition.is_some()) && *rd <= 7 =>
        {
            let hw = DataImm8::ZERO
                .with_prefix(true)
                .with_op(0b10)
                .with_rd(require_lo(*rd, line, "ADDS")?)
                .with_imm8(imm_u8(*imm, line)?);
            Ok(emit16(hw.raw_value()))
        }
        // ADDS Rdn, Rm (low registers, Format 2 with Rn = Rd)
        [Operand::Reg(rd), Operand::Reg(rm)]
            if inst.set_flags && inst.condition.is_none() && *rd <= 7 && *rm <= 7 =>
        {
            let hw = AddSubRegImm3::ZERO
                .with_prefix(0b11)
                .with_rd(lo(*rd))
                .with_rn(lo(*rd))
                .with_rm_imm3(lo(*rm))
                .with_imm_flag(false)
                .with_op(false);
            Ok(emit16(hw.raw_value()))
        }
        // ADD Rdn, Rm without flags (Format 5, any registers)
        [Operand::Reg(rd), Operand::Reg(rm)] if !inst.set_flags => {
            let hw = HiRegOp::ZERO
                .with_prefix(0b010001)
                .with_op(0b00)
                .with_rd(*rd)
                .with_rm(*rm);
            Ok(emit16(hw.raw_value()))
        }
        // ADD Rd, PC, #imm (label, Format 12 = ADR)
        [Operand::Reg(rd), Operand::Expr(expr)] if *rd <= 7 => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(4) & !3; // Thumb PC is aligned
            let disp = target.wrapping_sub(pc);
            if disp % 4 != 0 || disp > 1020 {
                return Err(AsmError::new(line, "ADD PC-relative: offset out of range"));
            }
            let hw = LoadAddr::ZERO
                .with_prefix(0b1010)
                .with_sp(false)
                .with_rd(require_lo(*rd, line, "ADD")?)
                .with_imm8((disp / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "invalid operands for ADD in Thumb mode",
        )),
    }
}

fn encode_sub(inst: &Instruction, _offset: u32) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // SUB SP, SP, #imm7 (Format 13); it never sets flags
        [Operand::Reg(SP), Operand::Reg(SP), Operand::Imm(imm)]
        | [Operand::Reg(SP), Operand::Imm(imm)]
            if !inst.set_flags =>
        {
            let scaled = *imm as u32;
            if !scaled.is_multiple_of(4) || scaled > 508 {
                return Err(AsmError::new(
                    line,
                    "SUB SP, #imm: immediate must be 0..508, word-aligned",
                ));
            }
            let hw = AdjustSp::ZERO
                .with_prefix(0b10110000u8)
                .with_sub(true)
                .with_imm7((scaled / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // SUBS Rd, Rn, #imm8 (Format 3) when Rd == Rn
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        // LLVM prefers the 3-bit immediate form (below) for #0..#7.
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)]
            if (inst.set_flags != inst.condition.is_some())
                && *rd <= 7
                && rd == rn
                && *imm > 7
                && *imm <= 255 =>
        {
            let hw = DataImm8::ZERO
                .with_prefix(true)
                .with_op(0b11)
                .with_rd(require_lo(*rd, line, "SUBS")?)
                .with_imm8(*imm as u8);
            Ok(emit16(hw.raw_value()))
        }
        // SUBS Rd, Rn, #imm3
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)]
            if (inst.set_flags != inst.condition.is_some())
                && *rd <= 7
                && *rn <= 7
                && *imm >= 0
                && *imm <= 7 =>
        {
            let hw = AddSubRegImm3::ZERO
                .with_prefix(0b11)
                .with_rd(require_lo(*rd, line, "SUB")?)
                .with_rn(require_lo(*rn, line, "SUB")?)
                .with_rm_imm3(*imm as u8)
                .with_imm_flag(true)
                .with_op(true);
            Ok(emit16(hw.raw_value()))
        }
        // SUBS Rd, Rn, Rm
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)]
            if (inst.set_flags != inst.condition.is_some()) && *rd <= 7 && *rn <= 7 && *rm <= 7 =>
        {
            let hw = AddSubRegImm3::ZERO
                .with_prefix(0b11)
                .with_rd(require_lo(*rd, line, "SUB")?)
                .with_rn(require_lo(*rn, line, "SUB")?)
                .with_rm_imm3(require_lo(*rm, line, "SUB")?)
                .with_imm_flag(false)
                .with_op(true);
            Ok(emit16(hw.raw_value()))
        }
        // SUBS Rd, #imm8
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Imm(imm)]
            if (inst.set_flags != inst.condition.is_some()) && *rd <= 7 =>
        {
            let hw = DataImm8::ZERO
                .with_prefix(true)
                .with_op(0b11)
                .with_rd(require_lo(*rd, line, "SUBS")?)
                .with_imm8(imm_u8(*imm, line)?);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "invalid operands for SUB in Thumb mode",
        )),
    }
}

fn encode_cmp(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // CMP Rn, #imm8 (Format 3)
        [Operand::Reg(rn), Operand::Imm(imm)] if *rn <= 7 => {
            let hw = DataImm8::ZERO
                .with_prefix(true)
                .with_op(0b01)
                .with_rd(require_lo(*rn, line, "CMP")?)
                .with_imm8(imm_u8(*imm, line)?);
            Ok(emit16(hw.raw_value()))
        }
        // CMP Rn, Rm (low regs, Format 4)
        [Operand::Reg(rn), Operand::Reg(rm)] if *rn <= 7 && *rm <= 7 => {
            let hw = AluOp::ZERO
                .with_prefix(true)
                .with_op(0b1010)
                .with_rm(require_lo(*rm, line, "CMP")?)
                .with_rd(require_lo(*rn, line, "CMP")?);
            Ok(emit16(hw.raw_value()))
        }
        // CMP Rn, Rm (high regs, Format 5)
        [Operand::Reg(rn), Operand::Reg(rm)] => {
            let hw = HiRegOp::ZERO
                .with_prefix(0b010001)
                .with_op(0b01)
                .with_rd(*rn)
                .with_rm(*rm);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "invalid operands for CMP in Thumb mode",
        )),
    }
}

fn encode_alu(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // Narrow ALU encodings set the flags exactly when outside an IT block, so
    // they need the S suffix outside one and no S inside one (TST and CMN
    // always set flags).
    let always_sets_flags = matches!(inst.mnemonic, Mnemonic::Tst | Mnemonic::Cmn);
    if !always_sets_flags && inst.set_flags == inst.condition.is_some() {
        return Err(AsmError::new(
            line,
            "narrow ALU requires S flag in unified syntax",
        ));
    }
    let (rd, rm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => (*rd, *rm),
        // 3-operand form where Rd == Rn: collapse to 2-reg (AND Rd, Rd, Rm -> ANDS Rd, Rm)
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] if rd == rn => (*rd, *rm),
        // MUL Rd, Rn, Rd - three-operand form (Rd must match first and third)
        [Operand::Reg(rd), Operand::Reg(rm), Operand::Reg(rd2)]
            if inst.mnemonic == Mnemonic::Mul && rd == rd2 =>
        {
            (*rd, *rm)
        }
        _ => return Err(AsmError::new(line, "ALU ops require two low registers")),
    };

    let opcode = match inst.mnemonic {
        Mnemonic::And => 0b0000,
        Mnemonic::Eor => 0b0001,
        Mnemonic::Adc => 0b0101,
        Mnemonic::Sbc => 0b0110,
        Mnemonic::Tst => 0b1000,
        Mnemonic::Neg => 0b1001, // RSB Rd, Rm, #0
        Mnemonic::Cmn => 0b1011,
        Mnemonic::Orr => 0b1100,
        Mnemonic::Mul => 0b1101,
        Mnemonic::Bic => 0b1110,
        Mnemonic::Mvn => 0b1111,
        _ => return Err(AsmError::new(line, "unsupported ALU operation")),
    };

    let hw = AluOp::ZERO
        .with_prefix(true)
        .with_op(opcode)
        .with_rm(require_lo(rm, line, "ALU")?)
        .with_rd(require_lo(rd, line, "ALU")?);
    Ok(emit16(hw.raw_value()))
}

fn encode_shift(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let op = match inst.mnemonic {
        Mnemonic::Lsl => 0b00u8,
        Mnemonic::Lsr => 0b01,
        Mnemonic::Asr => 0b10,
        Mnemonic::Ror => {
            // ROR is only register-register in Thumb (Format 4)
            // Narrow encoding always sets flags; require set_flags for unified syntax.
            return match inst.operands.as_slice() {
                [Operand::Reg(rd), Operand::Reg(rm)]
                    if inst.set_flags != inst.condition.is_some() =>
                {
                    let hw = AluOp::ZERO
                        .with_prefix(true)
                        .with_op(0b0111)
                        .with_rm(require_lo(*rm, line, "ROR")?)
                        .with_rd(require_lo(*rd, line, "ROR")?);
                    Ok(emit16(hw.raw_value()))
                }
                _ => Err(AsmError::new(
                    line,
                    "ROR in Thumb only supports register form",
                )),
            };
        }
        _ => unreachable!(),
    };

    match inst.operands.as_slice() {
        // LSL/LSR/ASR Rd, Rm, #imm5 (Format 1)
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Reg(_), Operand::Imm(imm)]
        | [Operand::Reg(rd), Operand::Imm(imm)]
            if inst.set_flags != inst.condition.is_some() =>
        {
            // `lsls Rd, #imm` is `lsls Rd, Rd, #imm`.
            let rm = match inst.operands.as_slice() {
                [_, Operand::Reg(rm), _] => rm,
                _ => rd,
            };
            let valid = match inst.mnemonic {
                Mnemonic::Lsl => (0..=31).contains(imm),
                _ => (1..=32).contains(imm),
            };
            if !valid {
                return Err(AsmError::new(line, "shift amount out of range"));
            }
            // ARM encodes LSR #32 and ASR #32 as imm5=0
            let imm5 = (*imm as u8) & 0x1F;
            let hw = ShiftImm::ZERO
                .with_op(op)
                .with_imm5(imm5)
                .with_rm(require_lo(*rm, line, "shift")?)
                .with_rd(require_lo(*rd, line, "shift")?);
            Ok(emit16(hw.raw_value()))
        }
        // LSL/LSR/ASR Rd, Rm (Format 4, register shift)
        // Narrow encoding always sets flags; require set_flags (or IT block) for unified syntax.
        [Operand::Reg(rd), Operand::Reg(rm)] if inst.set_flags != inst.condition.is_some() => {
            let alu_op = match inst.mnemonic {
                Mnemonic::Lsl => 0b0010,
                Mnemonic::Lsr => 0b0011,
                Mnemonic::Asr => 0b0100,
                _ => unreachable!(),
            };
            let hw = AluOp::ZERO
                .with_prefix(true)
                .with_op(alu_op)
                .with_rm(require_lo(*rm, line, "shift")?)
                .with_rd(require_lo(*rd, line, "shift")?);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for shift")),
    }
}

/// LDRSB/LDRSH Rt, [Rn, Rm] (16-bit, register offset only).
fn encode_ldrs_narrow(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, false),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *rm <= 7 => {
            let opcode = if inst.mnemonic == Mnemonic::Ldrsb {
                0b011
            } else {
                0b111
            };
            let hw = LdrStrRegOff::ZERO
                .with_prefix(0b0101)
                .with_opcode(opcode)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_rm(lo(*rm));
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(
            inst.line,
            "LDRSB/LDRSH has no 16-bit form here",
        )),
    }
}

fn encode_ldr(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // LDR Rt, [Rn, #imm] (word, Format 9)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *base != 13 => {
            let val = *imm as u32;
            if !val.is_multiple_of(4) || val > 124 {
                return Err(AsmError::new(
                    line,
                    "LDR [Rn, #imm]: offset must be 0..124, word-aligned",
                ));
            }
            let hw = LdrStrImm::ZERO
                .with_prefix(0b011)
                .with_load(true)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_imm5((val / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // LDR Rt, [PC, #imm] (literal, Format 6)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base: PC,
                offset: MemOffset::Imm(imm),
                pre_index: true,
                writeback: false,
            },
        ] if *rt <= 7 && (0..=1020).contains(imm) && imm % 4 == 0 => {
            let hw = PcRelLdr::ZERO
                .with_prefix(0b01001)
                .with_rt(lo(*rt))
                .with_imm8((*imm / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // LDR Rt, [SP, #imm] (Format 11)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base: SP,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 => {
            let val = *imm as u32;
            if !val.is_multiple_of(4) || val > 1020 {
                return Err(AsmError::new(
                    line,
                    "LDR [SP, #imm]: offset must be 0..1020, word-aligned",
                ));
            }
            let hw = SpRelLdrStr::ZERO
                .with_prefix(0b1001)
                .with_load(true)
                .with_rt(lo(*rt))
                .with_imm8((val / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // LDR Rt, [Rn, Rm] (register offset, Format 7)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, _),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *rm <= 7 => {
            let hw = LdrStrRegOff::ZERO
                .with_prefix(0b0101)
                .with_opcode(0b100)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_rm(lo(*rm));
            Ok(emit16(hw.raw_value()))
        }
        // LDR Rt, label (PC-relative, Format 6)
        [Operand::Reg(rt), Operand::Expr(expr)] if *rt <= 7 => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(4) & !3;
            let disp = target.wrapping_sub(pc);
            if disp % 4 != 0 || disp > 1020 {
                return Err(AsmError::new(
                    line,
                    "LDR PC-relative: offset out of range (0..1020, word-aligned)",
                ));
            }
            let hw = PcRelLdr::ZERO
                .with_prefix(0b01001)
                .with_rt(lo(*rt))
                .with_imm8((disp / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "invalid operands for LDR in Thumb mode",
        )),
    }
}

fn encode_str(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // STR Rt, [Rn, #imm] (word, Format 9)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *base != 13 => {
            let val = *imm as u32;
            if !val.is_multiple_of(4) || val > 124 {
                return Err(AsmError::new(
                    line,
                    "STR [Rn, #imm]: offset must be 0..124, word-aligned",
                ));
            }
            let hw = LdrStrImm::ZERO
                .with_prefix(0b011)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_imm5((val / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // STR Rt, [SP, #imm] (Format 11)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base: SP,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 => {
            let val = *imm as u32;
            if !val.is_multiple_of(4) || val > 1020 {
                return Err(AsmError::new(
                    line,
                    "STR [SP, #imm]: offset must be 0..1020, word-aligned",
                ));
            }
            let hw = SpRelLdrStr::ZERO
                .with_prefix(0b1001)
                .with_rt(lo(*rt))
                .with_imm8((val / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // STR Rt, [Rn, Rm] (register offset, Format 7)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, _),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *rm <= 7 => {
            let hw = LdrStrRegOff::ZERO
                .with_prefix(0b0101)
                .with_opcode(0b000)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_rm(lo(*rm));
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "invalid operands for STR in Thumb mode",
        )),
    }
}

fn encode_ldrb(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 && *base <= 7 => {
            let val = *imm as u32;
            if val > 31 {
                return Err(AsmError::new(line, "LDRB: offset must be 0..31"));
            }
            let hw = LdrStrImm::ZERO
                .with_prefix(0b011)
                .with_load(true)
                .with_byte(true)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_imm5(val as u8);
            Ok(emit16(hw.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, _),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *rm <= 7 => {
            let hw = LdrStrRegOff::ZERO
                .with_prefix(0b0101)
                .with_opcode(0b110)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_rm(lo(*rm));
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for LDRB")),
    }
}

fn encode_strb(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 && *base <= 7 => {
            let val = *imm as u32;
            if val > 31 {
                return Err(AsmError::new(line, "STRB: offset must be 0..31"));
            }
            let hw = LdrStrImm::ZERO
                .with_prefix(0b011)
                .with_byte(true)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_imm5(val as u8);
            Ok(emit16(hw.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, _),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *rm <= 7 => {
            let hw = LdrStrRegOff::ZERO
                .with_prefix(0b0101)
                .with_opcode(0b010)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_rm(lo(*rm));
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for STRB")),
    }
}

fn encode_ldrh(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 && *base <= 7 => {
            let val = *imm as u32;
            if !val.is_multiple_of(2) || val > 62 {
                return Err(AsmError::new(
                    line,
                    "LDRH: offset must be 0..62, halfword-aligned",
                ));
            }
            let hw = LdrStrHalfImm::ZERO
                .with_prefix(true)
                .with_load(true)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_imm5((val / 2) as u8);
            Ok(emit16(hw.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, _),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *rm <= 7 => {
            let hw = LdrStrRegOff::ZERO
                .with_prefix(0b0101)
                .with_opcode(0b101)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_rm(lo(*rm));
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for LDRH")),
    }
}

fn encode_strh(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] if *rt <= 7 && *base <= 7 => {
            let val = *imm as u32;
            if !val.is_multiple_of(2) || val > 62 {
                return Err(AsmError::new(
                    line,
                    "STRH: offset must be 0..62, halfword-aligned",
                ));
            }
            let hw = LdrStrHalfImm::ZERO
                .with_prefix(true)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_imm5((val / 2) as u8);
            Ok(emit16(hw.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, _),
                ..
            },
        ] if *rt <= 7 && *base <= 7 && *rm <= 7 => {
            let hw = LdrStrRegOff::ZERO
                .with_prefix(0b0101)
                .with_opcode(0b001)
                .with_rt(lo(*rt))
                .with_rn(lo(*base))
                .with_rm(lo(*rm));
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for STRH")),
    }
}

fn encode_push(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::RegList(mask)] => {
            let lr = (*mask >> 14) & 1 != 0;
            let lo_mask = (*mask & 0xFF) as u8;
            if *mask & !0x40FF != 0 || *mask == 0 {
                return Err(AsmError::new(line, "PUSH: only R0-R7 and LR allowed"));
            }
            let hw = PushPop::ZERO
                .with_prefix(0b1011)
                .with_fixed(true)
                .with_reglist(lo_mask)
                .with_extra_reg(lr);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "PUSH requires register list")),
    }
}

fn encode_pop(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::RegList(mask)] => {
            let pc = (*mask >> 15) & 1 != 0;
            let lo_mask = (*mask & 0xFF) as u8;
            if *mask & !0x80FF != 0 || *mask == 0 {
                return Err(AsmError::new(line, "POP: only R0-R7 and PC allowed"));
            }
            let hw = PushPop::ZERO
                .with_prefix(0b1011)
                .with_fixed(true)
                .with_pop(true)
                .with_reglist(lo_mask)
                .with_extra_reg(pc);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "POP requires register list")),
    }
}

fn encode_branch(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let expr = match inst.operands.as_slice() {
        [Operand::Expr(expr)] => expr,
        _ => return Err(AsmError::new(line, "B requires a label operand")),
    };

    let target = resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
    let pc = offset.wrapping_add(4); // Thumb PC = current + 4

    if let Some(cond) = inst.condition {
        // Conditional branch (Format 16): signed 8-bit offset * 2
        let disp = target.wrapping_sub(pc) as i32;
        if disp % 2 != 0 {
            return Err(AsmError::new(line, "branch target not halfword-aligned"));
        }
        let imm = disp / 2;
        if !(-128..=127).contains(&imm) {
            return Err(AsmError::new(
                line,
                format!("conditional branch out of range: offset {disp}"),
            ));
        }
        let hw = CondBranch::ZERO
            .with_prefix(0b1101)
            .with_cond(cond)
            .with_imm8(imm as u8);
        Ok(emit16(hw.raw_value()))
    } else {
        // Unconditional branch (Format 18): signed 11-bit offset * 2
        let disp = target.wrapping_sub(pc) as i32;
        if disp % 2 != 0 {
            return Err(AsmError::new(line, "branch target not halfword-aligned"));
        }
        let imm = disp / 2;
        if !(-1024..=1023).contains(&imm) {
            return Err(AsmError::new(
                line,
                format!("unconditional branch out of range: offset {disp}"),
            ));
        }
        let hw = UncondBranch::ZERO
            .with_prefix(0b11100)
            .with_imm11(imm as u16 & 0x7FF);
        Ok(emit16(hw.raw_value()))
    }
}

fn encode_bl(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let expr = match inst.operands.as_slice() {
        [Operand::Expr(expr)] => expr,
        _ => return Err(AsmError::new(line, "BL requires a label operand")),
    };

    let target = resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
    let pc = offset.wrapping_add(4);
    let disp = target.wrapping_sub(pc) as i32;

    if disp % 2 != 0 {
        return Err(AsmError::new(line, "BL target not halfword-aligned"));
    }

    // 25-bit signed range: +-16MB
    if !(-(1 << 24)..(1 << 24)).contains(&disp) {
        return Err(AsmError::new(line, "BL target out of range"));
    }

    let offset_u = disp as u32;
    let s = (offset_u >> 24) & 1;
    let imm10 = (offset_u >> 12) & 0x3FF;
    let imm11 = (offset_u >> 1) & 0x7FF;
    let i1 = (offset_u >> 23) & 1;
    let i2 = (offset_u >> 22) & 1;
    let j1 = (!(i1 ^ s)) & 1;
    let j2 = (!(i2 ^ s)) & 1;

    let hw1 = BranchWHw1::ZERO
        .with_prefix(0b11110)
        .with_s(s != 0)
        .with_payload(imm10 as u16);
    // BL hw2: 1 1 J1 1 J2 imm11
    let hw2 = BlHw2::ZERO
        .with_j1(j1 != 0)
        .with_j2(j2 != 0)
        .with_imm11(imm11 as u16);
    let hw2_val = hw2.raw_value() | 0xD000; // set bits 15:14=11, bit 12=1

    Ok(emit32_thumb(hw1.raw_value(), hw2_val))
}

fn encode_bx(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rm)] => {
            let hw = HiRegOp::ZERO
                .with_prefix(0b010001)
                .with_op(0b11)
                .with_rm(*rm);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "BX requires one register operand")),
    }
}

fn encode_blx(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rm)] => {
            let hw = HiRegOp::ZERO
                .with_prefix(0b010001)
                .with_op(0b11)
                .with_rd(0b1000)
                .with_rm(*rm);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "BLX requires one register operand")),
    }
}

fn encode_svc(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Imm(imm)] => {
            let hw = Svc::ZERO
                .with_prefix(0b11011111u8)
                .with_imm8(imm_u8(*imm, line)?);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "SVC requires immediate operand")),
    }
}

fn encode_adr(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Expr(expr)] if *rd <= 7 => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(4) & !3;
            let disp = target.wrapping_sub(pc);
            let signed_disp = target.wrapping_sub(pc) as i32;
            if signed_disp < 0 || disp % 4 != 0 || disp > 1020 {
                return Err(AsmError::new(
                    line,
                    "ADR: offset out of narrow range; use ADR.W for backward or far labels",
                ));
            }
            let hw = LoadAddr::ZERO
                .with_prefix(0b1010)
                .with_rd(require_lo(*rd, line, "ADR")?)
                .with_imm8((disp / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        // `adr r0, #offset` is the offset from the word-aligned PC itself.
        [Operand::Reg(rd), Operand::Imm(offset)]
            if *rd <= 7 && offset % 4 == 0 && (0..=1020).contains(offset) =>
        {
            let hw = LoadAddr::ZERO
                .with_prefix(0b1010)
                .with_rd(*rd)
                .with_imm8((offset / 4) as u8);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "ADR requires low register and label")),
    }
}

fn encode_adr_wide(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, expr) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Expr(expr)] => (*rd, expr),
        _ => return Err(AsmError::new(line, "ADR: need Rd, label")),
    };
    let target = resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
    let pc = offset.wrapping_add(4) & !3; // Thumb PC is word-aligned
    let disp = target.wrapping_sub(pc) as i32;
    let (hw1_base, abs_disp) = if disp >= 0 {
        (0xF20Fu16, disp as u32) // ADDW Rd, PC, #imm12
    } else {
        (0xF2AFu16, disp.unsigned_abs()) // SUBW Rd, PC, #imm12
    };
    if abs_disp > 4095 {
        return Err(AsmError::new(line, "ADR.W: offset out of range (±4095)"));
    }
    // imm12 split: i (bit 11), imm3 (bits 10:8), imm8 (bits 7:0)
    let i = (abs_disp >> 11) & 1;
    let imm3 = (abs_disp >> 8) & 0x7;
    let imm8 = abs_disp & 0xFF;
    let hw1 = hw1_base | (i as u16) << 10;
    let hw2 = (imm3 << 12) | ((rd as u32) << 8) | imm8;
    Ok(emit32_thumb(hw1, hw2 as u16))
}

fn encode_bkpt(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Imm(imm)] => {
            let val = imm_u8(*imm, line)?;
            let hw = Svc::ZERO.with_prefix(0xBE).with_imm8(val);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "BKPT requires immediate")),
    }
}

fn encode_barrier_thumb(inst: &Instruction, barrier_op: u8) -> Result<EncodedInst, AsmError> {
    let option = super::system::barrier_option(inst)?;
    // base_lo has the barrier type in the high nibble (e.g. 0x50 for DMB)
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xF3B).with_rn(PC);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0x8)
        .with_rd(0xF)
        .with_op(barrier_op)
        .with_rm(option as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_misc_thumb(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => (*rd, *rm),
        // `ror #0` rotates by nothing, which the 16-bit forms do too.
        [
            Operand::Reg(rd),
            Operand::Shifted(rm, ShiftType::Ror, amount),
        ] if matches!(**amount, Operand::Imm(0))
            && matches!(
                inst.mnemonic,
                Mnemonic::Sxth | Mnemonic::Sxtb | Mnemonic::Uxth | Mnemonic::Uxtb
            ) =>
        {
            (*rd, *rm)
        }
        _ => return Err(AsmError::new(line, "expected two registers")),
    };
    if rd > 7 || rm > 7 {
        return Err(AsmError::new(line, "narrow encoding requires R0-R7"));
    }
    // Narrow misc format: opcode(10) Rm(3) Rd(3)
    let opcode: u16 = match inst.mnemonic {
        Mnemonic::Rev => 0xBA00,
        Mnemonic::Rev16 => 0xBA40,
        Mnemonic::Revsh => 0xBAC0,
        Mnemonic::Sxth => 0xB200,
        Mnemonic::Sxtb => 0xB240,
        Mnemonic::Uxth => 0xB280,
        Mnemonic::Uxtb => 0xB2C0,
        _ => return Err(AsmError::new(line, "unsupported misc instruction")),
    };
    let hw = AddSubRegImm3::ZERO.with_rd(lo(rd)).with_rn(lo(rm));
    Ok(emit16(hw.raw_value() | opcode))
}

// ---------------------------------------------------------------------------
// Narrow 16-bit: CBZ/CBNZ, IT, LDM/STM
// ---------------------------------------------------------------------------

fn encode_cbz_cbnz(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rn, expr) = match inst.operands.as_slice() {
        [Operand::Reg(rn), Operand::Expr(expr)] => (*rn, expr),
        _ => return Err(AsmError::new(line, "CBZ/CBNZ requires register and label")),
    };
    if rn > 7 {
        return Err(AsmError::new(line, "CBZ/CBNZ: register must be R0-R7"));
    }
    let target = resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
    // As in LLVM, a branch to the next instruction (which CBZ cannot encode)
    // is a NOP.
    if target == offset.wrapping_add(2) {
        return Ok(emit16(0xBF00));
    }
    let pc = offset.wrapping_add(4);
    let disp = target.wrapping_sub(pc);
    if disp > 126 || disp % 2 != 0 {
        return Err(AsmError::new(
            line,
            "CBZ/CBNZ: target out of range (0..126, even)",
        ));
    }
    let imm5 = (disp >> 1) & 0x1F;
    let i = (disp >> 6) & 1;
    let hw = CbzCbnz::ZERO
        .with_prefix(0b1011)
        .with_fixed(true)
        .with_op(inst.mnemonic == Mnemonic::Cbnz)
        .with_i(i != 0)
        .with_imm5(imm5 as u8)
        .with_rn(rn);
    Ok(emit16(hw.raw_value()))
}

fn encode_it(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let mask = match inst.operands.as_slice() {
        [Operand::Imm(m)] => *m as u8,
        _ => return Err(AsmError::new(line, "IT: invalid operands")),
    };
    let cond = inst
        .condition
        .ok_or_else(|| AsmError::new(line, "IT: missing condition"))?;
    let hw = ItHint::ZERO
        .with_prefix(0xBF)
        .with_firstcond(cond.bits())
        .with_mask(mask);
    Ok(emit16(hw.raw_value()))
}

fn encode_ldm_narrow(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rn), Operand::RegList(mask)] if narrow_ldm_stm(inst) => {
            let hw = NarrowLdmStm::ZERO
                .with_prefix(0b1100)
                .with_load(true)
                .with_rn(lo(*rn))
                .with_reglist(*mask as u8);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "LDM has no 16-bit encoding")),
    }
}

fn encode_stm_narrow(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rn), Operand::RegList(mask)] if narrow_ldm_stm(inst) => {
            let hw = NarrowLdmStm::ZERO
                .with_prefix(0b1100)
                .with_load(false)
                .with_rn(lo(*rn))
                .with_reglist(*mask as u8);
            Ok(emit16(hw.raw_value()))
        }
        _ => Err(AsmError::new(line, "STM has no 16-bit encoding")),
    }
}

// ===========================================================================
// Thumb-2 (32-bit) encoding functions
// ===========================================================================

// ---------------------------------------------------------------------------
// Data processing (modified immediate + shifted register)
// ---------------------------------------------------------------------------

fn encode_t2_data_proc(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let m = inst.mnemonic;
    let is_test = m.implicit_s();
    let is_move = matches!(m, Mnemonic::Mov | Mnemonic::Mvn);
    let opcode = t2_dp_opcode(m);
    let s = inst.set_flags || is_test;

    match inst.operands.as_slice() {
        // NEG Rd, Rm -> RSB Rd, Rm, #0
        [Operand::Reg(rd), Operand::Reg(rm)] if m == Mnemonic::Neg => {
            Ok(t2_dp_mod_imm(opcode, s, *rm, *rd, 0))
        }
        _ if m == Mnemonic::Neg => Err(AsmError::new(line, "NEG: need Rd, Rm")),
        // MOV/MVN Rd, #imm
        [Operand::Reg(rd), Operand::Imm(imm)] if is_move => {
            let imm12 = thumb_modified_imm(*imm).ok_or_else(|| {
                AsmError::new(
                    line,
                    format!("immediate {imm} not encodable as Thumb modified immediate"),
                )
            })?;
            Ok(t2_dp_mod_imm(opcode, s, PC, *rd, imm12))
        }
        // MOV/MVN Rd, Rm [, shift]
        [Operand::Reg(rd), Operand::Reg(rm)] if is_move => {
            Ok(t2_dp_shift_reg(opcode, s, PC, *rd, *rm, 0, 0))
        }
        [Operand::Reg(rd), Operand::Shifted(rm, st, amount)] if is_move => {
            let (stype, simm) = shift_encoding(*st, amount, line)?;
            Ok(t2_dp_shift_reg(opcode, s, PC, *rd, *rm, stype, simm))
        }
        // CMP/CMN/TST/TEQ Rn, #imm
        [Operand::Reg(rn), Operand::Imm(imm)] if is_test => {
            let imm12 = thumb_modified_imm(*imm)
                .ok_or_else(|| AsmError::new(line, format!("immediate {imm} not encodable")))?;
            Ok(t2_dp_mod_imm(opcode, true, *rn, PC, imm12))
        }
        // CMP/CMN/TST/TEQ Rn, Rm [, shift]
        [Operand::Reg(rn), Operand::Reg(rm)] if is_test => {
            Ok(t2_dp_shift_reg(opcode, true, *rn, PC, *rm, 0, 0))
        }
        [Operand::Reg(rn), Operand::Shifted(rm, st, amount)] if is_test => {
            let (stype, simm) = shift_encoding(*st, amount, line)?;
            Ok(t2_dp_shift_reg(opcode, true, *rn, PC, *rm, stype, simm))
        }
        // Normal: OP Rd, Rn, #imm
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)] => {
            let imm12 = thumb_modified_imm(*imm)
                .ok_or_else(|| AsmError::new(line, format!("immediate {imm} not encodable")))?;
            Ok(t2_dp_mod_imm(opcode, s, *rn, *rd, imm12))
        }
        // Normal: OP Rd, Rn, Rm [, shift]
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            Ok(t2_dp_shift_reg(opcode, s, *rn, *rd, *rm, 0, 0))
        }
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Shifted(rm, st, amount),
        ] => {
            let (stype, simm) = shift_encoding(*st, amount, line)?;
            Ok(t2_dp_shift_reg(opcode, s, *rn, *rd, *rm, stype, simm))
        }
        // Two-operand: OP Rd, #imm (Rd is both dest and first source)
        [Operand::Reg(rd), Operand::Imm(imm)] if !is_test && !is_move => {
            let imm12 = thumb_modified_imm(*imm)
                .ok_or_else(|| AsmError::new(line, format!("immediate {imm} not encodable")))?;
            Ok(t2_dp_mod_imm(opcode, s, *rd, *rd, imm12))
        }
        // Two-operand: OP Rd, Rm
        [Operand::Reg(rd), Operand::Reg(rm)] if !is_test && !is_move => {
            Ok(t2_dp_shift_reg(opcode, s, *rd, *rd, *rm, 0, 0))
        }
        _ => Err(AsmError::new(
            line,
            format!("invalid operands for {}.W", m.name()),
        )),
    }
}

fn shift_encoding(st: ShiftType, amount: &Operand, line: usize) -> Result<(u8, u8), AsmError> {
    let stype = st.encoding() as u8;
    let simm = match amount {
        Operand::Imm(n) => *n as u8,
        _ => return Err(AsmError::new(line, "expected immediate shift amount")),
    };
    Ok((stype, simm))
}

/// Encode Thumb-2 DP modified immediate: 11110 i 0 op S Rn | 0 imm3 Rd imm8
fn t2_dp_mod_imm(opcode: u8, s: bool, rn: u8, rd: u8, imm12: u16) -> EncodedInst {
    let hw1 = T2DpModImmHw1::ZERO
        .with_prefix(0b11110)
        .with_i(((imm12 >> 11) & 1) != 0)
        .with_opcode(opcode)
        .with_s(s)
        .with_rn(rn);
    let hw2 = T2DpImmHw2::ZERO
        .with_imm3(((imm12 >> 8) & 7) as u8)
        .with_rd(rd)
        .with_imm8((imm12 & 0xFF) as u8);
    emit32_thumb(hw1.raw_value(), hw2.raw_value())
}

/// Encode Thumb-2 DP shifted register: 1110101 op S Rn | 0 imm3 Rd imm2 type Rm
fn t2_dp_shift_reg(
    opcode: u8,
    s: bool,
    rn: u8,
    rd: u8,
    rm: u8,
    stype: u8,
    simm: u8,
) -> EncodedInst {
    let hw1 = T2DpShiftRegHw1::ZERO
        .with_prefix(0b1110101)
        .with_opcode(opcode)
        .with_s(s)
        .with_rn(rn);
    let hw2 = T2DpRegHw2::ZERO
        .with_imm3((simm >> 2) & 7)
        .with_rd(rd)
        .with_imm2(simm & 3)
        .with_stype(stype & 3)
        .with_rm(rm);
    emit32_thumb(hw1.raw_value(), hw2.raw_value())
}

// ---------------------------------------------------------------------------
// MOVW / MOVT (16-bit immediate)
// ---------------------------------------------------------------------------

/// ADDW/SUBW Rd, Rn, #imm12 (T4).  With Rn = PC these are ADR.W.
fn encode_t2_addw_subw(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rn, imm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)] => (*rd, *rn, *imm),
        [Operand::Reg(rd), Operand::Imm(imm)] => (*rd, *rd, *imm),
        _ => return Err(AsmError::new(line, "ADDW/SUBW: expected Rd, Rn, #imm12")),
    };
    let imm = u32::try_from(imm)
        .ok()
        .filter(|imm| *imm <= 0xFFF)
        .ok_or_else(|| AsmError::new(line, "ADDW/SUBW: immediate must be 0..4095"))?;
    let i = (imm >> 11) & 1;
    let base_prefix: u16 = if inst.mnemonic == Mnemonic::Subw {
        0xF2A
    } else {
        0xF20
    };
    let hw1 = T2Hw1Rn::ZERO
        .with_prefix(base_prefix | ((i as u16) << 6))
        .with_rn(rn);
    let hw2 = T2DpImmHw2::ZERO
        .with_imm3(((imm >> 8) & 7) as u8)
        .with_rd(rd)
        .with_imm8((imm & 0xFF) as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_movw_movt(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, imm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(imm)] if (0..=0xFFFF).contains(imm) => (*rd, *imm as u32),
        [Operand::Reg(_), Operand::Imm(_)] => {
            return Err(AsmError::new(line, "MOVW/MOVT: immediate must be 0..65535"));
        }
        _ => return Err(AsmError::new(line, "MOVW/MOVT: expected Rd, #imm16")),
    };
    if imm > 0xFFFF {
        return Err(AsmError::new(line, "MOVW/MOVT: immediate must be 0..65535"));
    }
    let imm4 = (imm >> 12) & 0xF;
    let i = (imm >> 11) & 1;
    let imm3 = (imm >> 8) & 7;
    let imm8 = imm & 0xFF;
    // MOVW: 11110 i 10 0100 imm4, MOVT: 11110 i 10 1100 imm4
    // Bit 9 is set (differs from DP mod imm), so use generic T2Hw1Rn
    let top = inst.mnemonic == Mnemonic::Movt;
    let base_prefix: u16 = if top { 0xF2C } else { 0xF24 };
    let hw1 = T2Hw1Rn::ZERO
        .with_prefix(base_prefix | ((i as u16) << 6))
        .with_rn(imm4 as u8);
    let hw2 = T2DpImmHw2::ZERO
        .with_imm3(imm3 as u8)
        .with_rd(rd)
        .with_imm8(imm8 as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Shifts (wide)
// ---------------------------------------------------------------------------

fn encode_t2_shift(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let stype: u8 = match inst.mnemonic {
        Mnemonic::Lsl => 0b00,
        Mnemonic::Lsr => 0b01,
        Mnemonic::Asr => 0b10,
        Mnemonic::Ror => 0b11,
        Mnemonic::Rrx => {
            // RRX Rd, Rm → MOV.W Rd, Rm, RRX
            let (rd, rm) = match inst.operands.as_slice() {
                [Operand::Reg(rd), Operand::Reg(rm)] => (*rd, *rm),
                _ => return Err(AsmError::new(line, "RRX: expected Rd, Rm")),
            };
            return Ok(t2_dp_shift_reg(0b0010, inst.set_flags, PC, rd, rm, 0b11, 0));
        }
        _ => unreachable!(),
    };

    // `lsl Rd, Rs` and `lsl Rd, #imm` shift Rd in place.
    let operands: Vec<Operand> = match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            second @ (Operand::Reg(_) | Operand::Imm(_)),
        ] => {
            vec![Operand::Reg(*rd), Operand::Reg(*rd), second.clone()]
        }
        other => other.to_vec(),
    };
    match operands.as_slice() {
        // LSL.W Rd, Rm, #imm → MOV.W Rd, Rm, LSL #imm
        [Operand::Reg(rd), Operand::Reg(rm), Operand::Imm(imm)] => Ok(t2_dp_shift_reg(
            0b0010,
            inst.set_flags,
            PC,
            *rd,
            *rm,
            stype,
            *imm as u8,
        )),
        // LSL.W Rd, Rn, Rs (register shift)
        // Encoding: 11111010 0 type S Rn | 1111 Rd 0000 Rm
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rs)] => {
            let s = inst.set_flags;
            // 11111010 0 stype S Rn | 1111 Rd 0000 Rs
            let hw1 = T2DpShiftRegHw1::ZERO
                .with_prefix(0b1111101)
                .with_opcode(stype)
                .with_s(s)
                .with_rn(*rn);
            let hw2 = T2MulHw2::ZERO.with_ra(0xF).with_rd(*rd).with_rm(*rs);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for wide shift")),
    }
}

// ---------------------------------------------------------------------------
// Multiply / divide (wide)
// ---------------------------------------------------------------------------

fn encode_t2_mul(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // MUL Rd, Rn, Rm: 11111011 0000 Rn | 1111 Rd 0000 Rm.  MULS has only
        // the 16-bit form (Rd equal to Rm, low registers).
        [Operand::Reg(_), Operand::Reg(_), Operand::Reg(_)]
            if inst.mnemonic == Mnemonic::Mul && inst.set_flags =>
        {
            Err(AsmError::new(
                line,
                "MULS needs low registers with Rd equal to Rm (it has no 32-bit form)",
            ))
        }
        // MUL Rd, Rm is MUL Rd, Rm, Rd.
        [Operand::Reg(rd), Operand::Reg(rm)]
            if inst.mnemonic == Mnemonic::Mul && !inst.wide && !inst.set_flags =>
        {
            let hw1 = T2Hw1Rn::ZERO.with_prefix(0xFB0).with_rn(*rm);
            let hw2 = T2MulHw2::ZERO.with_ra(0xF).with_rd(*rd).with_rm(*rd);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)]
            if inst.mnemonic == Mnemonic::Mul =>
        {
            let hw1 = T2Hw1Rn::ZERO.with_prefix(0xFB0).with_rn(*rn);
            let hw2 = T2MulHw2::ZERO.with_ra(0xF).with_rd(*rd).with_rm(*rm);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        // MLA Rd, Rn, Rm, Ra: 11111011 0000 Rn | Ra Rd 0000 Rm
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] if inst.mnemonic == Mnemonic::Mla => {
            let hw1 = T2Hw1Rn::ZERO.with_prefix(0xFB0).with_rn(*rn);
            let hw2 = T2MulHw2::ZERO.with_ra(*ra).with_rd(*rd).with_rm(*rm);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        // MLS Rd, Rn, Rm, Ra: 11111011 0000 Rn | Ra Rd 0001 Rm
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] if inst.mnemonic == Mnemonic::Mls => {
            let hw1 = T2Hw1Rn::ZERO.with_prefix(0xFB0).with_rn(*rn);
            let hw2 = T2MulHw2::ZERO
                .with_ra(*ra)
                .with_rd(*rd)
                .with_op(1)
                .with_rm(*rm);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            format!("invalid operands for {}", inst.mnemonic.name()),
        )),
    }
}

fn encode_t2_long_mul(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // UMULL/SMULL/UMLAL/SMLAL RdLo, RdHi, Rn, Rm
    let (rdlo, rdhi, rn, rm) = match inst.operands.as_slice() {
        [
            Operand::Reg(rdlo),
            Operand::Reg(rdhi),
            Operand::Reg(rn),
            Operand::Reg(rm),
        ] => (*rdlo, *rdhi, *rn, *rm),
        _ => {
            return Err(AsmError::new(
                line,
                "long multiply: need RdLo, RdHi, Rn, Rm",
            ));
        }
    };
    let prefix = match inst.mnemonic {
        Mnemonic::Smull => 0xFB8,
        Mnemonic::Umull => 0xFBA,
        Mnemonic::Smlal => 0xFBC,
        Mnemonic::Umlal => 0xFBE,
        _ => unreachable!(),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
    let hw2 = T2MulHw2::ZERO.with_ra(rdlo).with_rd(rdhi).with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_div(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rn, rm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => (*rd, *rn, *rm),
        _ => return Err(AsmError::new(line, "SDIV/UDIV: need Rd, Rn, Rm")),
    };
    let prefix: u16 = if inst.mnemonic == Mnemonic::Sdiv {
        0xFB9
    } else {
        0xFBB
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0xF)
        .with_rd(rd)
        .with_op(0xF)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Load / Store (wide)
// ---------------------------------------------------------------------------

fn t2_ldr_str_opcode(m: Mnemonic, load: bool) -> (u16, u16) {
    // Returns (T3 hw1 prefix, T4 hw1 prefix) — upper 12 bits, Rn in lower 4
    // T3 = positive imm12, T4 = imm8 with P/U/W
    match (m, load) {
        (Mnemonic::Ldr, true) => (0xF8D, 0xF85),
        (Mnemonic::Str, false) => (0xF8C, 0xF84),
        (Mnemonic::Ldrb, true) => (0xF89, 0xF81),
        (Mnemonic::Strb, false) => (0xF88, 0xF80),
        (Mnemonic::Ldrh, true) => (0xF8B, 0xF83),
        (Mnemonic::Strh, false) => (0xF8A, 0xF82),
        (Mnemonic::Ldrsb, true) => (0xF99, 0xF91),
        (Mnemonic::Ldrsh, true) => (0xF9B, 0xF93),
        _ => unreachable!(),
    }
}

fn encode_t2_ldr_str(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let m = inst.mnemonic;
    let is_load = matches!(
        m,
        Mnemonic::Ldr | Mnemonic::Ldrb | Mnemonic::Ldrh | Mnemonic::Ldrsb | Mnemonic::Ldrsh
    );
    let (t3_prefix, t4_prefix) = t2_ldr_str_opcode(m, is_load);

    match inst.operands.as_slice() {
        // LDR.W Rt, [Rn, #imm]
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index,
                writeback,
            },
        ] => {
            // LLVM lets the wide byte and halfword forms write back to Rt.
            let byte_or_half = matches!(
                m,
                Mnemonic::Ldrb
                    | Mnemonic::Ldrh
                    | Mnemonic::Ldrsb
                    | Mnemonic::Ldrsh
                    | Mnemonic::Strb
                    | Mnemonic::Strh
            );
            if !(inst.wide && byte_or_half) {
                check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            }
            // A `-0` offset has no .w encoding except a word load or store
            // with writeback, or a PC-relative one.
            let minus_zero_ok = if *base == PC {
                *pre_index && !*writeback
            } else {
                *pre_index && *writeback && !byte_or_half
            };
            if inst.wide && *imm == i32::MIN && !minus_zero_ok {
                return Err(AsmError::new(line, "invalid offset for a .w load or store"));
            }
            let rn = *base;
            let imm_val = *imm;

            // [PC, #imm] is the literal form: an add/subtract bit and imm12.
            if rn == PC && *pre_index && !*writeback && is_load {
                let (add, abs_imm) = split_offset(imm_val);
                if abs_imm > 4095 {
                    return Err(AsmError::new(
                        line,
                        "PC-relative offset must be -4095..4095",
                    ));
                }
                let up: u16 = if add { 0x008 } else { 0 };
                let base_prefix: u16 = up
                    | match m {
                        Mnemonic::Ldrb => 0xF81,
                        Mnemonic::Ldrh => 0xF83,
                        Mnemonic::Ldrsb => 0xF91,
                        Mnemonic::Ldrsh => 0xF93,
                        _ => 0xF85,
                    };
                let hw1 = T2Hw1Rn::ZERO.with_prefix(base_prefix).with_rn(PC);
                let hw2 = T2RtImm12::ZERO.with_rt(*rt).with_imm12(abs_imm as u16);
                return Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()));
            }

            if *pre_index && !*writeback && (0..=4095).contains(&imm_val) {
                // T3 encoding: positive offset, imm12
                let hw1 = T2Hw1Rn::ZERO.with_prefix(t3_prefix).with_rn(rn);
                let hw2 = T2RtImm12::ZERO.with_rt(*rt).with_imm12(imm_val as u16);
                Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
            } else {
                // T4 encoding: imm8 with P/U/W bits
                let (add, abs_imm) = split_offset(imm_val);
                if abs_imm > 255 {
                    return Err(AsmError::new(
                        line,
                        "wide LDR/STR T4: offset must be -255..255",
                    ));
                }
                let hw1 = T2Hw1Rn::ZERO.with_prefix(t4_prefix).with_rn(rn);
                let hw2 = T2RtPuwImm8::ZERO
                    .with_rt(*rt)
                    .with_fixed(true)
                    .with_p(*pre_index)
                    .with_u(add)
                    .with_w(*writeback)
                    .with_imm8(abs_imm as u8);
                Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
            }
        }
        // Thumb register offsets are only added, without write-back.
        [
            Operand::Reg(_),
            Operand::Memory {
                offset: MemOffset::Reg(..) | MemOffset::RegShift(..),
                ..
            },
        ] if !plain_offset_addressing(inst) => Err(AsmError::new(
            line,
            "Thumb register offsets must be added, without write-back or post-indexing",
        )),
        // LDR.W Rt, [Rn, Rm]
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, _),
                ..
            },
        ] => {
            let hw1 = T2Hw1Rn::ZERO.with_prefix(t4_prefix).with_rn(*base);
            let hw2 = T2MulHw2::ZERO.with_ra(*rt).with_rm(*rm);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        // LDR.W Rt, [Rn, Rm, LSL #shift]
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::RegShift(rm, ShiftType::Lsl, shift, _),
                ..
            },
        ] => {
            if *shift > 3 {
                return Err(AsmError::new(
                    line,
                    "Thumb register offset shift must be LSL #0..#3",
                ));
            }
            let hw1 = T2Hw1Rn::ZERO.with_prefix(t4_prefix).with_rn(*base);
            let hw2 = T2MulHw2::ZERO.with_ra(*rt).with_op(*shift & 3).with_rm(*rm);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        // LDR Rt, label (PC-relative, wide)
        [Operand::Reg(rt), Operand::Expr(expr)] if is_load => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(4) & !3;
            let disp = target.wrapping_sub(pc) as i32;
            let (add, abs_disp) = if disp >= 0 {
                (true, disp as u32)
            } else {
                (false, disp.unsigned_abs())
            };
            if abs_disp > 4095 {
                return Err(AsmError::new(line, "LDR PC-relative: offset out of range"));
            }
            // LDR{B,H,SB,SH} (literal): 1111100 S U size 1 1111, Rt, imm12.
            // The U bit is hw1 bit 7 = prefix bit 3.
            let up: u16 = if add { 0x008 } else { 0 };
            let base_prefix: u16 = up
                | match m {
                    Mnemonic::Ldrb => 0xF81,
                    Mnemonic::Ldrh => 0xF83,
                    Mnemonic::Ldrsb => 0xF91,
                    Mnemonic::Ldrsh => 0xF93,
                    _ => 0xF85,
                };
            let hw1 = T2Hw1Rn::ZERO.with_prefix(base_prefix).with_rn(PC);
            let hw2 = T2RtImm12::ZERO.with_rt(*rt).with_imm12(abs_disp as u16);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            format!("invalid operands for {}.W", m.name()),
        )),
    }
}

// ---------------------------------------------------------------------------
// LDRD / STRD
// ---------------------------------------------------------------------------

fn encode_t2_ldrd_strd(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let load = inst.mnemonic == Mnemonic::Ldrd;

    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Reg(rt2),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index,
                writeback,
            },
        ] => {
            if (load && rt == rt2) || [*rt, *rt2].iter().any(|r| *r == SP || *r == PC) {
                return Err(AsmError::new(
                    line,
                    "LDRD/STRD: invalid register pair (SP and PC are not allowed, and LDRD \
                     needs two different registers)",
                ));
            }
            check_writeback_base(line, &[*rt, *rt2], *base, *pre_index, *writeback)?;
            let (add, abs_imm) = split_offset(*imm);
            if abs_imm % 4 != 0 || abs_imm > 1020 {
                return Err(AsmError::new(
                    line,
                    "LDRD/STRD: offset must be word-aligned, max ±1020",
                ));
            }
            // 1110100 PU1WL Rn | Rt Rt2 imm8
            let hw1 = T2LdrdStrdHw1::ZERO
                .with_prefix(0b1110100)
                .with_p(*pre_index)
                .with_u(add)
                .with_fixed(true)
                .with_w(*writeback)
                .with_load(load)
                .with_rn(*base);
            let hw2 = T2DualRegImm8::ZERO
                .with_rt(*rt)
                .with_rt2(*rt2)
                .with_imm8((abs_imm / 4) as u8);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        // LDRD Rt, Rt2, label (PC-relative)
        [Operand::Reg(rt), Operand::Reg(rt2), Operand::Expr(expr)] => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(4) & !3;
            let disp = target.wrapping_sub(pc) as i32;
            let (add, abs_disp) = if disp >= 0 {
                (true, disp as u32)
            } else {
                (false, disp.unsigned_abs())
            };
            if abs_disp % 4 != 0 || abs_disp > 1020 {
                return Err(AsmError::new(line, "LDRD literal: offset out of range"));
            }
            // LDRD (literal): 1110100 PU1W1 1111 (and the STRD that LLVM
            // encodes the same way with PC as the base)
            let hw1 = T2LdrdStrdHw1::ZERO
                .with_prefix(0b1110100)
                .with_p(true)
                .with_u(add)
                .with_fixed(true)
                .with_load(load)
                .with_rn(PC);
            let hw2 = T2DualRegImm8::ZERO
                .with_rt(*rt)
                .with_rt2(*rt2)
                .with_imm8((abs_disp / 4) as u8);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for LDRD/STRD")),
    }
}

// ---------------------------------------------------------------------------
// LDM / STM (wide)
// ---------------------------------------------------------------------------

/// Register-list rules of the 32-bit LDM/STM/PUSH/POP encodings.
fn check_t2_register_list(
    inst: &Instruction,
    rn: u8,
    mask: u16,
    load: bool,
) -> Result<(), AsmError> {
    let line = inst.line;
    // A bare POP may list SP (LLVM encodes it as an LDM with writeback).
    let pop_sp = inst.mnemonic == Mnemonic::Pop && !inst.wide;
    if mask & (1 << 13) != 0 && !pop_sp {
        return Err(AsmError::new(line, "SP not allowed in register list"));
    }
    if load && mask & 0xC000 == 0xC000 {
        return Err(AsmError::new(
            line,
            "PC and LR may not be in the register list simultaneously",
        ));
    }
    if !load && mask & (1 << 15) != 0 {
        return Err(AsmError::new(line, "PC not allowed in register list"));
    }
    if inst.writeback && mask & (1 << rn) != 0 {
        return Err(AsmError::new(
            line,
            "writeback operator '!' not allowed when base register in register list",
        ));
    }
    Ok(())
}

fn encode_t2_ldm(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let db = matches!(inst.mnemonic, Mnemonic::Ldmdb);
    let (rn, mask) = match inst.operands.as_slice() {
        [Operand::Reg(rn), Operand::RegList(mask)] => (*rn, *mask),
        _ => return Err(AsmError::new(line, "LDM: need Rn, {reglist}")),
    };
    check_t2_register_list(inst, rn, mask, true)?;
    let dir = if db { 0b10 } else { 0b01 };
    let hw1 = T2LdmStmHw1::ZERO
        .with_prefix(0b1110100)
        .with_dir(dir)
        .with_w(inst.writeback)
        .with_load(true)
        .with_rn(rn);
    Ok(emit32_thumb(hw1.raw_value(), mask))
}

fn encode_t2_stm(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let db = matches!(inst.mnemonic, Mnemonic::Stmdb | Mnemonic::Stmfd);
    let (rn, mask) = match inst.operands.as_slice() {
        [Operand::Reg(rn), Operand::RegList(mask)] => (*rn, *mask),
        _ => return Err(AsmError::new(line, "STM: need Rn, {reglist}")),
    };
    check_t2_register_list(inst, rn, mask, false)?;
    let dir = if db { 0b10 } else { 0b01 };
    let hw1 = T2LdmStmHw1::ZERO
        .with_prefix(0b1110100)
        .with_dir(dir)
        .with_w(inst.writeback)
        .with_load(false)
        .with_rn(rn);
    Ok(emit32_thumb(hw1.raw_value(), mask))
}

fn encode_t2_push(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::RegList(mask)] => {
            check_t2_register_list(inst, SP, *mask, false)?;
            // PUSH = STMDB SP!, {reglist}
            let hw1 = T2LdmStmHw1::ZERO
                .with_prefix(0b1110100)
                .with_dir(0b10)
                .with_w(true)
                .with_load(false)
                .with_rn(SP);
            Ok(emit32_thumb(hw1.raw_value(), *mask))
        }
        _ => Err(AsmError::new(line, "PUSH requires register list")),
    }
}

fn encode_t2_pop(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::RegList(mask)] => {
            check_t2_register_list(inst, SP, *mask, true)?;
            // LLVM takes a bare `pop {sp}` as `ldr.w sp, [sp], #4`.
            if *mask == 1 << 13 {
                return Ok(emit32_thumb(0xF85D, 0xDB04));
            }
            // POP = LDMIA SP!, {reglist}
            let hw1 = T2LdmStmHw1::ZERO
                .with_prefix(0b1110100)
                .with_dir(0b01)
                .with_w(true)
                .with_load(true)
                .with_rn(SP);
            Ok(emit32_thumb(hw1.raw_value(), *mask))
        }
        _ => Err(AsmError::new(line, "POP requires register list")),
    }
}

// ---------------------------------------------------------------------------
// Branch (wide)
// ---------------------------------------------------------------------------

fn encode_t2_branch(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let expr = match inst.operands.as_slice() {
        [Operand::Expr(expr)] => expr,
        _ => return Err(AsmError::new(line, "B.W requires a label")),
    };
    let target = resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
    let pc = offset.wrapping_add(4);
    let disp = target.wrapping_sub(pc) as i32;
    if disp % 2 != 0 {
        return Err(AsmError::new(line, "branch target not halfword-aligned"));
    }

    if let Some(cond) = inst.condition {
        // Conditional B.W: ±1MB range (20-bit signed offset)
        let imm = disp >> 1;
        if !(-(1 << 19)..(1 << 19)).contains(&imm) {
            return Err(AsmError::new(
                line,
                "conditional B.W: target out of range (±1MB)",
            ));
        }
        let offset_u = disp as u32;
        let s = (offset_u >> 20) & 1;
        let imm6 = (offset_u >> 12) & 0x3F;
        let imm11 = (offset_u >> 1) & 0x7FF;
        let j1 = (offset_u >> 19) & 1;
        let j2 = (offset_u >> 18) & 1;
        let cond_val = cond.bits() as u16;
        let hw1 = BranchWHw1::ZERO
            .with_prefix(0b11110)
            .with_s(s != 0)
            .with_payload((cond_val << 6) | (imm6 as u16));
        // B.W conditional hw2: 1 0 J1 0 J2 imm11
        let hw2 = BWCondHw2::ZERO
            .with_j1(j1 != 0)
            .with_j2(j2 != 0)
            .with_imm11(imm11 as u16);
        let hw2_val = hw2.raw_value() | 0x8000; // set bit 15=1
        Ok(emit32_thumb(hw1.raw_value(), hw2_val))
    } else {
        // Unconditional B.W: ±16MB range (24-bit signed offset)
        let imm = disp >> 1;
        if !(-(1 << 23)..(1 << 23)).contains(&imm) {
            return Err(AsmError::new(line, "B.W: target out of range (±16MB)"));
        }
        let offset_u = disp as u32;
        let s = (offset_u >> 24) & 1;
        let imm10 = (offset_u >> 12) & 0x3FF;
        let imm11 = (offset_u >> 1) & 0x7FF;
        let i1 = (offset_u >> 23) & 1;
        let i2 = (offset_u >> 22) & 1;
        let j1 = (!(i1 ^ s)) & 1;
        let j2 = (!(i2 ^ s)) & 1;
        let hw1 = BranchWHw1::ZERO
            .with_prefix(0b11110)
            .with_s(s != 0)
            .with_payload(imm10 as u16);
        // B.W unconditional hw2: 1 0 J1 1 J2 imm11
        let hw2 = BWUncondHw2::ZERO
            .with_j1(j1 != 0)
            .with_j2(j2 != 0)
            .with_imm11(imm11 as u16);
        let hw2_val = hw2.raw_value() | 0x9000; // set bits 15=1, 12=1
        Ok(emit32_thumb(hw1.raw_value(), hw2_val))
    }
}

// ---------------------------------------------------------------------------
// Bit manipulation
// ---------------------------------------------------------------------------

fn encode_t2_clz_rbit(inst: &Instruction, op1: u8, op2: u8) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => (*rd, *rm),
        _ => return Err(AsmError::new(line, "CLZ/RBIT: need Rd, Rm")),
    };
    // 11111010 1 op1 Rm | 1111 Rd 1 op2 Rm
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xFA8 | op1 as u16).with_rn(rm);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0xF)
        .with_rd(rd)
        .with_op(0x8 | op2)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_bfi(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // BFI Rd, Rn, #lsb, #width
    let (rd, rn, lsb, width) = match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Imm(lsb),
            Operand::Imm(width),
        ] => (*rd, *rn, *lsb, *width),
        _ => return Err(AsmError::new(line, "BFI: need Rd, Rn, #lsb, #width")),
    };
    let (lsb, width) = super::bitfield(lsb, width, line)?;
    let msb = lsb + width - 1;
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xF36).with_rn(rn);
    let hw2 = T2BitFieldHw2::ZERO
        .with_imm3((lsb >> 2) & 7)
        .with_rd(rd)
        .with_imm2(lsb & 3)
        .with_width5(msb);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_bfc(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // BFC Rd, #lsb, #width
    let (rd, lsb, width) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(lsb), Operand::Imm(width)] => (*rd, *lsb, *width),
        _ => return Err(AsmError::new(line, "BFC: need Rd, #lsb, #width")),
    };
    let (lsb, width) = super::bitfield(lsb, width, line)?;
    let msb = lsb + width - 1;
    // BFC: Rn = 1111
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xF36).with_rn(PC);
    let hw2 = T2BitFieldHw2::ZERO
        .with_imm3((lsb >> 2) & 7)
        .with_rd(rd)
        .with_imm2(lsb & 3)
        .with_width5(msb);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_bfx(inst: &Instruction, signed: bool) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // UBFX/SBFX Rd, Rn, #lsb, #width
    let (rd, rn, lsb, width) = match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Imm(lsb),
            Operand::Imm(width),
        ] => (*rd, *rn, *lsb, *width),
        _ => return Err(AsmError::new(line, "UBFX/SBFX: need Rd, Rn, #lsb, #width")),
    };
    let (lsb, width) = super::bitfield(lsb, width, line)?;
    let prefix: u16 = if signed { 0xF34 } else { 0xF3C };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
    let hw2 = T2BitFieldHw2::ZERO
        .with_imm3((lsb >> 2) & 7)
        .with_rd(rd)
        .with_imm2(lsb & 3)
        .with_width5(width - 1);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Exclusive load / store
// ---------------------------------------------------------------------------

fn encode_t2_ldrex(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rt, rn, imm) = match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] => (*rt, *base, *imm),
        _ => return Err(AsmError::new(line, "LDREX: need Rt, [Rn, #imm]")),
    };
    if imm < 0 || imm % 4 != 0 || imm > 1020 {
        return Err(AsmError::new(
            line,
            "LDREX: offset must be 0..1020, word-aligned",
        ));
    }
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xE85).with_rn(rn);
    let hw2 = T2DualRegImm8::ZERO
        .with_rt(rt)
        .with_rt2(0xF)
        .with_imm8((imm / 4) as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_strex(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rt, rn, imm) = match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] => (*rd, *rt, *base, *imm),
        _ => return Err(AsmError::new(line, "STREX: need Rd, Rt, [Rn, #imm]")),
    };
    if imm < 0 || imm % 4 != 0 || imm > 1020 {
        return Err(AsmError::new(
            line,
            "STREX: offset must be 0..1020, word-aligned",
        ));
    }
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xE84).with_rn(rn);
    let hw2 = T2DualRegImm8::ZERO
        .with_rt(rt)
        .with_rt2(rd)
        .with_imm8((imm / 4) as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

/// LDREXD Rt, Rt2, [Rn] and STREXD Rd, Rt, Rt2, [Rn].
fn encode_t2_exclusive_double(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let load = inst.mnemonic == Mnemonic::Ldrexd;
    let (rd, rt, rt2, rn) = match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Reg(rt2),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] if load => (0, *rt, *rt2, *base),
        [
            Operand::Reg(rd),
            Operand::Reg(rt),
            Operand::Reg(rt2),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] if !load => (*rd, *rt, *rt2, *base),
        _ => return Err(AsmError::new(line, "LDREXD/STREXD: need Rt, Rt2, [Rn]")),
    };
    let hw1 = T2Hw1Rn::ZERO
        .with_prefix(if load { 0xE8D } else { 0xE8C })
        .with_rn(rn);
    let hw2 = T2DualRegImm8::ZERO
        .with_rt(rt)
        .with_rt2(rt2)
        .with_imm8(if load { 0x7F } else { 0x70 | rd });
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_ldrex_bh(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rt, rn) = match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => (*rt, *base),
        _ => return Err(AsmError::new(line, "LDREXB/H: need Rt, [Rn]")),
    };
    let op = if inst.mnemonic == Mnemonic::Ldrexb {
        4
    } else {
        5
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xE8D).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(rt)
        .with_rd(0xF)
        .with_op(op)
        .with_rm(0xF);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_strex_bh(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rt, rn) = match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => (*rd, *rt, *base),
        _ => return Err(AsmError::new(line, "STREXB/H: need Rd, Rt, [Rn]")),
    };
    let op = if inst.mnemonic == Mnemonic::Strexb {
        4
    } else {
        5
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xE8C).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(rt)
        .with_rd(0xF)
        .with_op(op)
        .with_rm(rd);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// System: MRS, MSR
// ---------------------------------------------------------------------------

fn encode_t2_mrs(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, sysm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::SysReg(sysm)] => (*rd, *sysm as u16),
        [Operand::Reg(rd), Operand::Imm(sysm)] => (*rd, *sysm as u16),
        _ => return Err(AsmError::new(line, "MRS: need Rd, sysreg")),
    };
    // A-profile CPSR/SPSR (bit 7 set, bit 4 = SPSR): MRS Rd, CPSR is
    // F3EF 8000|Rd<<8, SPSR F3FF.  It reads the whole register.
    if sysm & 0x80 != 0 {
        if sysm & 0x0F != 0x0F || sysm & 0x20 == 0 {
            return Err(AsmError::new(line, "MRS: CPSR/SPSR takes no field suffix"));
        }
        let hw1: u16 = if sysm & 0x10 != 0 { 0xF3FF } else { 0xF3EF };
        return Ok(emit32_thumb(hw1, 0x8000 | (u16::from(rd) << 8)));
    }
    // MRS: hw1 = F3EF (fixed, Rn=PC), hw2 = 1000 Rd sysm[7:0]
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xF3E).with_rn(PC);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0x8)
        .with_rd(rd)
        .with_op((sysm >> 4) as u8 & 0xF)
        .with_rm(sysm as u8 & 0xF);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_msr(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (sysm, rn) = match inst.operands.as_slice() {
        [Operand::SysReg(sysm), Operand::Reg(rn)] => (*sysm as u16, *rn),
        [Operand::Imm(sysm), Operand::Reg(rn)] => (*sysm as u16, *rn),
        _ => return Err(AsmError::new(line, "MSR: need sysreg, Rn")),
    };
    // A-profile CPSR/SPSR_<fields>: F380|Rn (F390 for SPSR), 8000|mask<<8.
    // A bare name writes the control and flags fields, as in LLVM.
    if sysm & 0x80 != 0 {
        let mask = if sysm & 0x20 != 0 { 0x9 } else { sysm & 0x0F };
        let hw1: u16 = if sysm & 0x10 != 0 { 0xF390 } else { 0xF380 };
        return Ok(emit32_thumb(hw1 | u16::from(rn), 0x8000 | (mask << 8)));
    }
    // MSR: hw1 = F380|Rn, hw2 = 1000 1000 sysm[7:0]
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xF38).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0x8)
        .with_rd(0x8)
        .with_op((sysm >> 4) as u8 & 0xF)
        .with_rm(sysm as u8 & 0xF);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Table branch
// ---------------------------------------------------------------------------

fn encode_t2_tb(inst: &Instruction, half: bool) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rn, rm) = match inst.operands.as_slice() {
        // TBB takes [Rn, Rm]; TBH takes [Rn, Rm, LSL #1].
        [
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, false),
                pre_index: true,
                writeback: false,
            },
        ] if !half => (*base, *rm),
        [
            Operand::Memory {
                base,
                offset: MemOffset::RegShift(rm, ShiftType::Lsl, 1, false),
                pre_index: true,
                writeback: false,
            },
        ] if half => (*base, *rm),
        _ if half => return Err(AsmError::new(line, "TBH: need [Rn, Rm, LSL #1]")),
        _ => return Err(AsmError::new(line, "TBB: need [Rn, Rm]")),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xE8D).with_rn(rn);
    let hw2 = T2MulHw2::ZERO.with_ra(0xF).with_op(half as u8).with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Saturation: SSAT, USAT
// ---------------------------------------------------------------------------

/// Thumb SSAT/USAT shift ASR by 32 is not encodable (the encoding is
/// SSAT16/USAT16).
fn check_t2_sat_shift(shift_type: u8, amount: u8, line: usize) -> Result<(), AsmError> {
    if shift_type == 1 && !(1..=31).contains(&amount) {
        return Err(AsmError::new(
            line,
            "SSAT/USAT: Thumb ASR shift must be 1..31",
        ));
    }
    Ok(())
}

fn encode_t2_ssat(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let (rd, sat, rn, shift_type, shift_amt) = parse_sat_operands(inst)?;
    let sat = super::saturate_bits(sat, 1, 32, inst.line)?;
    check_t2_sat_shift(shift_type, shift_amt, inst.line)?;
    // SSAT: 11110 0 11 00 sh 0 Rn | 0 imm3 Rd imm2 0 sat_imm
    let sh = shift_type == 1; // ASR=1, LSL=0
    let hw1 = T2Hw1Rn::ZERO
        .with_prefix(0xF30 | ((sh as u16) << 1))
        .with_rn(rn);
    let hw2 = T2BitFieldHw2::ZERO
        .with_imm3((shift_amt >> 2) & 7)
        .with_rd(rd)
        .with_imm2(shift_amt & 3)
        .with_width5(sat - 1);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_usat(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let (rd, sat, rn, shift_type, shift_amt) = parse_sat_operands(inst)?;
    let sat = super::saturate_bits(sat, 0, 31, inst.line)?;
    check_t2_sat_shift(shift_type, shift_amt, inst.line)?;
    // USAT: 11110 0 11 10 sh 0 Rn | 0 imm3 Rd imm2 0 sat_imm
    let sh = shift_type == 1;
    let hw1 = T2Hw1Rn::ZERO
        .with_prefix(0xF38 | ((sh as u16) << 1))
        .with_rn(rn);
    let hw2 = T2BitFieldHw2::ZERO
        .with_imm3((shift_amt >> 2) & 7)
        .with_rd(rd)
        .with_imm2(shift_amt & 3)
        .with_width5(sat);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn parse_sat_operands(inst: &Instruction) -> Result<(u8, i64, u8, u8, u8), AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        // SSAT/USAT Rd, #sat, Rn
        [Operand::Reg(rd), Operand::Imm(sat), Operand::Reg(rn)] => Ok((*rd, *sat, *rn, 0, 0)),
        // SSAT/USAT Rd, #sat, Rn, LSL/ASR #shift
        [
            Operand::Reg(rd),
            Operand::Imm(sat),
            Operand::Shifted(rn, st, amount),
        ] => {
            let shift_type = match st {
                ShiftType::Lsl => 0u8,
                ShiftType::Asr => 1u8,
                _ => return Err(AsmError::new(line, "SSAT/USAT: only LSL/ASR shift")),
            };
            let shift_amt = match amount.as_ref() {
                Operand::Imm(n) => *n as u8,
                _ => return Err(AsmError::new(line, "expected immediate shift")),
            };
            Ok((*rd, *sat, *rn, shift_type, shift_amt))
        }
        _ => Err(AsmError::new(line, "SSAT/USAT: invalid operands")),
    }
}

// ---------------------------------------------------------------------------
// Byte reversal / extend (wide forms)
// ---------------------------------------------------------------------------

fn encode_t2_extend(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rm, rotate) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => (*rd, *rm, 0),
        // SXTB Rd, Rm, ROR #8/16/24 (the byte reversals have no rotation)
        [Operand::Reg(rd), Operand::Shifted(rm, shift, amount)]
            if !matches!(
                inst.mnemonic,
                Mnemonic::Rev | Mnemonic::Rev16 | Mnemonic::Revsh
            ) && *shift == ShiftType::Ror =>
        {
            (*rd, *rm, rotation_field(amount, line)?)
        }
        _ => return Err(AsmError::new(line, "expected Rd, Rm")),
    };
    let (prefix, rn_val, hw2_op): (u16, u8, u8) = match inst.mnemonic {
        Mnemonic::Sxth => (0xFA0, PC, 0x8),
        Mnemonic::Sxtb => (0xFA4, PC, 0x8),
        Mnemonic::Uxth => (0xFA1, PC, 0x8),
        Mnemonic::Uxtb => (0xFA5, PC, 0x8),
        Mnemonic::Sxtb16 => (0xFA2, PC, 0x8),
        Mnemonic::Uxtb16 => (0xFA3, PC, 0x8),
        Mnemonic::Rev => (0xFA9, rm, 0x8),
        Mnemonic::Rev16 => (0xFA9, rm, 0x9),
        Mnemonic::Revsh => (0xFA9, rm, 0xB),
        _ => unreachable!(),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn_val);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0xF)
        .with_rd(rd)
        .with_op(hw2_op | rotate)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

/// The rotation field (0..=3) of an extend's `ror #8/16/24` operand.
fn rotation_field(amount: &Operand, line: usize) -> Result<u8, AsmError> {
    match amount {
        Operand::Imm(n @ (0 | 8 | 16 | 24)) => Ok((*n / 8) as u8),
        _ => Err(AsmError::new(line, "rotate amount must be 8, 16, or 24")),
    }
}

// ---------------------------------------------------------------------------
// Extend and add
// ---------------------------------------------------------------------------

fn encode_t2_extend_add(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // SXTAB Rd, Rn, Rm [, ROR #rot]
    let (rd, rn, rm, rot) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => (*rd, *rn, *rm, 0u8),
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Shifted(rm, ShiftType::Ror, amt),
        ] => (*rd, *rn, *rm, rotation_field(amt, line)?),
        _ => return Err(AsmError::new(line, "extend-add: need Rd, Rn, Rm")),
    };
    let prefix: u16 = match inst.mnemonic {
        Mnemonic::Sxtab => 0xFA4,
        Mnemonic::Sxtah => 0xFA0,
        Mnemonic::Uxtab => 0xFA5,
        Mnemonic::Uxtah => 0xFA1,
        Mnemonic::Sxtab16 => 0xFA2,
        Mnemonic::Uxtab16 => 0xFA3,
        _ => unreachable!(),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0xF)
        .with_rd(rd)
        .with_op(0x8 | (rot & 3))
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// DSP multiply
// ---------------------------------------------------------------------------

fn encode_t2_dsp_mul(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // Most DSP multiply: Rd, Rn, Rm [, Ra]
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let (prefix, op) = dsp_mul_opcode_3(inst.mnemonic, line)?;
            let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(*rn);
            let hw2 = T2MulHw2::ZERO
                .with_ra(0xF)
                .with_rd(*rd)
                .with_op(op)
                .with_rm(*rm);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            let (prefix, op) = dsp_mul_opcode_4(inst.mnemonic, line)?;
            let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(*rn);
            let hw2 = T2MulHw2::ZERO
                .with_ra(*ra)
                .with_rd(*rd)
                .with_op(op)
                .with_rm(*rm);
            Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
        }
        _ => Err(AsmError::new(line, "DSP multiply: invalid operands")),
    }
}

fn dsp_mul_opcode_3(m: Mnemonic, line: usize) -> Result<(u16, u8), AsmError> {
    Ok(match m {
        Mnemonic::Smmul => (0xFB5, 0x0), // Ra=1111
        Mnemonic::Smmulr => (0xFB5, 0x1),
        Mnemonic::Smuad => (0xFB2, 0x0),
        Mnemonic::Smuadx => (0xFB2, 0x1),
        Mnemonic::Smusd => (0xFB4, 0x0),
        Mnemonic::Smusdx => (0xFB4, 0x1),
        Mnemonic::Smulwb => (0xFB3, 0x0),
        Mnemonic::Smulwt => (0xFB3, 0x1),
        Mnemonic::Usad8 => (0xFB7, 0x0),
        Mnemonic::Smulbb => (0xFB1, 0x0),
        Mnemonic::Smulbt => (0xFB1, 0x1),
        Mnemonic::Smultb => (0xFB1, 0x2),
        Mnemonic::Smultt => (0xFB1, 0x3),
        _ => return Err(AsmError::new(line, "unexpected DSP mul mnemonic")),
    })
}

fn dsp_mul_opcode_4(m: Mnemonic, line: usize) -> Result<(u16, u8), AsmError> {
    Ok(match m {
        Mnemonic::Smmla => (0xFB5, 0x0),
        Mnemonic::Smmlar => (0xFB5, 0x1),
        Mnemonic::Smmls => (0xFB6, 0x0),
        Mnemonic::Smmlsr => (0xFB6, 0x1),
        Mnemonic::Smlad => (0xFB2, 0x0),
        Mnemonic::Smladx => (0xFB2, 0x1),
        Mnemonic::Smlsd => (0xFB4, 0x0),
        Mnemonic::Smlsdx => (0xFB4, 0x1),
        Mnemonic::Smlawb => (0xFB3, 0x0),
        Mnemonic::Smlawt => (0xFB3, 0x1),
        Mnemonic::Usada8 => (0xFB7, 0x0),
        Mnemonic::Smlabb => (0xFB1, 0x0),
        Mnemonic::Smlabt => (0xFB1, 0x1),
        Mnemonic::Smlatb => (0xFB1, 0x2),
        Mnemonic::Smlatt => (0xFB1, 0x3),
        _ => return Err(AsmError::new(line, "unexpected DSP mul mnemonic")),
    })
}

/// SSAT16 and USAT16 Rd, #sat, Rn.
fn encode_t2_sat16(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let signed = inst.mnemonic == Mnemonic::Ssat16;
    let (rd, imm, rn) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(imm), Operand::Reg(rn)] => (*rd, *imm, *rn),
        _ => return Err(AsmError::new(line, "SSAT16/USAT16: need Rd, #sat, Rn")),
    };
    let field = if signed {
        (1..=16).contains(&imm).then(|| imm - 1)
    } else {
        (0..=15).contains(&imm).then_some(imm)
    }
    .ok_or_else(|| AsmError::new(line, "saturation position out of range"))?;
    let hw1 = T2Hw1Rn::ZERO
        .with_prefix(if signed { 0xF32 } else { 0xF3A })
        .with_rn(rn);
    let hw2 = T2MulHw2::ZERO.with_rd(rd).with_rm(field as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_dsp_long_mul(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rdlo, rdhi, rn, rm) = match inst.operands.as_slice() {
        [
            Operand::Reg(rdlo),
            Operand::Reg(rdhi),
            Operand::Reg(rn),
            Operand::Reg(rm),
        ] => (*rdlo, *rdhi, *rn, *rm),
        _ => return Err(AsmError::new(line, "DSP long mul: need RdLo, RdHi, Rn, Rm")),
    };
    let (prefix, hw2_op): (u16, u8) = match inst.mnemonic {
        Mnemonic::Smlalbb => (0xFBC, 0x8),
        Mnemonic::Smlalbt => (0xFBC, 0x9),
        Mnemonic::Smlaltb => (0xFBC, 0xA),
        Mnemonic::Smlaltt => (0xFBC, 0xB),
        Mnemonic::Smlald => (0xFBC, 0xC),
        Mnemonic::Smlaldx => (0xFBC, 0xD),
        Mnemonic::Smlsld => (0xFBD, 0xC),
        Mnemonic::Smlsldx => (0xFBD, 0xD),
        Mnemonic::Umaal => (0xFBE, 0x6),
        _ => return Err(AsmError::new(line, "unexpected DSP long mul")),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(rdlo)
        .with_rd(rdhi)
        .with_op(hw2_op)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Parallel arithmetic
// ---------------------------------------------------------------------------

fn encode_t2_parallel(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rn, rm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => (*rd, *rn, *rm),
        _ => return Err(AsmError::new(line, "parallel: need Rd, Rn, Rm")),
    };
    let (prefix, op) = parallel_opcode(inst.mnemonic, line)?;
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0xF)
        .with_rd(rd)
        .with_op(op)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn parallel_opcode(m: Mnemonic, _line: usize) -> Result<(u16, u8), AsmError> {
    Ok(match m {
        // Signed
        Mnemonic::Sadd8 => (0xFA8, 0x0),
        Mnemonic::Sadd16 => (0xFA9, 0x0),
        Mnemonic::Ssub8 => (0xFAC, 0x0),
        Mnemonic::Ssub16 => (0xFAD, 0x0),
        Mnemonic::Sasx => (0xFAA, 0x0),
        Mnemonic::Ssax => (0xFAE, 0x0),
        // Unsigned
        Mnemonic::Uadd8 => (0xFA8, 0x4),
        Mnemonic::Uadd16 => (0xFA9, 0x4),
        Mnemonic::Usub8 => (0xFAC, 0x4),
        Mnemonic::Usub16 => (0xFAD, 0x4),
        Mnemonic::Uasx => (0xFAA, 0x4),
        Mnemonic::Usax => (0xFAE, 0x4),
        // Saturating
        Mnemonic::Qadd8 => (0xFA8, 0x1),
        Mnemonic::Qadd16 => (0xFA9, 0x1),
        Mnemonic::Qsub8 => (0xFAC, 0x1),
        Mnemonic::Qsub16 => (0xFAD, 0x1),
        Mnemonic::Qasx => (0xFAA, 0x1),
        Mnemonic::Qsax => (0xFAE, 0x1),
        // Signed halving
        Mnemonic::Shadd8 => (0xFA8, 0x2),
        Mnemonic::Shadd16 => (0xFA9, 0x2),
        Mnemonic::Shsub8 => (0xFAC, 0x2),
        Mnemonic::Shsub16 => (0xFAD, 0x2),
        Mnemonic::Shasx => (0xFAA, 0x2),
        Mnemonic::Shsax => (0xFAE, 0x2),
        // Unsigned halving
        Mnemonic::Uhadd8 => (0xFA8, 0x6),
        Mnemonic::Uhadd16 => (0xFA9, 0x6),
        Mnemonic::Uhsub8 => (0xFAC, 0x6),
        Mnemonic::Uhsub16 => (0xFAD, 0x6),
        Mnemonic::Uhasx => (0xFAA, 0x6),
        Mnemonic::Uhsax => (0xFAE, 0x6),
        // Unsigned saturating
        Mnemonic::Uqadd8 => (0xFA8, 0x5),
        Mnemonic::Uqadd16 => (0xFA9, 0x5),
        Mnemonic::Uqsub8 => (0xFAC, 0x5),
        Mnemonic::Uqsub16 => (0xFAD, 0x5),
        Mnemonic::Uqasx => (0xFAA, 0x5),
        Mnemonic::Uqsax => (0xFAE, 0x5),
        _ => unreachable!(),
    })
}

// ---------------------------------------------------------------------------
// Saturating arithmetic: QADD, QDADD, QSUB, QDSUB
// ---------------------------------------------------------------------------

fn encode_t2_sat_arith(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rm, rn) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm), Operand::Reg(rn)] => (*rd, *rm, *rn),
        _ => return Err(AsmError::new(line, "QADD/QSUB: need Rd, Rm, Rn")),
    };
    let op: u8 = match inst.mnemonic {
        Mnemonic::Qadd => 0x8,
        Mnemonic::Qdadd => 0x9,
        Mnemonic::Qsub => 0xA,
        Mnemonic::Qdsub => 0xB,
        _ => unreachable!(),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xFA8).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0xF)
        .with_rd(rd)
        .with_op(op)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Packing: PKHBT, PKHTB, SEL
// ---------------------------------------------------------------------------

fn encode_t2_pkhbt(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rn, rm, shift_amt) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => (*rd, *rn, *rm, 0u8),
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Shifted(rm, _, amt),
        ] => {
            let a = match amt.as_ref() {
                Operand::Imm(n) => *n as u8,
                _ => 0,
            };
            (*rd, *rn, *rm, a)
        }
        _ => return Err(AsmError::new(line, "PKHBT/PKHTB: need Rd, Rn, Rm")),
    };
    let tb = inst.mnemonic == Mnemonic::Pkhtb;
    let stype = if tb { 0b10u8 } else { 0b00u8 }; // ASR for PKHTB, LSL for PKHBT
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xEAC).with_rn(rn);
    let hw2 = T2DpRegHw2::ZERO
        .with_imm3((shift_amt >> 2) & 7)
        .with_rd(rd)
        .with_imm2(shift_amt & 3)
        .with_stype(stype)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_sel(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rn, rm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => (*rd, *rn, *rm),
        _ => return Err(AsmError::new(line, "SEL: need Rd, Rn, Rm")),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xFAA).with_rn(rn);
    let hw2 = T2MulHw2::ZERO
        .with_ra(0xF)
        .with_rd(rd)
        .with_op(0x8)
        .with_rm(rm);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

// ---------------------------------------------------------------------------
// Misc: DBG, CPS, unprivileged load/store, preload
// ---------------------------------------------------------------------------

fn encode_t2_dbg(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let opt = super::system::dbg_option(inst)?;
    // DBG: hw1 = F3AF (fixed), hw2 = 80F0 | option
    let hw1 = T2Hw1Rn::ZERO.with_prefix(0xF3A).with_rn(PC);
    let hw2 = T2MulHw2::ZERO.with_ra(0x8).with_op(0xF).with_rm(opt as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_ldr_str_unpriv(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rt, rn, imm) = match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index: true,
                writeback: false,
            },
        ] => (*rt, *base, *imm),
        _ => {
            return Err(AsmError::new(
                line,
                "unprivileged LDR/STR: need Rt, [Rn, #imm]",
            ));
        }
    };
    if !(0..=255).contains(&imm) {
        return Err(AsmError::new(
            line,
            "unprivileged LDR/STR: offset must be 0..255",
        ));
    }
    let prefix: u16 = match inst.mnemonic {
        Mnemonic::Ldrt => 0xF85,
        Mnemonic::Strt => 0xF84,
        Mnemonic::Ldrbt => 0xF81,
        Mnemonic::Strbt => 0xF80,
        Mnemonic::Ldrht => 0xF83,
        Mnemonic::Strht => 0xF82,
        Mnemonic::Ldrsbt => 0xF91,
        Mnemonic::Ldrsht => 0xF93,
        _ => unreachable!(),
    };
    let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
    // Unprivileged: P=1, U=1, W=0
    let hw2 = T2RtPuwImm8::ZERO
        .with_rt(rt)
        .with_fixed(true)
        .with_p(true)
        .with_u(true)
        .with_imm8(imm as u8);
    Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
}

fn encode_t2_preload(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rn, imm) = match inst.operands.as_slice() {
        [
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] => (*base, *imm),
        _ => return Err(AsmError::new(line, "PLD/PLI: need [Rn, #imm]")),
    };
    // PLD: prefix 0xF89 (positive) / 0xF81 (negative), PLI: 0xF99 / 0xF91,
    // PLDW (the multiprocessing extensions): 0xF8B / 0xF83
    let (pos_prefix, neg_prefix): (u16, u16) = match inst.mnemonic {
        Mnemonic::Pld => (0xF89, 0xF81),
        Mnemonic::Pldw => (0xF8B, 0xF83),
        _ => (0xF99, 0xF91),
    };
    let (add, abs) = split_offset(imm);
    if inst.mnemonic == Mnemonic::Pldw && rn == PC {
        return Err(AsmError::new(line, "PLDW: PC is not a valid base register"));
    }
    if rn == PC && abs <= 4095 {
        // The literal form has an add/subtract bit and imm12 whatever the sign.
        let prefix = neg_prefix | if add { 0x008 } else { 0 };
        let hw1 = T2Hw1Rn::ZERO.with_prefix(prefix).with_rn(rn);
        let hw2 = T2RtImm12::ZERO.with_rt(0xF).with_imm12(abs as u16);
        Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
    } else if add && abs <= 4095 {
        let hw1 = T2Hw1Rn::ZERO.with_prefix(pos_prefix).with_rn(rn);
        let hw2 = T2RtImm12::ZERO.with_rt(0xF).with_imm12(abs as u16);
        Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
    } else if !add && abs <= 255 {
        let hw1 = T2Hw1Rn::ZERO.with_prefix(neg_prefix).with_rn(rn);
        let hw2 = T2RtPuwImm8::ZERO
            .with_rt(0xF)
            .with_fixed(true)
            .with_p(true)
            .with_imm8(abs as u8);
        Ok(emit32_thumb(hw1.raw_value(), hw2.raw_value()))
    } else {
        Err(AsmError::new(line, "PLD/PLI: offset out of range"))
    }
}

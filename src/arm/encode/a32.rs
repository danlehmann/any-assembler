use std::collections::HashMap;

use super::Equs;

use crate::arm::ast::*;
use crate::error::AsmError;

use super::bits::{put32, split_offset};
use super::{EncodedInst, check_dual_registers, check_writeback_base, resolve_expr_u32};

// ---------------------------------------------------------------------------
// A32 instruction formats
// ---------------------------------------------------------------------------

/// Data processing - immediate operand
/// cond 001 opcode S Rn Rd rotate imm8
#[derive(Clone, Copy)]
struct DpImm(u32);

impl DpImm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `imm8`: bits 0..=7.
    const fn with_imm8(self, v: u8) -> Self {
        Self(put32(self.0, 0, 8, v as u32))
    }

    /// Sets `rotate`: bits 8..=11.
    const fn with_rotate(self, v: u8) -> Self {
        Self(put32(self.0, 8, 4, v as u32))
    }

    /// Sets `rd`: bits 12..=15.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `s`: bit 20.
    const fn with_s(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `opcode`: bits 21..=24.
    const fn with_opcode(self, v: u8) -> Self {
        Self(put32(self.0, 21, 4, v as u32))
    }

    /// Sets `imm_flag`: bit 25 (1 for immediate operand).
    const fn with_imm_flag(self, v: bool) -> Self {
        Self(put32(self.0, 25, 1, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_imm_flag(true)
    }
}

/// Data processing - register operand (immediate shift)
/// cond 000 opcode S Rn Rd shift_imm shift_type 0 Rm
#[derive(Clone, Copy)]
struct DpReg(u32);

impl DpReg {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `shift_type`: bits 5..=6.
    const fn with_shift_type(self, v: u8) -> Self {
        Self(put32(self.0, 5, 2, v as u32))
    }

    /// Sets `shift_imm`: bits 7..=11.
    const fn with_shift_imm(self, v: u8) -> Self {
        Self(put32(self.0, 7, 5, v as u32))
    }

    /// Sets `rd`: bits 12..=15.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `s`: bit 20.
    const fn with_s(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `opcode`: bits 21..=24.
    const fn with_opcode(self, v: u8) -> Self {
        Self(put32(self.0, 21, 4, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO
    }
}

/// Data processing - register operand (register-controlled shift)
/// cond 000 opcode S Rn Rd Rs 0 shift_type 1 Rm
#[derive(Clone, Copy)]
struct DpRegShift(u32);

impl DpRegShift {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed4`: bit 4, always 1 (register shift indicator).
    const fn with_fixed4(self, v: bool) -> Self {
        Self(put32(self.0, 4, 1, v as u32))
    }

    /// Sets `shift_type`: bits 5..=6.
    const fn with_shift_type(self, v: u8) -> Self {
        Self(put32(self.0, 5, 2, v as u32))
    }

    /// Sets `rs`: bits 8..=11.
    const fn with_rs(self, v: u8) -> Self {
        Self(put32(self.0, 8, 4, v as u32))
    }

    /// Sets `rd`: bits 12..=15.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `s`: bit 20.
    const fn with_s(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `opcode`: bits 21..=24.
    const fn with_opcode(self, v: u8) -> Self {
        Self(put32(self.0, 21, 4, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_fixed4(true)
    }
}

/// Load/Store immediate offset
/// cond 01 I P U B W L Rn Rt offset12
#[derive(Clone, Copy)]
struct LdrStrImm(u32);

impl LdrStrImm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `offset12`: bits 0..=11.
    const fn with_offset12(self, v: u16) -> Self {
        Self(put32(self.0, 0, 12, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `load`: bit 20.
    const fn with_load(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `writeback`: bit 21.
    const fn with_writeback(self, v: bool) -> Self {
        Self(put32(self.0, 21, 1, v as u32))
    }

    /// Sets `byte`: bit 22.
    const fn with_byte(self, v: bool) -> Self {
        Self(put32(self.0, 22, 1, v as u32))
    }

    /// Sets `add`: bit 23.
    const fn with_add(self, v: bool) -> Self {
        Self(put32(self.0, 23, 1, v as u32))
    }

    /// Sets `pre`: bit 24.
    const fn with_pre(self, v: bool) -> Self {
        Self(put32(self.0, 24, 1, v as u32))
    }

    /// Sets `class_bit`: bit 26 (1 for load/store).
    const fn with_class_bit(self, v: bool) -> Self {
        Self(put32(self.0, 26, 1, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_class_bit(true)
    }
}

/// Branch (B/BL)
/// cond 101 L offset24
#[derive(Clone, Copy)]
struct Branch(u32);

impl Branch {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `offset`: bits 0..=23.
    const fn with_offset(self, v: u32) -> Self {
        Self(put32(self.0, 0, 24, v))
    }

    /// Sets `link`: bit 24.
    const fn with_link(self, v: bool) -> Self {
        Self(put32(self.0, 24, 1, v as u32))
    }

    /// Sets `class`: bits 25..=27 (101 for branch).
    const fn with_class(self, v: u8) -> Self {
        Self(put32(self.0, 25, 3, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_class(0b101)
    }
}

/// Halfword/signed load/store - immediate offset
/// cond 000P U1WL Rn Rt imm4H 1SH1 imm4L
#[derive(Clone, Copy)]
struct HalfWordImm(u32);

impl HalfWordImm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `imm4l`: bits 0..=3.
    const fn with_imm4l(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed4`: bit 4 (always 1).
    const fn with_fixed4(self, v: bool) -> Self {
        Self(put32(self.0, 4, 1, v as u32))
    }

    /// Sets `h`: bit 5.
    const fn with_h(self, v: bool) -> Self {
        Self(put32(self.0, 5, 1, v as u32))
    }

    /// Sets `s`: bit 6.
    const fn with_s(self, v: bool) -> Self {
        Self(put32(self.0, 6, 1, v as u32))
    }

    /// Sets `fixed7`: bit 7 (always 1).
    const fn with_fixed7(self, v: bool) -> Self {
        Self(put32(self.0, 7, 1, v as u32))
    }

    /// Sets `imm4h`: bits 8..=11.
    const fn with_imm4h(self, v: u8) -> Self {
        Self(put32(self.0, 8, 4, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `load`: bit 20.
    const fn with_load(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `writeback`: bit 21.
    const fn with_writeback(self, v: bool) -> Self {
        Self(put32(self.0, 21, 1, v as u32))
    }

    /// Sets `imm_flag`: bit 22 (1 for immediate offset).
    const fn with_imm_flag(self, v: bool) -> Self {
        Self(put32(self.0, 22, 1, v as u32))
    }

    /// Sets `add`: bit 23.
    const fn with_add(self, v: bool) -> Self {
        Self(put32(self.0, 23, 1, v as u32))
    }

    /// Sets `pre`: bit 24.
    const fn with_pre(self, v: bool) -> Self {
        Self(put32(self.0, 24, 1, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO
            .with_fixed4(true)
            .with_fixed7(true)
            .with_imm_flag(true)
    }
}

/// Halfword/signed load/store - register offset
/// cond 000P U0WL Rn Rt 0000 1SH1 Rm
#[derive(Clone, Copy)]
struct HalfWordReg(u32);

impl HalfWordReg {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed4`: bit 4 (always 1).
    const fn with_fixed4(self, v: bool) -> Self {
        Self(put32(self.0, 4, 1, v as u32))
    }

    /// Sets `h`: bit 5.
    const fn with_h(self, v: bool) -> Self {
        Self(put32(self.0, 5, 1, v as u32))
    }

    /// Sets `s`: bit 6.
    const fn with_s(self, v: bool) -> Self {
        Self(put32(self.0, 6, 1, v as u32))
    }

    /// Sets `fixed7`: bit 7 (always 1).
    const fn with_fixed7(self, v: bool) -> Self {
        Self(put32(self.0, 7, 1, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `load`: bit 20.
    const fn with_load(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `writeback`: bit 21.
    const fn with_writeback(self, v: bool) -> Self {
        Self(put32(self.0, 21, 1, v as u32))
    }

    /// Sets `add`: bit 23.
    const fn with_add(self, v: bool) -> Self {
        Self(put32(self.0, 23, 1, v as u32))
    }

    /// Sets `pre`: bit 24.
    const fn with_pre(self, v: bool) -> Self {
        Self(put32(self.0, 24, 1, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_fixed4(true).with_fixed7(true)
    }
}

/// Load/store register offset (with optional shift)
/// cond 011P UBWL Rn Rt shift_imm type 0 Rm
#[derive(Clone, Copy)]
struct LdrStrReg(u32);

impl LdrStrReg {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `shift_type`: bits 5..=6.
    const fn with_shift_type(self, v: u8) -> Self {
        Self(put32(self.0, 5, 2, v as u32))
    }

    /// Sets `shift_imm`: bits 7..=11.
    const fn with_shift_imm(self, v: u8) -> Self {
        Self(put32(self.0, 7, 5, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `load`: bit 20.
    const fn with_load(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `writeback`: bit 21.
    const fn with_writeback(self, v: bool) -> Self {
        Self(put32(self.0, 21, 1, v as u32))
    }

    /// Sets `byte`: bit 22.
    const fn with_byte(self, v: bool) -> Self {
        Self(put32(self.0, 22, 1, v as u32))
    }

    /// Sets `add`: bit 23.
    const fn with_add(self, v: bool) -> Self {
        Self(put32(self.0, 23, 1, v as u32))
    }

    /// Sets `pre`: bit 24.
    const fn with_pre(self, v: bool) -> Self {
        Self(put32(self.0, 24, 1, v as u32))
    }

    /// Sets `class`: bits 25..=27 (011 for register offset load/store).
    const fn with_class(self, v: u8) -> Self {
        Self(put32(self.0, 25, 3, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_class(0b011)
    }
}

/// Load/store multiple
/// cond 100P U0WL Rn reglist
#[derive(Clone, Copy)]
struct LdmStm(u32);

impl LdmStm {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `reglist`: bits 0..=15.
    const fn with_reglist(self, v: u16) -> Self {
        Self(put32(self.0, 0, 16, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `load`: bit 20.
    const fn with_load(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `writeback`: bit 21.
    const fn with_writeback(self, v: bool) -> Self {
        Self(put32(self.0, 21, 1, v as u32))
    }

    /// Sets `add`: bit 23.
    const fn with_add(self, v: bool) -> Self {
        Self(put32(self.0, 23, 1, v as u32))
    }

    /// Sets `pre`: bit 24.
    const fn with_pre(self, v: bool) -> Self {
        Self(put32(self.0, 24, 1, v as u32))
    }

    /// Sets `class`: bits 25..=27 (100 for load/store multiple).
    const fn with_class(self, v: u8) -> Self {
        Self(put32(self.0, 25, 3, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_class(0b100)
    }
}

/// Multiply accumulate: MUL/MLA/MLS/long multiply
/// cond 0000 opcode S RdHi RdLo Rm 1001 Rn
#[derive(Clone, Copy)]
struct MulLong(u32);

impl MulLong {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed4`: bit 4 (always 1).
    const fn with_fixed4(self, v: bool) -> Self {
        Self(put32(self.0, 4, 1, v as u32))
    }

    /// Sets `fixed7`: bit 7 (always 1).
    const fn with_fixed7(self, v: bool) -> Self {
        Self(put32(self.0, 7, 1, v as u32))
    }

    /// Sets `rm`: bits 8..=11.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 8, 4, v as u32))
    }

    /// Sets `rdlo`: bits 12..=15.
    const fn with_rdlo(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rdhi`: bits 16..=19.
    const fn with_rdhi(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `s`: bit 20.
    const fn with_s(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `op`: bits 21..=27.
    const fn with_op(self, v: u8) -> Self {
        Self(put32(self.0, 21, 7, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_fixed4(true).with_fixed7(true)
    }
}

/// Media multiply instructions (SMMUL, SMMLA, SMMLS, SMUAD, SMUSD, SMLAD, SMLSD, USAD8, etc.)
/// cond op1[27:20] Rd Ra Rm op2[7:4] Rn
#[derive(Clone, Copy)]
struct MediaMul(u32);

impl MediaMul {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `op2`: bits 4..=7.
    const fn with_op2(self, v: u8) -> Self {
        Self(put32(self.0, 4, 4, v as u32))
    }

    /// Sets `rm`: bits 8..=11.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 8, 4, v as u32))
    }

    /// Sets `ra`: bits 12..=15.
    const fn with_ra(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rd`: bits 16..=19.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `op1`: bits 20..=27.
    const fn with_op1(self, v: u8) -> Self {
        Self(put32(self.0, 20, 8, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }
}

/// Halfword multiply (SMULxy, SMLAxy, SMULWy, SMLAWy)
/// cond op[27:20] Rd Rn/Ra Rs/Rm 1 y x 0 Rm/Rn
#[derive(Clone, Copy)]
struct HalfMul(u32);

impl HalfMul {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `x`: bit 5.
    const fn with_x(self, v: bool) -> Self {
        Self(put32(self.0, 5, 1, v as u32))
    }

    /// Sets `y`: bit 6.
    const fn with_y(self, v: bool) -> Self {
        Self(put32(self.0, 6, 1, v as u32))
    }

    /// Sets `fixed7`: bit 7 (always 1).
    const fn with_fixed7(self, v: bool) -> Self {
        Self(put32(self.0, 7, 1, v as u32))
    }

    /// Sets `rs`: bits 8..=11.
    const fn with_rs(self, v: u8) -> Self {
        Self(put32(self.0, 8, 4, v as u32))
    }

    /// Sets `ra`: bits 12..=15.
    const fn with_ra(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rd`: bits 16..=19.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `op`: bits 20..=27.
    const fn with_op(self, v: u8) -> Self {
        Self(put32(self.0, 20, 8, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_fixed7(true)
    }
}

/// SWP / SWPB
/// cond 0001 0B00 Rn Rt 0000 1001 Rm
#[derive(Clone, Copy)]
struct Swp(u32);

impl Swp {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed_low`: bits 4..=7 (1001).
    const fn with_fixed_low(self, v: u8) -> Self {
        Self(put32(self.0, 4, 4, v as u32))
    }

    /// Sets `rt`: bits 12..=15.
    const fn with_rt(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `byte`: bit 22.
    const fn with_byte(self, v: bool) -> Self {
        Self(put32(self.0, 22, 1, v as u32))
    }

    /// Sets `fixed_hi`: bits 23..=27 (00010).
    const fn with_fixed_hi(self, v: u8) -> Self {
        Self(put32(self.0, 23, 5, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_fixed_low(0b1001).with_fixed_hi(0b00010)
    }
}

/// Preload data/instruction (PLD, PLDW, PLI)
/// 1111 01 I D U R 01 Rn 1111 offset12
#[derive(Clone, Copy)]
struct Preload(u32);

impl Preload {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `offset12`: bits 0..=11.
    const fn with_offset12(self, v: u16) -> Self {
        Self(put32(self.0, 0, 12, v as u32))
    }

    /// Sets `fixed_f`: bits 12..=15 (1111).
    const fn with_fixed_f(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `fixed_1`: bit 20 (1).
    const fn with_fixed_1(self, v: bool) -> Self {
        Self(put32(self.0, 20, 1, v as u32))
    }

    /// Sets `is_data`: bit 22 (1=data (PLD/PLDW), 0=instruction (PLI)).
    const fn with_is_data(self, v: bool) -> Self {
        Self(put32(self.0, 22, 1, v as u32))
    }

    /// Sets `add`: bit 23.
    const fn with_add(self, v: bool) -> Self {
        Self(put32(self.0, 23, 1, v as u32))
    }

    /// Sets `is_pld`: bit 24 (1 for PLD/PLDW, 0 for PLI ... combined with bit 22).
    const fn with_is_pld(self, v: bool) -> Self {
        Self(put32(self.0, 24, 1, v as u32))
    }

    /// Sets `fixed_hi`: bits 26..=31 (111101).
    const fn with_fixed_hi(self, v: u8) -> Self {
        Self(put32(self.0, 26, 6, v as u32))
    }

    fn pld() -> Self {
        Self::ZERO
            .with_fixed_f(0xF)
            .with_fixed_1(true)
            .with_is_data(true)
            .with_is_pld(true)
            .with_fixed_hi(0b111101)
    }

    fn pldw() -> Self {
        Self::ZERO
            .with_fixed_f(0xF)
            .with_fixed_1(true)
            .with_is_pld(true)
            .with_fixed_hi(0b111101)
    }

    fn pli() -> Self {
        Self::ZERO
            .with_fixed_f(0xF)
            .with_fixed_1(true)
            .with_is_pld(false)
            .with_is_data(true)
            .with_fixed_hi(0b111101)
    }
}

/// Saturation 16-bit (SSAT16, USAT16)
/// cond 0110 1x10 sat_imm Rd 1111 0011 Rn
#[derive(Clone, Copy)]
struct Sat16(u32);

impl Sat16 {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed_low`: bits 4..=7 (0011).
    const fn with_fixed_low(self, v: u8) -> Self {
        Self(put32(self.0, 4, 4, v as u32))
    }

    /// Sets `fixed_f`: bits 8..=11 (1111).
    const fn with_fixed_f(self, v: u8) -> Self {
        Self(put32(self.0, 8, 4, v as u32))
    }

    /// Sets `rd`: bits 12..=15.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `sat_imm`: bits 16..=19.
    const fn with_sat_imm(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `op`: bits 20..=27.
    const fn with_op(self, v: u8) -> Self {
        Self(put32(self.0, 20, 8, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn ssat16() -> Self {
        Self::ZERO
            .with_fixed_low(0b0011)
            .with_fixed_f(0xF)
            .with_op(0x6A) // 0110 1010
    }

    fn usat16() -> Self {
        Self::ZERO
            .with_fixed_low(0b0011)
            .with_fixed_f(0xF)
            .with_op(0x6E) // 0110 1110
    }
}

/// BFI / BFC / UBFX / SBFX bit field operations
/// cond 0111 1x0 msb Rd lsb 001 Rn  (BFI/BFC)
/// cond 0111 1x1 widthm1 Rd lsb 101 Rn  (UBFX/SBFX)
#[derive(Clone, Copy)]
struct BitField(u32);

impl BitField {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `op2`: bits 4..=6.
    const fn with_op2(self, v: u8) -> Self {
        Self(put32(self.0, 4, 3, v as u32))
    }

    /// Sets `lsb`: bits 7..=11.
    const fn with_lsb(self, v: u8) -> Self {
        Self(put32(self.0, 7, 5, v as u32))
    }

    /// Sets `rd`: bits 12..=15.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `msb_or_width`: bits 16..=20.
    const fn with_msb_or_width(self, v: u8) -> Self {
        Self(put32(self.0, 16, 5, v as u32))
    }

    /// Sets `op1`: bits 21..=27.
    const fn with_op1(self, v: u8) -> Self {
        Self(put32(self.0, 21, 7, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }
}

/// SSAT / USAT
/// cond 0110 1x1 sat_imm Rd shift_imm sh 01 Rn
#[derive(Clone, Copy)]
struct SatShift(u32);

impl SatShift {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rn`: bits 0..=3.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed4`: bit 4.
    const fn with_fixed4(self, v: bool) -> Self {
        Self(put32(self.0, 4, 1, v as u32))
    }

    /// Sets `sh`: bit 6.
    const fn with_sh(self, v: bool) -> Self {
        Self(put32(self.0, 6, 1, v as u32))
    }

    /// Sets `shift_imm`: bits 7..=11.
    const fn with_shift_imm(self, v: u8) -> Self {
        Self(put32(self.0, 7, 5, v as u32))
    }

    /// Sets `rd`: bits 12..=15.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `sat_imm`: bits 16..=20.
    const fn with_sat_imm(self, v: u8) -> Self {
        Self(put32(self.0, 16, 5, v as u32))
    }

    /// Sets `op`: bits 21..=27.
    const fn with_op(self, v: u8) -> Self {
        Self(put32(self.0, 21, 7, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn ssat() -> Self {
        Self::ZERO.with_fixed4(true).with_op(0x35) // 0110 101 -> bits 27:21
    }

    fn usat() -> Self {
        Self::ZERO.with_fixed4(true).with_op(0x37) // 0110 111 -> bits 27:21
    }
}

/// PKHBT / PKHTB
/// cond 0110 1000 Rn Rd shift_imm tb 01 Rm
#[derive(Clone, Copy)]
struct Pkh(u32);

impl Pkh {
    const ZERO: Self = Self(0);

    const fn raw_value(self) -> u32 {
        self.0
    }

    /// Sets `rm`: bits 0..=3.
    const fn with_rm(self, v: u8) -> Self {
        Self(put32(self.0, 0, 4, v as u32))
    }

    /// Sets `fixed4`: bit 4.
    const fn with_fixed4(self, v: bool) -> Self {
        Self(put32(self.0, 4, 1, v as u32))
    }

    /// Sets `tb`: bit 6.
    const fn with_tb(self, v: bool) -> Self {
        Self(put32(self.0, 6, 1, v as u32))
    }

    /// Sets `shift_imm`: bits 7..=11.
    const fn with_shift_imm(self, v: u8) -> Self {
        Self(put32(self.0, 7, 5, v as u32))
    }

    /// Sets `rd`: bits 12..=15.
    const fn with_rd(self, v: u8) -> Self {
        Self(put32(self.0, 12, 4, v as u32))
    }

    /// Sets `rn`: bits 16..=19.
    const fn with_rn(self, v: u8) -> Self {
        Self(put32(self.0, 16, 4, v as u32))
    }

    /// Sets `op`: bits 20..=27.
    const fn with_op(self, v: u8) -> Self {
        Self(put32(self.0, 20, 8, v as u32))
    }

    /// Sets `cond`: bits 28..=31.
    const fn with_cond(self, v: Condition) -> Self {
        Self(put32(self.0, 28, 4, v.bits() as u32))
    }

    fn new() -> Self {
        Self::ZERO.with_fixed4(true).with_op(0x68) // 0110 1000
    }
}

// ---------------------------------------------------------------------------
// Encoding entry point
// ---------------------------------------------------------------------------

pub fn encode_a32(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    use Mnemonic::*;
    match inst.mnemonic {
        Mov | Mvn | Add | Adc | Sub | Sbc | Rsb | Rsc | And | Orr | Eor | Bic | Cmp | Cmn | Tst
        | Teq => {
            // `#imm8, #rot` is encoded as written: encode with a placeholder
            // zero, then put the two fields in.
            if let Some(Operand::RotImm(value, rotation)) = inst.operands.last() {
                // `add rd, pc, #imm8, #rot` is ADR to LLVM, which encodes the
                // value canonically.
                if inst.mnemonic == Add
                    && !inst.set_flags
                    && matches!(inst.operands.get(1), Some(Operand::Reg(15)))
                {
                    let mut canonical = inst.clone();
                    let rotated = u32::from(*value).rotate_right(u32::from(*rotation));
                    *canonical.operands.last_mut().expect("an operand") =
                        Operand::Imm(i64::from(rotated));
                    return encode_data_proc(&canonical);
                }
                let mut placeholder = inst.clone();
                *placeholder.operands.last_mut().expect("an operand") = Operand::Imm(0);
                let EncodedInst::W32(word) = encode_data_proc(&placeholder)? else {
                    return Err(AsmError::new(inst.line, "internal error: not a word"));
                };
                let field = (u32::from(*rotation) / 2) << 8 | u32::from(*value);
                return Ok(emit32((word & !0xFFF) | field));
            }
            encode_data_proc(inst)
        }
        Movw | Movt => encode_movw_movt_a32(inst),
        Ldr | Ldrb => encode_ldr_a32(inst, offset, symbols, equs, local_labels, section),
        Str | Strb => encode_str_a32(inst),
        Ldrh | Ldrsh | Ldrsb => {
            encode_ldr_half_a32(inst, offset, symbols, equs, local_labels, section)
        }
        Strh => encode_strh_a32(inst),
        Ldrd => encode_ldrd_a32(inst),
        Strd => encode_strd_a32(inst),
        Ldm | Ldmia | Ldmfd | Ldmib | Ldmda | Ldmdb | Ldmea => encode_ldm_a32(inst),
        Stm | Stmia | Stmea | Stmib | Stmda | Stmdb | Stmfd => encode_stm_a32(inst),
        B | Bl => encode_branch_a32(inst, offset, symbols, equs, local_labels, section),
        Bx => encode_bx_a32(inst),
        Blx => encode_blx_a32(inst, offset, symbols, equs, local_labels, section),
        Push => encode_push_a32(inst),
        Pop => encode_pop_a32(inst),
        Mul => encode_mul_a32(inst),
        Mla => encode_mla_a32(inst),
        Mls => encode_mls_a32(inst),
        Smull | Umull | Smlal | Umlal => encode_long_mul_a32(inst),
        Umaal => encode_umaal_a32(inst),
        Sdiv | Udiv => encode_div_a32(inst),
        Clz => encode_clz_a32(inst),
        Rbit => encode_rbit_a32(inst),
        Bfi => encode_bfi_a32(inst),
        Bfc => encode_bfc_a32(inst),
        Ubfx | Sbfx => encode_bfx_a32(inst),
        Sxth | Sxtb | Uxth | Uxtb | Sxtb16 | Uxtb16 => encode_extend_a32(inst),
        Sxtah | Sxtab | Uxtah | Uxtab | Sxtab16 | Uxtab16 => encode_extend_add_a32(inst),
        Adr => encode_adr_a32(inst, offset, symbols, equs, local_labels, section),
        Rev | Rev16 | Revsh => encode_rev_a32(inst),
        Ldrex => encode_ldrex_a32(inst),
        Strex => encode_strex_a32(inst),
        Ldrexb | Ldrexh | Ldrexd => encode_ldrex_bhd_a32(inst),
        Strexb | Strexh | Strexd => encode_strex_bhd_a32(inst),
        Clrex => Ok(emit32(0xF57FF01F)),
        Mrs => encode_mrs_a32(inst),
        Msr => encode_msr_a32(inst),
        Ssat => encode_ssat_a32(inst),
        Usat => encode_usat_a32(inst),
        Ssat16 => encode_ssat16_a32(inst),
        Usat16 => encode_usat16_a32(inst),
        Qadd | Qdadd | Qsub | Qdsub => encode_sat_arith_a32(inst),
        Pkhbt | Pkhtb => encode_pkh_a32(inst),
        Sel => encode_sel_a32(inst),
        Smulbb | Smulbt | Smultb | Smultt => encode_smulxy_a32(inst),
        Smulwb | Smulwt => encode_smulwy_a32(inst),
        Smlabb | Smlabt | Smlatb | Smlatt => encode_smlaxy_a32(inst),
        Smlawb | Smlawt => encode_smlawy_a32(inst),
        Smlalbb | Smlalbt | Smlaltb | Smlaltt => encode_smlalxy_a32(inst),
        Smmul | Smmulr | Smmla | Smmlar | Smmls | Smmlsr => encode_smmul_a32(inst),
        Smuad | Smuadx | Smusd | Smusdx | Smlad | Smladx | Smlsd | Smlsdx => encode_smuad_a32(inst),
        Smlald | Smlaldx | Smlsld | Smlsldx => encode_smlald_a32(inst),
        Usad8 | Usada8 => encode_usad8_a32(inst),
        Sadd16 | Sadd8 | Ssub16 | Ssub8 | Uadd16 | Uadd8 | Usub16 | Usub8 | Qadd16 | Qadd8
        | Qsub16 | Qsub8 | Shadd16 | Shadd8 | Shsub16 | Shsub8 | Uhadd16 | Uhadd8 | Uhsub16
        | Uhsub8 | Uqadd16 | Uqadd8 | Uqsub16 | Uqsub8 | Sasx | Ssax | Uasx | Usax | Qasx
        | Qsax | Shasx | Shsax | Uhasx | Uhsax | Uqasx | Uqsax => encode_parallel_a32(inst),
        Nop => {
            // NOP hint: cond 0011 0010 0000 1111 0000 0000 0000 0000
            // opcode=1001 (TEQ), S=0, Rn=0, Rd=15
            let enc = DpImm::new()
                .with_cond(cond_val(inst))
                .with_opcode(dp_opcode(Mnemonic::Teq))
                .with_rn(0)
                .with_rd(0xF);
            Ok(emit32(enc.raw_value()))
        }
        Svc => encode_svc_a32(inst),
        Lsl | Lsr | Asr | Ror | Rrx => encode_shift_a32(inst),
        Bkpt => encode_bkpt_a32(inst),
        Neg => {
            // NEG Rd, Rm is RSB Rd, Rm, #0
            let line = inst.line;
            match inst.operands.as_slice() {
                [Operand::Reg(rd), Operand::Reg(rm)] => {
                    let enc = DpImm::new()
                        .with_cond(cond_val(inst))
                        .with_opcode(dp_opcode(Mnemonic::Rsb))
                        .with_s(inst.set_flags)
                        .with_rn(*rm)
                        .with_rd(*rd);
                    Ok(emit32(enc.raw_value()))
                }
                _ => Err(AsmError::new(line, "NEG: need Rd, Rm")),
            }
        }
        Ldrt => encode_ldr_unpriv_a32(inst, true, false),
        Strt => encode_ldr_unpriv_a32(inst, false, false),
        Ldrbt => encode_ldr_unpriv_a32(inst, true, true),
        Strbt => encode_ldr_unpriv_a32(inst, false, true),
        Ldrht => encode_ldrh_unpriv_a32(inst, false, true),
        Strht => encode_ldrh_unpriv_a32(inst, false, true),
        Ldrsbt => encode_ldrh_unpriv_a32(inst, true, false),
        Ldrsht => encode_ldrh_unpriv_a32(inst, true, true),
        Pld => encode_pld_a32(inst),
        Pldw => encode_pldw_a32(inst),
        Pli => encode_pli_a32(inst),
        Swp | Swpb => encode_swp_a32(inst),
        m if super::system::is_system(m) && m != Setend => super::system::encode(inst, Isa::A32),
        Setend => encode_setend_a32(inst),
        Dbg => encode_dbg_a32(inst),
        Dmb => encode_barrier_a32(inst, 0xF57FF050),
        Dsb => encode_barrier_a32(inst, 0xF57FF040),
        Isb => encode_barrier_a32(inst, 0xF57FF060),
        Wfi => Ok(emit32(0x0320_F003 | (cond_bits(inst) << 28))),
        Hint => match inst.operands.as_slice() {
            [Operand::Imm(n)] if (0..=239).contains(n) => {
                Ok(emit32(0x0320_F000 | *n as u32 | (cond_bits(inst) << 28)))
            }
            _ => Err(AsmError::new(
                inst.line,
                "HINT: the immediate must be 0..239",
            )),
        },
        Trap => Ok(emit32(0xE7FF_DEFE)),
        Wfe => Ok(emit32(0x0320_F002 | (cond_bits(inst) << 28))),
        Sev => Ok(emit32(0x0320_F004 | (cond_bits(inst) << 28))),
        Yield => Ok(emit32(0x0320_F001 | (cond_bits(inst) << 28))),
        Udf => match inst.operands.as_slice() {
            [Operand::Imm(imm)] if (0..=0xFFFF).contains(imm) && inst.condition.is_none() => {
                let imm = *imm as u32;
                Ok(emit32(0xE7F0_00F0 | ((imm >> 4) << 8) | (imm & 0xF)))
            }
            _ => Err(AsmError::new(
                inst.line,
                "UDF: immediate must be 0..65535 and the instruction unconditional",
            )),
        },
        _ => Err(AsmError::new(
            inst.line,
            format!("{} is not supported in ARM state", inst.mnemonic.name()),
        )),
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn emit32(val: u32) -> EncodedInst {
    EncodedInst::W32(val)
}

fn cond_val(inst: &Instruction) -> Condition {
    inst.condition.unwrap_or(Condition::Al)
}

fn cond_bits(inst: &Instruction) -> u32 {
    cond_val(inst).bits() as u32
}

fn dp_opcode(m: Mnemonic) -> u8 {
    match m {
        Mnemonic::And => 0b0000,
        Mnemonic::Eor => 0b0001,
        Mnemonic::Sub => 0b0010,
        Mnemonic::Rsb => 0b0011,
        Mnemonic::Add => 0b0100,
        Mnemonic::Adc => 0b0101,
        Mnemonic::Sbc => 0b0110,
        Mnemonic::Rsc => 0b0111,
        Mnemonic::Tst => 0b1000,
        Mnemonic::Teq => 0b1001,
        Mnemonic::Cmp => 0b1010,
        Mnemonic::Cmn => 0b1011,
        Mnemonic::Orr => 0b1100,
        Mnemonic::Mov => 0b1101,
        Mnemonic::Bic => 0b1110,
        Mnemonic::Mvn => 0b1111,
        _ => panic!("not a data processing mnemonic"),
    }
}

/// Encode a 32-bit immediate as (imm8, rotate) or return None if not representable.
pub(super) fn encode_imm12(value: u32) -> Option<(u8, u8)> {
    for rot in 0..16u8 {
        let shift = (rot as u32) * 2;
        let candidate = value.rotate_left(shift);
        if candidate <= 255 {
            return Some((candidate as u8, rot));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Data processing
// ---------------------------------------------------------------------------

fn encode_data_proc(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let opcode = dp_opcode(inst.mnemonic);
    let s = inst.set_flags || inst.mnemonic.implicit_s();

    // Determine Rd, Rn, Operand2 based on mnemonic type
    let is_test = inst.mnemonic.implicit_s(); // CMP/CMN/TST/TEQ: no Rd
    let is_move = !inst.mnemonic.uses_rn(); // MOV/MVN: no Rn

    match inst.operands.as_slice() {
        // MOV/MVN Rd, #imm
        [Operand::Reg(rd), Operand::Imm(imm)] if is_move => {
            let (imm8, rot) = encode_imm12(*imm as u32)
                .ok_or_else(|| AsmError::new(line, format!("immediate {imm} not representable")))?;
            let enc = DpImm::new()
                .with_cond(cond_val(inst))
                .with_opcode(opcode)
                .with_s(s)
                .with_rn(0)
                .with_rd(*rd)
                .with_rotate(rot)
                .with_imm8(imm8);
            Ok(emit32(enc.raw_value()))
        }
        // MOV/MVN Rd, Rm [, shift]
        [Operand::Reg(rd), Operand::Reg(rm)] if is_move => {
            let enc = DpReg::new()
                .with_cond(cond_val(inst))
                .with_opcode(opcode)
                .with_s(s)
                .with_rn(0)
                .with_rd(*rd)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        [Operand::Reg(rd), Operand::Shifted(rm, st, amount)] if is_move => match amount.as_ref() {
            Operand::Imm(n) => {
                let enc = DpReg::new()
                    .with_cond(cond_val(inst))
                    .with_opcode(opcode)
                    .with_s(s)
                    .with_rn(0)
                    .with_rd(*rd)
                    .with_rm(*rm)
                    .with_shift_type(st.encoding() as u8)
                    .with_shift_imm((*n as u8) & 0x1F);
                Ok(emit32(enc.raw_value()))
            }
            Operand::Reg(rs) => {
                let enc = DpRegShift::new()
                    .with_cond(cond_val(inst))
                    .with_opcode(opcode)
                    .with_s(s)
                    .with_rn(0)
                    .with_rd(*rd)
                    .with_rs(*rs)
                    .with_shift_type(st.encoding() as u8)
                    .with_rm(*rm);
                Ok(emit32(enc.raw_value()))
            }
            _ => Err(AsmError::new(
                line,
                "expected immediate or register shift amount",
            )),
        },
        // CMP/CMN/TST/TEQ Rn, #imm
        [Operand::Reg(rn), Operand::Imm(imm)] if is_test => {
            let (imm8, rot) = encode_imm12(*imm as u32)
                .ok_or_else(|| AsmError::new(line, format!("immediate {imm} not representable")))?;
            let enc = DpImm::new()
                .with_cond(cond_val(inst))
                .with_opcode(opcode)
                .with_s(true)
                .with_rn(*rn)
                .with_rd(0)
                .with_rotate(rot)
                .with_imm8(imm8);
            Ok(emit32(enc.raw_value()))
        }
        // CMP/CMN/TST/TEQ Rn, Rm
        [Operand::Reg(rn), Operand::Reg(rm)] if is_test => {
            let enc = DpReg::new()
                .with_cond(cond_val(inst))
                .with_opcode(opcode)
                .with_s(true)
                .with_rn(*rn)
                .with_rd(0)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        // CMP/CMN/TST/TEQ Rn, Rm, shift
        [Operand::Reg(rn), Operand::Shifted(rm, st, amount)] if is_test => match amount.as_ref() {
            Operand::Imm(n) => {
                let enc = DpReg::new()
                    .with_cond(cond_val(inst))
                    .with_opcode(opcode)
                    .with_s(true)
                    .with_rn(*rn)
                    .with_rd(0)
                    .with_rm(*rm)
                    .with_shift_type(st.encoding() as u8)
                    .with_shift_imm((*n as u8) & 0x1F);
                Ok(emit32(enc.raw_value()))
            }
            Operand::Reg(rs) => {
                let enc = DpRegShift::new()
                    .with_cond(cond_val(inst))
                    .with_opcode(opcode)
                    .with_s(true)
                    .with_rn(*rn)
                    .with_rs(*rs)
                    .with_shift_type(st.encoding() as u8)
                    .with_rm(*rm);
                Ok(emit32(enc.raw_value()))
            }
            _ => Err(AsmError::new(line, "expected imm or reg shift")),
        },
        // Normal: ADD/SUB/etc Rd, Rn, #imm
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Imm(imm)] => {
            let (imm8, rot) = encode_imm12(*imm as u32)
                .ok_or_else(|| AsmError::new(line, format!("immediate {imm} not representable")))?;
            let enc = DpImm::new()
                .with_cond(cond_val(inst))
                .with_opcode(opcode)
                .with_s(s)
                .with_rn(*rn)
                .with_rd(*rd)
                .with_rotate(rot)
                .with_imm8(imm8);
            Ok(emit32(enc.raw_value()))
        }
        // Normal: ADD/SUB/etc Rd, Rn, Rm
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let enc = DpReg::new()
                .with_cond(cond_val(inst))
                .with_opcode(opcode)
                .with_s(s)
                .with_rn(*rn)
                .with_rd(*rd)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        // Normal: ADD/SUB/etc Rd, Rn, Rm, shift #amount
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Shifted(rm, st, amount),
        ] => match amount.as_ref() {
            Operand::Imm(n) => {
                let enc = DpReg::new()
                    .with_cond(cond_val(inst))
                    .with_opcode(opcode)
                    .with_s(s)
                    .with_rn(*rn)
                    .with_rd(*rd)
                    .with_rm(*rm)
                    .with_shift_type(st.encoding() as u8)
                    .with_shift_imm((*n as u8) & 0x1F);
                Ok(emit32(enc.raw_value()))
            }
            Operand::Reg(rs) => {
                let enc = DpRegShift::new()
                    .with_cond(cond_val(inst))
                    .with_opcode(opcode)
                    .with_s(s)
                    .with_rn(*rn)
                    .with_rd(*rd)
                    .with_rs(*rs)
                    .with_shift_type(st.encoding() as u8)
                    .with_rm(*rm);
                Ok(emit32(enc.raw_value()))
            }
            _ => Err(AsmError::new(
                line,
                "expected immediate or register shift amount",
            )),
        },
        // Two-operand form: ADD Rd, #imm (Rd is both dest and source)
        [Operand::Reg(rd), Operand::Imm(imm)] if !is_test && !is_move => {
            let (imm8, rot) = encode_imm12(*imm as u32)
                .ok_or_else(|| AsmError::new(line, format!("immediate {imm} not representable")))?;
            let enc = DpImm::new()
                .with_cond(cond_val(inst))
                .with_opcode(opcode)
                .with_s(s)
                .with_rn(*rd)
                .with_rd(*rd)
                .with_rotate(rot)
                .with_imm8(imm8);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            format!("invalid operands for {}", inst.mnemonic.name()),
        )),
    }
}

// ---------------------------------------------------------------------------
// Load/Store
// ---------------------------------------------------------------------------

fn encode_ldr_a32(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let byte = inst.mnemonic == Mnemonic::Ldrb;

    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let (add, abs_imm) = split_offset(*imm);
            if abs_imm > 4095 {
                return Err(AsmError::new(line, "LDR: offset out of range (max 4095)"));
            }
            // bits 26-27: 01 = 0x0400_0000
            let enc = LdrStrImm::new()
                .with_cond(cond_val(inst))
                .with_load(true)
                .with_byte(byte)
                .with_add(add)
                .with_pre(*pre_index)
                .with_writeback(*pre_index && *writeback) // W=1 only for pre-index writeback
                .with_rn(*base)
                .with_rt(*rt)
                .with_offset12(abs_imm as u16);
            Ok(emit32(enc.raw_value()))
        }
        // LDR Rt, [Rn, Rm] / [Rn, -Rm] / [Rn], Rm
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let enc = LdrStrReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_byte(byte)
                .with_writeback(*pre_index && *writeback)
                .with_load(true)
                .with_rn(*base)
                .with_rt(*rt)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        // LDR Rt, [Rn, Rm, shift #amt] / [Rn, -Rm, shift #amt]
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::RegShift(rm, st, amt, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let enc = LdrStrReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_byte(byte)
                .with_writeback(*pre_index && *writeback)
                .with_load(true)
                .with_rn(*base)
                .with_rt(*rt)
                .with_shift_imm(*amt & 0x1F)
                .with_shift_type(st.encoding() as u8)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        // LDR Rt, label (PC-relative)
        [Operand::Reg(rt), Operand::Expr(expr)] => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(8); // ARM PC = current + 8
            let disp = target.wrapping_sub(pc) as i32;
            let (add, abs_disp) = if disp >= 0 {
                (true, disp as u32)
            } else {
                (false, disp.unsigned_abs())
            };
            if abs_disp > 4095 {
                return Err(AsmError::new(line, "LDR PC-relative: offset out of range"));
            }
            let enc = LdrStrImm::new()
                .with_cond(cond_val(inst))
                .with_load(true)
                .with_byte(byte)
                .with_add(add)
                .with_pre(true)
                .with_rn(15) // PC
                .with_rt(*rt)
                .with_offset12(abs_disp as u16);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for LDR")),
    }
}

fn encode_str_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let byte = inst.mnemonic == Mnemonic::Strb;

    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let (add, abs_imm) = split_offset(*imm);
            if abs_imm > 4095 {
                return Err(AsmError::new(line, "STR: offset out of range (max 4095)"));
            }
            let enc = LdrStrImm::new()
                .with_cond(cond_val(inst))
                .with_load(false)
                .with_byte(byte)
                .with_add(add)
                .with_pre(*pre_index)
                .with_writeback(*pre_index && *writeback)
                .with_rn(*base)
                .with_rt(*rt)
                .with_offset12(abs_imm as u16);
            Ok(emit32(enc.raw_value()))
        }
        // STR Rt, [Rn, Rm] / [Rn, -Rm] / [Rn], Rm
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let enc = LdrStrReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_byte(byte)
                .with_writeback(*pre_index && *writeback)
                .with_load(false)
                .with_rn(*base)
                .with_rt(*rt)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        // STR Rt, [Rn, Rm, shift #amt] / [Rn, -Rm, shift #amt]
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::RegShift(rm, st, amt, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let enc = LdrStrReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_byte(byte)
                .with_writeback(*pre_index && *writeback)
                .with_load(false)
                .with_rn(*base)
                .with_rt(*rt)
                .with_shift_imm(*amt & 0x1F)
                .with_shift_type(st.encoding() as u8)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for STR")),
    }
}

// ---------------------------------------------------------------------------
// Branch
// ---------------------------------------------------------------------------

fn encode_branch_a32(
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
        _ => return Err(AsmError::new(line, "B/BL requires a label")),
    };

    let target = resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
    let pc = offset.wrapping_add(8); // ARM PC = current + 8
    let disp = target.wrapping_sub(pc) as i32;

    if disp % 4 != 0 {
        return Err(AsmError::new(line, "branch target not word-aligned"));
    }

    let imm = disp >> 2;
    if !(-(1 << 23)..(1 << 23)).contains(&imm) {
        return Err(AsmError::new(line, "branch target out of range"));
    }

    let link = inst.mnemonic == Mnemonic::Bl;
    let enc = Branch::new()
        .with_cond(cond_val(inst))
        .with_link(link)
        .with_offset(imm as u32 & 0x00FF_FFFF);
    Ok(emit32(enc.raw_value()))
}

// ---------------------------------------------------------------------------
// BX
// ---------------------------------------------------------------------------

fn encode_bx_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            let enc: u32 = (c << 28) | 0x012F_FF10 | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "BX requires one register")),
    }
}

// ---------------------------------------------------------------------------
// PUSH/POP (STM/LDM aliases)
// ---------------------------------------------------------------------------

fn encode_push_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::RegList(mask)] => {
            if mask.count_ones() == 1 {
                // Single register: PUSH {Rt} = STR Rt, [SP, #-4]!
                let rt = mask.trailing_zeros() as u8;
                let enc = LdrStrImm::new()
                    .with_cond(cond_val(inst))
                    .with_pre(true)
                    .with_writeback(true)
                    .with_rn(13)
                    .with_rt(rt)
                    .with_offset12(4);
                Ok(emit32(enc.raw_value()))
            } else {
                // Multiple registers: PUSH = STMDB SP!, {reglist}
                let enc = LdmStm::new()
                    .with_cond(cond_val(inst))
                    .with_pre(true)
                    .with_writeback(true)
                    .with_rn(13)
                    .with_reglist(*mask);
                Ok(emit32(enc.raw_value()))
            }
        }
        _ => Err(AsmError::new(line, "PUSH requires register list")),
    }
}

fn encode_pop_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::RegList(mask)] => {
            if mask.count_ones() == 1 {
                // Single register: POP {Rt} = LDR Rt, [SP], #4
                let rt = mask.trailing_zeros() as u8;
                let enc = LdrStrImm::new()
                    .with_cond(cond_val(inst))
                    .with_add(true)
                    .with_load(true)
                    .with_rn(13)
                    .with_rt(rt)
                    .with_offset12(4);
                Ok(emit32(enc.raw_value()))
            } else {
                // Multiple registers: POP = LDMIA SP!, {reglist}
                let enc = LdmStm::new()
                    .with_cond(cond_val(inst))
                    .with_add(true)
                    .with_writeback(true)
                    .with_load(true)
                    .with_rn(13)
                    .with_reglist(*mask);
                Ok(emit32(enc.raw_value()))
            }
        }
        _ => Err(AsmError::new(line, "POP requires register list")),
    }
}

// ---------------------------------------------------------------------------
// MUL
// ---------------------------------------------------------------------------

fn encode_mul_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // MUL Rd, Rm is MUL Rd, Rd, Rm.
    let operands = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => {
            vec![Operand::Reg(*rd), Operand::Reg(*rd), Operand::Reg(*rm)]
        }
        operands => operands.to_vec(),
    };
    match operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm), Operand::Reg(rs)] => {
            // MUL: op=0000000, rdhi=Rd, rdlo=0, rm=Rs, rn=Rm
            let enc = MulLong::new()
                .with_cond(cond_val(inst))
                .with_s(inst.set_flags)
                .with_rdhi(*rd)
                .with_rm(*rs)
                .with_rn(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "MUL requires three registers")),
    }
}

// ---------------------------------------------------------------------------
// SVC
// ---------------------------------------------------------------------------

fn encode_svc_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Imm(imm)] => {
            let c = cond_bits(inst);
            let val = u32::try_from(*imm)
                .ok()
                .filter(|val| *val <= 0x00FF_FFFF)
                .ok_or_else(|| AsmError::new(line, "SVC: immediate must be 0..0xffffff"))?;
            let enc: u32 = (c << 28) | 0x0F00_0000 | val;
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "SVC requires immediate")),
    }
}

// ---------------------------------------------------------------------------
// Shifts (LSL/LSR/ASR/ROR Rd, Rm, #imm / Rm, Rs)
// ---------------------------------------------------------------------------

fn encode_shift_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;

    // RRX Rd, Rm -> MOV Rd, Rm, ROR #0
    if inst.mnemonic == Mnemonic::Rrx {
        return match inst.operands.as_slice() {
            [Operand::Reg(rd), Operand::Reg(rm)] => {
                let enc = DpReg::new()
                    .with_cond(cond_val(inst))
                    .with_opcode(dp_opcode(Mnemonic::Mov))
                    .with_s(inst.set_flags)
                    .with_rn(0)
                    .with_rd(*rd)
                    .with_rm(*rm)
                    .with_shift_type(ShiftType::Ror.encoding() as u8)
                    .with_shift_imm(0);
                Ok(emit32(enc.raw_value()))
            }
            _ => Err(AsmError::new(line, "RRX: need Rd, Rm")),
        };
    }

    let shift_type = match inst.mnemonic {
        Mnemonic::Lsl => ShiftType::Lsl,
        Mnemonic::Lsr => ShiftType::Lsr,
        Mnemonic::Asr => ShiftType::Asr,
        Mnemonic::Ror => ShiftType::Ror,
        _ => unreachable!(),
    };

    match inst.operands.as_slice() {
        // LSL Rd, Rm, #imm -> MOV Rd, Rm, LSL #imm
        [Operand::Reg(rd), Operand::Reg(rm), Operand::Imm(amount)] => {
            let s = inst.set_flags;
            // ARM encodes LSR #32 and ASR #32 as imm5=0 (special case)
            let imm5 = (*amount as u8) & 0x1F;
            let enc = DpReg::new()
                .with_cond(cond_val(inst))
                .with_opcode(dp_opcode(Mnemonic::Mov))
                .with_s(s)
                .with_rn(0)
                .with_rd(*rd)
                .with_rm(*rm)
                .with_shift_type(shift_type.encoding() as u8)
                .with_shift_imm(imm5);
            Ok(emit32(enc.raw_value()))
        }
        // LSL Rd, Rm, Rs -> MOV Rd, Rm, LSL Rs  (register shift)
        [Operand::Reg(rd), Operand::Reg(rm), Operand::Reg(rs)] => {
            let s = inst.set_flags;
            let enc = DpRegShift::new()
                .with_cond(cond_val(inst))
                .with_opcode(dp_opcode(Mnemonic::Mov))
                .with_s(s)
                .with_rn(0)
                .with_rd(*rd)
                .with_rs(*rs)
                .with_shift_type(shift_type.encoding() as u8)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for shift")),
    }
}

// ---------------------------------------------------------------------------
// MOVW / MOVT (16-bit immediate)
// ---------------------------------------------------------------------------

fn encode_movw_movt_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, imm16) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(imm)] if (0..=0xFFFF).contains(imm) => (*rd, *imm as u32),
        [Operand::Reg(_), Operand::Imm(_)] => {
            return Err(AsmError::new(line, "MOVW/MOVT: immediate out of range"));
        }
        _ => return Err(AsmError::new(line, "MOVW/MOVT: need Rd, #imm16")),
    };
    if imm16 > 0xFFFF {
        return Err(AsmError::new(line, "MOVW/MOVT: immediate out of range"));
    }
    let c = cond_bits(inst);
    let top = if inst.mnemonic == Mnemonic::Movt {
        1u32 << 22
    } else {
        0
    };
    // cond 0011 0x00 imm4 Rd imm12
    let imm4 = (imm16 >> 12) & 0xF;
    let imm12 = imm16 & 0xFFF;
    let enc: u32 = (c << 28) | 0x0300_0000 | top | (imm4 << 16) | ((rd as u32) << 12) | imm12;
    Ok(emit32(enc))
}

// ---------------------------------------------------------------------------
// Halfword / signed load/store
// ---------------------------------------------------------------------------

fn encode_ldr_half_a32(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (s_bit, h_bit) = match inst.mnemonic {
        Mnemonic::Ldrh => (false, true),
        Mnemonic::Ldrsh => (true, true),
        Mnemonic::Ldrsb => (true, false),
        _ => unreachable!(),
    };

    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let (add, abs) = split_offset(*imm);
            if abs > 255 {
                return Err(AsmError::new(
                    line,
                    "halfword offset out of range (max 255)",
                ));
            }
            let enc = HalfWordImm::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(add)
                .with_writeback(*pre_index && *writeback)
                .with_load(true)
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(s_bit)
                .with_h(h_bit)
                .with_imm4h((abs >> 4) as u8)
                .with_imm4l((abs & 0xF) as u8);
            Ok(emit32(enc.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let enc = HalfWordReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_writeback(*pre_index && *writeback)
                .with_load(true)
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(s_bit)
                .with_h(h_bit)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        [Operand::Reg(rt), Operand::Expr(expr)] => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(8);
            let disp = target.wrapping_sub(pc) as i32;
            let (add, abs) = if disp >= 0 {
                (true, disp as u32)
            } else {
                (false, disp.unsigned_abs())
            };
            if abs > 255 {
                return Err(AsmError::new(
                    line,
                    "halfword PC-relative offset out of range",
                ));
            }
            let enc = HalfWordImm::new()
                .with_cond(cond_val(inst))
                .with_pre(true)
                .with_add(add)
                .with_load(true)
                .with_rn(15) // PC
                .with_rt(*rt)
                .with_s(s_bit)
                .with_h(h_bit)
                .with_imm4h((abs >> 4) as u8)
                .with_imm4l((abs & 0xF) as u8);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for halfword load")),
    }
}

fn encode_strh_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let (add, abs) = split_offset(*imm);
            if abs > 255 {
                return Err(AsmError::new(line, "STRH offset out of range"));
            }
            let enc = HalfWordImm::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(add)
                .with_writeback(*pre_index && *writeback)
                .with_load(false)
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(false)
                .with_h(true)
                .with_imm4h((abs >> 4) as u8)
                .with_imm4l((abs & 0xF) as u8);
            Ok(emit32(enc.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_writeback_base(line, &[*rt], *base, *pre_index, *writeback)?;
            let enc = HalfWordReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_writeback(*pre_index && *writeback)
                .with_load(false)
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(false)
                .with_h(true)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "invalid operands for STRH")),
    }
}

// ---------------------------------------------------------------------------
// LDRD / STRD
// ---------------------------------------------------------------------------

fn encode_ldrd_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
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
            check_dual_registers(line, *rt, *rt2)?;
            check_writeback_base(line, &[*rt, *rt2], *base, *pre_index, *writeback)?;
            let (add, abs) = split_offset(*imm);
            if abs > 255 {
                return Err(AsmError::new(line, "LDRD offset out of range"));
            }
            // LDRD: S=1 H=0 (0xD0 = 1101_0000)
            let enc = HalfWordImm::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(add)
                .with_writeback(*pre_index && *writeback)
                .with_load(false) // LDRD uses L=0 in misc encoding
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(true)
                .with_h(false)
                .with_imm4h((abs >> 4) as u8)
                .with_imm4l((abs & 0xF) as u8);
            Ok(emit32(enc.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Reg(rt2),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_dual_registers(line, *rt, *rt2)?;
            check_writeback_base(line, &[*rt, *rt2], *base, *pre_index, *writeback)?;
            let enc = HalfWordReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_writeback(*pre_index && *writeback)
                .with_load(false)
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(true)
                .with_h(false)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "LDRD: need Rt, Rt2, [Rn, #imm]")),
    }
}

fn encode_strd_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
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
            check_dual_registers(line, *rt, *rt2)?;
            check_writeback_base(line, &[*rt, *rt2], *base, *pre_index, *writeback)?;
            let (add, abs) = split_offset(*imm);
            if abs > 255 {
                return Err(AsmError::new(line, "STRD offset out of range"));
            }
            // STRD: S=1 H=1 (0xF0 = 1111_0000)
            let enc = HalfWordImm::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(add)
                .with_writeback(*pre_index && *writeback)
                .with_load(false)
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(true)
                .with_h(true)
                .with_imm4h((abs >> 4) as u8)
                .with_imm4l((abs & 0xF) as u8);
            Ok(emit32(enc.raw_value()))
        }
        [
            Operand::Reg(rt),
            Operand::Reg(rt2),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, sub),
                pre_index,
                writeback,
            },
        ] => {
            check_dual_registers(line, *rt, *rt2)?;
            check_writeback_base(line, &[*rt, *rt2], *base, *pre_index, *writeback)?;
            let enc = HalfWordReg::new()
                .with_cond(cond_val(inst))
                .with_pre(*pre_index)
                .with_add(!*sub)
                .with_writeback(*pre_index && *writeback)
                .with_load(false)
                .with_rn(*base)
                .with_rt(*rt)
                .with_s(true)
                .with_h(true)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "STRD: need Rt, Rt2, [Rn, #imm]")),
    }
}

// ---------------------------------------------------------------------------
// LDM / STM
// ---------------------------------------------------------------------------

fn encode_ldm_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rn, mask) = match inst.operands.as_slice() {
        [Operand::Reg(rn), Operand::RegList(mask)] => (*rn, *mask),
        _ => return Err(AsmError::new(line, "LDM: need Rn, {reglist}")),
    };
    // IA(FD): P=0 U=1, IB(ED): P=1 U=1, DA(FA): P=0 U=0, DB(EA): P=1 U=0
    let (pre, add) = match inst.mnemonic {
        Mnemonic::Ldm | Mnemonic::Ldmia | Mnemonic::Ldmfd => (false, true),
        Mnemonic::Ldmib => (true, true),
        Mnemonic::Ldmda => (false, false),
        Mnemonic::Ldmdb | Mnemonic::Ldmea => (true, false),
        _ => unreachable!(),
    };
    // `^` (the parser's `set_flags`): the user-mode registers, or the
    // exception return when PC is loaded; it writes back only with PC.
    if inst.set_flags && inst.writeback && mask & (1 << 15) == 0 {
        return Err(AsmError::new(
            line,
            "LDM: `^` with writeback needs PC in the register list",
        ));
    }
    let enc = LdmStm::new()
        .with_cond(cond_val(inst))
        .with_pre(pre)
        .with_add(add)
        .with_writeback(inst.writeback)
        .with_load(true)
        .with_rn(rn)
        .with_reglist(mask);
    Ok(emit32(enc.raw_value() | (u32::from(inst.set_flags) << 22)))
}

fn encode_stm_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rn, mask) = match inst.operands.as_slice() {
        [Operand::Reg(rn), Operand::RegList(mask)] => (*rn, *mask),
        _ => return Err(AsmError::new(line, "STM: need Rn, {reglist}")),
    };
    let (pre, add) = match inst.mnemonic {
        Mnemonic::Stm | Mnemonic::Stmia | Mnemonic::Stmea => (false, true),
        Mnemonic::Stmib => (true, true),
        Mnemonic::Stmda => (false, false),
        Mnemonic::Stmdb | Mnemonic::Stmfd => (true, false),
        _ => unreachable!(),
    };
    if inst.set_flags && inst.writeback {
        return Err(AsmError::new(line, "STM: `^` cannot write back"));
    }
    let enc = LdmStm::new()
        .with_cond(cond_val(inst))
        .with_pre(pre)
        .with_add(add)
        .with_writeback(inst.writeback)
        .with_load(false)
        .with_rn(rn)
        .with_reglist(mask);
    Ok(emit32(enc.raw_value() | (u32::from(inst.set_flags) << 22)))
}

// ---------------------------------------------------------------------------
// BLX (register)
// ---------------------------------------------------------------------------

fn encode_blx_a32(
    inst: &Instruction,
    offset: u32,
    symbols: &HashMap<String, (usize, u32)>,
    equs: &Equs,
    local_labels: &HashMap<u32, Vec<(usize, u32)>>,
    section: usize,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            let enc: u32 = (c << 28) | 0x012F_FF30 | (*rm as u32);
            Ok(emit32(enc))
        }
        // BLX label (unconditional, switches to Thumb)
        // 1111 101 H imm24
        [Operand::Expr(expr)] => {
            let target =
                resolve_expr_u32(expr, symbols, equs, local_labels, section, offset, line)?;
            let pc = offset.wrapping_add(8);
            let disp = target.wrapping_sub(pc) as i32;
            if disp % 2 != 0 {
                return Err(AsmError::new(line, "BLX target not halfword-aligned"));
            }
            if !(-(1 << 27)..(1 << 27)).contains(&disp) {
                return Err(AsmError::new(line, "BLX target out of range"));
            }
            // H bit is bit 1 of the displacement (half-word alignment for Thumb target)
            let h = ((disp >> 1) & 1) as u32;
            let imm24 = ((disp >> 2) & 0x00FF_FFFF) as u32;
            let enc: u32 = 0xFA00_0000 | (h << 24) | imm24;
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "BLX requires register or label")),
    }
}

// ---------------------------------------------------------------------------
// MLA, MLS
// ---------------------------------------------------------------------------

fn encode_mla_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            // MLA: op=0000001
            let enc = MulLong::new()
                .with_cond(cond_val(inst))
                .with_op(0b0000001)
                .with_s(inst.set_flags)
                .with_rdhi(*rd)
                .with_rdlo(*ra)
                .with_rm(*rm)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "MLA: need Rd, Rn, Rm, Ra")),
    }
}

fn encode_mls_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            // MLS: op=0000011
            let enc = MulLong::new()
                .with_cond(cond_val(inst))
                .with_op(0b0000011)
                .with_rdhi(*rd)
                .with_rdlo(*ra)
                .with_rm(*rm)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "MLS: need Rd, Rn, Rm, Ra")),
    }
}

// ---------------------------------------------------------------------------
// Long multiply: SMULL, UMULL, SMLAL, UMLAL
// ---------------------------------------------------------------------------

fn encode_long_mul_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rdlo),
            Operand::Reg(rdhi),
            Operand::Reg(rn),
            Operand::Reg(rm),
        ] => {
            let op = match inst.mnemonic {
                Mnemonic::Umull => 0b0000100u8,
                Mnemonic::Umlal => 0b0000101,
                Mnemonic::Smull => 0b0000110,
                Mnemonic::Smlal => 0b0000111,
                _ => unreachable!(),
            };
            let enc = MulLong::new()
                .with_cond(cond_val(inst))
                .with_op(op)
                .with_s(inst.set_flags)
                .with_rdhi(*rdhi)
                .with_rdlo(*rdlo)
                .with_rm(*rm)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "long multiply: need RdLo, RdHi, Rn, Rm",
        )),
    }
}

// ---------------------------------------------------------------------------
// SDIV / UDIV
// ---------------------------------------------------------------------------

fn encode_div_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            let op = if inst.mnemonic == Mnemonic::Sdiv {
                0x0710_0010u32
            } else {
                0x0730_0010
            };
            let enc: u32 = (c << 28)
                | op
                | ((*rd as u32) << 16)
                | (0xF << 12)
                | ((*rm as u32) << 8)
                | (*rn as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "DIV: need Rd, Rn, Rm")),
    }
}

// ---------------------------------------------------------------------------
// CLZ, RBIT
// ---------------------------------------------------------------------------

fn encode_clz_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            // cond 0001 0110 1111 Rd 1111 0001 Rm
            let enc: u32 = (c << 28) | 0x016F_0F10 | ((*rd as u32) << 12) | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "CLZ: need Rd, Rm")),
    }
}

fn encode_rbit_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            // cond 0110 1111 1111 Rd 1111 0011 Rm
            let enc: u32 = (c << 28) | 0x06FF_0F30 | ((*rd as u32) << 12) | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "RBIT: need Rd, Rm")),
    }
}

// ---------------------------------------------------------------------------
// BFI, BFC, UBFX, SBFX
// ---------------------------------------------------------------------------

fn encode_bfi_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Imm(lsb),
            Operand::Imm(width),
        ] => {
            let (lsb, width) = super::bitfield(*lsb, *width, line)?;
            let msb = lsb + width - 1;
            let enc = BitField::ZERO
                .with_cond(inst.condition.unwrap_or(Condition::Al))
                .with_op1(0b011_1110)
                .with_msb_or_width(msb)
                .with_rd(*rd)
                .with_lsb(lsb)
                .with_op2(0b001)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "BFI: need Rd, Rn, #lsb, #width")),
    }
}

fn encode_bfc_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(lsb), Operand::Imm(width)] => {
            let (lsb, width) = super::bitfield(*lsb, *width, line)?;
            let msb = lsb + width - 1;
            let enc = BitField::ZERO
                .with_cond(inst.condition.unwrap_or(Condition::Al))
                .with_op1(0b011_1110)
                .with_msb_or_width(msb)
                .with_rd(*rd)
                .with_lsb(lsb)
                .with_op2(0b001)
                .with_rn(0xF);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "BFC: need Rd, #lsb, #width")),
    }
}

fn encode_bfx_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Imm(lsb),
            Operand::Imm(width),
        ] => {
            let (lsb, width) = super::bitfield(*lsb, *width, line)?;
            let widthm1 = width - 1;
            let op1 = if inst.mnemonic == Mnemonic::Sbfx {
                0b011_1101_u8
            } else {
                0b011_1111
            };
            let enc = BitField::ZERO
                .with_cond(inst.condition.unwrap_or(Condition::Al))
                .with_op1(op1)
                .with_msb_or_width(widthm1)
                .with_rd(*rd)
                .with_lsb(lsb)
                .with_op2(0b101)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "UBFX/SBFX: need Rd, Rn, #lsb, #width")),
    }
}

// ---------------------------------------------------------------------------
// Extend: SXTH, SXTB, UXTH, UXTB
// ---------------------------------------------------------------------------

fn encode_extend_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rm, rot) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => (*rd, *rm, 0u32),
        [
            Operand::Reg(rd),
            Operand::Shifted(rm, ShiftType::Ror, amount),
        ] => {
            let rot = match amount.as_ref() {
                Operand::Imm(n @ (0 | 8 | 16 | 24)) => *n as u32 / 8,
                Operand::Imm(_) => {
                    return Err(AsmError::new(line, "rotate amount must be 8, 16, or 24"));
                }
                _ => return Err(AsmError::new(line, "extend: rotation must be immediate")),
            };
            (*rd, *rm, rot)
        }
        _ => return Err(AsmError::new(line, "extend: need Rd, Rm{, ROR #n}")),
    };
    let c = cond_bits(inst);
    // cond 0110 1UBx 1111 Rd rot 0111 Rm
    let op = match inst.mnemonic {
        Mnemonic::Sxth => 0x06BF_0070u32,
        Mnemonic::Sxtb => 0x06AF_0070,
        Mnemonic::Uxth => 0x06FF_0070,
        Mnemonic::Uxtb => 0x06EF_0070,
        Mnemonic::Sxtb16 => 0x068F_0070,
        Mnemonic::Uxtb16 => 0x06CF_0070,
        _ => unreachable!(),
    };
    let enc: u32 = (c << 28) | op | ((rd as u32) << 12) | (rot << 10) | (rm as u32);
    Ok(emit32(enc))
}

// ---------------------------------------------------------------------------
// Extend-add: SXTAH, SXTAB, UXTAH, UXTAB
// ---------------------------------------------------------------------------

fn encode_extend_add_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rn, rm, rot) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => (*rd, *rn, *rm, 0u32),
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Shifted(rm, ShiftType::Ror, amount),
        ] => {
            let rot = match amount.as_ref() {
                Operand::Imm(n @ (0 | 8 | 16 | 24)) => *n as u32 / 8,
                Operand::Imm(_) => {
                    return Err(AsmError::new(line, "rotate amount must be 8, 16, or 24"));
                }
                _ => {
                    return Err(AsmError::new(
                        line,
                        "extend-add: rotation must be immediate",
                    ));
                }
            };
            (*rd, *rn, *rm, rot)
        }
        _ => return Err(AsmError::new(line, "extend-add: need Rd, Rn, Rm{, ROR #n}")),
    };
    let c = cond_bits(inst);
    let op = match inst.mnemonic {
        Mnemonic::Sxtah => 0x06B0_0070u32,
        Mnemonic::Sxtab => 0x06A0_0070,
        Mnemonic::Uxtah => 0x06F0_0070,
        Mnemonic::Uxtab => 0x06E0_0070,
        Mnemonic::Sxtab16 => 0x0680_0070,
        Mnemonic::Uxtab16 => 0x06C0_0070,
        _ => unreachable!(),
    };
    let enc: u32 =
        (c << 28) | op | ((rn as u32) << 16) | ((rd as u32) << 12) | (rot << 10) | (rm as u32);
    Ok(emit32(enc))
}

// ---------------------------------------------------------------------------
// REV, REV16, REVSH
// ---------------------------------------------------------------------------

fn encode_rev_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            let op = match inst.mnemonic {
                Mnemonic::Rev => 0x06BF_0F30u32,
                Mnemonic::Rev16 => 0x06BF_0FB0,
                Mnemonic::Revsh => 0x06FF_0FB0,
                _ => unreachable!(),
            };
            let enc: u32 = (c << 28) | op | ((*rd as u32) << 12) | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "REV: need Rd, Rm")),
    }
}

// ---------------------------------------------------------------------------
// LDREX / STREX family
// ---------------------------------------------------------------------------

fn encode_ldrex_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => {
            let c = cond_bits(inst);
            // cond 0001 1001 Rn Rt 1111 1001 1111
            let enc: u32 = (c << 28) | 0x0190_0F9F | ((*base as u32) << 16) | ((*rt as u32) << 12);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "LDREX: need Rt, [Rn]")),
    }
}

fn encode_strex_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => {
            let c = cond_bits(inst);
            // cond 0001 1000 Rn Rd 1111 1001 Rt
            let enc: u32 = (c << 28)
                | 0x0180_0F90
                | ((*base as u32) << 16)
                | ((*rd as u32) << 12)
                | (*rt as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "STREX: need Rd, Rt, [Rn]")),
    }
}

fn encode_ldrex_bhd_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // LDREXD takes Rt, Rt2, [Rn] but Rt2 is implicit (Rt+1) in A32
    let (rt, base) = match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => (*rt, *base),
        [
            Operand::Reg(rt),
            Operand::Reg(rt2),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => {
            check_dual_registers(line, *rt, *rt2)?;
            (*rt, *base)
        }
        _ => return Err(AsmError::new(line, "LDREXB/H/D: need Rt, [Rn]")),
    };
    if inst.mnemonic == Mnemonic::Ldrexd {
        check_dual_registers(line, rt, rt.wrapping_add(1))?;
    }
    let c = cond_bits(inst);
    let op = match inst.mnemonic {
        Mnemonic::Ldrexb => 0x01D0_0F9Fu32,
        Mnemonic::Ldrexh => 0x01F0_0F9F,
        Mnemonic::Ldrexd => 0x01B0_0F9F,
        _ => unreachable!(),
    };
    let enc: u32 = (c << 28) | op | ((base as u32) << 16) | ((rt as u32) << 12);
    Ok(emit32(enc))
}

fn encode_strex_bhd_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // STREXD takes Rd, Rt, Rt2, [Rn] but Rt2 is implicit in encoding
    let (rd, rt, base) = match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => (*rd, *rt, *base),
        [
            Operand::Reg(rd),
            Operand::Reg(rt),
            Operand::Reg(rt2),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => {
            check_dual_registers(line, *rt, *rt2)?;
            (*rd, *rt, *base)
        }
        _ => return Err(AsmError::new(line, "STREXB/H/D: need Rd, Rt, [Rn]")),
    };
    if inst.mnemonic == Mnemonic::Strexd {
        check_dual_registers(line, rt, rt.wrapping_add(1))?;
    }
    let c = cond_bits(inst);
    let op = match inst.mnemonic {
        Mnemonic::Strexb => 0x01C0_0F90u32,
        Mnemonic::Strexh => 0x01E0_0F90,
        Mnemonic::Strexd => 0x01A0_0F90,
        _ => unreachable!(),
    };
    let enc: u32 = (c << 28) | op | ((base as u32) << 16) | ((rd as u32) << 12) | (rt as u32);
    Ok(emit32(enc))
}

// ---------------------------------------------------------------------------
// MRS / MSR
// ---------------------------------------------------------------------------

fn encode_mrs_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, sysm) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::SysReg(s)] => (*rd, *s),
        _ => return Err(AsmError::new(line, "MRS: need Rd, sysreg")),
    };
    let c = cond_bits(inst);
    // cond 0001 0R00 1111 Rd 0000 0000 0000
    let mut enc: u32 = (c << 28) | 0x010F_0000 | ((rd as u32) << 12);
    // MRS reads the whole register: no field suffix.
    if sysm & 0x80 != 0 && (sysm & 0x0F != 0x0F || sysm & 0x20 == 0) {
        return Err(AsmError::new(line, "MRS: CPSR/SPSR takes no field suffix"));
    }
    // A-profile CPSR/SPSR: bit 7 set, bit 4 = R (SPSR)
    if sysm & 0x80 != 0 && sysm & 0x10 != 0 {
        enc |= 1 << 22; // R=1 → read SPSR
    }
    Ok(emit32(enc))
}

fn encode_msr_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (sysm, source) = match inst.operands.as_slice() {
        [Operand::SysReg(s), Operand::Reg(rn)] => (*s, Ok(*rn as u32)),
        [Operand::SysReg(s), Operand::Imm(value)] => (*s, Err(*value)),
        [Operand::SysReg(s), Operand::RotImm(value, _)] => (*s, Err(i64::from(*value))),
        _ => return Err(AsmError::new(line, "MSR: need sysreg, Rn")),
    };
    let c = cond_bits(inst);
    // MSR CPSR_<fields>, Rn: cond 0001 0R10 mask 1111 0000 0000 Rn
    let (r_bit, mask): (u32, u32) = if sysm & 0x80 != 0 {
        // A-profile: bit 4 = R, bits 3:0 = field mask
        let r = if sysm & 0x10 != 0 { 1u32 } else { 0u32 };
        // A bare CPSR/SPSR writes the control and flags fields, as in LLVM.
        let m = if sysm & 0x20 != 0 {
            0x9
        } else {
            (sysm & 0x0F) as u32
        };
        (r, m)
    } else {
        // M-profile: APSR → flags only
        (0, if sysm == 0 { 0x8 } else { 0xF })
    };
    match source {
        Ok(rn) => Ok(emit32(
            (c << 28) | 0x0120_F000 | (r_bit << 22) | (mask << 16) | rn,
        )),
        // MSR CPSR_<fields>, #imm: cond 0011 0R10 mask 1111 imm12
        Err(value) => {
            // (`#imm8, #rot` is encoded as written.)
            let (imm8, rotation) =
                if let [_, Operand::RotImm(value, rotation)] = inst.operands.as_slice() {
                    (*value, *rotation / 2)
                } else {
                    u32::try_from(value)
                        .ok()
                        .and_then(encode_imm12)
                        .ok_or_else(|| AsmError::new(line, "MSR: immediate not encodable"))?
                };
            Ok(emit32(
                (c << 28)
                    | 0x0320_F000
                    | (r_bit << 22)
                    | (mask << 16)
                    | (u32::from(rotation) << 8)
                    | u32::from(imm8),
            ))
        }
    }
}

// ---------------------------------------------------------------------------
// SSAT / USAT
// ---------------------------------------------------------------------------

fn encode_ssat_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let (rd, sat, rn, sh, sh_amt) = parse_sat_ops_a32(inst)?;
    let sat = super::saturate_bits(sat, 1, 32, inst.line)?;
    let enc = SatShift::ssat()
        .with_cond(inst.condition.unwrap_or(Condition::Al))
        .with_sat_imm(sat - 1)
        .with_rd(rd)
        .with_shift_imm(sh_amt & 0x1F)
        .with_sh(sh != 0)
        .with_rn(rn);
    Ok(emit32(enc.raw_value()))
}

fn encode_usat_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let (rd, sat, rn, sh, sh_amt) = parse_sat_ops_a32(inst)?;
    let sat = super::saturate_bits(sat, 0, 31, inst.line)?;
    let enc = SatShift::usat()
        .with_cond(inst.condition.unwrap_or(Condition::Al))
        .with_sat_imm(sat)
        .with_rd(rd)
        .with_shift_imm(sh_amt & 0x1F)
        .with_sh(sh != 0)
        .with_rn(rn);
    Ok(emit32(enc.raw_value()))
}

fn parse_sat_ops_a32(inst: &Instruction) -> Result<(u8, i64, u8, u8, u8), AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(sat), Operand::Reg(rn)] => Ok((*rd, *sat, *rn, 0, 0)),
        [
            Operand::Reg(rd),
            Operand::Imm(sat),
            Operand::Shifted(rn, st, amount),
        ] => {
            let sh = match st {
                ShiftType::Lsl => 0u8,
                ShiftType::Asr => 1,
                _ => return Err(AsmError::new(line, "SSAT/USAT: only LSL/ASR shifts")),
            };
            let amt = match amount.as_ref() {
                Operand::Imm(n) => *n as u8,
                _ => return Err(AsmError::new(line, "SSAT/USAT: expected imm shift")),
            };
            Ok((*rd, *sat, *rn, sh, amt))
        }
        _ => Err(AsmError::new(line, "SSAT/USAT: need Rd, #sat, Rn")),
    }
}

// ---------------------------------------------------------------------------
// Saturating arithmetic: QADD, QDADD, QSUB, QDSUB
// ---------------------------------------------------------------------------

fn encode_sat_arith_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rm), Operand::Reg(rn)] => {
            let c = cond_bits(inst);
            let op = match inst.mnemonic {
                Mnemonic::Qadd => 0x0100_0050u32,
                Mnemonic::Qsub => 0x0120_0050,
                Mnemonic::Qdadd => 0x0140_0050,
                Mnemonic::Qdsub => 0x0160_0050,
                _ => unreachable!(),
            };
            let enc: u32 =
                (c << 28) | op | ((*rn as u32) << 16) | ((*rd as u32) << 12) | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "QADD/etc: need Rd, Rm, Rn")),
    }
}

// ---------------------------------------------------------------------------
// PKHBT / PKHTB
// ---------------------------------------------------------------------------

fn encode_pkh_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let (rd, rn, rm, sh_amt) = match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => (*rd, *rn, *rm, 0u8),
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Shifted(rm, _st, amt),
        ] => {
            let a = match amt.as_ref() {
                Operand::Imm(n) => *n as u8,
                _ => return Err(AsmError::new(line, "PKH: need imm shift")),
            };
            (*rd, *rn, *rm, a)
        }
        _ => return Err(AsmError::new(line, "PKHBT/PKHTB: need Rd, Rn, Rm")),
    };
    let enc = Pkh::new()
        .with_cond(inst.condition.unwrap_or(Condition::Al))
        .with_rn(rn)
        .with_rd(rd)
        .with_shift_imm(sh_amt & 0x1F)
        .with_tb(inst.mnemonic == Mnemonic::Pkhtb)
        .with_rm(rm);
    Ok(emit32(enc.raw_value()))
}

// ---------------------------------------------------------------------------
// SEL
// ---------------------------------------------------------------------------

fn encode_sel_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            // cond 0110 1000 Rn Rd 1111 1011 Rm
            let enc: u32 = (c << 28)
                | 0x0680_0FB0
                | ((*rn as u32) << 16)
                | ((*rd as u32) << 12)
                | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "SEL: need Rd, Rn, Rm")),
    }
}

// ---------------------------------------------------------------------------
// DSP multiply: SMULxy, SMLAxy
// ---------------------------------------------------------------------------

fn encode_smulxy_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let (x, y) = match inst.mnemonic {
                Mnemonic::Smulbb => (false, false),
                Mnemonic::Smulbt => (false, true),
                Mnemonic::Smultb => (true, false),
                Mnemonic::Smultt => (true, true),
                _ => unreachable!(),
            };
            // cond 0001 0110 Rd 0000 Rm 1xy0 Rn
            let enc = HalfMul::new()
                .with_cond(cond_val(inst))
                .with_op(0x16)
                .with_rd(*rd)
                .with_ra(0)
                .with_rs(*rm)
                .with_x(x)
                .with_y(y)
                .with_rm(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SMULxy: need Rd, Rn, Rm")),
    }
}

fn encode_smlaxy_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            let (x, y) = match inst.mnemonic {
                Mnemonic::Smlabb => (false, false),
                Mnemonic::Smlabt => (false, true),
                Mnemonic::Smlatb => (true, false),
                Mnemonic::Smlatt => (true, true),
                _ => unreachable!(),
            };
            // cond 0001 0000 Rd Ra Rm 1xy0 Rn
            let enc = HalfMul::new()
                .with_cond(cond_val(inst))
                .with_op(0x10)
                .with_rd(*rd)
                .with_ra(*ra)
                .with_rs(*rm)
                .with_x(x)
                .with_y(y)
                .with_rm(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SMLAxy: need Rd, Rn, Rm, Ra")),
    }
}

fn encode_smlalxy_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rdlo),
            Operand::Reg(rdhi),
            Operand::Reg(rn),
            Operand::Reg(rm),
        ] => {
            let (x, y) = match inst.mnemonic {
                Mnemonic::Smlalbb => (false, false),
                Mnemonic::Smlalbt => (false, true),
                Mnemonic::Smlaltb => (true, false),
                Mnemonic::Smlaltt => (true, true),
                _ => unreachable!(),
            };
            // cond 0001 0100 RdHi RdLo Rm 1xy0 Rn
            let enc = HalfMul::new()
                .with_cond(cond_val(inst))
                .with_op(0x14)
                .with_rd(*rdhi)
                .with_ra(*rdlo)
                .with_rs(*rm)
                .with_x(x)
                .with_y(y)
                .with_rm(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SMLALxy: need RdLo, RdHi, Rn, Rm")),
    }
}

// ---------------------------------------------------------------------------
// SMMUL, SMMLA, SMMLS
// ---------------------------------------------------------------------------

fn encode_smmul_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // R bit (bit 5 of op2) selects rounding variant
    let round = matches!(
        inst.mnemonic,
        Mnemonic::Smmulr | Mnemonic::Smmlar | Mnemonic::Smmlsr
    );
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)]
            if matches!(inst.mnemonic, Mnemonic::Smmul | Mnemonic::Smmulr) =>
        {
            // cond 0111 0101 Rd 1111 Rm 00R1 Rn
            let op2 = if round { 0x3u8 } else { 0x1 };
            let enc = MediaMul::ZERO
                .with_cond(cond_val(inst))
                .with_op1(0x75)
                .with_rd(*rd)
                .with_ra(0xF)
                .with_rm(*rm)
                .with_op2(op2)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            let op2 = match inst.mnemonic {
                Mnemonic::Smmla => 0x1,
                Mnemonic::Smmlar => 0x3,
                Mnemonic::Smmls => 0xD,
                Mnemonic::Smmlsr => 0xF,
                _ => return Err(AsmError::new(line, "SMMUL/SMMLA/SMMLS: invalid operands")),
            };
            let enc = MediaMul::ZERO
                .with_cond(cond_val(inst))
                .with_op1(0x75)
                .with_rd(*rd)
                .with_ra(*ra)
                .with_rm(*rm)
                .with_op2(op2)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SMMUL/SMMLA/SMMLS: invalid operands")),
    }
}

// ---------------------------------------------------------------------------
// SMUAD, SMUSD, SMLAD, SMLSD
// ---------------------------------------------------------------------------

fn encode_smuad_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // M bit (bit 5 of op2) selects exchange variant
    let exchange = matches!(
        inst.mnemonic,
        Mnemonic::Smuadx | Mnemonic::Smusdx | Mnemonic::Smladx | Mnemonic::Smlsdx
    );
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let base_op2: u8 = match inst.mnemonic {
                Mnemonic::Smuad | Mnemonic::Smuadx => 0x1,
                Mnemonic::Smusd | Mnemonic::Smusdx => 0x5,
                _ => return Err(AsmError::new(line, "expected 3-operand DSP mul")),
            };
            let op2 = base_op2 | ((exchange as u8) << 1);
            let enc = MediaMul::ZERO
                .with_cond(cond_val(inst))
                .with_op1(0x70)
                .with_rd(*rd)
                .with_ra(0xF)
                .with_rm(*rm)
                .with_op2(op2)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            let base_op2: u8 = match inst.mnemonic {
                Mnemonic::Smlad | Mnemonic::Smladx => 0x1,
                Mnemonic::Smlsd | Mnemonic::Smlsdx => 0x5,
                _ => return Err(AsmError::new(line, "expected 4-operand DSP mul")),
            };
            let op2 = base_op2 | ((exchange as u8) << 1);
            let enc = MediaMul::ZERO
                .with_cond(cond_val(inst))
                .with_op1(0x70)
                .with_rd(*rd)
                .with_ra(*ra)
                .with_rm(*rm)
                .with_op2(op2)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SMUAD/etc: invalid operands")),
    }
}

// ---------------------------------------------------------------------------
// SMLALD, SMLSLD
// ---------------------------------------------------------------------------

fn encode_smlald_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    let exchange = matches!(inst.mnemonic, Mnemonic::Smlaldx | Mnemonic::Smlsldx);
    match inst.operands.as_slice() {
        [
            Operand::Reg(rdlo),
            Operand::Reg(rdhi),
            Operand::Reg(rn),
            Operand::Reg(rm),
        ] => {
            let base_op2: u8 = match inst.mnemonic {
                Mnemonic::Smlald | Mnemonic::Smlaldx => 0x1,
                Mnemonic::Smlsld | Mnemonic::Smlsldx => 0x5,
                _ => unreachable!(),
            };
            let op2 = base_op2 | ((exchange as u8) << 1);
            let enc = MediaMul::ZERO
                .with_cond(cond_val(inst))
                .with_op1(0x74)
                .with_rd(*rdhi)
                .with_ra(*rdlo)
                .with_rm(*rm)
                .with_op2(op2)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "SMLALD/SMLSLD: need RdLo, RdHi, Rn, Rm",
        )),
    }
}

// ---------------------------------------------------------------------------
// USAD8 / USADA8
// ---------------------------------------------------------------------------

fn encode_usad8_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)]
            if inst.mnemonic == Mnemonic::Usad8 =>
        {
            // cond 0111 1000 Rd 1111 Rm 0001 Rn
            let enc = MediaMul::ZERO
                .with_cond(cond_val(inst))
                .with_op1(0x78)
                .with_rd(*rd)
                .with_ra(0xF)
                .with_rm(*rm)
                .with_op2(0x1)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            // cond 0111 1000 Rd Ra Rm 0001 Rn
            let enc = MediaMul::ZERO
                .with_cond(cond_val(inst))
                .with_op1(0x78)
                .with_rd(*rd)
                .with_ra(*ra)
                .with_rm(*rm)
                .with_op2(0x1)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "USAD8/USADA8: invalid operands")),
    }
}

// ---------------------------------------------------------------------------
// Parallel arithmetic (~48 variants)
// ---------------------------------------------------------------------------

fn encode_parallel_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let c = cond_bits(inst);
            let op = parallel_opcode_a32(inst.mnemonic);
            let enc: u32 =
                (c << 28) | op | ((*rn as u32) << 16) | ((*rd as u32) << 12) | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "parallel arith: need Rd, Rn, Rm")),
    }
}

fn parallel_opcode_a32(m: Mnemonic) -> u32 {
    use Mnemonic::*;
    match m {
        // Signed: 0110 0001 Rn Rd 1111 opc1 Rm
        Sadd16 => 0x0610_0F10,
        Sasx => 0x0610_0F30,
        Ssax => 0x0610_0F50,
        Ssub16 => 0x0610_0F70,
        Sadd8 => 0x0610_0F90,
        Ssub8 => 0x0610_0FF0,
        // Saturating: 0110 0010
        Qadd16 => 0x0620_0F10,
        Qasx => 0x0620_0F30,
        Qsax => 0x0620_0F50,
        Qsub16 => 0x0620_0F70,
        Qadd8 => 0x0620_0F90,
        Qsub8 => 0x0620_0FF0,
        // Signed halving: 0110 0011
        Shadd16 => 0x0630_0F10,
        Shasx => 0x0630_0F30,
        Shsax => 0x0630_0F50,
        Shsub16 => 0x0630_0F70,
        Shadd8 => 0x0630_0F90,
        Shsub8 => 0x0630_0FF0,
        // Unsigned: 0110 0101
        Uadd16 => 0x0650_0F10,
        Uasx => 0x0650_0F30,
        Usax => 0x0650_0F50,
        Usub16 => 0x0650_0F70,
        Uadd8 => 0x0650_0F90,
        Usub8 => 0x0650_0FF0,
        // Unsigned saturating: 0110 0110
        Uqadd16 => 0x0660_0F10,
        Uqasx => 0x0660_0F30,
        Uqsax => 0x0660_0F50,
        Uqsub16 => 0x0660_0F70,
        Uqadd8 => 0x0660_0F90,
        Uqsub8 => 0x0660_0FF0,
        // Unsigned halving: 0110 0111
        Uhadd16 => 0x0670_0F10,
        Uhasx => 0x0670_0F30,
        Uhsax => 0x0670_0F50,
        Uhsub16 => 0x0670_0F70,
        Uhadd8 => 0x0670_0F90,
        Uhsub8 => 0x0670_0FF0,
        _ => panic!("not a parallel arithmetic mnemonic"),
    }
}

// ---------------------------------------------------------------------------
// BKPT
// ---------------------------------------------------------------------------

fn encode_bkpt_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Imm(imm)] => {
            let val = u32::try_from(*imm)
                .ok()
                .filter(|val| *val <= 0xFFFF)
                .ok_or_else(|| AsmError::new(line, "BKPT: immediate must be 0..0xffff"))?;
            // 1110 0001 0010 imm12 0111 imm4
            let enc: u32 = 0xE120_0070 | ((val >> 4) << 8) | (val & 0xF);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "BKPT requires immediate")),
    }
}

// ---------------------------------------------------------------------------
// ADR (PC-relative address)
// ---------------------------------------------------------------------------

fn encode_adr_a32(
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
    let pc = offset.wrapping_add(8); // ARM PC = current + 8
    let disp = target.wrapping_sub(pc) as i32;
    let c = cond_bits(inst);
    // ADR is ADD Rd, PC, #imm or SUB Rd, PC, #imm
    let (opcode, abs_disp) = if disp >= 0 {
        (0x4u32, disp as u32) // ADD
    } else {
        (0x2u32, disp.unsigned_abs()) // SUB
    };
    let (imm8, rot) = encode_imm12(abs_disp)
        .ok_or_else(|| AsmError::new(line, "ADR: offset not representable as immediate"))?;
    let enc: u32 = (c << 28) | 0x0200_0000 | (opcode << 21)
        | (15 << 16) // Rn = PC
        | ((rd as u32) << 12)
        | ((rot as u32) << 8)
        | (imm8 as u32);
    Ok(emit32(enc))
}

// ---------------------------------------------------------------------------
// Unprivileged loads/stores: LDRT, STRT, LDRBT, STRBT
// ---------------------------------------------------------------------------

fn encode_ldr_unpriv_a32(
    inst: &Instruction,
    load: bool,
    byte: bool,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // These use post-index addressing: [Rn], #offset
    // Encoding: cond 01 I 0 U B 1 L Rn Rt offset12
    // P=0, W=1 for unprivileged (W=1 + P=0 = unprivileged)
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index: false,
                ..
            },
        ] => {
            let (u, abs) = split_offset(*imm);
            let u = u32::from(u);
            if abs > 4095 {
                return Err(AsmError::new(
                    line,
                    "unprivileged load/store: offset out of range",
                ));
            }
            let c = cond_bits(inst);
            // P=0 (bit24), W=1 (bit21), I=0 (bit25=0 for immediate)
            let enc: u32 = (c << 28) | (0x04 << 24) // bits 27:26 = 01
                | (u << 23) | ((byte as u32) << 22) | (1 << 21) // W=1
                | ((load as u32) << 20)
                | ((*base as u32) << 16) | ((*rt as u32) << 12)
                | abs;
            Ok(emit32(enc))
        }
        // [Rn] with no offset = [Rn], #0
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                pre_index: true,
                writeback: false,
            },
        ] => {
            let c = cond_bits(inst);
            let enc: u32 = (c << 28) | (0x04 << 24)
                | (1 << 23) // U=1 for +0
                | ((byte as u32) << 22) | (1 << 21)
                | ((load as u32) << 20)
                | ((*base as u32) << 16) | ((*rt as u32) << 12);
            Ok(emit32(enc))
        }
        // [Rn], Rm  (post-index register)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, sub),
                pre_index: false,
                ..
            },
        ] => {
            let c = cond_bits(inst);
            let u = (!*sub) as u32;
            // I=1 (bit25), P=0, W=1 for register post-index unprivileged
            let enc: u32 = (c << 28) | (0x06 << 24) // bits 27:25 = 011
                | (u << 23) | ((byte as u32) << 22) | (1 << 21)
                | ((load as u32) << 20)
                | ((*base as u32) << 16) | ((*rt as u32) << 12)
                | (*rm as u32);
            Ok(emit32(enc))
        }
        // [Rn], Rm, shift #amt  (post-index shifted register)
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::RegShift(rm, st, amt, sub),
                pre_index: false,
                ..
            },
        ] => {
            // P=0, W=1 for unprivileged; I=1 (bit25) via class=011
            let enc = LdrStrReg::new()
                .with_cond(inst.condition.unwrap_or(Condition::Al))
                .with_add(!*sub)
                .with_byte(byte)
                .with_writeback(true)
                .with_load(load)
                .with_rn(*base)
                .with_rt(*rt)
                .with_shift_imm(*amt & 0x1F)
                .with_shift_type(st.encoding() as u8)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(
            line,
            "unprivileged load/store: need Rt, [Rn]{, #offset}",
        )),
    }
}

// ---------------------------------------------------------------------------
// Unprivileged halfword: LDRHT, STRHT, LDRSBT, LDRSHT
// ---------------------------------------------------------------------------

fn encode_ldrh_unpriv_a32(
    inst: &Instruction,
    signed: bool,
    half: bool,
) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    // cond 000 0 U 1 1 L Rn Rt imm4H 1SH1 imm4L  (P=0, W=1 for T variant)
    // Actually for A32 unprivileged halfword: P=0, W=1
    // bit layout: cond 0000 U110 Rn Rt imm4H 1SH1 imm4L  (load)
    //             cond 0000 U100 Rn Rt imm4H 1SH1 imm4L  (store)
    let load = match inst.mnemonic {
        Mnemonic::Ldrht | Mnemonic::Ldrsbt | Mnemonic::Ldrsht => true,
        Mnemonic::Strht => false,
        _ => unreachable!(),
    };
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                pre_index: false,
                ..
            },
        ] => {
            let (u, abs) = split_offset(*imm);
            let u = u32::from(u);
            if abs > 255 {
                return Err(AsmError::new(
                    line,
                    "halfword unpriv: offset out of range (max 255)",
                ));
            }
            let c = cond_bits(inst);
            // P=0 (bit24=0), W=1 (bit21=1 for T), I=1 (bit22=1 for imm8)
            let enc: u32 = (c << 28)
                | (u << 23)
                | (1 << 22)
                | (1 << 21)
                | ((load as u32) << 20)
                | ((*base as u32) << 16)
                | ((*rt as u32) << 12)
                | ((abs >> 4) << 8)
                | (1 << 7)
                | ((signed as u32) << 6)
                | ((half as u32) << 5)
                | (1 << 4)
                | (abs & 0xF);
            Ok(emit32(enc))
        }
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                pre_index: true,
                writeback: false,
            },
        ] if load => {
            let c = cond_bits(inst);
            let enc: u32 = (c << 28)
                | (1 << 23)
                | (1 << 22)
                | (1 << 21)
                | ((load as u32) << 20)
                | ((*base as u32) << 16)
                | ((*rt as u32) << 12)
                | (1 << 7)
                | ((signed as u32) << 6)
                | ((half as u32) << 5)
                | (1 << 4);
            Ok(emit32(enc))
        }
        // The post-indexed register form: no immediate, Rm in its place.
        [
            Operand::Reg(rt),
            Operand::Memory {
                base,
                offset: MemOffset::Reg(rm, subtract),
                pre_index: false,
                ..
            },
        ] => {
            let enc: u32 = (cond_bits(inst) << 28)
                | (u32::from(!*subtract) << 23)
                | (1 << 21)
                | ((load as u32) << 20)
                | ((*base as u32) << 16)
                | ((*rt as u32) << 12)
                | (1 << 7)
                | ((signed as u32) << 6)
                | ((half as u32) << 5)
                | (1 << 4)
                | (*rm as u32);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(
            line,
            "halfword unpriv: need Rt, [Rn], #offset",
        )),
    }
}

// ---------------------------------------------------------------------------
// PLD (Preload Data)
// ---------------------------------------------------------------------------

fn encode_pld_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] => {
            let (add, abs) = split_offset(*imm);
            if abs > 4095 {
                return Err(AsmError::new(line, "PLD: offset out of range"));
            }
            let enc = Preload::pld()
                .with_add(add)
                .with_rn(*base)
                .with_offset12(abs as u16);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "PLD: need [Rn, #offset]")),
    }
}

// ---------------------------------------------------------------------------
// PLI (Preload Instruction)
// ---------------------------------------------------------------------------

fn encode_pli_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] => {
            let (add, abs) = split_offset(*imm);
            if abs > 4095 {
                return Err(AsmError::new(line, "PLI: offset out of range"));
            }
            let enc = Preload::pli()
                .with_add(add)
                .with_rn(*base)
                .with_offset12(abs as u16);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "PLI: need [Rn, #offset]")),
    }
}

// ---------------------------------------------------------------------------
// DBG
// ---------------------------------------------------------------------------

fn encode_barrier_a32(inst: &Instruction, base: u32) -> Result<EncodedInst, AsmError> {
    Ok(emit32(base | super::system::barrier_option(inst)?))
}

fn encode_dbg_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    // cond 0011 0010 0000 1111 0000 1111 opt
    let enc: u32 = (cond_bits(inst) << 28) | 0x0320_F0F0 | super::system::dbg_option(inst)?;
    Ok(emit32(enc))
}

// ---------------------------------------------------------------------------
// UMAAL
// ---------------------------------------------------------------------------

fn encode_umaal_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rdlo),
            Operand::Reg(rdhi),
            Operand::Reg(rn),
            Operand::Reg(rm),
        ] => {
            // cond 0000 0100 RdHi RdLo Rm 1001 Rn
            let enc = MulLong::new()
                .with_cond(cond_val(inst))
                .with_op(0b0000010)
                .with_rdhi(*rdhi)
                .with_rdlo(*rdlo)
                .with_rm(*rm)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "UMAAL: need RdLo, RdHi, Rn, Rm")),
    }
}

// ---------------------------------------------------------------------------
// SMULWy / SMLAWy (signed multiply word by halfword)
// ---------------------------------------------------------------------------

fn encode_smulwy_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Reg(rn), Operand::Reg(rm)] => {
            let y = inst.mnemonic == Mnemonic::Smulwt;
            // cond 0001 0010 Rd 0000 Rm 1y10 Rn
            let enc = HalfMul::new()
                .with_cond(cond_val(inst))
                .with_op(0x12)
                .with_rd(*rd)
                .with_ra(0)
                .with_rs(*rm)
                .with_x(true) // bit 5 = 1 for SMULWy
                .with_y(y)
                .with_rm(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SMULWy: need Rd, Rn, Rm")),
    }
}

fn encode_smlawy_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rd),
            Operand::Reg(rn),
            Operand::Reg(rm),
            Operand::Reg(ra),
        ] => {
            let y = inst.mnemonic == Mnemonic::Smlawt;
            // cond 0001 0010 Rd Ra Rm 1y00 Rn
            let enc = HalfMul::new()
                .with_cond(cond_val(inst))
                .with_op(0x12)
                .with_rd(*rd)
                .with_ra(*ra)
                .with_rs(*rm)
                .with_x(false) // bit 5 = 0 for SMLAWy
                .with_y(y)
                .with_rm(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SMLAWy: need Rd, Rn, Rm, Ra")),
    }
}

// ---------------------------------------------------------------------------
// SSAT16 / USAT16
// ---------------------------------------------------------------------------

fn encode_ssat16_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(sat), Operand::Reg(rn)] => {
            let enc = Sat16::ssat16()
                .with_cond(cond_val(inst))
                .with_sat_imm(super::saturate_bits(*sat, 1, 16, line)? - 1)
                .with_rd(*rd)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SSAT16: need Rd, #sat, Rn")),
    }
}

fn encode_usat16_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Reg(rd), Operand::Imm(sat), Operand::Reg(rn)] => {
            let enc = Sat16::usat16()
                .with_cond(cond_val(inst))
                .with_sat_imm(super::saturate_bits(*sat, 0, 15, line)?)
                .with_rd(*rd)
                .with_rn(*rn);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "USAT16: need Rd, #sat, Rn")),
    }
}

// ---------------------------------------------------------------------------
// PLDW (Preload Data for Write)
// ---------------------------------------------------------------------------

fn encode_pldw_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Memory {
                base,
                offset: MemOffset::Imm(imm),
                ..
            },
        ] => {
            if *base == 15 {
                return Err(AsmError::new(line, "PLDW: PC is not a valid base register"));
            }
            let (add, abs) = split_offset(*imm);
            if abs > 4095 {
                return Err(AsmError::new(line, "PLDW: offset out of range"));
            }
            let enc = Preload::pldw()
                .with_add(add)
                .with_rn(*base)
                .with_offset12(abs as u16);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "PLDW: need [Rn, #offset]")),
    }
}

// ---------------------------------------------------------------------------
// SWP / SWPB (deprecated but valid ARMv7)
// ---------------------------------------------------------------------------

fn encode_swp_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [
            Operand::Reg(rt),
            Operand::Reg(rm),
            Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                ..
            },
        ] => {
            let enc = Swp::new()
                .with_cond(cond_val(inst))
                .with_byte(inst.mnemonic == Mnemonic::Swpb)
                .with_rn(*base)
                .with_rt(*rt)
                .with_rm(*rm);
            Ok(emit32(enc.raw_value()))
        }
        _ => Err(AsmError::new(line, "SWP: need Rt, Rm, [Rn]")),
    }
}

// ---------------------------------------------------------------------------
// SETEND
// ---------------------------------------------------------------------------

fn encode_setend_a32(inst: &Instruction) -> Result<EncodedInst, AsmError> {
    let line = inst.line;
    match inst.operands.as_slice() {
        [Operand::Expr(Expr::Symbol(s))] => {
            let e = match s.to_ascii_uppercase().as_str() {
                "BE" => 1u32,
                "LE" => 0,
                _ => return Err(AsmError::new(line, "SETEND: need BE or LE")),
            };
            // 1111 0001 0000 0001 0000 00E0 0000 0000
            let enc: u32 = 0xF101_0000 | (e << 9);
            Ok(emit32(enc))
        }
        _ => Err(AsmError::new(line, "SETEND: need BE or LE")),
    }
}

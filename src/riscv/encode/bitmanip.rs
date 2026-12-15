//! Bit-manipulation extensions: Zba, Zbb, Zbc, Zbs and the cryptography
//! subsets Zbkb, Zbkc and Zbkx.

use super::Extensions as E;
use super::ext::Arch::{Both, Rv32, Rv64};
use super::ext::Shape::{Rr, Rrr, Shamt, Shamt5};
use super::ext::{Insn, i, insn, r, sh};

const BB_KB: E = E::from_bits(E::ZBB.bits() | E::ZBKB.bits());
const BC_KC: E = E::from_bits(E::ZBC.bits() | E::ZBKC.bits());

pub(super) const TABLE: &[Insn] = &[
    // Zba.
    insn("add.uw", E::ZBA, Rv64, Rrr, r(0x3b, 0, 0x04)),
    insn("sh1add", E::ZBA, Both, Rrr, r(0x33, 2, 0x10)),
    insn("sh2add", E::ZBA, Both, Rrr, r(0x33, 4, 0x10)),
    insn("sh3add", E::ZBA, Both, Rrr, r(0x33, 6, 0x10)),
    insn("sh1add.uw", E::ZBA, Rv64, Rrr, r(0x3b, 2, 0x10)),
    insn("sh2add.uw", E::ZBA, Rv64, Rrr, r(0x3b, 4, 0x10)),
    insn("sh3add.uw", E::ZBA, Rv64, Rrr, r(0x3b, 6, 0x10)),
    insn("slli.uw", E::ZBA, Rv64, Shamt, sh(0x1b, 1, 0x02)),
    insn("zext.w", E::ZBA, Rv64, Rr, r(0x3b, 0, 0x04)),
    // Zbb, shared with Zbkb.
    insn("andn", BB_KB, Both, Rrr, r(0x33, 7, 0x20)),
    insn("orn", BB_KB, Both, Rrr, r(0x33, 6, 0x20)),
    insn("xnor", BB_KB, Both, Rrr, r(0x33, 4, 0x20)),
    insn("rol", BB_KB, Both, Rrr, r(0x33, 1, 0x30)),
    insn("ror", BB_KB, Both, Rrr, r(0x33, 5, 0x30)),
    insn("rolw", BB_KB, Rv64, Rrr, r(0x3b, 1, 0x30)),
    insn("rorw", BB_KB, Rv64, Rrr, r(0x3b, 5, 0x30)),
    insn("rori", BB_KB, Both, Shamt, sh(0x13, 5, 0x18)),
    insn("roriw", BB_KB, Rv64, Shamt5, r(0x1b, 5, 0x30)),
    insn("rev8", BB_KB, Rv32, Rr, i(0x13, 5, 0x698)),
    insn("rev8", BB_KB, Rv64, Rr, i(0x13, 5, 0x6b8)),
    // Zbb only.
    insn("clz", E::ZBB, Both, Rr, i(0x13, 1, 0x600)),
    insn("ctz", E::ZBB, Both, Rr, i(0x13, 1, 0x601)),
    insn("cpop", E::ZBB, Both, Rr, i(0x13, 1, 0x602)),
    insn("clzw", E::ZBB, Rv64, Rr, i(0x1b, 1, 0x600)),
    insn("ctzw", E::ZBB, Rv64, Rr, i(0x1b, 1, 0x601)),
    insn("cpopw", E::ZBB, Rv64, Rr, i(0x1b, 1, 0x602)),
    insn("max", E::ZBB, Both, Rrr, r(0x33, 6, 5)),
    insn("maxu", E::ZBB, Both, Rrr, r(0x33, 7, 5)),
    insn("min", E::ZBB, Both, Rrr, r(0x33, 4, 5)),
    insn("minu", E::ZBB, Both, Rrr, r(0x33, 5, 5)),
    insn("sext.b", E::ZBB, Both, Rr, i(0x13, 1, 0x604)),
    insn("sext.h", E::ZBB, Both, Rr, i(0x13, 1, 0x605)),
    insn("zext.h", BB_KB, Rv32, Rr, r(0x33, 4, 0x04)),
    insn("zext.h", BB_KB, Rv64, Rr, r(0x3b, 4, 0x04)),
    insn("orc.b", E::ZBB, Both, Rr, i(0x13, 5, 0x287)),
    // Zbkb only.
    insn("pack", E::ZBKB, Both, Rrr, r(0x33, 4, 0x04)),
    insn("packh", E::ZBKB, Both, Rrr, r(0x33, 7, 0x04)),
    insn("packw", E::ZBKB, Rv64, Rrr, r(0x3b, 4, 0x04)),
    insn("brev8", E::ZBKB, Both, Rr, i(0x13, 5, 0x687)),
    insn("zip", E::ZBKB, Rv32, Rr, i(0x13, 1, 0x08f)),
    insn("unzip", E::ZBKB, Rv32, Rr, i(0x13, 5, 0x08f)),
    // Zbc and Zbkc.
    insn("clmul", BC_KC, Both, Rrr, r(0x33, 1, 0x05)),
    insn("clmulh", BC_KC, Both, Rrr, r(0x33, 3, 0x05)),
    insn("clmulr", E::ZBC, Both, Rrr, r(0x33, 2, 0x05)),
    // Zbs.
    insn("bclr", E::ZBS, Both, Rrr, r(0x33, 1, 0x24)),
    insn("bext", E::ZBS, Both, Rrr, r(0x33, 5, 0x24)),
    insn("binv", E::ZBS, Both, Rrr, r(0x33, 1, 0x34)),
    insn("bset", E::ZBS, Both, Rrr, r(0x33, 1, 0x14)),
    insn("bclri", E::ZBS, Both, Shamt, sh(0x13, 1, 0x12)),
    insn("bexti", E::ZBS, Both, Shamt, sh(0x13, 5, 0x12)),
    insn("binvi", E::ZBS, Both, Shamt, sh(0x13, 1, 0x1a)),
    insn("bseti", E::ZBS, Both, Shamt, sh(0x13, 1, 0x0a)),
    // Zbkx.
    insn("xperm4", E::ZBKX, Both, Rrr, r(0x33, 2, 0x14)),
    insn("xperm8", E::ZBKX, Both, Rrr, r(0x33, 4, 0x14)),
];

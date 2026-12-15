//! Scalar cryptography: Zknd, Zkne, Zknh, Zksed and Zksh (Zbkb, Zbkc and
//! Zbkx are in `bitmanip`).

use super::Extensions as E;
use super::ext::Arch::{Both, Rv32, Rv64};
use super::ext::Shape::{Bs, Rnum, Rr, Rrr};
use super::ext::{Insn, i, insn, r};

const KND_KNE: E = E::from_bits(E::ZKND.bits() | E::ZKNE.bits());

pub(super) const TABLE: &[Insn] = &[
    // AES.
    insn("aes32esi", E::ZKNE, Rv32, Bs, r(0x33, 0, 0x11)),
    insn("aes32esmi", E::ZKNE, Rv32, Bs, r(0x33, 0, 0x13)),
    insn("aes32dsi", E::ZKND, Rv32, Bs, r(0x33, 0, 0x15)),
    insn("aes32dsmi", E::ZKND, Rv32, Bs, r(0x33, 0, 0x17)),
    insn("aes64es", E::ZKNE, Rv64, Rrr, r(0x33, 0, 0x19)),
    insn("aes64esm", E::ZKNE, Rv64, Rrr, r(0x33, 0, 0x1b)),
    insn("aes64ds", E::ZKND, Rv64, Rrr, r(0x33, 0, 0x1d)),
    insn("aes64dsm", E::ZKND, Rv64, Rrr, r(0x33, 0, 0x1f)),
    insn("aes64ks2", KND_KNE, Rv64, Rrr, r(0x33, 0, 0x3f)),
    insn("aes64im", E::ZKND, Rv64, Rr, i(0x13, 1, 0x300)),
    insn("aes64ks1i", KND_KNE, Rv64, Rnum, i(0x13, 1, 0x310)),
    // SHA-2.
    insn("sha256sum0", E::ZKNH, Both, Rr, i(0x13, 1, 0x100)),
    insn("sha256sum1", E::ZKNH, Both, Rr, i(0x13, 1, 0x101)),
    insn("sha256sig0", E::ZKNH, Both, Rr, i(0x13, 1, 0x102)),
    insn("sha256sig1", E::ZKNH, Both, Rr, i(0x13, 1, 0x103)),
    insn("sha512sum0r", E::ZKNH, Rv32, Rrr, r(0x33, 0, 0x28)),
    insn("sha512sum1r", E::ZKNH, Rv32, Rrr, r(0x33, 0, 0x29)),
    insn("sha512sig0l", E::ZKNH, Rv32, Rrr, r(0x33, 0, 0x2a)),
    insn("sha512sig0h", E::ZKNH, Rv32, Rrr, r(0x33, 0, 0x2e)),
    insn("sha512sig1l", E::ZKNH, Rv32, Rrr, r(0x33, 0, 0x2b)),
    insn("sha512sig1h", E::ZKNH, Rv32, Rrr, r(0x33, 0, 0x2f)),
    insn("sha512sum0", E::ZKNH, Rv64, Rr, i(0x13, 1, 0x104)),
    insn("sha512sum1", E::ZKNH, Rv64, Rr, i(0x13, 1, 0x105)),
    insn("sha512sig0", E::ZKNH, Rv64, Rr, i(0x13, 1, 0x106)),
    insn("sha512sig1", E::ZKNH, Rv64, Rr, i(0x13, 1, 0x107)),
    // ShangMi.
    insn("sm4ed", E::ZKSED, Both, Bs, r(0x33, 0, 0x18)),
    insn("sm4ks", E::ZKSED, Both, Bs, r(0x33, 0, 0x1a)),
    insn("sm3p0", E::ZKSH, Both, Rr, i(0x13, 1, 0x108)),
    insn("sm3p1", E::ZKSH, Both, Rr, i(0x13, 1, 0x109)),
];

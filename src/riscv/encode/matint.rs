//! Constant materialisation for `li` (and `la` of a constant), following
//! LLVM's `RISCVMatInt::generateInstSeq`, including the Zba, Zbb and Zbs
//! forms it uses when those extensions are enabled.

use super::{Extensions, Xlen, enc_i, enc_r};

/// The features that change the sequence.
#[derive(Clone, Copy)]
struct Features {
    rv64: bool,
    zba: bool,
    zbb: bool,
    zbs: bool,
    zbkb: bool,
}

/// One step of a constant-materialization sequence.  Every step but the
/// first reads the register the previous step wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatOp {
    Lui(i64),
    Addi(i64),
    Addiw(i64),
    Slli(u32),
    SlliUw(u32),
    Srli(u32),
    Xori(i64),
    Bseti(u32),
    Bclri(u32),
    Rori(u32),
    /// `add.uw rd, rd, zero`.
    ZextW,
    /// `sh{1,2,3}add rd, rd, rd`.
    Shadd(u32),
    /// `pack rd, rd, rd`.
    Pack,
}

type Sequence = Vec<MatOp>;

/// Expand a constant exactly like LLVM; the words load `value` into `reg`.
pub(super) fn load_const_ops(reg: u8, value: i64, xlen: Xlen, extensions: Extensions) -> Vec<u32> {
    let value = match xlen {
        Xlen::X32 => value as i32 as i64,
        Xlen::X64 => value,
    };
    let features = Features {
        rv64: xlen == Xlen::X64,
        zba: extensions.contains(Extensions::ZBA),
        zbb: extensions.contains(Extensions::ZBB),
        zbs: extensions.contains(Extensions::ZBS),
        zbkb: extensions.contains(Extensions::ZBKB),
    };
    let mut source = 0u8;
    mat_sequence(value, features)
        .into_iter()
        .map(|op| {
            let rd = u32::from(reg);
            let word = match op {
                MatOp::Lui(imm) => (((imm as u32) & 0xfffff) << 12) | (rd << 7) | 0x37,
                MatOp::Addi(imm) => enc_i(0x13, 0, reg, source, imm as i32),
                MatOp::Addiw(imm) => enc_i(0x1b, 0, reg, source, imm as i32),
                MatOp::Slli(shift) => enc_i(0x13, 1, reg, source, shift as i32),
                MatOp::SlliUw(shift) => enc_i(0x1b, 1, reg, source, 0x080 | shift as i32),
                MatOp::Srli(shift) => enc_i(0x13, 5, reg, source, shift as i32),
                MatOp::Xori(imm) => enc_i(0x13, 4, reg, source, imm as i32),
                MatOp::Bseti(bit) => enc_i(0x13, 1, reg, source, 0x280 | bit as i32),
                MatOp::Bclri(bit) => enc_i(0x13, 1, reg, source, 0x480 | bit as i32),
                MatOp::Rori(shift) => enc_i(0x13, 5, reg, source, 0x600 | shift as i32),
                MatOp::ZextW => enc_r(0x3b, 0, 0x04, reg, source, 0),
                MatOp::Pack => enc_r(0x33, 4, 0x04, reg, source, source),
                MatOp::Shadd(n) => enc_r(0x33, 2 * n, 0x10, reg, source, source),
            };
            source = reg;
            word
        })
        .collect()
}

fn is_int(value: i64, bits: u32) -> bool {
    let min = -(1i64 << (bits - 1));
    let max = (1i64 << (bits - 1)) - 1;
    (min..=max).contains(&value)
}

fn is_uint32(value: u64) -> bool {
    value <= u64::from(u32::MAX)
}

fn sign_extend_12(value: i64) -> i64 {
    ((value & 0xfff) ^ 0x800) - 0x800
}

/// LLVM's `generateInstSeqImpl`.
fn mat_impl(value: i64, f: Features, seq: &mut Sequence) {
    // A single bit that LUI/ADDI cannot make.
    if f.zbs && (value as u64).is_power_of_two() && (!is_int(value, 32) || value == 0x800) {
        seq.push(MatOp::Bseti(value.trailing_zeros()));
        return;
    }
    if is_int(value, 32) {
        let hi20 = ((value + 0x800) >> 12) & 0xfffff;
        let lo12 = sign_extend_12(value);
        if hi20 != 0 {
            seq.push(MatOp::Lui(hi20));
        }
        if lo12 != 0 || hi20 == 0 {
            // ADDIW only where ADDI would not give the sign-extended
            // 32-bit result.
            let lui_result = (((hi20 << 12) as u32) as i32) as i64;
            let needs_w = f.rv64 && hi20 != 0 && !is_int(lui_result + lo12, 32);
            seq.push(if needs_w {
                MatOp::Addiw(lo12)
            } else {
                MatOp::Addi(lo12)
            });
        }
        return;
    }

    // Process the constant from the least significant bits, emitting from
    // the most significant: remove the low 12 bits, shift out trailing
    // zeros, materialize the rest, then shift back and add.
    let lo12 = sign_extend_12(value);
    let mut rest = (value as u64).wrapping_sub(lo12 as u64) as i64;
    let mut shift = 0u32;
    let mut unsigned = false;
    if !is_int(rest, 32) {
        shift = (rest as u64).trailing_zeros();
        rest >>= shift;
        // Reduce the shift so the remainder can use LUI's zero low bits.
        if shift > 12 && !is_int(rest, 12) {
            let widened = (rest as u64) << 12;
            if is_int(widened as i64, 32) {
                shift -= 12;
                rest = widened as i64;
            } else if is_uint32(widened) && f.zba {
                // LUI, then SLLI.UW clears the upper 32 set bits.
                shift -= 12;
                rest = (widened | (0xffff_ffff << 32)) as i64;
                unsigned = true;
            }
        }
        // A uint32 that is not an int32: LUI/ADDI, then SLLI.UW.
        if is_uint32(rest as u64) && !is_int(rest, 32) && f.zba {
            rest = ((rest as u64) | (0xffff_ffff << 32)) as i64;
            unsigned = true;
        }
    }
    mat_impl(rest, f, seq);
    if shift != 0 {
        seq.push(if unsigned {
            MatOp::SlliUw(shift)
        } else {
            MatOp::Slli(shift)
        });
    }
    if lo12 != 0 {
        seq.push(MatOp::Addi(lo12));
    }
}

/// LLVM's `generateInstSeqLeadingZeros`: materialise a shifted-up copy of a
/// positive constant and shift it back down.  `best` is only replaced by a
/// strictly shorter sequence (or filled when empty).
fn mat_leading_zeros(value: u64, f: Features, best: &mut Sequence) {
    let leading = value.leading_zeros();
    let ones = if leading == 0 {
        0
    } else {
        u64::MAX >> (64 - leading)
    };
    // Shift the constant up and fill the vacated bits with ones, then with
    // zeros; a final SRLI restores it.
    let mut shifted = (value << leading) | ones;
    let mut candidate = Sequence::new();
    for round in 0..2 {
        if round == 1 {
            shifted &= !ones;
            candidate.clear();
        }
        mat_impl(shifted as i64, f, &mut candidate);
        if candidate.len() + 1 < best.len() || best.is_empty() {
            let mut taken = candidate.clone();
            taken.push(MatOp::Srli(leading));
            *best = taken;
        }
    }
    // Exactly 32 leading zeros: fill with ones and finish with `zext.w`.
    if leading == 32 && f.zba {
        let filled = value | (u64::MAX << 32);
        candidate.clear();
        mat_impl(filled as i64, f, &mut candidate);
        if candidate.len() + 1 < best.len() {
            candidate.push(MatOp::ZextW);
            *best = candidate;
        }
    }
}

/// LLVM's `extractRotateInfo`: the rotate amount that turns the constant
/// into a small negative immediate, or zero.
fn rotate_info(value: i64) -> u32 {
    let bits = value as u64;
    let leading_ones = bits.leading_ones();
    let trailing_ones = bits.trailing_ones();
    if trailing_ones > 0 && trailing_ones < 64 && leading_ones + trailing_ones > 64 - 12 {
        return 64 - trailing_ones;
    }
    let upper_trailing_ones = ((bits >> 32) as u32).trailing_ones();
    let lower_leading_ones = (bits as u32).leading_ones();
    if upper_trailing_ones < 32 && upper_trailing_ones + lower_leading_ones > 64 - 12 {
        return 32 - upper_trailing_ones;
    }
    0
}

/// LLVM's `generateInstSeq`.
fn mat_sequence(value: i64, f: Features) -> Sequence {
    let mut seq = Sequence::new();
    mat_impl(value, f, &mut seq);

    // With non-zero low bits and trailing zeros, try materializing the
    // shifted-down constant and restoring the zeros with a final SLLI.
    if (value & 0xfff) != 0 && (value & 1) == 0 && seq.len() >= 2 {
        let zeros = (value as u64).trailing_zeros();
        let shifted = value >> zeros;
        let compressible = is_int(shifted, 6);
        let mut candidate = Sequence::new();
        mat_impl(shifted, f, &mut candidate);
        if candidate.len() + 1 < seq.len() || (compressible && candidate.len() + 1 == seq.len()) {
            candidate.push(MatOp::Slli(zeros));
            seq = candidate;
        }
    }
    if seq.len() <= 2 {
        return seq;
    }

    // Low 13 bits like 0x17ff: add 1 to reach 0x1800, subtract it at the end.
    if (value & 0xfff) != 0 && (value & 0x1800) == 0x1000 {
        let imm12 = -(0x800 - (value & 0xfff));
        let adjusted = value.wrapping_sub(imm12);
        let mut candidate = Sequence::new();
        mat_impl(adjusted, f, &mut candidate);
        if candidate.len() + 1 < seq.len() {
            candidate.push(MatOp::Addi(imm12));
            seq = candidate;
        }
    }

    if value > 0 && seq.len() > 2 {
        mat_leading_zeros(value as u64, f, &mut seq);
    }

    if value < 0 && seq.len() > 3 {
        let mut candidate = Sequence::new();
        mat_leading_zeros(!value as u64, f, &mut candidate);
        if !candidate.is_empty() && candidate.len() + 1 < seq.len() {
            candidate.push(MatOp::Xori(-1));
            seq = candidate;
        }
    }

    // Zbkb: both halves equal, so materialise one and PACK it with itself.
    if seq.len() > 2 && f.zbkb {
        let lo = i64::from(value as i32);
        if value as u32 == (value >> 32) as u32 {
            let mut candidate = Sequence::new();
            mat_impl(lo, f, &mut candidate);
            if candidate.len() + 1 < seq.len() {
                candidate.push(MatOp::Pack);
                seq = candidate;
            }
        }
    }

    // Zbs: patch single bits with BCLRI/BSETI.
    if seq.len() > 2 && f.zbs {
        // LLVM measures the BCLRI fix-up against the sequence after the
        // `addi 1; slli N` fold, and everything else before it.
        let foldable = usize::from(is_foldable(&seq));
        let (opcode, new_value) = if value < 0 {
            (MatOp::Bclri(31), value | 0x8000_0000)
        } else {
            (MatOp::Bseti(31), value & !0x8000_0000)
        };
        if is_int(new_value, 32) {
            let mut candidate = Sequence::new();
            mat_impl(new_value, f, &mut candidate);
            candidate.push(opcode);
            if candidate.len() < seq.len() {
                seq = candidate;
            }
        }

        // Fix up the upper half of a sign-extended low half bit by bit, with
        // the low half as is or with its top bit flipped (and restored by
        // one more BSETI/BCLRI).
        let hi = (value >> 32) as u32;
        for flip in [false, true] {
            let lo = if flip {
                (value as i32 ^ i32::MIN) as i64
            } else {
                i64::from(value as i32)
            };
            let mut candidate = Sequence::new();
            // An empty low half needs no setup: the first BSETI reads x0.
            if lo != 0 {
                mat_impl(lo, f, &mut candidate);
            }
            let extra = usize::from(flip);
            let set = if lo >= 0 && candidate.len() + extra + (hi.count_ones() as usize) < seq.len()
            {
                Some(true)
            } else if lo < 0
                && candidate.len() + extra + ((!hi).count_ones() as usize) < seq.len() - foldable
            {
                Some(false)
            } else {
                None
            };
            let Some(set) = set else { continue };
            if flip {
                // A positive flipped half had bit 31 set, a negative one
                // had it clear.
                candidate.push(if lo >= 0 {
                    MatOp::Bseti(31)
                } else {
                    MatOp::Bclri(31)
                });
            }
            for bit in 0..32 {
                if ((hi >> bit) & 1 == 1) == set {
                    candidate.push(if set {
                        MatOp::Bseti(bit + 32)
                    } else {
                        MatOp::Bclri(bit + 32)
                    });
                }
            }
            seq = candidate;
        }
    }

    // Zbs: a single bit minus a little (a plus-a-little constant is the
    // BSETI case above).
    if seq.len() > 2 && f.zbs {
        let lo12 = sign_extend_12(value);
        let rest = (value as u64).wrapping_sub(lo12 as u64);
        if lo12 < 0 && rest.is_power_of_two() && !is_int(rest as i64, 32) {
            let candidate = vec![MatOp::Bseti(rest.trailing_zeros()), MatOp::Addi(lo12)];
            if candidate.len() < seq.len() {
                seq = candidate;
            }
        }
    }

    // Zba: a multiple of 3, 5 or 9 is a smaller constant plus a shift-add.
    if seq.len() > 2 && f.zba {
        let divisor = [(3i64, 1u32), (5, 2), (9, 3)]
            .into_iter()
            .find(|(d, _)| value % d == 0 && is_int(value / d, 32));
        if let Some((divisor, n)) = divisor {
            let mut candidate = Sequence::new();
            mat_impl(value / divisor, f, &mut candidate);
            if candidate.len() + 1 < seq.len() {
                candidate.push(MatOp::Shadd(n));
                seq = candidate;
            }
        } else {
            // LUI + SH*ADD + ADDI.
            let hi52 = (value as u64).wrapping_add(0x800) & !0xfff;
            let hi52 = hi52 as i64;
            let lo12 = sign_extend_12(value);
            let divisor = [(3i64, 1u32), (5, 2), (9, 3)]
                .into_iter()
                .find(|(d, _)| is_int(hi52 / d, 32) && hi52 % d == 0);
            if let Some((divisor, n)) = divisor {
                let mut candidate = Sequence::new();
                mat_impl(hi52 / divisor, f, &mut candidate);
                if candidate.len() + 2 < seq.len() {
                    candidate.push(MatOp::Shadd(n));
                    candidate.push(MatOp::Addi(lo12));
                    seq = candidate;
                }
            }
        }
    }

    // Zbb: a small negative immediate rotated into place.
    if seq.len() > 2 && f.zbb {
        let rotate = rotate_info(value);
        if rotate != 0 {
            let imm = value.rotate_left(rotate);
            seq = vec![MatOp::Addi(imm), MatOp::Rori(rotate)];
        }
    }
    // `addi rd, x0, 1; slli rd, rd, N` is `bseti rd, x0, N`.
    if f.zbs
        && is_foldable(&seq)
        && let MatOp::Slli(bit) = seq[1]
    {
        seq.remove(0);
        seq[0] = MatOp::Bseti(bit);
    }
    seq
}

fn is_foldable(seq: &[MatOp]) -> bool {
    matches!(seq, [MatOp::Addi(1), MatOp::Slli(_), ..])
}

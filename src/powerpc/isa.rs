//! The table-driven part of the instruction encoder.
//!
//! `table.txt` lists the instructions that have a plain field layout: the
//! mnemonic, the opcode word with all operand bits clear, the number of
//! required operands and, per operand, the bit segments it occupies, its
//! accepted range and its step, a flag for condition register names and the
//! value of an operand left out.  It was derived from LLVM's own
//! disassembler and assembler (see `tools/ppc_table/README.md`, which also
//! explains every column): the disassembler was swept over the opcode space
//! to find the mnemonics, flipping instruction bits showed which bits each
//! operand occupies, and the assembler was probed for the accepted range and
//! step of every operand.  `table_prefixed.txt` has the 8-byte Power10
//! prefixed instructions (64-bit opcodes) and `table_extra.txt` hand-written
//! entries in the same format; later files override earlier ones.

use std::collections::HashMap;
use std::sync::OnceLock;

/// A run of operand bits stored in the instruction word.
#[derive(Debug, Clone, Copy)]
pub struct Segment {
    /// Position of the least significant bit in the word (LSB = 0).
    shift: u8,
    width: u8,
    /// Position of the segment's least significant bit in the operand value.
    out: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Plain,
    /// Displacement of a `disp(base)` operand.
    Disp,
    /// Base register of a `disp(base)` operand.
    Base,
}

#[derive(Debug, Clone)]
pub struct OperandSpec {
    segments: Vec<Segment>,
    pub lo: i64,
    pub hi: i64,
    pub step: i64,
    pub slot: Slot,
    /// Subtracted from the value before it is split into segments.
    bias: i64,
    /// The value LLVM uses when an optional operand is left out.
    pub default: i64,
    /// Whether a condition register name (`cr1`, `lt`, ...) is accepted.
    pub cr: bool,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub opcode: u64,
    /// Number of leading syntactic operands that are mandatory.
    pub required: usize,
    pub operands: Vec<OperandSpec>,
}

impl OperandSpec {
    /// Whether this is the `R` (PC-relative) bit of a prefixed instruction.
    pub fn is_r_bit(&self) -> bool {
        matches!(self.segments.as_slice(), [seg] if seg.shift == 52 && seg.width == 1)
    }

    /// Scatter `value` into the instruction word.
    pub fn place(&self, value: i64) -> u64 {
        let value = value - self.bias;
        let mut word = 0u64;
        for seg in &self.segments {
            let mask = (1u64 << seg.width) - 1;
            let bits = ((value >> seg.out) as u64) & mask;
            word |= bits << seg.shift;
        }
        word
    }
}

/// The table files, in order: later lines override earlier ones.
const TABLE_FILES: [&str; 3] = [
    include_str!("table.txt"),
    include_str!("table_prefixed.txt"),
    include_str!("table_extra.txt"),
];

fn table() -> &'static HashMap<&'static str, Entry> {
    static TABLE: OnceLock<HashMap<&'static str, Entry>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut map = HashMap::new();
        for text in TABLE_FILES {
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                if let Some((name, entry)) = parse_line(line) {
                    map.insert(name, entry);
                }
            }
        }
        map
    })
}

fn parse_line(line: &'static str) -> Option<(&'static str, Entry)> {
    let mut parts = line.split_whitespace();
    let name = parts.next()?;
    let opcode = u64::from_str_radix(parts.next()?, 16).ok()?;
    let required = parts.next()?.parse().ok()?;
    let mut operands = Vec::new();
    for part in parts {
        let mut fields = part.split('/');
        let segments = fields
            .next()?
            .split(',')
            .map(|seg| {
                let mut n = seg.split('.');
                Some(Segment {
                    shift: n.next()?.parse().ok()?,
                    width: n.next()?.parse().ok()?,
                    out: n.next()?.parse().ok()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let lo = fields.next()?.parse().ok()?;
        let hi = fields.next()?.parse().ok()?;
        let step = fields.next()?.parse().ok()?;
        let kind = fields.next()?;
        let slot = match kind.as_bytes().first()? {
            b'd' => Slot::Disp,
            b'b' => Slot::Base,
            _ => Slot::Plain,
        };
        // A trailing `c` marks operands that accept condition register names.
        let cr = kind.ends_with('c');
        let bias = match fields.next() {
            Some(bias) => bias.parse().ok()?,
            None => 0,
        };
        let default = match fields.next() {
            Some(default) => default.parse().ok()?,
            None => 0,
        };
        operands.push(OperandSpec {
            segments,
            lo,
            hi,
            step,
            slot,
            bias,
            default,
            cr,
        });
    }
    let mut entry = Entry {
        opcode,
        required,
        operands,
    };
    // The trailing `R` operand of prefixed loads, stores and `paddi` is
    // optional.
    if is_prefixed(&entry) && entry.operands.last().is_some_and(OperandSpec::is_r_bit) {
        entry.required -= 1;
    }
    Some((name, entry))
}

/// Whether the entry is a Power10 prefixed (8-byte) instruction.
pub fn is_prefixed(entry: &Entry) -> bool {
    entry.opcode >> 58 == 1
}

/// Look up a mnemonic in the table.
pub fn lookup(mnemonic: &str) -> Option<&'static Entry> {
    table().get(mnemonic)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A malformed table line would silently drop an instruction.
    #[test]
    fn every_table_line_parses() {
        let mut count = 0;
        for text in TABLE_FILES {
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                let (name, entry) =
                    parse_line(line).unwrap_or_else(|| panic!("table line does not parse: {line}"));
                assert!(entry.required <= entry.operands.len(), "{name}");
                count += 1;
            }
        }
        assert!(count > 1500, "only {count} table lines");
    }
}

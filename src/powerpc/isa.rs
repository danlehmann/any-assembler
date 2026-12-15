//! The table-driven part of the instruction encoder.
//!
//! `table.txt` lists the instructions that have a plain field layout: the
//! mnemonic, the opcode word with all operand bits clear, the number of
//! required operands and, per operand, the bit segments it occupies, its
//! accepted range and its step.  It was derived from LLVM's own
//! disassembler and assembler (see `tools/gen_powerpc_table.md`).
//! `table_extra.txt` has hand-written entries in the same format.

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
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub opcode: u32,
    /// Number of leading syntactic operands that are mandatory.
    pub required: usize,
    pub operands: Vec<OperandSpec>,
}

impl OperandSpec {
    /// Scatter `value` into the instruction word.
    pub fn place(&self, value: i64) -> u32 {
        let value = value - self.bias;
        let mut word = 0u32;
        for seg in &self.segments {
            let mask = (1u64 << seg.width) - 1;
            let bits = ((value >> seg.out) as u64) & mask;
            word |= (bits as u32) << seg.shift;
        }
        word
    }
}

fn table() -> &'static HashMap<&'static str, Entry> {
    static TABLE: OnceLock<HashMap<&'static str, Entry>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut map = HashMap::new();
        for text in [include_str!("table.txt"), include_str!("table_extra.txt")] {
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
    let opcode = u32::from_str_radix(parts.next()?, 16).ok()?;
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
        let slot = match fields.next()? {
            "d" => Slot::Disp,
            "b" => Slot::Base,
            _ => Slot::Plain,
        };
        let bias = match fields.next() {
            Some(bias) => bias.parse().ok()?,
            None => 0,
        };
        operands.push(OperandSpec {
            segments,
            lo,
            hi,
            step,
            slot,
            bias,
        });
    }
    Some((
        name,
        Entry {
            opcode,
            required,
            operands,
        },
    ))
}

/// Look up a mnemonic in the table.
pub fn lookup(mnemonic: &str) -> Option<&'static Entry> {
    table().get(mnemonic)
}

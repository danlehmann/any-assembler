//! Helpers for placing fields into instruction words.
//!
//! Every encoding format in [`super::a32`] and [`super::thumb`] is a small
//! wrapper around a plain integer whose setters call [`put32`] / [`put16`]
//! with the field's position and width.  A value that does not fit its field
//! is a bug in the caller (user-facing range checks happen before encoding),
//! so it panics instead of being masked into a different instruction.

/// Replaces `width` bits of `word` starting at bit `lo` with `value`.
#[track_caller]
pub(super) const fn put32(word: u32, lo: u32, width: u32, value: u32) -> u32 {
    assert!(width < 32 && lo + width <= 32, "field exceeds 32-bit word");
    assert!(value >> width == 0, "field value out of range");
    (word & !(((1u32 << width) - 1) << lo)) | (value << lo)
}

/// Like [`put32`] for 16-bit Thumb words.
#[track_caller]
pub(super) const fn put16(word: u16, lo: u32, width: u32, value: u32) -> u16 {
    assert!(lo + width <= 16, "field exceeds 16-bit word");
    put32(word as u32, lo, width, value) as u16
}

/// Splits a memory offset into its add/subtract bit and magnitude.
///
/// The parser represents `#-0` (which LLVM encodes as "subtract zero", U=0)
/// as `i32::MIN`, the same sentinel LLVM uses, so that value is "subtract 0"
/// rather than a magnitude of 2^31.
pub(super) const fn split_offset(offset: i32) -> (bool, u32) {
    if offset == i32::MIN {
        (false, 0)
    } else {
        (offset >= 0, offset.unsigned_abs())
    }
}

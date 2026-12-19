//! RISC-V target types: ISA extension sets and the RISC-V target.

use crate::target::Xlen;

/// RISC-V ISA extensions.
///
/// The base integer ISA (`I`) is always present; extensions are additive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extensions(u128);

impl Default for Extensions {
    fn default() -> Self {
        Self::I
    }
}

impl Extensions {
    pub const I: Self = Self(1 << 0);
    pub const M: Self = Self(1 << 1);
    pub const A: Self = Self(1 << 2);
    pub const F: Self = Self(1 << 3);
    pub const D: Self = Self(1 << 4);
    pub const C: Self = Self(1 << 5);
    pub const ZICSR: Self = Self(1 << 6);
    pub const ZIFENCEI: Self = Self(1 << 7);
    /// Integer subset of `C`: `Zca` enables the same integer `c.*` mnemonics
    /// as `C` (the floating-point ones need `Zcf`/`Zcd`, or `C` with `F`/`D`).
    pub const ZCA: Self = Self(1 << 8);
    /// Multiplication subset of `M` (no division or remainder).
    pub const ZMMUL: Self = Self(1 << 9);
    /// Atomic memory operations subset of `A` (`amo*`).
    pub const ZAAMO: Self = Self(1 << 10);
    /// Load-reserved/store-conditional subset of `A` (`lr.*`, `sc.*`).
    pub const ZALRSC: Self = Self(1 << 11);

    // Vector.
    //
    // Allocated upward from the first bit above the base extensions.
    /// The vector extension; implies `Zve64d` and `Zvl128b`.
    pub const V: Self = Self(1 << 12);
    /// Embedded vector, 32-bit integer elements; implies `Zvl32b`.
    pub const ZVE32X: Self = Self(1 << 13);
    /// Embedded vector with single-precision floats; implies `Zve32x` and `F`.
    pub const ZVE32F: Self = Self(1 << 14);
    /// Embedded vector, 64-bit integer elements; implies `Zve32x` and `Zvl64b`.
    pub const ZVE64X: Self = Self(1 << 15);
    /// Embedded vector with 64-bit integers and single-precision floats; implies `Zve64x` and `Zve32f`.
    pub const ZVE64F: Self = Self(1 << 16);
    /// Embedded vector with double-precision floats; implies `Zve64f` and `D`.
    pub const ZVE64D: Self = Self(1 << 17);
    /// Minimum vector register length of 32 bits; implies the next smaller `Zvl*b`.
    pub const ZVL32B: Self = Self(1 << 18);
    /// Minimum vector register length of 64 bits; implies the next smaller `Zvl*b`.
    pub const ZVL64B: Self = Self(1 << 19);
    /// Minimum vector register length of 128 bits; implies the next smaller `Zvl*b`.
    pub const ZVL128B: Self = Self(1 << 20);
    /// Minimum vector register length of 256 bits; implies the next smaller `Zvl*b`.
    pub const ZVL256B: Self = Self(1 << 21);
    /// Minimum vector register length of 512 bits; implies the next smaller `Zvl*b`.
    pub const ZVL512B: Self = Self(1 << 22);
    /// Minimum vector register length of 1024 bits; implies the next smaller `Zvl*b`.
    pub const ZVL1024B: Self = Self(1 << 23);
    /// Minimum vector register length of 2048 bits; implies the next smaller `Zvl*b`.
    pub const ZVL2048B: Self = Self(1 << 24);
    /// Minimum vector register length of 4096 bits; implies the next smaller `Zvl*b`.
    pub const ZVL4096B: Self = Self(1 << 25);
    /// Minimum vector register length of 8192 bits; implies the next smaller `Zvl*b`.
    pub const ZVL8192B: Self = Self(1 << 26);
    /// Minimum vector register length of 16384 bits; implies the next smaller `Zvl*b`.
    pub const ZVL16384B: Self = Self(1 << 27);
    /// Minimum vector register length of 32768 bits; implies the next smaller `Zvl*b`.
    pub const ZVL32768B: Self = Self(1 << 28);
    /// Minimum vector register length of 65536 bits; implies the next smaller `Zvl*b`.
    pub const ZVL65536B: Self = Self(1 << 29);
    /// Half-precision vector floats; implies `Zvfhmin` and `Zfhmin`.
    pub const ZVFH: Self = Self(1 << 30);
    /// Half-precision vector conversions; implies `Zve32f`.
    pub const ZVFHMIN: Self = Self(1 << 31);
    /// BF16 vector conversions; implies `Zve32f`.
    pub const ZVFBFMIN: Self = Self(1 << 32);
    /// BF16 widening multiply-accumulate; implies `Zvfbfmin` and `Zfbfmin`.
    pub const ZVFBFWMA: Self = Self(1 << 33);
    /// Vector basic bit-manipulation; implies `Zvkb`.
    pub const ZVBB: Self = Self(1 << 34);
    /// Vector carryless multiply; implies `Zve64x`.
    pub const ZVBC: Self = Self(1 << 35);
    /// Vector cryptography bit-manipulation; implies `Zve32x`.
    pub const ZVKB: Self = Self(1 << 36);
    /// Vector GCM/GMAC; implies `Zve32x`.
    pub const ZVKG: Self = Self(1 << 37);
    /// Vector AES block cipher; implies `Zve32x`.
    pub const ZVKNED: Self = Self(1 << 38);
    /// Vector SHA-2 (32-bit); implies `Zve32x`.
    pub const ZVKNHA: Self = Self(1 << 39);
    /// Vector SHA-2 (32 and 64-bit); implies `Zve64x`.
    pub const ZVKNHB: Self = Self(1 << 40);
    /// Vector SM4 block cipher; implies `Zve32x`.
    pub const ZVKSED: Self = Self(1 << 41);
    /// Vector SM3 hash; implies `Zve32x`.
    pub const ZVKSH: Self = Self(1 << 42);
    /// Vector data-independent execution latency.
    pub const ZVKT: Self = Self(1 << 43);

    // Floating point.
    //
    // These use the high bits so that they cannot collide with the
    // constants other extension groups add above.
    /// Quad-precision floating point (`Q`); implies `D`.
    pub const Q: Self = Self(1 << 48);
    /// Half-precision floating point; implies `Zfhmin`.
    pub const ZFH: Self = Self(1 << 49);
    /// Half-precision loads, stores, moves and conversions; implies `F`.
    pub const ZFHMIN: Self = Self(1 << 50);
    /// Additional floating-point instructions; implies `F`.
    pub const ZFA: Self = Self(1 << 51);
    /// BF16 conversions (`fcvt.bf16.s`, `fcvt.s.bf16`); implies `F`.
    pub const ZFBFMIN: Self = Self(1 << 52);
    /// Single-precision floating point in integer registers; implies `Zicsr`.
    pub const ZFINX: Self = Self(1 << 53);
    /// Double-precision floating point in integer registers; implies `Zfinx`.
    pub const ZDINX: Self = Self(1 << 54);
    /// Half-precision floating point in integer registers; implies `Zhinxmin`.
    pub const ZHINX: Self = Self(1 << 55);
    /// Half-precision conversions in integer registers; implies `Zfinx`.
    pub const ZHINXMIN: Self = Self(1 << 56);
    /// Compressed single-precision loads/stores (RV32 only); implies `Zca` and `F`.
    pub const ZCF: Self = Self(1 << 57);
    /// Compressed double-precision loads/stores; implies `Zca` and `D`.
    pub const ZCD: Self = Self(1 << 58);
    // Scalar extensions.  Bits count down from the top of the range; the
    // floating-point extensions are allocated upwards from the bottom.
    // Names, implications and conflicts live in `crate::riscv::scalar_ext`.
    /// RV32E/RV64E: only `x0`-`x15` exist.
    pub const E: Self = Self(1 << 127);
    pub const ZBA: Self = Self(1 << 126);
    pub const ZBB: Self = Self(1 << 125);
    pub const ZBC: Self = Self(1 << 124);
    pub const ZBS: Self = Self(1 << 123);
    /// The `B` letter: Zba, Zbb and Zbs.
    pub const B: Self = Self(1 << 122);
    pub const ZBKB: Self = Self(1 << 121);
    pub const ZBKC: Self = Self(1 << 120);
    pub const ZBKX: Self = Self(1 << 119);
    pub const ZKND: Self = Self(1 << 118);
    pub const ZKNE: Self = Self(1 << 117);
    pub const ZKNH: Self = Self(1 << 116);
    pub const ZKSED: Self = Self(1 << 115);
    pub const ZKSH: Self = Self(1 << 114);
    pub const ZKR: Self = Self(1 << 113);
    pub const ZKT: Self = Self(1 << 112);
    pub const ZK: Self = Self(1 << 111);
    pub const ZKN: Self = Self(1 << 110);
    pub const ZKS: Self = Self(1 << 109);
    pub const ZICOND: Self = Self(1 << 108);
    pub const ZICBOM: Self = Self(1 << 107);
    pub const ZICBOP: Self = Self(1 << 106);
    pub const ZICBOZ: Self = Self(1 << 105);
    pub const ZIHINTPAUSE: Self = Self(1 << 104);
    pub const ZIHINTNTL: Self = Self(1 << 103);
    pub const ZAWRS: Self = Self(1 << 102);
    pub const ZACAS: Self = Self(1 << 101);
    pub const ZABHA: Self = Self(1 << 100);
    pub const ZIMOP: Self = Self(1 << 99);
    pub const ZCMOP: Self = Self(1 << 98);
    pub const ZCB: Self = Self(1 << 97);
    pub const ZCMP: Self = Self(1 << 96);
    pub const ZCMT: Self = Self(1 << 95);
    pub const ZCE: Self = Self(1 << 94);
    pub const ZICFISS: Self = Self(1 << 93);
    pub const ZICFILP: Self = Self(1 << 92);
    /// The hypervisor extension (`H`).
    pub const H: Self = Self(1 << 91);
    pub const SVINVAL: Self = Self(1 << 90);
    pub const SMRNMI: Self = Self(1 << 89);
    pub const ZILSD: Self = Self(1 << 88);
    pub const ZCLSD: Self = Self(1 << 87);
    pub const ZALASR: Self = Self(1 << 86);

    /// Every `Zvl*b` extension.
    const ZVL_ALL: Self = Self(0xfff << 18);

    /// The `G` shorthand: `IMAFD_Zicsr_Zifencei`.
    pub const G: Self = Self(
        Self::I.0
            | Self::M.0
            | Self::A.0
            | Self::F.0
            | Self::D.0
            | Self::ZICSR.0
            | Self::ZIFENCEI.0,
    );

    pub const fn empty() -> Self {
        Self(0)
    }

    /// The raw bit set, for the scalar-extension tables.
    pub(crate) const fn bits(self) -> u128 {
        self.0
    }

    pub(crate) const fn from_bits(bits: u128) -> Self {
        Self(bits)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether any extension in `other` is enabled.
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub fn insert(&mut self, other: Self) {
        self.0 |= other.0;
    }

    pub fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }

    /// Add the subsets and dependencies each enabled extension implies: `M`
    /// implies `Zmmul`, `C` implies `Zca`, `A` implies `Zaamo` and `Zalrsc`,
    /// and, for floating point, `D` implies `F`, `Q` implies `D`, `Zfh`
    /// implies `Zfhmin`, which (like `Zfa` and `Zfbfmin`) implies `F`, `Zdinx`
    /// and `Zhinxmin` imply `Zfinx`, `Zhinx` implies `Zhinxmin`, `F` and
    /// `Zfinx` imply `Zicsr`, and `Zcf`/`Zcd` imply `Zca` and `F`/`D`.  For
    /// vectors, `V` implies `Zve64d` and `Zvl128b`, `Zve64d` implies `Zve64f`
    /// and `D`, `Zve64f` implies `Zve64x` and `Zve32f`, `Zve32f` implies
    /// `Zve32x` and `F`, `Zvfh`/`Zvfhmin`/`Zvfbfmin` imply `Zve32f`, and the
    /// cryptography extensions imply `Zve32x` (`Zve64x` for `Zvbc` and
    /// `Zvknhb`), each `Zve*` its `Zvl*b`, and each `Zvl*b` the smaller ones.
    #[must_use]
    pub const fn with_implied(self) -> Self {
        let mut bits = self.0;
        // Vector.  Ordered from the most to the least dependent extension.
        if bits & Self::V.0 != 0 {
            bits |= Self::ZVE64D.0 | Self::ZVL128B.0;
        }
        if bits & Self::ZVFBFWMA.0 != 0 {
            bits |= Self::ZVFBFMIN.0 | Self::ZFBFMIN.0;
        }
        if bits & Self::ZVFH.0 != 0 {
            bits |= Self::ZVFHMIN.0 | Self::ZFHMIN.0;
        }
        if bits & (Self::ZVFHMIN.0 | Self::ZVFBFMIN.0) != 0 {
            bits |= Self::ZVE32F.0;
        }
        if bits & Self::ZVE64D.0 != 0 {
            bits |= Self::ZVE64F.0 | Self::D.0;
        }
        if bits & Self::ZVE64F.0 != 0 {
            bits |= Self::ZVE64X.0 | Self::ZVE32F.0;
        }
        if bits & Self::ZVE32F.0 != 0 {
            bits |= Self::ZVE32X.0 | Self::F.0;
        }
        if bits & (Self::ZVBC.0 | Self::ZVKNHB.0) != 0 {
            bits |= Self::ZVE64X.0;
        }
        if bits & Self::ZVE64X.0 != 0 {
            bits |= Self::ZVE32X.0 | Self::ZVL64B.0;
        }
        if bits & Self::ZVBB.0 != 0 {
            bits |= Self::ZVKB.0;
        }
        if bits
            & (Self::ZVKB.0
                | Self::ZVKG.0
                | Self::ZVKNED.0
                | Self::ZVKNHA.0
                | Self::ZVKSED.0
                | Self::ZVKSH.0)
            != 0
        {
            bits |= Self::ZVE32X.0;
        }
        if bits & Self::ZVE32X.0 != 0 {
            bits |= Self::ZVL32B.0;
        }
        if bits & Self::ZVL65536B.0 != 0 {
            bits |= Self::ZVL32768B.0;
        }
        if bits & Self::ZVL32768B.0 != 0 {
            bits |= Self::ZVL16384B.0;
        }
        if bits & Self::ZVL16384B.0 != 0 {
            bits |= Self::ZVL8192B.0;
        }
        if bits & Self::ZVL8192B.0 != 0 {
            bits |= Self::ZVL4096B.0;
        }
        if bits & Self::ZVL4096B.0 != 0 {
            bits |= Self::ZVL2048B.0;
        }
        if bits & Self::ZVL2048B.0 != 0 {
            bits |= Self::ZVL1024B.0;
        }
        if bits & Self::ZVL1024B.0 != 0 {
            bits |= Self::ZVL512B.0;
        }
        if bits & Self::ZVL512B.0 != 0 {
            bits |= Self::ZVL256B.0;
        }
        if bits & Self::ZVL256B.0 != 0 {
            bits |= Self::ZVL128B.0;
        }
        if bits & Self::ZVL128B.0 != 0 {
            bits |= Self::ZVL64B.0;
        }
        if bits & Self::ZVL64B.0 != 0 {
            bits |= Self::ZVL32B.0;
        }
        // Floating point.  Ordered from the most to the least dependent
        // extension, so a single pass reaches every implied one.
        if self.contains(Self::ZCD) {
            bits |= Self::ZCA.0 | Self::D.0;
        }
        if self.contains(Self::ZCF) {
            bits |= Self::ZCA.0 | Self::F.0;
        }
        if bits & Self::Q.0 != 0 {
            bits |= Self::D.0;
        }
        if bits & Self::D.0 != 0 {
            bits |= Self::F.0;
        }
        if bits & Self::ZFH.0 != 0 {
            bits |= Self::ZFHMIN.0;
        }
        if bits & (Self::ZFHMIN.0 | Self::ZFA.0 | Self::ZFBFMIN.0) != 0 {
            bits |= Self::F.0;
        }
        if bits & Self::ZHINX.0 != 0 {
            bits |= Self::ZHINXMIN.0;
        }
        if bits & (Self::ZDINX.0 | Self::ZHINXMIN.0) != 0 {
            bits |= Self::ZFINX.0;
        }
        if bits & (Self::F.0 | Self::ZFINX.0) != 0 {
            bits |= Self::ZICSR.0;
        }
        if self.contains(Self::M) {
            bits |= Self::ZMMUL.0;
        }
        if self.contains(Self::C) {
            bits |= Self::ZCA.0;
        }
        if self.contains(Self::A) {
            bits |= Self::ZAAMO.0 | Self::ZALRSC.0;
        }
        Self(bits).scalar_implied()
    }

    /// Whether `c.*` mnemonics are available (`C` or `Zca`).
    pub const fn has_compressed(self) -> bool {
        self.intersects(Self(Self::C.0 | Self::ZCA.0))
    }

    /// [`Self::with_implied`], plus the implications that depend on the
    /// address width: `C` with `D` implies `Zcd`, and `C` with `F` implies
    /// `Zcf` on RV32.  LLVM tests `Zcd`/`Zcf` (not `C`) when compressing, so
    /// `.option arch, -c` leaves the compressed FP forms available.
    #[must_use]
    pub const fn with_implied_for(self, xlen: Xlen) -> Self {
        let this = self.with_implied();
        let mut bits = this.0;
        if this.contains(Self::C) && this.contains(Self::D) {
            bits |= Self::ZCD.0;
        }
        if this.contains(Self::F)
            && (this.contains(Self::C) || this.contains(Self::ZCE))
            && matches!(xlen, Xlen::X32)
        {
            bits |= Self::ZCF.0;
        }
        Self(bits)
    }

    /// Whether `fld`/`fsd` have 16-bit forms: `D` with `Zcd`.
    pub const fn has_compressed_double(self) -> bool {
        self.contains(Self(Self::D.0 | Self::ZCD.0))
    }

    /// Whether `flw`/`fsw` have 16-bit forms (on RV32): `F` with `Zcf`.
    pub const fn has_compressed_single(self) -> bool {
        self.contains(Self(Self::F.0 | Self::ZCF.0))
    }

    /// The first pair of enabled extensions that cannot be combined, as LLVM
    /// words it, or `None`.  `F` (and everything that implies it) cannot
    /// be combined with `Zfinx` (and everything that implies it).
    pub fn conflict(self) -> Option<&'static str> {
        let with = self.with_implied();
        if with.contains(Self::F) && with.contains(Self::ZFINX) {
            return Some("'f' and 'zfinx' extensions are incompatible");
        }
        (with.intersects(Self::ZVL_ALL) && !with.contains(Self::ZVE32X))
            .then_some("'zvl*b' requires 'v' or 'zve*' extension to also be specified")
    }

    /// The first enabled floating-point extension whose requirement is not
    /// enabled (for example `Zcd` without `D`), as LLVM reports it, or `None`.
    pub fn missing_dependency(self) -> Option<String> {
        const REQUIRES: [(Extensions, Extensions, &str, &str); 14] = [
            (Extensions::D, Extensions::F, "d", "f"),
            (Extensions::Q, Extensions::D, "q", "d"),
            (Extensions::ZFH, Extensions::ZFHMIN, "zfh", "zfhmin"),
            (Extensions::ZFHMIN, Extensions::F, "zfhmin", "f"),
            (Extensions::ZFA, Extensions::F, "zfa", "f"),
            (Extensions::ZFBFMIN, Extensions::F, "zfbfmin", "f"),
            (Extensions::ZHINX, Extensions::ZHINXMIN, "zhinx", "zhinxmin"),
            (Extensions::ZHINXMIN, Extensions::ZFINX, "zhinxmin", "zfinx"),
            (Extensions::ZDINX, Extensions::ZFINX, "zdinx", "zfinx"),
            (Extensions::ZCD, Extensions::D, "zcd", "d"),
            (Extensions::ZCF, Extensions::F, "zcf", "f"),
            (Extensions::ZCD, Extensions::ZCA, "zcd", "zca"),
            (Extensions::ZCF, Extensions::ZCA, "zcf", "zca"),
            (Extensions::F, Extensions::ZICSR, "f", "zicsr"),
        ];
        // Vector extensions, with LLVM's wording.
        const VECTOR: &[(Extensions, Extensions, &str, &str)] = &[
            (Extensions::V, Extensions::ZVE64D, "v", "zve64d"),
            (Extensions::V, Extensions::ZVL128B, "v", "zvl128b"),
            (Extensions::ZVE64D, Extensions::ZVE64F, "zve64d", "zve64f"),
            (Extensions::ZVE64D, Extensions::D, "zve64d", "d"),
            (Extensions::ZVE64F, Extensions::ZVE64X, "zve64f", "zve64x"),
            (Extensions::ZVE64F, Extensions::ZVE32F, "zve64f", "zve32f"),
            (Extensions::ZVE32F, Extensions::ZVE32X, "zve32f", "zve32x"),
            (Extensions::ZVE32F, Extensions::F, "zve32f", "f"),
            (Extensions::ZVE64X, Extensions::ZVE32X, "zve64x", "zve32x"),
            (Extensions::ZVE64X, Extensions::ZVL64B, "zve64x", "zvl64b"),
            (Extensions::ZVE32X, Extensions::ZVL32B, "zve32x", "zvl32b"),
            (Extensions::ZVFH, Extensions::ZVFHMIN, "zvfh", "zvfhmin"),
            (Extensions::ZVFH, Extensions::ZFHMIN, "zvfh", "zfhmin"),
            (Extensions::ZVFHMIN, Extensions::ZVE32F, "zvfhmin", "zve32f"),
            (
                Extensions::ZVFBFMIN,
                Extensions::ZVE32F,
                "zvfbfmin",
                "zve32f",
            ),
            (
                Extensions::ZVFBFWMA,
                Extensions::ZVFBFMIN,
                "zvfbfwma",
                "zvfbfmin",
            ),
            (
                Extensions::ZVFBFWMA,
                Extensions::ZFBFMIN,
                "zvfbfwma",
                "zfbfmin",
            ),
            (Extensions::ZVBB, Extensions::ZVKB, "zvbb", "zvkb"),
            (Extensions::ZVBC, Extensions::ZVE64X, "zvbc", "zve64x"),
            (Extensions::ZVKNHB, Extensions::ZVE64X, "zvknhb", "zve64x"),
            (Extensions::ZVKB, Extensions::ZVE32X, "zvkb", "zve32x"),
            (Extensions::ZVKG, Extensions::ZVE32X, "zvkg", "zve32x"),
            (Extensions::ZVKNED, Extensions::ZVE32X, "zvkned", "zve32x"),
            (Extensions::ZVKNHA, Extensions::ZVE32X, "zvknha", "zve32x"),
            (Extensions::ZVKSED, Extensions::ZVE32X, "zvksed", "zve32x"),
            (Extensions::ZVKSH, Extensions::ZVE32X, "zvksh", "zve32x"),
            (Extensions::ZVL64B, Extensions::ZVL32B, "zvl64b", "zvl32b"),
            (Extensions::ZVL128B, Extensions::ZVL64B, "zvl128b", "zvl64b"),
            (
                Extensions::ZVL256B,
                Extensions::ZVL128B,
                "zvl256b",
                "zvl128b",
            ),
            (
                Extensions::ZVL512B,
                Extensions::ZVL256B,
                "zvl512b",
                "zvl256b",
            ),
            (
                Extensions::ZVL1024B,
                Extensions::ZVL512B,
                "zvl1024b",
                "zvl512b",
            ),
            (
                Extensions::ZVL2048B,
                Extensions::ZVL1024B,
                "zvl2048b",
                "zvl1024b",
            ),
            (
                Extensions::ZVL4096B,
                Extensions::ZVL2048B,
                "zvl4096b",
                "zvl2048b",
            ),
            (
                Extensions::ZVL8192B,
                Extensions::ZVL4096B,
                "zvl8192b",
                "zvl4096b",
            ),
            (
                Extensions::ZVL16384B,
                Extensions::ZVL8192B,
                "zvl16384b",
                "zvl8192b",
            ),
            (
                Extensions::ZVL32768B,
                Extensions::ZVL16384B,
                "zvl32768b",
                "zvl16384b",
            ),
            (
                Extensions::ZVL65536B,
                Extensions::ZVL32768B,
                "zvl65536b",
                "zvl32768b",
            ),
        ];
        for &(extension, required, name, required_name) in VECTOR {
            if self.contains(extension) && !self.contains(required) {
                return Some(format!(
                    "can't disable {required_name} extension; {name} extension requires \
                     {required_name} extension"
                ));
            }
        }
        for (extension, required, name, required_name) in REQUIRES {
            if self.contains(extension) && !self.contains(required) {
                return Some(format!("'{name}' requires '{required_name}'"));
            }
        }
        if let Some(message) = self.scalar_missing_dependency() {
            return Some(message);
        }
        (self.contains(Self::ZFINX) && !self.contains(Self::ZICSR))
            .then(|| "'zfinx' requires 'zicsr'".to_string())
    }

    /// Parse a single extension letter (`i`, `m`, `a`, `f`, `d`, `c`, `g`).
    pub fn from_letter(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'i' => Some(Self::I),
            'm' => Some(Self::M),
            'a' => Some(Self::A),
            'f' => Some(Self::F),
            'd' => Some(Self::D),
            'q' => Some(Self::Q),
            'v' => Some(Self::V),
            'c' => Some(Self::C),
            'g' => Some(Self::G),
            'e' => Some(Self::E),
            'b' => Some(Self::B),
            'h' => Some(Self::H),
            _ => None,
        }
    }

    /// `Zvkn`: `Zvkned`, `Zvknhb`, `Zvkb` and `Zvkt`.
    const fn zvkn() -> Self {
        Self(Self::ZVKNED.0 | Self::ZVKNHB.0 | Self::ZVKB.0 | Self::ZVKT.0)
    }

    /// `Zvks`: `Zvksed`, `Zvksh`, `Zvkb` and `Zvkt`.
    const fn zvks() -> Self {
        Self(Self::ZVKSED.0 | Self::ZVKSH.0 | Self::ZVKB.0 | Self::ZVKT.0)
    }

    /// `Zvl<N>b` for a power-of-two `N` from 32 to 65536.
    fn zvl_name(name: &str) -> Option<Self> {
        let bits: u32 = name.strip_prefix("zvl")?.strip_suffix('b')?.parse().ok()?;
        if !(32..=65536).contains(&bits) || !bits.is_power_of_two() {
            return None;
        }
        Some(Self(Self::ZVL32B.0 << (bits.trailing_zeros() - 5)))
    }

    /// Parse a named extension such as `zicsr` or `zifencei`.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "zicsr" => Some(Self::ZICSR),
            "zifencei" => Some(Self::ZIFENCEI),
            "zca" => Some(Self::ZCA),
            "zmmul" => Some(Self::ZMMUL),
            "zaamo" => Some(Self::ZAAMO),
            "zalrsc" => Some(Self::ZALRSC),
            "zfh" => Some(Self::ZFH),
            "zfhmin" => Some(Self::ZFHMIN),
            "zfa" => Some(Self::ZFA),
            "zfbfmin" => Some(Self::ZFBFMIN),
            "zfinx" => Some(Self::ZFINX),
            "zdinx" => Some(Self::ZDINX),
            "zhinx" => Some(Self::ZHINX),
            "zhinxmin" => Some(Self::ZHINXMIN),
            "zcf" => Some(Self::ZCF),
            "zcd" => Some(Self::ZCD),
            "zve32x" => Some(Self::ZVE32X),
            "zve32f" => Some(Self::ZVE32F),
            "zve64x" => Some(Self::ZVE64X),
            "zve64f" => Some(Self::ZVE64F),
            "zve64d" => Some(Self::ZVE64D),
            "zvfh" => Some(Self::ZVFH),
            "zvfhmin" => Some(Self::ZVFHMIN),
            "zvfbfmin" => Some(Self::ZVFBFMIN),
            "zvfbfwma" => Some(Self::ZVFBFWMA),
            "zvbb" => Some(Self::ZVBB),
            "zvbc" => Some(Self::ZVBC),
            "zvkb" => Some(Self::ZVKB),
            "zvkg" => Some(Self::ZVKG),
            "zvkned" => Some(Self::ZVKNED),
            "zvknha" => Some(Self::ZVKNHA),
            "zvknhb" => Some(Self::ZVKNHB),
            "zvksed" => Some(Self::ZVKSED),
            "zvksh" => Some(Self::ZVKSH),
            "zvkt" => Some(Self::ZVKT),
            "zvkn" => Some(Self::zvkn()),
            "zvknc" => Some(Self::zvkn() | Self::ZVBC),
            "zvkng" => Some(Self::zvkn() | Self::ZVKG),
            "zvks" => Some(Self::zvks()),
            "zvksc" => Some(Self::zvks() | Self::ZVBC),
            "zvksg" => Some(Self::zvks() | Self::ZVKG),
            _ if Self::zvl_name(name).is_some() => Self::zvl_name(name),
            _ => Self::scalar_from_name(name),
        }
    }

    /// Parse one extension name: a single letter or a multi-letter name.
    ///
    /// Extensions whose instructions (or register restrictions) this
    /// assembler does not implement are rejected rather than silently
    /// accepted, so code that relies on them cannot assemble differently
    /// from what a full assembler would produce.
    pub fn parse_one(name: &str) -> Result<Self, String> {
        let lower = name.to_ascii_lowercase();
        let mut chars = lower.chars();
        let known = match (chars.next(), chars.next()) {
            (Some(letter), None) => Self::from_letter(letter),
            _ => Self::from_name(&lower),
        };
        known.ok_or_else(|| format!("unknown RISC-V extension `{name}`"))
    }

    /// Parse a comma-separated extension list (`m,a,f`) or an ISA-style
    /// string (`imafdc_zicsr`). `i` is implied and added automatically, as
    /// are the subsets of the listed extensions (see [`Self::with_implied`]).
    pub fn parse_list(s: &str) -> Result<Self, String> {
        let s = s.trim();
        if s.is_empty() {
            return Err("extension list is empty".to_string());
        }

        let mut extensions = Self::I;
        let (mut explicit_i, mut explicit_e) = (false, false);
        let mut saw_extension = false;
        for part in s.split([',', '_']) {
            let part = part.trim();
            if part.is_empty() {
                return Err(format!(
                    "extension name missing after separator in `{s}`"
                ));
            }
            for (name, version) in parse_component(part)? {
                if name == "g" {
                    if saw_extension {
                        return Err(format!(
                            "invalid standard user-level extension `g` in `{s}`"
                        ));
                    }
                    if version.is_some() {
                        return Err(format!(
                            "version not supported for extension `g` in `{s}`"
                        ));
                    }
                }
                if let Some((major, minor)) = version
                    && let Some(expected) = expected_extension_version(&name)
                    && (major, minor) != expected
                {
                    return Err(format!(
                        "invalid arch name `{s}`: unsupported extension version `{major}p{minor}` for `{name}`"
                    ));
                }
                let parsed = Self::parse_one(&name)?;
                explicit_i |= parsed == Self::I;
                explicit_e |= parsed == Self::E;
                extensions.insert(parsed);
                saw_extension = true;
            }
        }
        if explicit_e && explicit_i {
            return Err("'e' and 'i' extensions are incompatible".to_string());
        }
        let extensions = extensions.with_implied();
        if let Some(message) = extensions.conflict() {
            return Err(message.to_string());
        }
        extensions.scalar_conflicts()?;
        Ok(extensions)
    }
}

/// Split an ISA-string component into extension names and their optional
/// version numbers.  Single-letter runs such as `i2p1m2p0` may give each
/// letter its own version; a multi-letter name starts at `z`, `s` or `x` and
/// takes the rest of the component.
fn parse_component(part: &str) -> Result<Vec<(String, Option<(u32, u32)>)>, String> {
    let lower = part.to_ascii_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if matches!(c, 'z' | 's' | 'x') {
            let rest: String = chars[i..].iter().collect();
            tokens.push(split_named_version(&rest)?);
            break;
        }
        if !c.is_ascii_alphabetic() {
            return Err(format!("invalid extension component `{part}`"));
        }
        i += 1;
        let mut major = String::new();
        while i < chars.len() && chars[i].is_ascii_digit() {
            major.push(chars[i]);
            i += 1;
        }
        let version = if major.is_empty() {
            None
        } else {
            let major = major
                .parse::<u32>()
                .map_err(|_| format!("invalid extension version in `{part}`"))?;
            if i < chars.len() && chars[i] == 'p' {
                i += 1;
                let mut minor = String::new();
                while i < chars.len() && chars[i].is_ascii_digit() {
                    minor.push(chars[i]);
                    i += 1;
                }
                if minor.is_empty() {
                    return Err(format!("minor version number missing in `{part}`"));
                }
                let minor = minor
                    .parse::<u32>()
                    .map_err(|_| format!("invalid extension version in `{part}`"))?;
                Some((major, minor))
            } else {
                Some((major, 0))
            }
        };
        tokens.push((c.to_string(), version));
    }
    Ok(tokens)
}

fn split_named_version(rest: &str) -> Result<(String, Option<(u32, u32)>), String> {
    let bytes = rest.as_bytes();
    if !bytes.last().is_some_and(u8::is_ascii_digit) {
        return Ok((rest.to_string(), None));
    }
    let mut start = bytes.len();
    while start > 0 && bytes[start - 1].is_ascii_digit() {
        start -= 1;
    }
    if start > 0
        && bytes[start - 1] == b'p'
        && start >= 2
        && bytes[start - 2].is_ascii_digit()
    {
        start -= 2;
        while start > 0 && bytes[start - 1].is_ascii_digit() {
            start -= 1;
        }
    }
    if start == 0 {
        return Err(format!("invalid extension name `{rest}`"));
    }
    Ok((
        rest[..start].to_string(),
        parse_version_suffix(&rest[start..], rest)?,
    ))
}

fn parse_version_suffix(
    suffix: &str,
    original: &str,
) -> Result<Option<(u32, u32)>, String> {
    if suffix.is_empty() {
        return Ok(None);
    }
    let mut chars = suffix.chars().peekable();
    let mut major = String::new();
    while chars.peek().is_some_and(char::is_ascii_digit) {
        major.push(chars.next().unwrap());
    }
    if major.is_empty() {
        return Err(format!("invalid extension version in `{original}`"));
    }
    let major = major
        .parse::<u32>()
        .map_err(|_| format!("invalid extension version in `{original}`"))?;
    if chars.peek().is_none() {
        return Ok(Some((major, 0)));
    }
    if chars.next() != Some('p') {
        return Err(format!("invalid extension version in `{original}`"));
    }
    let mut minor = String::new();
    while chars.peek().is_some_and(char::is_ascii_digit) {
        minor.push(chars.next().unwrap());
    }
    if minor.is_empty() {
        return Err(format!("minor version number missing in `{original}`"));
    }
    if chars.next().is_some() {
        return Err(format!("invalid extension version in `{original}`"));
    }
    let minor = minor
        .parse::<u32>()
        .map_err(|_| format!("invalid extension version in `{original}`"))?;
    Ok(Some((major, minor)))
}

fn expected_extension_version(name: &str) -> Option<(u32, u32)> {
    match name {
        "i" | "a" => Some((2, 1)),
        "e" | "m" | "c" | "zicsr" | "zifencei" | "zicntr" | "zihpm"
        | "zihintpause" => Some((2, 0)),
        "f" | "d" | "q" => Some((2, 2)),
        "b" | "h" | "v" => Some((1, 0)),
        _ => Some((1, 0)),
    }
}

impl std::ops::BitOr for Extensions {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Extensions {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// RISC-V target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiscVTarget {
    pub xlen: Xlen,
    pub extensions: Extensions,
}

impl RiscVTarget {
    pub fn new(xlen: Xlen, extensions: Extensions) -> Self {
        Self { xlen, extensions }
    }

    /// Parse a RISC-V ISA string such as `rv32i`, `rv64imac`, or
    /// `rv64imafdc_zicsr_zifencei`.
    pub fn from_march(march: &str) -> Result<Self, String> {
        let lower = march.trim().to_ascii_lowercase();
        let rest = lower
            .strip_prefix("rv")
            .ok_or_else(|| format!("RISC-V ISA string must start with `rv`: `{march}`"))?;
        let (width, body) = if let Some(body) = rest.strip_prefix("64") {
            (Xlen::X64, body)
        } else if let Some(body) = rest.strip_prefix("32") {
            (Xlen::X32, body)
        } else {
            return Err(format!("expected rv32 or rv64 in `{march}`"));
        };
        // The base ISA comes first: `i`, `e` (16 registers) or `g`.
        if !body.starts_with(['i', 'e', 'g']) {
            return Err(format!(
                "RISC-V ISA string must name the base ISA `i`, `e` or `g` first: `{march}`"
            ));
        }
        let extensions = if let Some(rest) = body.strip_prefix('e') {
            // `rv32e` takes the place of `i`; `rv32ei` is contradictory.
            let first = rest.split('_').next().unwrap_or("");
            if !first.starts_with(['z', 's', 'x'])
                && first
                    .chars()
                    .take_while(|c| !c.is_ascii_digit())
                    .any(|c| c == 'i' || c == 'e')
            {
                return Err(format!("`e` and `i` are incompatible in `{march}`"));
            }
            let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == 'p');
            let stripped = rest.trim_start_matches('_');
            let parsed = if stripped.is_empty() {
                Extensions::empty()
            } else {
                Extensions::parse_list(stripped)?
            };
            parsed | Extensions::E | Extensions::I
        } else {
            let first = body.split('_').next().unwrap_or("");
            if first.chars().any(|c| c == 'e') && !first.starts_with(['z', 's', 'x']) {
                return Err(format!("`e` and `i` are incompatible in `{march}`"));
            }
            Extensions::parse_list(body)?
        };
        if width == Xlen::X32 || !extensions.contains(Extensions::ZCF) {
            let extensions = extensions.with_implied_for(width);
            extensions.scalar_xlen_check(width)?;
            Ok(Self::new(width, extensions))
        } else {
            Err(format!("'zcf' is only supported for 'rv32' (in `{march}`)"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rv32_march() {
        let target = RiscVTarget::from_march("rv32imac").unwrap();
        assert_eq!(target.xlen, Xlen::X32);
        assert!(target.extensions.contains(Extensions::M));
        assert!(target.extensions.contains(Extensions::A));
        assert!(target.extensions.contains(Extensions::C));
        assert!(!target.extensions.contains(Extensions::F));
    }

    #[test]
    fn parse_rv64_march_with_named_extensions() {
        let target = RiscVTarget::from_march("rv64imafdc_zicsr_zifencei").unwrap();
        assert_eq!(target.xlen, Xlen::X64);
        for extension in [
            Extensions::I,
            Extensions::M,
            Extensions::A,
            Extensions::F,
            Extensions::D,
            Extensions::C,
            Extensions::ZICSR,
            Extensions::ZIFENCEI,
        ] {
            assert!(target.extensions.contains(extension));
        }
    }

    #[test]
    fn parse_extension_list() {
        let extensions = Extensions::parse_list("m,a,zicsr").unwrap();
        assert!(extensions.contains(Extensions::I));
        assert!(extensions.contains(Extensions::M));
        assert!(extensions.contains(Extensions::A));
        assert!(extensions.contains(Extensions::ZICSR));

        let spaced = Extensions::parse_list("m, a, zifencei").unwrap();
        assert!(spaced.contains(Extensions::M));
        assert!(spaced.contains(Extensions::A));
        assert!(spaced.contains(Extensions::ZIFENCEI));
    }

    #[test]
    fn reject_unknown_extension() {
        assert!(RiscVTarget::from_march("rv64iy").is_err());
        assert!(Extensions::parse_list("m,not-an-extension").is_err());
    }

    #[test]
    fn reject_unimplemented_extensions() {
        for march in ["rv32iy", "rv64imac_zcd_zcmp", "rv32ie", "rv32ei"] {
            let error = RiscVTarget::from_march(march).unwrap_err();
            assert!(!error.is_empty(), "{march}");
        }
        assert!(RiscVTarget::from_march("rv32i_zca_zmmul").is_ok());
        assert!(RiscVTarget::from_march("rv32mac").is_err());
        let versioned = RiscVTarget::from_march("rv32i2p1_m2p0_a2p1_c2p0_zicsr2p0").unwrap();
        assert!(
            versioned
                .extensions
                .contains(Extensions::M | Extensions::A | Extensions::C)
        );
        assert!(
            RiscVTarget::from_march("rv64i2p1m2p0")
                .unwrap()
                .extensions
                .contains(Extensions::M)
        );
    }

    #[test]
    fn extensions_imply_their_subsets() {
        let extensions = RiscVTarget::from_march("rv32imac").unwrap().extensions;
        for subset in [
            Extensions::ZMMUL,
            Extensions::ZCA,
            Extensions::ZAAMO,
            Extensions::ZALRSC,
        ] {
            assert!(extensions.contains(subset));
        }
        assert!(!Extensions::ZCA.with_implied().contains(Extensions::C));
    }
}

//! Names, implications and conflicts of the scalar (non floating-point,
//! non-vector) ratified extensions.
//!
//! The constants live in [`crate::target::Extensions`]; this module keeps the
//! tables that are specific to them out of `target.rs`.

use crate::target::Extensions;

/// Extension names that are recognised and accepted but add no instructions
/// this assembler encodes (profile/behaviour declarations, and extensions
/// that only add CSRs, whose names are in the shared CSR table).
const ACCEPT_ONLY: &[&str] = &[
    "ztso",
    "zama16b",
    "zic64b",
    "ziccamoa",
    "ziccamoc",
    "ziccid",
    "ziccif",
    "zicclsm",
    "ziccrse",
    "zicntr",
    "zihpm",
    "za64rs",
    "za128rs",
    "svnapot",
    "svpbmt",
    "svadu",
    "svade",
    "svbare",
    "svvptc",
    "svrsw60t59b",
    "sstc",
    "sscofpmf",
    "ssaia",
    "smaia",
    "smstateen",
    "ssstateen",
    "smepmp",
    "smcntrpmf",
    "smcsrind",
    "sscsrind",
    "smcdeleg",
    "ssccfg",
    "ssccptr",
    "sscounterenw",
    "shcounterenw",
    "shgatpa",
    "shlcofideleg",
    "shtvala",
    "shvsatpa",
    "shvstvala",
    "shvstvecd",
    "sha",
    "ssqosid",
    "ssstrict",
    "sstvala",
    "sstvecd",
    "ssu64xl",
    "ssnpm",
    "smnpm",
    "smmpm",
    "sspm",
    "supm",
    "sdext",
    "sdtrig",
    "smdbltrp",
    "ssdbltrp",
    "smctr",
    "ssctr",
];

impl Extensions {
    /// Look up a scalar extension by lower-case name.
    pub(crate) fn scalar_from_name(name: &str) -> Option<Self> {
        let lower = name.to_ascii_lowercase();
        let found = match lower.as_str() {
            "zba" => Self::ZBA,
            "zbb" => Self::ZBB,
            "zbc" => Self::ZBC,
            "zbs" => Self::ZBS,
            "zbkb" => Self::ZBKB,
            "zbkc" => Self::ZBKC,
            "zbkx" => Self::ZBKX,
            "zknd" => Self::ZKND,
            "zkne" => Self::ZKNE,
            "zknh" => Self::ZKNH,
            "zksed" => Self::ZKSED,
            "zksh" => Self::ZKSH,
            "zkr" => Self::ZKR,
            "zkt" => Self::ZKT,
            "zk" => Self::ZK,
            "zkn" => Self::ZKN,
            "zks" => Self::ZKS,
            "zicond" => Self::ZICOND,
            "zicbom" => Self::ZICBOM,
            "zicbop" => Self::ZICBOP,
            "zicboz" => Self::ZICBOZ,
            "zihintpause" => Self::ZIHINTPAUSE,
            "zihintntl" => Self::ZIHINTNTL,
            "zawrs" => Self::ZAWRS,
            "zacas" => Self::ZACAS,
            "zabha" => Self::ZABHA,
            "zimop" => Self::ZIMOP,
            "zcmop" => Self::ZCMOP,
            "zcb" => Self::ZCB,
            "zcmp" => Self::ZCMP,
            "zcmt" => Self::ZCMT,
            "zce" => Self::ZCE,
            "zicfiss" => Self::ZICFISS,
            "zicfilp" => Self::ZICFILP,
            "svinval" => Self::SVINVAL,
            "smrnmi" => Self::SMRNMI,
            "zilsd" => Self::ZILSD,
            "zclsd" => Self::ZCLSD,
            "zalasr" => Self::ZALASR,
            other if ACCEPT_ONLY.contains(&other) => Self::empty(),
            _ => return None,
        };
        Some(found)
    }

    /// Add the extensions that the scalar extensions in `self` imply.
    pub(crate) const fn scalar_implied(self) -> Self {
        // Each entry: (extension, extensions it implies).
        const IMPLIES: &[(Extensions, Extensions)] = &[
            (
                Extensions::B,
                Extensions::from_bits(
                    Extensions::ZBA.bits() | Extensions::ZBB.bits() | Extensions::ZBS.bits(),
                ),
            ),
            (
                Extensions::ZK,
                Extensions::from_bits(
                    Extensions::ZKN.bits() | Extensions::ZKR.bits() | Extensions::ZKT.bits(),
                ),
            ),
            (
                Extensions::ZKN,
                Extensions::from_bits(
                    Extensions::ZBKB.bits()
                        | Extensions::ZBKC.bits()
                        | Extensions::ZBKX.bits()
                        | Extensions::ZKNE.bits()
                        | Extensions::ZKND.bits()
                        | Extensions::ZKNH.bits(),
                ),
            ),
            (
                Extensions::ZKS,
                Extensions::from_bits(
                    Extensions::ZBKB.bits()
                        | Extensions::ZBKC.bits()
                        | Extensions::ZBKX.bits()
                        | Extensions::ZKSED.bits()
                        | Extensions::ZKSH.bits(),
                ),
            ),
            (Extensions::ZCB, Extensions::ZCA),
            (Extensions::ZCMP, Extensions::ZCA),
            (Extensions::ZCMT, Extensions::ZCA),
            (Extensions::ZCMOP, Extensions::ZCA),
            (
                Extensions::ZCE,
                Extensions::from_bits(
                    Extensions::ZCA.bits()
                        | Extensions::ZCB.bits()
                        | Extensions::ZCMP.bits()
                        | Extensions::ZCMT.bits(),
                ),
            ),
            (
                Extensions::ZCLSD,
                Extensions::from_bits(Extensions::ZCA.bits() | Extensions::ZILSD.bits()),
            ),
            (Extensions::ZACAS, Extensions::ZAAMO),
            (Extensions::ZABHA, Extensions::ZAAMO),
            (Extensions::ZICFISS, Extensions::ZIMOP),
        ];
        let mut bits = self.bits();
        // Implications chain (`Zk` -> `Zkn` -> `Zbkb`), so iterate to a
        // fixed point; the longest chain has three links.
        let mut round = 0;
        while round < 4 {
            let mut index = 0;
            while index < IMPLIES.len() {
                let (extension, implied) = IMPLIES[index];
                if bits & extension.bits() != 0 {
                    bits |= implied.bits();
                }
                index += 1;
            }
            round += 1;
        }
        Self::from_bits(bits)
    }

    /// Reject combinations of extensions the ISA forbids, worded as LLVM
    /// words them.  `Zcd` and `Zcf` count when implied by `C` with `D`/`F`
    /// (or by `Zce` with `F`).
    pub(crate) fn scalar_conflicts(self) -> Result<(), String> {
        let zcd = self.contains(Self::ZCD) || self.contains(Self::C | Self::D);
        if zcd {
            if self.contains(Self::ZCMT) {
                return Err("'zcmt' and 'zcd' extensions are incompatible".to_string());
            }
            if self.contains(Self::ZCMP) {
                return Err("'zcmp' and 'zcd' extensions are incompatible".to_string());
            }
        }
        let zcf = self.contains(Self::ZCF)
            || (self.contains(Self::F) && self.intersects(Self::C | Self::ZCE));
        if zcf && self.contains(Self::ZCLSD) {
            return Err("'zclsd' and 'zcf' extensions are incompatible".to_string());
        }
        Ok(())
    }

    /// Reject extensions that exist only on RV32.
    pub(crate) fn scalar_xlen_check(self, xlen: crate::target::Xlen) -> Result<(), String> {
        if xlen == crate::target::Xlen::X64 {
            for (extension, name) in [(Self::ZCLSD, "zclsd"), (Self::ZILSD, "zilsd")] {
                if self.contains(extension) {
                    return Err(format!("'{name}' is only supported for 'rv32'"));
                }
            }
        }
        Ok(())
    }
}

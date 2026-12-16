//! Architecture extensions and CPU/architecture names.

/// A set of AArch64 architecture features.
///
/// The names match LLVM's `-mattr` feature names (`lse`, `crc`, `fullfp16`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Features(u128);

macro_rules! features {
    ($(($konst:ident, $bit:expr, $name:expr)),* $(,)?) => {
        impl Features {
            $(pub const $konst: Features = Features(1 << $bit);)*
        }
        const NAMES: &[(&str, Features)] = &[$(($name, Features::$konst)),*];
    };
}

features! {
    (FP, 0, "fp-armv8"),
    (NEON, 1, "neon"),
    (CRC, 2, "crc"),
    (LSE, 3, "lse"),
    (RDM, 4, "rdm"),
    (RCPC, 5, "rcpc"),
    (PAUTH, 6, "pauth"),
    (BTI, 7, "bti"),
    (AES, 8, "aes"),
    (SHA2, 9, "sha2"),
    (SHA3, 10, "sha3"),
    (SM4, 11, "sm4"),
    (FP16, 12, "fullfp16"),
    (DOTPROD, 13, "dotprod"),
    (FP16FML, 14, "fp16fml"),
    (JSCVT, 15, "jsconv"),
    (FCMA, 16, "complxnum"),
    (FLAGM, 17, "flagm"),
    (MTE, 18, "mte"),
    (SB, 19, "sb"),
    (RAS, 20, "ras"),
    (SPE, 21, "spe"),
    (CCPP, 22, "ccpp"),
    (RAND, 23, "rand"),
    (PAN, 24, "pan"),
    (LOR, 25, "lor"),
    (VH, 26, "vh"),
    (SSBS, 27, "ssbs"),
    (BF16, 28, "bf16"),
    (I8MM, 29, "i8mm"),
    (RCPC_IMMO, 30, "rcpc-immo"),
    (PREDRES, 31, "predres"),
    (PAN_RWV, 32, "pan-rwv"),
    (SPECRES2, 33, "specrestrict"),
    (CCDP, 34, "ccdp"),
    (UAO, 35, "uaops"),
    (DIT, 36, "dit"),
    (NMI, 37, "nmi"),
    (FRINTTS, 38, "fptoint"),
    (EL3, 39, "el3"),
    (EL2VMSA, 40, "el2vmsa"),
    (TRACE, 41, "tracev8.4"),
    (SVE, 42, "sve"),
    (SVE2, 43, "sve2"),
    (SVE2P1, 44, "sve2p1"),
    (SVE2P2, 45, "sve2p2"),
    (SVE2P3, 46, "sve2p3"),
    (SVE_AES, 47, "sve-aes"),
    (SVE_AES2, 48, "sve-aes2"),
    (SVE_SHA3, 49, "sve-sha3"),
    (SVE_SM4, 50, "sve-sm4"),
    (SVE_BITPERM, 51, "sve-bitperm"),
    (SVE_B16B16, 52, "sve-b16b16"),
    (SVE_B16MM, 53, "sve-b16mm"),
    (SVE_BFSCALE, 54, "sve-bfscale"),
    (SVE_F16F32MM, 55, "sve-f16f32mm"),
    (SME, 56, "sme"),
    (SME2, 57, "sme2"),
    (SME2P1, 58, "sme2p1"),
    (SME2P2, 59, "sme2p2"),
    (SME2P3, 60, "sme2p3"),
    (SME_F64F64, 61, "sme-f64f64"),
    (SME_I16I64, 62, "sme-i16i64"),
    (SME_F16F16, 63, "sme-f16f16"),
    (SME_B16B16, 64, "sme-b16b16"),
    (SME_F8F16, 65, "sme-f8f16"),
    (SME_F8F32, 66, "sme-f8f32"),
    (SME_FA64, 67, "sme-fa64"),
    (SME_LUTV2, 68, "sme-lutv2"),
    (SME_MOP4, 69, "sme-mop4"),
    (SME_TMOP, 70, "sme-tmop"),
    (SSVE_AES, 71, "ssve-aes"),
    (SSVE_BITPERM, 72, "ssve-bitperm"),
    (SSVE_FEXPA, 73, "ssve-fexpa"),
    (SSVE_FP8DOT2, 74, "ssve-fp8dot2"),
    (SSVE_FP8DOT4, 75, "ssve-fp8dot4"),
    (SSVE_FP8FMA, 76, "ssve-fp8fma"),
    (FP8, 77, "fp8"),
    (FP8DOT2, 78, "fp8dot2"),
    (FP8DOT4, 79, "fp8dot4"),
    (FP8FMA, 80, "fp8fma"),
    (LUT, 81, "lut"),
    (F32MM, 82, "f32mm"),
    (F64MM, 83, "f64mm"),
    (F8F16MM, 84, "f8f16mm"),
    (F8F32MM, 85, "f8f32mm"),
    (TLB_RMI, 86, "tlb-rmi"),
    (XS, 87, "xs"),
}

impl Features {
    /// No features.
    pub const NONE: Features = Features(0);
    /// The default feature set: Armv8.0-A with floating point and Advanced SIMD.
    /// Unlike LLVM's `generic` CPU it also enables `el3` (`smc`) and `el2vmsa`
    /// (the EL2 translation table registers), which bare-metal code needs.
    pub const BASELINE: Features =
        Features(Self::FP.0 | Self::NEON.0 | Self::EL3.0 | Self::EL2VMSA.0);
    /// Armv8.1-A.
    const V8_1: Features =
        Features(Self::CRC.0 | Self::LSE.0 | Self::RDM.0 | Self::PAN.0 | Self::LOR.0 | Self::VH.0);
    const V8_2: Features =
        Features(Self::V8_1.0 | Self::RAS.0 | Self::PAN_RWV.0 | Self::CCPP.0 | Self::UAO.0);
    const V8_3: Features = Features(
        Self::V8_2.0 | Self::PAUTH.0 | Self::JSCVT.0 | Self::FCMA.0 | Self::RCPC.0 | Self::FP16.0,
    );
    const V8_4: Features = Features(
        Self::V8_3.0
            | Self::DOTPROD.0
            | Self::FLAGM.0
            | Self::RCPC_IMMO.0
            | Self::TRACE.0
            | Self::DIT.0
            | Self::TLB_RMI.0,
    );
    const V8_5: Features = Features(
        Self::V8_4.0
            | Self::SB.0
            | Self::SSBS.0
            | Self::PREDRES.0
            | Self::BTI.0
            | Self::CCDP.0
            | Self::FRINTTS.0
            | Self::SPECRES2.0,
    );
    const V8_6: Features = Features(Self::V8_5.0 | Self::BF16.0 | Self::I8MM.0);
    const V8_7: Features = Features(Self::V8_6.0 | Self::XS.0);

    pub const fn contains(self, other: Features) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn union(self, other: Features) -> Features {
        Features(self.0 | other.0)
    }

    pub const fn without(self, other: Features) -> Features {
        Features(self.0 & !other.0)
    }

    /// Features implied by `self` being enabled (`fullfp16` implies `fp-armv8`, ...).
    fn implied(self) -> Features {
        let mut f = self;
        loop {
            let g = f.implied_once();
            if g == f {
                return f;
            }
            f = g;
        }
    }

    fn implied_once(self) -> Features {
        let mut f = self;
        let imply = |f: &mut Features, a: Features, b: Features| {
            if f.contains(a) {
                *f = f.union(b);
            }
        };
        imply(&mut f, Self::FP16FML, Self::FP16);
        imply(&mut f, Self::FP16, Self::FP.union(Self::NEON));
        imply(&mut f, Self::SHA3, Self::SHA2);
        imply(&mut f, Self::RCPC_IMMO, Self::RCPC);
        imply(&mut f, Self::PAN_RWV, Self::PAN);
        for n in [
            Self::AES,
            Self::SHA2,
            Self::SM4,
            Self::RDM,
            Self::DOTPROD,
            Self::FCMA,
            Self::BF16,
            Self::I8MM,
        ] {
            imply(&mut f, n, Self::NEON);
        }
        imply(&mut f, Self::NEON, Self::FP);
        // SVE and SME (probed against LLVM, see tools/aarch64_sve).
        for (a, b) in [
            (Self::SVE2, Self::SVE),
            (Self::SVE2P1, Self::SVE2),
            (Self::SVE2P2, Self::SVE2P1),
            (Self::SVE2P3, Self::SVE2P2),
            (Self::SVE_B16MM, Self::SVE),
            (Self::SVE_F16F32MM, Self::SVE),
            (Self::F32MM, Self::SVE),
            (Self::F64MM, Self::SVE),
            (Self::SME, Self::BF16),
            (Self::SME2, Self::SME),
            (Self::SME2P1, Self::SME2),
            (Self::SME2P2, Self::SME2P1),
            (Self::SME2P3, Self::SME2P2),
            (Self::SME_F64F64, Self::SME),
            (Self::SME_I16I64, Self::SME),
            (Self::SME_F16F16, Self::SME2),
            (Self::SME_B16B16, Self::SME2.union(Self::SVE_B16B16)),
            (Self::SME_F8F16, Self::SME2.union(Self::FP8)),
            (Self::SME_F8F32, Self::SME2.union(Self::FP8)),
            (Self::SME_FA64, Self::SME.union(Self::SVE2)),
            (Self::SME_LUTV2, Self::SME2),
            (Self::SME_MOP4, Self::SME2),
            (Self::SME_TMOP, Self::SME2),
            (Self::SSVE_AES, Self::SME2.union(Self::SVE_AES)),
            (Self::SSVE_BITPERM, Self::SME2.union(Self::SVE_BITPERM)),
            (Self::SSVE_FEXPA, Self::SME2),
            (Self::SSVE_FP8DOT2, Self::SME2.union(Self::FP8)),
            (Self::SSVE_FP8DOT4, Self::SME2.union(Self::FP8)),
            (Self::SSVE_FP8FMA, Self::SME2.union(Self::FP8)),
            (Self::FP8DOT2, Self::FP8),
            (Self::FP8DOT4, Self::FP8),
            (Self::FP8FMA, Self::FP8),
            (Self::F8F16MM, Self::FP8),
            (Self::F8F32MM, Self::FP8),
        ] {
            imply(&mut f, a, b);
        }

        imply(&mut f, Self::JSCVT, Self::FP);
        f
    }

    /// Enable `name` (and what it implies).
    pub fn enable(self, name: &str) -> Result<Features, String> {
        Ok(self.union(Self::lookup(name)?.implied()))
    }

    /// Disable `name` and every feature that depends on it.
    pub fn disable(self, name: &str) -> Result<Features, String> {
        let gone = Self::lookup(name)?;
        let mut f = self.without(gone);
        // Remove features whose implications no longer hold.
        loop {
            let mut changed = false;
            for (_, bit) in NAMES {
                if f.contains(*bit) && !f.contains(bit.implied()) {
                    f = f.without(*bit);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        Ok(f)
    }

    pub(crate) fn lookup(name: &str) -> Result<Features, String> {
        let n = name.trim().to_ascii_lowercase();
        let n = n.as_str();
        Ok(match n {
            "fp" | "fp-armv8" => Self::FP,
            "simd" | "neon" => Self::NEON,
            "crypto" => Self::AES.union(Self::SHA2),
            "jscvt" | "jsconv" => Self::JSCVT,
            "fcma" | "complxnum" => Self::FCMA,
            "fp16" | "fullfp16" => Self::FP16,
            "fp16fml" => Self::FP16FML,
            "rcpc" => Self::RCPC,
            "ssbs" => Self::SSBS,
            "rng" | "rand" => Self::RAND,
            // LLVM's shorthands.
            "sve2-aes" => Self::SVE2.union(Self::SVE_AES),
            "sve2-bitperm" => Self::SVE2.union(Self::SVE_BITPERM),
            "sve2-sha3" => Self::SVE2.union(Self::SVE_SHA3),
            "sve2-sm4" => Self::SVE2.union(Self::SVE_SM4),
            "sve-f64mm" => Self::F64MM,
            "sve-i8mm" => Self::I8MM,
            _ => {
                return NAMES
                    .iter()
                    .find(|(nm, _)| *nm == n)
                    .map(|(_, f)| *f)
                    .ok_or_else(|| format!("unknown AArch64 extension `{name}`"));
            }
        })
    }

    /// Name of the first feature of `self` (for error messages).
    pub fn name(self) -> &'static str {
        NAMES
            .iter()
            .find(|(_, f)| self.contains(*f) && f.0 != 0)
            .map(|(n, _)| *n)
            .unwrap_or("?")
    }

    /// Apply a `+ext`/`-ext`/`noext` list (as in `.arch armv8-a+crc` or
    /// `--extensions crc,lse`).  Items may be separated by `,` or `+`.
    pub fn apply_list(mut self, list: &str) -> Result<Features, String> {
        for item in list.split([',', '+']) {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            if let Some(n) = item.strip_prefix('-') {
                self = self.disable(n)?;
            } else if let Some(n) = item.strip_prefix("no").filter(|n| Self::lookup(n).is_ok()) {
                self = self.disable(n)?;
            } else {
                self = self.enable(item)?;
            }
        }
        Ok(self)
    }

    /// Features of an architecture version name such as `armv8.2-a` or `v8.4a`.
    pub fn from_arch(name: &str) -> Result<Features, String> {
        let lower = name.trim().to_ascii_lowercase();
        let (base, ext) = match lower.split_once('+') {
            Some((b, e)) => (b, Some(e)),
            None => (lower.as_str(), None),
        };
        let v = base.strip_prefix("arm").unwrap_or(base);
        let v = v
            .strip_prefix('v')
            .ok_or_else(|| format!("unknown architecture `{name}`"))?;
        let v = v
            .strip_suffix("-a")
            .or_else(|| v.strip_suffix('a'))
            .unwrap_or(v);
        let feats = match v {
            "8" | "8.0" => Self::NONE,
            "8.1" => Self::V8_1,
            "8.2" => Self::V8_2,
            "8.3" => Self::V8_3,
            "8.4" => Self::V8_4,
            "8.5" => Self::V8_5,
            // Armv8.7-A adds XS (and WFxT, not implemented).
            "8.6" => Self::V8_6,
            "8.7" => Self::V8_7,
            // Armv8.8-A adds non-maskable interrupts (and HBC and MOPS, not implemented).
            "8.8" | "8.9" => Self::V8_7.union(Self::NMI),
            // Armv9.0-A is Armv8.5-A plus SVE2; each later Armv9 release adds its Armv8 twin.
            "9" | "9.0" => Self::V8_5.union(Self::SVE2),
            "9.1" => Self::V8_6.union(Self::SVE2),
            "9.2" => Self::V8_7.union(Self::SVE2),
            "9.3" => Self::V8_7.union(Self::SVE2).union(Self::NMI),
            // Armv9.4-A adds SVE2.1.
            "9.4" => Self::V8_7.union(Self::SVE2P1).union(Self::NMI),
            // Armv9.5-A adds lookup tables, Armv9.7-A SVE2.3.
            "9.5" | "9.6" => Self::V8_7
                .union(Self::SVE2P1)
                .union(Self::NMI)
                .union(Self::LUT),
            "9.7" => Self::V8_7
                .union(Self::SVE2P3)
                .union(Self::NMI)
                .union(Self::LUT),
            _ => return Err(format!("unsupported architecture `{name}`")),
        };
        // The Armv8.3 baseline does not include FP16 (`fullfp16` is Armv8.2 optional).
        let feats = if matches!(v, "8.3" | "8.4" | "8.5" | "8.6" | "8.7" | "8.8" | "8.9") {
            feats.without(Self::FP16)
        } else {
            feats
        };
        let mut f = Self::BASELINE.union(feats);
        if let Some(e) = ext {
            f = f.apply_list(e)?;
        }
        Ok(f.implied())
    }

    /// Features of a named CPU (a small table of common cores).
    pub fn from_cpu(name: &str) -> Result<Features, String> {
        let n = name.trim().to_ascii_lowercase();
        let crypto = Self::AES.union(Self::SHA2);
        Ok(match n.as_str() {
            "generic" => Self::BASELINE,
            "cortex-a34" | "cortex-a35" | "cortex-a53" | "cortex-a57" | "cortex-a72"
            | "cortex-a73" => Self::BASELINE.union(Self::CRC).union(crypto),
            "cortex-a55" | "cortex-a75" => Self::BASELINE
                .union(Self::V8_2)
                .union(Self::DOTPROD)
                .union(Self::RCPC)
                .union(Self::FP16)
                .union(crypto),
            "cortex-a76" | "cortex-a77" | "cortex-a78" | "neoverse-n1" => Self::BASELINE
                .union(Self::V8_2)
                .union(Self::DOTPROD)
                .union(Self::RCPC)
                .union(Self::SSBS)
                .union(Self::FP16)
                .union(crypto),
            "apple-m1" | "apple-a14" => Self::BASELINE
                .union(Self::V8_4)
                .union(Self::FP16)
                .union(Self::FP16FML)
                .union(Self::SHA3)
                .union(crypto),
            _ => return Err(format!("unknown AArch64 CPU `{name}`")),
        }
        .implied())
    }
}

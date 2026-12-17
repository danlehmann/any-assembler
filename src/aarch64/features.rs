//! Architecture extensions and CPU/architecture names.

/// A set of AArch64 architecture features.
///
/// The names match LLVM's `-mattr` feature names (`lse`, `crc`, `fullfp16`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Features([u128; 2]);

macro_rules! features {
    ($(($konst:ident, $bit:expr, $name:expr)),* $(,)?) => {
        impl Features {
            $(pub const $konst: Features = Features::bit($bit);)*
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
    (AMVS, 88, "amvs"),
    (BRBE, 89, "brbe"),
    (CCIDX, 90, "ccidx"),
    (ECV, 91, "ecv"),
    (FGT, 92, "fgt"),
    (ITE, 93, "ite"),
    (MEC, 94, "mec"),
    (NV, 95, "nv"),
    (OCCMO, 96, "occmo"),
    (POPS, 97, "pops"),
    (RASV2, 98, "rasv2"),
    (RME, 99, "rme"),
    (SEL2, 100, "sel2"),
    (SPE_EEF, 101, "spe-eef"),
    (THE, 102, "the"),
    (LS64, 103, "ls64"),
    (WFXT, 104, "wfxt"),
    (HBC, 105, "hbc"),
    (MOPS, 106, "mops"),
    (MOPS_GO, 107, "mops-go"),
    (CPA, 108, "cpa"),
    (CSSC, 109, "cssc"),
    (LSE128, 110, "lse128"),
    (D128, 111, "d128"),
    (RCPC3, 112, "rcpc3"),
    (LSUI, 113, "lsui"),
    (LSFE, 114, "lsfe"),
    (CMPBR, 115, "cmpbr"),
    (FAMINMAX, 116, "faminmax"),
    (FPRCVT, 117, "fprcvt"),
    (F16F32DOT, 118, "f16f32dot"),
    (F16F32MM, 119, "f16f32mm"),
    (F16MM, 120, "f16mm"),
    (GCS, 121, "gcs"),
    (LSE2, 122, "lse2"),
    (MTETC, 123, "mtetc"),
    (PAUTH_LR, 124, "pauth-lr"),
    (TLBID, 125, "tlbid"),
    (HINTE, 126, "hinte"),
    (CHK, 127, "chk"),
    (POE2, 128, "poe2"),
    (PERFMON, 129, "perfmon"),
    (TRBE, 130, "trbe"),
    (TEV, 131, "tev"),
    (MPAM, 132, "mpam"),
    (ETE, 133, "ete"),
    (FPAC, 134, "fpac"),
    (LSCP, 135, "lscp"),
    (GCIE, 136, "gcie"),
    (TLBIW, 137, "tlbiw"),
    (BTIE, 138, "btie"),
    (V8_1A, 150, "v8.1a"),
    (V8_2A, 151, "v8.2a"),
    (V8R, 152, "v8r"),
    (V8A, 153, "v8a"),
    (AM, 139, "am"),
}

impl Features {
    /// No features.
    pub const NONE: Features = Features([0, 0]);
    /// The default feature set: Armv8.0-A with floating point and Advanced SIMD.
    /// Unlike LLVM's `generic` CPU it also enables `el3` (`smc`) and `el2vmsa`
    /// (the EL2 translation table registers), which bare-metal code needs.
    pub const BASELINE: Features = Self::FP.or(Self::NEON).or(Self::EL3).or(Self::EL2VMSA);
    /// Armv8.1-A.
    const V8_1: Features = Self::V8A
        .or(Self::V8_1A)
        .or(Self::CRC)
        .or(Self::LSE)
        .or(Self::RDM)
        .or(Self::PAN)
        .or(Self::LOR)
        .or(Self::VH);
    const V8_2: Features = Self::V8_1
        .or(Self::V8_2A)
        .or(Self::RAS)
        .or(Self::PAN_RWV)
        .or(Self::CCPP)
        .or(Self::UAO);
    const V8_3: Features = Self::V8_2
        .or(Self::PAUTH)
        .or(Self::JSCVT)
        .or(Self::FCMA)
        .or(Self::RCPC)
        .or(Self::FP16);
    const V8_4: Features = Self::V8_3
        .or(Self::DOTPROD)
        .or(Self::FLAGM)
        .or(Self::RCPC_IMMO)
        .or(Self::TRACE)
        .or(Self::DIT)
        .or(Self::TLB_RMI)
        .or(Self::AM)
        .or(Self::NV)
        .or(Self::SEL2);
    const V8_5: Features = Self::V8_4
        .or(Self::SB)
        .or(Self::PREDRES)
        .or(Self::BTI)
        .or(Self::CCDP)
        .or(Self::FRINTTS)
        .or(Self::SPECRES2);
    const V8_6: Features = Self::V8_5
        .or(Self::BF16)
        .or(Self::I8MM)
        .or(Self::AMVS)
        .or(Self::ECV)
        .or(Self::FGT);
    const V8_7: Features = Self::V8_6.or(Self::XS).or(Self::WFXT);
    const V8_8: Features = Self::V8_7.or(Self::NMI).or(Self::HBC).or(Self::MOPS);
    const V8_9: Features = Self::V8_8.or(Self::CSSC).or(Self::RASV2);
    /// Armv8-R AArch64.
    const V8R_SET: Features = Self::V8R
        .or(Self::DIT)
        .or(Self::LSE)
        .or(Self::PAN)
        .or(Self::PAUTH)
        .or(Self::RAS)
        .or(Self::RCPC)
        .or(Self::RCPC_IMMO)
        .or(Self::SEL2)
        .or(Self::SPECRES2)
        .or(Self::TRACE)
        .or(Self::UAO)
        .or(Self::TLB_RMI)
        .or(Self::PAN_RWV)
        .or(Self::CRC);

    pub const fn contains(self, other: Features) -> bool {
        self.0[0] & other.0[0] == other.0[0] && self.0[1] & other.0[1] == other.0[1]
    }

    /// The feature with number `n`.
    const fn bit(n: u32) -> Features {
        if n < 128 {
            Features([1 << n, 0])
        } else {
            Features([0, 1 << (n - 128)])
        }
    }

    const fn or(self, other: Features) -> Features {
        Features([self.0[0] | other.0[0], self.0[1] | other.0[1]])
    }

    pub const fn union(self, other: Features) -> Features {
        self.or(other)
    }

    pub const fn without(self, other: Features) -> Features {
        Features([self.0[0] & !other.0[0], self.0[1] & !other.0[1]])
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
        for (a, b) in [
            (Self::SVE, Self::FP16),
            (Self::AMVS, Self::AM),
            (Self::SME, Self::FP16),
            (Self::F16F32DOT, Self::FP16),
            (Self::F16F32MM, Self::FP16),
            (Self::F16MM, Self::FP16),
            (Self::MEC, Self::RME),
            (Self::RASV2, Self::RAS),
            (Self::MOPS_GO, Self::MOPS.or(Self::MTETC)),
            (Self::MTETC, Self::MTE),
            (Self::LSE128, Self::LSE),
            (Self::D128, Self::LSE128),
            (Self::RCPC3, Self::RCPC_IMMO),
        ] {
            imply(&mut f, a, b);
        }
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
            "v8r" => Self::V8R_SET,
            _ if n.starts_with('v') && n.ends_with('a') => {
                let v = n[1..n.len() - 1].trim_start_matches('v');
                let base = if v == "8" { "8.0" } else { v };
                return Self::arch_version(base)
                    .map(Features::implied)
                    .ok_or_else(|| format!("unknown AArch64 extension `{name}`"));
            }
            "all" => NAMES.iter().fold(Self::NONE, |f, (_, b)| f.union(*b)),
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
            .find(|(_, f)| self.contains(*f) && f.0 != [0, 0])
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

    /// Features of an architecture version number such as `8.2` (without the baseline).
    pub(crate) fn arch_version(v: &str) -> Option<Features> {
        let feats = match v {
            "8" | "8.0" => Self::V8A.or(Self::EL2VMSA),
            "8.1" => Self::V8_1,
            "8.2" => Self::V8_2,
            "8.3" => Self::V8_3,
            "8.4" => Self::V8_4,
            "8.5" => Self::V8_5,
            "8.6" => Self::V8_6,
            "8.7" => Self::V8_7,
            "8.8" => Self::V8_8,
            "8.9" => Self::V8_9,
            // Armv9.0-A is Armv8.5-A, each later Armv9 release adds its Armv8 twin
            // (`-mattr=+v9a` does not enable SVE2; `--march armv9-a` does, see `from_arch`).
            "9" | "9.0" => Self::V8_5,
            "9.1" => Self::V8_6,
            "9.2" => Self::V8_7,
            "9.3" => Self::V8_8,
            "9.4" => Self::V8_9,
            "9.5" => Self::V8_9.or(Self::CPA),
            "9.6" => Self::V8_9
                .or(Self::CPA)
                .or(Self::CMPBR)
                .or(Self::LSUI)
                .or(Self::OCCMO),
            "9.7" => Self::V8_9
                .or(Self::CPA)
                .or(Self::CMPBR)
                .or(Self::LSUI)
                .or(Self::OCCMO)
                .or(Self::F16F32DOT)
                .or(Self::FPRCVT)
                .or(Self::SVE2P3),
            _ => return None,
        };
        // The Armv8.3 baseline does not include FP16 (`fullfp16` is Armv8.2 optional).
        let feats = if v.starts_with('9')
            || matches!(v, "8.3" | "8.4" | "8.5" | "8.6" | "8.7" | "8.8" | "8.9")
        {
            feats.without(Self::FP16)
        } else {
            feats
        };
        Some(feats)
    }

    /// What `--march armv9.x-a` adds to the Armv8 twin: SVE2 (and later SVE and lookup
    /// table extensions).
    fn v9_sve(v: &str) -> Features {
        match v {
            "9" | "9.0" | "9.1" | "9.2" | "9.3" => Self::SVE2,
            "9.4" => Self::SVE2P1,
            "9.5" | "9.6" => Self::SVE2P1.or(Self::LUT),
            "9.7" => Self::LUT,
            _ => Self::NONE,
        }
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
        let feats = Self::arch_version(v)
            .ok_or_else(|| format!("unsupported architecture `{name}`"))?
            .or(Self::v9_sve(v));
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

//! Instruction-set feature flags and CPU names.

/// A set of enabled x86-64 instruction-set extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct X86Features(u128);

macro_rules! features {
    ($($name:ident = $bit:expr, $text:expr;)*) => {
        impl X86Features {
            $(pub const $name: X86Features = X86Features(1u128 << $bit);)*
            const NAMES: &'static [(&'static str, X86Features)] = &[$(($text, X86Features::$name),)*];
        }
    };
}

features! {
    X87 = 0, "x87";
    SSE = 1, "sse";
    SSE2 = 2, "sse2";
    SSE3 = 3, "sse3";
    SSSE3 = 4, "ssse3";
    SSE41 = 5, "sse4.1";
    SSE42 = 6, "sse4.2";
    POPCNT = 7, "popcnt";
    AVX = 8, "avx";
    AVX2 = 9, "avx2";
    FMA = 10, "fma";
    F16C = 11, "f16c";
    BMI1 = 12, "bmi";
    BMI2 = 13, "bmi2";
    LZCNT = 14, "lzcnt";
    MOVBE = 15, "movbe";
    AES = 16, "aes";
    PCLMUL = 17, "pclmul";
    SHA = 18, "sha";
    ADX = 19, "adx";
    RDRND = 20, "rdrnd";
    RDSEED = 21, "rdseed";
    CX16 = 22, "cx16";
    XSAVE = 23, "xsave";
    CLFLUSHOPT = 24, "clflushopt";
    CLWB = 25, "clwb";
    FSGSBASE = 26, "fsgsbase";
    RTM = 27, "rtm";
    // `mwait` and `smap` are not LLVM features (`monitor`/`mwait` need sse3, `clac`/`stac` are
    // ungated); the names are still accepted in feature lists and have no effect.
    MWAIT = 28, "mwait";
    PREFETCHW = 29, "prfchw";
    SSE4A = 30, "sse4a";
    AVX512F = 31, "avx512f";
    AVX512BW = 32, "avx512bw";
    AVX512DQ = 33, "avx512dq";
    AVX512VL = 34, "avx512vl";
    AVX512CD = 35, "avx512cd";
    CET = 36, "shstk";
    SERIALIZE = 37, "serialize";
    WBNOINVD = 38, "wbnoinvd";
    CLDEMOTE = 39, "cldemote";
    INVPCID = 40, "invpcid";
    RDPID = 41, "rdpid";
    SMAP = 42, "smap";
    XSAVEOPT = 43, "xsaveopt";
    XSAVEC = 44, "xsavec";
    XSAVES = 45, "xsaves";
    MMX = 46, "mmx";
    AVX512IFMA = 47, "avx512ifma";
    AVX512VBMI = 48, "avx512vbmi";
    AVX512VBMI2 = 49, "avx512vbmi2";
    AVX512VNNI = 50, "avx512vnni";
    AVX512BITALG = 51, "avx512bitalg";
    AVX512VPOPCNTDQ = 52, "avx512vpopcntdq";
    AVX512BF16 = 53, "avx512bf16";
    AVX512FP16 = 54, "avx512fp16";
    AVX512VP2INTERSECT = 55, "avx512vp2intersect";
    GFNI = 56, "gfni";
    VAES = 57, "vaes";
    VPCLMULQDQ = 58, "vpclmulqdq";
    AVX10_1 = 59, "avx10.1";
    AVX_VNNI = 60, "avxvnni";
    AVX_IFMA = 61, "avxifma";
    AVX_NE_CONVERT = 62, "avxneconvert";
    EGPR = 63, "egpr";
    NDD = 64, "ndd";
    NF = 65, "nf";
    PPX = 66, "ppx";
    PUSH2POP2 = 67, "push2pop2";
    CCMP = 68, "ccmp";
    CF = 69, "cf";
    ZU = 70, "zu";
    JMPABS = 71, "jmpabs";
    MOVDIRI = 72, "movdiri";
    MOVDIR64B = 73, "movdir64b";
    ENQCMD = 74, "enqcmd";
    RAOINT = 75, "raoint";
    CMPCCXADD = 76, "cmpccxadd";
    WAITPKG = 77, "waitpkg";
    PTWRITE = 78, "ptwrite";
    PREFETCHI = 79, "prefetchi";
    HRESET = 80, "hreset";
    USERMSR = 81, "usermsr";
    UINTR = 82, "uintr";
    KL = 83, "kl";
    WIDEKL = 84, "widekl";
    TSXLDTRK = 85, "tsxldtrk";
    SGX = 86, "sgx";
    MOVRS = 87, "movrs";
    CLZERO = 88, "clzero";
    MWAITX = 89, "mwaitx";
    RDPRU = 90, "rdpru";
    PCONFIG = 91, "pconfig";
    PKU = 92, "pku";
    XOP = 93, "xop";
    FMA4 = 94, "fma4";
    TBM = 95, "tbm";
    LWP = 96, "lwp";
    SHA512 = 97, "sha512";
    SM3 = 98, "sm3";
    SM4 = 99, "sm4";
    AVX_VNNI_INT8 = 100, "avxvnniint8";
    AVX_VNNI_INT16 = 101, "avxvnniint16";
    AMX_TILE = 102, "amx-tile";
    AMX_INT8 = 103, "amx-int8";
    AMX_BF16 = 104, "amx-bf16";
    AMX_FP16 = 105, "amx-fp16";
    AMX_COMPLEX = 106, "amx-complex";
    AMX_FP8 = 107, "amx-fp8";
    AMX_MOVRS = 108, "amx-movrs";
    AMX_AVX512 = 109, "amx-avx512";
    AVX10_2 = 110, "avx10.2";
}

impl X86Features {
    pub const NONE: X86Features = X86Features(0);

    /// The baseline of LLVM's `x86-64` CPU.
    pub const BASELINE: X86Features =
        X86Features(Self::X87.0 | Self::MMX.0 | Self::SSE.0 | Self::SSE2.0);

    /// LLVM's `apxf`: every APX feature except `jmpabs`.
    pub const APXF: X86Features = X86Features(
        Self::EGPR.0
            | Self::NDD.0
            | Self::NF.0
            | Self::PPX.0
            | Self::PUSH2POP2.0
            | Self::CCMP.0
            | Self::CF.0
            | Self::ZU.0,
    );

    /// Every feature this assembler knows about.
    pub const ALL: X86Features = X86Features((1u128 << 111) - 1);

    pub const fn bits(self) -> u128 {
        self.0
    }

    pub const fn from_bits(bits: u128) -> Self {
        X86Features(bits)
    }

    pub const fn union(self, other: Self) -> Self {
        X86Features(self.0 | other.0)
    }

    pub const fn without(self, other: Self) -> Self {
        X86Features(self.0 & !other.0)
    }

    /// Whether every feature in `other` is enabled.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Features implied by enabling `self` (for example AVX2 implies AVX).
    pub fn with_implied(self) -> Self {
        let mut f = self;
        let implies: &[(X86Features, X86Features)] = &[
            (Self::SSE2, Self::SSE),
            (Self::SSE3, Self::SSE2),
            (Self::SSSE3, Self::SSE3),
            (Self::SSE41, Self::SSSE3),
            (Self::SSE42, Self::SSE41),
            (Self::SSE4A, Self::SSE3),
            (Self::AVX, Self::SSE42),
            (Self::AVX2, Self::AVX),
            (Self::FMA, Self::AVX),
            (Self::F16C, Self::AVX),
            (Self::AVX512F, Self::AVX2),
            (Self::AVX512BW, Self::AVX512F),
            (Self::AVX512DQ, Self::AVX512F),
            (Self::AVX512VL, Self::AVX512F),
            (Self::AVX512CD, Self::AVX512F),
            (Self::AVX512IFMA, Self::AVX512F),
            (Self::AVX512VBMI, Self::AVX512BW),
            (Self::AVX512VBMI2, Self::AVX512BW),
            (Self::AVX512VNNI, Self::AVX512F),
            (Self::AVX512BITALG, Self::AVX512BW),
            (Self::AVX512VPOPCNTDQ, Self::AVX512F),
            (Self::AVX512BF16, Self::AVX512BW),
            (Self::AVX512FP16, Self::AVX512BW),
            (Self::AVX512FP16, Self::AVX512DQ),
            (Self::AVX512FP16, Self::AVX512VL),
            (Self::AVX512VP2INTERSECT, Self::AVX512F),
            (Self::AVX10_1, Self::AVX512IFMA),
            (Self::AVX10_1, Self::AVX512VBMI),
            (Self::AVX10_1, Self::AVX512VBMI2),
            (Self::AVX10_1, Self::AVX512VNNI),
            (Self::AVX10_1, Self::AVX512BITALG),
            (Self::AVX10_1, Self::AVX512VPOPCNTDQ),
            (Self::AVX10_1, Self::AVX512BF16),
            (Self::AVX10_1, Self::AVX512FP16),
            (Self::AVX10_1, Self::AVX512CD),
            (Self::AVX10_1, Self::AVX512DQ),
            (Self::AVX10_1, Self::AVX512BW),
            (Self::AVX10_1, Self::AVX512VL),
            (Self::GFNI, Self::SSE2),
            (Self::VAES, Self::AES),
            (Self::VAES, Self::AVX),
            (Self::VPCLMULQDQ, Self::PCLMUL),
            (Self::VPCLMULQDQ, Self::AVX),
            (Self::AVX_VNNI, Self::AVX2),
            (Self::AVX_IFMA, Self::AVX2),
            (Self::AVX_NE_CONVERT, Self::AVX2),
            (Self::AVX_VNNI_INT8, Self::AVX2),
            (Self::AVX_VNNI_INT16, Self::AVX2),
            (Self::SHA512, Self::AVX2),
            (Self::SM3, Self::AVX),
            (Self::SM4, Self::AVX2),
            (Self::XOP, Self::AVX),
            (Self::FMA4, Self::AVX),
            (Self::WIDEKL, Self::KL),
            (Self::KL, Self::SSE2),
            (Self::AMX_INT8, Self::AMX_TILE),
            (Self::AMX_BF16, Self::AMX_TILE),
            (Self::AMX_FP16, Self::AMX_TILE),
            (Self::AMX_COMPLEX, Self::AMX_TILE),
            (Self::AMX_FP8, Self::AMX_TILE),
            (Self::AMX_MOVRS, Self::AMX_TILE),
            (Self::AMX_AVX512, Self::AMX_TILE),
            (Self::AMX_AVX512, Self::AVX10_2),
            (Self::AVX10_2, Self::AVX10_1),
            (Self::AES, Self::SSE2),
            (Self::PCLMUL, Self::SSE2),
            (Self::SHA, Self::SSE2),
            (Self::XSAVEOPT, Self::XSAVE),
            (Self::XSAVEC, Self::XSAVE),
            (Self::XSAVES, Self::XSAVE),
        ];
        loop {
            let before = f;
            for (a, b) in implies {
                if f.contains(*a) {
                    f = f.union(*b);
                }
            }
            if f == before {
                return f;
            }
        }
    }

    fn without_dependents(self, removed: Self) -> Self {
        // Disabling a feature disables everything that implies it.
        let mut f = self.without(removed);
        loop {
            let before = f;
            for (_, feat) in Self::NAMES {
                if feat.with_implied().contains(removed) && *feat != removed {
                    f = f.without(*feat);
                }
            }
            if f == before {
                return f;
            }
        }
    }

    /// Look up a feature by its LLVM `-mattr` name.
    pub fn by_name(name: &str) -> Option<Self> {
        let name = match name {
            "sse4_1" | "sse41" => "sse4.1",
            "sse4_2" | "sse42" => "sse4.2",
            "bmi1" => "bmi",
            "pclmulqdq" => "pclmul",
            "prefetchw" => "prfchw",
            "avx10.1-512" => "avx10.1",
            "avx10.2-512" => "avx10.2",
            other => other,
        };
        if name == "apxf" {
            return Some(Self::APXF);
        }
        Self::NAMES
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, f)| *f)
    }

    /// Apply a comma-separated `-mattr` style list: `+avx2,-fma` (a bare name enables).
    pub fn apply_list(self, list: &str) -> Result<Self, String> {
        let mut f = self;
        for item in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let (enable, name) = match item.as_bytes()[0] {
                b'+' => (true, &item[1..]),
                b'-' => (false, &item[1..]),
                _ => (true, item),
            };
            let name = name.to_ascii_lowercase();
            let Some(feat) = Self::by_name(&name) else {
                return Err(format!("unknown x86 feature `{name}`"));
            };
            f = if enable {
                f.union(feat).with_implied()
            } else {
                f.without_dependents(feat)
            };
        }
        Ok(f)
    }

    /// Features of a named CPU or CPU level.
    pub fn for_cpu(cpu: &str) -> Option<Self> {
        // The sets were derived from LLVM's own CPU definitions (by compiling one probe per
        // feature with `llc -mcpu=...`), restricted to the extensions this assembler gates.
        let v2 = Self::BASELINE
            .union(Self::SSE3)
            .union(Self::SSSE3)
            .union(Self::SSE41)
            .union(Self::SSE42)
            .union(Self::POPCNT)
            .union(Self::CX16);
        let v3 = v2
            .union(Self::AVX)
            .union(Self::AVX2)
            .union(Self::FMA)
            .union(Self::F16C)
            .union(Self::BMI1)
            .union(Self::BMI2)
            .union(Self::LZCNT)
            .union(Self::MOVBE)
            .union(Self::XSAVE);
        let avx512 = Self::AVX512F
            .union(Self::AVX512BW)
            .union(Self::AVX512DQ)
            .union(Self::AVX512VL)
            .union(Self::AVX512CD);
        let v4 = v3.union(avx512);
        let hsw = v3
            .union(Self::PCLMUL)
            .union(Self::RDRND)
            .union(Self::XSAVEOPT)
            .union(Self::FSGSBASE)
            .union(Self::INVPCID);
        let skx = hsw
            .union(avx512)
            .union(Self::AES)
            .union(Self::RDSEED)
            .union(Self::XSAVEC)
            .union(Self::XSAVES)
            .union(Self::CLFLUSHOPT)
            .union(Self::CLWB)
            .union(Self::ADX)
            .union(Self::PREFETCHW);
        // Ice Lake client and Rocket Lake have no `clwb` and no `wbnoinvd`.
        let icl_client = skx
            .without(Self::CLWB)
            .union(Self::SHA)
            .union(Self::RDPID)
            .union(Self::AVX512VNNI)
            .union(Self::AVX512IFMA)
            .union(Self::AVX512VBMI)
            .union(Self::AVX512VBMI2)
            .union(Self::AVX512BITALG)
            .union(Self::AVX512VPOPCNTDQ)
            .union(Self::GFNI)
            .union(Self::VAES)
            .union(Self::VPCLMULQDQ);
        let icl_server = icl_client.union(Self::CLWB).union(Self::WBNOINVD);
        let tgl = icl_client
            .union(Self::CLWB)
            .union(Self::AVX512VP2INTERSECT)
            .union(Self::MOVDIRI)
            .union(Self::MOVDIR64B)
            .union(Self::CET);
        let spr = icl_server
            .union(Self::AVX512BF16)
            .union(Self::AVX512FP16)
            .union(Self::AVX_VNNI)
            .union(Self::SERIALIZE)
            .union(Self::CLDEMOTE)
            .union(Self::MOVDIRI)
            .union(Self::MOVDIR64B)
            .union(Self::ENQCMD)
            .union(Self::CET);
        Some(match cpu {
            "x86-64" | "generic" => Self::BASELINE,
            "x86-64-v2" | "nehalem" => v2,
            "x86-64-v3" => v3,
            "haswell" => hsw,
            "x86-64-v4" => v4,
            "skylake-avx512" | "skx" => skx,
            "cascadelake" => skx.union(Self::AVX512VNNI),
            "cooperlake" => skx.union(Self::AVX512VNNI).union(Self::AVX512BF16),
            "icelake-client" | "icelake_client" | "rocketlake" => icl_client,
            "icelake-server" | "icelake_server" => icl_server,
            "tigerlake" => tgl,
            "sapphirerapids" | "emeraldrapids" | "graniterapids" | "graniterapids-d"
            | "graniterapids_d" => spr,
            "znver4" => icl_server
                .union(Self::AVX512BF16)
                .union(Self::SSE4A)
                .union(Self::CET),
            "max" => Self::ALL,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::X86Features as F;

    #[test]
    fn cpu_tables_pin_newer_extensions() {
        let has = |cpu: &str, f: F| F::for_cpu(cpu).unwrap().contains(f);
        assert!(has("sapphirerapids", F::AVX_VNNI));
        assert!(has("graniterapids", F::AVX_VNNI));
        assert!(!has("icelake-server", F::AVX_VNNI));
        assert!(has("tigerlake", F::CET));
        assert!(has("znver4", F::CET));
        assert!(has("sapphirerapids", F::CET));
        assert!(!has("icelake-server", F::CET));
        assert!(!has("x86-64", F::SSE3));
    }
}

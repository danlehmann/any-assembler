//! Instruction-set feature flags and CPU names.

/// A set of enabled x86-64 instruction-set extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct X86Features(u64);

macro_rules! features {
    ($($name:ident = $bit:expr, $text:expr;)*) => {
        impl X86Features {
            $(pub const $name: X86Features = X86Features(1 << $bit);)*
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
}

impl X86Features {
    pub const NONE: X86Features = X86Features(0);

    /// The baseline of LLVM's `x86-64` CPU.
    pub const BASELINE: X86Features =
        X86Features(Self::X87.0 | Self::MMX.0 | Self::SSE.0 | Self::SSE2.0);

    /// Every feature this assembler knows about.
    pub const ALL: X86Features = X86Features((1 << 47) - 1);

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn from_bits(bits: u64) -> Self {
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
            "avx512vl" | "avx512bw" | "avx512dq" | "avx512cd" | "avx512f" => name,
            other => other,
        };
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
        let v4 = v3
            .union(Self::AVX512F)
            .union(Self::AVX512BW)
            .union(Self::AVX512DQ)
            .union(Self::AVX512VL)
            .union(Self::AVX512CD);
        Some(match cpu {
            "x86-64" | "generic" => Self::BASELINE,
            "x86-64-v2" | "nehalem" => v2,
            "x86-64-v3" | "haswell" => v3.union(Self::AES).union(Self::PCLMUL),
            "x86-64-v4" | "skylake-avx512" | "skx" => v4.union(Self::AES).union(Self::PCLMUL),
            "max" | "native" => Self::ALL,
            _ => return None,
        })
    }
}

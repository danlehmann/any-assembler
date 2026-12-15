//! Smoke test for the `llc` reference path used by the backends whose Rust
//! targets have no prebuilt libcore: data directives must come back
//! unchanged, at the requested base, for every supported triple.

mod common;

use common::{LlcTarget, llc_bytes};

const TARGETS: &[LlcTarget] = &[
    LlcTarget {
        triple: "aarch64-unknown-none-elf",
        cpu: None,
        mattr: None,
        emulation: "aarch64elf",
    },
    LlcTarget {
        triple: "x86_64-unknown-none-elf",
        cpu: None,
        mattr: None,
        emulation: "elf_x86_64",
    },
    LlcTarget {
        triple: "mips-unknown-linux-gnu",
        cpu: None,
        mattr: None,
        emulation: "elf32btsmip",
    },
    LlcTarget {
        triple: "mipsel-unknown-linux-gnu",
        cpu: None,
        mattr: None,
        emulation: "elf32ltsmip",
    },
    LlcTarget {
        triple: "mips64-unknown-linux-gnuabi64",
        cpu: None,
        mattr: None,
        emulation: "elf64btsmip",
    },
    LlcTarget {
        triple: "mips64el-unknown-linux-gnuabi64",
        cpu: None,
        mattr: None,
        emulation: "elf64ltsmip",
    },
    LlcTarget {
        triple: "powerpc-unknown-linux-gnu",
        cpu: None,
        mattr: None,
        emulation: "elf32ppc",
    },
    LlcTarget {
        triple: "powerpc64-unknown-linux-gnu",
        cpu: None,
        mattr: None,
        emulation: "elf64ppc",
    },
    LlcTarget {
        triple: "powerpc64le-unknown-linux-gnu",
        cpu: None,
        mattr: None,
        emulation: "elf64lppc",
    },
    LlcTarget {
        triple: "riscv64-unknown-elf",
        cpu: None,
        mattr: Some("+zbb"),
        emulation: "elf64lriscv",
    },
];

#[test]
fn llc_assembles_data_for_every_target() {
    for target in TARGETS {
        let bytes = llc_bytes(".byte 1, 2, 3, 0x22\n.ascii \"\\\"\"", target, 0x1000, &[]);
        assert_eq!(bytes, [1, 2, 3, 0x22, b'"'], "{}", target.triple);
        let bytes = llc_bytes(".ascii \"\\\\\"", target, 0, &[]);
        assert_eq!(bytes, [b'\\'], "{}", target.triple);
    }
}

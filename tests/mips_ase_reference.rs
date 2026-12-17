//! Differential tests for the MIPS application-specific extensions (DSP, MT, virtualization,
//! EVA, CRC, GINV, MSA) against LLVM's integrated assembler (`llc`).
//!
//! Like `mips_reference.rs`, the fixtures are shared: one corpus per input group
//! (`tests/mips_ase/corpus_{dsp,mt,msa,virt_eva_ginv_crc}.txt`) and one `allow.txt`, generated
//! by `tools/mips_fixtures/runase.sh`.  Each configuration (revision plus extensions, enabled on
//! the command line or by `.set`) is checked against its slice of them; see `common::fixtures`.

mod common;

use any_assembler::{AsmConfig, MipsTarget, Target, assemble};
use common::{LlcTarget, llc_bytes, remap_text_section};

#[derive(Clone, Copy)]
struct Variant {
    /// The `--target` name.
    name: &'static str,
    triple: &'static str,
    emulation: &'static str,
}

const BE32: Variant = Variant {
    name: "mips",
    triple: "mips-unknown-linux-gnu",
    emulation: "elf32btsmip",
};
const LE32: Variant = Variant {
    name: "mipsel",
    triple: "mipsel-unknown-linux-gnu",
    emulation: "elf32ltsmip",
};
const BE64: Variant = Variant {
    name: "mips64",
    triple: "mips64-unknown-linux-gnuabi64",
    emulation: "elf64btsmip",
};
const LE64: Variant = Variant {
    name: "mips64el",
    triple: "mips64el-unknown-linux-gnuabi64",
    emulation: "elf64ltsmip",
};

/// A revision plus extensions: `ext` is the `--extensions` list, `mattr` the same for LLVM.
#[derive(Clone, Copy)]
struct Cfg {
    cpu: &'static str,
    ext: &'static str,
    mattr: &'static str,
}

const FOOTER: &str = "\nfoo:\n.word 0x7f7f7f7f\nbar:\n.word 0x7e7e7e7e\n";

fn target(v: Variant, c: Cfg) -> MipsTarget {
    let ext = (!c.ext.is_empty()).then_some(c.ext);
    MipsTarget::from_cli(v.name, None, Some(c.cpu), ext)
        .unwrap_or_else(|e| panic!("{} {}: {e}", v.name, c.cpu))
}

fn config(v: Variant, c: Cfg) -> AsmConfig {
    AsmConfig::new(Target::Mips(target(v, c))).with_base_address(0x1000)
}

fn llc_target(v: Variant, c: Cfg) -> LlcTarget {
    LlcTarget {
        triple: v.triple,
        cpu: Some(c.cpu),
        mattr: (!c.mattr.is_empty()).then_some(c.mattr),
        emulation: v.emulation,
    }
}

fn llvm_bytes(source: &str, v: Variant, c: Cfg) -> Vec<u8> {
    llc_bytes(&remap_text_section(source), &llc_target(v, c), 0x1000, &[])
}

fn llvm_rejects(source: &str, v: Variant, c: Cfg) -> bool {
    let source = remap_text_section(source);
    let target = llc_target(v, c);
    std::panic::catch_unwind(move || llc_bytes(&source, &target, 0x1000, &[])).is_err()
}

/// Compare the linked bytes of `source` (plus the footer) against LLVM.
fn check(source: &str, v: Variant, c: Cfg) {
    let source = format!("{source}{FOOTER}");
    let expected = llvm_bytes(&source, v, c);
    let output = assemble(&source, &config(v, c))
        .unwrap_or_else(|e| panic!("{} {}: {e}\n{source}", v.name, c.cpu));
    let actual = output.text_bytes();
    if actual != expected.as_slice() {
        let at = actual
            .iter()
            .zip(&expected)
            .position(|(a, b)| a != b)
            .unwrap_or(actual.len().min(expected.len()));
        panic!(
            "{} {} {}: bytes differ at offset {at:#x}: expected {:02x?}, actual {:02x?} \
             (lengths {} and {})\n{source}",
            v.name,
            c.cpu,
            c.ext,
            &expected[at.saturating_sub(4)..(at + 8).min(expected.len())],
            &actual[at.saturating_sub(4)..(at + 8).min(actual.len())],
            expected.len(),
            actual.len()
        );
    }
}

/// Both LLVM and this assembler must reject `source`; ours must mention `needle`.
fn check_error(source: &str, v: Variant, c: Cfg, needle: &str) {
    let source = format!("{source}{FOOTER}");
    match assemble(&source, &config(v, c)) {
        Ok(output) => panic!(
            "{} {}: expected an error containing {needle:?}, got {:02x?}\n{source}",
            v.name,
            c.cpu,
            output.text_bytes()
        ),
        Err(e) => assert!(
            e.to_string().contains(needle),
            "{} {}: error `{e}` does not contain {needle:?}\n{source}",
            v.name,
            c.cpu
        ),
    }
    assert!(
        llvm_rejects(&source, v, c),
        "{} {}: LLVM accepts input this assembler rejects:\n{source}",
        v.name,
        c.cpu
    );
}

/// The shared corpora and allow-list of the suite (`tools/mips_fixtures/merge.py`).
const CORPORA: [&str; 4] = [
    include_str!("mips_ase/corpus_dsp.txt"),
    include_str!("mips_ase/corpus_msa.txt"),
    include_str!("mips_ase/corpus_mt.txt"),
    include_str!("mips_ase/corpus_virt_eva_ginv_crc.txt"),
];
const ALLOW: &str = include_str!("mips_ase/allow.txt");

/// The fixture set of one configuration (`tag` names it in the corpus files); see
/// `common::fixtures`.  `header` is placed before every line (the `.set` that enables the
/// extension in the `_set` fixtures).
fn check_fixture_set(tag: &str, variants: &[Variant], c: Cfg, header: &str) {
    let header = if header.is_empty() {
        String::new()
    } else {
        format!("{header}\n")
    };
    for &v in variants {
        let ours = |source: &str| {
            assemble(source, &config(v, c))
                .map(|o| o.text_bytes().to_vec())
                .map_err(|e| e.to_string())
        };
        let llc = |source: &str| {
            let source = remap_text_section(source);
            let target = llc_target(v, c);
            std::panic::catch_unwind(move || llc_bytes(&source, &target, 0x1000, &[])).ok()
        };
        let env = common::fixtures::Env {
            label: format!("{} {tag}", v.name),
            header: &header,
            footer: FOOTER,
            halfword: true,
            ours: &ours,
            llc: &llc,
        };
        common::fixtures::run_config(tag, &env, &CORPORA, ALLOW);
    }
}

macro_rules! fixtures {
    ($($name:ident: $tag:literal, $cpu:literal, $ext:literal, $mattr:literal, $header:literal,
       [$($v:ident),+];)+) => {
        $(
            #[test]
            fn $name() {
                check_fixture_set(
                    $tag,
                    &[$($v),+],
                    Cfg { cpu: $cpu, ext: $ext, mattr: $mattr },
                    $header,
                );
            }
        )+
    };
}

fixtures! {
    dsp_r2_dsp: "mips32r2_dsp", "mips32r2", "dsp", "+dsp", "", [BE32, LE32];
    dsp_r2_dspr2: "mips32r2_dspr2", "mips32r2", "dspr2", "+dspr2", "", [BE32, LE32];
    dsp_r5_dspr3: "mips32r5_dspr3", "mips32r5", "dspr3", "+dspr3", "", [BE32, LE32];
    dsp_64_dsp: "mips64r2_dsp", "mips64r2", "dsp", "+dsp", "", [BE64, LE64];
    dsp_64_dspr2: "mips64r5_dspr2", "mips64r5", "dspr2", "+dspr2", "", [BE64, LE64];
    dsp_r1_dsp: "mips32_dsp", "mips32", "dsp", "+dsp", "", [BE32];
    dsp_off: "mips32", "mips32", "", "", "", [BE32];
    dsp_set: "mips32r2_setdsp", "mips32r2", "", "", ".set dspr2", [BE32, LE32];
    mt_32: "mips32r2_mt", "mips32r2", "mt", "+mt", "", [BE32, LE32];
    mt_64: "mips64r2_mt", "mips64r2", "mt", "+mt", "", [BE64, LE64];
    mt_set: "mips32r2_setmt", "mips32r2", "", "", ".set mt", [BE32, LE32];
    virt_eva_r5: "mips32r5_virt_eva", "mips32r5", "virt,eva", "+virt,+eva", "", [BE32, LE32];
    virt_eva_64r5: "mips64r5_virt_eva", "mips64r5", "virt,eva", "+virt,+eva", "", [BE64, LE64];
    eva_r2: "mips32r2_eva", "mips32r2", "eva", "+eva", "", [BE32, LE32];
    virt_r2: "mips32r2_virt", "mips32r2", "virt", "+virt", "", [BE32];
    crc_ginv_r6: "mips32r6_crc_ginv", "mips32r6", "crc,ginv", "+crc,+ginv", "", [BE32, LE32];
    crc_ginv_eva_64r6: "mips64r6_crc_ginv_eva", "mips64r6", "crc,ginv,eva", "+crc,+ginv,+eva", "",
        [BE64, LE64];
    virt_set: "mips32r5_setvirt", "mips32r5", "", "", ".set virt", [BE32, LE32];
    crc_ginv_set: "mips32r6_setcrc_ginv", "mips32r6", "", "", ".set crc\n.set ginv", [BE32, LE32];
    msa_r5: "mips32r5_msa_fp64", "mips32r5", "msa,fp64", "+msa,+fp64", "", [BE32, LE32];
    msa_r6: "mips32r6_msa", "mips32r6", "msa", "+msa", "", [BE32, LE32];
    msa_64r6: "mips64r6_msa", "mips64r6", "msa", "+msa", "", [BE64, LE64];
    msa_64r2: "mips64r2_msa", "mips64r2", "msa", "+msa", "", [BE64, LE64];
    msa_set: "mips64r6_setmsa", "mips64r6", "", "", ".set msa", [BE64, LE64];
    // The same extensions inside microMIPS code.
    mm_dsp_r2: "mips32r2_dsp_micromips", "mips32r2", "dsp,micromips", "+dsp,+micromips", "",
        [BE32];
    mm_dspr2_r2: "mips32r2_dspr2_micromips", "mips32r2", "dspr2,micromips",
        "+dspr2,+micromips", "", [LE32];
    mm_dspr3_r5: "mips32r5_dspr3_micromips", "mips32r5", "dspr3,micromips",
        "+dspr3,+micromips", "", [BE32];
    mm_mt: "mips32r2_mt_micromips", "mips32r2", "mt,micromips", "+mt,+micromips", "",
        [BE32, LE32];
    mm_virt_eva: "mips32r5_virt_eva_micromips", "mips32r5", "virt,eva,micromips",
        "+virt,+eva,+micromips", "", [BE32, LE32];
    mm_crc_ginv: "mips32r6_crc_ginv_micromips", "mips32r6", "crc,ginv,micromips",
        "+crc,+ginv,+micromips", "", [BE32];
    mm_crc_ginv_eva: "mips32r6_crc_ginv_eva_micromips", "mips32r6", "crc,ginv,eva,micromips",
        "+crc,+ginv,+eva,+micromips", "", [LE32];
    mm_msa: "mips32r5_msa_fp64_micromips", "mips32r5", "msa,fp64,micromips",
        "+msa,+fp64,+micromips", "", [BE32];
}

const R2: Cfg = Cfg {
    cpu: "mips32r2",
    ext: "",
    mattr: "",
};
const R6: Cfg = Cfg {
    cpu: "mips32r6",
    ext: "",
    mattr: "",
};

#[test]
fn set_directives_enable_and_disable_extensions() {
    for v in [BE32, LE32] {
        for source in [
            ".set dsp\naddq.ph $4, $5, $6",
            ".set dspr2\nabsq_s.qb $4, $5\naddq.ph $4, $5, $6",
            // Extensions do not follow the architecture: neither `.set mips32` nor `.set mips1`
            // switch the DSP off.
            ".set dsp\n.set mips32\naddq.ph $4, $5, $6",
            ".set dsp\n.set mips1\naddq.ph $4, $5, $6",
            ".set dsp\n.set mips32r6\naddq.ph $4, $5, $6",
            ".set push\n.set dsp\naddq.ph $4, $5, $6\n.set pop\nnop",
            ".set nodsp\n.set dspr2\nabsq_s.qb $4, $5",
            ".set msa\naddv.b $w1, $w2, $w3",
            ".set mt\nmftr $4, $5, 0, 0, 0",
            ".set mips32r5\n.set virt\nhypcall",
            ".set mips32r5\n.set virt\n.set mips32r6\nhypcall",
            ".set mips32r6\n.set crc\ncrc32b $4, $5, $4",
            ".set mips32r6\n.set ginv\nginvi $4",
            ".set mips3d\n.set nomips3d\n.set nomips16\nnop",
        ] {
            check(source, v, R2);
        }
        for (source, needle) in [
            (".set dsp\n.set nodsp\naddq.ph $4, $5, $6", "CPU feature"),
            (".set dsp\nabsq_s.qb $4, $5", "CPU feature"),
            (".set dspr2\n.set nodsp\nabsq_s.qb $4, $5", "CPU feature"),
            (".set dsp\n.set mips0\naddq.ph $4, $5, $6", "CPU feature"),
            (
                ".set push\n.set dsp\n.set pop\naddq.ph $4, $5, $6",
                "CPU feature",
            ),
            (".set msa\n.set nomsa\naddv.b $w1, $w2, $w3", "CPU feature"),
            (".set mt\n.set nomt\nmftr $4, $5, 0, 0, 0", "CPU feature"),
            // The virtualization ASE needs release 5, the CRC and GINV ASEs release 6.
            (".set virt\nhypcall", "CPU feature"),
            (
                ".set mips32r5\n.set virt\n.set mips32r2\nhypcall",
                "CPU feature",
            ),
            (".set mips32r5\nhypcall", "CPU feature"),
            (".set crc\ncrc32b $4, $5, $4", "CPU feature"),
            (".set ginv\nginvi $4", "CPU feature"),
            // `.set` names LLVM does not know.
            (".set dspr3", "unsupported"),
            (".set nodspr2", "unsupported"),
            (".set eva", "unsupported"),
            (".set noeva", "unsupported"),
            (".set xpa", "unsupported"),
            (".set mxu", "unsupported"),
            (".set smartmips", "unsupported"),
            // Extension instructions without the extension.
            ("addq.ph $4, $5, $6", "CPU feature"),
            ("lbe $4, 0($5)", "CPU feature"),
            ("addv.b $w1, $w2, $w3", "CPU feature"),
            ("mftr $4, $5, 0, 0, 0", "CPU feature"),
        ] {
            check_error(source, v, R2, needle);
        }
    }
    // `.set dsp` is accepted on release 6 (only the command-line feature is refused).
    check(".set dsp\naddq.ph $4, $5, $6", BE32, R6);
}

#[test]
fn command_line_extension_lists() {
    let ok = |target: &str, cpu: &str, ext: &str| {
        MipsTarget::from_cli(target, None, Some(cpu), Some(ext))
    };
    assert!(ok("mips", "mips32r2", "dsp,dspr2,mt").is_ok());
    assert!(ok("mips", "mips32r2", "+dsp,+mt").is_ok());
    assert!(ok("mips", "mips32r2", "msa,fp64").is_ok());
    assert!(ok("mips", "mips32r6", "msa").is_ok());
    assert!(ok("mips64", "mips64r2", "msa").is_ok());
    assert!(ok("mips", "mips32r5", "virt,eva,micromips").is_ok());
    // LLVM refuses these configurations.
    assert!(ok("mips", "mips32r6", "dsp").is_err());
    assert!(ok("mips", "mips32r2", "msa").is_err());
    assert!(ok("mips64", "mips64r2", "micromips").is_err());
    assert!(ok("mips", "mips32r2", "mips16").is_err());
    assert!(ok("mips", "mips32r2", "bogus").is_err());
}

#[test]
fn extension_instructions_need_their_extension_on_the_command_line() {
    let dsp = Cfg {
        cpu: "mips32r2",
        ext: "dsp",
        mattr: "+dsp",
    };
    for v in [BE32, LE32] {
        // `dsp` alone excludes the revision 2 instructions.
        check("addq.ph $4, $5, $6", v, dsp);
        check_error("absq_s.qb $4, $5", v, dsp, "CPU feature");
        // `.set nodsp` removes the command-line extension too.
        check_error(".set nodsp\naddq.ph $4, $5, $6", v, dsp, "CPU feature");
    }
}

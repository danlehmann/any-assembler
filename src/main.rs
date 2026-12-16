use std::collections::HashMap;
use std::process;

#[cfg(feature = "aarch64")]
use any_assembler::AArch64Target;
#[cfg(feature = "mips")]
use any_assembler::MipsTarget;
#[cfg(feature = "powerpc")]
use any_assembler::PowerPcTarget;
#[cfg(feature = "x86")]
use any_assembler::X86Target;
#[cfg(feature = "arm")]
use any_assembler::{ArmTarget, Cpu, Isa};
use any_assembler::{AsmConfig, Target, assemble};
#[cfg(feature = "riscv")]
use any_assembler::{Extensions, RiscVTarget, Xlen};

/// Every `--target` name, with the cargo feature that provides it and whether
/// that feature is compiled in.
const TARGETS: &[(&str, &str, bool)] = &[
    ("arm", "arm", cfg!(feature = "arm")),
    ("riscv32", "riscv", cfg!(feature = "riscv")),
    ("riscv64", "riscv", cfg!(feature = "riscv")),
    ("aarch64", "aarch64", cfg!(feature = "aarch64")),
    ("x86_64", "x86", cfg!(feature = "x86")),
    ("mips", "mips", cfg!(feature = "mips")),
    ("mipsel", "mips", cfg!(feature = "mips")),
    ("mips64", "mips", cfg!(feature = "mips")),
    ("mips64el", "mips", cfg!(feature = "mips")),
    ("powerpc", "powerpc", cfg!(feature = "powerpc")),
    ("powerpc64", "powerpc", cfg!(feature = "powerpc")),
    ("powerpc64le", "powerpc", cfg!(feature = "powerpc")),
];

/// The `--target` names compiled into this build.
fn enabled_targets() -> Vec<&'static str> {
    TARGETS
        .iter()
        .filter(|(_, _, enabled)| *enabled)
        .map(|(name, _, _)| *name)
        .collect()
}

fn not_enabled(what: &str, feature: &str) -> String {
    format!("{what} is not enabled in this build (cargo feature `{feature}`)")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        let targets = enabled_targets();
        let targets = if targets.is_empty() {
            "(none: no architecture feature is enabled in this build)".to_string()
        } else {
            targets.join(", ")
        };
        eprintln!(
            "Usage: {} <input.s> -o <output.bin> [--target TARGET] \
             [--isa thumb|a32] [--cpu CPU] [--march rvXX...] [--extensions LIST] \
             [--base ADDR] [--section-base NAME=ADDR]\n\
             TARGET: {targets}",
            args[0]
        );
        process::exit(1);
    }

    let mut input = None;
    let mut output = None;
    let mut target = None;
    let mut isa = None;
    let mut cpu = None;
    let mut march = None;
    let mut extensions = None;
    let mut base_address = 0u64;
    let mut section_bases = HashMap::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                output = Some(require_arg(&args, i, "-o").clone());
            }
            "--target" => {
                i += 1;
                target = Some(require_arg(&args, i, "--target").clone());
            }
            "--isa" => {
                i += 1;
                isa = Some(require_arg(&args, i, "--isa").clone());
            }
            "--cpu" => {
                i += 1;
                cpu = Some(require_arg(&args, i, "--cpu").clone());
            }
            "--march" => {
                i += 1;
                march = Some(require_arg(&args, i, "--march").clone());
            }
            "--extensions" => {
                i += 1;
                extensions = Some(require_arg(&args, i, "--extensions").clone());
            }
            "--base" => {
                i += 1;
                base_address = parse_address_arg(require_arg(&args, i, "--base"), "--base");
            }
            "--section-base" => {
                i += 1;
                let arg = require_arg(&args, i, "--section-base");
                let (name, addr) = arg.split_once('=').unwrap_or_else(|| {
                    eprintln!("--section-base expects NAME=ADDR, got `{arg}`");
                    process::exit(1);
                });
                if name.is_empty() {
                    eprintln!("--section-base requires a non-empty section name");
                    process::exit(1);
                }
                section_bases.insert(name.to_string(), parse_address_arg(addr, "--section-base"));
            }
            _ => {
                input = Some(args[i].clone());
            }
        }
        i += 1;
    }

    let input = input.unwrap_or_else(|| {
        eprintln!("No input file specified");
        process::exit(1);
    });
    let output = output.unwrap_or_else(|| {
        eprintln!("No output file specified (use -o)");
        process::exit(1);
    });

    let source = std::fs::read_to_string(&input).unwrap_or_else(|e| {
        eprintln!("Cannot read {input}: {e}");
        process::exit(1);
    });

    let target = select_target(
        target.as_deref(),
        march.as_deref(),
        extensions.as_deref(),
        cpu.as_deref(),
        isa.as_deref(),
        &source,
    );

    let config = AsmConfig {
        target,
        base_address,
        section_bases,
    };
    match assemble(&source, &config) {
        Ok(out) => {
            let bytes = out.text_bytes();
            std::fs::write(&output, bytes).unwrap_or_else(|e| {
                eprintln!("Cannot write {output}: {e}");
                process::exit(1);
            });
        }
        Err(e) => {
            eprintln!("{input}: {e}");
            process::exit(1);
        }
    }
}

fn select_target(
    target: Option<&str>,
    march: Option<&str>,
    extensions: Option<&str>,
    cpu: Option<&str>,
    isa: Option<&str>,
    source: &str,
) -> Target {
    if let Some(name) = target {
        match TARGETS.iter().find(|(known, _, _)| *known == name) {
            Some((_, feature, false)) => fail(not_enabled(&format!("target `{name}`"), feature)),
            Some(_) => {}
            None => {
                let enabled = enabled_targets();
                let hint = if enabled.is_empty() {
                    "no architecture feature is enabled in this build".to_string()
                } else {
                    format!("expected {}", enabled.join(", "))
                };
                fail(format!("Unknown target `{name}` ({hint})"))
            }
        }
        if let Some(target) = select_other_target(name, march, cpu, isa, extensions) {
            return target;
        }
    }

    let riscv_xlen = match target {
        Some("riscv32") => Some(32),
        Some("riscv64") => Some(64),
        _ => None,
    };
    if march.is_some() || riscv_xlen.is_some() {
        if target == Some("arm") {
            fail("--march is only valid for RISC-V targets");
        }
        if isa.is_some() || cpu.is_some() {
            fail("--isa and --cpu are only valid for ARM targets");
        }
        return select_riscv(riscv_xlen, march, extensions);
    }

    if extensions.is_some() {
        fail("--extensions is only valid for RISC-V targets");
    }
    if target.is_none() && !cfg!(feature = "arm") {
        let enabled = enabled_targets();
        if enabled.is_empty() {
            fail("no architecture is enabled in this build (enable a cargo feature such as `arm`)");
        }
        fail(format!(
            "--target is required in this build, which has no default `arm` target \
             (expected {})",
            enabled.join(", ")
        ));
    }
    select_arm(isa, cpu, source)
}

#[cfg(feature = "riscv")]
fn select_riscv(xlen: Option<u8>, march: Option<&str>, extensions: Option<&str>) -> Target {
    let riscv_from_target = xlen.map(|bits| if bits == 32 { Xlen::X32 } else { Xlen::X64 });
    let parsed_march = march.map(|march| {
        RiscVTarget::from_march(march).unwrap_or_else(|error| fail(format!("--march: {error}")))
    });
    let xlen = match (riscv_from_target, parsed_march) {
        (Some(requested), Some(parsed)) if requested != parsed.xlen => fail(format!(
            "--target and --march disagree about XLEN ({requested:?} vs {:?})",
            parsed.xlen
        )),
        (Some(requested), _) => requested,
        (None, Some(parsed)) => parsed.xlen,
        (None, None) => fail("internal error: no RISC-V target selected"),
    };
    let extensions = match (extensions, parsed_march) {
        (Some(_), Some(_)) => fail("use either --march or --extensions, not both"),
        (Some(list), None) => Extensions::parse_list(list)
            .unwrap_or_else(|error| fail(format!("--extensions: {error}"))),
        (None, Some(parsed)) => parsed.extensions,
        (None, None) => Extensions::I,
    };
    Target::RiscV(RiscVTarget::new(xlen, extensions))
}

#[cfg(not(feature = "riscv"))]
fn select_riscv(_: Option<u8>, _: Option<&str>, _: Option<&str>) -> Target {
    fail(not_enabled("RISC-V (selected by --march)", "riscv"))
}

#[cfg(feature = "arm")]
fn select_arm(isa: Option<&str>, cpu: Option<&str>, source: &str) -> Target {
    let isa = match isa {
        Some("thumb") => Isa::Thumb,
        Some("a32") | Some("arm") => Isa::A32,
        Some(other) => fail(format!("Unknown ISA `{other}` (expected thumb or a32)")),
        None => {
            if source.contains(".thumb") {
                Isa::Thumb
            } else {
                Isa::A32
            }
        }
    };
    let cpu = match cpu {
        Some(name) => {
            Cpu::from_name(name).unwrap_or_else(|| fail(format!("Unknown ARM CPU `{name}`")))
        }
        None => match isa {
            Isa::Thumb => Cpu::CortexM4,
            Isa::A32 => Cpu::CortexA7,
        },
    };
    Target::Arm(ArmTarget::new(cpu, isa))
}

#[cfg(not(feature = "arm"))]
fn select_arm(_: Option<&str>, _: Option<&str>, _: &str) -> Target {
    fail(not_enabled("target `arm`", "arm"))
}

/// Targets other than ARM and RISC-V: each backend parses its own options.
///
/// Returns `None` for names handled elsewhere.  Names whose feature is
/// disabled never reach this function.
#[cfg(any(
    feature = "aarch64",
    feature = "x86",
    feature = "mips",
    feature = "powerpc"
))]
fn select_other_target(
    name: &str,
    march: Option<&str>,
    cpu: Option<&str>,
    isa: Option<&str>,
    extensions: Option<&str>,
) -> Option<Target> {
    let target = match name {
        #[cfg(feature = "aarch64")]
        "aarch64" => AArch64Target::from_cli(name, march, cpu, extensions).map(Target::AArch64),
        #[cfg(feature = "x86")]
        "x86_64" => X86Target::from_cli(name, march, cpu, extensions).map(Target::X86_64),
        #[cfg(feature = "mips")]
        "mips" | "mipsel" | "mips64" | "mips64el" => {
            MipsTarget::from_cli(name, march, cpu, extensions).map(Target::Mips)
        }
        #[cfg(feature = "powerpc")]
        "powerpc" | "powerpc64" | "powerpc64le" => {
            PowerPcTarget::from_cli(name, march, cpu, extensions).map(Target::PowerPc)
        }
        _ => return None,
    };
    if isa.is_some() {
        fail(format!("--isa is only valid for ARM targets, not `{name}`"));
    }
    Some(target.unwrap_or_else(|error| fail(format!("--target {name}: {error}"))))
}

/// Only ARM and/or RISC-V are enabled: there are no other targets.
#[cfg(not(any(
    feature = "aarch64",
    feature = "x86",
    feature = "mips",
    feature = "powerpc"
)))]
fn select_other_target(
    _name: &str,
    _march: Option<&str>,
    _cpu: Option<&str>,
    _isa: Option<&str>,
    _extensions: Option<&str>,
) -> Option<Target> {
    None
}

fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("{message}");
    process::exit(1);
}

/// Return the argument at `index`, exiting with a usage error if it is missing.
fn require_arg<'a>(args: &'a [String], index: usize, option: &str) -> &'a String {
    match args.get(index) {
        Some(arg) => arg,
        None => fail(format!("{option} requires an argument")),
    }
}

/// Parse an address argument: `0x...` hex or decimal, `_` separators allowed.
fn parse_address_arg(arg: &str, option: &str) -> u64 {
    let (digits, radix) =
        if let Some(hex) = arg.strip_prefix("0x").or_else(|| arg.strip_prefix("0X")) {
            (hex, 16)
        } else {
            (arg, 10)
        };
    let cleaned: String = digits.chars().filter(|c| *c != '_').collect();
    u64::from_str_radix(&cleaned, radix).unwrap_or_else(|_| {
        fail(format!(
            "{option}: invalid address `{arg}` (use decimal or 0x-prefixed hex)"
        ))
    })
}

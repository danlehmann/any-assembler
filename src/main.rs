use std::collections::HashMap;
use std::process;

use any_assembler::{
    AArch64Target, ArmTarget, AsmConfig, Cpu, Extensions, Isa, MipsTarget, PowerPcTarget,
    RiscVTarget, Target, X86Target, Xlen, assemble,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        eprintln!(
            "Usage: {} <input.s> -o <output.bin> [--target TARGET] \
             [--isa thumb|a32] [--cpu CPU] [--march rvXX...] [--extensions LIST] \
             [--base ADDR] [--section-base NAME=ADDR]\n\
             TARGET: arm, riscv32, riscv64, aarch64, x86_64, mips, mipsel, mips64, \
             mips64el, powerpc, powerpc64, powerpc64le",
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
    if let Some(name) = target
        && let Some(target) = select_other_target(name, march, cpu, isa, extensions)
    {
        return target;
    }

    let riscv_from_target = match target {
        Some("arm") => None,
        Some("riscv32") => Some(Xlen::X32),
        Some("riscv64") => Some(Xlen::X64),
        Some(other) => fail(format!(
            "Unknown target `{other}` (expected arm, riscv32, riscv64, aarch64, x86_64, \
             mips, mipsel, mips64, mips64el, powerpc, powerpc64, powerpc64le)"
        )),
        None => None,
    };

    if march.is_some() || riscv_from_target.is_some() {
        if target == Some("arm") {
            fail("--march is only valid for RISC-V targets");
        }
        if isa.is_some() || cpu.is_some() {
            fail("--isa and --cpu are only valid for ARM targets");
        }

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
        return Target::RiscV(RiscVTarget::new(xlen, extensions));
    }

    if extensions.is_some() {
        fail("--extensions is only valid for RISC-V targets");
    }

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

/// Targets other than ARM and RISC-V: each backend parses its own options.
fn select_other_target(
    name: &str,
    march: Option<&str>,
    cpu: Option<&str>,
    isa: Option<&str>,
    extensions: Option<&str>,
) -> Option<Target> {
    let target = match name {
        "aarch64" => AArch64Target::from_cli(name, march, cpu, extensions).map(Target::AArch64),
        "x86_64" => X86Target::from_cli(name, march, cpu, extensions).map(Target::X86_64),
        "mips" | "mipsel" | "mips64" | "mips64el" => {
            MipsTarget::from_cli(name, march, cpu, extensions).map(Target::Mips)
        }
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

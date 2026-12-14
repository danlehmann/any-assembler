use std::collections::HashMap;
use std::process;

use any_assembler::{AsmConfig, Isa, assemble};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 3 {
        eprintln!(
            "Usage: {} <input.s> -o <output.bin> [--isa thumb|a32] [--base ADDR] [--section-base NAME=ADDR]",
            args[0]
        );
        process::exit(1);
    }

    let mut input = None;
    let mut output = None;
    let mut isa = None;
    let mut base_address = 0u32;
    let mut section_bases = HashMap::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-o" => {
                i += 1;
                output = Some(require_arg(&args, i, "-o").clone());
            }
            "--isa" => {
                i += 1;
                isa = Some(match require_arg(&args, i, "--isa").as_str() {
                    "thumb" => Isa::Thumb,
                    "a32" | "arm" => Isa::A32,
                    other => {
                        eprintln!("Unknown ISA: {other}");
                        process::exit(1);
                    }
                });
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

    // Auto-detect ISA from source directives if not specified
    let default_isa = isa.unwrap_or_else(|| {
        if source.contains(".thumb") {
            Isa::Thumb
        } else {
            Isa::A32
        }
    });

    let config = AsmConfig {
        default_isa,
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

/// Return the argument at `index`, exiting with a usage error if it is missing.
fn require_arg<'a>(args: &'a [String], index: usize, option: &str) -> &'a String {
    match args.get(index) {
        Some(arg) => arg,
        None => {
            eprintln!("{option} requires an argument");
            process::exit(1);
        }
    }
}

/// Parse an address argument: `0x...` hex or decimal, `_` separators allowed.
fn parse_address_arg(arg: &str, option: &str) -> u32 {
    let (digits, radix) =
        if let Some(hex) = arg.strip_prefix("0x").or_else(|| arg.strip_prefix("0X")) {
            (hex, 16)
        } else {
            (arg, 10)
        };
    let cleaned: String = digits.chars().filter(|c| *c != '_').collect();
    u32::from_str_radix(&cleaned, radix).unwrap_or_else(|_| {
        eprintln!("{option}: invalid address `{arg}` (use decimal or 0x-prefixed hex)");
        process::exit(1);
    })
}

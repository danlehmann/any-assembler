//! Development helper for `tools/aarch64_sve`: assemble every line of a file separately.
//!
//! `cargo run --example aarch64_batch -- <lines.txt> <extensions>` prints, per input line, the
//! little-endian instruction word in hex or `ERR <message>`.  Lines starting with `!` are treated
//! as a group (separated by `|`) assembled together, printing the hex of all their bytes.

use any_assembler::{AArch64Target, AsmConfig, Target, assemble};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(path), Some(ext)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: aarch64_batch <lines.txt> <extensions>");
        std::process::exit(2);
    };
    let target = match AArch64Target::with_extensions(ext) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("bad extensions: {e}");
            std::process::exit(2);
        }
    };
    let cfg = AsmConfig::new(Target::AArch64(target)).with_base_address(0);
    let text = std::fs::read_to_string(path).expect("read lines");
    for line in text.lines() {
        let src = match line.strip_prefix('!') {
            Some(g) => g.replace('|', "\n"),
            None => line.to_string(),
        };
        match assemble(&src, &cfg) {
            Ok(out) => {
                let hex: String = out
                    .text_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                println!("{hex}");
            }
            Err(e) => println!("ERR {}", e.message.replace('\n', " ")),
        }
    }
}

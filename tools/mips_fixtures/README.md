# MIPS fixture generator

Regenerates `tests/mips/insns_<cpu>.s`, `rejects_<cpu>.s` and `allow_<cpu>.txt` for the 12
revisions checked by `tests/mips_reference.rs`, using LLVM (`llc`) as the oracle.

## Toolchain

Rust 1.100.1 with `llvm-tools-preview` (`rustup toolchain install 1.100.1 && rustup +1.100.1
component add llvm-tools-preview`). `llc_link.sh` takes `llc`, `rust-lld`, `llvm-objdump` and
`rust-objcopy` from `$(rustc +1.100.1 --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin`.
Also needs `python3` and `xxd`. Build the assembler first (`cargo build`).

## Running

    tools/mips_fixtures/runfx2.sh [OUTDIR]     # default OUTDIR: tests/mips; 12 revisions, 3 in parallel
    python3 tools/mips_fixtures/fixture2.py be32 mips32r2 OUTDIR inputs/*.s   # one revision

Environment variables: `MIPS_FIXTURE_BIN` (assembler, default `target/debug/any-assembler`),
`LLVM_BIN` / `LLVM_LIB` (override the toolchain dirs), `MIPS_FIXTURE_LIMIT` (command prefix
for llc/lld, e.g. a memory-limit wrapper), `MIPS_FIXTURE_CONFIGS` (space-separated
`variant:cpu` pairs to run a subset, e.g. `"be32:mips32r2 be64:mips64r2"`). A full run takes
several minutes; temporary files are removed on exit. Variants: `be32`, `le32`, `be64`,
`le64`; the committed fixtures are generated with the big-endian ones.

## Inputs

`inputs/*.s` are hand-written candidate lines (one instruction per line; lines starting with
`.` or `#` are skipped); `sw2.py 32|64` additionally sweeps macros over immediate values and
register forms. Lines are de-duplicated and processed in chunks of 350 followed by the
footer `foo:`/`bar:` labels, with a `.word 0xdeadbeef` marker between lines so that lines
can be compared individually.

## Outputs

- `insns_<cpu>.s`: lines LLVM accepts and this assembler assembles to identical bytes.
- `rejects_<cpu>.s`: a deterministic sample (every n-th) of lines LLVM rejects and this
  assembler rejects too.
- `allow_<cpu>.txt`: `kind<TAB>reason<TAB>line` for deliberate differences (`reject`: we
  reject what LLVM accepts, `differ`: both assemble but differently, `accept`: we accept
  what LLVM rejects). Reasons come from `reasons.py`; a difference with no reason makes
  `fixture2.py` exit 1 (UNCLASSIFIED) and print the line, so nothing is dropped silently.

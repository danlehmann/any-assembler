# MIPS fixture generator

Regenerates the fixtures of `tests/mips`, `tests/mips_micro` and `tests/mips_ase` (a corpus per
input group plus one allow-list per suite; see Outputs), using LLVM (`llc`) as the oracle.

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
register forms. `inputs/gen.sh DIR` writes the generated files `dsp.s`, `msa.s` (from the learner
specs plus `dsp_tail.s`/`msa_tail.s`) and `micro.s` (`gen_micro_inputs.py`); the runners call it,
and they are not committed (30k lines). Lines are de-duplicated and processed in chunks of 350
followed by the footer `foo:`/`bar:` labels, with a `.word 0xdeadbeef` marker between lines so
that lines can be compared individually.

## Outputs

`fixture2.py` classifies every candidate line of one configuration (a tag such as
`mips32r2` or `mips32r5_virt_eva_micromips`) and writes `insns_<tag>.s` (LLVM accepts, we match),
`rejects_<tag>.s` (a deterministic sample of the lines both reject), `allow_<tag>.txt`
(`kind<TAB>reason<TAB>line`), `inputs_<tag>.txt` and `selfdis_<tag>.txt` (the decoder quirks
found by the self-disassembly check) into a scratch directory; `merge.py` folds them into what
is committed, because most lines are the same in every configuration:

- `corpus_<topic>.txt`: `#configs tag...`, then `<hex mask><TAB><line>`; bit n of the mask says
  that LLVM and this assembler agree on the line in the nth configuration. A topic is the set of
  configurations fed the same input files (`all` for the base and microMIPS suites; `dsp`,
  `mt`, `msa`, `virt_eva_ginv_crc` for the extensions). Every other (line, configuration) pair
  must be rejected by both, unless the allow-list names it; lines with mask 0 are the sampled
  rejects.
- `allow.txt`: `#configs tag...`, `#reason<TAB>n<TAB>text`, then
  `kind<TAB>n<TAB>hex mask<TAB>line` for the deliberate differences (`reject`: we reject what
  LLVM accepts, `differ`: both assemble but differently, `accept`: we accept what LLVM
  rejects). A line `@tag` stands for every line kept in that configuration that has no entry of
  its own (used for "microMIPS has no MSA"). Reasons come from `reasons.py`, which is a set of
  rules over the bytes, not over mnemonics: `fixture2.py` assembles every allow-listed line with
  LLVM and with this assembler, disassembles both results with `llvm-objdump` (`mdis.py`), and
  a rule matches only when the bytes show the reason (LLVM's output decodes as an unrelated
  instruction, a loaded constant differs from the source, a disassembled offset is the
  truncated one, ...). A rule that claims an LLVM bug never matches when LLVM's output
  decodes to exactly the instruction written. A difference with no reason makes
  `fixture2.py` exit 1 (UNCLASSIFIED) and print the line, so nothing is dropped silently.
  Setting `FX_DUMP=file` appends every classified line (with both byte strings and
  disassemblies) as JSON, which is how new rules are developed offline.

`merge.py WORK DEST [--fresh]` keeps the committed files for configurations that are not in WORK
(a partial run through `MIPS_FIXTURE_CONFIGS`, `ONLY_MICRO` or `ONLY_SET`; the inputs must not
have changed); the runners pass `--fresh` after a run of every configuration. The tests
(`tests/common/fixtures.rs`) run each configuration's slice of the corpus with one `llc` run.

## Extensions and microMIPS

- `runase.sh [OUTDIR]` generates the DSP, MT, virtualization, EVA, CRC, GINV and MSA
  fixtures (`tests/mips_ase/`); the instruction tables in `src/mips/ase.rs` and
  `src/mips/ase_micro.rs` are learned from LLVM by `learn/run_all.sh` and
  `learn/run_micro_ase.sh`.
- `runmicro.sh [OUTDIR]` generates the microMIPS fixtures (`tests/mips_micro/`) for the
  32-bit variants (LLVM has no 64-bit microMIPS), enabled with `-mattr=+micromips` or with
  `.set micromips` in a header, from the base candidates plus `inputs/micro.s` (written by
  `gen_micro_inputs.py`). The 32-bit table `src/mips/micro.rs` and the 16-bit table
  `src/mips/micro16.rs` come from `learn/gen_micro.py` and `learn/learn16.py` (hand-checked
  additions live in `learn/micro_extra.txt` and `learn/micro16_extra.txt`; a line starting
  with `!` in the former removes a learned line).
- Fixture markers can sit at any halfword boundary in microMIPS code; `fixture2.py` splits
  accordingly.

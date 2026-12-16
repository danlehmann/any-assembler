# x86 APX table generator

Derives `src/x86/tableapx.rs` (the EVEX map-4 forms: promoted legacy instructions, NDD,
`{nf}`, `ccmp`/`ctest`, `cfcmov`, `setzu`/`imulzu`, `push2`/`pop2`, ...) from LLVM, using the
`llc` of the Rust toolchain (there is no `llvm-mc`).  Needs Python 3 and the helpers of
`tools/x86_evex` (`llvm.py`).  Set `EVEX_LIM` to a resource-limit wrapper to run every LLVM
tool under it.  All temporary directories are removed before the scripts return.

Pipeline:

1. `APX_DUMP=forms.txt cargo test --lib dump_forms -- --ignored` writes every expanded legacy
   form of our table (`src/x86/table.rs`, test module `dump`).
2. `probe.py` assembles each legacy GPR form through `llc` as plain, `{evex}`, `{nf}`, NDD
   (destination prepended) and `{nf}` + NDD, and records which spellings LLVM promotes and
   the EVEX header it emits; `derive.py` turns that into `apx_forms.json`.
3. `emit_apx.py DIR ../../src/x86/tableapx.rs` writes the table, plus the hand-described
   families that have no legacy form to derive from (`special()`).

Differential sweeps (too big to commit; a sample is in `tests/x86_apx_*.txt`): `mklines.py`
(every promoted legacy form with extended registers in each operand position, memory shapes
around the disp8 boundary, `{evex}`/`{nf}`/`{rex2}` and NDD variants), `egprify.py` (rewrites
the VEX/EVEX corpora of `tools/x86_evex` so general registers become `r16`-`r31`),
`mkspecial.py` (the APX-only families and the new base instructions) and the `pseudo`
prefix-combination matrix, all compared with `tools/x86_evex/diffsweep.py`; `triage.py`
classifies the mismatches.

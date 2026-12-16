# x86 EVEX table generator

Derives `src/x86/tableevex.rs` and `tests/x86_evex_forms.txt` from LLVM (`llc` and
`llvm-objdump` of the Rust toolchain; there is no `llvm-mc`).  Needs Python 3.

Pipeline: `sweep.py` enumerates the EVEX opcode space and disassembles every encoding,
`run1.py` round-trips the disassembly through `llc` (keeping only byte-identical forms),
`run2.py` derives forms, `emit.py` writes the Rust table, `mkcorpus.py` writes the test
corpus.  `mkvariants.py` and `diffsweep.py` produce and run large differential sweeps
(ours versus `llc`, AT&T and Intel) that are too big to commit.  Set `EVEX_LIM` to a
resource-limit wrapper to run every LLVM tool under it.  All temporary directories are
removed before the scripts return.

# SVE / SME table generator

`src/aarch64/sve_table.txt` is generated from LLVM; nothing in it is typed by hand except
`manual_aliases.txt` (operand-swapping aliases such as `cmple`, which the disassembler never
prints).  The tools need `llc` and `llvm-objdump` from the LLVM that the tests use; set `LLVM_BIN`
(and `LLVM_LIB`) or let `llvm.py` find them next to the active `rustc`.  Every script keeps its
temporary files in `$TMPDIR` and removes them.

Pipeline (each stage reads the previous stage's JSON):

| stage | script | what it does |
|-------|--------|--------------|
| 1 | `sweep.py N out.json` | decodes N random words under 24 top bytes with every SVE/SME feature, keeps the words that only decode with those features, grouped by printed shape (with and without aliases) |
| 2 | `layout.py` | flips every bit of sample words; fits every operand as `bias + sum(weight * bit)`, otherwise enumerates it |
| 3 | `finalize.py` | opcodes, requirement text ("instruction requires: ...") and the meaning of register 31 from `llc` |
| 4 | `alias.py` | maps the operands of every printed alias to those of its base instruction |
| 4b | `styles.py` | probes `#imm` against bare `imm` per operand, integers for floating point operands, negative immediates |
| 5 | `movprfx.py` | which forms may follow a `movprfx` and under which conditions |
| 6 | `emit.py forms aliases table [movprfx]` | writes the table |

`shapes.py` turns disassembly text into a shape (`<z>.s, <p>/m, <z>.s, <imm>`) and its operand
values, and back; `shapes.py` and `join_pieces` in `encode/sve.rs` share the spacing rules.

Differential checks (all compare `llc` with `examples/aarch64_batch.rs`, so build that example
first):

* `sweep_values.py forms out.json`: every operand at its extremes, neighbours and just outside its
  range, for every form;
* `sweep_gating.py forms rounds seed`: the sample of every form under each single feature and
  `rounds` random feature sets;
* `sweep_movprfx.py forms out.json`: `movprfx; instruction` pairs, including destination aliasing,
  predicated prefixes of every element size and a different governing predicate;
* `corpus.py forms dir`: writes the accepted/rejected corpora used by
  `tests/aarch64_sve_reference.rs`.

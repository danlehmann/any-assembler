# PowerPC table generator

`src/powerpc/table.txt` and `src/powerpc/table_prefixed.txt` (the encoder's
instruction tables) and the corpora `tests/powerpc_corpus.txt`,
`tests/powerpc_prefixed.txt` and `tests/powerpc_aliases.txt` are generated from
LLVM itself, so a new LLVM (new instructions, changed operand ranges) can be
picked up by re-running the generator.  `src/powerpc/table_extra.txt` is
hand-written (instructions whose operands need special treatment) and is not
touched; its lines override the generated ones.

## Running

Needs Python 3 and an LLVM with `llc`, `llvm-objdump` and `llvm-objcopy` that
knows the PowerPC targets.  Point `LLVM_BIN` at the directory holding them (and
`LLVM_LIB` at a library directory if LLVM is a shared build); without these the
LLVM of the active `rustc` sysroot is used, which is what the Rust tests use.

```
python3 tools/ppc_table/generate.py --work /tmp/ppc-gen
```

writes the tables and corpora in place (`--src` and `--tests` redirect them).
The whole run takes a few minutes and a few hundred MB.  Stages can be run
separately with `--stages` (`sweep,corpus,layout,probe,emit,annotate`); every
stage keeps its result as JSON in `--work`, so later stages can be repeated
without sweeping again.  Nothing but the table and corpus files is written
into the repository.  After regenerating, run `cargo test --test
powerpc_reference`: the corpora are checked against `llc` byte for byte.

## Stages and how each table column is derived

1. **sweep** (`sweep.py`) feeds tens of millions of 32-bit words (every
   primary opcode, random register fields, reserved fields randomly zeroed,
   plus a structured pass) to `llvm-objdump` for ten `-mcpu` values and files
   every decoded word under its mnemonic with the text it printed.  Prefixed
   (8-byte) instructions are found the same way from prefix/suffix pairs.
   Output: `samples32.json`, `samples64.json`.
2. **corpus** (`corpus.py`) picks a few printed instructions per mnemonic and
   keeps those `llc` accepts on all three variants (powerpc, powerpc64,
   powerpc64le): the test corpora.  `alias_candidates.txt` (hand-written
   extended mnemonics) is filtered the same way into `powerpc_aliases.txt`.
3. **layout** (`layout.py`) finds the *opcode* and the *operand bits*: for ten
   sampled words per mnemonic every bit is flipped and the word decoded again.
   A flip that keeps the mnemonic but changes operands marks an operand bit
   whose change gives its weight (+-2^k); a flip that changes nothing is a
   don't-care bit; the rest, with the don't-cares removed, is the opcode.  The
   operand model (value = sum of weighted bits) is verified on all samples;
   mnemonics that do not fit (usually aliases the disassembler prints) are
   retried with other samples and then left to `ext.rs` or `table_extra.txt`.
   Output: `layouts{32,64}.json`.
4. **probe** (`probe.py`) asks `llc` (assembler) about each operand: the
   natural range from the bit weights, the values just outside it, `2^40`,
   `-2^40` and `2^36` (to see whether values are masked), on a base
   instruction the assembler accepts.  Output: `ranges{32,64}.json`.
5. **emit** (`emit.py`) writes a line per instruction:

   ```
   mnemonic opcode required operand...
   operand = segments/lo/hi/step/kind[/bias[/default]]
   ```

   * `opcode` is the word with every operand bit clear (hex, 8 or 16 digits);
   * `required` is the number of leading operands that must be given;
   * `segments` are comma-joined `shift.width.out` runs: `width` bits at bit
     `shift` of the word (LSB = 0) hold the operand's bits starting at `out`;
   * `lo`, `hi` and `step` are the accepted range and the required multiple,
     taken from the probe (narrower or wider than the field where LLVM is);
     register pairs (even registers) are detected from the probe and the
     mnemonic; `OVERRIDES` in `emit.py` lists the few operands where LLVM's
     behaviour is not what the probe suggests;
   * `kind` is `n` (plain), `d` (displacement of `d(r)`) or `b` (its base
     register); a trailing `c` means a condition register name is accepted;
   * `bias` is subtracted before the value is split into segments;
   * `default` is the value LLVM uses when an optional operand is left out.
6. **annotate** (`annotate.py`) adds the `c` flag (an operand accepts `cr2`
   or `eq` exactly like the number 2) and the defaults of optional operands
   (the value that makes the instruction with the operand written equal the
   one without it), both found by asking `llc`.

The generated tables only describe plain field layouts.  Branches, extended
mnemonics (rotates, compares, traps, SPR moves...) and a few instructions the
disassembler cannot describe are in `src/powerpc/ext.rs` and
`table_extra.txt`.

## Limits

LLVM does not gate instructions by CPU, so neither does the table; some
instructions only the newest LLVM knows may be missing from an older one.
Operand ranges are probed at a handful of values, not exhaustively; the
differential tests in `tests/powerpc_reference.rs` check the rest.

"""Build the test corpora from the sweep samples.

`powerpc_corpus.txt` / `powerpc_prefixed.txt` hold a few disassembler-printed
instructions per mnemonic that LLVM's assembler accepts on all three
variants; `powerpc_aliases.txt` is `alias_candidates.txt` filtered the same
way.
"""

import os
import random

import llvm

SKIP = ("tlbsx", "xxaes", "dquai")
SKIP_PREFIXED = ("pmdm", "xxssum")


def pick(samples, per, skip, seed):
    rng = random.Random(seed)
    lines = []
    for name in sorted(samples):
        if name.startswith(skip):
            continue
        texts = sorted({t.replace("\t", " ") for _w, t, _c in samples[name]})
        rng.shuffle(texts)
        lines += texts[:per]
    return lines


def filter_lines(lines):
    for triple, cpu in llvm.VARIANTS.values():
        kept = []
        for i in range(0, len(lines), 3000):
            chunk = lines[i:i + 3000]
            kept += [l for l, w in zip(chunk, llvm.assemble(chunk, triple, cpu)) if w is not None]
        lines = kept
    return lines


def write(path, lines):
    with open(path, "w") as out:
        out.write("\n".join(lines) + "\n")
    print(path, len(lines))


def build(samples32, samples64, tests_dir, tool_dir):
    write(os.path.join(tests_dir, "powerpc_corpus.txt"), filter_lines(pick(samples32, 4, SKIP, 11)))
    prefixed = filter_lines(pick(samples64, 6, SKIP_PREFIXED, 3))
    write(os.path.join(tests_dir, "powerpc_prefixed.txt"), prefixed)
    candidates = [l.strip() for l in open(os.path.join(tool_dir, "alias_candidates.txt")) if l.strip()]
    write(os.path.join(tests_dir, "powerpc_aliases.txt"), filter_lines(candidates))

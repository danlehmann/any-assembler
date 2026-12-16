"""Saturation check: random words LLVM decodes as SVE/SME instructions, as text, must assemble the
same here as with LLVM.  A shape missing from the table shows up as a rejected line.
Usage: roundtrip.py words_per_top seed out.json"""

import json
import random
import sys

import compare
import llvm
import sweep


def main(n, seed, out_path, mode="alias"):
    rng = random.Random(int(seed))
    bad = []
    total = 0
    texts_seen = set()
    for top in sweep.TOPS:
        words = [(top << 24) | rng.getrandbits(24) for _ in range(int(n))]
        words += [(top << 24) | (rng.getrandbits(24) & rng.getrandbits(24)) for _ in range(int(n) // 2)]
        lines = []
        for i in range(0, len(words), sweep.CHUNK):
            chunk = words[i : i + sweep.CHUNK]
            full = llvm.disassemble(chunk)
            hits = [(w, t) for w, t in zip(chunk, full) if t]
            base = llvm.disassemble([w for w, _ in hits], mattr="+neon") if hits else []
            if mode == "noalias":
                hits = list(zip([w for w, _ in hits], llvm.disassemble([w for w, _ in hits], aliases=False))) if hits else []
                hits = [(w, t) for w, t in hits if t]
                base = llvm.disassemble([w for w, _ in hits], mattr="+neon") if hits else []
            for (w, t), b in zip(hits, base):
                if b == t or not (sweep.SVE_RE.search(t) or t.split()[0] in sweep.SVE_MNEMONICS):
                    continue
                t = t.replace("\\t", " ")
                if t not in texts_seen:
                    texts_seen.add(t)
                    lines.append(t)
        # The text comes from the disassembler; movprfx is checked on its own.
        lines = [l for l in lines if not l.startswith("movprfx")]
        total += len(lines)
        d = compare.compare(lines)
        bad += d
        print("top %02x lines %d diffs %d" % (top, len(lines), len(d)), flush=True)
    print("total lines", total, "diffs", len(bad))
    json.dump(bad, open(out_path, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:5])

"""Stage 1: find the SVE/SME instructions LLVM's disassembler knows.

Random words are decoded twice (default features and every SVE/SME feature); words that only decode
with the extra features and print an SVE/SME operand are kept: {shape: [[word, text], ...]}.
"""

import collections
import json
import random
import re
import sys

import llvm
import shapes

CHUNK = 250_000
TOPS = [0x04, 0x05, 0x24, 0x25, 0x44, 0x45, 0x64, 0x65, 0x80, 0x81, 0x84, 0x85, 0xA0, 0xA1, 0xA4, 0xA5,
        0xC0, 0xC1, 0xC4, 0xC5, 0xE0, 0xE1, 0xE4, 0xE5]
PER_SHAPE = 24

SVE_RE = re.compile(r"\b(z\d+|p\d+|pn\d+|za\d*[hv]?|zt0|zad\d|zah\d|zav\d)\b|\bza\b")
SVE_MNEMONICS = {"cntb", "cnth", "cntw", "cntd", "rdvl", "addvl", "addpl", "rdsvl", "addsvl", "addspl",
                 "smstart", "smstop", "setffr", "ctermeq", "ctermne"} | {
    p + b for p in ("inc", "dec", "sqinc", "sqdec", "uqinc", "uqdec") for b in "bhwd"
}


def shape_of(text):
    """Operand text with every number replaced by `#`; the key under which samples are grouped."""
    return re.sub(r"0x[0-9a-f]+|\d+", "#", text)


def scan(words, found):
    """Decode `words` and add the SVE/SME ones to `found`."""
    for i in range(0, len(words), CHUNK):
        chunk = words[i:i + CHUNK]
        full = llvm.disassemble(chunk)
        hits = [(w, t) for w, t in zip(chunk, full) if t]
        if not hits:
            continue
        base = llvm.disassemble([w for w, _ in hits], mattr="+neon")
        noalias = llvm.disassemble([w for w, _ in hits], aliases=False)
        for (w, t), b, na in zip(hits, base, noalias):
            if b is not None and b == t:
                continue
            if not (SVE_RE.search(t) or t.split()[0] in SVE_MNEMONICS):
                continue
            # Keep samples per printed (alias) shape and per alias-free shape.
            for tag, text in (("a", t), ("b", na)):
                if not text:
                    continue
                try:
                    key = "%s %s %s" % ((tag,) + shapes.parse(text)[:2])
                except Exception:
                    key = "ERR " + shape_of(text)
                bucket = found[key]
                if len(bucket) < PER_SHAPE:
                    bucket.setdefault(w, t)


def sweep(n_per_top, seed=1, top_bytes=TOPS):
    rng = random.Random(seed)
    found = collections.defaultdict(dict)
    for top in top_bytes:
        words = [(top << 24) | rng.getrandbits(24) for _ in range(n_per_top)]
        # Bias: sparse random fields reach instructions that need reserved fields to be zero.
        words += [(top << 24) | (rng.getrandbits(24) & rng.getrandbits(24) & rng.getrandbits(24)) for _ in range(n_per_top // 2)]
        for _ in range(n_per_top // 2):
            x = rng.getrandbits(24)
            for g in range(5):  # zero random 5-bit groups (reserved fields)
                if rng.random() < 0.4:
                    x &= ~(31 << (5 * g))
            words.append((top << 24) | x)
        scan(words, found)
        print("top %02x shapes %d" % (top, len(found)), file=sys.stderr, flush=True)
    return {k: [[w, t] for w, t in v.items()] for k, v in found.items()}


if __name__ == "__main__":
    n = int(sys.argv[1])
    out = sys.argv[2]
    json.dump(sweep(n), open(out, "w"))

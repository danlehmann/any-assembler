"""Stage 1: discover the instructions LLVM's disassembler knows.

Words are fed to llvm-objdump; every word it decodes is filed under its
mnemonic together with the text it printed.  Random words with reserved-zero
register fields found by randomly zeroing 5-bit groups give good coverage of
the 32-bit opcode space; the prefixed (8-byte) instructions are found by
combining a prefix of each type with suffixes of the common primary opcodes.

Output: samples32.json / samples64.json: {mnemonic: [[word, text, cpu], ...]}
"""

import collections
import random

import llvm

CPUS = ["pwr10", "pwr9", "pwr7", "g5", "ppc", "pwr11", "pwr6", "pwr4", "7400", "601"]
PER_MNEMONIC = 48  # samples kept per mnemonic
CHUNK = 200_000


def _decode_chunked(words, cpu):
    out = []
    for i in range(0, len(words), CHUNK):
        out += llvm.disassemble(words[i:i + CHUNK], cpu=cpu)
    return out


def sweep32(cpus=CPUS, reps=30, seed=7):
    rng = random.Random(seed)
    found = collections.defaultdict(dict)  # mnemonic -> {word: (text, cpu)}

    def record(words, texts, cpu):
        for w, t in zip(words, texts):
            if t and "<" not in t:
                bucket = found[t.split()[0]]
                if len(bucket) < PER_MNEMONIC:
                    bucket.setdefault(w, (t, cpu))

    for cpu in cpus:
        words = []
        for _ in range(reps):
            for primary in range(64):
                if primary == 1:  # the prefix opcode
                    continue
                for low in range(2048):
                    mid = 0
                    for group in range(3):
                        if rng.random() < 0.5:
                            mid |= rng.getrandbits(5) << (5 * group)
                    words.append((primary << 26) | (mid << 11) | low)
        for i in range(0, len(words), CHUNK):
            chunk = words[i:i + CHUNK]
            record(chunk, llvm.disassemble(chunk, cpu=cpu), cpu)
        print("sweep32", cpu, len(found), flush=True)

    # Structured registers reach instructions whose reserved fields must be
    # exact (the random sweep misses a few of them).
    values = [0, 1, 2, 3, 5, 8, 16, 31]
    for cpu in ("pwr10", "pwr9"):
        for primary in (4, 19, 31, 59, 63, 60, 0, 30):
            words = [
                (primary << 26) | (a << 21) | (b << 16) | (c << 11) | low
                for low in range(2048)
                for a in values
                for b in values
                for c in values
            ]
            for i in range(0, len(words), CHUNK):
                chunk = words[i:i + CHUNK]
                record(chunk, llvm.disassemble(chunk, cpu=cpu), cpu)
        print("sweep32 structured", cpu, len(found), flush=True)
    return {m: [[w, t, c] for w, (t, c) in d.items()] for m, d in found.items()}


def sweep64(samples32, rounds=2, per_combination=1500, seed=5):
    """Prefixed instructions: every prefix type (bits 24-25) with every suffix
    primary opcode, sparse random prefix bits and suffix fields with some
    5-bit register groups zeroed; and the suffixes of the 32-bit sweep (the
    matrix-multiply `pmxv*` forms are prefixed variants of 32-bit ones) with
    every combination of prefix bits 20-23."""
    rng = random.Random(seed)
    found = collections.defaultdict(dict)
    for _ in range(rounds):
        pairs = []
        for ptype in range(4):
            for op in range(64):
                for _ in range(per_combination):
                    prefix = (1 << 26) | (ptype << 24)
                    for _ in range(rng.randrange(0, 9)):
                        prefix |= 1 << rng.randrange(0, 24)
                    if rng.random() < 0.3:
                        prefix |= rng.getrandbits(24)
                    body = rng.getrandbits(11)
                    for group in range(3):
                        if rng.random() < 0.6:
                            body |= rng.getrandbits(5) << (11 + 5 * group)
                    pairs.append((prefix, (op << 26) | body))
        for name, items in samples32.items():
            # All samples of the matrix-multiply forms, a few of the others.
            picks = items if "ger" in name else rng.sample(items, min(3, len(items)))
            for word, _text, _cpu in picks:
                for ptype in range(4):
                    for high in range(16):
                        for _ in range(3):
                            prefix = (1 << 26) | (ptype << 24) | (high << 20) | rng.getrandbits(16)
                            if rng.random() < 0.7:
                                prefix &= ~rng.getrandbits(16)
                            pairs.append((prefix, word))
        for i in range(0, len(pairs), CHUNK // 4):
            chunk = pairs[i:i + CHUNK // 4]
            for pair, text in zip(chunk, llvm.disassemble_prefixed(chunk)):
                if text and "<" not in text:
                    bucket = found[text.split()[0]]
                    if len(bucket) < PER_MNEMONIC:
                        bucket.setdefault((pair[0] << 32) | pair[1], (text, "pwr10"))
        print("sweep64", len(found), flush=True)
    return {m: [[w, t, c] for w, (t, c) in d.items()] for m, d in found.items()}

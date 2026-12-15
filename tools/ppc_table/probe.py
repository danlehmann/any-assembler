"""Stage 3: probe the accepted range and step of every operand.

From the bit weights an operand has a natural range (signed or unsigned by
its width) and step (the lowest bit it uses).  LLVM's assembler is asked
about the extremes, just beyond them and a few far-out values to learn where
it really accepts values (it is sometimes wider or narrower than the field).

Output: ranges{32,64}.json: per entry the segments, signedness, bit count and
the set of accepted probe values per operand.
"""

import collections

import llvm

TRIPLE, CPU = "powerpc64le-unknown-linux-gnu", "pwr11"
BATCH = 3000


def segments(weights):
    """{bit: +-2^k} -> ([[shift, width, out], ...], signed, total bits)."""
    items = sorted((int(b), w) for b, w in weights.items())
    signed = any(w < 0 for _, w in items)
    segs = []
    for bit, weight in items:
        k = abs(weight).bit_length() - 1
        if abs(weight) != 1 << k:
            raise ValueError("weight is not a power of two")
        if segs and segs[-1][0] + segs[-1][1] == bit and segs[-1][2] + segs[-1][1] == k:
            segs[-1][1] += 1
        else:
            segs.append([bit, 1, k])
    top = max(s[2] + s[1] - 1 for s in segs)
    return segs, signed, top + 1


def natural_range(segs, signed, bits):
    step = 1 << min(s[2] for s in segs)
    lo = -(1 << (bits - 1)) if signed else 0
    hi = ((1 << (bits - 1)) - 1 if signed else (1 << bits) - 1) & ~(step - 1)
    return lo, hi, step


def text_of(name, kinds, values):
    ops, i = [], 0
    while i < len(values):
        if kinds[i] == "d":
            ops.append("%d(%d)" % (values[i], values[i + 1]))
            i += 2
        else:
            ops.append(str(values[i]))
            i += 1
    return name + (" " + ", ".join(ops) if ops else "")


def probe(layouts):
    entries, failures = [], []
    for e in layouts:
        ops = []
        for i in range(len(e["kinds"])):
            weights = e["weights"].get(str(i))
            if not weights:
                failures.append((e["name"], "operand %d has no bits" % i))
                break
            try:
                ops.append(segments(weights))
            except ValueError as err:
                failures.append((e["name"], str(err)))
                break
        else:
            entries.append(dict(e, ops=ops))

    # Each entry needs a base instruction the assembler accepts: take the
    # first sample that is (some sampled combinations are invalid).
    candidates = [
        (ei, k, text_of(e["name"], e["kinds"], values))
        for ei, e in enumerate(entries)
        for k, values in enumerate(e["samples"])
    ]
    base = {}
    for i in range(0, len(candidates), BATCH):
        chunk = candidates[i:i + BATCH]
        for (ei, k, _), word in zip(chunk, llvm.assemble([c[2] for c in chunk], TRIPLE, CPU)):
            if word is not None and ei not in base:
                base[ei] = entries[ei]["samples"][k]
    usable = []
    for ei, e in enumerate(entries):
        if ei in base:
            usable.append(dict(e, sample=base[ei]))
        else:
            failures.append((e["name"], "no sample the assembler accepts"))
    entries = usable

    queries = []  # (entry index, operand index, value, line)
    for ei, e in enumerate(entries):
        for oi, (segs, signed, bits) in enumerate(e["ops"]):
            lo, hi, step = natural_range(segs, signed, bits)
            cands = {lo, hi, lo - step, hi + step, 2**40, -(2**40), 2**36}
            if step == 1 and bits <= 6:
                cands |= {lo + 1, hi - 1}
            for v in cands:
                values = list(e["sample"])
                values[oi] = v
                queries.append((ei, oi, v, text_of(e["name"], e["kinds"], values)))
    accepted = collections.defaultdict(set)
    for i in range(0, len(queries), BATCH):
        chunk = queries[i:i + BATCH]
        for (ei, oi, v, _), word in zip(chunk, llvm.assemble([q[3] for q in chunk], TRIPLE, CPU)):
            if word is not None:
                accepted[(ei, oi)].add(v)
    for ei, e in enumerate(entries):
        e["accepted"] = [sorted(accepted.get((ei, oi), ())) for oi in range(len(e["ops"]))]
    return entries, failures

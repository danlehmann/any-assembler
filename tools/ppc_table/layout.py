"""Stage 2: find which instruction bits make up each operand.

For each mnemonic a handful of sample words is taken.  Every bit of every
sample is flipped and the result decoded again: a flip that keeps the
mnemonic and changes operands marks the bit as part of an operand, and the
change tells its weight (+-2^k); a flip that changes nothing is a
don't-care bit; anything else belongs to the opcode.  Operand values are
modelled as the weighted sum of their bits and the model is verified against
every sample.

Output: layouts{32,64}.json, a list of entries
  {name, opcode, kinds, weights, required, sample}
with kinds 'n' (plain), 'd' (displacement of d(r)) and 'b' (base of d(r)),
weights[i] = {bit: weight} per operand and `samples` the sampled operand values.
"""

import collections
import random
import re

import llvm

SAMPLES = 10


def parse_text(text):
    """`lwz 3, 8(4)` -> ('lwz', [('n', 3), ('d', 8), ('b', 4)]); None if the
    operands are not plain integers and displacements."""
    parts = text.split(None, 1)
    ops = []
    if len(parts) > 1:
        for tok in parts[1].split(","):
            tok = tok.strip()
            m = re.fullmatch(r"(-?\d+)\((-?\d+)\)", tok)
            if m:
                ops.append(("d", int(m[1])))
                ops.append(("b", int(m[2])))
            elif re.fullmatch(r"-?\d+", tok):
                ops.append(("n", int(tok)))
            elif re.fullmatch(r"-?0x[0-9a-f]+", tok):
                ops.append(("n", int(tok, 16)))
            else:
                return None
    return parts[0], ops


def classify(samples, width, skip=(), seed=3, attempts=5):
    """samples: {mnemonic: [[word, text, cpu], ...]} -> (entries, failures).

    A mnemonic whose sampled words do not fit one model (reserved fields,
    accidental aliasing) is retried with other samples."""
    entries = []
    pending = {n: items for n, items in samples.items() if not n.startswith(skip)}
    failures = []
    for attempt in range(attempts):
        done, failures = _classify_round(pending, width, seed + attempt)
        entries += done
        pending = {n: pending[n] for n, _why in failures}
        if not pending:
            break
    return entries, failures


def _classify_round(samples, width, seed):
    rng = random.Random(seed)
    bases = {}
    for name, items in samples.items():
        items = list(items)
        rng.shuffle(items)
        bases[name] = items[:SAMPLES]

    # Decode every single-bit mutation, one batch per CPU.
    mutated = {}
    if width == 32:
        by_cpu = collections.defaultdict(list)
        for name, items in bases.items():
            for word, _text, cpu in items:
                by_cpu[cpu].append(word)
        for cpu, words in by_cpu.items():
            flips = [w ^ (1 << b) for w in words for b in range(32)]
            texts = []
            for i in range(0, len(flips), 200_000):
                texts += llvm.disassemble(flips[i:i + 200_000], cpu=cpu)
            k = 0
            for w in words:
                for b in range(32):
                    mutated[(w, b)] = texts[k]
                    k += 1
    else:
        words = [w for items in bases.values() for w, _t, _c in items]
        flips = []
        for w in words:
            for b in range(64):
                w2 = w ^ (1 << b)
                flips.append((w2 >> 32, w2 & 0xFFFFFFFF))
        texts = []
        for i in range(0, len(flips), 50_000):
            texts += llvm.disassemble_prefixed(flips[i:i + 50_000])
        k = 0
        for w in words:
            for b in range(64):
                mutated[(w, b)] = texts[k]
                k += 1

    entries, failures = [], []
    for name, items in bases.items():
        parsed = []
        for word, text, cpu in items:
            p = parse_text(text)
            if p is None:
                break
            parsed.append((word, p, cpu))
        else:
            result = _classify_one(name, parsed, mutated, width)
            if isinstance(result, str):
                failures.append((name, result))
            else:
                entries.append(result)
            continue
        failures.append((name, "parse"))
    return entries, failures


def _classify_one(name, parsed, mutated, width):
    longest = max(parsed, key=lambda x: len(x[1][1]))
    kinds = [k for k, _ in longest[1][1]]
    nops = len(kinds)
    required_len = min(len(p[1]) for _, p, _ in parsed)

    def pad(ops):
        """Shorter forms (optional operands left out) read as zeros."""
        if [k for k, _ in ops] != kinds[:len(ops)]:
            return None
        return ops + [(k, 0) for k in kinds[len(ops):]]

    padded = []
    for word, (mn, ops), cpu in parsed:
        q = pad(ops)
        if q is None:
            return "shape"
        padded.append((word, (mn, q), cpu))
    parsed = padded

    votes = [[0, 0, 0] for _ in range(width)]  # changed, same, different
    weight_votes = [collections.defaultdict(collections.Counter) for _ in range(width)]
    for word, (mn, ops), cpu in parsed:
        for b in range(width):
            text = mutated[(word, b)]
            p2 = parse_text(text) if text else None
            if p2 is not None:
                q = pad(p2[1]) if len(p2[1]) <= nops else None
                p2 = None if q is None else (p2[0], q)
            if p2 is None or p2[0] != mn:
                votes[b][2] += 1
                continue
            if p2[1] == ops:
                votes[b][1] += 1
                continue
            votes[b][0] += 1
            was_set = (word >> b) & 1
            for i, ((_, v1), (_, v2)) in enumerate(zip(ops, p2[1])):
                if v1 != v2:
                    weight_votes[b][i][(v2 - v1) if was_set == 0 else -(v2 - v1)] += 1

    operand_bits = 0
    weights = {}
    for b in range(width):
        changed, _same, different = votes[b]
        if changed > 0 and changed >= different:
            operand_bits |= 1 << b
            for i, counter in weight_votes[b].items():
                weights.setdefault(i, {})[b] = counter.most_common(1)[0][0]
    if width == 64 and len(kinds) == 4 and kinds[3] == "n" and name.startswith(("pl", "pst", "paddi")):
        # The R bit (bit 52) shows up only as a trailing `, 1` operand.
        weights.setdefault(3, {52: 1})
        operand_bits |= 1 << 52
    dont_care = 0
    for b in range(width):
        changed, same, different = votes[b]
        if not (operand_bits >> b) & 1 and same > different:
            dont_care |= 1 << b
    if width == 64:
        # Fields that vary between the samples but that neither flips nor
        # operands explain (reserved fields): not part of the opcode either.
        for word, _p, _c in parsed:
            dont_care |= word ^ parsed[0][0]
    opcodes = {w & ~operand_bits & ~dont_care for w, _p, _c in parsed}
    if len(opcodes) != 1:
        return "opcode"
    for word, (mn, ops), cpu in parsed:
        for i, (_k, value) in enumerate(ops):
            total = sum(((word >> b) & 1) * wt for b, wt in weights.get(i, {}).items())
            if total != value:
                return "model"
    return {
        "name": name,
        "opcode": opcodes.pop(),
        "kinds": kinds,
        "weights": {str(i): {str(b): wt for b, wt in d.items()} for i, d in weights.items()},
        "required_len": required_len,
        # Candidate base instructions for probing; some sampled combinations
        # are not valid for the assembler (e.g. an odd register of a pair).
        "samples": [[v for _k, v in p[1]] for _w, p, _c in parsed],
        "cpus": sorted({c for _w, _p, c in parsed}),
    }

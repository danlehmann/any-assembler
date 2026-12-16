"""Stage 2: operand bit layout of every form.

For each (mnemonic, shape) form, every bit of several sample words is flipped and the word decoded
again.  A flip that keeps the form and changes operand values marks an operand bit; its weight
(change of the value when the bit goes 0 -> 1) is recorded.  The value of each operand is then
fitted as `bias + sum(weight * bit)`; operands that do not fit are enumerated instead.
Output: forms.json
"""

import collections
import json
import sys

import llvm
import shapes

CHUNK = 250_000
MAX_SAMPLES = 40


class Decoder:
    def __init__(self, aliases=False):
        self.cache = {}
        self.aliases = aliases

    def many(self, words):
        todo = sorted({w for w in words if w not in self.cache})
        for i in range(0, len(todo), CHUNK):
            chunk = todo[i:i + CHUNK]
            for w, t in zip(chunk, llvm.disassemble(chunk, aliases=self.aliases)):
                r = None
                if t:
                    try:
                        m, s, v = shapes.parse(t)
                        r = (m, s, v)
                    except Exception:
                        r = None
                self.cache[w] = r
        return [self.cache[w] for w in words]

    def one(self, w):
        return self.many([w])[0]


def group(sweep):
    forms = collections.defaultdict(dict)
    dec = Decoder()
    words = [w for lst in sweep.values() for w, _ in lst]
    for w, r in zip(words, dec.many(words)):
        if r:
            forms[(r[0], r[1])][w] = r[2]
    return forms, dec


def expand(forms, dec, rounds=2):
    """Add the flips that stay in the form as extra samples."""
    for _ in range(rounds):
        cand = {}
        for key, smp in forms.items():
            for w in list(smp)[:MAX_SAMPLES]:
                for b in range(32):
                    cand.setdefault(w ^ (1 << b), key)
        ws = list(cand)
        for w, r in zip(ws, dec.many(ws)):
            if r and (r[0], r[1]) == cand[w] and len(forms[cand[w]]) < MAX_SAMPLES * 3:
                forms[cand[w]][w] = r[2]


def kind_of(kinds):
    ks = set(kinds)
    return sorted(ks)[0] if len(ks) == 1 else "|".join(sorted(ks))


def analyse(key, smp, dec):
    mnem, shape = key
    words = list(smp)[:MAX_SAMPLES * 3]
    n = len(smp[words[0]])
    flips = {}
    allw = [w ^ (1 << b) for w in words for b in range(32)]
    res = dec.many(allw)
    it = iter(res)
    # weights[b][j] -> set of observed deltas
    weights = [[set() for _ in range(n)] for _ in range(32)]
    same_form = [0] * 32
    other = [0] * 32
    changed = [0] * 32
    for w in words:
        v0 = smp[w]
        for b in range(32):
            r = next(it)
            if r and (r[0], r[1]) == key:
                same_form[b] += 1
                sgn = 1 if not (w >> b) & 1 else -1
                diff = False
                for j in range(n):
                    a, c = v0[j][1], r[2][j][1]
                    if a != c:
                        diff = True
                        weights[b][j].add((c - a) * sgn)
                if diff:
                    changed[b] += 1
            else:
                other[b] += 1
    return words, weights, same_form, other, changed


def fit(key, smp, words, weights, other, same_form, changed):
    n = len(smp[words[0]])
    out = {"mnemonic": key[0], "shape": key[1], "fields": [], "issues": []}
    visible = [b for b in range(32) if changed[b]]
    mixed = [b for b in range(32) if other[b] and same_form[b]]
    if mixed:
        out["mixed_bits"] = mixed
    for j in range(n):
        kinds = {smp[w][j][0] for w in words}
        kind = kind_of(kinds)
        ws = {}
        nonlinear = kind == "fp"
        for b in visible:
            d = weights[b][j]
            if len(d) == 1:
                ws[b] = next(iter(d))
            elif len(d) > 1:
                nonlinear = True
                ws[b] = None
        vals = [smp[w][j][1] for w in words]
        field = {"kind": kind, "bits": {}, "bias": None}
        if not ws and len(set(vals)) == 1:
            field["const"] = vals[0]
            out["fields"].append(field)
            continue
        if not nonlinear:
            biases = {smp[w][j][1] - sum(wt * ((w >> b) & 1) for b, wt in ws.items()) for w in words}
            if len(biases) == 1:
                field["bits"] = {str(b): wt for b, wt in ws.items()}
                field["bias"] = biases.pop()
                out["fields"].append(field)
                continue
        field["nonlinear"] = True
        field["visible"] = sorted(b for b in ws)
        out["fields"].append(field)
    return out


def main(sweep_path, out_path):
    sweep = json.load(open(sweep_path))
    forms, dec = group(sweep)
    print("forms", len(forms), file=sys.stderr, flush=True)
    expand(forms, dec)
    out = []
    for i, (key, smp) in enumerate(sorted(forms.items())):
        words, weights, same_form, other, changed = analyse(key, smp, dec)
        f = fit(key, smp, words, weights, other, same_form, changed)
        f["samples"] = [[w, smp[w]] for w in words[:6]]
        out.append(f)
        if i % 500 == 0:
            print(i, len(forms), file=sys.stderr, flush=True)
    json.dump(out, open(out_path, "w"))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])

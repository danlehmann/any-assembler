"""Stage 1b: instructions a random sweep cannot hit (no operands, or fixed bits only).

Every opcode and sample word of the known forms is changed in one bit (two bits for the opcodes);
the words that decode to a form not yet known are added.  Usage: neighbours.py forms.json sweep.json
out.json (out.json = sweep.json plus the new words).
"""

import collections
import itertools
import json
import sys

import sweep


def main(forms_path, sweep_path, out_path):
    forms = json.load(open(forms_path))["forms"]
    found = collections.defaultdict(dict)
    for k, v in json.load(open(sweep_path)).items():
        for w, t in v:
            found[k][w] = t
    before = len(found)
    seeds = set()
    ops = set()
    for f in forms:
        ops.add(f["opcode"])
        for w, _ in f["samples"]:
            seeds.add(w)
    words = set()
    for w in seeds | ops:
        for i in range(32):
            words.add(w ^ (1 << i))
    for w in ops:
        for i, j in itertools.combinations(range(32), 2):
            words.add(w ^ (1 << i) ^ (1 << j))
    words = sorted(words)
    print("words", len(words), flush=True)
    sweep.scan(words, found)
    print("new keys", len(found) - before)
    json.dump({k: [[w, t] for w, t in v.items()] for k, v in found.items()}, open(out_path, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:4])

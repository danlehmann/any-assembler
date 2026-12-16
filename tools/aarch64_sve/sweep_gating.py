"""Differential sweep of feature gating: the sample line of every form under random feature sets."""

import json
import random
import sys

import compare
import llvm
import movprfx as mp


def main(forms_path, rounds, seed=1):
    forms = json.load(open(forms_path))["forms"]
    lines = []
    for f in forms:
        if f["mnemonic"] == "movprfx" or not f["samples"]:
            continue
        lines.append(mp.render(f, f["samples"][0][1]))
    lines = list(dict.fromkeys(lines))
    rnd = random.Random(int(seed))
    feats = [x.lstrip("+") for x in llvm.ALL.split(",")]
    total = bad = 0
    sets = [[f] for f in feats] + [[]]
    for _ in range(int(rounds)):
        k = rnd.choice([1, 2, 3, 4, 6, 10])
        sets.append(rnd.sample(feats, k))
    for s in sets:
        mattr = ",".join("+" + x for x in s) or "+neon"
        ext = ",".join(s) or "neon"
        d = compare.compare(lines, mattr, ext)
        total += len(lines)
        bad += len(d)
        if d:
            print(s, len(d), d[:3], flush=True)
    print("lines", total, "mismatches", bad)


if __name__ == "__main__":
    main(*sys.argv[1:4])

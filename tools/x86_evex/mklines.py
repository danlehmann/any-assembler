#!/usr/bin/env python3
"""mklines.py SWEEP.json RT.pkl OUT.txt : instruction lines (Intel syntax) for every
round-tripped probe, without comments."""
import json
import pickle
import sys

from gen import clean

data = json.load(open(sys.argv[1]))
chosen, ok = pickle.load(open(sys.argv[2], "rb"))
out = []
for (key, tag), text in sorted(ok.items()):
    if tag[0] in "rm":
        continue
    out.append(clean(text))
for (key, tag), text in sorted(ok.items()):
    if tag[0] in "rm":
        out.append("{evex} " + clean(text))
out = sorted(set(out))
open(sys.argv[3], "w").write("\n".join(out) + "\n")
print(len(out), "lines")

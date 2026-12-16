#!/usr/bin/env python3
"""vexsweep.py OUT.json : enumerate VEX-encoded opmask instructions (k*)."""
import json
import sys

from llvm import disassemble, valid

probes = []
for mp in (1, 2, 3):
    for pp in range(4):
        for w in (0, 1):
            for op in range(256):
                for ll in (0, 1):
                    for form in ("r", "m", "g"):
                        for vv in (0, 1):
                            b1 = 0xE0 | mp
                            b2 = (w << 7) | (0x78 if vv else 0x60) | (ll << 2) | pp
                            modrm = {"r": 0xCA, "m": 0x0A, "g": 0xC9}[form]
                            h = "c4%02x%02x%02x%02x7f" % (b1, b2, op, modrm)
                            probes.append(("%d,%d,%d,%02x,%d,%s,%d" % (mp, pp, w, op, ll, form, vv),
                                           h))
res = disassemble([p[1] for p in probes])
out = {}
for (k, h), r in zip(probes, res):
    if valid(r) and r.split("\t")[0].startswith("k"):
        out[k] = r
json.dump(out, open(sys.argv[1], "w"), indent=0)
print(len(out))

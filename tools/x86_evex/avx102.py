#!/usr/bin/env python3
"""Enumerate the EVEX encodings that only exist with AVX10.2 (and later extensions).

usage: EVEX_ATTR_EXTRA=,+avx10.2-512,+movrs avx102.py CACHE.json
sweep.py walks the whole EVEX opcode space, which is far too slow for a second pass.  Here the
space is first scanned with one probe per (map, pp, W, opcode, L'L) under the plain AVX-512
attribute set and under the extended one; only keys that decode newly (or decode to an AVX10.2
mnemonic) get the full probe set of sweep.py.  The JSON has the format of sweep.py and goes
through run1.py / run2.py / emit.py with EVEX_AVX102=1.
"""
import json
import os
import sys

import llvm
from classify import AVX102
from llvm import disassemble, valid
from sweep import enc

OLD = llvm.FULL_ATTR[: len(llvm.FULL_ATTR) - len(os.environ.get("EVEX_ATTR_EXTRA", ""))]


def name(text):
    return text.split()[0] if text else ""


def main():
    out = sys.argv[1]
    probes = []
    for mp in (1, 2, 3, 5, 6):
        for pp in range(4):
            for w in (0, 1):
                for op in range(256):
                    for ll in range(3):
                        key = "%d,%d,%d,%02x,%d" % (mp, pp, w, op, ll)
                        for vv in (0, 1):
                            probes.append((key, enc(mp, pp, w, op, ll, vv, 0xCA)))
                            probes.append((key, enc(mp, pp, w, op, ll, vv, 0x08)))
    hexes = [p[1] for p in probes]
    new = disassemble(hexes)
    old = disassemble(hexes, mattr=OLD)
    keys = set()
    for (key, _), n, o in zip(probes, new, old):
        if valid(n) and (not valid(o) or name(n) in AVX102 or name(n) in ("vmovd", "vmovw") or name(n) != name(o)):
            keys.add(key)
    print(len(keys), "new keys", file=sys.stderr)
    probes = []
    for key in sorted(keys):
        mp, pp, w, op, ll = key.split(",")
        mp, pp, w, ll = int(mp), int(pp), int(w), int(ll)
        op = int(op, 16)
        for vv in (0, 1):
            for reg in range(8):
                probes.append((key, "r%d.%d" % (vv, reg), enc(mp, pp, w, op, ll, vv, 0xC2 | reg << 3)))
                probes.append((key, "m%d.%d" % (vv, reg), enc(mp, pp, w, op, ll, vv, reg << 3)))
                probes.append((key, "v%d.%d" % (vv, reg),
                               enc(mp, pp, w, op, ll, vv, 0x40 | reg << 3, disp=1)))
    res = disassemble([p[2] for p in probes])
    data = {}
    for (key, tag, _), r in zip(probes, res):
        if valid(r):
            data.setdefault(key, {})[tag] = r
    probes = []
    for key in data:
        mp, pp, w, op, ll = key.split(",")
        mp, pp, w, ll = int(mp), int(pp), int(w), int(ll)
        op = int(op, 16)
        for vv in (0, 1):
            for reg in range(8):
                for deco in ("k", "kz", "b", "bk", "bkz"):
                    probes.append((key, "R%d.%d%s" % (vv, reg, deco),
                                   enc(mp, pp, w, op, ll, vv, 0xC2 | reg << 3, deco)))
                    probes.append((key, "M%d.%d%s" % (vv, reg, deco),
                                   enc(mp, pp, w, op, ll, vv, reg << 3, deco)))
    res = disassemble([p[2] for p in probes])
    for (key, tag, _), r in zip(probes, res):
        if valid(r):
            data[key][tag] = r
    json.dump(data, open(out, "w"))
    print(len(data), "keys")


if __name__ == "__main__":
    main()

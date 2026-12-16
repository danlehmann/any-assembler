#!/usr/bin/env python3
"""Enumerate the EVEX opcode space with LLVM's disassembler.

usage: sweep.py CACHE.json
For every (map, pp, W, opcode, L'L) the disassembly of register / memory / disp8=1 forms and
of masked, zeroed and broadcast / rounding variants is recorded (Intel and AT&T syntax).
"""
import json
import sys

from llvm import disassemble, valid


def enc(mp, pp, w, op, ll, vv, modrm, deco="", disp=None):
    p0 = 0xF0 | mp
    p1 = (w << 7) | (0x78 if vv else 0x60) | 4 | pp
    z = 1 if "z" in deco else 0
    b = 1 if "b" in deco else 0
    aaa = 1 if "k" in deco else 0
    p2 = (z << 7) | (ll << 5) | (b << 4) | 0x08 | aaa
    h = "62%02x%02x%02x%02x%02x" % (p0, p1, p2, op, modrm)
    if disp is not None:
        h += "%02x" % disp
    return h + "7f"


def main():
    out = sys.argv[1]
    probes = []  # (key, tag, hex)
    for mp in (1, 2, 3, 5, 6):
        for pp in range(4):
            for w in (0, 1):
                for op in range(256):
                    for ll in range(3):
                        key = "%d,%d,%d,%02x,%d" % (mp, pp, w, op, ll)
                        for vv in (0, 1):
                            for reg in range(8):
                                probes.append((key, "r%d.%d" % (vv, reg),
                                               enc(mp, pp, w, op, ll, vv, 0xC2 | reg << 3)))
                                probes.append((key, "m%d.%d" % (vv, reg),
                                               enc(mp, pp, w, op, ll, vv, reg << 3)))
                            for reg in range(8):
                                probes.append((key, "v%d.%d" % (vv, reg),
                                               enc(mp, pp, w, op, ll, vv, 0x40 | reg << 3,
                                                   disp=1)))
    res = disassemble([p[2] for p in probes])
    data = {}
    for (key, tag, _), r in zip(probes, res):
        if valid(r):
            data.setdefault(key, {})[tag] = r
    # decorated variants for keys that decode at all
    probes = []
    for key, tags in data.items():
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

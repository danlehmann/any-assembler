#!/usr/bin/env python3
"""Differential check of any-assembler against LLVM.

usage: diffsweep.py [--ours BIN] [--intel] [--cpu CPU] [--show N] LINES.txt
One instruction per line.  Every line is assembled alone by both assemblers (LLVM in batches,
lines it rejects are dropped from the batch and reported as errors).  Prints mismatches and
counts: both-error lines are agreements.
"""
import argparse
import concurrent.futures as cf
import os
import pickle
import subprocess
import tempfile

from llvm import assemble_chunked

ap = argparse.ArgumentParser()
ap.add_argument("--ours", default="target/debug/any-assembler")
ap.add_argument("--intel", action="store_true")
ap.add_argument("--cpu", default="max")
ap.add_argument("--show", type=int, default=40)
ap.add_argument("--out", help="write every mismatch to this file")
ap.add_argument("--cache", help="pickle file caching LLVM results")
ap.add_argument("file")
a = ap.parse_args()

PREFIX = ".intel_syntax noprefix" if a.intel else None
lines = [l.rstrip("\n") for l in open(a.file) if l.strip() and not l.startswith("#")]
if a.cache and os.path.exists(a.cache):
    with open(a.cache, "rb") as fh:
        ref = pickle.load(fh)
else:
    ref = assemble_chunked(lines, prefix=PREFIX)
    if a.cache:
        with open(a.cache, "wb") as fh:
            pickle.dump(ref, fh)


def ours(line):
    with tempfile.TemporaryDirectory() as d:
        open(d + "/o.s", "w").write((PREFIX + "\n" if PREFIX else "") + line + "\n")
        r = subprocess.run([a.ours, d + "/o.s", "-o", d + "/o.bin", "--target", "x86_64",
                            "--cpu", a.cpu], capture_output=True, text=True, timeout=30)
        if r.returncode:
            return (None, r.stderr.strip().replace("\n", "|")[:160])
        return (open(d + "/o.bin", "rb").read(), "")


with cf.ThreadPoolExecutor(4) as ex:
    mine = list(ex.map(ours, lines))
agree = both_err = 0
bad = []
for line, (rb, re_), (ob, oe) in zip(lines, ref, mine):
    if rb is None and ob is None:
        both_err += 1
    elif rb == ob:
        agree += 1
    else:
        bad.append((line, rb, re_, ob, oe))
print("%d lines: %d identical, %d both-error, %d mismatches" % (
    len(lines), agree, both_err, len(bad)))
if a.out:
    with open(a.out, "w") as fh:
        for line, rb, re_, ob, oe in bad:
            fh.write("%s\n  LLVM: %s\n  OURS: %s\n" % (
                line, rb.hex() if rb is not None else "ERR " + re_,
                ob.hex() if ob is not None else "ERR " + oe))
for line, rb, re_, ob, oe in bad[:a.show]:
    print("  " + line)
    print("    LLVM: " + (rb.hex() if rb is not None else "ERR " + re_))
    print("    OURS: " + (ob.hex() if ob is not None else "ERR " + oe))

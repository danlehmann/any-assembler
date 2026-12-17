#!/usr/bin/env python3
"""Build the differential corpora of tests/x86_gaps for a list of mnemonics.

usage: mkcorpus.py THEME MNEMONICS.txt [MATTR]
For every mnemonic a grid of operand shapes (registers of every class, memory operands of every
size, immediates) in 0..4 operands is assembled by `llc` (through ../x86_evex/llvm.py) in AT&T and
Intel syntax.  Lines LLVM accepts go to `tests/x86_gaps/THEME_{att,intel}_ok.txt`; a sample of
lines it rejects goes to `THEME_{att,intel}_err.txt`.  Needs the Rust toolchain's llc; set
`EVEX_LIM` to a resource-limit wrapper.  Run from the repository root.
"""
import os
import random
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "x86_evex"))
import llvm  # noqa: E402

SHAPES_INTEL = ["eax", "rax", "ax", "al", "xmm1", "ymm1", "zmm1", "mm1", "k1", "tmm1", "[rax]",
                "byte ptr [rax]", "word ptr [rax]", "dword ptr [rax]", "qword ptr [rax]",
                "xmmword ptr [rax]", "ymmword ptr [rax]", "zmmword ptr [rax]", "1", "st(1)", "st"]
SHAPES_ATT = ["%eax", "%rax", "%ax", "%al", "%xmm1", "%ymm1", "%zmm1", "%mm1", "%k1", "%tmm1",
              "(%rax)", "$1", "%st(1)", "%st"]
SHAPES3_INTEL = ["eax", "rax", "xmm1", "ymm1", "zmm1", "tmm1", "dword ptr [rax]",
                 "xmmword ptr [rax]", "1", "k1"]
SHAPES3_ATT = ["%eax", "%rax", "%xmm1", "%ymm1", "%zmm1", "%tmm1", "(%rax)", "$1", "%k1"]


def lines(mnems, intel):
    sh, sh3 = (SHAPES_INTEL, SHAPES3_INTEL) if intel else (SHAPES_ATT, SHAPES3_ATT)
    out = []
    for m in mnems:
        out.append(m)
        out += ["%s %s" % (m, a) for a in sh]
        out += ["%s %s, %s" % (m, a, b) for a in sh for b in sh]
        out += ["%s %s, %s, %s" % (m, a, b, c) for a in sh3 for b in sh3 for c in sh3]
        four = sh3[:6] + sh3[-2:]
        out += ["%s %s, %s, %s, %s" % (m, a, b, c, d) for a in four for b in four
                for c in four for d in ("1", "k1", "xmm1")]
        if not intel:
            for sfx in "bwlq":
                out += ["%s%s %s" % (m, sfx, x) for x in ("(%rax)", "%eax, (%rax)", "(%rax), %eax")]
    return out


def main():
    theme, names = sys.argv[1], sys.argv[2]
    mattr = sys.argv[3] if len(sys.argv) > 3 else None
    mnems = [l.strip() for l in open(names) if l.strip()]
    random.seed(theme)
    for intel in (False, True):
        ls = lines(mnems, intel)
        res = llvm.assemble_chunked(ls, mattr=mattr, cpu="x86-64",
                                    prefix=".intel_syntax noprefix" if intel else None)
        ok = [l for l, (b, _) in zip(ls, res) if b is not None]
        bad = [l for l, (b, _) in zip(ls, res) if b is None]
        sample = sorted(random.sample(bad, min(len(bad), 400)))
        tag = "intel" if intel else "att"
        for kind, data in (("ok", ok), ("err", sample)):
            with open("tests/x86_gaps/%s_%s_%s.txt" % (theme, tag, kind), "w") as f:
                f.write("\n".join(data) + "\n")
        print(theme, tag, len(ok), "ok", len(sample), "err sample")


if __name__ == "__main__":
    main()

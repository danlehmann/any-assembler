#!/usr/bin/env python3
"""mkcorpus.py FORMS.json OUT : the form corpus used by tests/x86_64_evex_reference.rs.

One line per distinct disassembly text of an EVEX form (Intel syntax, registers 1/2/3 as in
LLVM's output) followed by tab-separated flags: kind (r or m), n=<disp8 scale>, k, z, e
(embedded rounding), s (sae), rcp=<position of the rounding operand>, b=<broadcast element
bytes>, bc=<natural element count>, att=<AT&T mnemonic>, abn=<broadcast count accepted by
a suffixed AT&T spelling, or ->.  The tests expand every line with high registers,
decorations and displacement boundaries and compare the result with llc.
"""
import json
import sys

from classify import is_form_out, is_out
from gen import alias_bcst_counts, clean
from parse import parse_text


def main():
    forms = json.load(open(sys.argv[1]))
    items = []
    jobs = []
    for f in forms:
        if is_out(f["mnem"]) or is_form_out(f):
            continue
        kinds = {"rm": "rm", "r": "r", "m": "m"}[f["rm"]]
        if len(f["texts"]) != len(kinds):
            raise SystemExit("form without a text for each kind: %s" % f["key"])
        for kind, text in zip(kinds, f["texts"]):
            text = clean(text)
            mnem, ops = parse_text(text)
            fl = [kind]
            if kind == "m":
                fl.append("n=%d" % f["n"])
            for flag, short in (("k", "k"), ("z", "z"), ("er", "e"), ("sae", "s")):
                if f[flag]:
                    fl.append(short)
            if f["er"] or f["sae"]:
                fl.append("rcp=%d" % f["rcp"])
            mem = [o for o in ops if o["t"] == "mem"]
            if kind == "m" and f["bcst"] and mem:
                fl.append("b=%d" % f["bcst"])
                fl.append("bc=%d" % (mem[0]["bits"] // (8 * f["bcst"])))
            att = f.get("att_" + kind)
            job = None
            if att and att != mnem:
                fl.append("att=" + att)
                if kind == "m" and f["bcst"]:
                    job = len(jobs)
                    ops_k = [k if not k.startswith("W") else "M" + k.split(":")[1]
                             for k in f["ops"]]
                    jobs.append((att, ops_k, f))
            items.append((text, fl, job))
    counts = alias_bcst_counts(jobs)
    seen = set()
    out = []
    for text, fl, job in items:
        if job is not None:
            acc = counts[job]
            fl = fl + ["abn=" + (",".join(str(c) for c in sorted(acc)) if acc else "-")]
        line = "%s\t%s" % (text.replace("\t", " "), "\t".join(fl))
        if line not in seen:
            seen.add(line)
            out.append(line)
    with open(sys.argv[2], "w") as fh:
        fh.write("\n".join(sorted(out)) + "\n")
    print(len(out), "corpus lines")


main()

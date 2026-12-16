"""Assemble the evex/nf/nd templates of every legacy GPR form with llc; store bytes."""
import json, sys
sys.path.insert(0, "../x86_evex")
from forms import *
from llvm import assemble_chunked

E = sys.argv[1]
fs = load(E + "/forms.txt")
jobs = []  # (form idx, template, mem, big, line)
for i, f in enumerate(fs):
    if not renderable(f):
        continue
    bits = None
    for k in f["ops"]:
        m = GPR_KINDS.match(k)
        if m and m.group(1) in "GERO":
            bits = int(m.group(2)); break
    has_e = any(k.startswith("E") for k in f["ops"])
    for mem in ([False, True] if has_e else [False]):
        for big in (False,):
            for tmpl in ("plain", "evex", "nf", "nd", "ndnf"):
                if tmpl in ("nd", "ndnf") and not bits:
                    continue
                mn, ops = render(f, mem, big, bits if tmpl.startswith("nd") else None)
                pfx = {"plain": "", "evex": "{evex} ", "nf": "{nf} ", "nd": "", "ndnf": "{nf} "}[tmpl]
                jobs.append((i, tmpl, mem, big, "%s%s %s" % (pfx, mn, ", ".join(ops))))
lines = sorted(set(j[4] for j in jobs))
print(len(jobs), len(lines))
res = assemble_chunked(lines, prefix=".intel_syntax noprefix")
by = dict(zip(lines, res))
out = []
for (i, tmpl, mem, big, line) in jobs:
    b, e = by[line]
    out.append([i, tmpl, mem, big, line, b.hex() if b is not None else None])
json.dump(out, open(E + "/probe.json", "w"))
print(sum(1 for o in out if o[5]), "accepted")

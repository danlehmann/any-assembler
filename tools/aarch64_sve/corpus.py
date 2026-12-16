"""Stage 7: the corpora of tests/aarch64_sve_reference.rs.

For every form: two sample lines plus every operand at the smallest and largest value of its range
(accepted lines, `sve.s`) and one step outside it (lines LLVM rejects, `sve.err.s`).  Only lines
LLVM agrees with are kept.  `movprfx` forms are left out (they are checked in pairs).
"""

import json
import os
import sys

import llvm
import movprfx as mp
import shapes


def span(fld):
    """(low, high, step) of a linear operand, or None."""
    if "const" in fld or fld.get("enum") or not fld.get("bits"):
        return None
    ws = list(fld["bits"].values())
    lo = fld["bias"] + sum(w for w in ws if w < 0)
    hi = fld["bias"] + sum(w for w in ws if w > 0)
    return lo, hi, min(abs(w) for w in ws)


def main(forms_path, out_dir):
    forms = json.load(open(forms_path))["forms"]
    ok, err = [], []
    for f in forms:
        if f["mnemonic"] == "movprfx" or not f["samples"]:
            continue
        for smp in f["samples"][:2]:
            ok.append(mp.render(f, smp[1]))
        base = [list(v) for v in f["samples"][0][1]]
        rejected_one = False
        for j, fld in enumerate(f["fields"]):
            if fld["kind"] in ("tiles", "list"):
                continue
            s = span(fld)
            if s is None:
                continue
            lo, hi, step = s
            immlike = fld["kind"] in ("imm", "fp")
            cands = [(lo, ok), (hi, ok)] if immlike else []
            # One rejected line per form: the first operand with room outside its range.
            if not rejected_one:
                outside = lo - step if immlike and lo - step >= 0 or fld["kind"] == "imm" else hi + step
                cands.append((outside, err))
                rejected_one = True
            for v, bucket in cands:
                vals = [list(x) for x in base]
                vals[j][1] = v
                try:
                    bucket.append(mp.render(f, vals))
                except Exception:
                    pass
    ok = list(dict.fromkeys(ok))
    err = [e for e in dict.fromkeys(err) if e not in set(ok)]
    words = []
    for i in range(0, len(ok), 20000):
        words += llvm.assemble(ok[i : i + 20000])
    ok = [l for l, w in zip(ok, words) if w is not None]
    words = []
    for i in range(0, len(err), 20000):
        words += llvm.assemble(err[i : i + 20000])
    err = [l for l, w in zip(err, words) if w is None]
    open(os.path.join(out_dir, "sve.s"), "w").write("\n".join(ok) + "\n")
    open(os.path.join(out_dir, "sve.err.s"), "w").write("\n".join(err) + "\n")
    print("accepted", len(ok), "rejected", len(err))


if __name__ == "__main__":
    main(*sys.argv[1:3])

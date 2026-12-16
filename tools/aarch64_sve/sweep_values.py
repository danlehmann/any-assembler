"""Differential sweep: boundary and out-of-range operand values for every form.

For each form, each linear operand is varied over its extremes, neighbours and just outside its
range (the other operands keep the first sample's values); every line is assembled by LLVM and by
this assembler and the results compared.
"""

import json
import sys

import compare
import llvm
import shapes


def values_for(fld):
    if "const" in fld:
        c = fld["const"]
        return [c, c + 1, c - 1]
    if fld.get("enum"):
        keys = list(fld["enum"])
        if fld["kind"].startswith("fp"):
            ks = [float(k) for k in keys]
        else:
            ks = [int(k) for k in keys]
        pick = ks[:3] + ks[-3:]
        return pick
    if fld.get("bits") is None or not fld["bits"]:
        return [0, 1]
    ws = [w for w in fld["bits"].values()]
    lo = fld["bias"] + sum(w for w in ws if w < 0)
    hi = fld["bias"] + sum(w for w in ws if w > 0)
    step = min(abs(w) for w in ws)
    vals = {lo, hi, lo + step, hi - step, lo - step, hi + step, lo - 1, hi + 1, (lo + hi) // 2, 0, 1, 15, 16, 31, 32, 7, 8}
    if fld["kind"] in ("z", "p", "pn", "x", "w", "list", "za", "zah", "zav", "b", "h", "s", "d", "q", "v"):
        vals = {v for v in vals if v >= 0}
    return sorted(vals)


def main(forms_path, out_path, limit=None):
    forms = json.load(open(forms_path))["forms"]
    lines = []
    for f in forms:
        if f["mnemonic"] == "movprfx":
            continue
        style = ["#" if fl.get("style") != "b" else "" for fl in f["fields"]]
        for smp in f["samples"][:3]:
            base = [tuple(v) for v in smp[1]]
            for j, fld in enumerate(f["fields"]):
                if fld["kind"] in ("tiles",):
                    continue
                for v in values_for(fld):
                    vals = list(base)
                    vals[j] = (vals[j][0], v)
                    try:
                        lines.append(f["mnemonic"] + " " + shapes.render(f["shape"], vals, style))
                    except Exception:
                        pass
            # A tied operand (same bits as an earlier one) that differs.
            for j, fld in enumerate(f["fields"]):
                for i in range(j):
                    if fld.get("bits") and fld.get("bits") == f["fields"][i].get("bits"):
                        for d in (1, -1, 5):
                            vals = list(base)
                            vals[j] = (vals[j][0], vals[j][1] + d)
                            try:
                                lines.append(f["mnemonic"] + " " + shapes.render(f["shape"], vals, style))
                            except Exception:
                                pass
    lines = list(dict.fromkeys(lines))
    if limit:
        lines = lines[:limit]
    print("lines", len(lines), flush=True)
    d = compare.compare(lines)
    print("diffs", len(d))
    json.dump(d, open(out_path, "w"))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else None)

"""Stage 4b: which immediates LLVM wants written with `#`, without it, or either way.

For every immediate-like operand of every form, the first sample is assembled with that operand
written both ways (the others written the way already found to work).  Adds "style" ("h", "b" or
"e") to the fields in forms2.json.
"""

import json
import sys

import llvm
import shapes

IMMISH = {"imm", "fp", "pat", "prfop", "range"}


def main(inp, out):
    g = json.load(open(inp))
    forms = g["forms"]
    todo = []  # (form index, field index)
    for fi, f in enumerate(forms):
        for j, fld in enumerate(f["fields"]):
            if fld["kind"].split("|")[0] in IMMISH or fld["kind"].startswith("range"):
                todo.append((fi, j))
    ok = {}  # (fi, j) -> {"#": bool|None, "": bool|None}
    cur = {}  # (fi) -> list of preferred prefixes
    for fi, f in enumerate(forms):
        cur[fi] = ["#"] * len(f["fields"])
    for fi, j in todo:
        ok[(fi, j)] = {"#": None, "": None}
    for rnd in range(4):
        lines, keys = [], []
        for fi, j in todo:
            f = forms[fi]
            if f["mnemonic"] == "movprfx":
                continue
            for pre in ("#", ""):
                if ok[(fi, j)][pre] is not None and rnd > 0 and any(ok[(fi, j)].values()):
                    continue
                style = list(cur[fi])
                style[j] = pre
                vals = [tuple(v) for v in f["samples"][0][1]]
                try:
                    lines.append(f["mnemonic"] + " " + shapes.render(f["shape"], vals, style))
                except Exception:
                    continue
                keys.append((fi, j, pre))
        words = []
        for i in range(0, len(lines), 20000):
            words += llvm.assemble(lines[i:i + 20000])
        for (fi, j, pre), w in zip(keys, words):
            ok[(fi, j)][pre] = w is not None
        # Operands for which neither style worked: assume the others are written as they were found.
        for fi, j in todo:
            r = ok[(fi, j)]
            if r["#"] or r[""]:
                cur[fi][j] = "#" if r["#"] else ""
    # Forms where no single operand could be varied alone: try every combination.
    import itertools
    bad = sorted({fi for (fi, j), r in ok.items() if not (r["#"] or r[""])})
    lines, keys = [], []
    for fi in bad:
        f = forms[fi]
        js = [j for (fj, j) in todo if fj == fi]
        vals = [tuple(v) for v in f["samples"][0][1]]
        for combo in itertools.product("#" if False else ("#", ""), repeat=len(js)):
            style = ["#"] * len(f["fields"])
            for j, p in zip(js, combo):
                style[j] = p
            lines.append(f["mnemonic"] + " " + shapes.render(f["shape"], vals, style))
            keys.append((fi, js, combo))
    words = []
    for i in range(0, len(lines), 20000):
        words += llvm.assemble(lines[i:i + 20000])
    for (fi, js, combo), w in zip(keys, words):
        if w is not None:
            for j, p in zip(js, combo):
                ok[(fi, j)][p] = True
    stats = {"h": 0, "b": 0, "e": 0, "x": 0}
    for (fi, j), r in ok.items():
        s = "e" if r["#"] and r[""] else "h" if r["#"] else "b" if r[""] else "x"
        stats[s] += 1
        forms[fi]["fields"][j]["style"] = s
    json.dump(g, open(out, "w"))
    print(stats)


if __name__ == "__main__":
    main(*sys.argv[1:3])

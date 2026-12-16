"""Differential sweep of optional operands: every form's sample with trailing or inner operands
dropped (`ptrue p0.s`, `ld1b {z0.b}, p0/z, [x0, #0, mul vl]` -> `[x0]`, `cntb x0, all, mul #1`)."""

import json
import re
import sys

import compare
import movprfx as mp


def split_top(s):
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "[{":
            depth += 1
        elif ch in "]}":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += ch
    out.append(cur)
    return out


def variants(line):
    m, _, rest = line.partition(" ")
    ops = split_top(rest) if rest else []
    outs = []
    for k in range(1, 3):
        if len(ops) > k:
            outs.append(m + " " + ",".join(ops[:-k]).strip())
    # inside brackets: drop the trailing parts
    for i, op in enumerate(ops):
        o = op.strip()
        if o.startswith("[") and o.endswith("]"):
            parts = [p.strip() for p in o[1:-1].split(",")]
            for k in range(1, len(parts)):
                new = "[" + ", ".join(parts[:-k]) + "]"
                outs.append(m + " " + ", ".join([x.strip() for x in ops[:i]] + [new] + [x.strip() for x in ops[i + 1:]]))
    # `mul #1` style removal
    return outs


def main(forms_path, out_path):
    forms = json.load(open(forms_path))["forms"]
    lines = []
    for f in forms:
        if f["mnemonic"] == "movprfx" or not f["samples"]:
            continue
        for smp in f["samples"][:2]:
            for text in variants(mp.render(f, smp[1])):
                lines.append(text)
    lines = list(dict.fromkeys(lines))
    print("lines", len(lines), flush=True)
    d = compare.compare(lines)
    print("diffs", len(d))
    json.dump(d, open(out_path, "w"))


if __name__ == "__main__":
    main(*sys.argv[1:3])

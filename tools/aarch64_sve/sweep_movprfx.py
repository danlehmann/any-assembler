"""Differential sweep of the movprfx pairing checks: `movprfx; instruction` for every form."""

import json
import sys

import compare
import llvm
import movprfx as mp
import shapes


def main(forms_path, out_path):
    forms = json.load(open(forms_path))["forms"]
    pairs = []
    for f in forms:
        if f["mnemonic"] == "movprfx" or not f["samples"]:
            continue
        for sample in f["samples"][:2]:
            vals = [list(v) for v in sample[1]]
            first = f["fields"][0] if f["fields"] else {"kind": ""}
            dst = vals[0][1] if first["kind"] == "z" else 5
            text = mp.render(f, vals)
            pg = next((v[1] for v in vals if v[0] == "p"), 0) % 8
            prefixes = [f"movprfx z{dst}, z8", f"movprfx z{dst + 1 & 31}, z8", f"movprfx z{dst}, z{dst}"]
            for s in "bhsd":
                prefixes.append(f"movprfx z{dst}.{s}, p{pg}/m, z8.{s}")
                prefixes.append(f"movprfx z{dst}.{s}, p{pg ^ 1}/z, z8.{s}")
            for p in prefixes:
                pairs.append((p, text))
            # every other register operand equal to the destination
            for j, fl in enumerate(f["fields"][1:], 1):
                if fl["kind"] in ("z",) + mp.FPR:
                    v2 = [list(v) for v in vals]
                    v2[j][1] = dst
                    for p in prefixes[:1] + prefixes[3:4]:
                        pairs.append((p, mp.render(f, v2)))
    pairs = list(dict.fromkeys(pairs))
    print("pairs", len(pairs), flush=True)
    bad = []
    for i in range(0, len(pairs), 6000):
        chunk = pairs[i : i + 6000]
        errs = llvm.pair_errors(chunk)
        lines = ["!" + a + "|" + b for a, b in chunk]
        ours = compare.mine(lines, ",".join(x.lstrip("+") for x in llvm.ALL.split(",")))
        for (a, b), e, m in zip(chunk, errs, ours):
            if e is not None and e.startswith("FIRST"):
                continue
            if e is None:
                if m.startswith("ERR"):
                    bad.append((a, b, None, m))
            elif "unpredictable" not in e:
                if not m.startswith("ERR"):
                    bad.append((a, b, e, m))
            elif not m.startswith("ERR") or e not in m:
                bad.append((a, b, e, m))
    print("mismatches", len(bad))
    json.dump(bad, open(out_path, "w"))
    for x in bad[:25]:
        print(x)


if __name__ == "__main__":
    main(*sys.argv[1:3])

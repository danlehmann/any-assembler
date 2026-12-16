"""Stage 4: aliases.

Every word of the sweep is decoded with and without aliases.  A word that prints as an alias gives
a (alias form -> base form) pair; the operands of the base instruction are matched against those of
the alias to find which alias operand (or constant) each one comes from.
"""

import collections
import json
import sys

import layout
import llvm
import shapes


def main(sweep_path, forms_path, out_path):
    sweep = json.load(open(sweep_path))
    base = {(f["mnemonic"], f["shape"]) for f in json.load(open(forms_path))["forms"]}
    words = [w for lst in sweep.values() for w, _ in lst]
    d_alias = layout.Decoder(aliases=True)
    d_base = layout.Decoder(aliases=False)
    ra = d_alias.many(words)
    rb = d_base.many(words)
    groups = collections.defaultdict(list)
    for w, a, b in zip(words, ra, rb):
        if not a or not b:
            continue
        if (a[0], a[1]) == (b[0], b[1]):
            continue
        groups[((a[0], a[1]), (b[0], b[1]))].append((w, a[2], b[2]))
    out = []
    for (ak, bk), smp in sorted(groups.items()):
        n_alias = len(smp[0][1])
        n_base = len(smp[0][2])
        mapping = []
        ok = True
        for k in range(n_base):
            src = None
            for j in range(n_alias):
                if all(a[j][1] == b[k][1] for _, a, b in smp):
                    src = ("a", j)
                    break
            if src is None:
                vals = {b[k][1] for _, _, b in smp}
                if len(vals) == 1:
                    src = ("c", vals.pop())
            if src is None:
                ok = False
                break
            mapping.append(src)
        out.append({"alias": list(ak), "base": list(bk), "map": mapping if ok else None, "n": len(smp),
                    "example": [smp[0][0], smp[0][1], smp[0][2]]})
    json.dump(out, open(out_path, "w"))
    print("alias pairs", len(out), "unresolved", sum(1 for o in out if o["map"] is None))


if __name__ == "__main__":
    main(*sys.argv[1:4])

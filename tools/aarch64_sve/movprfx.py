"""Stage 6: which instructions may follow a `movprfx`, and under which conditions.

LLVM checks the pair `movprfx; instruction`.  For every form the first operand (a Z register at
bits 4:0) is the destination.  Probing with LLVM gives, per form:

  * whether it can follow a movprfx at all,
  * for a predicated prefix, the element sizes it accepts (none: only the unpredicated prefix),
  * which Z operands must differ from the destination (`destination also used as non-destructive
    source`).

Output: json mapping "mnemonic<TAB>shape" to {"esz": mask, "noalias": [field indices]} (forms that
cannot be prefixed are absent).  The governing predicate is the first `p` operand.
"""

import json
import sys

import llvm
import shapes

SIZES = "bhsd"
FPR = ("b", "h", "s", "d", "q", "v")
NOT_PREFIXABLE = "suggest replacing movprfx with mov"


def render(f, vals):
    style = ["#" if fl.get("style") != "b" else "" for fl in f["fields"]]
    return f["mnemonic"] + " " + shapes.render(f["shape"], [tuple(v) for v in vals], style)


def main(forms_path, out_path):
    forms = json.load(open(forms_path))["forms"]
    probes = []  # (pair, tag)
    infos = {}
    for fi, f in enumerate(forms):
        if f["mnemonic"] == "movprfx":
            continue
        fl = f["fields"]
        if not fl or fl[0]["kind"] != "z" or sorted(map(int, fl[0]["bits"])) != [0, 1, 2, 3, 4]:
            continue
        if not f["samples"]:
            continue
        # Pick the sample whose registers are all distinct (apart from tied operands).
        vals = [list(v) for v in f["samples"][0][1]]
        # Normalise the registers: destination z2 (tied operands too), the others z3.. (kept small
        # for the restricted register ranges), predicate p0..p7.
        d = 2
        pool = iter([3, 4, 5, 6, 7, 1, 0])
        base_bits = fl[0]["bits"]
        for j, v in enumerate(vals):
            if v[0] == "z" and j < len(fl):
                v[1] = d if fl[j]["bits"] == base_bits else next(pool)
            elif v[0] in FPR and j < len(fl):
                v[1] = 9
            elif v[0] == "p" and j < len(fl):
                v[1] %= 8
        m = 8
        pg = next((v[1] for v in vals if v[0] == "p"), None)
        text = render(f, vals)
        info = {"f": f, "d": d, "pg": pg, "text": text}
        infos[fi] = info
        probes.append(((f"movprfx z{d}, z{m}", text), (fi, "plain")))
        for s in SIZES:
            p = pg if pg is not None else 0
            probes.append(((f"movprfx z{d}.{s}, p{p}/m, z{m}.{s}", text), (fi, "esz", s)))
        if pg is not None:
            probes.append(((f"movprfx z{d}.s, p{(pg + 1) % 8}/m, z{m}.s", text), (fi, "pg")))
        for j in range(1, len(fl)):
            if (fl[j]["kind"] != "z" and fl[j]["kind"] not in FPR) or fl[j]["bits"] == base_bits:
                continue
            v2 = [list(v) for v in vals]
            v2[j][1] = d
            probes.append(((f"movprfx z{d}, z{m}", render(f, v2)), (fi, "alias", j)))
    res = {}
    for i in range(0, len(probes), 5000):
        chunk = probes[i : i + 5000]
        errs = llvm.pair_errors([p for p, _ in chunk])
        for (_, tag), e in zip(chunk, errs):
            res[tag] = e
    out = {}
    odd = []
    for fi, info in infos.items():
        f = info["f"]
        plain = res[(fi, "plain")]
        if plain is not None and NOT_PREFIXABLE in plain:
            continue
        if plain is not None and plain.startswith("FIRST") or (plain and "also used" in plain):
            odd.append((info["text"], plain))
            continue
        if plain is not None and "different destination" not in plain:
            # Any other error (an unassemblable sample) is reported.
            odd.append((info["text"], plain))
        esz = 0
        for k, s in enumerate(SIZES):
            e = res[(fi, "esz", s)]
            if e is None:
                esz |= 1 << k
            elif "different element size" in e or "unpredicated movprfx" in e or "different general" in e:
                pass
            else:
                odd.append((info["text"], s, e))
        if info["pg"] is not None:
            e = res[(fi, "pg")]
            if esz & 4 and e is not None and "different general predicate" not in e:
                odd.append((info["text"], "pg", e))
            if esz & 4 and e is None:
                odd.append((info["text"], "pg-ok", e))
        noalias = []
        for key, e in res.items():
            if key[0] == fi and key[1] == "alias":
                if e is not None and "also used" in e:
                    noalias.append(key[2])
                elif e is not None and "FIRST" not in e and "must match" not in e:
                    odd.append((info["text"], key, e))
        out["%s\t%s" % (f["mnemonic"], f["shape"])] = {"esz": esz, "noalias": sorted(noalias), "pg": info["pg"] is not None}
    json.dump(out, open(out_path, "w"))
    print("forms", len(infos), "prefixable", len(out), "odd", len(odd))
    for o in odd[:40]:
        print(o)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])

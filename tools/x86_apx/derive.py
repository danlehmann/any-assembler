"""derive.py DIR : promoted (EVEX map 4) legacy forms from the llc probes -> DIR/apx_forms.json."""
import json, re, sys
sys.path.insert(0, ".")
from forms import *

SZ = {8: "b", 16: "w", 32: "d", 64: "q"}
FEATS = {}
for ln in open("../../src/x86/features.rs"):
    m = re.match(r'\s+([A-Z0-9_]+) = (\d+), "([^"]+)";', ln)
    if m:
        FEATS[int(m.group(2))] = m.group(3)


def feat_names(bits):
    return [n for b, n in sorted(FEATS.items()) if bits >> b & 1 and n not in ("x87", "sse2", "sse")]


def kind_tok(k):
    m = GPR_KINDS.match(k)
    if m:
        t, b = m.group(1), int(m.group(2))
        if t == "M":
            return "M%d" % b if b else "M"
        return {"G": "G", "E": "E", "R": "R", "B": "B"}[t] + SZ[b]
    if k == "Cl":
        return "CL"
    if k == "Dx":
        return "DX"
    if k == "One":
        return "1"
    if k.startswith("Ibs"):
        return "Ibs"
    if k.startswith("Iz"):
        return "Iz"
    return k


def header(b):
    by = bytes.fromhex(b)
    assert by[0] == 0x62
    p0, p1, p2 = by[1], by[2], by[3]
    return {"map": p0 & 7, "w": p1 >> 7, "pp": p1 & 3, "p2": p2, "op": by[4], "modrm": by[5] if len(by) > 5 else None,
            "p0": p0, "p1": p1}



def main(E):
    fs = load(E + "/forms.txt")
    pr = json.load(open(E + "/probe.json"))
    # group probes per form: template -> bytes (prefer mem variant when the form has E)
    per = {}
    for i, t, mem, big, line, b in pr:
        f = fs[i]
        has_e = any(k.startswith("E") for k in f["ops"])
        if has_e and not mem:
            continue
        per.setdefault(i, {})[t] = b

    lines = {}
    anom = []
    for i, d in per.items():
        f = fs[i]
        if not f["modrm"] or f["plus_r"]:
            continue
        if f["ops"] and f["ops"][0].startswith("A"):
            continue
        for tmpl in ("evex", "nf", "nd", "ndnf"):
            b = d.get(tmpl)
            if not b or b[:2] != "62":
                continue
            h = header(b)
            nd = tmpl.startswith("nd")
            isnf = tmpl.endswith("nf") or tmpl == "nf"
            # P2: z L'L must be 0, bits 1:0 0, V' = 1 (low registers)
            p2 = h["p2"]
            base = 0x08 | (0x10 if nd else 0) | (0x04 if isnf else 0)
            if p2 != base:
                anom.append((f["mnem"], f["ops"], tmpl, b[:12], "p2=%02x" % p2))
                # setcc: ZU bit etc. are not set by plain promotion; others unexpected
                if tmpl in ("evex", "nf", "nd", "ndnf"):
                    continue
            key = (f["mnem"], tuple(f["ops"]), f["osz"], i)
            ent = lines.setdefault(i, {"f": f})
            ent[tmpl] = h
        # nothing else
    out = []
    for i, ent in lines.items():
        f = ent["f"]
        rec = {"i": i, "mnem": f["mnem"], "ops": f["ops"], "osz": f["osz"], "digit": f["digit"], "imm": f["imm"],
               "feat": feat_names(f["feat"]), "amb": f["amb"], "legacy_op": f["opcode"]}
        for t in ("evex", "nf", "nd", "ndnf"):
            if t in ent:
                rec[t] = ent[t]
        out.append(rec)
    json.dump(out, open(E + "/apx_forms.json", "w"))
    print(len(out), "forms with promotion;", len(anom), "anomalies")
    import collections
    for a in anom[:40]:
        print(a)


if __name__ == "__main__":
    main(sys.argv[1])

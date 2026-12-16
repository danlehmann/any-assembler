"""Stage 3: opcode values, enumerated operands, register-31 classes and feature requirements.

Reads forms.json from layout.py, assembles a few printed samples of each form with llc to find the
fixed bits, enumerates operands that are not linear in their bits, and writes forms2.json.
"""

import json
import re
import sys

import layout
import llvm
import shapes

BASE = "+neon"


def solve(field, value):
    """Bits (as an int) encoding `value` in a linear field, or None."""
    bits = [(int(b), w) for b, w in field["bits"].items()]
    npos = sum(1 for b in bits if b[1] > 0)
    sgn = -1 if len(bits) - npos > npos else 1
    major = sorted(((p, w * sgn) for p, w in bits if w * sgn > 0), key=lambda x: -x[1])
    minor = [(p, w * sgn) for p, w in bits if w * sgn < 0]
    for subset in range(1 << len(minor)):
        rem = (value - field["bias"]) * sgn
        out = 0
        for i, (p, w) in enumerate(minor):
            if subset >> i & 1:
                rem -= w
                out |= 1 << p
        for p, w in major:
            if rem >= w:
                rem -= w
                out |= 1 << p
        if rem == 0:
            return out
    return None


def encode(form, values):
    w = form["opcode"]
    for fld, (k, v) in zip(form["fields"], values):
        if "const" in fld:
            if fld["const"] != v:
                return None
        elif fld.get("enum") is not None:
            b = fld["enum"].get(repr(v))
            if b is None:
                return None
            w |= b
        else:
            b = solve(fld, v)
            if b is None:
                return None
            w |= b
    return w


def field_mask(fld):
    if "const" in fld:
        return 0
    if fld.get("enum") is not None:
        m = 0
        for b in fld["enum"].values():
            m |= b
        return m
    m = 0
    for b in fld["bits"]:
        m |= 1 << int(b)
    return m


def main(inp, out):
    forms = json.load(open(inp))
    dec = layout.Decoder(aliases=False)
    # 1. enumerate non-linear operands
    for f in forms:
        w0 = f["samples"][0][0]
        for j, fld in enumerate(f["fields"]):
            if not fld.get("nonlinear"):
                continue
            vis = fld["visible"]
            if len(vis) > 13 or not vis:
                fld["enum"] = None
                fld["issue"] = "too many/no bits (%d)" % len(vis)
                continue
            base = w0
            for b in vis:
                base &= ~(1 << b)
            words = []
            for c in range(1 << len(vis)):
                w = base
                for i, b in enumerate(vis):
                    if c >> i & 1:
                        w |= 1 << b
                words.append(w)
            res = dec.many(words)
            enum = {}
            for w, r in zip(words, res):
                if r and (r[0], r[1]) == (f["mnemonic"], f["shape"]):
                    enum.setdefault(repr(r[2][j][1]), w & sum(1 << b for b in vis))
            fld["enum"] = enum
            del fld["nonlinear"]
    # 2. llc words for the samples
    lines = []
    owners = []
    for fi, f in enumerate(forms):
        for si, (w, vals) in enumerate(f["samples"]):
            lines.append(f["mnemonic"] + " " + shapes.render(f["shape"], [tuple(v) for v in vals]))
            owners.append((fi, si))
    words = []
    for i in range(0, len(lines), 20000):
        words += llvm.assemble(lines[i:i + 20000])
    # Second style: no `#` on immediates (element indices and ZA slice offsets are written bare).
    retry = [i for i, w in enumerate(words) if w is None]
    lines2 = []
    for i in retry:
        fi, si = owners[i]
        f = forms[fi]
        lines2.append(f["mnemonic"] + " " + shapes.render(f["shape"], [tuple(v) for v in f["samples"][si][1]], hash_=""))
    for i, l2, w in zip(retry, lines2, llvm.assemble(lines2) if lines2 else []):
        if w is not None:
            words[i] = w
            lines[i] = l2
    llcw = {}
    for (fi, si), w, l in zip(owners, words, lines):
        llcw.setdefault(fi, []).append((si, w, l))
    bad = []
    for fi, f in enumerate(forms):
        mask = 0
        for fld in f["fields"]:
            m = field_mask(fld)
            mask |= m
        ops = set()
        rej = 0
        for si, w, l in llcw[fi]:
            if w is None:
                rej += 1
                continue
            ops.add(w & ~mask & 0xFFFFFFFF)
        f["rejected_samples"] = rej
        if f["mnemonic"] == "movprfx":
            # llc refuses movprfx followed by `nop`; take the decoder's word, hidden bits zero.
            f["opcode"] = f["samples"][0][0] & ~mask & 0xFFFFFFFF
        elif len(ops) == 1:
            f["opcode"] = ops.pop()
        else:
            f["opcode"] = None
            bad.append((f["mnemonic"], f["shape"], "opcode", sorted(ops)[:3], rej))
    # 2b. what register 31 means in x/w fields
    for f in forms:
        w0 = f["samples"][0][0]
        for j, fld in enumerate(f["fields"]):
            if "const" in fld or fld.get("enum") is not None or fld["kind"].split("|")[0] not in ("x", "w", "xsp", "xzr", "wzr", "wsp"):
                continue
            b = solve(fld, 31)
            if b is None:
                fld["r31"] = "none"
                continue
            w = w0
            for pos in fld["bits"]:
                w &= ~(1 << int(pos))
            r = dec.one(w | b)
            if r and (r[0], r[1]) == (f["mnemonic"], f["shape"]):
                fld["r31"] = r[2][j][0]
            else:
                fld["r31"] = "bad"
    # 3. requirement strings
    def accepted_line(fi):
        for si, w, l in llcw[fi]:
            if w is not None:
                return l
        return llcw[fi][0][2]

    errs = llvm.errors([accepted_line(fi) for fi in range(len(forms))], BASE)
    for f, e in zip(forms, errs):
        f["req"] = e
    json.dump({"forms": forms, "bad": bad}, open(out, "w"))
    print("forms", len(forms), "bad", len(bad))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])

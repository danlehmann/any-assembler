#!/usr/bin/env python3
"""emit.py FORMS.json OUT.rs : write the EVEX table in the DSL of src/x86/table.rs."""
import json
import os
import sys
from collections import defaultdict

from classify import features, is_form_out, is_out
from gen import alias_bcst_counts

MAPTOK = {1: "0F", 2: "0F 38", 3: "0F 3A", 5: "map5", 6: "map6"}
PP = {0: "", 1: "p66", 2: "pf3", 3: "pf2"}


VCMP = ("eq lt le unord neq nlt nle ord eq_uq nge ngt false neq_oq ge gt true eq_os lt_oq le_oq "
        "unord_s neq_us nlt_uq nle_uq ord_s eq_us nge_uq ngt_uq false_os neq_os ge_oq gt_oq "
        "true_us").split()
VPCMP = {"": [(1, "lt"), (2, "le"), (4, "neq"), (5, "nlt"), (6, "nle")],
         "u": [(0, "eq"), (1, "lt"), (2, "le"), (4, "neq"), (5, "nlt"), (6, "nle")]}


def aliases(f):
    """Predicate pseudo-op spellings of the compare instructions: (mnemonic, imm)."""
    m = f["mnem"]
    if m in ("vcmpps", "vcmppd", "vcmpss", "vcmpsd", "vcmpph", "vcmpsh"):
        return [("vcmp%s%s" % (cc, m[4:]), i) for i, cc in enumerate(VCMP)]
    for u in ("", "u"):
        for t in "bwdq":
            if m == "vpcmp%s%s" % (u, t):
                return [("vpcmp%s%s%s" % (cc, u, t), i) for i, cc in VPCMP[u]]
    if m == "vpclmulqdq":
        return [("vpclmul%s%sdq" % (a, b), i) for (a, b, i) in
                (("lq", "lq", 0x00), ("hq", "lq", 0x01), ("lq", "hq", 0x10), ("hq", "hq", 0x11))]
    return []


USI = ("vcvtss2usi", "vcvtsd2usi", "vcvttss2usi", "vcvttsd2usi", "vcvtsh2usi", "vcvttsh2usi")


def extra_lines(out):
    """Spellings LLVM accepts for forms already in `out` (text lines, in place)."""
    extra = []
    for ln in out:
        name, rest = ln.split(" ", 1)
        if name in ("vpandq", "vpandnq", "vporq", "vpxorq"):
            # LLVM maps vpand/vpandn/vpor/vpxor with a memory operand to the *q forms
            mem = rest.replace("WX:128", "M128").replace("WY:256", "M256").replace("WZ:512", "M512")
            head, feat = mem.rsplit(" @", 1)
            extra.append(name[:-1] + " " + head + " attonly @" + feat)
        if name == "vmovq" and (rest.startswith("VX,Rq") or rest.startswith("Rq,VX")):
            extra.append("vmovd " + rest)
        if name == "vpextrb" and rest.startswith("Rd,"):
            extra.append(name + " Rq" + rest[2:])
        if name == "vextractps" and rest.startswith("Ed,"):
            extra.append(name + " Rq" + rest[2:])
        if name in ("vpinsrb", "vpinsrw") and ",Rd,Ib" in rest:
            extra.append(name + " " + rest.replace(",Rd,Ib", ",Rq,Ib"))
        if name == "vpextrw" and rest.startswith("Gd,"):
            extra.append(name + " Gq" + rest[2:])
    return out + extra


def line(f, mnem, ops, feats, imm=None, bn=None, noamb=False, attonly=False):
    t = [mnem + " " + ",".join(ops) if ops else mnem, ":", "ev%d" % f["ll"]]
    if f["w"]:
        t.append("evw1")
    if PP[f["pp"]]:
        t.append(PP[f["pp"]])
    t.append(MAPTOK[f["mp"]])
    t.append("%02X" % f["op"])
    if f["digit"] is not None:
        t.append("/%d" % f["digit"])
    if imm is not None:
        t.append("imm=%02X" % imm)
    t.append("n=%d" % f["n"])
    if f["bcst"]:
        t.append("b=%d" % f["bcst"])
    if bn:
        t.append("bn=%d" % bn)
    if f.get("kpair"):
        t.append("kpair")
    if f["k"]:
        t.append("k")
    if f["z"]:
        t.append("z")
    if f["er"]:
        t.append("er")
    if f["sae"]:
        t.append("sae")
    if f["er"] or f["sae"]:
        t.append("rcp=%d" % f["rcp"])
    if attonly:
        t.append("attonly")  # LLVM maps this spelling in AT&T syntax only
    if noamb:
        t.append("dflt32")  # unsized memory is `l` in AT&T but ambiguous in Intel syntax
    t.append("@" + "+".join(feats))
    return " ".join(t)


def unsupported_rs():
    from classify import PHI
    phi = sorted(set(PHI) | {"vgather%s%d%s" % (p, n, k) for p in ("pf",) for n in (0, 1)
                             for k in ("dps", "qps", "dpd", "qpd")}
                 | {"vscatter%s%d%s" % (p, n, k) for p in ("pf",) for n in (0, 1)
                    for k in ("dps", "qps", "dpd", "qpd")})
    q = lambda names: ",\n".join('    "%s"' % n for n in names)
    return ("/// Instruction families that exist in LLVM but are out of scope, for error messages.\n"
            "pub fn unsupported_family(mnem: &str) -> Option<&'static str> {\n"
            "    const PHI: &[&str] = &[\n%s,\n    ];\n"
            "    if PHI.contains(&mnem) {\n"
            "        Some(\"Xeon Phi (AVX512ER/PF/4FMAPS/4VNNIW)\")\n"
            "    } else {\n        None\n    }\n}\n" % q(phi))


def main():
    forms = json.load(open(sys.argv[1]))
    forms = [f for f in forms if not is_out(f["mnem"]) and not is_form_out(f)]
    # VL requirement: a form below 512 bits that has wider/narrower siblings
    groups = defaultdict(set)
    for f in forms:
        groups[(f["mp"], f["pp"], f["w"], f["op"], f["digit"], f["mnem"])].add(f["ll"])
    out = []
    pending = []
    for f in sorted(forms, key=lambda f: (f["mnem"], f["mp"], f["pp"], f["op"], f["w"], f["ll"],
                                          f["digit"] or 0, f["ops"])):
        feats = features(f["mnem"], f["mp"])
        sib = groups[(f["mp"], f["pp"], f["w"], f["op"], f["digit"], f["mnem"])]
        if f["ll"] < 2 and len(sib) > 1 and "avx10.2" not in feats:
            feats.append("avx512vl")
        if f["n"] < 0:
            raise SystemExit("no disp8 scale for %s" % f)
        if f["mnem"].startswith("vp2intersect"):
            f = dict(f, digit=None, ops=["VK"] + f["ops"][1:], kpair=True)
        out.append(line(f, f["mnem"], f["ops"], feats, noamb=(
            f["mnem"].startswith(("vcvtsi2", "vcvtusi2")) and f["ops"][-1].startswith("E"))))
        if f["mnem"] in USI:
            out.append(line(f, f["mnem"] + ("l" if f["ops"][0] == "Gd" else "q"), f["ops"],
                            feats, attonly=True))
        for name, imm in aliases(f):
            out.append(line(f, name, f["ops"][:-1], feats, imm))
        # AT&T spellings with an operand-size suffix take memory only
        att = f.get("att_m")
        if att and att != f["mnem"] and f["rm"] != "r":
            ops = [k if not k.startswith("W") else "M" + k.split(":")[1] for k in f["ops"]]
            pending.append((len(out), f, att, ops, feats))
            out.append(None)
    # Suffixed spellings: ask LLVM which broadcast counts they accept.
    counts = alias_bcst_counts([(a, o, f) for _, f, a, o, _ in pending if f["bcst"]])
    j = 0
    for pos, f, att, ops, feats in pending:
        g = dict(f)
        bn = None
        if f["bcst"]:
            acc = counts[j]
            j += 1
            bits = [int(k.split(":")[1]) for k in f["ops"] if k.startswith("W") or k.startswith("M")][0]
            natural = bits // (8 * f["bcst"])
            if not acc:
                g["bcst"] = 0
            elif acc != {natural}:
                if len(acc) != 1:
                    raise SystemExit("ambiguous broadcast counts for %s: %s" % (att, acc))
                bn = next(iter(acc))
        att_only = not att.startswith(("vcvtneps2bf16", "vcvtph2bf8", "vcvtph2hf8"))
        out[pos] = line(g, att, ops, feats, None, bn, attonly=att_only)
        if att.startswith(("vcvtph2bf8", "vcvtph2hf8")):
            # Intel syntax takes no mask on the suffixed spellings; AT&T takes one on memory
            out[pos] = out[pos].replace(" k z @", " @") + "\n" + line(
                g, att, ops, feats, None, bn, attonly=True)
        # ... and, with a register source of the suffix's width, the register form
        regs = [("U" + {"128": "X", "256": "Y", "512": "Z"}[k[1:]]) if k.startswith("M") and k[1:].isdigit() else k
                for k in ops]
        if regs != ops:
            reg_line = line(dict(g, bcst=0), att, regs, feats, None, None, attonly=att_only)
            if att.startswith(("vcvtph2bf8", "vcvtph2hf8", "vcvtneps2bf16")):
                # LLVM takes a mask on the suffixed spelling of these only with memory
                reg_line = reg_line.replace(" k z ", " ").replace(" k ", " ")
            out[pos] += "\n" + reg_line
    if os.environ.get("EVEX_AVX102"):
        # LLVM accepts `{sae}` on the 256-bit forms of these conversions (EVEX.b with L'L = 0)
        sae256 = ("vcvttpd2dqs", "vcvttpd2udqs", "vcvttpd2qqs", "vcvttpd2uqqs", "vcvttps2qqs",
                  "vcvttps2uqqs")
        for i, ln in enumerate(out):
            for part in ln.split("\n"):
                name = part.split(" ", 1)[0]
                if name.rstrip("y") in sae256 and " ev1 " in part and " M256 " not in part \
                        and "VX,M256" not in part:
                    new = part.replace(" @", " sae rcp=2 @", 1) if "attonly" not in part \
                        else part.replace(" attonly @", " sae rcp=2 attonly @", 1)
                    out[i] = out[i].replace(part, new)
    out = extra_lines(out)
    with open(sys.argv[2], "w") as fh:
        fh.write("//! EVEX (%s) instruction table.\n//!\n" % (
            "AVX10.2" if os.environ.get("EVEX_AVX102") else "AVX-512"))
        fh.write("//! GENERATED by `tools/x86_evex` from LLVM's disassembler/assembler; do not edit.\n\n")
        fh.write('pub const %s: &str = r#"\n' % ("AVX10_2" if os.environ.get("EVEX_AVX102") else "EVEX"))
        fh.write("\n".join(out) + "\n")
        fh.write('"#;\n\n')
        if not os.environ.get("EVEX_AVX102"):
            fh.write(unsupported_rs())
    print(len(out), "lines")


main()

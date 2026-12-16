#!/usr/bin/env python3
"""mkvariants.py SWEEP.json RT.pkl FORMS.json OUTDIR

Writes line files (Intel and AT&T syntax) for the differential checks:
  base_{intel,att}.txt   every round-tripped probe of the table forms
  hi_{intel,att}.txt     the same with registers renumbered into xmm8..31 / r8..r11
  mem_{intel,att}.txt    memory operands with disp8*N boundary displacements and the
                         base / index / scale / segment variety of the address encoder
"""
import json
import os
import pickle
import random
import re
import sys

from classify import is_out
from gen import clean
from parse import parse_text

GPR32 = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"] + ["r%dd" % i for i in range(8, 16)]
GPR64 = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"] + ["r%d" % i for i in range(8, 16)]


def fmt_reg(o, num, att):
    t = o["t"]
    if t == "vec":
        n = "%smm%d" % (o["cls"], num)
    elif t == "k":
        n = "k%d" % o["n"]
    else:
        n = (GPR64 if o["bits"] == 64 else GPR32)[num]
    return "%" + n if att else n


def fmt_mem(o, addr_intel, addr_att, att):
    if att:
        s = addr_att
    else:
        names = {8: "byte", 16: "word", 32: "dword", 64: "qword", 128: "xmmword", 256: "ymmword",
                 512: "zmmword", 80: "tbyte", 48: "fword"}
        s = "%s ptr [%s]" % (names[o["bits"]], addr_intel)
    if o["bcst"]:
        s += "{1to%d}" % o["bcst"]
    return s


def render(mnem_i, mnem_a, ops, att, regmap, addr, gmap=None):
    """ops: parsed operands; regmap: {role number: new number}; addr: (intel, att) strings."""
    parts = []
    for o in ops:
        t = o["t"]
        if t in ("vec", "k", "gpr"):
            if t == "vec":
                num = regmap.get(o["n"], o["n"])
            elif t == "gpr":
                num = (gmap or {}).get(o["n"], o["n"])
            else:
                num = o["n"]
            s = fmt_reg(o, num, att)
            decos = o.get("deco", [])
        elif t == "mem":
            s = fmt_mem(o, addr[0], addr[1], att)
            decos = [d for d in o.get("deco", []) if not d.startswith("{1to")]
        elif t == "imm":
            s = ("$" if att else "") + o["v"]
            decos = []
        else:
            s = o["text"]
            decos = []
        for d in decos:
            s += d.replace("{k", "{%k") if att else d
        parts.append(s)
    if att:
        parts.reverse()
        return "%s\t%s" % (mnem_a, ", ".join(parts))
    return "%s\t%s" % (mnem_i, ", ".join(parts))


def main():
    sweep = json.load(open(sys.argv[1]))
    chosen, ok = pickle.load(open(sys.argv[2], "rb"))
    forms = json.load(open(sys.argv[3]))
    outdir = sys.argv[4]
    os.makedirs(outdir, exist_ok=True)
    rnd = random.Random(1234)
    used = {}
    attname = {}
    for f in forms:
        if is_out(f["mnem"]):
            continue
        reg = f["digit"] if f["digit"] is not None else 1
        used[(f["key"], reg)] = f
        for kind in "rm":
            if "att_" + kind in f:
                attname[(f["key"], f["mnem"], kind)] = f["att_" + kind]
    files = {n: [] for n in ("base_intel", "base_att", "hi_intel", "hi_att", "mem_intel",
                             "mem_att")}
    for (key, tag), text in sorted(ok.items()):
        reg = int(tag[3])
        if (key, reg) not in used or tag[0] == "v":
            continue
        text = clean(text)
        mnem, ops = parse_text(text)
        if is_out(mnem):
            continue
        kind = "r" if tag[0] in "rR" else "m"
        att_m = attname.get((key, mnem, kind), mnem)
        prefix = "{evex} " if tag[0] in "rm" else ""
        has_mem = any(o["t"] == "mem" for o in ops)
        has_vec = any(o["t"] == "vec" for o in ops)
        for att in (False, True):
            sfx = "att" if att else "intel"
            files["base_" + sfx].append(prefix + render(mnem, att_m, ops, att, {}, ("rax", "(%rax)")))
            # high / extended registers
            if has_vec or any(o["t"] == "gpr" for o in ops):
                for _ in range(2):
                    rm = {n: n + rnd.choice((0, 8, 16, 24)) for n in (1, 2, 3)}
                    gm = {n: n + rnd.choice((0, 8)) for n in (0, 1, 2, 3)}
                    line = render(mnem, att_m, ops, att, rm, ("rax", "(%rax)"), gm)
                    files["hi_" + sfx].append(prefix + line)
    # memory variants
    vtexts = {}
    for (key, tag), text in ok.items():
        if tag[0] == "v":
            m = re.search(r"\[rax \+ (0x[0-9a-f]+|\d+)\]", text)
            if m:
                vtexts[(key, tag[1:])] = int(m.group(1), 0)
    for (key, tag), text in sorted(ok.items()):
        reg = int(tag[3])
        if (key, reg) not in used or tag[0] in "rRv":
            continue
        text = clean(text)
        mnem, ops = parse_text(text)
        if is_out(mnem):
            continue
        mo = [o for o in ops if o["t"] == "mem"]
        if not mo:
            continue
        n = vtexts.get((key, tag[1:4]))
        if mo[0]["bcst"]:
            n = mo[0]["bits"] // 8
        if not n:
            continue
        att_m = attname.get((key, mnem, "m"), mnem)
        prefix = "{evex} " if tag[0] == "m" else ""
        for d in rnd.sample([0, n, -n, n - 1, n + 1, 127 * n, 128 * n, -128 * n, -129 * n,
                             127 * n + 1, 64 * n - 1, 64 * n, 2 ** 20 + n, -(2 ** 20)], 5):
            base = rnd.choice(["rax", "rbp", "rsp", "r13", "r12", "rbx"])
            idx = rnd.choice([None, "rcx", "r9", "rdi"])
            sc = rnd.choice([1, 2, 4, 8])
            if idx is None:
                a_i = "%s + %d" % (base, d)
                a_a = "%d(%%%s)" % (d, base)
            else:
                a_i = "%s + %s*%d + %d" % (base, idx, sc, d)
                a_a = "%d(%%%s,%%%s,%d)" % (d, base, idx, sc)
            for att, addr in ((False, (a_i, a_a)), (True, (a_i, a_a))):
                sfx = "att" if att else "intel"
                files["mem_" + sfx].append(prefix + render(mnem, att_m, ops, att, {}, addr))
    for name, lines in files.items():
        lines = sorted(set(lines))
        open(os.path.join(outdir, name + ".txt"), "w").write("\n".join(lines) + "\n")
        print(name, len(lines))


main()

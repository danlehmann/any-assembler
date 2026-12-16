#!/usr/bin/env python3
"""Derive the EVEX instruction table from LLVM.

usage: gen.py SWEEP.json CACHE_DIR

Stage 1 (sweep.py) disassembles the whole EVEX opcode space.  This stage keeps what LLVM's
assembler reproduces byte for byte from the disassembly text (so only encodings the assembler
really emits), derives operand kinds, disp8*N scale, broadcast, masking, zeroing, rounding and
SAE capabilities, and prints the table in the DSL of src/x86/table.rs.
"""
import json
import os
import re
import sys
from collections import OrderedDict

from llvm import FULL_ATTR, assemble, assemble_chunked, disassemble
from parse import parse_text
from sweep import enc  # noqa: F401  (re-used encoder of probe bytes)


def split_key(key):
    mp, pp, w, op, ll = key.split(",")
    return int(mp), int(pp), int(w), int(op, 16), int(ll)


def probe_hex(key, tag):
    """Rebuild the bytes of a sweep probe from its key and tag."""
    mp, pp, w, op, ll = split_key(key)
    kind, rest = tag[0], tag[1:]
    vv = int(rest[0])
    reg = int(rest[2])
    deco = rest[3:]
    if kind == "r":
        return enc(mp, pp, w, op, ll, vv, 0xC2 | reg << 3)
    if kind == "m":
        return enc(mp, pp, w, op, ll, vv, reg << 3)
    if kind == "v":
        return enc(mp, pp, w, op, ll, vv, 0x40 | reg << 3, disp=1)
    if kind == "R":
        return enc(mp, pp, w, op, ll, vv, 0xC2 | reg << 3, deco)
    return enc(mp, pp, w, op, ll, vv, reg << 3, deco)


def clean(text):
    return text.split("#")[0].strip()


def choose(data):
    """Pick vvvv usage (vv: 1 = unused, vvvv = 1111) per key, separately for the register
    and the memory spellings (`vmovss` takes vvvv only with a register source)."""
    chosen = {}
    for key, tags in data.items():
        vr = 0 if any(t[0] == "r" and t[1] == "0" for t in tags) else 1
        vm = 0 if any(t[0] in "mv" and t[1] == "0" for t in tags) else 1
        chosen[key] = (vr, vm)
    return chosen


def vv_of(chosen, key, tag):
    """The selected vvvv usage for a probe tag."""
    return chosen[key][0 if tag[0] in "rR" else 1]


def roundtrip(data, chosen, cache):
    items = []
    for key, tags in data.items():
        for tag, text in tags.items():
            if int(tag[1]) != vv_of(chosen, key, tag):
                continue
            if text.startswith("{evex}") or "tmm" in text:
                continue
            items.append((key, tag, text))
    lines = []
    for key, tag, text in items:
        t = clean(text)
        if tag[0] in "rmv":
            t = "{evex} " + t
        lines.append(t)
    res = assemble_chunked(lines, prefix=".intel_syntax noprefix")
    ok = {}
    for (key, tag, text), (b, err) in zip(items, res):
        if b is None:
            continue
        exp = bytes.fromhex(probe_hex(key, tag))
        if not any(o["t"] == "imm" for o in parse_text(text)[1]):
            exp = exp[:-1]
        if b == exp:
            ok[(key, tag)] = text
    return ok


def sig(o):
    """Shape of an operand ignoring decorations and register numbers."""
    if o["t"] == "vec":
        return ("vec", o["cls"])
    if o["t"] in ("k",):
        return ("k",)
    if o["t"] == "gpr":
        return ("gpr", o["bits"])
    if o["t"] == "mem":
        return ("mem", o["bits"])
    return (o["t"],)


def role_of(o, normal):
    if o["t"] in ("mem",):
        return "rm"
    if o["t"] in ("vec", "k", "gpr"):
        n = o["n"]
        if n == 1 and normal:
            return "reg"
        if n == 2:
            return "rm"
        if n == 3:
            return "vvvv"
        return None
    if o["t"] == "imm":
        return "imm"
    if o["t"] == "rc":
        return "rc"
    return None


class Skip(Exception):
    pass


def dsl_kind(o, role, mem=None):
    """Operand -> table DSL kind (mem: size in bits when the rm operand also accepts memory)."""
    t = o["t"]
    if t == "imm":
        return "Ib"
    if t == "vec":
        c = o["cls"].upper()
        return {"reg": "V" + c, "vvvv": "H" + c,
                "rm": ("W%s:%d" % (c, mem) if mem else "U" + c)}[role]
    if t == "k":
        return {"reg": "VK", "vvvv": "HK", "rm": ("WK:%d" % mem if mem else "UK")}[role]
    if t == "gpr":
        if o["bits"] not in (32, 64) or role == "vvvv":
            raise Skip()
        s = {32: "d", 64: "q"}[o["bits"]]
        return {"reg": "G" + s, "rm": ("E" + s if mem else "R" + s)}[role]
    if t == "mem":
        return "M%d" % o["bits"]
    raise ValueError(o)


def variants(rt, mt, normal):
    try:
        return _variants(rt, mt, normal)
    except Skip:
        return []


def _variants(rt, mt, normal):
    """Operand lists for one (register text, memory text) pair.  Yields
    (kinds, rm) with rm in ('rm', 'r', 'm')."""
    pr = parse_text(rt) if rt else None
    pm = parse_text(mt) if mt else None
    out = []
    if pr and pm and pr[0] == pm[0] and len(pr[1]) == len(pm[1]):
        merged, good = [], True
        for a, b in zip(pr[1], pm[1]):
            ra, rb = role_of(a, normal), role_of(b, normal)
            if a["t"] in ("vec", "k", "gpr") and b["t"] == "mem" and ra == "rm":
                if a["t"] == "gpr" and a["bits"] != b["bits"]:
                    good = False
                    break
                merged.append(dsl_kind(a, "rm", b["bits"]))
            elif sig(a) == sig(b) and ra == rb and ra is not None:
                merged.append(dsl_kind(a, ra))
            else:
                good = False
                break
        if good:
            return [(merged, "rm", pr[0], pr[1], pm[1])]
    for p, rm in ((pr, "r"), (pm, "m")):
        if p:
            ks = []
            for o in p[1]:
                r = role_of(o, normal)
                if r is None:
                    ks = None
                    break
                if r != "rc":
                    ks.append(dsl_kind(o, r))
            if ks is not None:
                out.append((ks, rm, p[0], p[1], p[1]))
    return out


def derive(data, chosen, ok):
    """-> list of form dicts."""
    forms = []
    for key, tags in sorted(data.items()):
        mp, pp, w, op, ll = split_key(key)

        def text(kind, reg, deco=""):
            vv = chosen[key][0 if kind in "rR" else 1]
            return ok.get((key, "%s%d.%d%s" % (kind, vv, reg, deco)))

        valid = [reg for reg in range(8) if text("r", reg) or text("m", reg)]
        if not valid:
            continue
        normal = True
        for kind in "rm":
            regs_k = [reg for reg in range(8) if text(kind, reg)]
            names = {parse_text(text(kind, reg))[0] for reg in regs_k}
            if regs_k and (len(regs_k) != 8 or len(names) != 1):
                normal = False
        normal = normal and 1 in valid
        regs = [1] if normal else valid
        for reg in regs:
            rt, mt, vt = text("r", reg), text("m", reg), text("v", reg)
            for kinds, rm, mnem, rops, mops in variants(rt, mt, normal):
                f = {"key": key, "mp": mp, "pp": pp, "w": w, "op": op, "ll": ll,
                     "digit": None if normal else reg, "mnem": mnem, "ops": kinds, "rm": rm,
                     "imm": any(o["t"] == "imm" for o in rops), "n": 0, "bcst": 0,
                     "k": False, "z": False, "er": False, "sae": False,
                     "texts": [t for t in (rt if rm != "m" else None,
                                           mt if rm != "r" else None) if t]}
                # disp8*N from the memory form with displacement 1
                if rm != "r" and vt:
                    m = re.search(r"\[rax \+ (0x[0-9a-f]+|\d+)\]", vt)
                    f["n"] = int(m.group(1), 0) if m else 0
                    if not m:
                        f["n"] = -1
                # decorations
                for kind in ("R", "M"):
                    if (kind == "R" and rm == "m") or (kind == "M" and rm == "r"):
                        continue
                    if text(kind, reg, "k"):
                        f["k"] = True
                    if text(kind, reg, "kz"):
                        f["z"] = True
                if rm != "r":
                    bt = text("M", reg, "b")
                    if bt:
                        po = parse_text(bt)[1]
                        for o in po:
                            if o["t"] == "mem" and o["bcst"]:
                                f["bcst"] = o["bits"] // 8
                                f["bn"] = o["bcst"]
                f["rops"] = [sig(o) for o in rops if o["t"] != "rc"]
                forms.append(f)
    return forms


def add_rounding(forms, data, chosen, ok):
    """Mark forms whose zmm / scalar variant has an embedded-rounding or SAE spelling."""
    index = {}
    for f in forms:
        if f["rm"] != "m":
            index.setdefault((f["mp"], f["pp"], f["w"], f["op"], f["digit"], f["mnem"]),
                             []).append(f)
    for key, tags in data.items():
        mp, pp, w, op, ll = split_key(key)
        for tag, text in tags.items():
            if tag[0] != "R" or not tag.endswith("b") or int(tag[1]) != chosen[key][0]:
                continue
            if (key, tag) not in ok:
                continue
            mnem, ops = parse_text(text)
            rc = [o for o in ops if o["t"] == "rc"]
            if not rc:
                continue
            reg = int(tag[3])
            digit = None if reg == 1 and False else reg
            shapes = [sig(o) for o in ops if o["t"] != "rc"]
            for f in index.get((mp, pp, w, op, None, mnem), []) + index.get(
                    (mp, pp, w, op, reg, mnem), []):
                if f["rops"] == shapes:
                    pos = [i for i, o in enumerate(ops) if o["t"] == "rc"][0]
                    if f.get("rcp", pos) != pos:
                        raise SystemExit("rounding operand position differs for %s" % f["key"])
                    f["rcp"] = pos
                    if "sae" in rc[0]["text"] and "-" not in rc[0]["text"]:
                        f["sae"] = True
                    else:
                        f["er"] = True


def att_names(forms, chosen):
    """AT&T mnemonics of the register and memory spellings (they differ for e.g. vcvtpd2psx)."""
    probes = []
    for i, f in enumerate(forms):
        reg = f["digit"] if f["digit"] is not None else 1
        for kind in "rm":
            if (kind == "r" and f["rm"] == "m") or (kind == "m" and f["rm"] == "r"):
                continue
            vv = chosen[f["key"]][0 if kind == "r" else 1]
            probes.append((i, kind, probe_hex(f["key"], "%s%d.%d" % (kind, vv, reg))))
    res = disassemble([p[2] for p in probes], intel=False)
    for (i, kind, _), r in zip(probes, res):
        forms[i]["att_" + kind] = clean(r).split("\t")[0]


def alias_bcst_counts(aliases):
    """Ask LLVM which `{1toN}` counts each suffixed alias (`vcvtpd2psx`) accepts."""
    probes, owners = [], []
    for i, (name, ops, _) in enumerate(aliases):
        for n in (1, 2, 4, 8, 16, 32):
            args = []
            for k in ops:
                if k.startswith("M"):
                    args.append("(%%rax){1to%d}" % n)
                elif k == "Ib":
                    args.append("$1")
                elif k == "VK":
                    args.append("%k1")
                else:
                    args.append("%%%smm1" % k[1].lower())
            probes.append("%s %s" % (name, ", ".join(reversed(args))))
            owners.append((i, n))
    res = assemble(probes)
    accepted = {i: set() for i in range(len(aliases))}
    for (i, n), (b, _) in zip(owners, res):
        if b is not None:
            accepted[i].add(n)
    return accepted

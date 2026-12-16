"""Stage 5: write src/aarch64/sve_table.txt.

Line formats (tab separated):
  F  mnemonic  shape  opcode-hex  requirement  field;field;...
  A  alias-mnemonic  alias-shape  base-mnemonic  base-shape  map
Fields: `c:V` constant; `l:kind:bias:pos/weight,...[:r31]` linear; `e:kind:value=bits,...`
enumerated (bits already in word position); `b:kind` 13-bit logical immediate at bits 17..5.
Requirement: boolean expression over feature names (`&`, `|`, parentheses).
"""

import json
import os
import re
import sys


def parse_req(msg):
    e = msg[len("instruction requires: "):]
    toks = re.findall(r"\(|\)|[a-z0-9\-]+", e)
    pos = 0

    def top():
        nonlocal pos
        items = []
        while pos < len(toks) and toks[pos] != ")":
            items.append(orgroup())
        return ("and", items)

    def orgroup():
        nonlocal pos
        terms = [term()]
        while pos < len(toks) and toks[pos] == "or":
            pos += 1
            terms.append(term())
        return terms[0] if len(terms) == 1 else ("or", terms)

    def term():
        nonlocal pos
        t = toks[pos]
        if t == "(":
            pos += 1
            alts, cur = [], []
            while toks[pos] != ")":
                if toks[pos] == "or":
                    alts.append(("and", cur))
                    cur = []
                    pos += 1
                    continue
                if toks[pos] == "and":
                    pos += 1
                    continue
                cur.append(term())
            alts.append(("and", cur))
            pos += 1
            return ("or", alts)
        pos += 1
        return ("atom", t)

    return top()


def show(n):
    if n[0] == "atom":
        return n[1]
    if len(n[1]) == 1:
        return show(n[1][0])
    sep = "&" if n[0] == "and" else "|"
    return "(" + sep.join(show(x) for x in n[1]) + ")"


def req_string(msg):
    if not msg or not msg.startswith("instruction requires: "):
        return "-"
    return msg[len("instruction requires: "):]


def kind_name(k):
    k = k.split("|")[0]
    return {"xsp": "x", "xzr": "x", "wsp": "w", "wzr": "w"}.get(k, k)


def field_str(fld, mnem, shape):
    r = field_str1(fld, mnem, shape)
    r = r + "^" + fld["style"] if fld.get("style") in ("h", "b") else r
    r = r + "+i" if fld.get("int_ok") else r
    return r + "+n" if fld.get("neg_ok") else r


def field_str1(fld, mnem, shape):
    if "const" in fld:
        c = fld["const"]
        return "c:%d" % c if isinstance(c, int) else "c:%r" % c
    kind = kind_name(fld["kind"])
    if fld.get("enum") is not None:
        enum = fld["enum"]
        if len(enum) > 1000:
            return "b:" + kind
        return "e:%s:%s" % (kind, ",".join("%s=%x" % (k, v) for k, v in enum.items()))
    bits = ",".join("%s/%d" % (p, w) for p, w in sorted(fld["bits"].items(), key=lambda x: int(x[0])))
    s = "l:%s:%d:%s" % (kind, fld["bias"], bits)
    if kind in ("x", "w"):
        s += ":" + {"xzr": "z", "wzr": "z", "xsp": "s", "wsp": "s", "x": "n", "w": "n"}.get(fld.get("r31", ""), "n")
    return s


def main(forms_path, alias_path, out_path, mp_path=None):
    mp = json.load(open(mp_path)) if mp_path else {}
    forms = json.load(open(forms_path))["forms"]
    aliases = json.load(open(alias_path))
    lines = []
    for f in sorted(forms, key=lambda f: (f["mnemonic"], f["shape"])):
        cols = ["F", f["mnemonic"], f["shape"], "%x" % f["opcode"], req_string(f["req"]),
                ";".join(field_str(x, f["mnemonic"], f["shape"]) for x in f["fields"])]
        info = mp.get("%s\t%s" % (f["mnemonic"], f["shape"]))
        if info:
            # movprfx: element-size mask : field indices that must differ from the destination
            cols.append("%x:%s" % (info["esz"], ",".join(map(str, info["noalias"]))))
        lines.append("\t".join(cols))
    for a in sorted(aliases, key=lambda a: (a["alias"], a["base"])):
        if a["map"] is None:
            continue
        m = ",".join("a%d" % v if t == "a" else "c%s" % v for t, v in a["map"])
        lines.append("\t".join(["A", a["alias"][0], a["alias"][1], a["base"][0], a["base"][1], m]))
    manual = os.path.join(os.path.dirname(os.path.abspath(__file__)), "manual_aliases.txt")
    lines += [l for l in open(manual).read().split("\n") if l and not l.startswith("#")]
    open(out_path, "w").write("\n".join(lines) + "\n")
    print(len(lines), "lines")


if __name__ == "__main__":
    main(*sys.argv[1:5])

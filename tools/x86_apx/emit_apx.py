"""emit_apx.py DIR OUT.rs : the promoted-legacy table (src/x86/tableapx.rs)."""
import json, sys, collections
sys.path.insert(0, ".")
from forms import *
from derive import kind_tok, SZ

E = sys.argv[1]
recs = json.load(open(E + "/apx_forms.json"))
PP = ["", "p66", "pf3", "pf2"]


def first_bits(ops):
    for k in ops:
        m = GPR_KINDS.match(k)
        if m and m.group(1) in "GERO":
            return int(m.group(2))
    return None


def tok_line(rec, h, nd, nf):
    ops = [kind_tok(k) for k in rec["ops"]]
    if nd:
        ops = ["B" + SZ[first_bits(rec["ops"])]] + ops
    t = []
    if rec["osz"]:
        t.append("o%d" % rec["osz"])
    t.append("ev0")
    if h["w"]:
        t.append("evw1")
    if PP[h["pp"]]:
        t.append(PP[h["pp"]])
    t.append("map%d" % h["map"])
    t.append("%02X" % h["op"])
    if rec["digit"] is not None:
        t.append("/%d" % rec["digit"])
    if nd:
        t.append("evb4")
    if nf:
        t.append("nf")
    if rec["amb"] == 1:
        t.append("noamb")
    elif rec["amb"] == 2:
        t.append("dflt32")
    feats = list(rec["feat"]) + ["ndd" if nd else "egpr"]
    return ",".join(ops), " ".join(t) + " @" + "+".join(feats)



# Condition-code spellings by their EVEX.scc / opcode value.
SCC = [["o"], ["no"], ["b", "c", "nae"], ["ae", "nb", "nc"], ["e", "z"], ["ne", "nz"],
       ["be", "na"], ["a", "nbe"], ["s"], ["ns"], ["t"], ["f"], ["l", "nge"], ["ge", "nl"],
       ["le", "ng"], ["g", "nle"]]
# Legacy opcode order (setcc, cmovcc, cfcmovcc): `p`/`np` instead of `t`/`f`.
CCOP = SCC[:10] + [["p", "pe"], ["np", "po"]] + SCC[12:]
# (bits, operand letter, tokens)
SIZES = [(8, "b", "ev0"), (16, "w", "o16 ev0 p66"), (32, "d", "o32 ev0"),
         (64, "q", "o64 ev0 evw1")]


def special():
    out = []
    # Conditional compare / test: the cmp and test forms without the accumulator short forms.
    # `{evex} cmp` and `{evex} test` are the same encodings with the always-true condition (scc=10)
    # and no default flags.
    for fam, mn, forms in (
        ("ccmp", "ccmp", [("E{l},G{l}", 0x38, None), ("G{l},E{l}", 0x3A, None),
                          ("E{l},I", 0x80, 7)]),
        ("ctest", "ctest", [("E{l},G{l}", 0x84, None), ("G{l},E{l}", 0x84, None),
                            ("E{l},I", 0xF6, 0)]),
        ("cmp", "cmp", [("E{l},G{l}", 0x38, None), ("G{l},E{l}", 0x3A, None),
                        ("E{l},I", 0x80, 7)]),
        ("test", "test", [("E{l},G{l}", 0x84, None), ("G{l},E{l}", 0x84, None),
                          ("E{l},I", 0xF6, 0)]),
    ):
        cond = fam.startswith("c") and fam in ("ccmp", "ctest")
        for bits, l, toks in SIZES:
            for ops, op, digit in forms:
                imms = [""]
                if ops.endswith(",I"):
                    if bits == 8:
                        imms = ["Ibl"]
                    elif fam in ("ccmp", "cmp"):
                        imms = ["Ibs", "Iz"]
                    else:
                        imms = ["Iz"]
                for imm in imms:
                    o = op
                    if bits != 8:
                        o = op + 1
                    if imm == "Iz" and fam in ("ccmp", "cmp"):
                        o = 0x81
                    if imm == "Ibs":
                        o = 0x83
                    opstr = ops.format(l=l).replace(",I", "," + imm) if imm else ops.format(l=l)
                    tail = "%s map4 %02X" % (toks, o)
                    if digit is not None:
                        tail += " /%d" % digit
                    if cond:
                        for scc, names in enumerate(SCC):
                            out.append("%s %s : %s scc=%d dfv always @ccmp" % (
                                "/".join(fam + n for n in names), opstr, tail, scc))
                    else:
                        extra = " noacc" if imm in ("Ibl", "Iz") or fam == "test" and imm else ""
                        out.append("%s %s : %s scc=10 evonly%s @ccmp" % (fam, opstr, tail, extra))
    # Conditional-fault cmov.
    for cc, names in enumerate(CCOP):
        nm = "/".join("cfcmov" + n for n in names)
        for bits, l, toks in SIZES[1:]:
            out.append("%s G%s,M : %s map4 %02X nfq always @cf" % (nm, l, toks, 0x40 + cc))
            out.append("%s E%s,G%s : %s map4 %02X nfset nfq always @cf" % (nm, l, l, toks, 0x40 + cc))
            out.append("%s B%s,G%s,E%s : %s map4 %02X nfset nfq evb4 always @cf" % (
                nm, l, l, l, toks, 0x40 + cc))
        if cc not in (10, 11):
            pass
    # Zero-upper setcc and imul.
    for cc, names in enumerate(CCOP):
        out.append("%s Eb : ev0 pf2 map4 %02X /0 evb4 always @zu" % (
            "/".join("setzu" + n for n in names), 0x40 + cc))
    for bits, l, toks in SIZES[1:]:
        for imm, op in (("Ibs", 0x6B), ("Iz", 0x69)):
            out.append("imulzu G%s,E%s,%s : %s map4 %02X evb4 always @zu" % (l, l, imm, toks, op))
    # PUSH2 / POP2 and the PPX hint forms.
    for name, op, digit in (("push2", 0xFF, 6), ("pop2", 0x8F, 0)):
        out.append("%s Bq,Rq : o32 ev0 map4 %02X /%d evb4 always @push2pop2" % (name, op, digit))
        out.append("%sp Bq,Rq : o32 ev0 evw1 map4 %02X /%d evb4 always @push2pop2+ppx" % (
            name, op, digit))
    # Promoted forms of instructions that have no legacy form in the main APX derivation.
    for name, pp, op, sz in (
        ("invept", "pf3", "F0", "Gq,M"), ("invvpid", "pf3", "F1", "Gq,M"),
        ("movdir64b", "p66", "F8", "Gq,M"), ("enqcmd", "pf2", "F8", "Gq,M"),
        ("enqcmds", "pf3", "F8", "Gq,M"),
    ):
        feat = {"invept": "", "invvpid": "", "movdir64b": "movdir64b+", "enqcmd": "enqcmd+",
                "enqcmds": "enqcmd+"}[name]
        out.append("%s %s : ev0 %s map4 %s @%segpr" % (name, sz, pp, op, feat))
        if name.startswith(("movdir64b", "enqcmd")):
            out.append("%s Gd,M : ev0 %s map4 %s @%segpr" % (name, pp, op, feat))
    for name, pp, op, feat in (("movdiri", "", "F9", "movdiri"), ("aadd", "", "FC", "raoint"),
                               ("aand", "p66", "FC", "raoint"), ("aor", "pf2", "FC", "raoint"),
                               ("axor", "pf3", "FC", "raoint")):
        for l, w, extra in (("d", "o32", ""), ("q", "o64", " evw1")):
            out.append("%s M,G%s : %s ev0 %s%s map4 %s @%s+egpr" % (
                name, l, w, pp, extra, op, feat))
    for name, pp, op in (("wrssd", "", "66"), ("wrssq", "", "66"), ("wrussd", "p66", "65"),
                         ("wrussq", "p66", "65")):
        l = name[-1]
        w, extra = ("o32", "") if l == "d" else ("o64", " evw1")
        out.append("%s M,G%s : %s ev0 %s%s map4 %s @shstk+egpr" % (name, l, w, pp, extra, op))
    out.append("wrss M,Gq : o64 ev0 evw1 map4 66 attonly @shstk+egpr")
    out.append("pushp Oq : o64 w rex2 50 +r @ppx")
    out.append("popp Oq : o64 w rex2 58 +r @ppx")
    out.append("jmpabs Iq : o64 rex2 A1 @jmpabs")
    return out

groups = collections.OrderedDict()
for rec in recs:
    for nd in (False, True):
        key = "nd" if nd else "evex"
        if key not in rec:
            continue
        nf = (("ndnf" if nd else "nf") in rec)
        ops, tail = tok_line(rec, rec[key], nd, nf)
        groups.setdefault((ops, tail), []).append(rec["mnem"])
lines = []
# LLVM has no 8-bit implicit-count NDD shift (`shl %bl,%dl` would be ambiguous with `%cl`).
SHIFTS = {"rol", "ror", "rcl", "rcr", "sal", "shl", "sar", "shr"}
for (ops, tail), names in groups.items():
    if ops == "Bb,Eb" and any(n in SHIFTS for n in names):
        # Only a memory source: `shl %bl,%dl` would be ambiguous with `shl %cl,%dl`.
        ops = "Bb,M8"
    if "setb" in names:
        names = names + ["setbb"]  # LLVM also spells these with a `b` suffix
    if "setae" in names:
        names = names + ["setnbb"]
    if all(n.startswith("set") for n in names):
        # LLVM compresses the displacement of promoted setcc by 16 (quirk of its tables).
        tail = tail.replace(" @", " n=16 @")
    lines.append("%s %s : %s" % ("/".join(sorted(set(names))), ops, tail))
lines += special()
# The suffixed crc32 spellings are separate legacy mnemonics.
CRC = {"Gd,Eb": "crc32b", "Gq,Eb": "crc32b", "Gd,Ew": "crc32w", "Gd,Ed": "crc32l", "Gq,Eq": "crc32q"}
for l in list(lines):
    if l.startswith("crc32 "):
        ops = l.split()[1]
        lines.append(CRC[ops] + l[len("crc32"):])
lines.sort()
with open(sys.argv[2], "w") as fh:
    fh.write("//! Generated by tools/x86_apx (derive.py, emit_apx.py): EVEX-promoted legacy forms\n")
    fh.write("//! (APX map 4: `{evex}` promotion, NDD three-operand forms, `{nf}`).\n\n")
    fh.write("pub const APX: &str = r#\"\n")
    fh.write("\n".join(lines) + "\n\"#;\n")
print(len(lines), "lines")

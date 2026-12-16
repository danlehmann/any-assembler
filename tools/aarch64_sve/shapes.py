"""Normalise printed SVE/SME instructions into (mnemonic, shape, operands).

The shape is the operand text with every variable number replaced by a placeholder, lists of
registers folded into one atom, and pattern/prefetch names turned into numbers.  The operands are
the placeholder values in order.  The Rust side (src/aarch64/sve.rs) tokenises user input into the
same shapes, so a table keyed by (mnemonic, shape) finds the encoding.
"""

import re

PATTERNS = {"pow2": 0, **{"vl%d" % i: i for i in range(1, 9)}, "vl16": 9, "vl32": 10, "vl64": 11,
            "vl128": 12, "vl256": 13, "mul4": 29, "mul3": 30, "all": 31}
PRFOPS = {}
for _t, _a in ((0, "pld"), (8, "pst")):
    for _l in (1, 2, 3):
        for _k, _s in enumerate(("keep", "strm")):
            PRFOPS["%sl%d%s" % (_a, _l, _s)] = _t + (_l - 1) * 2 + _k

TOKEN = re.compile(
    r"""\s*(?:
      (?P<float>[-+]?\d+\.\d+(?:e[-+]\d+)?)
     |(?P<num>[-+]?(?:0x[0-9a-fA-F]+|\d+))
     |(?P<id>[A-Za-z_][A-Za-z0-9_]*(?:\.[A-Za-z0-9]+)?)
     |(?P<p>[#{}\[\],/:!-])
    )""",
    re.X,
)

REG = re.compile(r"^(zad|zah|zav|za|zt|pn|z|p|x|w|b|h|s|d|q|v)(\d*)([hv]?)$")


def tokens(text):
    pos = 0
    out = []
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if not m:
            raise ValueError("cannot tokenise %r at %d" % (text, pos))
        pos = m.end()
        for kind in ("float", "num", "id", "p"):
            if m.group(kind) is not None:
                out.append((kind, m.group(kind)))
                break
    return out


def parse(text):
    """Returns (mnemonic, shape, values) where values is a list of (kind, value)."""
    text = text.split("//")[0].strip()
    parts = text.split(None, 1)
    mnem = parts[0]
    rest = parts[1] if len(parts) > 1 else ""
    toks = tokens(rest)
    shape = []
    values = []
    i = 0

    def ph(kind, value, glue=""):
        shape.append("<%s>" % kind)
        values.append((kind, value))

    while i < len(toks):
        k, t = toks[i]
        if k == "p" and t == "#":
            i += 1
            continue  # '#' is implied by the placeholder
        if k == "p" and t == "{":
            j = i + 1
            regs = []
            while toks[j] != ("p", "}"):
                regs.append(toks[j])
                j += 1
            # forms: id (, id)*  or  id - id
            ids = [r for r in regs if r[0] == "id"]
            if ids and re.match(r"za\d+[hv]\.", ids[0][1]) and len(regs) > 1 and regs[1] == ("p", "["):
                # A ZA tile slice in braces: the braces are literal, the slice is parsed below.
                shape.append("{")
                i += 1
                continue
            if len(ids) == 1 and ids[0][1] == "za":
                shape.append("{za}")
                i = j + 1
                continue
            if ids and ids[0][1].startswith("za") and not any(r == ("p", "-") for r in regs):
                # A set of ZA tiles (`zero { za0.d, za4.d }`): a bit mask of tile numbers.
                mask = 0
                suf = ids[0][1].partition(".")[2]
                for r in ids:
                    nm, _, sf = r[1].partition(".")
                    assert sf == suf
                    mask |= 1 << int(nm[2:])
                shape.append("{<tiles>.%s}" % suf)
                values.append(("tiles", mask))
                i = j + 1
                continue
            suffixes = set()
            nums = []
            for r in ids:
                name, _, suf = r[1].partition(".")
                m = REG.match(name)
                if not m:
                    # e.g. { za0.d, za1.d } handled below
                    raise ValueError("bad list element %r in %r" % (r, text))
                suffixes.add((m.group(1), suf, m.group(3)))
                nums.append(int(m.group(2)) if m.group(2) else None)
            if len(suffixes) != 1:
                raise ValueError("mixed list %r" % text)
            base, suf, hv = suffixes.pop()
            rng = any(r == ("p", "-") for r in regs)
            if rng:
                first, last = nums
                n = (last - first) % 32 + 1
                stride = 1
            elif len(nums) == 1:
                n, stride = 1, 1
            else:
                stride = (nums[1] - nums[0]) % 32
                n = len(nums)
                for a in range(n):
                    assert nums[a] == (nums[0] + stride * a) % 32, text
            shape.append("{%s%s<L%d,%d>%s}" % (base, hv, n, stride, ("." + suf) if suf else ""))
            values.append(("list", nums[0]))
            i = j + 1
            continue
        if k == "id":
            name, dot, suf = t.partition(".")
            low = name.lower()
            if low in ("sp", "wsp"):
                shape.append("<%s>%s" % ("x" if low == "sp" else "w", dot + suf))
                values.append(("xsp" if low == "sp" else "wsp", 31))
            elif low in ("xzr", "wzr"):
                kind = "x" if low == "xzr" else "w"
                shape.append("<%s>%s" % (kind, dot + suf))
                values.append((kind + "zr", 31))
            elif name in PATTERNS:
                shape.append("<pat>")
                values.append(("pat", PATTERNS[name]))
            elif name in PRFOPS:
                shape.append("<prfop>")
                values.append(("prfop", PRFOPS[name]))
            else:
                m = REG.match(name)
                if m and m.group(2) and name != "zt0" and not (m.group(1) in ("b", "h", "s", "d", "q", "x", "w") and m.group(3)):
                    base, num, hv = m.group(1), int(m.group(2)), m.group(3)
                    shape.append("<%s%s>%s" % (base, hv, dot + suf))
                    values.append((base + hv, num))
                elif m and not m.group(2) and m.group(1) in ("za",):
                    shape.append("za" + dot + suf)  # ZA array
                else:
                    shape.append(t)
            i += 1
            continue
        if k == "num":
            # bare number inside [] or after '#'
            hashed = i > 0 and toks[i - 1] == ("p", "#")
            if i + 2 < len(toks) and toks[i + 1] == ("p", ":") and toks[i + 2][0] == "num":
                lo, hi = int(t, 0), int(toks[i + 2][1], 0)
                shape.append("<range+%d>" % (hi - lo))
                values.append(("range", lo))
                i += 3
                continue
            shape.append("<imm>")
            values.append(("imm", int(t, 0)))
            i += 1
            continue
        if k == "float":
            shape.append("<fp>")
            values.append(("fp", float(t)))
            i += 1
            continue
        shape.append(t)
        i += 1
    # The first immediate of the counting/predicate-pattern instructions is a pattern, and of
    # prefetches a prefetch operation (named when the value has a name, a number otherwise).
    def retag(old_kinds, new):
        for idx, (k, v) in enumerate(values):
            if k in old_kinds:
                values[idx] = (new, v)
                pos = [n for n, t in enumerate(shape) if t in ("<imm>", "<pat>", "<prfop>")]
                shape[pos[0]] = "<%s>" % new
                return

    if re.match(r"^(ptrues?|cnt[bhwd]|(sq|uq)?(inc|dec)[bhwd])$", mnem):
        retag(("imm", "pat"), "pat")
    elif mnem.startswith("prf") or mnem == "prfm":
        retag(("imm", "prfop"), "prfop")
    s = " ".join(shape)
    s = re.sub(r"(?<!,)\s+\[", "[", s)
    s = re.sub(r"\s+([,\]\}!/:])", r"\1", s)
    s = re.sub(r"([\[{])\s+", r"\1", s)
    s = re.sub(r"/\s+", "/", s)
    return mnem, s, values


def render(shape, values, hash_="#", fp_int=None):
    """The inverse of parse(): assembler text for `shape` with operand `values` (list of (kind,
    value); the kinds only matter for registers that print as names at 31).  `hash_` is the prefix
    of immediates ("#" or ""), or a list with one prefix per operand."""
    idx = [0]

    def take():
        k, v = values[idx[0]]
        idx[0] += 1
        return k, v

    def pre():
        i = idx[0] - 1
        return hash_[i] if isinstance(hash_, list) else hash_

    def sub(m):
        tag = m.group(0)
        if tag.startswith("{") and "<L" in tag:
            _, v = take()
            mm = re.match(r"\{(\w+?)(?:([hv]))?<L(\d+),(\d+)>(\.\w+)?\}", tag)
            base, hv, n, stride, suf = mm.groups()
            regs = ["%s%d%s%s" % (base, (v + i * int(stride)) % 32, hv or "", suf or "") for i in range(int(n))]
            return "{" + ", ".join(regs) + "}"
        if tag.startswith("{<tiles>"):
            _, v = take()
            suf = tag[len("{<tiles>"):-1]
            return "{" + ", ".join("za%d%s" % (i, suf) for i in range(8) if v >> i & 1) + "}"
        if tag.startswith("<range+"):
            _, v = take()
            return "%s%d:%d" % (pre(), v, v + int(tag[7:-1]))
        kind = tag[1:-1]
        k, v = take()
        if kind in ("zah", "zav"):
            return "za%d%s" % (v, kind[2])
        if kind in ("z", "p", "pn", "za", "v", "b", "h", "s", "d", "q"):
            return "%s%d" % (kind, v)
        if kind in ("x", "w"):
            if k == "xsp":
                return "sp"
            if k == "wsp":
                return "wsp"
            if k.endswith("zr"):
                return "%szr" % kind
            return "%s%d" % (kind, v)
        if kind in ("imm", "pat", "prfop"):
            return "%s%d" % (pre(), v)
        if kind == "fp":
            if fp_int is not None and idx[0] - 1 == fp_int:
                return "%s%d" % (pre(), v)
            return "%s%.8f" % (pre(), v)
        raise ValueError(tag)

    return re.sub(r"\{<tiles>[^}]*\}|\{\w+(?:[hv])?<L\d+,\d+>(?:\.\w+)?\}|<range\+\d+>|<\w+>", sub, shape)

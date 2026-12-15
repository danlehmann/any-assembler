"""Stage 4: write the table lines.

A line is `mnemonic opcode required operand...` with
`operand = segments/lo/hi/step/kind[/bias[/default]]`, where segments are
comma-joined `shift.width.out` (LSB-based bit positions in the word), `lo`/`hi`
the accepted range, `step` the required multiple and `kind` n (plain),
d (displacement) or b (base register); a `c` after the kind and the default
are added by annotate.py.
"""

import re

import probe

# Operands whose accepted range differs from what probing at the extremes
# suggests: (mnemonic, operand index) -> (lo, hi).
OVERRIDES = {
    ("lis", 1): (-65536, 65535),
    ("addis", 2): (-65536, 65535),
    # LLVM rejects negative values of the TE operand of dquai/dquaiq.
    ("dquai", 0): (0, 15),
    ("dquai.", 0): (0, 15),
    ("dquaiq", 0): (0, 15),
    ("dquaiq.", 0): (0, 15),
}
# Instructions whose registers must be even (register pairs and the like).
PAIR_RE = re.compile(r"^(lq|stq|lqarx|stqcx\.|lwat|ldat|stwat|stdat|lxvp|stxvp|xvf64ger|dmxv|d[a-z]*q\.?$)")
PAIR_START_RE = re.compile(r"^(lq|stq|lqarx|stqcx|lwat|ldat|stwat|stdat)")


def operand_line(e, oi, warnings, narrow=True):
    segs, signed, bits = e["ops"][oi]
    lo, hi, step = probe.natural_range(segs, signed, bits)
    accepted = e["accepted"][oi]
    name = e["name"]
    # Even-register operands show up as accepted values 0, 2, 4...
    if (
        step == 1
        and 5 <= bits <= 6
        and lo in accepted
        and lo + 1 not in accepted
        and (oi == 0 or not PAIR_START_RE.match(name))
        and PAIR_RE.match(name)
    ):
        step = 2
    wide_lo = lo - step in accepted
    wide_hi = hi + step in accepted
    inside = [v for v in accepted if lo <= v <= hi]
    if not inside:
        warnings.append((name, oi, "no accepted value"))
        return None
    lo2, hi2 = min(inside), max(inside)
    if step == 2 and hi2 % 2:
        hi2 -= 1
    if lo not in accepted:
        warnings.append((name, oi, "lowest value rejected"))
        lo2 = lo
    if hi2 < hi or lo2 > lo:
        warnings.append((name, oi, "narrower than the field: %d..%d vs %d..%d" % (lo2, hi2, lo, hi)))
    if narrow:
        lo, hi = lo2, hi2
    if wide_lo:
        lo -= step
    if wide_hi:
        hi += step
    if 2**40 in accepted:
        hi = 2**63 - 1
    if -(2**40) in accepted:
        lo = -(2**63)
    if (name, oi) in OVERRIDES:
        lo, hi = OVERRIDES[(name, oi)]
    seg_text = ",".join("%d.%d.%d" % tuple(s) for s in segs)
    return "%s/%d/%d/%d/%s" % (seg_text, lo, hi, step, e["kinds"][oi])


def emit(entries, width):
    lines, warnings = [], []
    digits = width // 4
    for e in entries:
        ops = []
        for oi in range(len(e["ops"])):
            text = operand_line(e, oi, warnings, narrow=width == 32)
            if text is None:
                break
            ops.append(text)
        else:
            required, i = 0, 0
            while i < e["required_len"]:
                i += 2 if e["kinds"][i] == "d" else 1
                required += 1
            lines.append(" ".join(["%s %0*x %d" % (e["name"], digits, e["opcode"], required)] + ops))
    return lines, warnings

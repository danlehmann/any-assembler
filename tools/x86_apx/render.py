"""Intel and AT&T renderers for legacy GPR forms with explicit register numbers."""
import re
from forms import GPR_KINDS, MEMKW, imm_text

N64 = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"] + ["r%d" % i for i in range(8, 32)]
N32 = ["eax", "ecx", "edx", "ebx", "esp", "ebp", "esi", "edi"] + ["r%dd" % i for i in range(8, 32)]
N16 = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"] + ["r%dw" % i for i in range(8, 32)]
N8 = ["al", "cl", "dl", "bl", "spl", "bpl", "sil", "dil"] + ["r%db" % i for i in range(8, 32)]
NAMES = {64: N64, 32: N32, 16: N16, 8: N8}
SUFFIX = {8: "b", 16: "w", 32: "l", 64: "q"}


def reg(bits, n, att):
    r = NAMES[bits][n]
    return "%" + r if att else r


def mem(bits, base, idx, scale, disp, att):
    if att:
        inner = "%" + N64[base]
        if idx is not None:
            inner += ",%" + N64[idx] + ",%d" % scale
        return "%s(%s)" % (disp if disp else "", inner)
    a = N64[base]
    if idx is not None:
        a += " + %s*%d" % (N64[idx], scale)
    if disp:
        a += " + %d" % disp
    kw = ("%s ptr " % MEMKW[bits]) if bits in MEMKW else ""
    return "%s[%s]" % (kw, a)


def render(f, att, regs, memspec, use_mem, nd_bits=None, nd_reg=2):
    """Operand texts of form f in source order (AT&T: reversed).  regs: register numbers for
    successive GPR slots; memspec: (base, idx, scale, disp) for E/M operands when use_mem."""
    base, idx, scale, disp = memspec
    out_ops = []
    slot = 0
    has_gpr = False
    memsize = None
    if nd_bits:
        out_ops.append(reg(nd_bits, nd_reg, att))
        has_gpr = True
    for k in f["ops"]:
        m = GPR_KINDS.match(k)
        if m:
            t, b = m.group(1), int(m.group(2))
            if t == "A":
                out_ops.append(reg(b, 0, att))
                has_gpr = True
            elif t == "M" or (t == "E" and use_mem):
                out_ops.append(mem(b, base, idx, scale, disp, att))
                memsize = b
            else:
                out_ops.append(reg(b, regs[slot % len(regs)], att))
                slot += 1
                has_gpr = True
        elif k == "Cl":
            out_ops.append("%cl" if att else "cl")
            has_gpr = True
        elif k == "Dx":
            out_ops.append("%dx" if att else "dx")
        elif k == "One":
            out_ops.append("$1" if att else "1")
        else:
            t = imm_text(k, False)
            out_ops.append(("$" + t) if att else t)
    mn = f["mnem"]
    if att:
        out_ops.reverse()
        if memsize and not has_gpr:
            mn += SUFFIX.get(memsize, "")
    return mn, out_ops


def line(prefix, mn, ops):
    return "%s%s %s" % (prefix, mn, ", ".join(ops) if ops else "")

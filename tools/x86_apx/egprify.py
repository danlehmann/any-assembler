"""egprify.py IN OUT [SEED] [KEEP]: rewrite sweep lines so general registers become r16-r31.

Variants per line (a random KEEP fraction of each is written): registers inside a memory
operand only, general-register operands only, and both.  Used to put extended registers
into every position of the old VEX/EVEX corpora.
"""
import random
import re
import sys

R64 = {"rax": 16, "rbx": 17, "rcx": 18, "rdx": 19, "rsi": 20, "rdi": 21, "rbp": 22, "r8": 24,
       "r9": 25, "r10": 26, "r11": 27, "r12": 28, "r13": 29, "r14": 30, "r15": 31}
R32 = {"eax": 16, "ebx": 17, "ecx": 18, "edx": 19, "esi": 20, "edi": 21, "ebp": 22, "r8d": 24,
       "r9d": 25, "r10d": 26, "r11d": 27, "r12d": 28, "r13d": 29, "r14d": 30, "r15d": 31}
R16 = {"ax": 16, "bx": 17, "cx": 18, "dx": 19, "si": 20, "di": 21, "bp": 22}
R8 = {"al": 16, "bl": 17, "cl": 18, "dl": 19, "sil": 20, "dil": 21}
MEMRE = re.compile(r"\([^)]*\)|\[[^\]]*\]")
REGRE = re.compile(r"(%?)\b(r(?:ax|bx|cx|dx|si|di|bp|8|9|1[0-5])|e(?:ax|bx|cx|dx|si|di|bp)|"
                   r"r(?:8|9|1[0-5])d|ax|bx|cx|dx|si|di|bp|al|bl|cl|dl|sil|dil)\b")


def sub_regs(text, only64=False):
    def f(m):
        pre, name = m.group(1), m.group(2)
        for table, suffix in ((R64, ""), (R32, "d"), (R16, "w"), (R8, "b")):
            if only64 and table is not R64:
                continue
            if name in table:
                return "%sr%d%s" % (pre, table[name], suffix)
        return m.group(0)
    return REGRE.sub(f, text)


def variants(line):
    ms = list(MEMRE.finditer(line))
    outs = []
    # registers in memory operands only
    if ms:
        out, last = [], 0
        for m in ms:
            out.append(line[last:m.start()])
            out.append(sub_regs(m.group(0), only64=True))
            last = m.end()
        out.append(line[last:])
        outs.append("".join(out))
    # operand registers only
    out, last = [], 0
    for m in ms:
        out.append(sub_regs(line[last:m.start()]))
        out.append(m.group(0))
        last = m.end()
    out.append(sub_regs(line[last:]))
    outs.append("".join(out))
    # both
    outs.append(sub_regs(line))
    return outs


def main():
    src, dst = sys.argv[1], sys.argv[2]
    rnd = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    keep = float(sys.argv[4]) if len(sys.argv) > 4 else 1.0
    seen = set()
    with open(dst, "w") as out:
        for line in open(src):
            line = line.rstrip("\n").replace("\t", " ")
            if not line.strip():
                continue
            for v in variants(line):
                if v != line and v not in seen and rnd.random() < keep:
                    seen.add(v)
                    out.write(v + "\n")


main()

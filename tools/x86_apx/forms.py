"""Legacy form dump reader and Intel-syntax sample renderer for the APX generator.

`forms.txt` comes from `APX_DUMP=forms.txt cargo test --lib dump_forms -- --ignored`
(one expanded table form per line: mnem|ops|osz|w|pp|p66|opcode|digit|modrm|plus_r|vexflag|feat|imm).
"""
import re

REG = {
    8: ["bl", "sil", "dl", "cl"],
    16: ["bx", "si", "dx", "cx"],
    32: ["ebx", "esi", "edx", "ecx"],
    64: ["rbx", "rsi", "rdx", "rcx"],
}
ACC = {8: "al", 16: "ax", 32: "eax", 64: "rax"}
MEMKW = {8: "byte", 16: "word", 32: "dword", 64: "qword", 80: "tbyte", 128: "xmmword"}


def load(path):
    out = []
    for ln in open(path):
        f = ln.rstrip("\n").split("|")
        out.append({
            "mnem": f[0], "ops": [o for o in f[1].split(",") if o], "osz": int(f[2]),
            "w": int(f[3]), "pp": int(f[4]), "p66": int(f[5]), "opcode": f[6],
            "digit": None if f[7] == "-" else int(f[7]), "modrm": int(f[8]), "plus_r": int(f[9]),
            "vexflag": int(f[10]), "feat": int(f[11]), "imm": None if f[12] == "-" else f[12],
            "amb": int(f[13]),
        })
    return out


GPR_KINDS = re.compile(r"^(G|E|R|O|A|M|B)(\d+)$")
OK_FIXED = {"Cl", "Dx", "One", "Ib", "Ibl"}


def kind_ok(k):
    if GPR_KINDS.match(k) or k in OK_FIXED:
        return True
    return bool(re.match(r"^(Ibs|Iz|Iv)\d+$", k)) or k in ("Iw", "Id", "Is", "Iq")


def renderable(f):
    return f["vexflag"] == 0 and all(kind_ok(k) for k in f["ops"])


def imm_text(k, big):
    if k in ("Ib", "Ibl"):
        return "5"
    if k.startswith("Ibs"):
        return "5"
    if k == "Iw":
        return "0x1234"
    if k in ("Id", "Is"):
        return "0x12345"
    if k == "Iq":
        return "0x123456789a"
    if k.startswith("Iz"):
        return "0x1234" if k == "Iz16" else "0x12345"
    if k.startswith("Iv"):
        return {"Iv16": "0x1234", "Iv32": "0x12345678", "Iv64": "0x123456789a"}[k]
    raise KeyError(k)


def render(f, mem, big=False, nd_bits=None):
    """Intel operand texts for form f (mem: E operands as memory).  nd_bits: prepend a
    NDD destination register of that size.  Returns (mnem, [operand texts])."""
    ops = []
    slot = 0
    if nd_bits:
        ops.append(REG[nd_bits][2])
    for k in f["ops"]:
        m = GPR_KINDS.match(k)
        if m:
            t, b = m.group(1), int(m.group(2))
            if t == "A":
                ops.append(ACC[b])
            elif t == "M":
                ops.append("%s ptr [rdi]" % MEMKW.get(b, "dword") if b else "[rdi]")
            elif t == "E" and mem:
                ops.append("%s ptr [rdi]" % MEMKW[b])
            else:
                ops.append(REG[b][slot % 2])
                slot += 1
        elif k == "Cl":
            ops.append("cl")
        elif k == "Dx":
            ops.append("dx")
        elif k == "One":
            ops.append("1")
        else:
            ops.append(imm_text(k, big))
    return f["mnem"], ops

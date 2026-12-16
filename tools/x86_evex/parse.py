"""Parsing of LLVM Intel-syntax disassembly into operand descriptions."""
import re

MEM_BITS = {"byte": 8, "word": 16, "dword": 32, "qword": 64, "xmmword": 128, "ymmword": 256,
            "zmmword": 512, "tbyte": 80, "fword": 48}


def split_ops(s):
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "[{":
            depth += 1
        if ch in "]}":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def parse_text(text):
    """-> (mnemonic, [operand dict]) with operand kinds reg/mem/imm/rc."""
    text = text.split("#")[0].strip()
    if "\t" in text:
        mnem, rest = text.split("\t", 1)
    else:
        mnem, rest = text, ""
    ops = []
    for tok in split_ops(rest):
        deco = re.findall(r"\{[^}]*\}", tok)
        base = re.sub(r"\{[^}]*\}", "", tok).strip()
        if tok.startswith("{"):
            ops.append({"t": "rc", "text": tok})
            continue
        m = re.match(r"^(xmm|ymm|zmm|tmm)(\d+)$", base)
        if m:
            ops.append({"t": "vec", "cls": m.group(1)[0], "n": int(m.group(2)), "deco": deco})
            continue
        m = re.match(r"^k(\d)$", base)
        if m:
            ops.append({"t": "k", "n": int(m.group(1)), "deco": deco})
            continue
        m = re.match(r"^(\w+) ptr \[(.*)\]$", base)
        if m:
            bc = [d for d in deco if d.startswith("{1to")]
            ops.append({"t": "mem", "bits": MEM_BITS[m.group(1)], "addr": m.group(2),
                        "bcst": int(bc[0][4:-1]) if bc else 0, "deco": deco})
            continue
        if re.match(r"^(0x[0-9a-f]+|-?\d+)$", base):
            ops.append({"t": "imm", "v": base})
            continue
        m = re.match(r"^([er]?(?:[abcd]x|[sd]i|[sb]p)|r\d+[dwb]?|[abcd][lh])$", base)
        if m:
            bits = 64 if base.startswith("r") else 32 if base.startswith("e") else 16
            n = {"ax": 0, "cx": 1, "dx": 2, "bx": 3}.get(base[-2:], -1)
            ops.append({"t": "gpr", "bits": bits, "n": n, "name": base, "deco": deco})
            continue
        ops.append({"t": "other", "text": tok})
    return mnem, ops

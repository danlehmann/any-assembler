"""Differential comparison of LLVM and this assembler on a list of assembly lines.

compare(lines, mattr, ext) assembles every line with llc (`mattr`, e.g. `+sve,+sme`) and with the
`aarch64_batch` example (`ext`, e.g. `sve,sme`) and returns the lines on which they differ:
(line, llvm, mine) with llvm/mine being a hex word, "ERR" (rejected) or the error message.
"""

import os
import subprocess
import tempfile

import llvm

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


def mine(lines, ext):
    d = tempfile.mkdtemp()
    try:
        path = d + "/lines.txt"
        open(path, "w").write("\n".join(lines) + "\n")
        exe = os.path.join(os.environ.get("CARGO_TARGET_DIR", os.path.join(ROOT, "target")), "debug/examples/aarch64_batch")
        out = subprocess.run([exe, path, ext], capture_output=True, text=True).stdout.split("\n")[:-1]
        assert len(out) == len(lines), (len(out), len(lines))
        return out
    finally:
        import shutil
        shutil.rmtree(d, ignore_errors=True)


def llc(lines, mattr, chunk=20000):
    out = []
    for i in range(0, len(lines), chunk):
        out += llvm.assemble(lines[i:i + chunk], mattr)
    return [None if w is None else "%08x" % int.from_bytes(w.to_bytes(4, "little"), "little") for w in out]


def le_hex(w):
    return w.to_bytes(4, "little").hex()


def compare(lines, mattr=llvm.ALL, ext=None):
    if ext is None:
        ext = ",".join(f.lstrip("+") for f in mattr.split(","))
    words = []
    for i in range(0, len(lines), 20000):
        words += llvm.assemble(lines[i:i + 20000], mattr)
    ours = mine(lines, ext)
    diffs = []
    for l, w, m in zip(lines, words, ours):
        ref = None if w is None else le_hex(w)
        if ref is None:
            if not m.startswith("ERR"):
                diffs.append((l, "ERR", m))
        elif m != ref:
            diffs.append((l, ref, m))
    return diffs

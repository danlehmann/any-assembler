"""Thin wrappers around llc and llvm-objdump used by the table generator.

The LLVM binaries are found through `LLVM_BIN` (a directory holding `llc`,
`llvm-objdump` and `llvm-objcopy`) and, for shared-library builds such as the
one shipped with rustup, `LLVM_LIB` (added to LD_LIBRARY_PATH).  Without them
the toolchain of the active rustup default is used.
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile


def _find_bin():
    if os.environ.get("LLVM_BIN"):
        return os.environ["LLVM_BIN"], os.environ.get("LLVM_LIB")
    sysroot = subprocess.run(
        ["rustc", "--print", "sysroot"], capture_output=True, text=True
    ).stdout.strip()
    return (
        os.path.join(sysroot, "lib/rustlib/x86_64-unknown-linux-gnu/bin"),
        os.path.join(sysroot, "lib"),
    )


BIN, LIB = _find_bin()
ENV = dict(os.environ)
if LIB:
    ENV["LD_LIBRARY_PATH"] = LIB

# (triple, cpu) of the three variants the assembler supports.
VARIANTS = {
    "ppc": ("powerpc-unknown-linux-gnu", "ppc"),
    "ppc64": ("powerpc64-unknown-linux-gnu", "pwr8"),
    "ppc64le": ("powerpc64le-unknown-linux-gnu", "pwr10"),
}


def _module(lines, triple):
    out = 'target triple = "%s"\n' % triple
    for line in lines:
        escaped = "".join(
            c if 0x20 <= ord(c) < 0x7F and c not in '"\\' else "\\%02X" % ord(c)
            for c in line
        )
        out += 'module asm "%s"\n' % escaped
    return out


def _run(args, **kw):
    return subprocess.run(
        [os.path.join(BIN, args[0])] + args[1:], env=ENV, capture_output=True, text=True, **kw
    )


def assemble_bytes(lines, triple, cpu):
    """Assemble `lines` (all must be valid); returns the .text bytes."""
    d = tempfile.mkdtemp()
    try:
        open(d + "/t.ll", "w").write(_module(lines, triple))
        r = _run(["llc", "-filetype=obj", "-mtriple=" + triple, "-mcpu=" + cpu, "-o", d + "/t.o", d + "/t.ll"])
        if r.returncode:
            raise RuntimeError(r.stderr[:800])
        _run(["llvm-objcopy", "-O", "binary", "-j", ".text", d + "/t.o", d + "/t.bin"])
        return open(d + "/t.bin", "rb").read()
    finally:
        shutil.rmtree(d, ignore_errors=True)


def assemble(lines, triple="powerpc-unknown-linux-gnu", cpu="ppc"):
    """Assemble each line separately accepted or not: returns, per line, the
    32-bit word it assembles to or None when LLVM rejects it (prefixed
    instructions give their first word)."""
    d = tempfile.mkdtemp()
    try:
        open(d + "/t.ll", "w").write(_module(lines, triple))
        r = _run(["llc", "-filetype=obj", "-mtriple=" + triple, "-mcpu=" + cpu, "-o", d + "/t.o", d + "/t.ll"])
        failed = {int(x) - 1 for x in re.findall(r"<inline asm>:(\d+):\d+: error", r.stderr)}
        if r.returncode and not failed:
            raise RuntimeError(r.stderr[:800])
        good = [l for i, l in enumerate(lines) if i not in failed]
        data = assemble_bytes(good, triple, cpu) if good else b""
        order = "little" if triple.startswith("powerpc64le") else "big"
        words = iter(int.from_bytes(data[i:i + 4], order) for i in range(0, len(data), 4))
        return [None if i in failed else next(words) for i in range(len(lines))]
    finally:
        shutil.rmtree(d, ignore_errors=True)


def disassemble(words, triple="powerpc64le-unknown-linux-gnu", cpu="future"):
    """Disassemble 32-bit words; returns one text (or None if invalid) each."""
    d = tempfile.mkdtemp()
    try:
        mod = 'target triple = "%s"\n' % triple
        for i in range(0, len(words), 16):
            mod += 'module asm ".long %s"\n' % ",".join("0x%08x" % w for w in words[i:i + 16])
        open(d + "/t.ll", "w").write(mod)
        r = _run(["llc", "-filetype=obj", "-mtriple=" + triple, "-mcpu=" + cpu, "-o", d + "/t.o", d + "/t.ll"])
        if r.returncode:
            raise RuntimeError(r.stderr[:800])
        out = _run(["llvm-objdump", "-d", "--mcpu=" + cpu, d + "/t.o"]).stdout
        result = [None] * len(words)
        for line in out.split("\n"):
            m = re.match(r"\s*([0-9a-f]+):\s+(?:[0-9a-f]{2} ){4}\s*(.*)$", line)
            if m:
                text = m.group(2).strip()
                result[int(m.group(1), 16) // 4] = None if text.startswith("<unknown>") else text
        return result
    finally:
        shutil.rmtree(d, ignore_errors=True)


def disassemble_prefixed(pairs, triple="powerpc64le-unknown-linux-gnu", cpu="pwr10"):
    """Disassemble (prefix, suffix) word pairs.  Returns, per pair, the text
    of the 8-byte instruction they form, or None when they do not form one
    (llvm-objdump then shows two 4-byte instructions or `<unknown>`)."""
    d = tempfile.mkdtemp()
    try:
        flat = [w for pair in pairs for w in pair]
        mod = 'target triple = "%s"\n' % triple
        for i in range(0, len(flat), 16):
            mod += 'module asm ".long %s"\n' % ",".join("0x%08x" % w for w in flat[i:i + 16])
        open(d + "/t.ll", "w").write(mod)
        r = _run(["llc", "-filetype=obj", "-mtriple=" + triple, "-mcpu=" + cpu, "-o", d + "/t.o", d + "/t.ll"])
        if r.returncode:
            raise RuntimeError(r.stderr[:800])
        out = _run(["llvm-objdump", "-d", "--mcpu=" + cpu, d + "/t.o"]).stdout
        result = [None] * len(pairs)
        for line in out.split("\n"):
            m = re.match(r"\s*([0-9a-f]+):\s+((?:[0-9a-f]{2} )+)\s*(.*)$", line)
            if m and len(m.group(2).split()) == 8:
                result[int(m.group(1), 16) // 8] = m.group(3).strip()
        return result
    finally:
        shutil.rmtree(d, ignore_errors=True)

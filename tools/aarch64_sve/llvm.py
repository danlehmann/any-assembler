"""Thin wrappers around llc and llvm-objdump for the AArch64 SVE/SME table generator.

`LLVM_BIN` (directory holding llc, llvm-objdump, llvm-objcopy) and `LLVM_LIB` select the LLVM;
without them the toolchain of the active `rustc` is used.
"""

import os
import re
import shutil
import subprocess
import tempfile

TRIPLE = "aarch64-unknown-none-elf"


def _find_bin():
    if os.environ.get("LLVM_BIN"):
        return os.environ["LLVM_BIN"], os.environ.get("LLVM_LIB")
    sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True).stdout.strip()
    return os.path.join(sysroot, "lib/rustlib/x86_64-unknown-linux-gnu/bin"), os.path.join(sysroot, "lib")


BIN, LIB = _find_bin()
ENV = dict(os.environ)
if LIB:
    ENV["LD_LIBRARY_PATH"] = LIB

# Every feature that adds instructions to the SVE/SME encoding space.
FEATURES = (
    "sve sve2 sve2p1 sve2p2 sve2p3 sve-aes sve2-aes sve-aes2 sve-sha3 sve2-sha3 sve-sm4 sve2-sm4 "
    "sve-bitperm sve2-bitperm sve-b16b16 sve-b16mm sve-bfscale sve-f16f32mm sme sme2 sme2p1 sme2p2 sme2p3 "
    "sme-f64f64 sme-i16i64 sme-f16f16 sme-b16b16 sme-f8f16 sme-f8f32 sme-fa64 sme-lutv2 sme-mop4 sme-tmop "
    "ssve-aes ssve-bitperm ssve-fexpa ssve-fp8dot2 ssve-fp8dot4 ssve-fp8fma fp8 fp8dot2 fp8dot4 fp8fma lut "
    "bf16 i8mm f32mm f64mm fullfp16 f8f16mm f8f32mm aes sha3 sm4 rcpc"
).split()
ALL = ",".join("+" + f for f in FEATURES)


def _run(args, **kw):
    return subprocess.run([os.path.join(BIN, args[0])] + args[1:], env=ENV, capture_output=True, text=True, **kw)


def _module(lines):
    out = 'target triple = "%s"\n' % TRIPLE
    for line in lines:
        esc = "".join(c if 0x20 <= ord(c) < 0x7F and c not in '"\\' else "\\%02X" % ord(c) for c in line)
        out += 'module asm "%s"\n' % esc
    return out


def assemble_bytes(lines, mattr):
    d = tempfile.mkdtemp()
    try:
        open(d + "/t.ll", "w").write(_module(lines))
        r = _run(["llc", "-filetype=obj", "-mtriple=" + TRIPLE, "-mattr=" + mattr, "-o", d + "/t.o", d + "/t.ll"])
        if r.returncode:
            raise RuntimeError(r.stderr[:800])
        _run(["llvm-objcopy", "-O", "binary", "-j", ".text", d + "/t.o", d + "/t.bin"])
        return open(d + "/t.bin", "rb").read()
    finally:
        shutil.rmtree(d, ignore_errors=True)


CRASHES = []


def assemble(lines, mattr=ALL):
    """Like assemble1, but a line that crashes llc (an LLVM bug) is reported as rejected."""
    try:
        return assemble1(lines, mattr)
    except RuntimeError as e:
        if "Stack dump" not in str(e) and "PLEASE" not in str(e):
            raise
        if len(lines) == 1:
            CRASHES.append(lines[0])
            return [None]
        mid = len(lines) // 2
        return assemble(lines[:mid], mattr) + assemble(lines[mid:], mattr)


def assemble1(lines, mattr=ALL):
    """Per line: the 32-bit word it assembles to, or None if LLVM rejects it.
    Lines must each produce exactly one word (or be rejected).  A `nop` follows every line so the
    movprfx checks of one line cannot involve the next."""
    d = tempfile.mkdtemp()
    try:
        full = [x for l in lines for x in (l, "nop")]
        open(d + "/t.ll", "w").write(_module(full))
        r = _run(["llc", "-filetype=obj", "-mtriple=" + TRIPLE, "-mattr=" + mattr, "-o", d + "/t.o", d + "/t.ll"])
        failed = {(int(x) - 1) // 2 for x in re.findall(r"<inline asm>:(\d+):\d+: error", r.stderr)}
        if r.returncode and not failed:
            raise RuntimeError(r.stderr[:800])
        good = [x for i, l in enumerate(lines) if i not in failed for x in (l, "nop")]
        data = assemble_bytes(good, mattr) if good else b""
        it = iter(int.from_bytes(data[i:i + 4], "little") for i in range(0, len(data), 8))
        return [None if i in failed else next(it) for i in range(len(lines))]
    finally:
        shutil.rmtree(d, ignore_errors=True)


def errors(lines, mattr=ALL):
    """Per line: the error message LLVM gives, or None when it accepts the line."""
    d = tempfile.mkdtemp()
    try:
        full = [x for l in lines for x in (l, "nop")]
        open(d + "/t.ll", "w").write(_module(full))
        r = _run(["llc", "-filetype=obj", "-mtriple=" + TRIPLE, "-mattr=" + mattr, "-o", d + "/t.o", d + "/t.ll"])
        msgs = {}
        for m in re.finditer(r"<inline asm>:(\d+):\d+: error: (.*)", r.stderr):
            msgs.setdefault((int(m.group(1)) - 1) // 2, m.group(2))
        if r.returncode and not msgs:
            raise RuntimeError(r.stderr[:800])
        return [msgs.get(i) for i in range(len(lines))]
    finally:
        shutil.rmtree(d, ignore_errors=True)


def disassemble(words, mattr=ALL, aliases=True):
    """Disassemble 32-bit words; one text (or None if unknown) each."""
    d = tempfile.mkdtemp()
    try:
        mod = 'target triple = "%s"\n' % TRIPLE
        for i in range(0, len(words), 16):
            mod += 'module asm ".inst %s"\n' % ",".join("0x%08x" % w for w in words[i:i + 16])
        open(d + "/t.ll", "w").write(mod)
        r = _run(["llc", "-filetype=obj", "-mtriple=" + TRIPLE, "-o", d + "/t.o", d + "/t.ll"])
        if r.returncode:
            raise RuntimeError(r.stderr[:800])
        opts = [] if aliases else ["--disassembler-options=no-aliases"]
        out = _run(["llvm-objdump", "-d", "--mattr=" + mattr] + opts + [d + "/t.o"]).stdout
        result = [None] * len(words)
        for line in out.split("\n"):
            m = re.match(r"\s*([0-9a-f]+):\s+[0-9a-f]{8}\s*(.*)$", line)
            if m:
                text = m.group(2).strip()
                result[int(m.group(1), 16) // 4] = None if text.startswith("<unknown>") else text
        return result
    finally:
        shutil.rmtree(d, ignore_errors=True)


def pair_errors(pairs, mattr=ALL):
    """For each (first, second) pair of lines: the error LLVM reports on the second line (so a
    movprfx in `first` is checked against `second`), or None.  A `nop` follows each pair."""
    d = tempfile.mkdtemp()
    try:
        full = [x for a, b in pairs for x in (a, b, "nop")]
        open(d + "/t.ll", "w").write(_module(full))
        r = _run(["llc", "-filetype=obj", "-mtriple=" + TRIPLE, "-mattr=" + mattr, "-o", d + "/t.o", d + "/t.ll"])
        msgs = {}
        for m in re.finditer(r"<inline asm>:(\d+):\d+: error: (.*)", r.stderr):
            ln = int(m.group(1)) - 1
            if ln % 3 == 1:
                msgs.setdefault(ln // 3, m.group(2))
            else:
                msgs.setdefault(ln // 3, "FIRST: " + m.group(2))
        if r.returncode and not msgs:
            raise RuntimeError(r.stderr[:800])
        return [msgs.get(i) for i in range(len(pairs))]
    finally:
        shutil.rmtree(d, ignore_errors=True)

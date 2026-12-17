"""LLVM helpers for the x86 EVEX table generator and differential checks.

Needs the Rust toolchain's LLVM tools (llc, llvm-objdump, llvm-objcopy); no llvm-mc.
All temporary directories are removed before returning.
"""
import concurrent.futures as cf
import os
import re
import shutil
import subprocess
import tempfile

SYS = subprocess.check_output(["rustc", "--print", "sysroot"]).decode().strip()
BIN = SYS + "/lib/rustlib/x86_64-unknown-linux-gnu/bin/"
ENV = dict(os.environ, LD_LIBRARY_PATH=SYS + "/lib")
TRIPLE = "x86_64-unknown-none-elf"
FULL_ATTR = ("+avx512f,+avx512bw,+avx512dq,+avx512vl,+avx512cd,+avx512ifma,+avx512vbmi,"
             "+avx512vbmi2,+avx512vnni,+avx512bitalg,+avx512vpopcntdq,+avx512bf16,+avx512fp16,"
             "+avx512vp2intersect,+gfni,+vaes,+vpclmulqdq")


# Extra `-mattr` features of the disassembler, e.g. `+avx10.2-512,+movrs` for tools/x86_evex/avx102.py.
FULL_ATTR += os.environ.get("EVEX_ATTR_EXTRA", "")

LIM = os.environ.get("EVEX_LIM")  # optional resource-limit wrapper for every LLVM tool


def tool(name):
    return ([LIM] if LIM else []) + [BIN + name]


def esc(line):
    return "".join("\\%02X" % b if b in (0x22, 0x5C) or not (0x20 <= b < 0x7F) else chr(b)
                   for b in line.encode())


def disassemble(hexes, mattr=FULL_ATTR, intel=True, chunk=5000):
    """Disassemble each hex string as the first instruction at a 32-byte aligned slot."""
    out = []
    for i in range(0, len(hexes), chunk):
        out += _dis(hexes[i:i + chunk], mattr, intel)
    return out


def _dis(hexes, mattr, intel):
    d = tempfile.mkdtemp()
    try:
        lines = [".text"]
        for h in hexes:
            lines.append(".p2align 5")
            lines.append(".byte " + ",".join("0x" + h[j:j + 2] for j in range(0, len(h), 2)))
        mod = 'target triple = "%s"\n' % TRIPLE + "".join('module asm "%s"\n' % l for l in lines)
        open(d + "/t.ll", "w").write(mod)
        subprocess.run(tool("llc") + ["-filetype=obj", "-mtriple=" + TRIPLE, "-o", d + "/t.o",
                        d + "/t.ll"], env=ENV, check=True, capture_output=True)
        cmd = [BIN + "llvm-objdump", "-d", "--no-show-raw-insn", "--mattr=" + mattr]
        if intel:
            cmd += ["-M", "intel"]
        txt = subprocess.run(cmd + [d + "/t.o"], env=ENV, check=True, capture_output=True,
                             text=True).stdout
        res = {}
        for l in txt.splitlines():
            m = re.match(r"\s*([0-9a-f]+):\s*(.*)$", l)
            if m and int(m.group(1), 16) % 32 == 0:
                res[int(m.group(1), 16) // 32] = m.group(2).strip()
        return [res.get(k, "?") for k in range(len(hexes))]
    finally:
        shutil.rmtree(d, ignore_errors=True)


def valid(text):
    return not (text == "?" or text.startswith(("(bad)", "<unknown>", ".byte")) or not text)


def assemble(lines, mattr=None, cpu=None, prefix=None):
    """Assemble every line in one module, dropping all lines LLVM reports as erroneous and
    retrying.  Returns a list of (bytes | None, error message)."""
    n = len(lines)
    res = [None] * n
    active = list(range(n))
    d = tempfile.mkdtemp()
    try:
        while active:
            asm = ['.section .asmtest,"ax"'] + ([prefix] if prefix else [])
            for i in active:
                asm.append("Lx%d:" % i)
                asm.append(lines[i])
            mod = 'target triple = "%s"\n' % TRIPLE + "".join(
                'module asm "%s"\n' % esc(l) for l in asm)
            open(d + "/t.ll", "w").write(mod)
            cmd = tool("llc") + ["-filetype=obj", "-mtriple=" + TRIPLE, "-o", d + "/t.o",
                                d + "/t.ll"]
            if mattr:
                cmd.append("-mattr=" + mattr)
            if cpu:
                cmd.append("-mcpu=" + cpu)
            p = subprocess.run(cmd, env=ENV, capture_output=True, text=True)
            if p.returncode != 0:
                errs = re.findall(r"<inline asm>:(\d+):\d+: error: (.*)", p.stderr)
                if not errs:
                    raise RuntimeError(p.stderr)
                off = 1 + (1 if prefix else 0)
                bad = {}
                for ln, msg in errs:
                    k = (int(ln) - 1 - off) // 2
                    if 0 <= k < len(active):
                        bad.setdefault(k, msg)
                if not bad:
                    raise RuntimeError(p.stderr)
                for k in sorted(bad, reverse=True):
                    res[active[k]] = (None, bad[k])
                    del active[k]
                continue
            syms = subprocess.check_output([BIN + "llvm-objdump", "-t", d + "/t.o"], env=ENV,
                                           text=True)
            offs = {}
            for l in syms.splitlines():
                m = re.match(r"([0-9a-f]+) .*\.asmtest\s+[0-9a-f]+ Lx(\d+)$", l)
                if m:
                    offs[int(m.group(2))] = int(m.group(1), 16)
            subprocess.run([BIN + "llvm-objcopy", "-O", "binary", "-j", ".asmtest", d + "/t.o",
                            d + "/t.bin"], env=ENV, check=True)
            data = open(d + "/t.bin", "rb").read()
            for j, i in enumerate(active):
                s = offs[i]
                e = offs[active[j + 1]] if j + 1 < len(active) else len(data)
                res[i] = (data[s:e], "")
            break
        return res
    finally:
        shutil.rmtree(d, ignore_errors=True)


def assemble_chunked(lines, mattr=None, cpu=None, prefix=None, chunk=3000, workers=4):
    parts = [lines[i:i + chunk] for i in range(0, len(lines), chunk)]
    with cf.ThreadPoolExecutor(workers) as ex:
        out = []
        for r in ex.map(lambda p: assemble(p, mattr, cpu, prefix), parts):
            out += r
    return out

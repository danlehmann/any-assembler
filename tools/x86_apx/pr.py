import sys
sys.path.insert(0, "../x86_evex")
from llvm import assemble
intel = "--intel" in sys.argv
lines = [l.rstrip("\n") for l in sys.stdin if l.strip()]
res = assemble(lines, prefix=".intel_syntax noprefix" if intel else None)
for l, (b, e) in zip(lines, res):
    print("%-48s %s" % (l, b.hex() if b is not None else "ERR " + str(e)[:50]))

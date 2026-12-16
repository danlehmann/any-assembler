import sys, collections
A = sys.argv[1]
t = open(A).read().split("\n")
recs = []
i = 0
while i + 2 < len(t):
    if t[i + 1].startswith("  LLVM:"):
        recs.append((t[i], t[i + 1][8:], t[i + 2][8:]))
        i += 3
    else:
        i += 1
cat = collections.defaultdict(list)
for line, l, o in recs:
    le, oe = l.startswith("ERR"), o.startswith("ERR")
    k = "A llvm-ok ours-err" if oe and not le else "C llvm-err ours-ok" if le and not oe else "B differ"
    cat[k].append((line, l, o))
for k, v in sorted(cat.items()):
    print(k, len(v))
mode = sys.argv[2] if len(sys.argv) > 2 else None
if mode:
    c = collections.Counter(x[0].split()[0] if not x[0].startswith("{") else " ".join(x[0].split()[:2]) for x in cat[mode])
    print(c.most_common(80))
    for x in cat[mode][: int(sys.argv[3]) if len(sys.argv) > 3 else 15]:
        print(x)

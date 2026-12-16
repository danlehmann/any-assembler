"""mklines.py DIR : Intel and AT&T sweep lines over the legacy GPR forms with extended registers."""
import sys, random
sys.path.insert(0, ".")
from forms import *
from render import *

E = sys.argv[1]
fs = load(E + "/forms.txt")
rnd = random.Random(7)
HI = [16, 17, 18, 19, 23, 24, 25, 28, 30, 31]
LO = [3, 6]
MEMS = [(7, None, 1, 0), (16, None, 1, 0), (17, None, 1, 8), (24, 25, 2, 0), (31, 16, 8, 1000),
        (5, 18, 4, 0), (4, 19, 1, -128), (7, 20, 1, 127), (12, 28, 2, -129), (16, 29, 4, 128)]
files = {"intel": [], "att": []}


def bits_of(f):
    for k in f["ops"]:
        m = GPR_KINDS.match(k)
        if m and m.group(1) in "GERO":
            return int(m.group(2))


for i, f in enumerate(fs):
    if not renderable(f):
        continue
    gslots = sum(1 for k in f["ops"] if GPR_KINDS.match(k) and GPR_KINDS.match(k).group(1) in "GRO")
    has_e = any(k.startswith("E") for k in f["ops"])
    has_m = has_e or any(k.startswith("M") for k in f["ops"])
    bits = bits_of(f)
    prefixes = ["", "{evex} ", "{rex2} ", "{nf} ", "{nf} {evex} "]
    for att in (False, True):
        out = files["att" if att else "intel"]
        for use_mem in ([False, True] if has_e else [has_m]):
            for pfx in prefixes:
                nds = [None] + ([bits] if bits else [])
                for nd in nds:
                    if nd and pfx in ("{evex} ", "{rex2} ", "{nf} {evex} "):
                        continue
                    # register-only and memory shapes
                    regsets = [[LO[0], LO[1]]]
                    for r in HI[:6]:
                        regsets.append([r, LO[1]])
                        regsets.append([LO[0], r])
                    regsets.append([rnd.choice(HI), rnd.choice(HI)])
                    memlist = MEMS if use_mem or has_m else MEMS[:1]
                    n = 0
                    for ri, regs in enumerate(regsets):
                        for mi in (range(len(memlist)) if (use_mem or has_m) else [0]):
                            if (use_mem or has_m) and (ri + mi) % 3 != 0:
                                continue
                            mn, ops = render(f, att, regs, memlist[mi], use_mem, nd,
                                             rnd.choice([2, 17, 24, 30]))
                            out.append(line(pfx, mn, ops))
                            n += 1
for k, v in files.items():
    v = sorted(set(v))
    open("%s/lines_%s.txt" % (E, k), "w").write("\n".join(v) + "\n")
    print(k, len(v))

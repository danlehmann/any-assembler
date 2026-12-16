"""mkspecial.py OUTDIR: sweep lines (AT&T and Intel) for the APX-only instruction families."""
import itertools
import sys

OUT = sys.argv[1]
CC_ALL = ("o no b c nae ae nb nc e z ne nz be na a nbe s ns t f l nge ge nl le ng g nle "
          "p pe np po").split()
DFV = ["", "of", "sf", "zf", "cf", "of,sf", "zf,cf", "of,sf,zf,cf", "cf,zf,sf,of", "sf,of"]
att, intel = [], []

R = {64: ["rax", "r8", "r16", "r17", "r31", "rsp", "rbp"], 32: ["eax", "r9d", "r16d", "r23d", "r31d"],
     16: ["ax", "r10w", "r16w", "r31w"], 8: ["al", "bl", "r11b", "r16b", "r31b", "sil"]}
SFX = {8: "b", 16: "w", 32: "l", 64: "q"}
KW = {8: "byte", 16: "word", 32: "dword", 64: "qword"}
MEMS = [("(%rax)", "[rax]"), ("(%r16)", "[r16]"), ("8(%r17,%r18,2)", "[r17 + r18*2 + 8]"),
        ("-128(%r31)", "[r31 - 128]"), ("128(%rsp)", "[rsp + 128]"), ("0x1000(,%r20,4)", "[r20*4 + 0x1000]"),
        ("(%rbp,%r9,8)", "[rbp + r9*8]"), ("1(%r16d)", "[r16d + 1]")]
IMMS = ["0", "1", "127", "-128", "128", "-129", "255", "256", "32767", "-32768", "0x12345678", "-1"]


def a(s):
    att.append(s)


def i(s):
    intel.append(s)


def regs(bits):
    return R[bits]


# ccmp / ctest
for fam in ("ccmp", "ctest"):
    for cc in CC_ALL:
        for dfv in DFV[:4] if cc not in ("e", "ne", "l", "o") else DFV:
            d_a = "{dfv=%s} " % dfv
            d_i = "{dfv=%s} " % dfv
            for bits in (8, 16, 32, 64):
                r = regs(bits)
                for x, y in ((r[0], r[1]), (r[2], r[0]), (r[-1], r[2 % len(r)])):
                    a("%s%s %s%%%s,%%%s" % (fam, cc, d_a, x, y))
                    i("%s%s %s%s, %s" % (fam, cc, d_i, y, x))
                for imm in IMMS[::3]:
                    a("%s%s %s$%s,%%%s" % (fam, cc, d_a, imm, r[0]))
                    a("%s%s %s$%s,%%%s" % (fam, cc, d_a, imm, r[2]))
                    i("%s%s %s%s, %s" % (fam, cc, d_i, r[0], imm))
                    i("%s%s %s%s, %s" % (fam, cc, d_i, r[2], imm))
                for ma, mi in MEMS[:4]:
                    a("%s%s%s %s%%%s,%s" % (fam, cc, SFX[bits] if cc == "e" else "", d_a, r[2], ma))
                    a("%s%s %s%s,%%%s" % (fam, cc, d_a, ma, r[1]))
                    a("%s%s%s %s$5,%s" % (fam, cc, SFX[bits], d_a, ma))
                    i("%s%s %s%s ptr %s, %s" % (fam, cc, d_i, KW[bits], mi, r[2]))
                    i("%s%s %s%s, %s ptr %s" % (fam, cc, d_i, r[1], KW[bits], mi))
                    i("%s%s %s%s ptr %s, 5" % (fam, cc, d_i, KW[bits], mi))
# cfcmov
for cc in CC_ALL:
    for bits in (16, 32, 64):
        r = regs(bits)
        for p in ("", "{nf} ", "{evex} "):
            a("%scfcmov%s %%%s,%%%s" % (p, cc, r[0], r[2]))
            a("%scfcmov%s %%%s,%%%s,%%%s" % (p, cc, r[0], r[1], r[2]))
            i("%scfcmov%s %s, %s" % (p, cc, r[2], r[0]))
            i("%scfcmov%s %s, %s, %s" % (p, cc, r[2], r[1], r[0]))
            for ma, mi in MEMS:
                a("%scfcmov%s %s,%%%s" % (p, cc, ma, r[1]))
                a("%scfcmov%s %%%s,%s" % (p, cc, r[1], ma))
                a("%scfcmov%s %s,%%%s,%%%s" % (p, cc, ma, r[0], r[2]))
                i("%scfcmov%s %s, %s ptr %s" % (p, cc, r[1], KW[bits], mi))
                i("%scfcmov%s %s, %s ptr %s" % (p, cc, r[1], KW[bits], mi))
                i("%scfcmov%s %s, %s, %s ptr %s" % (p, cc, r[2], r[0], KW[bits], mi))
# setzu
for cc in CC_ALL:
    for rr in R[8]:
        for p in ("", "{nf} ", "{evex} "):
            a("%ssetzu%s %%%s" % (p, cc, rr))
            i("%ssetzu%s %s" % (p, cc, rr))
    for ma, mi in MEMS:
        a("setzu%s %s" % (cc, ma))
        i("setzu%s byte ptr %s" % (cc, mi))
# imulzu
for bits in (8, 16, 32, 64):
    r = regs(bits)
    for imm in IMMS:
        for x, y in ((r[0], r[1]), (r[2], r[3 % len(r)]), (r[-1], r[0])):
            for p in ("", "{nf} ", "{evex} "):
                a("%simulzu $%s,%%%s,%%%s" % (p, imm, x, y))
                i("%simulzu %s, %s, %s" % (p, y, x, imm))
                a("%simulzu $%s,%%%s" % (p, imm, x))
                i("%simulzu %s, %s" % (p, x, imm))
        for ma, mi in MEMS[:5]:
            a("imulzu $%s,%s,%%%s" % (imm, ma, r[1]))
            i("imulzu %s, %s ptr %s, %s" % (r[1], KW[bits], mi, imm))
            a("imulzu%s $%s,%s,%%%s" % (SFX[bits], imm, ma, r[1]))
# push2 / pop2 / pushp / popp
G = R[64] + ["r8", "r15", "r30", "rsp", "r16"]
for m in ("push2", "pop2", "push2p", "pop2p"):
    for x, y in itertools.product(G, G):
        a("%s %%%s,%%%s" % (m, x, y))
        i("%s %s, %s" % (m, y, x))
    for ma, mi in MEMS[:3]:
        a("%s %s,%%rax" % (m, ma))
        a("%s %%rax,%s" % (m, ma))
        i("%s rax, qword ptr %s" % (m, mi))
for m in ("pushp", "popp"):
    for x in G + R[32] + R[16]:
        a("%s %%%s" % (m, x))
        i("%s %s" % (m, x))
    for ma, mi in MEMS[:3]:
        a("%s %s" % (m, ma))
        i("%s qword ptr %s" % (m, mi))
for m in ("push", "pop"):
    for x in G + R[16] + R[32]:
        a("%s %%%s" % (m, x))
        i("%s %s" % (m, x))
    for ma, mi in MEMS:
        a("%sq %s" % (m, ma))
        i("%s qword ptr %s" % (m, mi))
# jmpabs
for v in ("0", "1", "-1", "0x1234567890", "0x7fffffffffffffff", "0xffffffffffffffff", "0x8000000000000000",
          "0x10000000000000000", "-0x8000000000000000", "4096"):
    a("jmpabs $%s" % v)
    i("jmpabs %s" % v)
    a("{rex2} jmpabs $%s" % v)
    a("{evex} jmpabs $%s" % v)
# {evex}/{nf}/{rex2} on cmp/test (the ccmp true alias)
for bits in (8, 16, 32, 64):
    r = regs(bits)
    for p in ("{evex} ", "{nf} ", "{rex2} ", "{rex2} {evex} ", "{evex} {nf} "):
        for mn in ("cmp", "test"):
            for x, y in ((r[0], r[1]), (r[2], r[0]), (r[-1], r[2])):
                a("%s%s %%%s,%%%s" % (p, mn, x, y))
                i("%s%s %s, %s" % (p, mn, y, x))
            for imm in IMMS:
                for rr in (r[0], r[1], r[2]):
                    a("%s%s $%s,%%%s" % (p, mn, imm, rr))
                    i("%s%s %s, %s" % (p, mn, rr, imm))
            for ma, mi in MEMS[:5]:
                a("%s%s %s,%%%s" % (p, mn, ma, r[1]))
                a("%s%s %%%s,%s" % (p, mn, r[1], ma))
                a("%s%s%s $5,%s" % (p, mn, SFX[bits], ma))
                i("%s%s %s, %s ptr %s" % (p, mn, r[1], KW[bits], mi))
                i("%s%s %s ptr %s, 5" % (p, mn, KW[bits], mi))
# new base instructions and their promotions
for mn in ("invept", "invvpid", "invpcid", "movdir64b", "enqcmd", "enqcmds"):
    for p in ("", "{evex} ", "{rex2} ", "{nf} "):
        for ma, mi in MEMS:
            for rr in ("rax", "r16", "r31"):
                a("%s%s %s,%%%s" % (p, mn, ma, rr))
                i("%s%s %s, [%s]" % (p, mn, rr, mi.strip("[]")) if False else "%s%s %s, %s" % (p, mn, rr, mi))
            a("%s%s %s,%%eax" % (p, mn, ma))
            a("%s%s %s,%%r17d" % (p, mn, ma.replace("%r", "%e") if "%r1" not in ma else ma))
for mn in ("movdiri", "wrssd", "wrssq", "wrussd", "wrussq", "wrss", "aadd", "aand", "aor", "axor",
           "aaddl", "aaddq", "aandl", "aorq", "axorl"):
    for p in ("", "{evex} ", "{rex2} ", "{nf} "):
        for ma, mi in MEMS:
            for rr in ("eax", "r16d", "rax", "r31", "r9d"):
                a("%s%s %%%s,%s" % (p, mn, rr, ma))
                i("%s%s %s, %s" % (p, mn, mi if False else "dword ptr " + mi, rr) if False else
                  "%s%s %s ptr %s, %s" % (p, mn, "qword" if rr[0] == "r" and not rr.endswith("d") else "dword", mi, rr))
for cc in ("o", "no", "b", "ae", "e", "ne", "be", "a", "s", "ns", "p", "np", "l", "ge", "le", "g",
           "c", "z", "nz", "pe", "po"):
    for p in ("", "{evex} ", "{vex} ", "{nf} ", "{rex2} "):
        for bits in (32, 64):
            r = regs(bits)
            for x, y in ((r[0], r[1]), (r[2], r[3 % len(r)]), (r[-1], r[0])):
                for ma, mi in MEMS:
                    a("%scmp%sxadd %%%s,%%%s,%s" % (p, cc, x, y, ma))
                    i("%scmp%sxadd %s ptr %s, %s, %s" % (p, cc, KW[bits], mi, y, x))
for fl in ("att", "intel"):
    pass
open(OUT + "/sp_att_big.txt", "w").write("\n".join(att) + "\n")
open(OUT + "/sp_intel_big.txt", "w").write("\n".join(intel) + "\n")
print(len(att), len(intel))

#!/usr/bin/env python3
"""learn.py SPEC.txt VARIANT CPU ATTR -- derive encodings of ASE instructions from LLVM.

SPEC.txt has one instruction per line: `mnemonic sig` where sig is a comma-separated list
of operand kinds (g gpr, a DSP accumulator, w MSA vector register, f fpr, u<N>/s<N> a
constant, m offset(base), x index(base), c20 etc. see KINDS).  The base word and the
position of every operand field are found by assembling probe lines with LLVM and
comparing the bits that change.  Output: `mnemonic @tok,@tok,... base` lines for the
table, plus `# FAILED` comments for entries that need manual attention.
"""
import sys, os, random
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import llvmbatch

def bits(n): return [i for i in range(32) if n >> i & 1]

def parse_sig(sig):
    return [] if sig in ('', '-') else sig.split(',')

# value renderers: (text for value v) per kind
def render(kind, v):
    if kind in ('g', 'c', 'k'): return f'${v}'
    if kind == 'f': return f'$f{v}'
    if kind == 'a': return f'$ac{v}'
    if kind == 'cc': return f'$fcc{v}'
    if kind == 'z': return '$zero'
    if kind == 'br': return str(v)
    if kind == 'w': return f'$w{v}'
    if kind[0] in 'us': return str(v)
    if kind == 'm': return f'{v[0]}(${v[1]})'
    if kind == 'x': return f'${v[0]}(${v[1]})'
    if kind[0] == 'l' and kind[1:].isdigit(): return f'$w{v[0]}[{v[1]}]'
    if kind == 'r': return f'$w{v[0]}[${v[1]}]'
    if kind == 'k': return f'${v}'
    raise ValueError(kind)

def is_imm(k): return k[0] in 'us' and k[1:].isdigit()

def learn(variant, cpu, attr, name, sig, header=()):
    for gb in (0, 1, 3):
        r, err = learn1(variant, cpu, attr, name, sig, header, gb)
        if r is not None or not err.startswith('baseline'): return r, err
    return r, err

def learn1(variant, cpu, attr, name, sig, header, gb):
    kinds = parse_sig(sig)
    n = len(kinds)
    def line(vals): return f'{name} ' + ', '.join(render(k, v) for k, v in zip(kinds, vals)) if n else name
    def base_of(k):
        if k in ('g', 'c', 'k', 'f', 'w'): return gb
        if k in ('cc', 'br', 'z'): return 0
        if k == 'a' or is_imm(k): return 0
        if k[0] == 'l': return (gb, 0)
        return (0, gb)
    base = [base_of(k) for k in kinds]
    # probes
    probes = [('base', None, base)]
    def with_(i, v):
        b = list(base); b[i] = v; return b
    for i, k in enumerate(kinds):
        if k in ('g', 'c', 'k', 'f', 'w'):
            for s in range(3 if k == 'k' else 5): probes.append(('bit', (i, s), with_(i, 1 << s if (1 << s) != gb else (7 if k == 'k' else 31))))
        elif k == 'z':
            pass
        elif k == 'cc':
            for v in range(1, 8): probes.append(('cc', (i, v), with_(i, v)))
        elif k == 'br':
            for sh in range(1, 30): probes.append(('boff', (i, sh), with_(i, 1 << sh)))
            for sh in range(1, 30): probes.append(('bneg', (i, sh), with_(i, -(1 << sh))))
        elif k == 'a':
            for v in (1, 2, 3): probes.append(('acc', (i, v), with_(i, v)))
        elif is_imm(k):
            for s in range(0, 16): probes.append(('imm', (i, s), with_(i, 1 << s)))
            for w in range(1, 17): probes.append(('max', (i, w), with_(i, (1 << w) - 1)))
            if k[0] == 's':
                probes.append(('neg1', (i, 0), with_(i, -1)))
                for w in range(2, 17): probes.append(('min', (i, w), with_(i, -(1 << (w - 1)))))
        elif k == 'm':
            for s in range(5): probes.append(('mbase', (i, s), with_(i, (0, 1 << s))))
            for s in range(0, 16): probes.append(('moff', (i, s), with_(i, (1 << s, gb))))
            for s in range(0, 16): probes.append(('mneg', (i, s), with_(i, (-(1 << s), gb))))
        elif k[0] == 'l':
            for s in range(5): probes.append(('lreg', (i, s), with_(i, (1 << s if (1 << s) != gb else 31, 0))))
            for s in range(int(k[1:])): probes.append(('llane', (i, s), with_(i, (gb, 1 << s))))
        elif k == 'r':
            for s in range(5): probes.append(('rreg', (i, s), with_(i, (1 << s if (1 << s) != gb else 31, gb))))
            for s in range(5): probes.append(('rgpr', (i, s), with_(i, (gb, 1 << s))))
        elif k == 'x':
            for s in range(5): probes.append(('xidx', (i, s), with_(i, (1 << s, gb))))
            for s in range(5): probes.append(('xbase', (i, s), with_(i, (gb, 1 << s))))
        else:
            raise ValueError(k)
    res = llvmbatch.run(variant, cpu, attr, [line(p[2]) for p in probes], header=header)
    R = {(p[0], p[1]): r for p, r in zip(probes, res)}
    b = R[('base', None)]
    if b is None: return None, 'baseline rejected: ' + line(base)
    if len(b) != 8: return None, f'size {len(b)//2} bytes'
    bw = int(b, 16)
    toks = []; masks = 0
    for i, k in enumerate(kinds):
        if k in ('g', 'c', 'k', 'f', 'w'):
            m = 0
            nb = 3 if k == 'k' else 5   # MSA control registers are $0..$7
            for s in range(nb):
                r = R[('bit', (i, s))]
                if r is None: return None, f'operand {i} bit {s} rejected'
                m |= int(r, 16) ^ bw
            sh = min(bits(m))
            if nb == 5 and bin(m).count('1') == 10:
                lo = sh; hi = min(b for b in bits(m) if b > lo + 4)
                if m == (31 << lo | 31 << hi):
                    toks.append(f'@V{lo}/{hi}'); masks |= m
                    continue
            if m != ((1 << nb) - 1) << sh: return None, f'operand {i} field not contiguous {nb} bits: {m:x}'
            toks.append(f'@{ {"g":"G","c":"C","k":"K","f":"F","w":"W"}[k] }{sh}'); masks |= m
        elif k == 'z':
            toks.append('@z')
        elif k == 'cc':
            m = 0
            for v in range(1, 8):
                r = R[('cc', (i, v))]
                if r is None: return None, f'fcc {v} rejected'
                m |= int(r, 16) ^ bw
            sh = min(bits(m)); toks.append(f'@D{sh}'); masks |= m
            if m != 7 << sh: return None, f'fcc field {m:x}'
        elif k == 'br':
            pos = [sh for sh in range(1, 30) if R[('boff', (i, sh))] is not None]
            neg = [sh for sh in range(1, 30) if R[('bneg', (i, sh))] is not None]
            if not pos or not neg: return None, 'branch constants rejected'
            us = min(pos)
            m = 0
            for sh in pos: m |= int(R[('boff', (i, sh))], 16) ^ bw
            osh = min(bits(m))
            wd = max(neg) - us + 1
            wp = max(pos) - us + 2
            if wp != wd: wd = min(wd, wp)
            toks.append(f'@B{osh}:{wd}:{us}')
        elif k == 'a':
            m = 0
            for v in (1, 2, 3):
                r = R[('acc', (i, v))]
                if r is None: return None, f'accumulator {v} rejected'
                m |= int(r, 16) ^ bw
            sh = min(bits(m)); toks.append(f'@A{sh}'); masks |= m
            if m != 3 << sh: return None, f'acc field {m:x}'
        elif is_imm(k):
            m = 0
            for s in range(16):
                r = R[('imm', (i, s))]
                if r is not None: m |= int(r, 16) ^ bw
            w = 0
            for ww in range(1, 17):
                if R[('max', (i, ww))] is not None: w = ww
            if k[0] == 's':
                mw = 0
                for ww in range(2, 17):
                    if R[('min', (i, ww))] is not None: mw = ww
                if mw == 0: return None, 'signed imm: no negative accepted'
                m2 = 0
                for ww in range(2, 17):
                    r = R[('min', (i, ww))]
                    if r is not None: m2 |= int(r, 16) ^ bw
                m |= m2
            if m == 0: return None, f'operand {i}: immediate affects nothing'
            sh = min(bits(m)); width = len(bits(m))
            if m != ((1 << width) - 1) << sh: return None, f'imm field not contiguous {m:x}'
            if k[0] == 'u':
                if w != width and not (w > width): return None, f'u imm: accepts {w} bits, field {width}'
                if w != width: return None, f'u imm: accepts {w} bits, field {width}'
            else:
                if mw != width: return None, f's imm: accepts {mw} bits, field {width}'
            toks.append(f'@{k[0].upper()}{sh}:{width}'); masks |= m
        elif k == 'm':
            mb = 0
            for s in range(5):
                r = R[('mbase', (i, s))]
                if r is None: return None, 'mem base rejected'
                mb |= int(r, 16) ^ bw
            bs = min(bits(mb))
            mo = 0; ow = 0
            for s in range(16):
                r = R[('moff', (i, s))]
                if r is not None: mo |= int(r, 16) ^ bw
            sc = None
            for s in range(16):
                if R[('moff', (i, s))] is not None: sc = s; break
            if mo == 0: return None, 'memory offset affects nothing'
            if sc is None: return None, 'no offset accepted'
            osh = min(bits(mo))
            negs = [s for s in range(16) if R[('mneg', (i, s))] is not None]
            if not negs: return None, 'no negative offset accepted'
            ow = max(negs) - sc + 1
            scale = sc - osh  # offset value (1<<sc) lands at field bit osh+ (sc-scale)
            toks.append(f'@M{bs}/{osh}:{ow}:{sc}'); masks |= mb | mo
        elif k[0] == 'l':
            mr = 0; ml = 0
            for s in range(5):
                r = R[('lreg', (i, s))]
                if r is None: return None, 'lane reg rejected'
                mr |= int(r, 16) ^ bw
            for s in range(int(k[1:])):
                r = R[('llane', (i, s))]
                if r is None: return None, 'lane index rejected'
                ml |= int(r, 16) ^ bw
            nb = int(k[1:])
            ls = min(bits(ml)) if ml else 0
            if ml != (((1 << nb) - 1) << ls) and nb: return None, f'lane field not contiguous {ml:x}'
            toks.append(f'@L{min(bits(mr))}/{ls}:{nb}'); masks |= mr | ml
        elif k == 'r':
            mr = 0; mg = 0
            for s in range(5):
                mr |= int(R[('rreg', (i, s))], 16) ^ bw
                mg |= int(R[('rgpr', (i, s))], 16) ^ bw
            toks.append(f'@R{min(bits(mr))}/{min(bits(mg))}'); masks |= mr | mg
        elif k == 'x':
            mi = 0; mb = 0
            for s in range(5):
                mi |= int(R[('xidx', (i, s))], 16) ^ bw
                mb |= int(R[('xbase', (i, s))], 16) ^ bw
            toks.append(f'@X{min(bits(mi))}/{min(bits(mb))}'); masks |= mi | mb
    base_clean = bw & ~masks
    # verify with random assignments
    rnd = random.Random(1)
    tests = []
    for _ in range(12):
        vals = []
        for k in kinds:
            if k in ('g', 'c', 'k', 'f', 'w'): vals.append(rnd.randrange(32))
            elif k == 'a': vals.append(rnd.randrange(4))
            elif k[0] == 'u': vals.append(rnd.randrange(1 << (k_w(k, toks, kinds))))
            elif k[0] == 's': vals.append(rnd.randrange(-(1 << (k_w(k, toks, kinds) - 1)), 1 << (k_w(k, toks, kinds) - 1)))
            elif k == 'm': vals.append((rnd.randrange(0, 4) << 0, rnd.randrange(32)))
            else: vals.append((rnd.randrange(32), rnd.randrange(32)))
        tests.append(vals)
    return (name, toks, base_clean, tests, kinds), None

def k_w(k, toks, kinds):
    return 5  # conservative random range for verification

if __name__ == '__main__':
    spec, variant, cpu, attr = sys.argv[1:5]
    HEADER = tuple(h for h in os.environ.get('LEARN_HEADER', '').split(';;') if h)
    for l in open(spec):
        l = l.split('#')[0].strip()
        if not l: continue
        parts = l.split()
        name = parts[0]; sig = parts[1] if len(parts) > 1 else '-'; extra_cap = parts[2] if len(parts) > 2 else None
        r, err = learn(variant, cpu, attr, name, sig, HEADER)
        if r is None: print(f'# FAILED {name} {sig}: {err}')
        else:
            caps = os.environ.get('LEARN_CAPS', '')  # e.g. dsp:+dsp,dspr2:+dspr2
            cap = '-'
            if caps:
                kinds = parse_sig(sig)
                bl = f'{name} ' + ', '.join(render(k, (0, 0) if k in ('m', 'x', 'r') or k[0] == 'l' else 0) for k in kinds) if kinds else name
                for item in caps.split(','):
                    cn, ca = item.split(':')
                    if llvmbatch.run(variant, cpu, ca, [bl])[0] is not None:
                        cap = cn; break
            if extra_cap: cap = extra_cap if cap == '-' else cap + '+' + extra_cap
            print(f'{r[0]} {",".join(r[1]) or "-"} {r[2]:08x} {cap}')

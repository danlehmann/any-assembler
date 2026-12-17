#!/usr/bin/env python3
"""learn16.py SPEC OUT.rs -- learn the 16-bit microMIPS encodings from LLVM (be32).

Each spec line is `mnemonic kinds`; operands are learned independently by assembling
many variants with `llc -mattr=+micromips` on mips32r2 and mips32r6.  Output lines
`name operands word caps` use the field tokens of `Asm::place_field`.
"""
import sys, os, json, subprocess, tempfile, shutil, atexit
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import llvmbatch

R6, NOR6 = 64, 128
HDR = ('.set noreorder',)
REGS = [4, 5, 6, 7, 2, 3, 16, 17, 0, 8, 29, 28, 31, 1]
IMMS = [0, 1, 2, 4, 8, 3, 16, 12, 5]
MEMOFF = [0, 4, 8, 2, 1]


def run(cpu, lines):
    return llvmbatch.run('be32', cpu, '+micromips', lines, header=HDR)


def render(name, kinds, vals):
    ops = []
    for k, v in zip(kinds, vals):
        if k == 'r': ops.append(f'${v}')
        elif k in ('i', 'iw', 'b10', 'b7'): ops.append(str(v))
        else: ops.append(f'{v[0]}(${v[1]})')
    return f'{name} ' + ', '.join(ops)


def learn(cpu, name, kinds, fixed):
    ks = kinds
    # baseline: all registers equal, immediates from IMMS, memory base from fixed or reg
    cands = []
    for r in REGS:
        for im in IMMS:
            for mo in MEMOFF:
                vals = []
                for k, fx in zip(ks, fixed):
                    if k == 'r': vals.append(r)
                    elif k in ('i', 'iw', 'b10', 'b7'): vals.append(im)
                    else: vals.append((mo, fx if fx is not None else r))
                cands.append(vals)
    seen = []; uniq = []
    for c in cands:
        if c not in seen: seen.append(c); uniq.append(c)
    # try in order, in chunks
    base = None
    for off in range(0, len(uniq), 100):
        chunk = uniq[off:off + 100]
        res = run(cpu, [render(name, ks, v) for v in chunk])
        for v, r in zip(chunk, res):
            if r is not None and len(r) == 4: base = (v, int(r, 16)); break
        if base: break
    if not base: return None, 'no baseline'
    bv, bw = base
    toks = []; mask_all = 0
    def probe(i, values, setter):
        lines = []
        for v in values:
            vv = list(bv); vv[i] = setter(bv[i], v); lines.append(render(name, ks, vv))
        res = run(cpu, lines)
        return {v: (int(r, 16) if r is not None and len(r) == 4 else None) for v, r in zip(values, res)}
    for i, k in enumerate(ks):
        if k == 'r':
            out = probe(i, range(32), lambda b, v: v)
            acc = {v: w for v, w in out.items() if w is not None}
            m = 0
            for w in acc.values(): m |= w ^ bw
            if m == 0: return None, f'operand {i}: register changes nothing'
            sh = min(i for i in range(16) if m >> i & 1)
            nb = bin(m).count('1')
            if m != ((1 << nb) - 1) << sh: return None, f'operand {i}: register field not contiguous'
            if nb == 5 and len(acc) == 32:
                toks.append(f'@G{sh}')
            else:
                lst = {}
                for v, w in sorted(acc.items()):
                    code = (w >> sh) & ((1 << nb) - 1)
                    lst.setdefault(code, v)
                if len(lst) != 1 << nb: return None, f'operand {i}: register map incomplete {sorted(lst)}'
                toks.append(f'@O{sh}:' + '.'.join(str(lst[c]) for c in range(1 << nb)))
            mask_all |= m
        elif k in ('i', 'iw'):
            vals = list(range(-1400, 1400)) if k == 'iw' else list(range(-600, 1200)) + [1 << s for s in range(11, 17)] + [(1 << s) - 1 for s in range(11, 17)]
            vals = sorted(set(vals))
            out = probe(i, vals, lambda b, v: v)
            acc = {v: w for v, w in out.items() if w is not None}
            if not acc: return None, f'operand {i}: no immediate accepted'
            m = 0
            for w in acc.values(): m |= w ^ bw
            if m == 0: return None, f'operand {i}: immediate changes nothing'
            sh = min(b for b in range(16) if m >> b & 1)
            nb = bin(m).count('1')
            if m != ((1 << nb) - 1) << sh: return None, f'operand {i}: immediate field not contiguous {m:x}'
            code_of = {v: (w >> sh) & ((1 << nb) - 1) for v, w in acc.items()}
            toks.append(imm_token(sh, nb, code_of)); mask_all |= m
        elif k in ('b10', 'b7'):
            vals = [(1 << s) for s in range(1, 14)] + [-(1 << s) for s in range(1, 14)]
            out = probe(i, vals, lambda b, v: v)
            pos = [s for s in range(1, 14) if out[1 << s] is not None]
            neg = [s for s in range(1, 14) if out[-(1 << s)] is not None]
            if not pos or not neg: return None, 'branch constants rejected'
            m = 0
            for s in pos: m |= out[1 << s] ^ bw
            osh = min(b for b in range(16) if m >> b & 1)
            width = int(k[1:])
            toks.append(f'@B{osh}:{width}:1:2' + (':1' if k == 'b10' else ''))
        else:  # memory
            fx = fixed[i]
            offs = list(range(-600, 600))
            out = probe(i, offs, lambda b, v: (v, b[1]))
            acc = {v: w for v, w in out.items() if w is not None}
            if not acc: return None, 'no memory offset accepted'
            m = 0
            for w in acc.values(): m |= w ^ bw
            if m == 0: return None, 'memory offset changes nothing'
            sh = min(b for b in range(16) if m >> b & 1)
            nb = bin(m).count('1')
            if m != ((1 << nb) - 1) << sh: return None, f'memory offset field not contiguous {m:x}'
            code_of = {v: (w >> sh) & ((1 << nb) - 1) for v, w in acc.items()}
            offtok = imm_token(sh, nb, code_of, mem=True)
            mask_all |= m
            if fx is None:
                outb = probe(i, range(32), lambda b, v: (b[0], v))
                accb = {v: w for v, w in outb.items() if w is not None}
                mb = 0
                for w in accb.values(): mb |= w ^ bw
                bsh = min(b for b in range(16) if mb >> b & 1)
                nbb = bin(mb).count('1')
                lst = {}
                for v, w in sorted(accb.items()): lst.setdefault((w >> bsh) & ((1 << nbb) - 1), v)
                if len(lst) != 1 << nbb: return None, 'base register map incomplete'
                btok = f'{bsh}:' + '.'.join(str(lst[c]) for c in range(1 << nbb))
                mask_all |= mb
            else:
                btok = f'0:{fx}'
            toks.append('@m' + btok + '/' + offtok)
    return (toks, bw & ~mask_all), None


def imm_token(sh, nb, code_of, mem=False):
    """A token for an immediate whose accepted values map to codes."""
    items = sorted(code_of.items())
    # affine unsigned: value = code << scale
    for scale in range(0, 4):
        if all(v >= 0 and v == c << scale for v, c in items) and len({c for _, c in items}) == len(items) \
           and len(items) == 1 << nb:
            return (f'{sh}:{nb}:{scale}' if mem else f'@U{sh}:{nb}:{scale}')
    # affine signed
    for scale in range(0, 4):
        ok = True
        for v, c in items:
            sv = c - (1 << nb) if c >> (nb - 1) else c
            if v != sv << scale: ok = False; break
        if ok and len(items) == 1 << nb:
            return (f'{sh}:{nb}:s{scale}' if mem else f'@S{sh}:{nb}:{scale}')
    lst = {}
    for v, c in items:
        if c in lst: raise ValueError('several values share an encoding (no range check)')
        lst[c] = v
    if len(lst) != 1 << nb: raise ValueError(f'value map incomplete: {len(lst)} of {1 << nb} codes')
    body = '.'.join(str(lst[c]) for c in range(1 << nb))
    return (f'{sh}:{nb}:z{body}' if mem else f'@Z{sh}:{nb}:{body}')


def main():
    spec, out = sys.argv[1:3]
    merge = len(sys.argv) > 3 and sys.argv[3] == '--add'
    entries = []
    for l in open(spec):
        l = l.split('#')[0].strip()
        if not l: continue
        p = l.split()
        name, sig = p[0], (p[1] if len(p) > 1 else '')
        kinds = []; fixed = []
        for t in sig.split(','):
            if t.startswith('m'):
                kinds.append('m'); fixed.append(int(t[2:]) if '@' in t else None)
            else:
                kinds.append(t); fixed.append(None)
        entries.append((name, kinds, fixed))
    lines = []; failed = []
    for name, kinds, fixed in entries:
        res = {}
        for cpu in ('mips32r2', 'mips32r6'):
            try:
                r, err = learn(cpu, name, kinds, fixed)
            except ValueError as e:
                r, err = None, str(e)
            res[cpu] = r
            if r is None and err != 'no baseline': failed.append(f'{name} ({cpu}): {err}')
        a, b = res['mips32r2'], res['mips32r6']
        def line(r, caps): return f'{name} {",".join(r[0]) or "-"} {r[1]:04x} #{caps}'
        if a and b and a == b: lines.append(line(a, 0))
        else:
            if a: lines.append(line(a, NOR6))
            if b: lines.append(line(b, R6))
    for l in open(os.path.join(HERE, 'micro16_extra.txt')):
        l = l.strip()
        if l and not l.startswith('#'): lines.append(l)
    if merge:
        old = open(out).read().split('MICRO16: &str = "\n')[1].split('\n";')[0].split('\n')
        lines = [l for l in old if l] + lines
    with open(out, 'w') as f:
        f.write('//! The 16-bit microMIPS instruction table.\n//!\n'
                '//! Generated by `tools/mips_fixtures/learn/learn16.py` from encodings learned out of LLVM.\n'
                '//! Same format as `micro.rs`.  Do not edit by hand.\n\npub const MICRO16: &str = "\n'
                + '\n'.join(sorted(dict.fromkeys(lines))) + '\n";\n')
    open(os.path.join(HERE, 'micro16_failed.txt'), 'a' if merge else 'w').write('\n'.join(failed) + '\n')
    print(len(lines), 'lines;', len(failed), 'failed')

main()

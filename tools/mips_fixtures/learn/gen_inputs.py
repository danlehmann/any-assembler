#!/usr/bin/env python3
"""gen_inputs.py SPEC... -- print candidate lines for the fixture generator from learn specs.

For every `mnemonic sig` line: the all-default form, every operand varied on its own
(registers $0/$1/$2/$31, accumulators $ac0-$ac3 and the invalid $ac4, immediates around their
boundaries), the same register in every position, and wrong operand counts."""
import sys

def imm_values(k):
    n = int(k[1:])
    if k[0] == 'u':
        v = [0, 1, (1 << n) - 1, 1 << n, -1, (1 << n) + 1]
    else:
        v = [0, 1, -1, (1 << (n - 1)) - 1, 1 << (n - 1), -(1 << (n - 1)), -(1 << (n - 1)) - 1]
    return v

def default(k, i=0):
    if k in ('g', 'c'): return '$%d' % (4 + i)
    if k == 'f': return '$f%d' % (4 + 2 * i)
    if k == 'w': return '$w%d' % (4 + i)
    if k == 'a': return '$ac1'
    if k[0] == 'u': return '1'
    if k[0] == 's': return '1' if k != 's6' else '-3'
    if k[0] == 'l' and k[1:].isdigit(): return '$w%d[1]' % (4 + i)
    if k == 'r': return '$w%d[$4]' % (4 + i)
    if k == 'k': return '$msacsr'
    if k == 'm': return '4($5)'
    if k == 'x': return '$5($6)'
    if k == 'L': return 'foo'
    raise ValueError(k)

def variants(k):
    if k == 'c': return ['$0', '$1', '$31', '$32', '$at', '$zero', '$ra', '$f4', '5']
    if k[0] == 'l' and k[1:].isdigit():
        n = int(k[1:]); return ['$w0[0]', '$w31[0]', '$w32[0]', '$4[0]', '$f4[0]', '$w4[%d]' % ((1 << n) - 1), '$w4[%d]' % (1 << n), '$w4[-1]', '$w4[$4]', '$w4', '$w4[foo]']
    if k == 'r': return ['$w0[$0]', '$w31[$31]', '$w4[$at]', '$w4[3]', '$w4[$f4]', '$w4', '$w4[$w4]', '$w32[$4]', '$4[$4]']
    if k == 'k': return ['$msair', '$msacsr', '$msaaccess', '$msasave', '$msamodify', '$msarequest', '$msamap', '$msaunmap', '$0', '$7', '$8', '$31', '$at', '$w1', '$f1', '$msaxx']
    if k == 'g': return ['$0', '$1', '$2', '$31', '$at', '$zero', '$ra', '$32', '$ac1']
    if k == 'f': return ['$f0', '$f1', '$f31', '$f32', '$4']
    if k == 'w': return ['$w0', '$w1', '$w31', '$w32', '$4', '$f4', '$31', '$at', '$w4[1]']
    if k == 'a': return ['$ac0', '$ac2', '$ac3', '$ac4', '$4', '$hi', '$lo']
    if k[0] in 'us' and k[1:].isdigit(): return [str(x) for x in imm_values(k)] + ['foo', '%lo(foo)']
    if k == 'm': return ['0($5)', '1($5)', '-1($5)', '2($5)', '4($5)', '8($5)', '16($5)', '-4($5)', '0($0)', '($5)', '$5', '0x7fff($5)', '-0x8000($5)', '0x8000($5)', '255($5)', '256($5)', '-256($5)', '-257($5)', '511($5)', '512($5)', '1023($5)', '1024($5)', '-512($5)', '-513($5)', '-1024($5)', '-1025($5)', '2047($5)', '2048($5)', '-2048($5)', '-2049($5)', 'foo($5)', '%lo(foo)($5)']
    if k == 'x': return ['$0($6)', '$5($0)', '$31($31)', '4($5)', '$5', '$5, $6']
    if k == 'L': return ['bar', 'foo+4', '4', '0', '.', '.+8', '.-8']
    raise ValueError(k)

seen = set(); out = []
def emit(l):
    if l not in seen:
        seen.add(l); out.append(l)

for spec in sys.argv[1:]:
    for l in open(spec):
        l = l.split('#')[0].strip()
        if not l: continue
        p = l.split()
        name = p[0]; sig = p[1] if len(p) > 1 else '-'
        kinds = [] if sig == '-' else sig.split(',')
        base = [default(k, i) for i, k in enumerate(kinds)]
        def line(ops): return name + (' ' + ', '.join(ops) if ops else '')
        emit(line(base))
        for i, k in enumerate(kinds):
            for v in variants(k):
                o = list(base); o[i] = v; emit(line(o))
        regs = [i for i, k in enumerate(kinds) if k in 'gcfw' and len(k) == 1]
        for r in ('$0', '$1', '$31', '$4'):
            if len(regs) > 1:
                o = list(base)
                for i in regs: o[i] = r if kinds[i] in 'gc' else (r.replace('$', '$f') if kinds[i] == 'f' else r.replace('$', '$w'))
                emit(line(o))
        if kinds:
            emit(line(base[:-1])); emit(line(base + ['1']))
        else:
            emit(name + ' 1')
print('\n'.join(out))

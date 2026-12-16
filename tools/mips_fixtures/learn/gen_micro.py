#!/usr/bin/env python3
"""gen_micro.py TABLE.txt OUT.rs [JOBS] -- learn the 32-bit microMIPS encodings from LLVM.

TABLE.txt is the base table (`cargo test --lib dump_table` with MIPS_DUMP_TABLE set).  Every
base entry whose operand letters have a learner kind is probed with `llc -mattr=+micromips`
on mips32r2 and mips32r6; the results are merged into one table whose caps say which of
the two releases (pre-R6 or R6) an encoding is for.  Entries LLVM does not have in
microMIPS mode, or whose fields could not be learned, are listed in SKIPPED.txt next to OUT.
"""
import sys, os, json, subprocess, tempfile, shutil, atexit

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

# base caps bits (src/mips/insn.rs)
M3, M64, R6, NOR6, F64, PS = 2, 16, 64, 128, 8192, 4096
ASE = 0xffff0000

KIND = {'d': 'g', 's': 'g', 't': 'g', 'v': 'g', 'D': 'f', 'S': 'f', 'T': 'f', 'R': 'f',
        'K': 'k', 'C': 'c', 'y': 'c', 'h': 'c', 'X': 'x', 'b': 'br', 'a': 'br', 'A': 'br',
        'f': 'cc', 'g': 'cc', 'z': 'z', 'P': 'u16', 'N': 'u16', 'W': 'g', 'Z': 'g', 'x': 'g', 'i': 's16', 'j': 's16', 'u': 'u16', 'm': 'm', 'n': 'm', '<': 'u16',
        'c': 'u16', 'q': 'u16', 'p': 'u16', 'o': 'u16', 'Q': 'u16', 'e': 'u16'}

CAP_NAMES = None


def sig_of(fmt):
    letters = [] if fmt == '-' else fmt.split(',')
    if any(l not in KIND for l in letters):
        return None
    return letters


def learn_all(items, out):
    import learn
    res = {}
    for key in items:
        name, fmt, cpu = key.split('|')
        letters = sig_of(fmt)
        sig = ','.join(KIND[l] for l in letters) or '-'
        attr = '+micromips,+fp64' if any(l in 'DSTR' for l in letters) else '+micromips'
        hdr = ('.set noreorder',)
        r, err = learn.learn('be32', cpu, attr, name, sig, hdr)
        if r is None and 'no negative accepted' in err:
            r, err = learn.learn('be32', cpu, attr, name, sig.replace('s16', 'u16'), hdr)
        if r is None:
            res[key] = ['FAIL', err]
        else:
            res[key] = ['OK', r[1], r[2]]
    json.dump(res, open(out, 'w'))


def fix_tokens(letters, toks):
    out = []
    for l, t in zip(letters, toks):
        if t[1] == 'B' and l in 'baA':
            shift, width, unit = t[2:].split(':')
            t = f'@B{shift}:{ {"b": 16, "a": 21, "A": 26}[l] }:{unit}'
        elif t[1] == 'F':
            t = t + ':' + l
        elif t[1] == 'G' and l in 'WZx':
            t = '@N' + t[2:]
        elif t[1] == 'V' and l == 'x':
            t = '@H' + t[2:]
        elif t[1] in 'SU' and l in 'iju' and t.endswith(':16'):
            shift = t[2:].split(':')[0]
            t = ('@Y' if t[1] == 'U' else {'i': '@I', 'j': '@P'}[l]) + shift
        elif t[1] == 'M' and l == 'm':
            b, rest = t[2:].split('/')
            osh, w, sc = rest.split(':')
            if w == '16' and sc == '0':
                t = f'@Q{b}/{osh}'
        out.append(t)
    return ','.join(out) or '-'


def main():
    if sys.argv[1] == '--worker':
        items = json.load(open(sys.argv[2]))
        learn_all(items, sys.argv[3])
        return
    table, outrs = sys.argv[1:3]
    jobs = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    entries = []
    for l in open(table):
        p = l.split()
        if len(p) != 4: continue
        name, fmt, word, caps = p[0], p[1], p[2], int(p[3])
        entries.append((name, fmt, int(word, 16), caps))
    skipped = []
    todo = {}
    for name, fmt, word, caps in entries:
        if caps & (M3 | M64 | ASE | F64 | PS):
            skipped.append(f'{name} {fmt}: 64-bit, paired-single, FR=1 or ASE entry')
            continue
        if sig_of(fmt) is None:
            skipped.append(f'{name} {fmt}: operand letter without a learner kind')
            continue
        if not caps & R6: todo[f'{name}|{fmt}|mips32r2'] = 1
        if not caps & NOR6: todo[f'{name}|{fmt}|mips32r6'] = 1
    keys = sorted(todo)
    tmp = tempfile.mkdtemp(prefix='gen_micro_'); atexit.register(shutil.rmtree, tmp, True)
    procs = []
    for j in range(jobs):
        part = keys[j::jobs]
        inp = os.path.join(tmp, f'in{j}.json'); out = os.path.join(tmp, f'out{j}.json')
        json.dump(part, open(inp, 'w'))
        procs.append((subprocess.Popen([sys.executable, os.path.abspath(__file__), '--worker', inp, out]), out))
    results = {}
    for p, out in procs:
        p.wait()
        results.update(json.load(open(out)))
    lines = []
    for name, fmt, word, caps in entries:
        if caps & (M3 | M64 | ASE | F64 | PS) or sig_of(fmt) is None: continue
        letters = sig_of(fmt)
        r2 = results.get(f'{name}|{fmt}|mips32r2'); r6 = results.get(f'{name}|{fmt}|mips32r6')
        ok2 = r2 if r2 and r2[0] == 'OK' else None
        ok6 = r6 if r6 and r6[0] == 'OK' else None
        for r, why in ((r2, 'r2'), (r6, 'r6')):
            if r and r[0] == 'FAIL' and not r[1].startswith('baseline'):
                skipped.append(f'{name} {fmt} ({why}): {r[1]}')
        base = caps & ~(R6 | NOR6)
        def line(r, c): return f'{name} {fix_tokens(letters, r[1])} {r[2]:08x} #{c}'
        if ok2 and ok6 and ok2[1:] == ok6[1:]:
            lines.append(line(ok2, base))
        else:
            if ok2: lines.append(line(ok2, base | NOR6))
            if ok6: lines.append(line(ok6, base | R6))
        if not ok2 and not ok6:
            skipped.append(f'{name} {fmt}: LLVM has no microMIPS form')
    lines = [l for l in lines if not ('@B' in l and l.split()[2] == '00000000')]
    drop = set()
    for l in open(os.path.join(HERE, 'micro_extra.txt')):
        l = l.strip()
        if l.startswith('!'): drop.add(l[1:])      # a learned line replaced by a hand-checked one
        elif l and not l.startswith('#'): lines.append(l)
    lines = [l for l in lines if l not in drop]
    lines = sorted(dict.fromkeys(lines))
    with open(outrs, 'w') as f:
        f.write('//! The 32-bit microMIPS instruction table.\n//!\n'
                '//! Generated by `tools/mips_fixtures/learn/gen_micro.py` from encodings learned out of\n'
                '//! LLVM (`learn.py`).  Each line is `name operands word caps`; operands are field tokens\n'
                '//! (see `Asm::place_field` in `matcher.rs`) and `#N` caps are numeric `insn.rs` bits.\n'
                '//! Do not edit by hand.\n\npub const MICRO: &str = "\n' + '\n'.join(lines) + '\n";\n')
    open(os.path.join(HERE, 'micro_skipped.txt'), 'w').write('\n'.join(sorted(skipped)) + '\n')
    print(len(lines), 'lines;', len(skipped), 'skipped')

main()

"""Assemble many lines with LLVM at once and return one result per line.

`run(variant, cpu, attr, lines)` returns a list with the hex bytes (no marker, no footer)
of each line, or None where LLVM rejects it.  Lines are separated by a marker word so each
line's bytes can be recovered; lines that fail are found from the error line numbers or,
when LLVM crashes, by bisection.  Used by the table learners and the fixture generator.
"""
import os, re, subprocess, tempfile, shutil, atexit

HERE = os.path.dirname(os.path.abspath(__file__))
MARK = 0xdeadbeef
_tmp = tempfile.mkdtemp(prefix='mips_lb_')
atexit.register(shutil.rmtree, _tmp, True)


def _ref(variant, cpu, attr, lines):
    p = os.path.join(_tmp, 'r.s')
    open(p, 'w').write('\n'.join(lines) + '\n')
    env = dict(os.environ)
    if attr:
        env['MIPS_FIXTURE_ATTR'] = attr
    else:
        env.pop('MIPS_FIXTURE_ATTR', None)
    return subprocess.run([os.path.join(HERE, 'llc_link.sh'), variant, cpu, p],
                          capture_output=True, text=True, env=env)


def _split(hexs, variant, micro=False):
    """Split the output hex at the marker words (found at any byte offset)."""
    le = variant.startswith('le')
    mark = MARK.to_bytes(4, 'little' if le else 'big').hex()
    out = []
    start = 0
    i = 0
    while i + 8 <= len(hexs):
        if hexs[i:i + 8] == mark:
            out.append(hexs[start:i])
            i += 8
            start = i
        else:
            i += 2
    out.append(hexs[start:])
    return out


def _find_bad(variant, cpu, attr, lines):
    if _ref(variant, cpu, attr, lines).returncode == 0:
        return []
    if len(lines) == 1:
        return [0]
    h = len(lines) // 2
    return _find_bad(variant, cpu, attr, lines[:h]) + [h + i for i in _find_bad(variant, cpu, attr, lines[h:])]


def run(variant, cpu, attr, lines, footer=(), chunk=300, header=()):
    res = [None] * len(lines)
    for c in range(0, len(lines), chunk):
        idx = list(range(c, min(len(lines), c + chunk)))
        while idx:
            body = list(header)
            for i in idx:
                body += [lines[i], '.word 0xdeadbeef']
            r = _ref(variant, cpu, attr, body + list(footer))
            if r.returncode == 0:
                hx = r.stdout.strip().split('\n')[-1]
                segs = _split(hx, variant)
                for k, i in enumerate(idx):
                    res[i] = segs[k]
                break
            errs = {int(m) for m in re.findall(r'<inline asm>:(\d+):\d+: error', r.stderr)}
            # line N of the blob is body[N-2] (the section directive is line 1)
            bad_pos = set()
            for e in errs:
                j = e - 2 - len(header)
                if 0 <= j < 2 * len(idx):
                    bad_pos.add(j // 2)
            if not bad_pos:
                bad_pos = set(_find_bad(variant, cpu, attr, [x for i in idx for x in (lines[i], '.word 0xdeadbeef')])) 
                bad_pos = {j // 2 for j in bad_pos}
                if not bad_pos:
                    raise RuntimeError('llc failed without a culprit: ' + r.stderr[:300])
            idx = [i for k, i in enumerate(idx) if k not in bad_pos]
    return res

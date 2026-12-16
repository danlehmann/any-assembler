"""dis.py -- disassemble LLVM's and our bytes so that allow-list reasons can check them.

`disassemble(variant, cpu, ext, micro, segments)` takes a list of byte strings (hex) and
returns, for each, the list of instruction texts `llvm-objdump` prints for it, normalised by
`norm`.  Every reason in `reasons.py` is a predicate over these texts, so a difference is
only explained when the bytes really are what the reason says (e.g. LLVM's bytes decode as
another instruction, or as the same instruction with a truncated offset).
"""
import os, re, subprocess, tempfile, shutil

TOOLS = None


def _tools():
    global TOOLS
    if TOOLS is None:
        sysroot = subprocess.run(['rustc', '+1.100.1', '--print', 'sysroot'], capture_output=True,
                                 text=True).stdout.strip()
        bindir = os.environ.get('LLVM_BIN', os.path.join(sysroot, 'lib/rustlib/x86_64-unknown-linux-gnu/bin'))
        lib = os.environ.get('LLVM_LIB', os.path.join(sysroot, 'lib'))
        TOOLS = (bindir, lib)
    return TOOLS


TRIPLE = {'be32': 'mips-unknown-linux-gnu', 'le32': 'mipsel-unknown-linux-gnu',
          'be64': 'mips64-unknown-linux-gnuabi64', 'le64': 'mips64el-unknown-linux-gnuabi64'}

GPR_NAMES = ['zero', 'at', 'v0', 'v1', 'a0', 'a1', 'a2', 'a3', 't0', 't1', 't2', 't3', 't4', 't5',
             't6', 't7', 's0', 's1', 's2', 's3', 's4', 's5', 's6', 's7', 't8', 't9', 'k0', 'k1',
             'gp', 'sp', 'fp', 'ra']
GPR = {n: i for i, n in enumerate(GPR_NAMES)}
GPR['s8'] = 30


def norm(text):
    """Lower-case, registers as `$N`, numbers in decimal, single spaces."""
    text = text.replace('\t', ' ').strip().lower()
    if text.startswith('<unknown>'):
        return 'unknown'
    text = text.split('#')[0].split('<')[0].strip()

    def reg(m):
        name = m.group(1)
        return '$%d' % GPR[name] if name in GPR else m.group(0)
    text = re.sub(r'\$([a-z][a-z0-9]*)', reg, text)
    text = re.sub(r'-?0x[0-9a-f]+', lambda m: str(int(m.group(0), 16)), text)
    text = re.sub(r'\s*,\s*', ',', text)
    text = re.sub(r'\s+', ' ', text)
    return text


def mnemonic(text):
    return text.split(' ')[0] if text else ''


def operands(text):
    """The numbers and registers of a normalised instruction, in order."""
    return re.findall(r'\$[a-z0-9]+|-?\d+', text.split(' ', 1)[1] if ' ' in text else '')


def disassemble(variant, cpu, ext, micro, segments):
    """`segments`: list of hex strings (bytes in memory order).  Returns a list of lists."""
    bindir, lib = _tools()
    little = variant.startswith('le')
    lines = ['.section .asmtest,"ax"']
    if micro:
        lines.append('.set micromips')
    for hx in segments:
        data = bytes.fromhex(hx)
        if micro:
            for i in range(0, len(data) - 1, 2):
                lines.append('.hword 0x%04x' % int.from_bytes(data[i:i + 2], 'little' if little else 'big'))
        else:
            for i in range(0, len(data) - 3, 4):
                lines.append('.word 0x%08x' % int.from_bytes(data[i:i + 4], 'little' if little else 'big'))
    mattr = ','.join('+' + e for e in ext.split(',') if e)
    tmp = tempfile.mkdtemp(prefix='mips_dis_')
    try:
        ll = 'target triple = "%s"\n' % TRIPLE[variant] + ''.join('module asm "%s"\n' % l.replace('"', '\\22') for l in lines)
        open(tmp + '/i.ll', 'w').write(ll)
        env = dict(os.environ, LD_LIBRARY_PATH=lib)
        limit = os.environ.get('MIPS_FIXTURE_LIMIT', '').split()
        cmd = limit + [bindir + '/llc', '-filetype=obj', '-mtriple=' + TRIPLE[variant], '-mcpu=' + cpu,
                       '-o', tmp + '/i.o', tmp + '/i.ll']
        if mattr:
            cmd.append('-mattr=' + mattr)
        r = subprocess.run(cmd, env=env, capture_output=True, text=True)
        if r.returncode:
            raise RuntimeError('disassembly input rejected: ' + r.stderr[:300])
        oc = limit + [bindir + '/llvm-objdump', '-d', '--no-show-raw-insn', '--mcpu=' + cpu, '-j', '.asmtest', tmp + '/i.o']
        if mattr:
            oc.append('--mattr=' + mattr)
        out = subprocess.run(oc, env=env, capture_output=True, text=True).stdout
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    insns = []
    cur = None
    for l in out.splitlines():
        m = re.match(r'\s*([0-9a-f]+):\s+(.*)$', l)
        if m:
            cur = int(m.group(1), 16)
            if not m.group(2).lstrip().startswith('.'):
                insns.append((cur, norm(m.group(2))))
        elif cur is not None and l.strip() and not l.strip().startswith(('.', '0', '<')) and ':' not in l:
            # An instruction printed inside `.set push` / `.set pop` lines shares the address.
            insns.append((cur, norm(l)))
    result, offset = [], 0
    for hx in segments:
        end = offset + len(hx) // 2
        result.append([t for a, t in insns if offset <= a < end])
        offset = end
    return result

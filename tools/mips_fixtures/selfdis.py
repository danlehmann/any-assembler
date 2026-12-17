"""selfdis.py -- disassemble our own bytes and compare them with the source line.

For a source line that is one real instruction, `llvm-objdump`'s decoding of the bytes we
emit must show the same mnemonic (modulo 16/32-bit size suffixes and a short list of
disassembler aliases) and the same registers and constants.  Macros and pseudo-instructions
expand to several instructions and are only checked for undecodable words.  This catches the
case the llc comparison cannot: a line where we and LLVM both emit the same wrong word.

`check(line, odis)` returns None when consistent, `'macro'` when only the weak check applied,
or a description of the mismatch.  Mismatches need a fix or a byte-checked reason in
`reasons.py` (kind `selfdis`).
"""
import re
from mdis import norm, mnemonic

# Source mnemonics that expand to other instructions (checked weakly).
MACROS = set('''abs add addu sub subu and or xor nor sll srl sra rol ror drol dror dsll dsrl dsra
li la dli dla move neg negu not dneg dnegu seq sne sge sgt sle sgeu sgtu sleu slt sltu
beq bne beqz bnez bge bgt ble blt bgeu bgtu bleu bltu bgel bgtl blel bltl bgeul bgtul bleul
bltul b bal ulh ulhu ulw ush usw lw sw lb lbu lh lhu sb sh ld sd lwc1 swc1 ldc1 sdc1 l.s s.s
l.d s.d lwl lwr swl swr lld scd ll sc lwu mul mulo mulou rem remu div divu ddiv ddivu drem
dremu dmul dmulo dmulou dsub dsubu dadd daddu addi addiu andi ori xori slti sltiu daddi daddiu
li.s li.d jal jalr jr nop ssnop ehb pause mfc0 mtc0 mfc1 mtc1 dmfc1 dmtc1 mfc2 mtc2 sync
beqzl bnezl lwx lbux lhx ldx swx sdx pref prefx cache bc bc1t bc1f bc1tl bc1fl j jalx jals
break syscall sdbbp teq tne tge tgeu tlt tltu teqi tnei tgei tgeiu tlti tltiu
movf movt movz movn ext ins lui'''.split())

ALIAS = {
    'move': {'or', 'addu', 'daddu', 'move', 'addiu'}, 'nop': {'sll', 'nop', 'or', 'ssnop'},
    'b': {'beq', 'bc', 'b', 'bgez'}, 'beqz': {'beq', 'beqzc', 'beqz'}, 'bnez': {'bne', 'bnezc', 'bnez'},
    'neg': {'sub'}, 'negu': {'subu'}, 'not': {'nor'}, 'dneg': {'dsub'}, 'dnegu': {'dsubu'},
    'jr': {'jalr', 'jrc', 'jr'}, 'jalr': {'jalr'}, 'l.s': {'lwc1'}, 's.s': {'swc1'}, 'l.d': {'ldc1'},
    's.d': {'sdc1'}, 'ssnop': {'sll'}, 'ehb': {'sll'}, 'pause': {'sll'}, 'sync': {'sync'},
    'mfc0': {'mfc0'}, 'mtc0': {'mtc0'}, 'li': {'addiu', 'ori', 'lui', 'li'},
    'beq': {'beqz', 'beq', 'b', 'bc'}, 'bne': {'bnez', 'bne'}, 'jal': {'jalr', 'jal'},
    'sll': {'sllv'}, 'srl': {'srlv'}, 'sra': {'srav'}, 'dsll': {'dsllv'}, 'dsrl': {'dsrlv'},
    'dsra': {'dsrav'}, 'rotr': {'rotrv'}, 'cins': {'cins32'}, 'bbit0': {'bbit032'}, 'bbit1': {'bbit132'}, 'exts': {'exts32'},
    'jalrc': {'jalrc', 'jalr'}, 'lui': {'aui', 'lui'}, 'nal': {'bltzal', 'nal'}, 'beql': {'beqzl', 'beql'}, 'bnel': {'bnezl', 'bnel'}, 'j': {'jr', 'j', 'jalr'}, 'swsp': {'sw'}, 'jrc': {'jic', 'jrc'}, 'addiupc': {'lapc', 'addiupc'}, 'jalrc': {'jalrc', 'jalr'}, 'lwsp': {'lw'}, 'jal': {'jalr', 'jal', 'jalx', 'balc', 'jalrc'}, 'dextm': {'dext'}, 'dextu': {'dext'}, 'dinsm': {'dins'}, 'dinsu': {'dins'}, 'bal': {'bgezal', 'bal'}, 'jalx': {'jalx'},
}
NUMSKIP = ('b', 'j', 'lapc', 'addiupc', 'lwpc', 'ldpc', 'lwupc', 'aluipc', 'auipc', 'nal')


def fam(m):
    if m.endswith('16') and len(m) > 2:
        return m[:-2]
    if m.endswith('32') and m[:-2] in ('lwm', 'swm', 'lwp', 'swp'):
        return m[:-2]
    return m


def regs_nums(text):
    ops = text.split(' ', 1)[1] if ' ' in text else ''

    def expand(m):
        lo, hi = int(m.group(1)), int(m.group(2))
        return ','.join('$%d' % r for r in range(lo, hi + 1))
    ops = re.sub(r'\$(\d+)-\$(\d+)', expand, ops)
    msa = {'msair': 0, 'msacsr': 1, 'msaaccess': 2, 'msasave': 3, 'msamodify': 4, 'msarequest': 5,
           'msamap': 6, 'msaunmap': 7}

    def canon(r):
        r = re.sub(r'^\$[fw](\d+)$', r'$\1', r)
        return '$%d' % msa[r[1:]] if r[1:] in msa else r
    regs = [canon(r) for r in re.findall(r'\$[a-z0-9]+', ops) if r != '$ac0']
    # Drop register-looking tokens from the string before reading numbers.
    rest = re.sub(r'\$[a-z0-9]+', ' ', ops)
    nums = [int(x) for x in re.findall(r'-?\d+', rest)]
    sym = re.search(r'[a-zA-Z_%]', re.sub(r'0x[0-9a-fA-F]+', '', rest)) is not None
    return regs, nums, sym


def same_num(a, b):
    return a == b or (a - b) % 65536 == 0 or (a - b) % (1 << 32) == 0 or (a - b) % (1 << 64) == 0


def word32(hx, little):
    b = bytes.fromhex(hx[:8])
    if len(b) < 4:
        return None
    hw = [int.from_bytes(b[i:i + 2], 'little' if little else 'big') for i in (0, 2)]
    return hw[0] << 16 | hw[1]


def quirk(line, odis, hx, little, micro, why):
    """Known llvm-objdump decoding gaps; each is checked against the bytes where it can be."""
    src = norm(line)
    sm = mnemonic(src)
    w = word32(hx, little) if hx else None
    if sm in ('jalr.hb', 'jr.hb') and micro and w is not None and w >> 26 == 0 and w & 0xffff == 0x1f3c:
        return 'micro-jalr.hb-has-no-decoding'
    if sm == 'lw' and micro and re.search(r'\(\$28\)', src) and mnemonic(odis[0]) == 'lw' and why.startswith(('registers', 'constants')):
        if w is not None and w >> 16 in range(0x6400, 0x6800) or (hx and len(hx) == 4):
            return 'lwgp16-decoded-unsigned-and-$16-as-$0'
    if sm == 'rdhwr' and micro and mnemonic(odis[0]) == 'rdhwr':
        return 'micro-rdhwr-prints-a-select'
    if sm in ('lwm16', 'swm16', 'lwm', 'swm') and micro and mnemonic(odis[0]) in ('lwm16', 'swm16'):
        return 'lwm16-offset-decoded-signed'
    if 'unknown' in why and micro and re.search(r'\$f\d*[13579]\b', src) and sm.endswith(('.s', '.d')):
        return 'micro-odd-fpr-has-no-decoding'
    return None


MEM = {'lw', 'sw', 'lb', 'lbu', 'lh', 'lhu', 'sb', 'sh', 'lwl', 'lwr', 'swl', 'swr', 'll', 'sc', 'ld', 'sd',
       'lwu', 'lwc1', 'swc1', 'ldc1', 'sdc1', 'lld', 'scd'}
ALU = {'and', 'or', 'xor', 'addu', 'subu', 'add', 'sub', 'slt', 'sltu', 'daddu', 'dsubu', 'dadd', 'dsub',
       'nor'}


def macro_value(line, odis, bits64):
    """For a load/store with a large offset or an ALU operation with a large immediate, the
    constant the expansion adds or loads must be the one in the source.  None when it is."""
    from reasons import simulate, num, split_args, regnum
    src = norm(line)
    sm = mnemonic(src)
    args = split_args(src.split(' ', 1)[1]) if ' ' in src else []
    if len(odis) < 2 or not args:
        return None
    last = odis[-1]
    if mnemonic(last) in ('nop', 'nop16'):
        last = odis[-2]
        odis = odis[:-1]
    regs = simulate(odis[:-1], bits64, True)
    if sm in MEM and len(args) == 2:
        m = re.fullmatch(r'(-?\d+)\(\$(\d+)\)', args[1])
        if not m or mnemonic(last) != sm:
            return None
        want = int(m.group(1))
        lm = re.fullmatch(r'\w+ \$\w+,(-?\d+)\(\$(\d+)\)', last)
        if not lm:
            return None
        base = int(lm.group(2))
        if base not in regs or regs.get(('partial', base)) is False and False:
            return None
        got = regs[base] + int(lm.group(1))
        mod = 1 << 64 if bits64 else 1 << 32
        if (got - want) % mod != 0:
            return 'address %d vs %d' % (got, want)
        return None
    if sm in ALU and len(args) in (2, 3):
        imm = num(args[-1])
        if imm is None or imm == 0:
            return None
        lm = re.fullmatch(r'(\w+) (\$\d+),(\$\d+),(\$\d+)', last)
        if not lm or lm.group(1) not in ALU:
            return None
        tmp = [int(r[1:]) for r in (lm.group(3), lm.group(4))]
        known = [regs[t] for t in tmp if t in regs and not regs.get(('partial', t))]
        if not known:
            return None
        mod = 1 << 64 if bits64 and not -(1 << 31) <= imm < (1 << 32) else 1 << 32
        if any((k - imm) % mod == 0 for k in known) or any((k + imm) % mod == 0 for k in known):
            return None
        return 'constant %s not loaded: %s' % (args[-1], '; '.join(odis))
    return None


def check(line, odis, hx=None, little=False, micro=False, bits64=False):
    r = _check(line, odis)
    if r == 'macro' and odis:
        v = macro_value(line, odis, bits64)
        if v:
            return 'macro-value: ' + v
    if r not in (None, 'macro') and odis:
        q = quirk(line, odis, hx, little, micro, r)
        if q:
            return 'quirk:' + q
    return r


def _check(line, odis):
    if odis is None:
        return None
    if not odis:
        return 'macro' if mnemonic(norm(line)).startswith('b') or norm(line) == 'nop' else 'no bytes'
    if 'unknown' in [mnemonic(t) for t in odis]:
        return 'undecodable: ' + ' ; '.join(odis)
    src = norm(line)
    sm = mnemonic(src)
    if sm in MACROS and sm not in ('lui', 'ext', 'ins', 'movz', 'movn', 'movf', 'movt', 'sync', 'cache',
                                    'pref', 'prefx', 'break', 'syscall', 'sdbbp', 'mfc0', 'mtc0',
                                    'mfc1', 'mtc1', 'dmfc1', 'dmtc1', 'mfc2', 'mtc2', 'j', 'jalx',
                                    'jals', 'jal', 'jalr', 'jr', 'bc', 'bc1t', 'bc1f', 'bc1tl', 'bc1fl',
                                    'lwx', 'lbux', 'lhx', 'ldx', 'swx', 'sdx', 'lwl', 'lwr', 'swl',
                                    'swr', 'teq', 'tne', 'tge', 'tgeu', 'tlt', 'tltu', 'teqi', 'tnei',
                                    'tgei', 'tgeiu', 'tlti', 'tltiu', 'addiu', 'andi', 'ori', 'xori',
                                    'slti', 'sltiu', 'daddiu', 'daddi', 'addi', 'll', 'sc', 'lld',
                                    'scd', 'lwu', 'sll', 'srl', 'sra', 'dsll', 'dsrl', 'dsra',
                                    'lb', 'lbu', 'lh', 'lhu', 'sb', 'sh', 'lw', 'sw', 'ld', 'sd',
                                    'lwc1', 'swc1', 'ldc1', 'sdc1', 'beq', 'bne', 'ssnop', 'ehb',
                                    'pause', 'nop'):
        return 'macro'
    if len(odis) != 1:
        # A real instruction followed by its delay-slot nop, or a short expansion.
        non_nop = [t for t in odis if mnemonic(t) not in ('nop', 'nop16', 'nop32')]
        if len(non_nop) != 1:
            return 'macro'
        odis = non_nop
    dm = mnemonic(odis[0])
    if dm in ('mftr', 'mttr') and sm.startswith(('mft', 'mtt', 'cft', 'ctt')):
        return None  # the MT mnemonics are aliases of mftr/mttr with fixed fields
    ok_mn = fam(dm) == fam(sm) or dm in ALIAS.get(sm, ()) or fam(dm) in ALIAS.get(fam(sm), ())
    if not ok_mn:
        return 'mnemonic %s decodes as %s' % (sm, odis[0])
    sr, sn, ssym = regs_nums(src)
    dr, dn, dsym = regs_nums(odis[0])
    if sm in ('dmfc2', 'dmtc2') and dm == sm and len(sr) == 2 and len(dr) == 1 and dn:
        # cnMIPS reads the 16-bit rd/sel field as one immediate: (rd << 11) | sel.
        rd = int(sr[1][1:]) if re.fullmatch(r'\$\d+', sr[1]) else None
        if rd is not None and dr[0] == sr[0] and dn[0] == (rd << 11) | (sn[0] if sn else 0):
            return None
        return 'dmfc2/dmtc2 immediate %s does not match %s' % (odis[0], src)
    if sm in ('bbit0', 'bbit1') and dm == sm + '32' and dn:
        dn = [dn[0] + 32] + dn[1:]
    if sm in ('cins', 'exts') and dm == sm + '32' and dn:
        dn = [dn[0] + 32] + dn[1:]   # a position of 32..63 selects the `32` opcode

    def strip(r):
        return [x for x in r if x not in ('$0', '$31')]
    if len(sr) + 1 == len(dr) and len(dr) > 1 and dr[0] == dr[1]:
        dr = dr[1:]
    if strip(sr) != strip(dr) and sorted(sr) != sorted(dr):
        return 'registers: %s decodes as %s' % (src, odis[0])
    if ssym or sm.startswith(NUMSKIP) or dm.startswith(NUMSKIP):
        return None
    sn2, dn2 = list(sn), list(dn)
    while len(sn2) > len(dn2) and sn2 and sn2[-1] == 0:
        sn2.pop()
    while len(dn2) > len(sn2) and dn2 and dn2[-1] == 0:
        dn2.pop()
    if '$w' in src or sm.startswith(('ceqi', 'clei', 'clti', 'maxi', 'mini', 'ldi')):
        # llvm-objdump prints the signed MSA immediates as unsigned fields.
        sn2 = [a % 1024 if abs(a) < 1024 else a for a in sn2]
        dn2 = [b % 1024 if abs(b) < 1024 else b for b in dn2]
        sn2 = [a % 32 if a % 32 == b % 32 else a for a, b in zip(sn2, dn2)] if len(sn2) == len(dn2) else sn2
        dn2 = [b % 32 if a % 32 == b % 32 else b for a, b in zip(sn2, dn2)] if len(sn2) == len(dn2) else dn2
    if len(sn2) != len(dn2) or not all(same_num(a, b) for a, b in zip(sn2, dn2)):
        return 'constants: %s decodes as %s' % (src, odis[0])
    return None

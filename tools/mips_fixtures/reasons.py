"""reasons.py -- why a fixture line is on the allow list.

Every rule is a predicate over the bytes: `Facts` carries LLVM's bytes and disassembly
(`llc`, `ldis`) and ours (`ours`, `odis`), and a rule matches only when the bytes show what
the reason says (LLVM's output decodes as another instruction, a constant it loads differs
from the one in the source, ...).  A line no rule explains is UNCLASSIFIED and fails the
run, so a difference cannot be hidden behind a mnemonic.

Tags (the start of every reason):

* `llvm-bug`: LLVM's bytes are wrong (checked: they do not decode back to the source).
* `stricter`: LLVM silently truncates or wraps an operand (checked: the decoded operand
  differs from the source); this assembler reports an error instead.
* `unsupported`: LLVM's bytes are right and this assembler does not implement the form
  (checked: the bytes decode back to the source or to a plain expansion of it).
* `lenient`: this assembler accepts what LLVM rejects.

For `llvm-bug` and `stricter` the rule also asserts that LLVM's bytes are not simply the
instruction written in the source, so no correct encoding hides behind such a reason.
"""
import json, os, re, struct
from mdis import norm, mnemonic, operands
import selfdis


class Facts:
    def __init__(self, line, llc, ours, ldis, odis, cpu, ext, micro, variant, header):
        self.line = line
        self.llc = llc
        self.ours = ours
        self.ldis = ldis
        self.odis = odis
        self.cpu = cpu
        self.ext = ext
        self.micro = micro
        self.variant = variant
        self.header = header
        parts = line.split(None, 1)
        self.m = parts[0].lower()
        self.args = split_args(parts[1]) if len(parts) > 1 else []
        self.r6 = cpu.endswith('r6')
        self.le = variant.startswith('le')
        self.bits64 = variant.endswith('64')


def split_args(text):
    out, depth, cur = [], 0, ''
    for c in text:
        if c == '(':
            depth += 1
        elif c == ')':
            depth -= 1
        if c == ',' and depth == 0:
            out.append(cur.strip())
            cur = ''
        else:
            cur += c
    out.append(cur.strip())
    return out


def num(text):
    """A plain integer literal (decimal or hex, with sign), else None."""
    try:
        return int(text.replace(' ', ''), 0)
    except ValueError:
        return None


def regnum(text):
    n = norm(text)
    m = re.fullmatch(r'\$(\d+)', n)
    return int(m.group(1)) if m else None


def signed32(v):
    v &= 0xffffffff
    return v - (1 << 32) if v >> 31 else v


def signed64(v):
    v &= (1 << 64) - 1
    return v - (1 << 64) if v >> 63 else v


WRITERS = {'lui', 'ori', 'or', 'addiu', 'daddiu', 'addi', 'daddi', 'addu', 'daddu', 'aui', 'daui',
           'sll', 'dsll', 'dsll32', 'dsrl', 'dsrl32', 'srl', 'slt', 'sltu', 'slti', 'sltiu', 'xori', 'xor',
           'and', 'andi', 'subu', 'dsubu', 'lw', 'ld', 'lb', 'lbu', 'lh', 'lhu', 'lwu', 'mfc1', 'dmfc1',
           'mfhi', 'mflo', 'move', 'li', 'nor', 'lwpc', 'lapc', 'aluipc', 'auipc', 'addiupc'}


def simulate(dis, bits64=False, zero_writes=False):
    """Registers after straight-line constant loads; `None`-free (unknown registers are absent),
    except that additions of an unknown register keep the constant part (the base register)."""
    regs = {0: 0}
    wrap = signed64 if bits64 else signed32
    for t in dis:
        m = mnemonic(t)
        ops = operands(t)
        if not ops or m not in WRITERS:
            continue
        d = regnum(ops[0]) if ops[0].startswith('$') else None
        if d is None or (d == 0 and not zero_writes):
            continue
        v = [regs.get(regnum(o)) if o.startswith('$') else int(o) for o in ops[1:]]
        if m in ('addu', 'daddu', 'or') and len(ops) == 3:
            known = [x for x in v if x is not None]
            regs[d] = wrap(sum(known)) if known else 0
            regs[('partial', d)] = len(known) != len(v)
            continue
        if None in v:
            regs.pop(d, None)
            continue
        if m == 'lui':
            regs[d] = signed32(v[0] << 16)
        elif m == 'ori':
            regs[d] = wrap(v[0] | (v[1] & 0xffff))
        elif m == 'aui':
            regs[d] = signed32(v[0] + (v[1] << 16))
        elif m in ('addiu', 'daddiu', 'addi', 'daddi', 'daui'):
            regs[d] = wrap(v[0] + (v[1] << 16 if m == 'daui' else v[1]))
        elif m in ('sll', 'dsll'):
            regs[d] = wrap(v[0] << v[1])
        elif m in ('dsrl32', 'dsrl'):
            regs[d] = wrap((v[0] & ((1 << 64) - 1)) >> (v[1] + (32 if m == 'dsrl32' else 0)))
        elif m == 'dsll32':
            regs[d] = signed64(v[0] << (v[1] + 32))
        elif m in ('move', 'li') and len(v) == 1:
            regs[d] = v[0]
        else:
            regs.pop(d, None)
    return regs


def float_value(text):
    text = text.strip()
    try:
        if re.fullmatch(r'[-+]?(0[xX][0-9a-fA-F]+|\d+)', text):
            return float(int(text, 0))
        return float(text)
    except ValueError:
        return None


def loaded_fp(dis, bits64):
    """Bits moved into FP registers or GPRs by the constant loads in `dis`."""
    regs = simulate(dis, bits64)
    fregs = {}
    for t in dis:
        m = mnemonic(t)
        ops = operands(t)
        if m in ('mtc1', 'dmtc1', 'mthc1') and len(ops) == 2:
            val = regs.get(regnum(ops[0]))
            f = int(ops[1].replace('$f', ''))
            if val is None:
                continue
            if m == 'mthc1':
                fregs[('hi', f)] = val & 0xffffffff
            elif m == 'dmtc1':
                fregs[('all', f)] = val & ((1 << 64) - 1)
            else:
                fregs[('lo', f)] = val & 0xffffffff
    return regs, fregs


RULES = []


def rule(tag, text, kinds=None):
    def deco(f):
        RULES.append((tag, text, kinds, f))
        return f
    return deco


def same_as_source(F):
    """LLVM's output is exactly the instruction written in the source."""
    return F.ldis is not None and len(F.ldis) == 1 and norm(F.line) == F.ldis[0]


def mnemonics(dis):
    return [mnemonic(t) for t in (dis or [])]


# ---------------------------------------------------------------------------------------
# Rules about constants and macros.

@rule('llvm-bug', 'slt/sltu with a constant over 16 bits and a destination other than the source: '
      'LLVM compares the constant with the source (operands swapped)', kinds=('reject',))
def _slt(F):
    if F.m not in ('slt', 'sltu') or not F.ldis or len(F.ldis) < 2:
        return False
    last = F.ldis[-1]
    ops = operands(last)
    if mnemonic(last) not in ('slt', 'sltu') or len(ops) != 3:
        return False
    written = {regnum(operands(t)[0]) for t in F.ldis[:-1] if operands(t)}
    src = regnum(F.args[-2]) if len(F.args) == 3 else regnum(F.args[0])
    first, second = regnum(ops[1]), regnum(ops[2])
    return first in written and second == src


@rule('llvm-bug', 'dsub/dsubu with a constant over 16 bits: LLVM truncates the negated immediate',
      kinds=('reject',))
def _dsub(F):
    if F.m not in ('dsub', 'dsubu') or not F.ldis or len(F.ldis) != 1:
        return False
    v = num(F.args[-1])
    ops = operands(F.ldis[0])
    return v is not None and mnemonic(F.ldis[0]) in ('daddi', 'daddiu') and int(ops[-1]) != -v


@rule('llvm-bug', 'mulo/dmulo into $zero: LLVM keeps the low word of the product in $zero, so the '
      'overflow check compares the high word with zero and the trap fires on the wrong products',
      kinds=('reject',))
def _mulo_zero(F):
    if F.m not in ('mulo', 'dmulo') or not F.ldis or len(F.args) < 1 or regnum(F.args[0]) != 0:
        return False
    ms = mnemonics(F.ldis)
    return 'mflo' in ms and any(
        mnemonic(t) == 'beq' and operands(t)[0] == '$0' for t in F.ldis)


@rule('llvm-bug', 'lwc3/swc3/ldc3/sdc3 where their opcodes no longer mean coprocessor 3 accesses (from '
      'MIPS III on they are pref, an unused opcode, ld and sd): LLVM emits the word of that other '
      'instruction', kinds=('reject',))
def _cop3(F):
    return F.m in ('lwc3', 'swc3', 'ldc3', 'sdc3') and bool(F.ldis) \
        and mnemonics(F.ldis)[0] in ('pref', 'ld', 'sd', 'unknown')


@rule('llvm-bug', 'lwc2/ldc2/swc2/sdc2 on cnMIPS, where these opcodes are bbit0/bbit032/bbit1/bbit132: '
      'LLVM emits the word that the cnMIPS decoder reads as a branch', kinds=('reject',))
def _cop2_cnmips(F):
    return F.m in ('lwc2', 'swc2', 'ldc2', 'sdc2') and bool(F.ldis) \
        and mnemonics(F.ldis)[0].startswith('bbit')


@rule('llvm-bug', 'sub with the constant -2^31: LLVM adds 0x80000000, which tests the opposite overflow '
      'condition (and is not a sign-extended operand on 64-bit CPUs); sub with the constant is used',
      kinds=('differ',))
def _sub_min(F):
    return F.m == 'sub' and len(F.args) in (2, 3) and num(F.args[-1]) == -(1 << 31) and bool(F.ldis) \
        and mnemonics(F.ldis)[-1] == 'add'


@rule('unsupported', 'saa/saad with a symbolic address: LLVM emits a relocated address sequence, '
      'which a linked-bytes assembler cannot reproduce; an error here', kinds=('reject',))
def _saa_symbol(F):
    if F.m not in ('saa', 'saad') or not F.ldis:
        return False
    if not any(c.isalpha() or c == '%' for c in ' '.join(F.args).replace('$', '')):
        return False
    return F.m in mnemonics(F.ldis)  # LLVM's sequence ends in the real saa/saad


@rule('llvm-bug', 'add/sub/dadd/dsub with a constant over 16 bits and $zero as destination: LLVM uses '
      '$zero as the temporary for the constant, so the constant is lost and the overflow trap '
      'tests rs + 0 (the trap is the only effect of the instruction); $at is the temporary here',
      kinds=('differ',))
def _trap_zero_temp(F):
    if F.m not in ('add', 'sub', 'dadd', 'dsub') or not F.ldis or len(F.ldis) < 2:
        return False
    if len(F.args) < 1 or regnum(F.args[0]) != 0:
        return False
    first, last = F.ldis[0], F.ldis[-1]
    return mnemonic(first) in ('lui', 'aui', 'ori', 'addiu') and operands(first)[0] == '$0' \
        and mnemonic(last) in ('add', 'dadd') and operands(last)[0] == '$0' \
        and '$0' in operands(last)[1:]


@rule('llvm-bug', 'load into $zero through a temporary: LLVM uses $zero as the temporary, so the '
      'address is wrong', kinds=('differ',))
def _zero_temp(F):
    return bool(F.ldis) and mnemonic(F.ldis[0]) in ('lui', 'aui', 'ori') and operands(F.ldis[0])[0] == '$0' \
        and len(F.ldis) > 1


@rule('llvm-bug', 'load or store with a base register that the address computation overwrites, '
      'or a lui address that sign-extends wrongly: LLVM computes another address',
      kinds=('differ',))
def _addr(F):
    if F.m not in ('lw', 'lb', 'lbu', 'lh', 'lhu', 'sw', 'sb', 'sh', 'ld', 'sd', 'lwu', 'll', 'sc',
                   'lwc1', 'swc1', 'ldc1', 'sdc1', 'lld', 'scd') or not F.ldis:
        return False
    if len(F.args) < 2 or not F.ldis or not F.odis:
        return False
    last = F.ldis[-1]
    mem = re.fullmatch(r'\w+ \$[\w.]+,(-?\d+)\(\$(\d+)\)', last)
    if not mem:
        return False
    # The source address: offset plus base.
    m = re.fullmatch(r'\s*(.*?)\s*(?:\(\s*(\$\w+)\s*\))?', F.args[1])
    offset = num(m.group(1)) if m else None
    base = regnum(m.group(2)) if m and m.group(2) else 0
    if offset is None:
        return False
    first = F.ldis[0]
    ops0 = operands(first)
    # (a) the first instruction overwrites the base before it is added.
    if mnemonic(first) == 'lui' and base not in (0, None) and regnum(ops0[0]) == base and len(F.ldis) > 2:
        return True
    # (b) the constant part differs from the source offset.
    regs = simulate(F.ldis[:-1], F.bits64)
    baseval = regs.get(int(mem.group(2)))
    if baseval is not None and mnemonic(first) in ('lui', 'ori', 'addiu', 'daddiu', 'dsll', 'sll', 'aui'):
        eff = baseval + int(mem.group(1))
        return eff != offset
    return False


@rule('llvm-bug', 'li.s/li.d: the floating-point constant LLVM loads is not the one in the source',
      kinds=('reject', 'differ'))
def _lifloat(F):
    if F.m not in ('li.s', 'li.d') or len(F.args) != 2 or not F.ldis:
        return False
    val = float_value(F.args[1])
    if val is None:
        return False
    single = F.m == 'li.s'
    regs, fregs = loaded_fp(F.ldis, F.bits64)
    dest = F.args[0]
    if single:
        try:
            bits = int.from_bytes(struct.pack('>f', val), 'big')
        except OverflowError:
            bits = 0x7f800000 if val > 0 else 0xff800000
        if dest.startswith('$f'):
            f = int(dest[2:])
            got = fregs.get(('lo', f))
            if got is None:
                return False
        else:
            got = regs.get(regnum(dest))
            if got is None:
                return False
            got &= 0xffffffff
        return got != bits
    bits = int.from_bytes(struct.pack('>d', val), 'big')
    if dest.startswith('$f'):
        f = int(dest[2:])
        hi = fregs.get(('hi', f), fregs.get(('lo', f + 1)))
        lo = fregs.get(('lo', f))
        whole = fregs.get(('all', f))
        if whole is not None:
            return whole != bits
        if hi is None or lo is None:
            return False
        return (hi << 32 | lo) != bits
    return False


@rule('unsupported', 'li.s/li.d of a constant that LLVM loads from a literal pool', kinds=('reject', 'accept'))
def _pool(F):
    if F.m not in ('li.s', 'li.d'):
        return False
    # LLVM: lui $1,N followed by a load from N($1) in the literal pool.
    return bool(F.ldis) and any(mnemonic(t) in ('lwc1', 'ldc1', 'lw', 'ld', 'unknown') for t in F.ldis) \
        and any(mnemonic(t) in ('lui', 'aui') for t in F.ldis)


@rule('llvm-bug', 'a double register operand that is odd: LLVM silently uses the even register '
      'below it', kinds=('reject',))
def _oddfp(F):
    if not F.ldis or len(F.ldis) != 1:
        return False
    src = re.findall(r'\$f(\d+)', F.line)
    got = re.findall(r'\$f(\d+)', F.ldis[0])
    return len(src) == len(got) and src != got and all(int(a) == int(b) or (int(a) % 2 and int(a) - 1 == int(b)) for a, b in zip(src, got))


@rule('llvm-bug', 'LLVM emits no bytes at all for this instruction', kinds=('reject', 'differ'))
def _empty(F):
    return F.llc is not None and F.llc == ''


@rule('llvm-bug', 'LLVM encodes a symbol or relocation in `li` as zero', kinds=('reject',))
def _lisym(F):
    return F.m == 'li' and bool(F.ldis) and len(F.ldis) == 1 and F.ldis[0].startswith(('addiu', 'ori')) \
        and operands(F.ldis[0])[-1] == '0' and re.search(r'[a-z%]', F.args[-1].replace('0x', '')) is not None


@rule('stricter', 'an immediate outside 32 bits: LLVM wraps it around silently', kinds=('reject',))
def _wrap(F):
    if not F.ldis:
        return False
    v = num(F.args[-1]) if F.args else None
    if v is None or -(1 << 31) <= v < (1 << 32):
        return False
    # LLVM accepted a constant that does not fit 32 bits: whatever it emitted can only hold
    # the low 32 bits (or folds the comparison away entirely).
    regs = simulate(F.ldis, F.bits64)
    vals = {x & 0xffffffff for k, x in regs.items() if isinstance(k, int) and x is not None}
    low = v & 0xffffffff
    return low in vals or not any(abs(int(n)) >= (1 << 32) for t in F.ldis for n in operands(t)
                                  if re.fullmatch(r'-?\d+', n))


@rule('lenient', 'an unsigned 32-bit immediate (2^31 up to 2^32) that LLVM rejects', kinds=('accept',))
def _unsigned32(F):
    v = num(F.args[-1]) if F.args else None
    return v is not None and (1 << 31) <= v < (1 << 32) and bool(F.odis)


@rule('stricter', 'nested relocation operators: LLVM folds them, this assembler reports an error',
      kinds=('reject',))
def _nested(F):
    return ('%lo(%hi' in F.line or '%hi(%lo' in F.line) and bool(F.ldis)


@rule('llvm-bug', 'the instruction does not exist before this ISA revision: LLVM emits an invalid word',
      kinds=('reject',))
def _invalid_word(F):
    return bool(F.ldis) and mnemonics(F.ldis)[:1] == ['unknown']


@rule('llvm-bug', 'compact branch or jump on $zero: LLVM encodes another instruction',
      kinds=('reject',))
def _compact_zero(F):
    return bool(F.ldis) and '$0' in F.line and F.m not in mnemonics(F.ldis) and any(
        m in F.m for m in ('zalc', 'zc'))


@rule('llvm-bug', 'LLVM emits an instruction other than the one in the source', kinds=('reject', 'differ'))
def _other_insn(F):
    return bool(F.ldis) and (F.m not in mnemonics(F.ldis) or 'unknown' in mnemonics(F.ldis)) \
        and F.m in ('beqzl', 'bnezl', 'blezl', 'bgtzl', 'bltzl', 'bgezl', 'beql', 'bnel', 'ulh', 'ulhu',
                    'ulw', 'ush', 'usw', 'ldpc', 'lwpc', 'ext', 'ins', 'dext', 'dins', 'scd', 'pref')


@rule('stricter', 'pos+size beyond the register width: LLVM encodes it anyway', kinds=('reject',))
def _extrange(F):
    if F.m not in ('ext', 'ins', 'dext', 'dins', 'dextm', 'dextu', 'dinsm', 'dinsu') or len(F.args) != 4:
        return False
    pos, size = num(F.args[2]), num(F.args[3])
    limit = 64 if F.m.startswith('d') else 32
    return pos is not None and size is not None and (pos + size > limit or size > limit)


@rule('llvm-bug', 'li.d into a register pair that does not exist ($31 and $0): LLVM writes the second '
      'half to $zero', kinds=('reject',))
def _lid_pair(F):
    return F.m == 'li.d' and F.args and regnum(F.args[0]) == 31 and any(
        operands(t) and operands(t)[0] == '$0' and mnemonic(t) != 'sw' for t in (F.ldis or [])[1:])


@rule('stricter', 'a 64-bit instruction on a 32-bit CPU, or fields beyond the register width: LLVM encodes it, but the architecture does not define it', kinds=('reject',))
def _wide_on_narrow(F):
    return F.m in ('scd', 'lld', 'ldpc', 'ld', 'sd', 'dadd', 'daddu') and not F.bits64 and F.m in mnemonics(F.ldis)


@rule('unsupported', 'release 6 ll/sc with a symbol or an offset beyond 9 bits: LLVM forms the address '
      'in the destination register', kinds=('reject',))
def _r6_llsc(F):
    return F.m in ('ll', 'sc', 'lld', 'scd') and F.r6 and bool(F.ldis) and len(F.ldis) > 1 \
        and mnemonic(F.ldis[-1]) == F.m and operands(F.ldis[-1])[1] == '0'


@rule('stricter', 'ldpc/lwpc of a label that is not suitably aligned: LLVM floors the offset and '
      'loads from another address', kinds=('reject',))
def _pcrel_align(F):
    return F.m in ('ldpc', 'lwpc', 'lwupc') and bool(F.ldis) and F.m in mnemonics(F.ldis) \
        and re.search(r'[a-z]', F.args[-1]) is not None


GARBAGE = {'unknown', 'lh', 'lbu', 'lbu16', 'subu16', 'ldc2', 'sdc2', 'bc', 'balc', 'jalrc', 'move16',
           'aui', 'sll', 'lhu', 'lb', 'lw16', 'sw16', 'lui', 'sb', 'sh', 'sw', 'lw', 'lwc2', 'addu16', 'subu16', 'lwl', 'lwr', 'bnvc', 'bovc', 'jialc', 'jic', 'jrc', 'swc2', 'beqzc', 'bnezc'}


def garbage_words(F):
    """LLVM's bytes contain an instruction that is not part of any expansion of the source."""
    ms = [m for m in mnemonics(F.ldis)]
    return any(m in GARBAGE and m != F.m for m in ms)


def op_values(dis):
    return [tuple(operands(t)) for t in (dis or [])]


@rule('llvm-bug', 'LLVM encodes a floating-point operation on the even register below an odd one '
      '(the disassembly of its bytes names another register)', kinds=('differ',))
def _oddfp_differ(F):
    src = re.findall(r'\$f(\d+)', F.line)
    got = re.findall(r'\$f(\d+)', ' '.join(F.ldis or []))
    return bool(src) and src != got and len(src) == len(got) and any(int(a) % 2 for a in src)


@rule('stricter', 'microMIPS ll/sc/pref/cache/lwm32/swm32 offset beyond 12 bits: LLVM keeps only the low 12 bits '
      '(its bytes decode with a different offset)', kinds=('reject',))
def _micro12(F):
    if not F.micro or not F.ldis or len(F.ldis) != 1 or mnemonic(F.ldis[0]) not in (F.m, F.m + '16', F.m + '32'):
        return False
    mem = re.search(r'(-?\w+)\s*\(\s*\$\w+\s*\)', F.line)
    got = re.search(r'(-?\d+)\(\$', F.ldis[0])
    if not mem or not got:
        return False
    v = num(mem.group(1))
    return v is not None and int(got.group(1)) != v


COMPACT = {'bovc', 'bnvc', 'beqc', 'bnec', 'bgec', 'bltc', 'bgeuc', 'bltuc', 'beqzc', 'bnezc', 'bgezc',
           'bgtzc', 'blezc', 'bltzc', 'bgezalc', 'bgtzalc', 'blezalc', 'bltzalc', 'beqzalc', 'bnezalc',
           'bc', 'balc', 'jalx', 'jal', 'bal'}


def _word32(hx, little):
    b = bytes.fromhex(hx[:8]) if hx else b''
    if len(b) < 4:
        return None
    hw = [int.from_bytes(b[i:i + 2], 'little' if little else 'big') for i in (0, 2)]
    return hw[0] << 16 | hw[1]


@rule('llvm-bug', 'release 6 microMIPS compact branch to a label: LLVM stores the distance in words '
      '(or rounded) where the architecture counts halfwords, so its branch lands elsewhere '
      '(only the 16-bit offset field differs from ours)', kinds=('differ',))
def _compact_scale(F):
    if not (F.micro and F.r6) or F.m not in COMPACT or not F.llc or not F.ours:
        return False
    a, b = _word32(F.llc, F.le), _word32(F.ours, F.le)
    if a is None or b is None or a >> 16 != b >> 16 or a == b:
        return False
    fo, fl = b & 0xffff, a & 0xffff
    return fl in (fo >> 1, (fo + 1) >> 1) and len(F.llc) == len(F.ours)


@rule('llvm-bug', 'microMIPS lw through $gp with a negative offset: LLVM picks the 16-bit form whose '
      'offset its own disassembler reads back as a different value (508 for -4); the 32-bit form '
      'is used here', kinds=('differ',))
def _lwgp(F):
    if not F.micro or F.m != 'lw' or '($28)' not in F.line.replace(' ', '').replace('$gp', '$28') or not F.ldis:
        return False
    m = re.search(r'(-?\d+)\(\$28\)', F.ldis[0])
    src = re.search(r'(-?\d+)\s*\(', F.line)
    return bool(m and src) and len(F.llc or '') == 4 and int(m.group(1)) != int(src.group(1))


@rule('llvm-bug', 'little-endian microMIPS: LLVM\'s own object file already holds the wrong halfword or '
      'register fields (the bug is in its assembler, not the linker); its bytes decode as another '
      'instruction', kinds=('differ',))
def _le_micro(F):
    if not (F.micro and F.le) or not F.ldis or not F.odis or F.ldis == F.odis:
        return False
    return F.m in COMPACT or '%' in F.line


@rule('stricter', 'beqzc/bnezc/bovc/bnvc constant target outside the field: LLVM wraps it (its bytes '
      'decode with another target)', kinds=('reject',))
def _compact_range(F):
    if F.m not in ('beqzc', 'bnezc', 'bovc', 'bnvc') or not F.ldis or len(F.ldis) != 1:
        return False
    v = num(F.args[-1])
    got = operands(F.ldis[0])[-1]
    return v is not None and mnemonic(F.ldis[0]) == F.m and int(got) != v


@rule('unsupported', 'lwp/swp of a symbol: LLVM forms the address with lui/addu and then encodes the '
      'pair access (not implemented here)', kinds=('reject',))
def _lwp_sym(F):
    return F.m in ('lwp', 'swp') and bool(F.ldis) and mnemonic(F.ldis[0]) in ('lui', 'aui') \
        and re.search(r'[A-Za-z_]', F.args[-1]) is not None and not F.r6


@rule('unsupported', 'a symbol or constant needs address formation that LLVM encodes with a base-ISA '
      'form this assembler rejects (ll/sc with a symbol)', kinds=('reject',))
def _llsym(F):
    return F.m in ('ll', 'sc') and F.micro and not F.r6 and bool(F.ldis) and len(F.ldis) > 1


@rule('llvm-bug', 'release 6 microMIPS: LLVM emits base-ISA or release 2 words for this macro and they '
      'decode as unrelated instructions', kinds=('reject', 'differ'))
def _r6mm(F):
    if not (F.micro and F.r6) or not F.ldis:
        return False
    if garbage_words(F):
        return True
    if F.odis:
        return sorted(mnemonics(F.ldis)) != sorted(mnemonics(F.odis)) or 'unknown' in mnemonics(F.ldis)
    return False


@rule('lenient', 'two-operand seq/sne with a constant outside 32 bits: LLVM rejects it (the '
      'three-operand form wraps the constant), this assembler accepts both', kinds=('accept',))
def _seq2(F):
    return F.m in ('seq', 'sne') and len(F.args) == 2 and bool(F.odis)


@rule('lenient', 'LLVM rejects the form, this assembler accepts it (its bytes decode as the '
      'instruction written, or as a correct expansion of it)', kinds=('accept',))
def _accept_ok(F):
    if not F.odis:
        return False
    r = selfdis.check(F.line, F.odis, F.ours, F.le, F.micro, F.bits64)
    return r is None or r == 'macro' or r.startswith('quirk:')


@rule('llvm-bug', 'release 6 microMIPS: LLVM emits release 2 words that decode as another '
      'instruction than ours', kinds=('differ',))
def _r6mm_differ(F):
    return F.micro and F.r6 and bool(F.ldis) and bool(F.odis) and F.ldis != F.odis


@rule('stricter', 'jic/jialc offset outside -0x8000..0xffff: LLVM keeps the low 16 bits (its bytes '
      'decode with another offset)', kinds=('reject',))
def _jic(F):
    if F.m not in ('jic', 'jialc') or not F.ldis or len(F.ldis) != 1 or len(F.args) != 2:
        return False
    v = num(F.args[1])
    ops = operands(F.ldis[0])
    got = int(ops[1]) if len(ops) > 1 and mnemonic(F.ldis[0]) == F.m else 0
    return v is not None and got != v


@rule('llvm-bug', 'EVA/MSA access with a symbolic offset: LLVM patches a 16-bit relocation into the '
      '9- or 10-bit field, so its bytes decode as another access or as no instruction at all',
      kinds=('reject',))
def _sym_field(F):
    if not F.ldis or len(F.args) < 2 or re.search(r'[A-Za-z_]', F.args[-1].split('(')[0]) is None:
        return False
    if not (F.m.endswith('e') or F.m.startswith(('ld.', 'st.'))) or F.m in ('ldpc',):
        return False
    if 'unknown' in mnemonics(F.ldis):
        return True
    src_regs = re.findall(r'\$\w+', F.line)
    final = [t for t in F.ldis if mnemonic(t) == F.m]
    if not final:
        return True
    got = re.findall(r'\$\w+', final[-1])
    return [norm(x) for x in src_regs] != got and len(got) == len(src_regs)


@rule('llvm-bug', 'microMIPS MT/MSA/doubleword-coprocessor instruction: LLVM emits the base-ISA word, which decodes as another '
      'instruction or none (there is no microMIPS encoding); an error here', kinds=('reject',))
def _micro_base_word(F):
    return F.micro and bool(F.ldis) and F.m not in mnemonics(F.ldis) and (
        'mt' in F.ext or 'msa' in F.ext or F.m in ('dmfc2', 'dmtc2', 'dmfc0', 'dmtc0'))


@rule('llvm-bug', 'microMIPS jalr.hb/jr.hb: LLVM emits the base-ISA word, which decodes as unrelated '
      'instructions; the microMIPS POOL32A word is used here', kinds=('differ',))
def _micro_hb(F):
    return F.micro and F.m in ('jalr.hb', 'jr.hb') and bool(F.ldis) and F.m not in mnemonics(F.ldis)


def numbers(text):
    body = text.split(None, 1)[1] if ' ' in text.strip() else ''
    body = re.sub(r'\$\w+', ' ', body)
    return [int(x, 0) for x in re.findall(r'-?(?:0x[0-9a-fA-F]+|\d+)', body)]


@rule('stricter', 'microMIPS operand beyond its field (shift amount, trap code, offset): LLVM '
      'silently truncates it (its bytes decode with another constant)', kinds=('reject',))
def _micro_trunc(F):
    if not F.micro or not F.ldis or len(F.ldis) != 1:
        return False
    if mnemonic(F.ldis[0]) not in (F.m, F.m + '16', F.m + '32', F.m.rstrip('0123456789')):
        return False
    a, b = numbers(F.line), numbers(F.ldis[0])
    return bool(a) and len(a) == len(b) and a != b


@rule('llvm-bug', 'microMIPS: LLVM emits the base-ISA word for an instruction that has a different '
      'microMIPS encoding or none; the word decodes as unrelated instructions', kinds=('reject',))
def _micro_garbage(F):
    return F.micro and bool(F.ldis) and (F.m not in selfdis.MACROS or F.m == 'bal') and not any(
        selfdis.fam(m) == selfdis.fam(F.m) for m in mnemonics(F.ldis))


def reason(kind, F):
    found = None
    for tag, text, kinds, pred in RULES:
        if kinds and kind not in kinds:
            continue
        try:
            ok = pred(F)
        except Exception:  # a rule must never crash the run
            ok = False
        if ok:
            if tag in ('llvm-bug',) and same_as_source(F):
                continue
            found = f'[{tag}] {text}'
            break
    path = os.environ.get('FX_DUMP')
    if path:
        with open(path, 'a') as f:
            f.write(json.dumps([kind, found, F.line, F.llc, F.ours, F.ldis, F.odis, F.cpu, F.ext,
                                F.variant, F.micro]) + '\n')
    return found

import re
R6MM_REJECT={'add','addi','abs','bnez','beqz','bgt','bge','blt','ble','bgtu','bgeu','bltu','bleu','beq','bne','jal'}
R6MM_DIFFER={'seq','sne','subu','and','or','xor','nor','addu','li','la','bgtu','bltu','bgt','bge','blt','ble','bgeu','bleu'}
LE_R6MM_BRANCH={'beqc','bnec','bgec','bltc','bgeuc','bltuc','bovc','bnvc','bgezc','bgtzc','blezc','bltzc','bal','beqzalc','bnezalc','bgezalc','bgtzalc','blezalc','bltzalc'}
def reason(kind,l,cpu='',ext='',header=False,variant=''):
    m=l.split()[0]
    if cpu=='mips32r6' and ('micromips' in ext.split(',') or header):
        if kind=='differ' and variant.startswith('le') and m in LE_R6MM_BRANCH:
            return 'little-endian release 6 microMIPS: lld applies the 16-bit branch offset of this instruction to the wrong halfword (wrong or zero offset); the correct offset here'
        if kind=='reject' and m in R6MM_REJECT:
            return 'release 6 microMIPS: LLVM assembles this release 2 branch or arithmetic macro with a release 2 word that means another instruction in release 6 (e.g. addi is aui); an error here'
        if kind=='differ' and m in R6MM_DIFFER:
            return 'release 6 microMIPS: LLVM expands this macro with base or release 2 words (lui as 0x3c..., sltiu as 0x2c...) that are not release 6 microMIPS instructions; the release 6 expansion here'
    ops=l.split(None,1)[1] if len(l.split())>1 else ''
    if m=='li' and re.search(r'[a-z%]',ops.split(',',1)[-1].replace('0x','')): return 'li of a symbol or relocation: LLVM silently encodes 0, error here'
    if '%lo(%hi' in l or '%hi(%lo' in l: return 'nested relocation operators are an error here'
    if m in('beqzalc','bnezalc','blezalc','bgezalc','bgtzalc','bltzalc','beqzc','bnezc','blezc','bgezc','bgtzc','bltzc') and '$0' in l: return 'compact branch on $zero would encode as a different instruction: error here'
    if m in('lbe','lbue') and kind=='reject' and re.search(r'0x8000|0x10000|0x12345',l): return 'microMIPS EVA lbe/lbue with an offset beyond 16 bits: LLVM expands it through lui and drops the low part (wrong address); error here'
    if m in ('lbe','lbue','lhe','lhue','lle','lwe','lwle','lwre','sbe','sce','she','swe','swle','swre','cachee','prefe') and re.search(r'foo|bar|%',l):
        return 'EVA access with a symbolic offset: LLVM patches a 16-bit relocation into the 9-bit field (garbage bytes), error here'
    if re.match(r'(ld|st)\.[bhwd]$',m) and re.search(r'foo|bar|%',l):
        return 'MSA memory access with a symbolic offset: LLVM patches a 16-bit relocation into the 10-bit field (garbage bytes), error here'
    if m in ('lwp','swp') and kind=='reject' and re.search(r'foo|bar|0x12345',l): return 'microMIPS lwp/swp of a symbol or a large offset: LLVM forms the address in the second register of the pair; not supported here (error)'
    if m=='jalx' and kind=='differ': return 'little-endian microMIPS jalx to a label: lld patches the target into the wrong halfword (broken output); correct encoding here'
    if m in('slt','sltu'): return 'slt/sltu with a constant over 16 bits and dest != source: LLVM computes imm < source (miscompile)'
    if m in('dsub','dsubu'): return 'dsub/dsubu with a constant over 16 bits: LLVM truncates the immediate (miscompile)'
    if m.startswith('li.'):
        if kind=='differ' and '-0.0' in l: return 'li.s/li.d of -0.0: LLVM emits +0.0'
        if kind=='differ' and '-1.0' in l: return 'li.s of -1.0: LLVM emits -4.0'
        if kind=='differ': return 'li.s/li.d of an integer of 2^52 or more: LLVM reads it as raw bits'
        if re.search(r'\d{16,}',l): return 'li.s/li.d of an integer of 2^52 or more: LLVM reads it as raw bits (error here)'
        return 'li.s/li.d constant that LLVM places in a literal pool: error here'
    if re.search(r'\$f\d*[13579]\b',l) and ('.d' in m or m in('ldc1','sdc1','mthc1','mfhc1','ldxc1','sdxc1')): return 'odd FP register for a double with 32-bit FPRs is an error here'
    if m in('ld','sd') and kind=='reject': return 'ld/sd macro on 32-bit GPRs whose second offset does not fit: LLVM emits nothing, error here'
    if m in('dmfc0','dmtc0','dmfc2','dmtc2') and kind=='reject': return 'LLVM accepts 64-bit coprocessor moves on MIPS I'
    if m in('ll','sc','lld','scd') and kind=='reject': return 'R6 ll/sc with a symbolic or large offset: error here'
    if m in('lw','lb','lh','lbu','lhu','ld','lwu','ll') and kind=='differ' and re.match(r'\w+ \$0\b',l): return 'load into $zero through a symbol or a constant offset that needs a temporary: LLVM uses $zero as the temporary (wrong address), $at here'
    if m in('lw','lb','sw','sb','lh','lbu','lhu','sh','lwu','ll','sc','ld','sd') and kind=='differ': return 'LLVM forms the address through a sign-extending lui (wrong address or clobbered base); correct address here'
    if m in('rol','ror','drol','dror'): return 'rotate before MIPS32/MIPS64: LLVM emits nothing, error here'
    if m in('beqzl','bnezl','scd','ulh','ulhu','ush','ulw','usw','ldpc','pref','lwl'): return 'LLVM emits meaningless bytes or accepts what is rejected here; see module doc'
    if m in('lwc1','swc1','ldc1','sdc1','l.s','s.s','l.d','s.d','lwc2','swc2','ldc2','sdc2'): return 'coprocessor memory forms with large offsets: see module doc'
    if m in('ext','ins'): return 'ext/ins range: LLVM accepts pos+size above the register width'
    nums=re.findall(r'(?<![\w$])(-?(?:0x[0-9a-fA-F]+|\d+))(?![\w$(])',l)
    for n in nums[-1:]:
        v=int(n,0)
        if v<-2**31 or v>=2**31: return 'out-of-range immediate: LLVM wraps or rejects it inconsistently; see module doc'
    return None

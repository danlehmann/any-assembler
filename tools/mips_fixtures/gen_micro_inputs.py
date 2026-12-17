#!/usr/bin/env python3
"""gen_micro_inputs.py > inputs/micro.s -- candidate lines for the microMIPS fixtures.

The 32-bit forms reuse the base candidate files; this adds the 16-bit mnemonics, the
implicit 16-bit aliases (`move`, `lw rt, off($sp)`, `jalr rs`, ...), branches to labels and
constants, jumps and delay-slot sequences.
"""
REGS = ['$0', '$at', '$2', '$3', '$4', '$5', '$6', '$7', '$8', '$16', '$17', '$18', '$25', '$28', '$29', '$30', '$31', '$zero', '$sp', '$gp', '$ra', '$s0', '$s1', '$v0', '$a0']
IMM = [-129, -128, -65, -64, -33, -32, -17, -16, -9, -8, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 15, 16, 17, 24, 31, 32, 33, 63, 64, 65, 126, 127, 128, 129, 255, 256, 511, 512, 1023, 1024, 1025, 4095, 4096, 32767, 32768, 65535, 65536]
OFF = [-2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 12, 14, 15, 16, 28, 30, 31, 32, 60, 62, 64, 120, 124, 125, 126, 128, 252, 256, 508, 512]
out = []
def add(l): out.append(l)
three = ['addu16', 'subu16']
two = ['and16', 'or16', 'xor16', 'not16']
for n in three:
    for r in REGS:
        for k in range(3):
            ops = ['$4', '$5', '$6']; ops[k] = r; add(f'{n} ' + ','.join(ops))
for n in two:
    for r in REGS:
        add(f'{n} {r},$5'); add(f'{n} $4,{r}')
for n in ['lw16', 'sw16', 'lbu16', 'lhu16', 'sb16', 'sh16']:
    for r in REGS:
        add(f'{n} {r},4($5)'); add(f'{n} $4,4({r})')
    for o in OFF: add(f'{n} $4,{o}($5)')
    add(f'{n} $4,foo'); add(f'{n} $4,%lo(foo)($5)'); add(f'{n} $4,0x10($5)')
for n in ['lw', 'sw']:
    for base in ['$sp', '$gp', '$29', '$28']:
        for r in REGS: add(f'{n} {r},8({base})')
        for o in OFF + [-4, 4, 124, 128, 252, 508, 512]: add(f'{n} $4,{o}({base})'); add(f'{n} $17,{o}({base})')
for r in REGS:
    for n in ['swsp', 'lwsp']: add(f'{n} {r},8($sp)')
    for n in ['jr16', 'jrc', 'jalrs16', 'jalr', 'mfhi16', 'mflo16', 'jr', 'jalr.hb', 'jrc.hb', 'mfhi', 'mflo']: add(f'{n} {r}')
for o in OFF: add(f'swsp $4,{o}($sp)'); add(f'swsp $4,{o}($5)')
for r in REGS:
    for im in IMM:
        add(f'li16 {r},{im}')
for im in IMM:
    add(f'addiusp {im}'); add(f'break16 {im}'); add(f'sdbbp16 {im}'); add(f'jraddiusp {im}')
    for r in ['$4', '$17', '$2', '$8', '$29', '$0']:
        add(f'addiur1sp {r},{im}'); add(f'addius5 {r},{im}'); add(f'addiur2 {r},$5,{im}'); add(f'addiur2 $4,{r},{im}')
        add(f'andi16 {r},$5,{im}'); add(f'sll16 {r},$5,{im}'); add(f'srl16 {r},$5,{im}')
        add(f'andi16 $4,{r},{im}'); add(f'sll16 $4,{r},{im}'); add(f'srl16 $4,{r},{im}')
for r in REGS:
    for r2 in ['$4', '$29', '$0', '$17', '$31']:
        add(f'move {r},{r2}'); add(f'move {r2},{r}')
for r in REGS:
    add(f'beqz16 {r},8'); add(f'bnez16 {r},8')
for t in ['foo', 'bar', 'foo+2', 'foo-2', 'bar-4', '0', '2', '-2', '4', '126', '128', '-128', '-130', '1022', '1024', '-1024', '-1026', '0x10000', '1', '3', '.', '.+2', '.-2', '.+4', '.+128', '.-128', '.+1024', '.-1024']:
    # The 16-bit branches reach only +-1 KiB, so a label operand depends on the distance in
    # the generated file: they are tested with constants here and with labels in the tests.
    for n in ['b16', 'b', 'bal', 'j', 'jal', 'jals', 'jalx', 'bc1t', 'bc1f', 'bltzal', 'bgezal', 'bltzals', 'bgezals']:
        if n == 'b16' and not t[0] in '-0123456789.': continue
        add(f'{n} {t}')
    for n in ['beqz16', 'bnez16', 'beqz', 'bnez', 'bgez', 'bltz', 'bgtz', 'blez', 'bltzal', 'bgezal', 'bposge32']:
        if n.endswith('16') and not t[0] in '-0123456789': continue
        add(f'{n} $4,{t}'); add(f'{n} $17,{t}')
    for n in ['beq', 'bne']:
        add(f'{n} $4,$5,{t}'); add(f'{n} $4,$0,{t}'); add(f'{n} $0,$4,{t}'); add(f'{n} $17,$17,{t}')
for n in ['bgt', 'bge', 'blt', 'ble', 'bgtu', 'bgeu', 'bltu', 'bleu']:
    for t in ['foo', 'bar']:
        add(f'{n} $4,$5,{t}'); add(f'{n} $4,5,{t}'); add(f'{n} $0,$5,{t}')
for l in ['jr $ra', 'jr $4', 'jalr $4', 'jalr $5,$4', 'jalr $4,$5', 'jalrs $4', 'jalrs $5,$4', 'nop', 'ssnop', 'ehb', 'pause', 'sync', 'break', 'break 1', 'sdbbp', 'sdbbp 1', 'syscall', 'syscall 1', 'eret', 'deret', 'wait', 'tlbp', 'move $4,$5', 'li $4,5', 'li $4,0x12345678', 'li $4,-1', 'li $4,0x8000', 'li $4,0x10000', 'la $4,foo', 'la $4,foo+4', 'la $4,bar', 'lw $4,foo', 'sw $4,foo', 'lw $4,foo+8($5)', 'lw $4,0x12345($5)', 'sw $4,0x12345($5)', 'lui $4,%hi(foo)', 'addiu $4,$4,%lo(foo)', 'ori $4,$4,%lo(foo)', 'ulw $4,0($5)', 'usw $4,0($5)', 'abs $4,$5', 'neg $4,$5', 'not $4,$5', 'div $4,$5', 'div $4,$5,$6', 'mul $4,$5,$6', 'rem $4,$5,$6']:
    add(l)
for n in ['lwp', 'swp']:
    for r in ['$4', '$3', '$0', '$30', '$31', '$5']:
        for off in ['0', '8', '2047', '2048', '-2048', '-2049', '0x12345', 'foo']:
            add(f'{n} {r},{off}($5)'); add(f'{n} {r},{off}($4)')
        add(f'{n} {r},8'); add(f'{n} {r},($5)')
for l in ['ext $4,$5,3,5', 'ext $4,$5,0,32', 'ext $4,$5,31,1', 'ext $4,$5,0,1', 'ext $4,$5,3,30', 'ext $0,$5,3,5', 'ext $4,$0,3,5',
          'ins $4,$5,3,5', 'ins $4,$5,0,32', 'ins $4,$5,31,1', 'ins $4,$5,0,1', 'ins $4,$5,3,30', 'ins $0,$5,3,5', 'ins $4,$0,3,5']:
    add(l)
print('\n'.join(dict.fromkeys(out)))

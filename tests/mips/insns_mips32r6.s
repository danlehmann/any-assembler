add $4, $6, $8
add $7, $9, $11
addiu $6, $6, -1
addiu $9, $9, 0x7fff
addiupc $5, foo
addiupc $8, foo
addu $4, $6, $8
addu $7, $9, $11
align $4, $6, $8, 2
align $7, $9, $11, 2
aluipc $5, 0x7fff
aluipc $8, -1
and $4, $6, $8
and $7, $9, $11
andi $6, $6, 255
andi $9, $9, 0x8000
aui $6, $6, 1
aui $9, $9, 100
auipc $5, 1
auipc $8, -1
balc foo
bc foo
bc1eqz $f12, foo
bc1eqz $f18, foo
bc1nez $f12, foo
bc1nez $f18, foo
bc2eqz $6, foo
bc2eqz $9, foo
bc2nez $6, foo
bc2nez $9, foo
beq $5, $7, foo
beq $8, $10, foo
beqc $5, $7, foo
beqc $8, $10, foo
beqzalc $6, foo
beqzalc $9, foo
beqzc $5, foo
beqzc $8, foo
bgec $5, $7, foo
bgec $8, $10, foo
bgeuc $5, $7, foo
bgeuc $8, $10, foo
bgez $5, foo
bgez $8, foo
bgezalc $4, foo
bgezc $4, foo
bgtz $5, foo
bgtz $8, foo
bgtzalc $6, foo
bgtzalc $9, foo
bgtzc $6, foo
bgtzc $9, foo
bitswap $4, $7
bitswap $7, $10
blez $5, foo
blez $8, foo
blezalc $6, foo
blezalc $9, foo
blezc $6, foo
blezc $9, foo
bltc $5, $7, foo
bltc $8, $10, foo
bltuc $5, $7, foo
bltuc $8, $10, foo
bltz $5, foo
bltz $8, foo
bltzalc $4, foo
bltzc $4, foo
bne $5, $7, foo
bne $8, $10, foo
bnec $5, $7, foo
bnec $8, $10, foo
bnezalc $6, foo
bnezalc $9, foo
bnezc $5, foo
bnezc $8, foo
bnvc $5, $7, foo
bnvc $8, $10, foo
bovc $5, $7, foo
bovc $8, $10, foo
break
break 0
break 0, 77
break 0x3ff
break 1, 0
cache 0, 4($29)
cache 31, 0($5)
cache 31, 4($29)
cfc1 $6, $31
cfc1 $9, $31
clo $4, $6
clo $7, $9
clz $4, $6
clz $7, $9
ctc1 $6, $31
ctc1 $9, $31
deret
di
di $6
di $9
div $4, $6, $8
div $7, $9, $11
div $zero, $6, $8
div $zero, $9, $11
divu $4, $6, $8
divu $7, $9, $11
divu $zero, $6, $8
divu $zero, $9, $11
dmfc0 $6, $5
dmfc0 $9, $8
dmfc2 $6, $5
dmfc2 $9, $8
dmtc0 $6, $5
dmtc0 $9, $8
dmtc2 $6, $5
dmtc2 $9, $8
ehb
ei
ei $6
ei $9
eret
j foo
jal foo
jalr $4, $6
jalr $5
jalr $7, $9
jalr $8
jalr.hb $4, $6
jalr.hb $5
jalr.hb $7, $9
jalr.hb $8
jalrc $6
jalrc $9
jialc $6, 0x7fff
jialc $9, 1
jic $6, 100
jic $9, -1
jr $5
jr $8
jr.hb $5
jr.hb $8
jrc $6
jrc $9
lapc $5, foo
lapc $8, foo
lb $6, -0x8000($7)
lb $9, 8
lbu $6, 4($29)
lbu $9, 4($29)
ld $6, -0x8000($7)
ld $9, 8
ldc1 $f12, -0x8000($7)
ldc1 $f18, 4($29)
ldc2 $9, 0($5)
lh $6, 0($5)
lh $9, 8
lhu $6, 0($5)
lhu $9, 8
ll $6, -256($7)
ll $6, 4($29)
ll $9, -0x8000($7)
ll $9, -256($7)
lsa $4, $6, $8, 1
lsa $7, $9, $11, 1
lui $6, 0x8000
lui $9, 0x8000
lw $6, 4($29)
lw $9, 8
lwc1 $f12, 8
lwc1 $f18, 4($29)
lwc2 $9, 8
lwpc $5, foo
lwpc $8, foo
mfc0 $6, $5
mfc0 $6, $5, 0
mfc0 $9, $8
mfc0 $9, $8, 1
mfc1 $6, $f12
mfc1 $9, $f18
mfc2 $6, $5
mfc2 $6, $5, 7
mfc2 $9, $8
mfc2 $9, $8, 1
mfhc1 $6, $f12
mfhc1 $9, $f18
mod $4, $6, $8
mod $7, $9, $11
modu $4, $6, $8
modu $7, $9, $11
mtc0 $6, $5
mtc0 $6, $5, 7
mtc0 $9, $8
mtc0 $9, $8, 0
mtc1 $6, $f12
mtc1 $9, $f18
mtc2 $6, $5
mtc2 $6, $5, 7
mtc2 $9, $8
mtc2 $9, $8, 1
mthc1 $6, $f12
mthc1 $9, $f18
muh $4, $6, $8
muh $7, $9, $11
muhu $4, $6, $8
muhu $7, $9, $11
mul $4, $6, $8
mul $7, $9, $11
mulu $4, $6, $8
mulu $7, $9, $11
nor $4, $6, $8
nor $7, $9, $11
or $4, $6, $8
or $7, $9, $11
ori $6, $6, 0
ori $9, $9, 1
pause
pref 0, 255($6)
pref 0, 8
pref 31, 4($29)
rdhwr $6, $29
rdhwr $9, $29
rotr $4, $7, 0
rotr $7, $10, 7
rotrv $4, $7, $7
rotrv $7, $10, $10
sb $6, -8($4)
sb $9, 0($5)
sc $6, 0($5)
sc $6, 4($29)
sc $9, 0x7ffc($6)
sc $9, 4($29)
sd $9, -8($4)
sdbbp
sdbbp 0
sdbbp 0xfffff
sdbbp 77
sdc1 $f12, 0x7ffc($6)
sdc1 $f18, 4($29)
sdc2 $6, 0($5)
sdc2 $9, 4($29)
seb $4, $7
seb $7, $10
seh $4, $7
seh $7, $10
seleqz $4, $6, $8
seleqz $7, $9, $11
selnez $4, $6, $8
selnez $7, $9, $11
sh $6, 0($5)
sh $9, -8($4)
sigrie
sigrie 0x8000
sll $4, $7, 1
sll $7, $10, 0
sllv $4, $7, $7
sllv $7, $10, $10
slt $4, $6, $8
slt $7, $9, $11
slti $6, $6, 1
slti $9, $9, 0x7fff
sltiu $6, $6, 0
sltiu $9, $9, -1
sltu $4, $6, $8
sltu $7, $9, $11
sra $4, $7, 1
sra $7, $10, 7
srav $4, $7, $7
srav $7, $10, $10
srl $4, $7, 1
srl $7, $10, 7
srlv $4, $7, $7
srlv $7, $10, $10
ssnop
sub $4, $6, $8
sub $7, $9, $11
subu $4, $6, $8
subu $7, $9, $11
sw $6, 0x7ffc($6)
sw $9, -0x8000($7)
swc1 $f12, 4($29)
swc1 $f18, 0x7ffc($6)
swc2 $6, -8($4)
sync
sync 0
synci -8($4)
synci 0($5)
syscall
syscall 0xfffff
syscall 1
teq $5, $7
teq $5, $7, 77
teq $8, $10
teq $8, $10, 1
tge $5, $7
tge $5, $7, 0x3ff
tge $8, $10
tge $8, $10, 1
tgeu $5, $7
tgeu $5, $7, 0x3ff
tgeu $8, $10
tgeu $8, $10, 0x3ff
tlbp
tlbr
tlbwi
tlbwr
tlt $5, $7
tlt $5, $7, 0
tlt $8, $10
tlt $8, $10, 1
tltu $5, $7
tltu $5, $7, 77
tltu $8, $10
tltu $8, $10, 77
tne $5, $7
tne $5, $7, 1
tne $8, $10
tne $8, $10, 0x3ff
wait
wsbh $4, $7
wsbh $7, $10
xor $4, $6, $8
xor $7, $9, $11
xori $6, $6, 0xffff
xori $9, $9, 1
addiu $4, $5, 0x7fff
addiu $4, $5, 0x8000
addiu $4, $5, 0xffff
addiu $4, $5, -32768
addu $4, $5, 7
subu $4, $5, 7
andi $4, $5, 0xffff
and $4, $5, 0x10000
and $4, $5, 5
or $4, $5, 5
xor $4, $5, 0xffff
and $4, 5
slti $4, $5, -3
slt $4, $5, 7
sltu $4, $5, 7
sltu $4, $5, -1
lui $4, 0xffff
lui $4, -1
lui $4, -32768
sll $4, $5, 31
sll $4, $5, $6
sll $4, 3
srl $4, 4
rol $4, $5, 3
ror $4, $5, 3
rol $4, $5, $6
ror $4, $5, $6
rotr $4, $5, 3
rotrv $4, $5, $6
sllv $4, $5, $6
move $4, $5
nop
li $4, 0
li $4, 1
li $4, -1
li $4, 0xffff
li $4, 0x10000
li $4, 0x12340000
li $4, 0xffffffff
li $4, -32768
li $4, -32769
li $4, 32768
li $4, 65536
neg $4, $5
negu $4, $5
not $4, $5
abs $4, $5
mul $4, $5, $6
div $4, $5, $6
div $zero, $5, $6
divu $4, $5, $6
lw $4, 0x8000($5)
lw $4, 0xffff($5)
lw $4, 0x10000($5)
lw $4, 0x12345678($5)
lw $4, -32769($5)
lw $4, 0x12348000($5)
lw $4, 0x12345678
lw $4, 0x8000
lw $4, foo
lw $4, foo+8
lw $4, foo($5)
lw $4, foo+0x9000($5)
lw $4, %lo(foo)($5)
lw $4, %hi(foo)($5)
sw $4, foo
sw $4, foo($5)
sw $4, 0x12345678($5)
lb $4, foo
lwc1 $f2, foo
swc1 $f2, foo($5)
ldc1 $f2, foo
sw $4, 0x8000($4)
lw $0, foo
lw $4, 0($0)
lw $4, 4
sw $4, 4
lw $4, ($5)
sw $zero, foo
lw $4, foo-4($5)
addiu $4, $5, %lo(foo)
addiu $4, $5, %lo(foo+4)
ori $4, $5, %lo(foo)
lui $4, %hi(foo)
lui $4, %hi(foo+0x8000)
lui $4, %hi(0x12348000)
lui $4, %higher(0x123456789abc)
la $4, foo
la $4, foo+4
la $4, 0x1234
la $4, 0x12345678
la $4, ($5)
la $4, 8($5)
la $4, foo($5)
la $4, 0x12345678($5)
addu $4, $5
and $4, $5
sub $4, $5
sll $4, $5
div $4, $5
b foo
b 8
beq $4, $5, foo
beq $4, $5, 8
beq $4, 5, foo
beq $4, 0, foo
bne $4, 5, foo
bgt $4, $5, foo
bge $4, 5, foo
blt $4, 5, foo
beqz $4, foo
jal $4
jal $4, $5
jalr $4
jalr $4, $5
jr $4
j $4
jr.hb $4
jalr.hb $4
jalr.hb $4, $5
bal foo
syscall 5
break 5
break 5, 6
sync 1
add $4, $5
addu $4, 3
subu $4, $5
subu $4, 3
and $4, 3
or $4, $5
or $4, 3
xor $4, $5
xor $4, 3
nor $4, 3
srl $4, $5
srl $4, 3
sra $4, $5
sra $4, 3
rol $4, $5
rol $4, 3
ror $4, $5
ror $4, 3
divu $4, $5
slt $4, 3
sltu $4, 3
seq $4, $5
seq $4, 3
sne $4, $5
sne $4, 3
sge $4, $5
sge $4, 3
sgt $4, $5
sgt $4, 3
sle $4, $5
sle $4, 3
sgeu $4, $5
sgeu $4, 3
sgtu $4, $5
sgtu $4, 3
sleu $4, $5
sleu $4, 3
addiu $4, 3
andi $4, 3
ori $4, 3
xori $4, 3
bgt $4,$5,foo
bge $4,$5,foo
blt $4,$5,foo
ble $4,$5,foo
bgt $4,5,foo
ble $4,5,foo
bgtu $4,$5,foo
bgt $4,$0,foo
bgt $0,$4,foo
bge $4,$0,foo
blt $4,$0,foo
ble $4,$0,foo
bgt $4,0,foo
bge $4,0,foo
blt $4,0,foo
ble $4,0,foo
bgtu $4,$0,foo
bgeu $4,$0,foo
bltu $4,$0,foo
bleu $4,$0,foo
bgeu $0,$4,foo
bleu $0,$4,foo
bgtu $0,$4,foo
bltu $0,$4,foo
bge $0,$4,foo
ble $0,$4,foo
blt $0,$4,foo
bge $4,1,foo
bgt $4,-1,foo
bltu $4,5,foo
bgeu $4,5,foo
abs $4,$4
jalr.hb $4,$6
rdhwr $6,$29
mfc0 $6,$5,0
mul $4,$6,$8
cache 31,0($5)
pref 0,8
rol $4,$5,3
ror $4,$5,$6
rol $4,$5,$6
seb $4,$5
lui $4,1
li.s $f0, 1.5
li.s $f1, 0.0
li.d $f0, 1.5
li.d $f2, 0.0
li.d $f2, 1
li.s $f2, 2
add.d $f1, $f2, $f4
add.d $f0, $f1, $f4
add.s $f1, $f3, $f5
ldc1 $f1, 0($5)
ldc1 $f0, 0($5)
mtc1 $4, $f1
mthc1 $4, $f1
mfhc1 $4, $f1
mtc1 $4, $f0
mov.d $f0, $f2
cvt.d.w $f2, $f4
cvt.s.d $f0, $f2
cvt.l.d $f0, $f2
trunc.w.d $f0, $f2
l.s $f0, 4($5)
s.d $f2, foo
l.d $f2, 0($5)
mfc1 $4, $f31
cfc1 $4, $31
ctc1 $4, $31
abs.s $f0, $f2
neg.d $f0, $f2
sqrt.d $f2, $f4
round.w.s $f0, $f1
recip.d $f0, $f2
cfc1 $4, $0
mfc1 $4, $31
mtc2 $4, $5
sdc1 $f3, 0($5)
cvt.d.s $f1, $f3
cvt.s.d $f1, $f3
trunc.w.d $f1, $f3
trunc.l.d $f1, $f3
mthc1 $4, $f3
sqrt.d $f1,$f3
mov.d $f1,$f3
cvt.d.l $f1,$f3
cvt.s.l $f1,$f3
cvt.s.l $f0, $f2
cvt.s.l $f1, $f2
cvt.s.l $f0, $f3
cvt.d.l $f0, $f2
cvt.d.l $f1, $f2
cvt.l.s $f0, $f1
cvt.l.s $f1, $f1
cvt.l.s $f0,$f2
cvt.l.d $f1,$f2
cvt.l.d $f2,$f1
cvt.d.s $f1,$f1
cvt.d.w $f1,$f2
cvt.s.d $f1,$f3
mov.d $f1,$f2
mthc1 $4,$f1
ldc1 $f1,0($5)
round.l.s $f1,$f1
round.l.s $f0,$f1
ceil.w.d $f1,$f3
ceil.w.d $f1,$f2
sqrt.d $f1,$f2
ror $4,$5,3
rol $4,$4,3
ror $4,$5,0
rol $4,$5,0
ror $4,$4,$5
rol $4,$4,$4
lsa $4, $5, $6, 2
selnez $4, $5, $6
seleqz $4, $5, $6
bitswap $4, $5
align $4, $5, $6, 2
aui $4, $5, 1
addiupc $4, foo
lwpc $4, foo
auipc $4, 1
aluipc $4, 1
beqzc $4, foo
bnezc $4, foo
jic $4, 8
jialc $4, 8
blezalc $4, foo
bgtzalc $4, foo
blezc $4, foo
bgtzc $4, foo
beqzalc $4, foo
bnezalc $4, foo
bgec $4, $5, foo
bgec $5, $4, foo
bltc $4, $5, foo
bltc $5, $4, foo
bgeuc $4, $5, foo
bltuc $4, $5, foo
beqc $4, $5, foo
beqc $5, $4, foo
bnec $4, $5, foo
bovc $4, $5, foo
bovc $5, $4, foo
bnvc $4, $5, foo
sel.s $f0, $f2, $f4
sel.d $f0, $f2, $f4
seleqz.s $f0, $f2, $f4
selnez.d $f0, $f2, $f4
rint.s $f0, $f2
class.d $f0, $f2
min.s $f0, $f2, $f4
mina.d $f0, $f2, $f4
max.s $f0, $f2, $f4
maxa.d $f0, $f2, $f4
maddf.s $f0, $f2, $f4
msubf.d $f0, $f2, $f4
cmp.af.s $f0, $f2, $f4
cmp.un.d $f0, $f2, $f4
cmp.eq.s $f0, $f2, $f4
cmp.ueq.s $f0, $f2, $f4
cmp.lt.s $f0, $f2, $f4
cmp.ult.s $f0, $f2, $f4
cmp.le.s $f0, $f2, $f4
cmp.ule.s $f0, $f2, $f4
cmp.saf.s $f0, $f2, $f4
cmp.sun.s $f0, $f2, $f4
cmp.seq.s $f0, $f2, $f4
cmp.sueq.s $f0, $f2, $f4
cmp.slt.s $f0, $f2, $f4
cmp.sult.s $f0, $f2, $f4
cmp.sle.s $f0, $f2, $f4
cmp.sule.s $f0, $f2, $f4
bc1eqz $f4, foo
bc1nez $f4, foo
muh $4, $5, $6
mulu $4, $5, $6
muhu $4, $5, $6
mod $4, $5, $6
modu $4, $5, $6
ll $4, 8($5)
sc $4, 8($5)
cache 1, 8($5)
pref 1, 8($5)
lwc2 $4, 8($5)
swc2 $4, 8($5)
ldc2 $4, 8($5)
sdc2 $4, 8($5)
jalr $5, $4
jrc $4
jalrc $4
nal
sdbbp 5
clz $4, $5
clo $4, $5
bltz $4, foo
blez $4, foo
bgtz $4, foo
bgez $4, foo
bne $4, $5, foo
beq $4, $0, foo
jr $ra
bc2eqz $4, foo
bc2nez $4, foo
li $4, 5
bnez $4, foo
sigrie 5
eretnc
mfc0 $4, $12
mfc0 $4, $12, 2
dmfc0 $4, $12
rdhwr $4, $29
synci 4($5)
sync 4
sdbbp 4
syscall 4
break 4
tgeu $4, $5
tgeu $4, $5, 3
tlt $4, $5
tne $4, $5
ll $4, 300($5)
ll $4, 0x100($5)
ll $4, 255($5)
ll $4, -256($5)
ll $4, -257($5)
sc $4, 256($5)
ll $4, 0x10000($5)
ext $4, $5, 3, 4
ins $4, $5, 3, 4
ext $4, $5, 0, 32
ins $4, $5, 31, 1
bovc $4, $4, foo
li $4,-0x80000000
li $4, 0x80000000
la $4,5
la $4,0x8000
la $4, 0x80000000
la $4,-1
la $4,0x12345678
bgt $0,$0,foo
bgt $4,$4,foo
bge $0,$0,foo
bge $4,$4,foo
blt $0,$0,foo
blt $4,$4,foo
ble $0,$0,foo
ble $4,$4,foo
bgtu $0,$0,foo
bgtu $4,$4,foo
bgeu $0,$0,foo
bgeu $4,$4,foo
bltu $0,$0,foo
bltu $4,$4,foo
bleu $0,$0,foo
bleu $4,$4,foo
and $4,$5,0xffffffff
or $4,$5,0xffffffff
xor $4,$5,0x80000000
nor $4,$5,0xfffffffe
sltu $4,$4,0xffffffff
blt $4,0xffffffff,foo
bgeu $4,0x80000000,foo
li.s $4,1.0
li.d $4,1.0
li.d $4,0.0
li.s $f2,1.0
li.d $f3,0.5
li.d $f2,0.0
addu $4,$5,0xffffffff
slt $4,$4,0xffffffff
seq $4,$5,0xffffffff
div $4,$5,$0
seq $4,$5,$0
sne $4,$5,$0
seq $0,$6
sne $0,$6
seq $4,$0,$6
rol $4,$5,$4
ror $4,$5,$4
rol $4,$5,-1
ror $4,$5,33
ori $4,$4,%lo(0x8000)
lui $4,%highest(0x1234567890abcdef)
lui $4,%hi(0x12348000)
lw $4,%lo(0x8000)($5)
add.d $f1,$f3,$f5
ldc1 $f1,0($4)
neg $4
negu $4
not $4
neg $4,$5
li.s $4, 1.0
li.s $f2, 1.0
li.s $f2, 0.0
li.s $f2, 1.5
li.s $f3, 2.0
li.d $f2, 1.0
li.d $f3, 0.5
li.d $4, 1.0
li.d $4, 0.0
li.d $f2, 3.0
li.d $5, 1.0
ldc1 $f1, 0($4)
sdc1 $f3, 0($4)
mfhc1 $4, $f3
abs.d $f1, $f2
cvt.d.s $f3, $f1
mov.d $f1, $f3
cvt.d.w $f3, $f1
lw $4, 32768($4)
lw $4, 32768($5)
lw $4, 32768
sw $4, 32768($4)
jic $4, 0x8000
jic $4, 0xffff
jialc $4, 0x8000
li.s $4, -1
li.s $4, -2
li.s $4, 0x7fffffff
li.s $f2, 0
li.s $f2, 1
li.s $f2, 0x1
li.s $f2, 3
li.s $f2, 7
li.s $f2, 255
li.s $f2, 0xff
li.s $f2, 256
li.s $f2, 65535
li.s $f2, 65536
li.s $f2, 1065353216
li.s $f2, 2147483648
li.s $f2, 0x80000000
li.s $f2, 4294967296
li.s $f4, 0
li.s $f4, 1
li.s $f4, 0x1
li.s $f4, 2
li.s $f4, 3
li.s $f4, 7
li.s $f4, 255
li.s $f4, 0xff
li.s $f4, 256
li.s $f4, 65535
li.s $f4, 65536
li.s $f4, 1065353216
li.s $f4, 2147483648
li.s $f4, 0x80000000
li.s $f4, 4294967296
li.s $4, 0
li.s $4, 1
li.s $4, 0x1
li.s $4, 2
li.s $4, 3
li.s $4, 7
li.s $4, 255
li.s $4, 0xff
li.s $4, 256
li.s $4, 65535
li.s $4, 65536
li.s $4, 1065353216
li.s $4, 2147483647
li.s $4, 2147483648
li.s $4, 0x80000000
li.s $4, 4294967295
li.s $4, 4294967296
li.s $4, -256
li.s $5, 0
li.s $5, 1
li.s $5, 0x1
li.s $5, 2
li.s $5, 3
li.s $5, 7
li.s $5, 255
li.s $5, 0xff
li.s $5, 256
li.s $5, 65535
li.s $5, 65536
li.s $5, 1065353216
li.s $5, 2147483647
li.s $5, 2147483648
li.s $5, 0x80000000
li.s $5, 4294967295
li.s $5, 4294967296
li.s $5, -1
li.s $5, -2
li.s $5, -256
li.s $31, 0
li.s $31, 1
li.s $31, 0x1
li.s $31, 2
li.s $31, 3
li.s $31, 7
li.s $31, 255
li.s $31, 0xff
li.s $31, 256
li.s $31, 65535
li.s $31, 65536
li.s $31, 1065353216
li.s $31, 2147483647
li.s $31, 2147483648
li.s $31, 0x80000000
li.s $31, 4294967295
li.s $31, 4294967296
li.s $31, -1
li.s $31, -2
li.s $31, -256
li.d $f2, 0
li.d $f2, 0x1
li.d $f2, 2
li.d $f2, 3
li.d $f2, 7
li.d $f2, 256
li.d $f2, 65536
li.d $f2, 2147483648
li.d $f2, 0x80000000
li.d $f2, 4294967296
li.d $f4, 0
li.d $f4, 1
li.d $f4, 0x1
li.d $f4, 2
li.d $f4, 3
li.d $f4, 7
li.d $f4, 256
li.d $f4, 65536
li.d $f4, 2147483648
li.d $f4, 0x80000000
li.d $f4, 4294967296
li.d $4, 0
li.d $4, 1
li.d $4, 0x1
li.d $4, 2
li.d $4, 3
li.d $4, 7
li.d $4, 255
li.d $4, 0xff
li.d $4, 256
li.d $4, 65535
li.d $4, 65536
li.d $4, 1065353216
li.d $4, 2147483648
li.d $4, 0x80000000
li.d $4, 4294967296
li.d $5, 0
li.d $5, 1
li.d $5, 0x1
li.d $5, 2
li.d $5, 3
li.d $5, 7
li.d $5, 255
li.d $5, 0xff
li.d $5, 256
li.d $5, 65535
li.d $5, 65536
li.d $5, 1065353216
li.d $5, 2147483648
li.d $5, 0x80000000
li.d $5, 4294967296
subu $4, $5, -0xffffffff
subu $4, $4, -0xffffffff
subu $4, $5, -0xffff8000
subu $4, $4, -0xffff8000
subu $4, $5, -0xffff8001
subu $4, $4, -0xffff8001
subu $4, $5, -0xffff7fff
subu $4, $4, -0xffff7fff
subu $4, $5, -0x8000
subu $4, $4, -0x8000
subu $4, $5, -0x8001
subu $4, $4, -0x8001
subu $4, $5, 0x7fff
subu $4, $4, 0x7fff
subu $4, $5, 0x8000
subu $4, $4, 0x8000
subu $4, $5, -0x80000000
subu $4, $4, -0x80000000
subu $4, $5, 0x80000000
subu $4, $4, 0x80000000
rol $4, $5, 0
rol $4, $5, 32
rol $4, $5, 64
rol $4, $5, 128
rol $4, $5, -32
rol $4, $5, -33
rol $4, $5, -64
rol $4, $5, -96
rol $4, $5, -128
rol $4, $5, -32768
rol $4, $5, -1
rol $4, $5, 32767
ror $4, $5, 0
ror $4, $5, 32
ror $4, $5, 64
ror $4, $5, 128
ror $4, $5, -32
ror $4, $5, -33
ror $4, $5, -64
ror $4, $5, -96
ror $4, $5, -128
ror $4, $5, -32768
ror $4, $5, -1
ror $4, $5, 32767
addu $4, $5, 0
addu $4, $4, 0
addu $0, $5, 0
addu $4, $0, 0
addu $1, $5, 0
addu $4, $1, 0
addu $0, $0, 0
addu $4, 0
subu $4, $5, 0
subu $4, $4, 0
subu $0, $5, 0
subu $4, $0, 0
subu $1, $5, 0
subu $4, $1, 0
subu $0, $0, 0
subu $4, 0
and $4, $5, 0
and $4, $4, 0
and $0, $5, 0
and $4, $0, 0
and $1, $5, 0
and $4, $1, 0
and $0, $0, 0
and $4, 0
or $4, $5, 0
or $4, $4, 0
or $0, $5, 0
or $4, $0, 0
or $1, $5, 0
or $4, $1, 0
or $0, $0, 0
or $4, 0
xor $4, $5, 0
xor $4, $4, 0
xor $0, $5, 0
xor $4, $0, 0
xor $1, $5, 0
xor $4, $1, 0
xor $0, $0, 0
xor $4, 0
nor $4, $5, 0
nor $4, $4, 0
nor $0, $5, 0
nor $4, $0, 0
nor $1, $5, 0
nor $4, $1, 0
nor $0, $0, 0
nor $4, 0
slt $4, $5, 0
slt $4, $4, 0
slt $0, $5, 0
slt $4, $0, 0
slt $1, $5, 0
slt $4, $1, 0
slt $0, $0, 0
slt $4, 0
sltu $4, $5, 0
sltu $4, $4, 0
sltu $0, $5, 0
sltu $4, $0, 0
sltu $1, $5, 0
sltu $4, $1, 0
sltu $0, $0, 0
sltu $4, 0
seq $4, $5, 0
seq $4, $4, 0
seq $0, $5, 0
seq $4, $0, 0
seq $1, $5, 0
seq $4, $1, 0
seq $0, $0, 0
seq $4, 0
sne $4, $5, 0
sne $4, $4, 0
sne $0, $5, 0
sne $4, $0, 0
sne $1, $5, 0
sne $4, $1, 0
sne $0, $0, 0
sne $4, 0
sge $4, $5, 0
sge $4, $4, 0
sge $0, $5, 0
sge $4, $0, 0
sge $1, $5, 0
sge $4, $1, 0
sge $0, $0, 0
sge $4, 0
sgt $4, $5, 0
sgt $4, $4, 0
sgt $0, $5, 0
sgt $4, $0, 0
sgt $1, $5, 0
sgt $4, $1, 0
sgt $0, $0, 0
sgt $4, 0
sle $4, $5, 0
sle $4, $4, 0
sle $0, $5, 0
sle $4, $0, 0
sle $1, $5, 0
sle $4, $1, 0
sle $0, $0, 0
sle $4, 0
sgeu $4, $5, 0
sgeu $4, $4, 0
sgeu $0, $5, 0
sgeu $4, $0, 0
sgeu $1, $5, 0
sgeu $4, $1, 0
sgeu $0, $0, 0
sgeu $4, 0
sgtu $4, $5, 0
sgtu $4, $4, 0
sgtu $0, $5, 0
sgtu $4, $0, 0
sgtu $1, $5, 0
sgtu $4, $1, 0
sgtu $0, $0, 0
sgtu $4, 0
sleu $4, $5, 0
sleu $4, $4, 0
sleu $0, $5, 0
sleu $4, $0, 0
sleu $1, $5, 0
sleu $4, $1, 0
sleu $0, $0, 0
sleu $4, 0
rol $4, $4, 0
rol $0, $5, 0
rol $4, $0, 0
rol $1, $5, 0
rol $4, $1, 0
rol $0, $0, 0
rol $4, 0
ror $4, $4, 0
ror $0, $5, 0
ror $4, $0, 0
ror $1, $5, 0
ror $4, $1, 0
ror $0, $0, 0
ror $4, 0
beq $0, 0, foo
beq $1, 0, foo
bne $4, 0, foo
bne $0, 0, foo
bne $1, 0, foo
blt $4, 0, foo
blt $0, 0, foo
blt $1, 0, foo
ble $4, 0, foo
ble $0, 0, foo
ble $1, 0, foo
bgt $4, 0, foo
bgt $0, 0, foo
bgt $1, 0, foo
bge $4, 0, foo
bge $0, 0, foo
bge $1, 0, foo
bltu $4, 0, foo
bltu $0, 0, foo
bltu $1, 0, foo
bleu $4, 0, foo
bleu $0, 0, foo
bleu $1, 0, foo
bgtu $4, 0, foo
bgtu $0, 0, foo
bgtu $1, 0, foo
bgeu $4, 0, foo
bgeu $0, 0, foo
bgeu $1, 0, foo
lw $4, 0($5)
lw $4, 0($4)
lw $4, 0
lw $0, 0($4)
lb $4, 0($5)
lb $4, 0($4)
lb $4, 0
lb $0, 0($4)
sw $4, 0($5)
sw $4, 0($4)
sw $4, 0
sw $0, 0($4)
sb $4, 0($5)
sb $4, 0($4)
sb $4, 0
sb $0, 0($4)
lh $4, 0($5)
lh $4, 0($4)
lh $4, 0
lh $0, 0($4)
lhu $4, 0($5)
lhu $4, 0($4)
lhu $4, 0
lhu $0, 0($4)
lbu $4, 0($5)
lbu $4, 0($4)
lbu $4, 0
lbu $0, 0($4)
sh $4, 0($5)
sh $4, 0($4)
sh $4, 0
sh $0, 0($4)
li $0, 0
addu $4, $5, 1
addu $4, $4, 1
addu $0, $5, 1
addu $4, $0, 1
addu $1, $5, 1
addu $4, $1, 1
addu $0, $0, 1
addu $4, 1
subu $4, $5, 1
subu $4, $4, 1
subu $0, $5, 1
subu $4, $0, 1
subu $1, $5, 1
subu $4, $1, 1
subu $0, $0, 1
subu $4, 1
and $4, $5, 1
and $4, $4, 1
and $0, $5, 1
and $4, $0, 1
and $1, $5, 1
and $4, $1, 1
and $0, $0, 1
and $4, 1
or $4, $5, 1
or $4, $4, 1
or $0, $5, 1
or $4, $0, 1
or $1, $5, 1
or $4, $1, 1
or $0, $0, 1
or $4, 1
xor $4, $5, 1
xor $4, $4, 1
xor $0, $5, 1
xor $4, $0, 1
xor $1, $5, 1
xor $4, $1, 1
xor $0, $0, 1
xor $4, 1
nor $4, $5, 1
nor $4, $4, 1
nor $0, $5, 1
nor $4, $0, 1
nor $1, $5, 1
nor $4, $1, 1
nor $0, $0, 1
nor $4, 1
slt $4, $5, 1
slt $4, $4, 1
slt $0, $5, 1
slt $4, $0, 1
slt $1, $5, 1
slt $4, $1, 1
slt $0, $0, 1
slt $4, 1
sltu $4, $5, 1
sltu $4, $4, 1
sltu $0, $5, 1
sltu $4, $0, 1
sltu $1, $5, 1
sltu $4, $1, 1
sltu $0, $0, 1
sltu $4, 1
seq $4, $5, 1
seq $4, $4, 1
seq $0, $5, 1
seq $4, $0, 1
seq $1, $5, 1
seq $4, $1, 1
seq $0, $0, 1
seq $4, 1
sne $4, $5, 1
sne $4, $4, 1
sne $0, $5, 1
sne $4, $0, 1
sne $1, $5, 1
sne $4, $1, 1
sne $0, $0, 1
sne $4, 1
sge $4, $5, 1
sge $4, $4, 1
sge $0, $5, 1
sge $4, $0, 1
sge $1, $5, 1
sge $4, $1, 1
sge $0, $0, 1
sge $4, 1
sgt $4, $5, 1
sgt $4, $4, 1
sgt $0, $5, 1
sgt $4, $0, 1
sgt $1, $5, 1
sgt $4, $1, 1
sgt $0, $0, 1
sgt $4, 1
sle $4, $5, 1
sle $4, $4, 1
sle $0, $5, 1
sle $4, $0, 1
sle $1, $5, 1
sle $4, $1, 1
sle $0, $0, 1
sle $4, 1
sgeu $4, $5, 1
sgeu $4, $4, 1
sgeu $0, $5, 1
sgeu $4, $0, 1
sgeu $1, $5, 1
sgeu $4, $1, 1
sgeu $0, $0, 1
sgeu $4, 1
sgtu $4, $5, 1
sgtu $4, $4, 1
sgtu $0, $5, 1
sgtu $4, $0, 1
sgtu $1, $5, 1
sgtu $4, $1, 1
sgtu $0, $0, 1
sgtu $4, 1
sleu $4, $5, 1
sleu $4, $4, 1
sleu $0, $5, 1
sleu $4, $0, 1
sleu $1, $5, 1
sleu $4, $1, 1
sleu $0, $0, 1
sleu $4, 1
rol $4, $5, 1
rol $4, $4, 1
rol $0, $5, 1
rol $4, $0, 1
rol $1, $5, 1
rol $4, $1, 1
rol $0, $0, 1
rol $4, 1
ror $4, $5, 1
ror $4, $4, 1
ror $0, $5, 1
ror $4, $0, 1
ror $1, $5, 1
ror $4, $1, 1
ror $0, $0, 1
ror $4, 1
beq $4, 1, foo
beq $0, 1, foo
beq $1, 1, foo
bne $4, 1, foo
bne $0, 1, foo
bne $1, 1, foo
blt $4, 1, foo
blt $0, 1, foo
blt $1, 1, foo
ble $4, 1, foo
ble $0, 1, foo
ble $1, 1, foo
bgt $4, 1, foo
bgt $0, 1, foo
bgt $1, 1, foo
bge $4, 1, foo
bge $0, 1, foo
bge $1, 1, foo
bltu $4, 1, foo
bltu $0, 1, foo
bltu $1, 1, foo
bleu $4, 1, foo
bleu $0, 1, foo
bleu $1, 1, foo
bgtu $4, 1, foo
bgtu $0, 1, foo
bgtu $1, 1, foo
bgeu $4, 1, foo
bgeu $0, 1, foo
bgeu $1, 1, foo
lw $4, 1($5)
lw $4, 1($4)
lw $4, 1
lw $0, 1($4)
lb $4, 1($5)
lb $4, 1($4)
lb $4, 1
lb $0, 1($4)
sw $4, 1($5)
sw $4, 1($4)
sw $4, 1
sw $0, 1($4)
sb $4, 1($5)
sb $4, 1($4)
sb $4, 1
sb $0, 1($4)
lh $4, 1($5)
lh $4, 1($4)
lh $4, 1
lh $0, 1($4)
lhu $4, 1($5)
lhu $4, 1($4)
lhu $4, 1
lhu $0, 1($4)
lbu $4, 1($5)
lbu $4, 1($4)
lbu $4, 1
lbu $0, 1($4)
sh $4, 1($5)
sh $4, 1($4)
sh $4, 1
sh $0, 1($4)
li $0, 1
addu $4, $5, -1
addu $4, $4, -1
addu $0, $5, -1
addu $4, $0, -1
addu $1, $5, -1
addu $4, $1, -1
addu $0, $0, -1
addu $4, -1
subu $4, $5, -1
subu $4, $4, -1
subu $0, $5, -1
subu $4, $0, -1
subu $1, $5, -1
subu $4, $1, -1
subu $0, $0, -1
subu $4, -1
and $4, $5, -1
and $4, $4, -1
and $0, $5, -1
and $4, $0, -1
and $1, $5, -1
and $4, $1, -1
and $0, $0, -1
and $4, -1
or $4, $5, -1
or $4, $4, -1
or $0, $5, -1
or $4, $0, -1
or $1, $5, -1
or $4, $1, -1
or $0, $0, -1
or $4, -1
xor $4, $5, -1
xor $4, $4, -1
xor $0, $5, -1
xor $4, $0, -1
xor $1, $5, -1
xor $4, $1, -1
xor $0, $0, -1
xor $4, -1
nor $4, $5, -1
nor $4, $4, -1
nor $0, $5, -1
nor $4, $0, -1
nor $1, $5, -1
nor $4, $1, -1
nor $0, $0, -1
nor $4, -1
slt $4, $5, -1
slt $4, $4, -1
slt $0, $5, -1
slt $4, $0, -1
slt $1, $5, -1
slt $4, $1, -1
slt $0, $0, -1
slt $4, -1
sltu $4, $4, -1
sltu $0, $5, -1
sltu $4, $0, -1
sltu $1, $5, -1
sltu $4, $1, -1
sltu $0, $0, -1
sltu $4, -1
seq $4, $5, -1
seq $4, $4, -1
seq $0, $5, -1
seq $4, $0, -1
seq $1, $5, -1
seq $4, $1, -1
seq $0, $0, -1
seq $4, -1
sne $4, $5, -1
sne $4, $4, -1
sne $0, $5, -1
sne $4, $0, -1
sne $1, $5, -1
sne $4, $1, -1
sne $0, $0, -1
sne $4, -1
sge $4, $5, -1
sge $4, $4, -1
sge $0, $5, -1
sge $4, $0, -1
sge $1, $5, -1
sge $4, $1, -1
sge $0, $0, -1
sge $4, -1
sgt $4, $5, -1
sgt $4, $4, -1
sgt $0, $5, -1
sgt $4, $0, -1
sgt $1, $5, -1
sgt $4, $1, -1
sgt $0, $0, -1
sgt $4, -1
sle $4, $5, -1
sle $4, $4, -1
sle $0, $5, -1
sle $4, $0, -1
sle $1, $5, -1
sle $4, $1, -1
sle $0, $0, -1
sle $4, -1
rol $4, $4, -1
rol $0, $5, -1
rol $4, $0, -1
rol $1, $5, -1
rol $4, $1, -1
rol $0, $0, -1
rol $4, -1
ror $4, $4, -1
ror $0, $5, -1
ror $4, $0, -1
ror $1, $5, -1
ror $4, $1, -1
ror $0, $0, -1
ror $4, -1
beq $4, -1, foo
beq $0, -1, foo
beq $1, -1, foo
bne $4, -1, foo
bne $0, -1, foo
bne $1, -1, foo
blt $4, -1, foo
blt $0, -1, foo
blt $1, -1, foo
ble $4, -1, foo
ble $0, -1, foo
ble $1, -1, foo
bgt $4, -1, foo
bgt $0, -1, foo
bgt $1, -1, foo
bge $4, -1, foo
bge $0, -1, foo
bge $1, -1, foo
bltu $4, -1, foo
bltu $0, -1, foo
bltu $1, -1, foo
bleu $4, -1, foo
bleu $0, -1, foo
bleu $1, -1, foo
bgtu $4, -1, foo
bgtu $0, -1, foo
bgtu $1, -1, foo
bgeu $4, -1, foo
bgeu $0, -1, foo
bgeu $1, -1, foo
lw $4, -1($5)
lw $4, -1($4)
lw $4, -1
lw $0, -1($4)
lb $4, -1($5)
lb $4, -1($4)
lb $4, -1
lb $0, -1($4)
sw $4, -1($5)
sw $4, -1($4)
sw $4, -1
sw $0, -1($4)
sb $4, -1($5)
sb $4, -1($4)
sb $4, -1
sb $0, -1($4)
lh $4, -1($5)
lh $4, -1($4)
lh $4, -1
lh $0, -1($4)
lhu $4, -1($5)
lhu $4, -1($4)
lhu $4, -1
lhu $0, -1($4)
lbu $4, -1($5)
lbu $4, -1($4)
lbu $4, -1
lbu $0, -1($4)
sh $4, -1($5)
sh $4, -1($4)
sh $4, -1
sh $0, -1($4)
li $0, -1
addu $4, $5, 2
addu $4, $4, 2
addu $0, $5, 2
addu $4, $0, 2
addu $1, $5, 2
addu $4, $1, 2
addu $0, $0, 2
addu $4, 2
subu $4, $5, 2
subu $4, $4, 2
subu $0, $5, 2
subu $4, $0, 2
subu $1, $5, 2
subu $4, $1, 2
subu $0, $0, 2
subu $4, 2
and $4, $5, 2
and $4, $4, 2
and $0, $5, 2
and $4, $0, 2
and $1, $5, 2
and $4, $1, 2
and $0, $0, 2
and $4, 2
or $4, $5, 2
or $4, $4, 2
or $0, $5, 2
or $4, $0, 2
or $1, $5, 2
or $4, $1, 2
or $0, $0, 2
or $4, 2
xor $4, $5, 2
xor $4, $4, 2
xor $0, $5, 2
xor $4, $0, 2
xor $1, $5, 2
xor $4, $1, 2
xor $0, $0, 2
xor $4, 2
nor $4, $5, 2
nor $4, $4, 2
nor $0, $5, 2
nor $4, $0, 2
nor $1, $5, 2
nor $4, $1, 2
nor $0, $0, 2
nor $4, 2
slt $4, $5, 2
slt $4, $4, 2
slt $0, $5, 2
slt $4, $0, 2
slt $1, $5, 2
slt $4, $1, 2
slt $0, $0, 2
slt $4, 2
sltu $4, $5, 2
sltu $4, $4, 2
sltu $0, $5, 2
sltu $4, $0, 2
sltu $1, $5, 2
sltu $4, $1, 2
sltu $0, $0, 2
sltu $4, 2
seq $4, $5, 2
seq $4, $4, 2
seq $0, $5, 2
seq $4, $0, 2
seq $1, $5, 2
seq $4, $1, 2
seq $0, $0, 2
seq $4, 2
sne $4, $5, 2
sne $4, $4, 2
sne $0, $5, 2
sne $4, $0, 2
sne $1, $5, 2
sne $4, $1, 2
sne $0, $0, 2
sne $4, 2
sge $4, $5, 2
sge $4, $4, 2
sge $0, $5, 2
sge $4, $0, 2
sge $1, $5, 2
sge $4, $1, 2
sge $0, $0, 2
sge $4, 2
sgt $4, $5, 2
sgt $4, $4, 2
sgt $0, $5, 2
sgt $4, $0, 2
sgt $1, $5, 2
sgt $4, $1, 2
sgt $0, $0, 2
sgt $4, 2
sle $4, $5, 2
sle $4, $4, 2
sle $0, $5, 2
sle $4, $0, 2
sle $1, $5, 2
sle $4, $1, 2
sle $0, $0, 2
sle $4, 2
sgeu $4, $5, 2
sgeu $4, $4, 2
sgeu $0, $5, 2
sgeu $4, $0, 2
sgeu $1, $5, 2
sgeu $4, $1, 2
sgeu $0, $0, 2
sgeu $4, 2
sgtu $4, $5, 2
sgtu $4, $4, 2
sgtu $0, $5, 2
sgtu $4, $0, 2
sgtu $1, $5, 2
sgtu $4, $1, 2
sgtu $0, $0, 2
sgtu $4, 2
sleu $4, $5, 2
sleu $4, $4, 2
sleu $0, $5, 2
sleu $4, $0, 2
sleu $1, $5, 2
sleu $4, $1, 2
sleu $0, $0, 2
sleu $4, 2
rol $4, $5, 2
rol $4, $4, 2
rol $0, $5, 2
rol $4, $0, 2
rol $1, $5, 2
rol $4, $1, 2
rol $0, $0, 2
rol $4, 2
ror $4, $5, 2
ror $4, $4, 2
ror $0, $5, 2
ror $4, $0, 2
ror $1, $5, 2
ror $4, $1, 2
ror $0, $0, 2
ror $4, 2
beq $4, 2, foo
beq $0, 2, foo
beq $1, 2, foo
bne $4, 2, foo
bne $0, 2, foo
bne $1, 2, foo
blt $4, 2, foo
blt $0, 2, foo
blt $1, 2, foo
ble $4, 2, foo
ble $0, 2, foo
ble $1, 2, foo
bgt $4, 2, foo
bgt $0, 2, foo
bgt $1, 2, foo
bge $4, 2, foo
bge $0, 2, foo
bge $1, 2, foo
bltu $4, 2, foo
bltu $0, 2, foo
bltu $1, 2, foo
bleu $4, 2, foo
bleu $0, 2, foo
bleu $1, 2, foo
bgtu $4, 2, foo
bgtu $0, 2, foo
bgtu $1, 2, foo
bgeu $4, 2, foo
bgeu $0, 2, foo
bgeu $1, 2, foo
lw $4, 2($5)
lw $4, 2($4)
lw $4, 2
lw $0, 2($4)
lb $4, 2($5)
lb $4, 2($4)
lb $4, 2
lb $0, 2($4)
sw $4, 2($5)
sw $4, 2($4)
sw $4, 2
sw $0, 2($4)
sb $4, 2($5)
sb $4, 2($4)
sb $4, 2
sb $0, 2($4)
lh $4, 2($5)
lh $4, 2($4)
lh $4, 2
lh $0, 2($4)
lhu $4, 2($5)
lhu $4, 2($4)
lhu $4, 2
lhu $0, 2($4)
lbu $4, 2($5)
lbu $4, 2($4)
lbu $4, 2
lbu $0, 2($4)
sh $4, 2($5)
sh $4, 2($4)
sh $4, 2
sh $0, 2($4)
li $4, 2
li $0, 2
addu $4, $5, 32767
addu $4, $4, 32767
addu $0, $5, 32767
addu $4, $0, 32767
addu $1, $5, 32767
addu $4, $1, 32767
addu $0, $0, 32767
addu $4, 32767
subu $4, $5, 32767
subu $4, $4, 32767
subu $0, $5, 32767
subu $4, $0, 32767
subu $1, $5, 32767
subu $4, $1, 32767
subu $0, $0, 32767
subu $4, 32767
and $4, $5, 32767
and $4, $4, 32767
and $0, $5, 32767
and $4, $0, 32767
and $1, $5, 32767
and $4, $1, 32767
and $0, $0, 32767
and $4, 32767
or $4, $5, 32767
or $4, $4, 32767
or $0, $5, 32767
or $4, $0, 32767
or $1, $5, 32767
or $4, $1, 32767
or $0, $0, 32767
or $4, 32767
xor $4, $5, 32767
xor $4, $4, 32767
xor $0, $5, 32767
xor $4, $0, 32767
xor $1, $5, 32767
xor $4, $1, 32767
xor $0, $0, 32767
xor $4, 32767
nor $4, $5, 32767
nor $4, $4, 32767
nor $0, $5, 32767
nor $4, $0, 32767
nor $1, $5, 32767
nor $4, $1, 32767
nor $0, $0, 32767
nor $4, 32767
slt $4, $5, 32767
slt $4, $4, 32767
slt $0, $5, 32767
slt $4, $0, 32767
slt $1, $5, 32767
slt $4, $1, 32767
slt $0, $0, 32767
slt $4, 32767
sltu $4, $5, 32767
sltu $4, $4, 32767
sltu $0, $5, 32767
sltu $4, $0, 32767
sltu $1, $5, 32767
sltu $4, $1, 32767
sltu $0, $0, 32767
sltu $4, 32767
seq $4, $5, 32767
seq $4, $4, 32767
seq $0, $5, 32767
seq $4, $0, 32767
seq $1, $5, 32767
seq $4, $1, 32767
seq $0, $0, 32767
seq $4, 32767
sne $4, $5, 32767
sne $4, $4, 32767
sne $0, $5, 32767
sne $4, $0, 32767
sne $1, $5, 32767
sne $4, $1, 32767
sne $0, $0, 32767
sne $4, 32767
sge $4, $5, 32767
sge $4, $4, 32767
sge $0, $5, 32767
sge $4, $0, 32767
sge $1, $5, 32767
sge $4, $1, 32767
sge $0, $0, 32767
sge $4, 32767
sgt $4, $5, 32767
sgt $4, $4, 32767
sgt $0, $5, 32767
sgt $4, $0, 32767
sgt $1, $5, 32767
sgt $4, $1, 32767
sgt $0, $0, 32767
sgt $4, 32767
sle $4, $5, 32767
sle $4, $4, 32767
sle $0, $5, 32767
sle $4, $0, 32767
sle $1, $5, 32767
sle $4, $1, 32767
sle $0, $0, 32767
sle $4, 32767
sgeu $4, $5, 32767
sgeu $4, $4, 32767
sgeu $0, $5, 32767
sgeu $4, $0, 32767
sgeu $1, $5, 32767
sgeu $4, $1, 32767
sgeu $0, $0, 32767
sgeu $4, 32767
sgtu $4, $5, 32767
sgtu $4, $4, 32767
sgtu $0, $5, 32767
sgtu $4, $0, 32767
sgtu $1, $5, 32767
sgtu $4, $1, 32767
sgtu $0, $0, 32767
sgtu $4, 32767
sleu $4, $5, 32767
sleu $4, $4, 32767
sleu $0, $5, 32767
sleu $4, $0, 32767
sleu $1, $5, 32767
sleu $4, $1, 32767
sleu $0, $0, 32767
sleu $4, 32767
rol $4, $4, 32767
rol $0, $5, 32767
rol $4, $0, 32767
rol $1, $5, 32767
rol $4, $1, 32767
rol $0, $0, 32767
rol $4, 32767
ror $4, $4, 32767
ror $0, $5, 32767
ror $4, $0, 32767
ror $1, $5, 32767
ror $4, $1, 32767
ror $0, $0, 32767
ror $4, 32767
beq $4, 32767, foo
beq $0, 32767, foo
beq $1, 32767, foo
bne $4, 32767, foo
bne $0, 32767, foo
bne $1, 32767, foo
blt $4, 32767, foo
blt $0, 32767, foo
blt $1, 32767, foo
ble $4, 32767, foo
ble $0, 32767, foo
ble $1, 32767, foo
bgt $4, 32767, foo
bgt $0, 32767, foo
bgt $1, 32767, foo
bge $4, 32767, foo
bge $0, 32767, foo
bge $1, 32767, foo
bltu $4, 32767, foo
bltu $0, 32767, foo
bltu $1, 32767, foo
bleu $4, 32767, foo
bleu $0, 32767, foo
bleu $1, 32767, foo
bgtu $4, 32767, foo
bgtu $0, 32767, foo
bgtu $1, 32767, foo
bgeu $4, 32767, foo
bgeu $0, 32767, foo
bgeu $1, 32767, foo
lw $4, 32767($5)
lw $4, 32767($4)
lw $4, 32767
lw $0, 32767($4)
lb $4, 32767($5)
lb $4, 32767($4)
lb $4, 32767
lb $0, 32767($4)
sw $4, 32767($5)
sw $4, 32767($4)
sw $4, 32767
sw $0, 32767($4)
sb $4, 32767($5)
sb $4, 32767($4)
sb $4, 32767
sb $0, 32767($4)
lh $4, 32767($5)
lh $4, 32767($4)
lh $4, 32767
lh $0, 32767($4)
lhu $4, 32767($5)
lhu $4, 32767($4)
lhu $4, 32767
lhu $0, 32767($4)
lbu $4, 32767($5)
lbu $4, 32767($4)
lbu $4, 32767
lbu $0, 32767($4)
sh $4, 32767($5)
sh $4, 32767($4)
sh $4, 32767
sh $0, 32767($4)
li $4, 32767
li $0, 32767
addu $4, $5, 32768
addu $4, $4, 32768
addu $0, $5, 32768
addu $4, $0, 32768
addu $1, $5, 32768
addu $4, $1, 32768
addu $0, $0, 32768
addu $4, 32768
subu $4, $5, 32768
subu $4, $4, 32768
subu $0, $5, 32768
subu $4, $0, 32768
subu $1, $5, 32768
subu $4, $1, 32768
subu $0, $0, 32768
subu $4, 32768
and $4, $5, 32768
and $4, $4, 32768
and $0, $5, 32768
and $4, $0, 32768
and $1, $5, 32768
and $4, $1, 32768
and $0, $0, 32768
and $4, 32768
or $4, $5, 32768
or $4, $4, 32768
or $0, $5, 32768
or $4, $0, 32768
or $1, $5, 32768
or $4, $1, 32768
or $0, $0, 32768
or $4, 32768
xor $4, $5, 32768
xor $4, $4, 32768
xor $0, $5, 32768
xor $4, $0, 32768
xor $1, $5, 32768
xor $4, $1, 32768
xor $0, $0, 32768
xor $4, 32768
nor $4, $5, 32768
nor $4, $4, 32768
nor $0, $5, 32768
nor $4, $0, 32768
nor $1, $5, 32768
nor $4, $1, 32768
nor $0, $0, 32768
nor $4, 32768
slt $4, $4, 32768
slt $0, $0, 32768
slt $4, 32768
sltu $4, $4, 32768
sltu $0, $0, 32768
sltu $4, 32768
seq $4, $5, 32768
seq $4, $4, 32768
seq $0, $5, 32768
seq $4, $0, 32768
seq $1, $5, 32768
seq $4, $1, 32768
seq $0, $0, 32768
seq $4, 32768
sne $4, $5, 32768
sne $4, $4, 32768
sne $0, $5, 32768
sne $4, $0, 32768
sne $1, $5, 32768
sne $4, $1, 32768
sne $0, $0, 32768
sne $4, 32768
sge $4, $5, 32768
sge $4, $4, 32768
sge $0, $5, 32768
sge $4, $0, 32768
sge $1, $5, 32768
sge $4, $1, 32768
sge $0, $0, 32768
sge $4, 32768
sgt $4, $5, 32768
sgt $4, $4, 32768
sgt $0, $5, 32768
sgt $4, $0, 32768
sgt $1, $5, 32768
sgt $4, $1, 32768
sgt $0, $0, 32768
sgt $4, 32768
sle $4, $5, 32768
sle $4, $4, 32768
sle $0, $5, 32768
sle $4, $0, 32768
sle $1, $5, 32768
sle $4, $1, 32768
sle $0, $0, 32768
sle $4, 32768
sgeu $4, $5, 32768
sgeu $4, $4, 32768
sgeu $0, $5, 32768
sgeu $4, $0, 32768
sgeu $1, $5, 32768
sgeu $4, $1, 32768
sgeu $0, $0, 32768
sgeu $4, 32768
sgtu $4, $5, 32768
sgtu $4, $4, 32768
sgtu $0, $5, 32768
sgtu $4, $0, 32768
sgtu $1, $5, 32768
sgtu $4, $1, 32768
sgtu $0, $0, 32768
sgtu $4, 32768
sleu $4, $5, 32768
sleu $4, $4, 32768
sleu $0, $5, 32768
sleu $4, $0, 32768
sleu $1, $5, 32768
sleu $4, $1, 32768
sleu $0, $0, 32768
sleu $4, 32768
beq $4, 32768, foo
beq $0, 32768, foo
beq $1, 32768, foo
bne $4, 32768, foo
bne $0, 32768, foo
bne $1, 32768, foo
blt $4, 32768, foo
blt $0, 32768, foo
blt $1, 32768, foo
ble $4, 32768, foo
ble $0, 32768, foo
ble $1, 32768, foo
bgt $4, 32768, foo
bgt $0, 32768, foo
bgt $1, 32768, foo
bge $4, 32768, foo
bge $0, 32768, foo
bge $1, 32768, foo
bltu $4, 32768, foo
bltu $0, 32768, foo
bltu $1, 32768, foo
bleu $4, 32768, foo
bleu $0, 32768, foo
bleu $1, 32768, foo
bgtu $4, 32768, foo
bgtu $0, 32768, foo
bgtu $1, 32768, foo
bgeu $4, 32768, foo
bgeu $0, 32768, foo
bgeu $1, 32768, foo
lb $4, 32768($5)
lb $4, 32768($4)
lb $4, 32768
sw $4, 32768($5)
sw $4, 32768
sw $0, 32768($4)
sb $4, 32768($5)
sb $4, 32768($4)
sb $4, 32768
sb $0, 32768($4)
lh $4, 32768($5)
lh $4, 32768($4)
lh $4, 32768
lhu $4, 32768($5)
lhu $4, 32768($4)
lhu $4, 32768
lbu $4, 32768($5)
lbu $4, 32768($4)
lbu $4, 32768
sh $4, 32768($5)
sh $4, 32768($4)
sh $4, 32768
sh $0, 32768($4)
li $0, 32768
addu $4, $5, 65535
addu $4, $4, 65535
addu $0, $5, 65535
addu $4, $0, 65535
addu $1, $5, 65535
addu $4, $1, 65535
addu $0, $0, 65535
addu $4, 65535
subu $4, $5, 65535
subu $4, $4, 65535
subu $0, $5, 65535
subu $4, $0, 65535
subu $1, $5, 65535
subu $4, $1, 65535
subu $0, $0, 65535
subu $4, 65535
and $4, $5, 65535
and $4, $4, 65535
and $0, $5, 65535
and $4, $0, 65535
and $1, $5, 65535
and $4, $1, 65535
and $0, $0, 65535
and $4, 65535
or $4, $5, 65535
or $4, $4, 65535
or $0, $5, 65535
or $4, $0, 65535
or $1, $5, 65535
or $4, $1, 65535
or $0, $0, 65535
or $4, 65535
xor $4, $5, 65535
xor $4, $4, 65535
xor $0, $5, 65535
xor $4, $0, 65535
xor $1, $5, 65535
xor $4, $1, 65535
xor $0, $0, 65535
xor $4, 65535
nor $4, $5, 65535
nor $4, $4, 65535
nor $0, $5, 65535
nor $4, $0, 65535
nor $1, $5, 65535
nor $4, $1, 65535
nor $0, $0, 65535
nor $4, 65535
slt $4, $4, 65535
slt $0, $0, 65535
slt $4, 65535
sltu $4, $4, 65535
sltu $0, $0, 65535
sltu $4, 65535
seq $4, $5, 65535
seq $4, $4, 65535
seq $0, $5, 65535
seq $4, $0, 65535
seq $1, $5, 65535
seq $4, $1, 65535
seq $0, $0, 65535
seq $4, 65535
sne $4, $5, 65535
sne $4, $4, 65535
sne $0, $5, 65535
sne $4, $0, 65535
sne $1, $5, 65535
sne $4, $1, 65535
sne $0, $0, 65535
sne $4, 65535
sge $4, $5, 65535
sge $4, $4, 65535
sge $0, $5, 65535
sge $4, $0, 65535
sge $1, $5, 65535
sge $4, $1, 65535
sge $0, $0, 65535
sge $4, 65535
sgt $4, $5, 65535
sgt $4, $4, 65535
sgt $0, $5, 65535
sgt $4, $0, 65535
sgt $1, $5, 65535
sgt $4, $1, 65535
sgt $0, $0, 65535
sgt $4, 65535
sle $4, $5, 65535
sle $4, $4, 65535
sle $0, $5, 65535
sle $4, $0, 65535
sle $1, $5, 65535
sle $4, $1, 65535
sle $0, $0, 65535
sle $4, 65535
sgeu $4, $5, 65535
sgeu $4, $4, 65535
sgeu $0, $5, 65535
sgeu $4, $0, 65535
sgeu $1, $5, 65535
sgeu $4, $1, 65535
sgeu $0, $0, 65535
sgeu $4, 65535
sgtu $4, $5, 65535
sgtu $4, $4, 65535
sgtu $0, $5, 65535
sgtu $4, $0, 65535
sgtu $1, $5, 65535
sgtu $4, $1, 65535
sgtu $0, $0, 65535
sgtu $4, 65535
sleu $4, $5, 65535
sleu $4, $4, 65535
sleu $0, $5, 65535
sleu $4, $0, 65535
sleu $1, $5, 65535
sleu $4, $1, 65535
sleu $0, $0, 65535
sleu $4, 65535
beq $4, 65535, foo
beq $0, 65535, foo
beq $1, 65535, foo
bne $4, 65535, foo
bne $0, 65535, foo
bne $1, 65535, foo
blt $4, 65535, foo
blt $0, 65535, foo
blt $1, 65535, foo
ble $4, 65535, foo
ble $0, 65535, foo
ble $1, 65535, foo
bgt $4, 65535, foo
bgt $0, 65535, foo
bgt $1, 65535, foo
bge $4, 65535, foo
bge $0, 65535, foo
bge $1, 65535, foo
bltu $4, 65535, foo
bltu $0, 65535, foo
bltu $1, 65535, foo
bleu $4, 65535, foo
bleu $0, 65535, foo
bleu $1, 65535, foo
bgtu $4, 65535, foo
bgtu $0, 65535, foo
bgtu $1, 65535, foo
bgeu $4, 65535, foo
bgeu $0, 65535, foo
bgeu $1, 65535, foo
lw $4, 65535($5)
lw $4, 65535($4)
lw $4, 65535
lb $4, 65535($5)
lb $4, 65535($4)
lb $4, 65535
sw $4, 65535($5)
sw $4, 65535($4)
sw $4, 65535
sw $0, 65535($4)
sb $4, 65535($5)
sb $4, 65535($4)
sb $4, 65535
sb $0, 65535($4)
lh $4, 65535($5)
lh $4, 65535($4)
lh $4, 65535
lhu $4, 65535($5)
lhu $4, 65535($4)
lhu $4, 65535
lbu $4, 65535($5)
lbu $4, 65535($4)
lbu $4, 65535
sh $4, 65535($5)
sh $4, 65535($4)
sh $4, 65535
sh $0, 65535($4)
li $4, 65535
li $0, 65535
addu $4, $5, 65536
addu $4, $4, 65536
addu $0, $5, 65536
addu $4, $0, 65536
addu $1, $5, 65536
addu $4, $1, 65536
addu $0, $0, 65536
addu $4, 65536
subu $4, $5, 65536
subu $4, $4, 65536
subu $0, $5, 65536
subu $4, $0, 65536
subu $1, $5, 65536
subu $4, $1, 65536
subu $0, $0, 65536
subu $4, 65536
and $4, $5, 65536
and $4, $4, 65536
and $0, $5, 65536
and $4, $0, 65536
and $1, $5, 65536
and $4, $1, 65536
and $0, $0, 65536
and $4, 65536
or $4, $5, 65536
or $4, $4, 65536
or $0, $5, 65536
or $4, $0, 65536
or $1, $5, 65536
or $4, $1, 65536
or $0, $0, 65536
or $4, 65536
xor $4, $5, 65536
xor $4, $4, 65536
xor $0, $5, 65536
xor $4, $0, 65536
xor $1, $5, 65536
xor $4, $1, 65536
xor $0, $0, 65536
xor $4, 65536
nor $4, $5, 65536
nor $4, $4, 65536
nor $0, $5, 65536
nor $4, $0, 65536
nor $1, $5, 65536
nor $4, $1, 65536
nor $0, $0, 65536
nor $4, 65536
slt $4, $4, 65536
slt $0, $0, 65536
slt $4, 65536
sltu $4, $4, 65536
sltu $0, $0, 65536
sltu $4, 65536
seq $4, $5, 65536
seq $4, $4, 65536
seq $0, $5, 65536
seq $4, $0, 65536
seq $1, $5, 65536
seq $4, $1, 65536
seq $0, $0, 65536
seq $4, 65536
sne $4, $5, 65536
sne $4, $4, 65536
sne $0, $5, 65536
sne $4, $0, 65536
sne $1, $5, 65536
sne $4, $1, 65536
sne $0, $0, 65536
sne $4, 65536
sge $4, $5, 65536
sge $4, $4, 65536
sge $0, $5, 65536
sge $4, $0, 65536
sge $1, $5, 65536
sge $4, $1, 65536
sge $0, $0, 65536
sge $4, 65536
sgt $4, $5, 65536
sgt $4, $4, 65536
sgt $0, $5, 65536
sgt $4, $0, 65536
sgt $1, $5, 65536
sgt $4, $1, 65536
sgt $0, $0, 65536
sgt $4, 65536
sle $4, $5, 65536
sle $4, $4, 65536
sle $0, $5, 65536
sle $4, $0, 65536
sle $1, $5, 65536
sle $4, $1, 65536
sle $0, $0, 65536
sle $4, 65536
sgeu $4, $5, 65536
sgeu $4, $4, 65536
sgeu $0, $5, 65536
sgeu $4, $0, 65536
sgeu $1, $5, 65536
sgeu $4, $1, 65536
sgeu $0, $0, 65536
sgeu $4, 65536
sgtu $4, $5, 65536
sgtu $4, $4, 65536
sgtu $0, $5, 65536
sgtu $4, $0, 65536
sgtu $1, $5, 65536
sgtu $4, $1, 65536
sgtu $0, $0, 65536
sgtu $4, 65536
sleu $4, $5, 65536
sleu $4, $4, 65536
sleu $0, $5, 65536
sleu $4, $0, 65536
sleu $1, $5, 65536
sleu $4, $1, 65536
sleu $0, $0, 65536
sleu $4, 65536
beq $4, 65536, foo
beq $0, 65536, foo
beq $1, 65536, foo
bne $4, 65536, foo
bne $0, 65536, foo
bne $1, 65536, foo
blt $4, 65536, foo
blt $0, 65536, foo
blt $1, 65536, foo
ble $4, 65536, foo
ble $0, 65536, foo
ble $1, 65536, foo
bgt $4, 65536, foo
bgt $0, 65536, foo
bgt $1, 65536, foo
bge $4, 65536, foo
bge $0, 65536, foo
bge $1, 65536, foo
bltu $4, 65536, foo
bltu $0, 65536, foo
bltu $1, 65536, foo
bleu $4, 65536, foo
bleu $0, 65536, foo
bleu $1, 65536, foo
bgtu $4, 65536, foo
bgtu $0, 65536, foo
bgtu $1, 65536, foo
bgeu $4, 65536, foo
bgeu $0, 65536, foo
bgeu $1, 65536, foo
lw $4, 65536($5)
lw $4, 65536($4)
lw $4, 65536
lb $4, 65536($5)
lb $4, 65536($4)
lb $4, 65536
sw $4, 65536($5)
sw $4, 65536($4)
sw $4, 65536
sw $0, 65536($4)
sb $4, 65536($5)
sb $4, 65536($4)
sb $4, 65536
sb $0, 65536($4)
lh $4, 65536($5)
lh $4, 65536($4)
lh $4, 65536
lhu $4, 65536($5)
lhu $4, 65536($4)
lhu $4, 65536
lbu $4, 65536($5)
lbu $4, 65536($4)
lbu $4, 65536
sh $4, 65536($5)
sh $4, 65536($4)
sh $4, 65536
sh $0, 65536($4)
li $0, 65536
addu $4, $5, 2147483647
addu $4, $4, 2147483647
addu $0, $5, 2147483647
addu $4, $0, 2147483647
addu $1, $5, 2147483647
addu $4, $1, 2147483647
addu $0, $0, 2147483647
addu $4, 2147483647
subu $4, $5, 2147483647
subu $4, $4, 2147483647
subu $0, $5, 2147483647
subu $4, $0, 2147483647
subu $1, $5, 2147483647
subu $4, $1, 2147483647
subu $0, $0, 2147483647
subu $4, 2147483647
and $4, $5, 2147483647
and $4, $4, 2147483647
and $0, $5, 2147483647
and $4, $0, 2147483647
and $1, $5, 2147483647
and $4, $1, 2147483647
and $0, $0, 2147483647
and $4, 2147483647
or $4, $5, 2147483647
or $4, $4, 2147483647
or $0, $5, 2147483647
or $4, $0, 2147483647
or $1, $5, 2147483647
or $4, $1, 2147483647
or $0, $0, 2147483647
or $4, 2147483647
xor $4, $5, 2147483647
xor $4, $4, 2147483647
xor $0, $5, 2147483647
xor $4, $0, 2147483647
xor $1, $5, 2147483647
xor $4, $1, 2147483647
xor $0, $0, 2147483647
xor $4, 2147483647
nor $4, $5, 2147483647
nor $4, $4, 2147483647
nor $0, $5, 2147483647
nor $4, $0, 2147483647
nor $1, $5, 2147483647
nor $4, $1, 2147483647
nor $0, $0, 2147483647
nor $4, 2147483647
slt $4, $4, 2147483647
slt $0, $0, 2147483647
slt $4, 2147483647
sltu $4, $4, 2147483647
sltu $0, $0, 2147483647
sltu $4, 2147483647
seq $4, $5, 2147483647
seq $4, $4, 2147483647
seq $0, $5, 2147483647
seq $4, $0, 2147483647
seq $1, $5, 2147483647
seq $4, $1, 2147483647
seq $0, $0, 2147483647
seq $4, 2147483647
sne $4, $5, 2147483647
sne $4, $4, 2147483647
sne $0, $5, 2147483647
sne $4, $0, 2147483647
sne $1, $5, 2147483647
sne $4, $1, 2147483647
sne $0, $0, 2147483647
sne $4, 2147483647
sge $4, $5, 2147483647
sge $4, $4, 2147483647
sge $0, $5, 2147483647
sge $4, $0, 2147483647
sge $1, $5, 2147483647
sge $4, $1, 2147483647
sge $0, $0, 2147483647
sge $4, 2147483647
sgt $4, $5, 2147483647
sgt $4, $4, 2147483647
sgt $0, $5, 2147483647
sgt $4, $0, 2147483647
sgt $1, $5, 2147483647
sgt $4, $1, 2147483647
sgt $0, $0, 2147483647
sgt $4, 2147483647
sle $4, $5, 2147483647
sle $4, $4, 2147483647
sle $0, $5, 2147483647
sle $4, $0, 2147483647
sle $1, $5, 2147483647
sle $4, $1, 2147483647
sle $0, $0, 2147483647
sle $4, 2147483647
sgeu $4, $5, 2147483647
sgeu $4, $4, 2147483647
sgeu $0, $5, 2147483647
sgeu $4, $0, 2147483647
sgeu $1, $5, 2147483647
sgeu $4, $1, 2147483647
sgeu $0, $0, 2147483647
sgeu $4, 2147483647
sgtu $4, $5, 2147483647
sgtu $4, $4, 2147483647
sgtu $0, $5, 2147483647
sgtu $4, $0, 2147483647
sgtu $1, $5, 2147483647
sgtu $4, $1, 2147483647
sgtu $0, $0, 2147483647
sgtu $4, 2147483647
sleu $4, $5, 2147483647
sleu $4, $4, 2147483647
sleu $0, $5, 2147483647
sleu $4, $0, 2147483647
sleu $1, $5, 2147483647
sleu $4, $1, 2147483647
sleu $0, $0, 2147483647
sleu $4, 2147483647
beq $4, 2147483647, foo
beq $0, 2147483647, foo
beq $1, 2147483647, foo
bne $4, 2147483647, foo
bne $0, 2147483647, foo
bne $1, 2147483647, foo
blt $4, 2147483647, foo
blt $0, 2147483647, foo
blt $1, 2147483647, foo
ble $4, 2147483647, foo
ble $0, 2147483647, foo
ble $1, 2147483647, foo
bgt $4, 2147483647, foo
bgt $0, 2147483647, foo
bgt $1, 2147483647, foo
bge $4, 2147483647, foo
bge $0, 2147483647, foo
bge $1, 2147483647, foo
bltu $4, 2147483647, foo
bltu $0, 2147483647, foo
bltu $1, 2147483647, foo
bleu $4, 2147483647, foo
bleu $0, 2147483647, foo
bleu $1, 2147483647, foo
bgtu $4, 2147483647, foo
bgtu $0, 2147483647, foo
bgtu $1, 2147483647, foo
bgeu $4, 2147483647, foo
bgeu $0, 2147483647, foo
bgeu $1, 2147483647, foo
lw $4, 2147483647($5)
lw $4, 2147483647($4)
lw $4, 2147483647
lb $4, 2147483647($5)
lb $4, 2147483647($4)
lb $4, 2147483647
sw $4, 2147483647($5)
sw $4, 2147483647($4)
sw $4, 2147483647
sw $0, 2147483647($4)
sb $4, 2147483647($5)
sb $4, 2147483647($4)
sb $4, 2147483647
sb $0, 2147483647($4)
lh $4, 2147483647($5)
lh $4, 2147483647($4)
lh $4, 2147483647
lhu $4, 2147483647($5)
lhu $4, 2147483647($4)
lhu $4, 2147483647
lbu $4, 2147483647($5)
lbu $4, 2147483647($4)
lbu $4, 2147483647
sh $4, 2147483647($5)
sh $4, 2147483647($4)
sh $4, 2147483647
sh $0, 2147483647($4)
li $4, 2147483647
li $0, 2147483647
addu $4, $5, 2147483648
addu $4, $4, 2147483648
addu $0, $5, 2147483648
addu $4, $0, 2147483648
addu $1, $5, 2147483648
addu $4, $1, 2147483648
addu $0, $0, 2147483648
addu $4, 2147483648
subu $4, $5, 2147483648
subu $4, $4, 2147483648
subu $0, $5, 2147483648
subu $4, $0, 2147483648
subu $1, $5, 2147483648
subu $4, $1, 2147483648
subu $0, $0, 2147483648
subu $4, 2147483648
and $4, $5, 2147483648
and $4, $4, 2147483648
and $0, $5, 2147483648
and $4, $0, 2147483648
and $1, $5, 2147483648
and $4, $1, 2147483648
and $0, $0, 2147483648
and $4, 2147483648
or $4, $5, 2147483648
or $4, $4, 2147483648
or $0, $5, 2147483648
or $4, $0, 2147483648
or $1, $5, 2147483648
or $4, $1, 2147483648
or $0, $0, 2147483648
or $4, 2147483648
xor $4, $5, 2147483648
xor $4, $4, 2147483648
xor $0, $5, 2147483648
xor $4, $0, 2147483648
xor $1, $5, 2147483648
xor $4, $1, 2147483648
xor $0, $0, 2147483648
xor $4, 2147483648
nor $4, $5, 2147483648
nor $4, $4, 2147483648
nor $0, $5, 2147483648
nor $4, $0, 2147483648
nor $1, $5, 2147483648
nor $4, $1, 2147483648
nor $0, $0, 2147483648
nor $4, 2147483648
slt $4, $4, 2147483648
slt $0, $0, 2147483648
slt $4, 2147483648
sltu $4, $4, 2147483648
sltu $0, $0, 2147483648
sltu $4, 2147483648
seq $4, $5, 2147483648
seq $4, $4, 2147483648
seq $0, $5, 2147483648
seq $4, $0, 2147483648
seq $1, $5, 2147483648
seq $4, $1, 2147483648
seq $0, $0, 2147483648
sne $4, $5, 2147483648
sne $4, $4, 2147483648
sne $0, $5, 2147483648
sne $4, $0, 2147483648
sne $1, $5, 2147483648
sne $4, $1, 2147483648
sne $0, $0, 2147483648
beq $4, 2147483648, foo
beq $0, 2147483648, foo
beq $1, 2147483648, foo
bne $4, 2147483648, foo
bne $0, 2147483648, foo
bne $1, 2147483648, foo
blt $4, 2147483648, foo
blt $0, 2147483648, foo
blt $1, 2147483648, foo
ble $4, 2147483648, foo
ble $0, 2147483648, foo
ble $1, 2147483648, foo
bgt $4, 2147483648, foo
bgt $0, 2147483648, foo
bgt $1, 2147483648, foo
bge $4, 2147483648, foo
bge $0, 2147483648, foo
bge $1, 2147483648, foo
bltu $4, 2147483648, foo
bltu $0, 2147483648, foo
bltu $1, 2147483648, foo
bleu $4, 2147483648, foo
bleu $0, 2147483648, foo
bleu $1, 2147483648, foo
bgtu $4, 2147483648, foo
bgtu $0, 2147483648, foo
bgtu $1, 2147483648, foo
bgeu $4, 2147483648, foo
bgeu $0, 2147483648, foo
bgeu $1, 2147483648, foo
li $4, 2147483648
li $0, 2147483648
addu $4, $5, 2147483649
addu $4, $4, 2147483649
addu $0, $5, 2147483649
addu $4, $0, 2147483649
addu $1, $5, 2147483649
addu $4, $1, 2147483649
addu $0, $0, 2147483649
addu $4, 2147483649
and $4, $5, 2147483649
and $4, $4, 2147483649
and $0, $5, 2147483649
and $4, $0, 2147483649
and $1, $5, 2147483649
and $4, $1, 2147483649
and $0, $0, 2147483649
and $4, 2147483649
or $4, $5, 2147483649
or $4, $4, 2147483649
or $0, $5, 2147483649
or $4, $0, 2147483649
or $1, $5, 2147483649
or $4, $1, 2147483649
or $0, $0, 2147483649
or $4, 2147483649
xor $4, $5, 2147483649
xor $4, $4, 2147483649
xor $0, $5, 2147483649
xor $4, $0, 2147483649
xor $1, $5, 2147483649
xor $4, $1, 2147483649
xor $0, $0, 2147483649
xor $4, 2147483649
nor $4, $5, 2147483649
nor $4, $4, 2147483649
nor $0, $5, 2147483649
nor $4, $0, 2147483649
nor $1, $5, 2147483649
nor $4, $1, 2147483649
nor $0, $0, 2147483649
nor $4, 2147483649
slt $4, $4, 2147483649
slt $0, $0, 2147483649
slt $4, 2147483649
sltu $4, $4, 2147483649
sltu $0, $0, 2147483649
sltu $4, 2147483649
seq $4, $5, 2147483649
seq $4, $4, 2147483649
seq $0, $5, 2147483649
seq $4, $0, 2147483649
seq $1, $5, 2147483649
seq $4, $1, 2147483649
seq $0, $0, 2147483649
sne $4, $5, 2147483649
sne $4, $4, 2147483649
sne $0, $5, 2147483649
sne $4, $0, 2147483649
sne $1, $5, 2147483649
sne $4, $1, 2147483649
sne $0, $0, 2147483649
beq $4, 2147483649, foo
beq $0, 2147483649, foo
beq $1, 2147483649, foo
bne $4, 2147483649, foo
bne $0, 2147483649, foo
bne $1, 2147483649, foo
blt $4, 2147483649, foo
blt $0, 2147483649, foo
blt $1, 2147483649, foo
ble $4, 2147483649, foo
ble $0, 2147483649, foo
ble $1, 2147483649, foo
bgt $4, 2147483649, foo
bgt $0, 2147483649, foo
bgt $1, 2147483649, foo
bge $4, 2147483649, foo
bge $0, 2147483649, foo
bge $1, 2147483649, foo
bltu $4, 2147483649, foo
bltu $0, 2147483649, foo
bltu $1, 2147483649, foo
bleu $4, 2147483649, foo
bleu $0, 2147483649, foo
bleu $1, 2147483649, foo
bgtu $4, 2147483649, foo
bgtu $0, 2147483649, foo
bgtu $1, 2147483649, foo
bgeu $4, 2147483649, foo
bgeu $0, 2147483649, foo
bgeu $1, 2147483649, foo
li $4, 2147483649
li $0, 2147483649
addu $4, $5, 4294967294
addu $4, $4, 4294967294
addu $0, $5, 4294967294
addu $4, $0, 4294967294
addu $1, $5, 4294967294
addu $4, $1, 4294967294
addu $0, $0, 4294967294
addu $4, 4294967294
and $4, $5, 4294967294
and $4, $4, 4294967294
and $0, $5, 4294967294
and $4, $0, 4294967294
and $1, $5, 4294967294
and $4, $1, 4294967294
and $0, $0, 4294967294
and $4, 4294967294
or $4, $5, 4294967294
or $4, $4, 4294967294
or $0, $5, 4294967294
or $4, $0, 4294967294
or $1, $5, 4294967294
or $4, $1, 4294967294
or $0, $0, 4294967294
or $4, 4294967294
xor $4, $5, 4294967294
xor $4, $4, 4294967294
xor $0, $5, 4294967294
xor $4, $0, 4294967294
xor $1, $5, 4294967294
xor $4, $1, 4294967294
xor $0, $0, 4294967294
xor $4, 4294967294
nor $4, $5, 4294967294
nor $4, $4, 4294967294
nor $0, $5, 4294967294
nor $4, $0, 4294967294
nor $1, $5, 4294967294
nor $4, $1, 4294967294
nor $0, $0, 4294967294
nor $4, 4294967294
slt $4, $5, 4294967294
slt $4, $4, 4294967294
slt $0, $5, 4294967294
slt $4, $0, 4294967294
slt $1, $5, 4294967294
slt $4, $1, 4294967294
slt $0, $0, 4294967294
slt $4, 4294967294
sltu $4, $5, 4294967294
sltu $4, $4, 4294967294
sltu $0, $5, 4294967294
sltu $4, $0, 4294967294
sltu $1, $5, 4294967294
sltu $4, $1, 4294967294
sltu $0, $0, 4294967294
sltu $4, 4294967294
seq $4, $5, 4294967294
seq $4, $4, 4294967294
seq $0, $5, 4294967294
seq $4, $0, 4294967294
seq $1, $5, 4294967294
seq $4, $1, 4294967294
seq $0, $0, 4294967294
sne $4, $5, 4294967294
sne $4, $4, 4294967294
sne $0, $5, 4294967294
sne $4, $0, 4294967294
sne $1, $5, 4294967294
sne $4, $1, 4294967294
sne $0, $0, 4294967294
beq $4, 4294967294, foo
beq $0, 4294967294, foo
beq $1, 4294967294, foo
bne $4, 4294967294, foo
bne $0, 4294967294, foo
bne $1, 4294967294, foo
blt $4, 4294967294, foo
blt $0, 4294967294, foo
blt $1, 4294967294, foo
ble $4, 4294967294, foo
ble $0, 4294967294, foo
ble $1, 4294967294, foo
bgt $4, 4294967294, foo
bgt $0, 4294967294, foo
bgt $1, 4294967294, foo
bge $4, 4294967294, foo
bge $0, 4294967294, foo
bge $1, 4294967294, foo
bltu $4, 4294967294, foo
bltu $0, 4294967294, foo
bltu $1, 4294967294, foo
bleu $4, 4294967294, foo
bleu $0, 4294967294, foo
bleu $1, 4294967294, foo
bgtu $4, 4294967294, foo
bgtu $0, 4294967294, foo
bgtu $1, 4294967294, foo
bgeu $4, 4294967294, foo
bgeu $0, 4294967294, foo
bgeu $1, 4294967294, foo
li $4, 4294967294
li $0, 4294967294
addu $4, $5, 4294967295
addu $4, $4, 4294967295
addu $0, $5, 4294967295
addu $4, $0, 4294967295
addu $1, $5, 4294967295
addu $4, $1, 4294967295
addu $0, $0, 4294967295
addu $4, 4294967295
and $4, $5, 4294967295
and $4, $4, 4294967295
and $0, $5, 4294967295
and $4, $0, 4294967295
and $1, $5, 4294967295
and $4, $1, 4294967295
and $0, $0, 4294967295
and $4, 4294967295
or $4, $5, 4294967295
or $4, $4, 4294967295
or $0, $5, 4294967295
or $4, $0, 4294967295
or $1, $5, 4294967295
or $4, $1, 4294967295
or $0, $0, 4294967295
or $4, 4294967295
xor $4, $5, 4294967295
xor $4, $4, 4294967295
xor $0, $5, 4294967295
xor $4, $0, 4294967295
xor $1, $5, 4294967295
xor $4, $1, 4294967295
xor $0, $0, 4294967295
xor $4, 4294967295
nor $4, $5, 4294967295
nor $4, $4, 4294967295
nor $0, $5, 4294967295
nor $4, $0, 4294967295
nor $1, $5, 4294967295
nor $4, $1, 4294967295
nor $0, $0, 4294967295
nor $4, 4294967295
slt $4, $5, 4294967295
slt $4, $4, 4294967295
slt $0, $5, 4294967295
slt $4, $0, 4294967295
slt $1, $5, 4294967295
slt $4, $1, 4294967295
slt $0, $0, 4294967295
slt $4, 4294967295
sltu $4, $5, 4294967295
sltu $4, $4, 4294967295
sltu $0, $5, 4294967295
sltu $4, $0, 4294967295
sltu $1, $5, 4294967295
sltu $4, $1, 4294967295
sltu $0, $0, 4294967295
sltu $4, 4294967295
seq $4, $5, 4294967295
seq $4, $4, 4294967295
seq $0, $5, 4294967295
seq $4, $0, 4294967295
seq $1, $5, 4294967295
seq $4, $1, 4294967295
seq $0, $0, 4294967295
sne $4, $5, 4294967295
sne $4, $4, 4294967295
sne $0, $5, 4294967295
sne $4, $0, 4294967295
sne $1, $5, 4294967295
sne $4, $1, 4294967295
sne $0, $0, 4294967295
beq $4, 4294967295, foo
beq $0, 4294967295, foo
beq $1, 4294967295, foo
bne $4, 4294967295, foo
bne $0, 4294967295, foo
bne $1, 4294967295, foo
blt $4, 4294967295, foo
blt $0, 4294967295, foo
blt $1, 4294967295, foo
ble $4, 4294967295, foo
ble $0, 4294967295, foo
ble $1, 4294967295, foo
bgt $4, 4294967295, foo
bgt $0, 4294967295, foo
bgt $1, 4294967295, foo
bge $4, 4294967295, foo
bge $0, 4294967295, foo
bge $1, 4294967295, foo
bltu $4, 4294967295, foo
bltu $0, 4294967295, foo
bltu $1, 4294967295, foo
bleu $4, 4294967295, foo
bleu $0, 4294967295, foo
bleu $1, 4294967295, foo
bgtu $4, 4294967295, foo
bgtu $0, 4294967295, foo
bgtu $1, 4294967295, foo
bgeu $4, 4294967295, foo
bgeu $0, 4294967295, foo
bgeu $1, 4294967295, foo
li $4, 4294967295
li $0, 4294967295
addu $4, $5, 4294967296
addu $4, $4, 4294967296
addu $0, $5, 4294967296
addu $4, $0, 4294967296
addu $1, $5, 4294967296
addu $4, $1, 4294967296
addu $0, $0, 4294967296
addu $4, 4294967296
and $4, $5, 4294967296
and $4, $4, 4294967296
and $0, $5, 4294967296
and $4, $0, 4294967296
and $1, $5, 4294967296
and $4, $1, 4294967296
and $0, $0, 4294967296
and $4, 4294967296
or $4, $5, 4294967296
or $4, $4, 4294967296
or $0, $5, 4294967296
or $4, $0, 4294967296
or $1, $5, 4294967296
or $4, $1, 4294967296
or $0, $0, 4294967296
or $4, 4294967296
xor $4, $5, 4294967296
xor $4, $4, 4294967296
xor $0, $5, 4294967296
xor $4, $0, 4294967296
xor $1, $5, 4294967296
xor $4, $1, 4294967296
xor $0, $0, 4294967296
xor $4, 4294967296
nor $4, $5, 4294967296
nor $4, $4, 4294967296
nor $0, $5, 4294967296
nor $4, $0, 4294967296
nor $1, $5, 4294967296
nor $4, $1, 4294967296
nor $0, $0, 4294967296
nor $4, 4294967296
slt $4, $5, 4294967296
slt $4, $4, 4294967296
slt $0, $5, 4294967296
slt $4, $0, 4294967296
slt $1, $5, 4294967296
slt $4, $1, 4294967296
slt $0, $0, 4294967296
slt $4, 4294967296
sltu $4, $5, 4294967296
sltu $4, $4, 4294967296
sltu $0, $5, 4294967296
sltu $4, $0, 4294967296
sltu $1, $5, 4294967296
sltu $4, $1, 4294967296
sltu $0, $0, 4294967296
sltu $4, 4294967296
seq $4, $5, 4294967296
seq $4, $4, 4294967296
seq $0, $5, 4294967296
seq $4, $0, 4294967296
seq $1, $5, 4294967296
seq $4, $1, 4294967296
seq $0, $0, 4294967296
sne $4, $5, 4294967296
sne $4, $4, 4294967296
sne $0, $5, 4294967296
sne $4, $0, 4294967296
sne $1, $5, 4294967296
sne $4, $1, 4294967296
sne $0, $0, 4294967296
addu $4, $5, 4886718345
addu $4, $4, 4886718345
addu $0, $5, 4886718345
addu $4, $0, 4886718345
addu $1, $5, 4886718345
addu $4, $1, 4886718345
addu $0, $0, 4886718345
addu $4, 4886718345
and $4, $5, 4886718345
and $4, $4, 4886718345
and $0, $5, 4886718345
and $4, $0, 4886718345
and $1, $5, 4886718345
and $4, $1, 4886718345
and $0, $0, 4886718345
and $4, 4886718345
or $4, $5, 4886718345
or $4, $4, 4886718345
or $0, $5, 4886718345
or $4, $0, 4886718345
or $1, $5, 4886718345
or $4, $1, 4886718345
or $0, $0, 4886718345
or $4, 4886718345
xor $4, $5, 4886718345
xor $4, $4, 4886718345
xor $0, $5, 4886718345
xor $4, $0, 4886718345
xor $1, $5, 4886718345
xor $4, $1, 4886718345
xor $0, $0, 4886718345
xor $4, 4886718345
nor $4, $5, 4886718345
nor $4, $4, 4886718345
nor $0, $5, 4886718345
nor $4, $0, 4886718345
nor $1, $5, 4886718345
nor $4, $1, 4886718345
nor $0, $0, 4886718345
nor $4, 4886718345
slt $4, $4, 4886718345
slt $0, $0, 4886718345
slt $4, 4886718345
sltu $4, $4, 4886718345
sltu $0, $0, 4886718345
sltu $4, 4886718345
seq $4, $5, 4886718345
seq $4, $4, 4886718345
seq $0, $5, 4886718345
seq $4, $0, 4886718345
seq $1, $5, 4886718345
seq $4, $1, 4886718345
seq $0, $0, 4886718345
sne $4, $5, 4886718345
sne $4, $4, 4886718345
sne $0, $5, 4886718345
sne $4, $0, 4886718345
sne $1, $5, 4886718345
sne $4, $1, 4886718345
sne $0, $0, 4886718345
addu $4, $5, -32768
addu $4, $4, -32768
addu $0, $5, -32768
addu $4, $0, -32768
addu $1, $5, -32768
addu $4, $1, -32768
addu $0, $0, -32768
addu $4, -32768
subu $4, $5, -32768
subu $4, $4, -32768
subu $0, $5, -32768
subu $4, $0, -32768
subu $1, $5, -32768
subu $4, $1, -32768
subu $0, $0, -32768
subu $4, -32768
and $4, $5, -32768
and $4, $4, -32768
and $0, $5, -32768
and $4, $0, -32768
and $1, $5, -32768
and $4, $1, -32768
and $0, $0, -32768
and $4, -32768
or $4, $5, -32768
or $4, $4, -32768
or $0, $5, -32768
or $4, $0, -32768
or $1, $5, -32768
or $4, $1, -32768
or $0, $0, -32768
or $4, -32768
xor $4, $5, -32768
xor $4, $4, -32768
xor $0, $5, -32768
xor $4, $0, -32768
xor $1, $5, -32768
xor $4, $1, -32768
xor $0, $0, -32768
xor $4, -32768
nor $4, $5, -32768
nor $4, $4, -32768
nor $0, $5, -32768
nor $4, $0, -32768
nor $1, $5, -32768
nor $4, $1, -32768
nor $0, $0, -32768
nor $4, -32768
slt $4, $5, -32768
slt $4, $4, -32768
slt $0, $5, -32768
slt $4, $0, -32768
slt $1, $5, -32768
slt $4, $1, -32768
slt $0, $0, -32768
slt $4, -32768
sltu $4, $5, -32768
sltu $4, $4, -32768
sltu $0, $5, -32768
sltu $4, $0, -32768
sltu $1, $5, -32768
sltu $4, $1, -32768
sltu $0, $0, -32768
sltu $4, -32768
seq $4, $5, -32768
seq $4, $4, -32768
seq $0, $5, -32768
seq $4, $0, -32768
seq $1, $5, -32768
seq $4, $1, -32768
seq $0, $0, -32768
seq $4, -32768
sne $4, $5, -32768
sne $4, $4, -32768
sne $0, $5, -32768
sne $4, $0, -32768
sne $1, $5, -32768
sne $4, $1, -32768
sne $0, $0, -32768
sne $4, -32768
sge $4, $5, -32768
sge $4, $4, -32768
sge $0, $5, -32768
sge $4, $0, -32768
sge $1, $5, -32768
sge $4, $1, -32768
sge $0, $0, -32768
sge $4, -32768
sgt $4, $5, -32768
sgt $4, $4, -32768
sgt $0, $5, -32768
sgt $4, $0, -32768
sgt $1, $5, -32768
sgt $4, $1, -32768
sgt $0, $0, -32768
sgt $4, -32768
sle $4, $5, -32768
sle $4, $4, -32768
sle $0, $5, -32768
sle $4, $0, -32768
sle $1, $5, -32768
sle $4, $1, -32768
sle $0, $0, -32768
sle $4, -32768
rol $4, $4, -32768
rol $0, $5, -32768
rol $4, $0, -32768
rol $1, $5, -32768
rol $4, $1, -32768
rol $0, $0, -32768
rol $4, -32768
ror $4, $4, -32768
ror $0, $5, -32768
ror $4, $0, -32768
ror $1, $5, -32768
ror $4, $1, -32768
ror $0, $0, -32768
ror $4, -32768
beq $4, -32768, foo
beq $0, -32768, foo
beq $1, -32768, foo
bne $4, -32768, foo
bne $0, -32768, foo
bne $1, -32768, foo
blt $4, -32768, foo
blt $0, -32768, foo
blt $1, -32768, foo
ble $4, -32768, foo
ble $0, -32768, foo
ble $1, -32768, foo
bgt $4, -32768, foo
bgt $0, -32768, foo
bgt $1, -32768, foo
bge $4, -32768, foo
bge $0, -32768, foo
bge $1, -32768, foo
bltu $4, -32768, foo
bltu $0, -32768, foo
bltu $1, -32768, foo
bleu $4, -32768, foo
bleu $0, -32768, foo
bleu $1, -32768, foo
bgtu $4, -32768, foo
bgtu $0, -32768, foo
bgtu $1, -32768, foo
bgeu $4, -32768, foo
bgeu $0, -32768, foo
bgeu $1, -32768, foo
lw $4, -32768($5)
lw $4, -32768($4)
lw $4, -32768
lw $0, -32768($4)
lb $4, -32768($5)
lb $4, -32768($4)
lb $4, -32768
lb $0, -32768($4)
sw $4, -32768($5)
sw $4, -32768($4)
sw $4, -32768
sw $0, -32768($4)
sb $4, -32768($5)
sb $4, -32768($4)
sb $4, -32768
sb $0, -32768($4)
lh $4, -32768($5)
lh $4, -32768($4)
lh $4, -32768
lh $0, -32768($4)
lhu $4, -32768($5)
lhu $4, -32768($4)
lhu $4, -32768
lhu $0, -32768($4)
lbu $4, -32768($5)
lbu $4, -32768($4)
lbu $4, -32768
lbu $0, -32768($4)
sh $4, -32768($5)
sh $4, -32768($4)
sh $4, -32768
sh $0, -32768($4)
li $0, -32768
addu $4, $5, -32769
addu $4, $4, -32769
addu $0, $5, -32769
addu $4, $0, -32769
addu $1, $5, -32769
addu $4, $1, -32769
addu $0, $0, -32769
addu $4, -32769
subu $4, $5, -32769
subu $4, $4, -32769
subu $0, $5, -32769
subu $4, $0, -32769
subu $1, $5, -32769
subu $4, $1, -32769
subu $0, $0, -32769
subu $4, -32769
and $4, $5, -32769
and $4, $4, -32769
and $0, $5, -32769
and $4, $0, -32769
and $1, $5, -32769
and $4, $1, -32769
and $0, $0, -32769
and $4, -32769
or $4, $5, -32769
or $4, $4, -32769
or $0, $5, -32769
or $4, $0, -32769
or $1, $5, -32769
or $4, $1, -32769
or $0, $0, -32769
or $4, -32769
xor $4, $5, -32769
xor $4, $4, -32769
xor $0, $5, -32769
xor $4, $0, -32769
xor $1, $5, -32769
xor $4, $1, -32769
xor $0, $0, -32769
xor $4, -32769
nor $4, $5, -32769
nor $4, $4, -32769
nor $0, $5, -32769
nor $4, $0, -32769
nor $1, $5, -32769
nor $4, $1, -32769
nor $0, $0, -32769
nor $4, -32769
slt $4, $4, -32769
slt $0, $0, -32769
slt $4, -32769
sltu $4, $4, -32769
sltu $0, $0, -32769
sltu $4, -32769
seq $4, $5, -32769
seq $4, $4, -32769
seq $0, $5, -32769
seq $4, $0, -32769
seq $1, $5, -32769
seq $4, $1, -32769
seq $0, $0, -32769
seq $4, -32769
sne $4, $5, -32769
sne $4, $4, -32769
sne $0, $5, -32769
sne $4, $0, -32769
sne $1, $5, -32769
sne $4, $1, -32769
sne $0, $0, -32769
sne $4, -32769
sge $4, $5, -32769
sge $4, $4, -32769
sge $0, $5, -32769
sge $4, $0, -32769
sge $1, $5, -32769
sge $4, $1, -32769
sge $0, $0, -32769
sge $4, -32769
sgt $4, $5, -32769
sgt $4, $4, -32769
sgt $0, $5, -32769
sgt $4, $0, -32769
sgt $1, $5, -32769
sgt $4, $1, -32769
sgt $0, $0, -32769
sgt $4, -32769
sle $4, $5, -32769
sle $4, $4, -32769
sle $0, $5, -32769
sle $4, $0, -32769
sle $1, $5, -32769
sle $4, $1, -32769
sle $0, $0, -32769
sle $4, -32769
beq $4, -32769, foo
beq $0, -32769, foo
beq $1, -32769, foo
bne $4, -32769, foo
bne $0, -32769, foo
bne $1, -32769, foo
blt $4, -32769, foo
blt $0, -32769, foo
blt $1, -32769, foo
ble $4, -32769, foo
ble $0, -32769, foo
ble $1, -32769, foo
bgt $4, -32769, foo
bgt $0, -32769, foo
bgt $1, -32769, foo
bge $4, -32769, foo
bge $0, -32769, foo
bge $1, -32769, foo
bltu $4, -32769, foo
bltu $0, -32769, foo
bltu $1, -32769, foo
bleu $4, -32769, foo
bleu $0, -32769, foo
bleu $1, -32769, foo
bgtu $4, -32769, foo
bgtu $0, -32769, foo
bgtu $1, -32769, foo
bgeu $4, -32769, foo
bgeu $0, -32769, foo
bgeu $1, -32769, foo
lw $4, -32769($4)
lw $4, -32769
lb $4, -32769($5)
lb $4, -32769($4)
lb $4, -32769
sw $4, -32769($5)
sw $4, -32769($4)
sw $4, -32769
sw $0, -32769($4)
sb $4, -32769($5)
sb $4, -32769($4)
sb $4, -32769
sb $0, -32769($4)
lh $4, -32769($5)
lh $4, -32769($4)
lh $4, -32769
lhu $4, -32769($5)
lhu $4, -32769($4)
lhu $4, -32769
lbu $4, -32769($5)
lbu $4, -32769($4)
lbu $4, -32769
sh $4, -32769($5)
sh $4, -32769($4)
sh $4, -32769
sh $0, -32769($4)
li $0, -32769
addu $4, $5, -2147483648
addu $4, $4, -2147483648
addu $0, $5, -2147483648
addu $4, $0, -2147483648
addu $1, $5, -2147483648
addu $4, $1, -2147483648
addu $0, $0, -2147483648
addu $4, -2147483648
subu $4, $5, -2147483648
subu $4, $4, -2147483648
subu $0, $5, -2147483648
subu $4, $0, -2147483648
subu $1, $5, -2147483648
subu $4, $1, -2147483648
subu $0, $0, -2147483648
subu $4, -2147483648
and $4, $5, -2147483648
and $4, $4, -2147483648
and $0, $5, -2147483648
and $4, $0, -2147483648
and $1, $5, -2147483648
and $4, $1, -2147483648
and $0, $0, -2147483648
and $4, -2147483648
or $4, $5, -2147483648
or $4, $4, -2147483648
or $0, $5, -2147483648
or $4, $0, -2147483648
or $1, $5, -2147483648
or $4, $1, -2147483648
or $0, $0, -2147483648
or $4, -2147483648
xor $4, $5, -2147483648
xor $4, $4, -2147483648
xor $0, $5, -2147483648
xor $4, $0, -2147483648
xor $1, $5, -2147483648
xor $4, $1, -2147483648
xor $0, $0, -2147483648
xor $4, -2147483648
nor $4, $5, -2147483648
nor $4, $4, -2147483648
nor $0, $5, -2147483648
nor $4, $0, -2147483648
nor $1, $5, -2147483648
nor $4, $1, -2147483648
nor $0, $0, -2147483648
nor $4, -2147483648
slt $4, $4, -2147483648
slt $0, $0, -2147483648
slt $4, -2147483648
sltu $4, $4, -2147483648
sltu $0, $0, -2147483648
sltu $4, -2147483648
seq $4, $5, -2147483648
seq $4, $4, -2147483648
seq $0, $5, -2147483648
seq $4, $0, -2147483648
seq $1, $5, -2147483648
seq $4, $1, -2147483648
seq $0, $0, -2147483648
seq $4, -2147483648
sne $4, $5, -2147483648
sne $4, $4, -2147483648
sne $0, $5, -2147483648
sne $4, $0, -2147483648
sne $1, $5, -2147483648
sne $4, $1, -2147483648
sne $0, $0, -2147483648
sne $4, -2147483648
sge $4, $5, -2147483648
sge $4, $4, -2147483648
sge $0, $5, -2147483648
sge $4, $0, -2147483648
sge $1, $5, -2147483648
sge $4, $1, -2147483648
sge $0, $0, -2147483648
sge $4, -2147483648
sgt $4, $5, -2147483648
sgt $4, $4, -2147483648
sgt $0, $5, -2147483648
sgt $4, $0, -2147483648
sgt $1, $5, -2147483648
sgt $4, $1, -2147483648
sgt $0, $0, -2147483648
sgt $4, -2147483648
sle $4, $5, -2147483648
sle $4, $4, -2147483648
sle $0, $5, -2147483648
sle $4, $0, -2147483648
sle $1, $5, -2147483648
sle $4, $1, -2147483648
sle $0, $0, -2147483648
sle $4, -2147483648
beq $4, -2147483648, foo
beq $0, -2147483648, foo
beq $1, -2147483648, foo
bne $4, -2147483648, foo
bne $0, -2147483648, foo
bne $1, -2147483648, foo
blt $4, -2147483648, foo
blt $0, -2147483648, foo
blt $1, -2147483648, foo
ble $4, -2147483648, foo
ble $0, -2147483648, foo
ble $1, -2147483648, foo
bgt $4, -2147483648, foo
bgt $0, -2147483648, foo
bgt $1, -2147483648, foo
bge $4, -2147483648, foo
bge $0, -2147483648, foo
bge $1, -2147483648, foo
bltu $4, -2147483648, foo
bltu $0, -2147483648, foo
bltu $1, -2147483648, foo
bleu $4, -2147483648, foo
bleu $0, -2147483648, foo
bleu $1, -2147483648, foo
bgtu $4, -2147483648, foo
bgtu $0, -2147483648, foo
bgtu $1, -2147483648, foo
bgeu $4, -2147483648, foo
bgeu $0, -2147483648, foo
bgeu $1, -2147483648, foo
lw $4, -2147483648($5)
lw $4, -2147483648($4)
lw $4, -2147483648
lb $4, -2147483648($5)
lb $4, -2147483648($4)
lb $4, -2147483648
sw $4, -2147483648($5)
sw $4, -2147483648($4)
sw $4, -2147483648
sw $0, -2147483648($4)
sb $4, -2147483648($5)
sb $4, -2147483648($4)
sb $4, -2147483648
sb $0, -2147483648($4)
lh $4, -2147483648($5)
lh $4, -2147483648($4)
lh $4, -2147483648
lhu $4, -2147483648($5)
lhu $4, -2147483648($4)
lhu $4, -2147483648
lbu $4, -2147483648($5)
lbu $4, -2147483648($4)
lbu $4, -2147483648
sh $4, -2147483648($5)
sh $4, -2147483648($4)
sh $4, -2147483648
sh $0, -2147483648($4)
li $4, -2147483648
li $0, -2147483648
addu $4, $5, -2147483649
addu $4, $4, -2147483649
addu $0, $5, -2147483649
addu $4, $0, -2147483649
addu $1, $5, -2147483649
addu $4, $1, -2147483649
addu $0, $0, -2147483649
addu $4, -2147483649
subu $4, $5, -2147483649
subu $4, $4, -2147483649
subu $0, $5, -2147483649
subu $4, $0, -2147483649
subu $1, $5, -2147483649
subu $4, $1, -2147483649
subu $0, $0, -2147483649
subu $4, -2147483649
and $4, $5, -2147483649
and $4, $4, -2147483649
and $0, $5, -2147483649
and $4, $0, -2147483649
and $1, $5, -2147483649
and $4, $1, -2147483649
and $0, $0, -2147483649
and $4, -2147483649
or $4, $5, -2147483649
or $4, $4, -2147483649
or $0, $5, -2147483649
or $4, $0, -2147483649
or $1, $5, -2147483649
or $4, $1, -2147483649
or $0, $0, -2147483649
or $4, -2147483649
xor $4, $5, -2147483649
xor $4, $4, -2147483649
xor $0, $5, -2147483649
xor $4, $0, -2147483649
xor $1, $5, -2147483649
xor $4, $1, -2147483649
xor $0, $0, -2147483649
xor $4, -2147483649
nor $4, $5, -2147483649
nor $4, $4, -2147483649
nor $0, $5, -2147483649
nor $4, $0, -2147483649
nor $1, $5, -2147483649
nor $4, $1, -2147483649
nor $0, $0, -2147483649
nor $4, -2147483649
slt $4, $4, -2147483649
slt $0, $0, -2147483649
slt $4, -2147483649
sltu $4, $4, -2147483649
sltu $0, $0, -2147483649
sltu $4, -2147483649
seq $4, $5, -2147483649
seq $4, $4, -2147483649
seq $0, $5, -2147483649
seq $4, $0, -2147483649
seq $1, $5, -2147483649
seq $4, $1, -2147483649
seq $0, $0, -2147483649
sne $4, $5, -2147483649
sne $4, $4, -2147483649
sne $0, $5, -2147483649
sne $4, $0, -2147483649
sne $1, $5, -2147483649
sne $4, $1, -2147483649
sne $0, $0, -2147483649
addu $4, $5, 18446744073709551615
addu $4, $4, 18446744073709551615
addu $0, $5, 18446744073709551615
addu $4, $0, 18446744073709551615
addu $1, $5, 18446744073709551615
addu $4, $1, 18446744073709551615
addu $0, $0, 18446744073709551615
addu $4, 18446744073709551615
subu $4, $5, 18446744073709551615
subu $4, $4, 18446744073709551615
subu $0, $5, 18446744073709551615
subu $4, $0, 18446744073709551615
subu $1, $5, 18446744073709551615
subu $4, $1, 18446744073709551615
subu $0, $0, 18446744073709551615
subu $4, 18446744073709551615
and $4, $5, 18446744073709551615
and $4, $4, 18446744073709551615
and $0, $5, 18446744073709551615
and $4, $0, 18446744073709551615
and $1, $5, 18446744073709551615
and $4, $1, 18446744073709551615
and $0, $0, 18446744073709551615
and $4, 18446744073709551615
or $4, $5, 18446744073709551615
or $4, $4, 18446744073709551615
or $0, $5, 18446744073709551615
or $4, $0, 18446744073709551615
or $1, $5, 18446744073709551615
or $4, $1, 18446744073709551615
or $0, $0, 18446744073709551615
or $4, 18446744073709551615
xor $4, $5, 18446744073709551615
xor $4, $4, 18446744073709551615
xor $0, $5, 18446744073709551615
xor $4, $0, 18446744073709551615
xor $1, $5, 18446744073709551615
xor $4, $1, 18446744073709551615
xor $0, $0, 18446744073709551615
xor $4, 18446744073709551615
nor $4, $5, 18446744073709551615
nor $4, $4, 18446744073709551615
nor $0, $5, 18446744073709551615
nor $4, $0, 18446744073709551615
nor $1, $5, 18446744073709551615
nor $4, $1, 18446744073709551615
nor $0, $0, 18446744073709551615
nor $4, 18446744073709551615
slt $4, $5, 18446744073709551615
slt $4, $4, 18446744073709551615
slt $0, $5, 18446744073709551615
slt $4, $0, 18446744073709551615
slt $1, $5, 18446744073709551615
slt $4, $1, 18446744073709551615
slt $0, $0, 18446744073709551615
slt $4, 18446744073709551615
sltu $4, $5, 18446744073709551615
sltu $4, $4, 18446744073709551615
sltu $0, $5, 18446744073709551615
sltu $4, $0, 18446744073709551615
sltu $1, $5, 18446744073709551615
sltu $4, $1, 18446744073709551615
sltu $0, $0, 18446744073709551615
sltu $4, 18446744073709551615
seq $4, $5, 18446744073709551615
seq $4, $4, 18446744073709551615
seq $0, $5, 18446744073709551615
seq $4, $0, 18446744073709551615
seq $1, $5, 18446744073709551615
seq $4, $1, 18446744073709551615
seq $0, $0, 18446744073709551615
seq $4, 18446744073709551615
sne $4, $5, 18446744073709551615
sne $4, $4, 18446744073709551615
sne $0, $5, 18446744073709551615
sne $4, $0, 18446744073709551615
sne $1, $5, 18446744073709551615
sne $4, $1, 18446744073709551615
sne $0, $0, 18446744073709551615
sne $4, 18446744073709551615
sge $4, $5, 18446744073709551615
sge $4, $4, 18446744073709551615
sge $0, $5, 18446744073709551615
sge $4, $0, 18446744073709551615
sge $1, $5, 18446744073709551615
sge $4, $1, 18446744073709551615
sge $0, $0, 18446744073709551615
sge $4, 18446744073709551615
sgt $4, $5, 18446744073709551615
sgt $4, $4, 18446744073709551615
sgt $0, $5, 18446744073709551615
sgt $4, $0, 18446744073709551615
sgt $1, $5, 18446744073709551615
sgt $4, $1, 18446744073709551615
sgt $0, $0, 18446744073709551615
sgt $4, 18446744073709551615
sle $4, $5, 18446744073709551615
sle $4, $4, 18446744073709551615
sle $0, $5, 18446744073709551615
sle $4, $0, 18446744073709551615
sle $1, $5, 18446744073709551615
sle $4, $1, 18446744073709551615
sle $0, $0, 18446744073709551615
sle $4, 18446744073709551615
rol $4, $5, 18446744073709551615
rol $4, $4, 18446744073709551615
rol $0, $5, 18446744073709551615
rol $4, $0, 18446744073709551615
rol $1, $5, 18446744073709551615
rol $4, $1, 18446744073709551615
rol $0, $0, 18446744073709551615
rol $4, 18446744073709551615
ror $4, $5, 18446744073709551615
ror $4, $4, 18446744073709551615
ror $0, $5, 18446744073709551615
ror $4, $0, 18446744073709551615
ror $1, $5, 18446744073709551615
ror $4, $1, 18446744073709551615
ror $0, $0, 18446744073709551615
ror $4, 18446744073709551615
beq $4, 18446744073709551615, foo
beq $0, 18446744073709551615, foo
beq $1, 18446744073709551615, foo
bne $4, 18446744073709551615, foo
bne $0, 18446744073709551615, foo
bne $1, 18446744073709551615, foo
blt $4, 18446744073709551615, foo
blt $0, 18446744073709551615, foo
blt $1, 18446744073709551615, foo
ble $4, 18446744073709551615, foo
ble $0, 18446744073709551615, foo
ble $1, 18446744073709551615, foo
bgt $4, 18446744073709551615, foo
bgt $0, 18446744073709551615, foo
bgt $1, 18446744073709551615, foo
bge $4, 18446744073709551615, foo
bge $0, 18446744073709551615, foo
bge $1, 18446744073709551615, foo
bltu $4, 18446744073709551615, foo
bltu $0, 18446744073709551615, foo
bltu $1, 18446744073709551615, foo
bleu $4, 18446744073709551615, foo
bleu $0, 18446744073709551615, foo
bleu $1, 18446744073709551615, foo
bgtu $4, 18446744073709551615, foo
bgtu $0, 18446744073709551615, foo
bgtu $1, 18446744073709551615, foo
bgeu $4, 18446744073709551615, foo
bgeu $0, 18446744073709551615, foo
bgeu $1, 18446744073709551615, foo
lw $4, 18446744073709551615($5)
lw $4, 18446744073709551615($4)
lw $4, 18446744073709551615
lw $0, 18446744073709551615($4)
lb $4, 18446744073709551615($5)
lb $4, 18446744073709551615($4)
lb $4, 18446744073709551615
lb $0, 18446744073709551615($4)
sw $4, 18446744073709551615($5)
sw $4, 18446744073709551615($4)
sw $4, 18446744073709551615
sw $0, 18446744073709551615($4)
sb $4, 18446744073709551615($5)
sb $4, 18446744073709551615($4)
sb $4, 18446744073709551615
sb $0, 18446744073709551615($4)
lh $4, 18446744073709551615($5)
lh $4, 18446744073709551615($4)
lh $4, 18446744073709551615
lh $0, 18446744073709551615($4)
lhu $4, 18446744073709551615($5)
lhu $4, 18446744073709551615($4)
lhu $4, 18446744073709551615
lhu $0, 18446744073709551615($4)
lbu $4, 18446744073709551615($5)
lbu $4, 18446744073709551615($4)
lbu $4, 18446744073709551615
lbu $0, 18446744073709551615($4)
sh $4, 18446744073709551615($5)
sh $4, 18446744073709551615($4)
sh $4, 18446744073709551615
sh $0, 18446744073709551615($4)
li $4, 18446744073709551615
li $0, 18446744073709551615
addu $4, $5, $6
addu $4, $4, $5
addu $4, $5, $4
addu $0, $5, $6
addu $4, $0, $6
addu $4, $5, $0
addu $1, $5, $6
addu $4, $1, $6
addu $4, $5, $1
addu $0, $0, $0
addu $0, $5
addu $4, $0
add $4, $5, $6
add $4, $4, $5
add $4, $5, $4
add $0, $5, $6
add $4, $0, $6
add $4, $5, $0
add $1, $5, $6
add $4, $1, $6
add $4, $5, $1
add $0, $0, $0
add $0, $5
add $4, $0
sub $4, $5, $6
sub $4, $4, $5
sub $4, $5, $4
sub $0, $5, $6
sub $4, $0, $6
sub $4, $5, $0
sub $1, $5, $6
sub $4, $1, $6
sub $4, $5, $1
sub $0, $0, $0
sub $0, $5
sub $4, $0
subu $4, $5, $6
subu $4, $4, $5
subu $4, $5, $4
subu $0, $5, $6
subu $4, $0, $6
subu $4, $5, $0
subu $1, $5, $6
subu $4, $1, $6
subu $4, $5, $1
subu $0, $0, $0
subu $0, $5
subu $4, $0
and $4, $5, $6
and $4, $4, $5
and $4, $5, $4
and $0, $5, $6
and $4, $0, $6
and $4, $5, $0
and $1, $5, $6
and $4, $1, $6
and $4, $5, $1
and $0, $0, $0
and $0, $5
and $4, $0
or $4, $5, $6
or $4, $4, $5
or $4, $5, $4
or $0, $5, $6
or $4, $0, $6
or $4, $5, $0
or $1, $5, $6
or $4, $1, $6
or $4, $5, $1
or $0, $0, $0
or $0, $5
or $4, $0
xor $4, $5, $6
xor $4, $4, $5
xor $4, $5, $4
xor $0, $5, $6
xor $4, $0, $6
xor $4, $5, $0
xor $1, $5, $6
xor $4, $1, $6
xor $4, $5, $1
xor $0, $0, $0
xor $0, $5
xor $4, $0
nor $4, $5, $6
nor $4, $4, $5
nor $4, $5, $4
nor $0, $5, $6
nor $4, $0, $6
nor $4, $5, $0
nor $1, $5, $6
nor $4, $1, $6
nor $4, $5, $1
nor $0, $0, $0
slt $4, $5, $6
slt $4, $4, $5
slt $4, $5, $4
slt $0, $5, $6
slt $4, $0, $6
slt $4, $5, $0
slt $1, $5, $6
slt $4, $1, $6
slt $4, $5, $1
slt $0, $0, $0
sltu $4, $5, $6
sltu $4, $4, $5
sltu $4, $5, $4
sltu $0, $5, $6
sltu $4, $0, $6
sltu $4, $5, $0
sltu $1, $5, $6
sltu $4, $1, $6
sltu $4, $5, $1
sltu $0, $0, $0
seq $4, $5, $6
seq $4, $4, $5
seq $4, $5, $4
seq $0, $5, $6
seq $4, $0, $6
seq $4, $5, $0
seq $1, $5, $6
seq $4, $1, $6
seq $4, $5, $1
seq $0, $0, $0
seq $0, $5
seq $4, $0
sne $4, $5, $6
sne $4, $4, $5
sne $4, $5, $4
sne $0, $5, $6
sne $4, $0, $6
sne $4, $5, $0
sne $1, $5, $6
sne $4, $1, $6
sne $4, $5, $1
sne $0, $0, $0
sne $0, $5
sne $4, $0
sge $4, $5, $6
sge $4, $4, $5
sge $4, $5, $4
sge $0, $5, $6
sge $4, $0, $6
sge $4, $5, $0
sge $1, $5, $6
sge $4, $1, $6
sge $4, $5, $1
sge $0, $0, $0
sge $0, $5
sge $4, $0
sgt $4, $5, $6
sgt $4, $4, $5
sgt $4, $5, $4
sgt $0, $5, $6
sgt $4, $0, $6
sgt $4, $5, $0
sgt $1, $5, $6
sgt $4, $1, $6
sgt $4, $5, $1
sgt $0, $0, $0
sgt $0, $5
sgt $4, $0
sle $4, $5, $6
sle $4, $4, $5
sle $4, $5, $4
sle $0, $5, $6
sle $4, $0, $6
sle $4, $5, $0
sle $1, $5, $6
sle $4, $1, $6
sle $4, $5, $1
sle $0, $0, $0
sle $0, $5
sle $4, $0
sgeu $4, $5, $6
sgeu $4, $4, $5
sgeu $4, $5, $4
sgeu $0, $5, $6
sgeu $4, $0, $6
sgeu $4, $5, $0
sgeu $1, $5, $6
sgeu $4, $1, $6
sgeu $4, $5, $1
sgeu $0, $0, $0
sgeu $0, $5
sgeu $4, $0
sgtu $4, $5, $6
sgtu $4, $4, $5
sgtu $4, $5, $4
sgtu $0, $5, $6
sgtu $4, $0, $6
sgtu $4, $5, $0
sgtu $1, $5, $6
sgtu $4, $1, $6
sgtu $4, $5, $1
sgtu $0, $0, $0
sgtu $0, $5
sgtu $4, $0
sleu $4, $5, $6
sleu $4, $4, $5
sleu $4, $5, $4
sleu $0, $5, $6
sleu $4, $0, $6
sleu $4, $5, $0
sleu $1, $5, $6
sleu $4, $1, $6
sleu $4, $5, $1
sleu $0, $0, $0
sleu $0, $5
sleu $4, $0
div $4, $4, $5
div $4, $5, $4
div $0, $5, $6
div $4, $0, $6
div $4, $5, $0
div $1, $5, $6
div $4, $1, $6
div $4, $5, $1
div $0, $0, $0
div $0, $5
div $4, $0
divu $4, $4, $5
divu $4, $5, $4
divu $0, $5, $6
divu $4, $0, $6
divu $4, $5, $0
divu $1, $5, $6
divu $4, $1, $6
divu $4, $5, $1
divu $0, $0, $0
divu $0, $5
divu $4, $0
mul $4, $4, $5
mul $4, $5, $4
mul $0, $5, $6
mul $4, $0, $6
mul $4, $5, $0
mul $1, $5, $6
mul $4, $1, $6
mul $4, $5, $1
mul $0, $0, $0
rol $4, $4, $5
rol $4, $5, $4
rol $0, $5, $6
rol $4, $0, $6
rol $4, $5, $0
rol $1, $5, $6
rol $4, $1, $6
rol $4, $5, $1
rol $0, $0, $0
rol $0, $5
rol $4, $0
ror $4, $4, $5
ror $4, $5, $4
ror $0, $5, $6
ror $4, $0, $6
ror $4, $5, $0
ror $1, $5, $6
ror $4, $1, $6
ror $4, $5, $1
ror $0, $0, $0
ror $0, $5
ror $4, $0
neg $0, $5
negu $0, $5
not $0, $5
move $0, $5
abs $0, $5
ld $4, 0($5)
ld $4, 0($4)
ld $4, 0
ld $0, 0($4)
sd $4, 0($5)
sd $4, 0($4)
sd $4, 0
sd $0, 0($4)
ld $4, 1($5)
ld $4, 1($4)
ld $4, 1
ld $0, 1($4)
sd $4, 1($5)
sd $4, 1($4)
sd $4, 1
sd $0, 1($4)
ld $4, -1($5)
ld $4, -1($4)
ld $4, -1
ld $0, -1($4)
sd $4, -1($5)
sd $4, -1($4)
sd $4, -1
sd $0, -1($4)
ld $4, 2($5)
ld $4, 2($4)
ld $4, 2
ld $0, 2($4)
sd $4, 2($5)
sd $4, 2($4)
sd $4, 2
sd $0, 2($4)
ld $4, -32768($5)
ld $4, -32768($4)
ld $4, -32768
ld $0, -32768($4)
sd $4, -32768($5)
sd $4, -32768($4)
sd $4, -32768
sd $0, -32768($4)
ld $4, 18446744073709551615($5)
ld $4, 18446744073709551615($4)
ld $4, 18446744073709551615
ld $0, 18446744073709551615($4)
sd $4, 18446744073709551615($5)
sd $4, 18446744073709551615($4)
sd $4, 18446744073709551615
sd $0, 18446744073709551615($4)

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
dadd $4, $6, $8
dadd $7, $9, $11
daddiu $6, $6, -32768
daddiu $9, $9, -32768
daddu $4, $6, $8
daddu $7, $9, $11
dalign $4, $6, $8, 5
dalign $7, $9, $11, 5
daui $9, $9, 100
dbitswap $4, $7
dbitswap $7, $10
dclo $4, $6
dclo $7, $9
dclz $4, $6
dclz $7, $9
ddiv $4, $6, $8
ddiv $7, $9, $11
ddiv $zero, $6, $8
ddiv $zero, $9, $11
ddivu $4, $6, $8
ddivu $7, $9, $11
ddivu $zero, $6, $8
ddivu $zero, $9, $11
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
dlsa $4, $6, $8, 2
dlsa $7, $9, $11, 2
dmfc0 $6, $5
dmfc0 $6, $5, 0
dmfc0 $9, $8
dmfc0 $9, $8, 0
dmfc1 $6, $f12
dmfc1 $9, $f18
dmfc2 $6, $5
dmfc2 $9, $8
dmod $4, $6, $8
dmod $7, $9, $11
dmodu $4, $6, $8
dmodu $7, $9, $11
dmtc0 $6, $5
dmtc0 $6, $5, 7
dmtc0 $9, $8
dmtc0 $9, $8, 1
dmtc1 $6, $f12
dmtc1 $9, $f18
dmtc2 $6, $5
dmtc2 $9, $8
dmuh $4, $6, $8
dmuh $7, $9, $11
dmuhu $4, $6, $8
dmuhu $7, $9, $11
dmul $4, $6, $8
dmul $7, $9, $11
dmulu $4, $6, $8
dmulu $7, $9, $11
drotr $4, $7, 7
drotr $7, $10, 1
drotr32 $4, $7, 0
drotr32 $7, $10, 0
drotrv $4, $7, $7
drotrv $7, $10, $10
dsbh $4, $7
dsbh $7, $10
dshd $4, $7
dshd $7, $10
dsll $4, $7, 31
dsll $7, $10, 1
dsll32 $4, $7, 0
dsll32 $7, $10, 31
dsllv $4, $7, $7
dsllv $7, $10, $10
dsra $4, $7, 0
dsra $7, $10, 0
dsra32 $4, $7, 31
dsra32 $7, $10, 31
dsrav $4, $7, $7
dsrav $7, $10, $10
dsrl $4, $7, 0
dsrl $7, $10, 31
dsrl32 $4, $7, 0
dsrl32 $7, $10, 0
dsrlv $4, $7, $7
dsrlv $7, $10, $10
dsub $4, $6, $8
dsub $7, $9, $11
dsubu $4, $6, $8
dsubu $7, $9, $11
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
lld $6, -8($4)
lld $6, 0($5)
lld $9, 0($5)
lld $9, 0x7ffc($6)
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
lwu $6, 8
lwu $9, 8
lwupc $5, foo
lwupc $8, foo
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
scd $6, -8($4)
scd $6, 0($5)
scd $9, -256($7)
scd $9, 0x7ffc($6)
sd $6, 0x7ffc($6)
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
lw $4, 0($0)
lw $4, 4
sw $4, 4
lw $4, ($5)
lw $4, 0x1234567812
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
dadd $4, $5
daddu $4, $5
daddu $4, 3
dsub $4, $5
dsubu $4, $5
dsubu $4, 3
dsll $4, $5
dsll $4, 3
dsrl $4, $5
dsrl $4, 3
dsra $4, 3
drol $4, $5
drol $4, 3
dror $4, $5
dror $4, 3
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
daddiu $4, 3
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
dli $4, 0
dli $4, 1
dli $4, -1
dli $4, 0x7fff
dli $4, 0x8000
dli $4, 0xffff
dli $4, 0x10000
dli $4, 0x12340000
dli $4, 0x7fffffff
dli $4, 0x80000000
dli $4, 0xffffffff
dli $4, 0x100000000
dli $4, 0x123456789abcdef0
dli $4, -0x80000001
dli $4, 0xffff00000000
dli $4, 0x1234000000000000
dli $4, 0x8000000000000000
dli $4, 0xffffffff80000000
dli $4, -2
dli $4, 0x00010000ffff
dli $4, 0xffff0000ffff0000
dli $4, 0x7fffffffffffffff
dli $4, 0x0000800000000000
dli $4, 0xabcd000000000000
dli $4, 0x1234567800000000
dli $4, 0xffffffff00000000
dli $4, 0x00007fff00000000
dli $4, 0x80000001
dli $4, 0x9abc1234
dli $4, 0xffff1234
dli $4, 0xfffe0000
dli $4, 0xc0000000
dli $4, 0xffff8000
dli $4, 0xffff0000
dli $4, 0x80008000
dli $4, 0xfffffffe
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
dmtc1 $4, $f0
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
dlsa $4, $5, $6, 3
selnez $4, $5, $6
seleqz $4, $5, $6
bitswap $4, $5
dbitswap $4, $5
align $4, $5, $6, 2
dalign $4, $5, $6, 5
aui $4, $5, 1
daui $4, $5, 1
dahi $4, $4, 1
dati $4, $4, 1
addiupc $4, foo
lwpc $4, foo
lwupc $4, foo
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
dmul $4, $5, $6
ll $4, 8($5)
sc $4, 8($5)
lld $4, 8($5)
scd $4, 8($5)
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
dclz $4, $5
dalign $4, $5, $6, 0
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
dext $4, $5, 3, 4
dext $4, $5, 3, 40
dext $4, $5, 40, 4
dextm $4, $5, 3, 40
dextu $4, $5, 40, 4
dins $4, $5, 3, 4
dins $4, $5, 3, 40
dins $4, $5, 40, 4
dinsm $4, $5, 3, 40
dinsu $4, $5, 40, 4
dext $4, $5, 0, 64
ext $4, $5, 0, 32
ins $4, $5, 31, 1
bovc $4, $4, foo
li $4,-0x80000000
li $4, 0x80000000
dli $4,5
la $4,5
la $4,0x8000
la $4, 0x80000000
la $4,-1
la $4,0x12345678
la $4,0x123456789a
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

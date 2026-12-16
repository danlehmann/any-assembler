add $4, $6, $8
add $7, $9, $11
addi $9, $9, 0x7fff
addiu $6, $6, -1
addiu $9, $9, 0x7fff
addu $4, $6, $8
addu $7, $9, $11
and $4, $6, $8
and $7, $9, $11
andi $6, $6, 255
andi $9, $9, 0x8000
bc1f $fcc1, foo
bc1f foo
bc1t $fcc1, foo
bc1t foo
beq $5, $7, foo
beq $8, $10, foo
beqzc $5, foo
beqzc $8, foo
bgez $5, foo
bgez $8, foo
bgezal $5, foo
bgezal $8, foo
bgtz $5, foo
bgtz $8, foo
blez $5, foo
blez $8, foo
bltz $5, foo
bltz $8, foo
bltzal $5, foo
bltzal $8, foo
bne $5, $7, foo
bne $8, $10, foo
bnezc $5, foo
bnezc $8, foo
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
dmfc2 $6, $5
dmfc2 $9, $8
dmtc2 $6, $5
dmtc2 $9, $8
ehb
ei
ei $6
ei $9
eret
jal foo
jalr $4, $6
jalr $5
jalr $7, $9
jalr $8
jalr.hb $4, $6
jalr.hb $7, $9
jr $5
jr $8
jr.hb $5
jr.hb $8
jrc $6
jrc $9
lb $6, -0x8000($7)
lb $9, 8
lbu $6, 4($29)
lbu $9, 4($29)
ld $6, -0x8000($7)
ld $9, 8
ldc1 $f12, -0x8000($7)
ldc1 $f18, 4($29)
lh $6, 0($5)
lh $9, 8
lhu $6, 0($5)
lhu $9, 8
ll $6, -256($7)
ll $6, 4($29)
ll $9, -256($7)
lui $6, 0x8000
lui $9, 0x8000
lw $6, 4($29)
lw $9, 8
lwc1 $f12, 8
lwc1 $f18, 4($29)
lwl $6, 0x7ffc($6)
lwl $9, 8
lwr $6, 8
lwr $9, 0x7ffc($6)
lwu $6, 8
lwu $9, 8
lwxc1 $f14, $5($6)
lwxc1 $f8, $5($6)
madd $5, $7
madd $8, $10
maddu $5, $7
maddu $8, $10
mfc1 $6, $f12
mfc1 $9, $f18
mfhc1 $6, $f12
mfhc1 $9, $f18
mfhi $4
mfhi $7
mflo $4
mflo $7
movf $4, $6, $fcc1
movf $7, $9, $fcc1
movn $4, $6, $8
movn $7, $9, $11
movt $4, $6, $fcc1
movt $7, $9, $fcc1
movz $4, $6, $8
movz $7, $9, $11
msub $5, $7
msub $8, $10
msubu $5, $7
msubu $8, $10
mtc1 $6, $f12
mtc1 $9, $f18
mthc1 $6, $f12
mthc1 $9, $f18
mthi $5
mthi $8
mtlo $5
mtlo $8
mul $4, $6, $8
mul $7, $9, $11
mult $5, $7
mult $8, $10
multu $5, $7
multu $8, $10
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
sc $9, 4($29)
sd $9, -8($4)
sdbbp
sdbbp 0
sdbbp 77
sdc1 $f12, 0x7ffc($6)
sdc1 $f18, 4($29)
seb $4, $7
seb $7, $10
seh $4, $7
seh $7, $10
sh $6, 0($5)
sh $9, -8($4)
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
swl $6, 0($5)
swl $9, -8($4)
swr $6, 4($29)
swr $9, -0x8000($7)
swxc1 $f10, $5($6)
swxc1 $f16, $5($6)
sync
sync 0
synci -8($4)
synci 0($5)
syscall
syscall 1
teq $5, $7
teq $8, $10
teq $8, $10, 1
teqi $5, -32768
teqi $8, 0
tge $5, $7
tge $8, $10
tge $8, $10, 1
tgei $5, 100
tgei $8, -1
tgeiu $5, 100
tgeiu $8, 100
tgeu $5, $7
tgeu $8, $10
tlbp
tlbr
tlbwi
tlbwr
tlt $5, $7
tlt $5, $7, 0
tlt $8, $10
tlt $8, $10, 1
tlti $5, -32768
tlti $8, -1
tltiu $5, -1
tltiu $8, 1
tltu $5, $7
tltu $8, $10
tne $5, $7
tne $5, $7, 1
tne $8, $10
tnei $5, 100
tnei $8, 0x7fff
wait
wsbh $4, $7
wsbh $7, $10
xor $4, $6, $8
xor $7, $9, $11
xori $6, $6, 0xffff
xori $9, $9, 1
addiu $4, $5, 0x7fff
addiu $4, $5, -32768
addu $4, $5, 7
add $4, $5, 7
add $4, $5, 0x10000
subu $4, $5, 7
sub $4, $5, 7
sub $4, $5, 32768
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
mul $4, $5, 7
div $4, $5, $6
div $zero, $5, $6
div $4, $5, 7
divu $4, $5, $6
rem $4, $5, $6
remu $4, $5, $6
rem $4, $5, 7
mulo $4,$5,$6
mulou $4,$5,$6
ulw $4, 0($5)
ulw $4, 3($5)
usw $4, 0($5)
ulh $4, 0($5)
ulhu $4, 0($5)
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
mul $4, $5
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
jalr.hb $4, $5
bal foo
bgezal $4, foo
bltzal $4, foo
syscall 5
break 5
break 5, 6
sync 1
add $4, $5
add $4, 3
addu $4, 3
sub $4, 3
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
mulo $4, $5
mulou $4, $5
rol $4, $5
rol $4, 3
ror $4, $5
ror $4, 3
rem $4, $5
rem $4, 3
remu $4, $5
remu $4, 3
div $4, 3
divu $4, $5
divu $4, 3
slt $4, 3
sltu $4, 3
seq $4, $5
seq $4, 3
sne $4, $5
sne $4, 3
sgt $4, $5
sgtu $4, $5
addi $4, 3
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
ulw $4, 0($4)
ulw $4, 4
ulw $4, 0x7ffe($5)
ulw $4, 0x7ffd($5)
ulh $4, 0($4)
ulh $4, 0x7fff($5)
ulhu $4, 0($4)
ush $4, 0($5)
ush $4, 0($4)
ush $4, 0x7fff($5)
usw $4,0($4)
usw $4,1($5)
ulw $4,0x12345($4)
ush $4, 0x12345($5)
ulh $4,0x12345($5)
jalr.hb $4,$6
rdhwr $6,$29
mul $4,$6,$8
cache 31,0($5)
pref 0,8
mul $4,$6,3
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
add.s $f1, $f3, $f5
ldc1 $f0, 0($5)
mtc1 $4, $f1
mtc1 $4, $f0
mov.d $f0, $f2
cvt.d.w $f2, $f4
cvt.s.d $f0, $f2
trunc.w.d $f0, $f2
c.eq.s $fcc1, $f2, $f4
c.eq.s $f2, $f4
c.lt.d $f2, $f4
movt $4, $5, $fcc1
movf.s $f0, $f2, $fcc2
movn.s $f0, $f2, $4
bc1f $fcc3, foo
madd.s $f0, $f2, $f4, $f6
msub.d $f0, $f2, $f4, $f6
lwxc1 $f0, $5($6)
l.s $f0, 4($5)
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
lwxc1 $f1, $5($6)
ceil.w.d $f1,$f2
ror $4,$5,3
rol $4,$4,3
ror $4,$5,0
rol $4,$5,0
ror $4,$4,$5
rol $4,$4,$4
beqzc $4, foo
bnezc $4, foo
ll $4, 8($5)
sc $4, 8($5)
cache 1, 8($5)
pref 1, 8($5)
jalr $5, $4
jrc $4
nal
sdbbp 5
clz $4, $5
clo $4, $5
tgei $4, 5
movz $4, $5, $6
lwl $4, 0($5)
bltz $4, foo
blez $4, foo
bgtz $4, foo
bgez $4, foo
bne $4, $5, foo
beq $4, $0, foo
jr $ra
li $4, 5
bnez $4, foo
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
mul $4, $5, 5
mult $4, $5
madd $4, $5
cache 1, 300($5)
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
bgtl $4,$0,foo
bgtl $0,$4,foo
bgtl $0,$0,foo
bgel $4,$0,foo
bgel $0,$4,foo
bgel $0,$0,foo
bltl $4,$0,foo
bltl $0,$4,foo
bltl $0,$0,foo
blel $4,$0,foo
blel $0,$4,foo
blel $0,$0,foo
bgtul $4,$0,foo
bgtul $0,$4,foo
bgtul $0,$0,foo
bgeul $4,$0,foo
bgeul $0,$4,foo
bgeul $0,$0,foo
bltul $4,$0,foo
bltul $0,$4,foo
bltul $0,$0,foo
bleul $4,$0,foo
bleul $0,$4,foo
bleul $0,$0,foo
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
beqzc $0,foo
bnezc $0,foo
addu $4,$5,0xffffffff
add $4,$5,0xffffffff
slt $4,$4,0xffffffff
seq $4,$5,0xffffffff
rem $4,$5,0xffffffff
div $4,$5,$0
div $4,$5,0
rem $0,$5,$6
remu $0,$5,$6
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
lw $4, 32768($4)
lw $4, 32768($5)
lw $4, 32768
sw $4, 32768($4)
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
sub $4, $5, -0xffffffff
sub $4, $4, -0xffffffff
sub $4, $5, -0xffff8000
sub $4, $4, -0xffff8000
sub $4, $5, -0xffff8001
sub $4, $4, -0xffff8001
sub $4, $5, -0xffff7fff
sub $4, $4, -0xffff7fff
sub $4, $5, -0x8000
sub $4, $4, -0x8000
sub $4, $5, -0x8001
sub $4, $4, -0x8001
sub $4, $5, 0x7fff
sub $4, $4, 0x7fff
sub $4, $5, 0x8000
sub $4, $4, 0x8000
sub $4, $5, -0x80000000
sub $4, $4, -0x80000000
sub $4, $5, 0x80000000
sub $4, $4, 0x80000000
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
addu16 $2,$5,$6
addu16 $4,$2,$6
addu16 $4,$5,$2
addu16 $3,$5,$6
addu16 $4,$3,$6
addu16 $4,$5,$3
addu16 $4,$5,$6
addu16 $4,$4,$6
addu16 $4,$5,$4
addu16 $5,$5,$6
addu16 $4,$5,$5
addu16 $6,$5,$6
addu16 $4,$6,$6
addu16 $7,$5,$6
addu16 $4,$7,$6
addu16 $4,$5,$7
addu16 $16,$5,$6
addu16 $4,$16,$6
addu16 $4,$5,$16
addu16 $17,$5,$6
addu16 $4,$17,$6
addu16 $4,$5,$17
addu16 $s0,$5,$6
addu16 $4,$s0,$6
addu16 $4,$5,$s0
addu16 $s1,$5,$6
addu16 $4,$s1,$6
addu16 $4,$5,$s1
addu16 $v0,$5,$6
addu16 $4,$v0,$6
addu16 $4,$5,$v0
addu16 $a0,$5,$6
addu16 $4,$a0,$6
addu16 $4,$5,$a0
subu16 $2,$5,$6
subu16 $4,$2,$6
subu16 $4,$5,$2
subu16 $3,$5,$6
subu16 $4,$3,$6
subu16 $4,$5,$3
subu16 $4,$5,$6
subu16 $4,$4,$6
subu16 $4,$5,$4
subu16 $5,$5,$6
subu16 $4,$5,$5
subu16 $6,$5,$6
subu16 $4,$6,$6
subu16 $7,$5,$6
subu16 $4,$7,$6
subu16 $4,$5,$7
subu16 $16,$5,$6
subu16 $4,$16,$6
subu16 $4,$5,$16
subu16 $17,$5,$6
subu16 $4,$17,$6
subu16 $4,$5,$17
subu16 $s0,$5,$6
subu16 $4,$s0,$6
subu16 $4,$5,$s0
subu16 $s1,$5,$6
subu16 $4,$s1,$6
subu16 $4,$5,$s1
subu16 $v0,$5,$6
subu16 $4,$v0,$6
subu16 $4,$5,$v0
subu16 $a0,$5,$6
subu16 $4,$a0,$6
subu16 $4,$5,$a0
and16 $2,$5
and16 $4,$2
and16 $3,$5
and16 $4,$3
and16 $4,$5
and16 $4,$4
and16 $5,$5
and16 $6,$5
and16 $4,$6
and16 $7,$5
and16 $4,$7
and16 $16,$5
and16 $4,$16
and16 $17,$5
and16 $4,$17
and16 $s0,$5
and16 $4,$s0
and16 $s1,$5
and16 $4,$s1
and16 $v0,$5
and16 $4,$v0
and16 $a0,$5
and16 $4,$a0
or16 $2,$5
or16 $4,$2
or16 $3,$5
or16 $4,$3
or16 $4,$5
or16 $4,$4
or16 $5,$5
or16 $6,$5
or16 $4,$6
or16 $7,$5
or16 $4,$7
or16 $16,$5
or16 $4,$16
or16 $17,$5
or16 $4,$17
or16 $s0,$5
or16 $4,$s0
or16 $s1,$5
or16 $4,$s1
or16 $v0,$5
or16 $4,$v0
or16 $a0,$5
or16 $4,$a0
xor16 $2,$5
xor16 $4,$2
xor16 $3,$5
xor16 $4,$3
xor16 $4,$5
xor16 $4,$4
xor16 $5,$5
xor16 $6,$5
xor16 $4,$6
xor16 $7,$5
xor16 $4,$7
xor16 $16,$5
xor16 $4,$16
xor16 $17,$5
xor16 $4,$17
xor16 $s0,$5
xor16 $4,$s0
xor16 $s1,$5
xor16 $4,$s1
xor16 $v0,$5
xor16 $4,$v0
xor16 $a0,$5
xor16 $4,$a0
not16 $2,$5
not16 $4,$2
not16 $3,$5
not16 $4,$3
not16 $4,$5
not16 $4,$4
not16 $5,$5
not16 $6,$5
not16 $4,$6
not16 $7,$5
not16 $4,$7
not16 $16,$5
not16 $4,$16
not16 $17,$5
not16 $4,$17
not16 $s0,$5
not16 $4,$s0
not16 $s1,$5
not16 $4,$s1
not16 $v0,$5
not16 $4,$v0
not16 $a0,$5
not16 $4,$a0
lw16 $2,4($5)
lw16 $4,4($2)
lw16 $3,4($5)
lw16 $4,4($3)
lw16 $4,4($5)
lw16 $4,4($4)
lw16 $5,4($5)
lw16 $6,4($5)
lw16 $4,4($6)
lw16 $7,4($5)
lw16 $4,4($7)
lw16 $16,4($5)
lw16 $4,4($16)
lw16 $17,4($5)
lw16 $4,4($17)
lw16 $s0,4($5)
lw16 $4,4($s0)
lw16 $s1,4($5)
lw16 $4,4($s1)
lw16 $v0,4($5)
lw16 $4,4($v0)
lw16 $a0,4($5)
lw16 $4,4($a0)
lw16 $4,0($5)
lw16 $4,8($5)
lw16 $4,12($5)
lw16 $4,16($5)
lw16 $4,28($5)
lw16 $4,32($5)
lw16 $4,60($5)
lw16 $4,0x10($5)
sw16 $0,4($5)
sw16 $2,4($5)
sw16 $4,4($2)
sw16 $3,4($5)
sw16 $4,4($3)
sw16 $4,4($5)
sw16 $4,4($4)
sw16 $5,4($5)
sw16 $6,4($5)
sw16 $4,4($6)
sw16 $7,4($5)
sw16 $4,4($7)
sw16 $4,4($16)
sw16 $17,4($5)
sw16 $4,4($17)
sw16 $zero,4($5)
sw16 $4,4($s0)
sw16 $s1,4($5)
sw16 $4,4($s1)
sw16 $v0,4($5)
sw16 $4,4($v0)
sw16 $a0,4($5)
sw16 $4,4($a0)
sw16 $4,0($5)
sw16 $4,8($5)
sw16 $4,12($5)
sw16 $4,16($5)
sw16 $4,28($5)
sw16 $4,32($5)
sw16 $4,60($5)
sw16 $4,0x10($5)
lbu16 $2,4($5)
lbu16 $4,4($2)
lbu16 $3,4($5)
lbu16 $4,4($3)
lbu16 $4,4($5)
lbu16 $4,4($4)
lbu16 $5,4($5)
lbu16 $6,4($5)
lbu16 $4,4($6)
lbu16 $7,4($5)
lbu16 $4,4($7)
lbu16 $16,4($5)
lbu16 $4,4($16)
lbu16 $17,4($5)
lbu16 $4,4($17)
lbu16 $s0,4($5)
lbu16 $4,4($s0)
lbu16 $s1,4($5)
lbu16 $4,4($s1)
lbu16 $v0,4($5)
lbu16 $4,4($v0)
lbu16 $a0,4($5)
lbu16 $4,4($a0)
lbu16 $4,-1($5)
lbu16 $4,0($5)
lbu16 $4,1($5)
lbu16 $4,2($5)
lbu16 $4,3($5)
lbu16 $4,5($5)
lbu16 $4,6($5)
lbu16 $4,7($5)
lbu16 $4,8($5)
lbu16 $4,12($5)
lbu16 $4,14($5)
lhu16 $2,4($5)
lhu16 $4,4($2)
lhu16 $3,4($5)
lhu16 $4,4($3)
lhu16 $4,4($5)
lhu16 $4,4($4)
lhu16 $5,4($5)
lhu16 $6,4($5)
lhu16 $4,4($6)
lhu16 $7,4($5)
lhu16 $4,4($7)
lhu16 $16,4($5)
lhu16 $4,4($16)
lhu16 $17,4($5)
lhu16 $4,4($17)
lhu16 $s0,4($5)
lhu16 $4,4($s0)
lhu16 $s1,4($5)
lhu16 $4,4($s1)
lhu16 $v0,4($5)
lhu16 $4,4($v0)
lhu16 $a0,4($5)
lhu16 $4,4($a0)
lhu16 $4,0($5)
lhu16 $4,2($5)
lhu16 $4,6($5)
lhu16 $4,8($5)
lhu16 $4,12($5)
lhu16 $4,14($5)
lhu16 $4,16($5)
lhu16 $4,28($5)
lhu16 $4,30($5)
lhu16 $4,0x10($5)
sb16 $0,4($5)
sb16 $2,4($5)
sb16 $4,4($2)
sb16 $3,4($5)
sb16 $4,4($3)
sb16 $4,4($5)
sb16 $4,4($4)
sb16 $5,4($5)
sb16 $6,4($5)
sb16 $4,4($6)
sb16 $7,4($5)
sb16 $4,4($7)
sb16 $4,4($16)
sb16 $17,4($5)
sb16 $4,4($17)
sb16 $zero,4($5)
sb16 $4,4($s0)
sb16 $s1,4($5)
sb16 $4,4($s1)
sb16 $v0,4($5)
sb16 $4,4($v0)
sb16 $a0,4($5)
sb16 $4,4($a0)
sb16 $4,0($5)
sb16 $4,1($5)
sb16 $4,2($5)
sb16 $4,3($5)
sb16 $4,5($5)
sb16 $4,6($5)
sb16 $4,7($5)
sb16 $4,8($5)
sb16 $4,12($5)
sb16 $4,14($5)
sb16 $4,15($5)
sh16 $0,4($5)
sh16 $2,4($5)
sh16 $4,4($2)
sh16 $3,4($5)
sh16 $4,4($3)
sh16 $4,4($5)
sh16 $4,4($4)
sh16 $5,4($5)
sh16 $6,4($5)
sh16 $4,4($6)
sh16 $7,4($5)
sh16 $4,4($7)
sh16 $4,4($16)
sh16 $17,4($5)
sh16 $4,4($17)
sh16 $zero,4($5)
sh16 $4,4($s0)
sh16 $s1,4($5)
sh16 $4,4($s1)
sh16 $v0,4($5)
sh16 $4,4($v0)
sh16 $a0,4($5)
sh16 $4,4($a0)
sh16 $4,0($5)
sh16 $4,2($5)
sh16 $4,6($5)
sh16 $4,8($5)
sh16 $4,12($5)
sh16 $4,14($5)
sh16 $4,16($5)
sh16 $4,28($5)
sh16 $4,30($5)
sh16 $4,0x10($5)
lw $0,8($sp)
lw $at,8($sp)
lw $2,8($sp)
lw $3,8($sp)
lw $4,8($sp)
lw $5,8($sp)
lw $6,8($sp)
lw $7,8($sp)
lw $8,8($sp)
lw $16,8($sp)
lw $17,8($sp)
lw $18,8($sp)
lw $25,8($sp)
lw $28,8($sp)
lw $29,8($sp)
lw $30,8($sp)
lw $31,8($sp)
lw $zero,8($sp)
lw $sp,8($sp)
lw $gp,8($sp)
lw $ra,8($sp)
lw $s0,8($sp)
lw $s1,8($sp)
lw $v0,8($sp)
lw $a0,8($sp)
lw $4,-2($sp)
lw $17,-2($sp)
lw $4,-1($sp)
lw $17,-1($sp)
lw $4,0($sp)
lw $17,0($sp)
lw $4,1($sp)
lw $17,1($sp)
lw $4,2($sp)
lw $17,2($sp)
lw $4,3($sp)
lw $17,3($sp)
lw $4,4($sp)
lw $17,4($sp)
lw $4,5($sp)
lw $17,5($sp)
lw $4,6($sp)
lw $17,6($sp)
lw $4,7($sp)
lw $17,7($sp)
lw $4,12($sp)
lw $17,12($sp)
lw $4,14($sp)
lw $17,14($sp)
lw $4,15($sp)
lw $17,15($sp)
lw $4,16($sp)
lw $17,16($sp)
lw $4,28($sp)
lw $17,28($sp)
lw $4,30($sp)
lw $17,30($sp)
lw $4,31($sp)
lw $17,31($sp)
lw $4,32($sp)
lw $17,32($sp)
lw $4,60($sp)
lw $17,60($sp)
lw $4,62($sp)
lw $17,62($sp)
lw $4,64($sp)
lw $17,64($sp)
lw $4,120($sp)
lw $17,120($sp)
lw $4,124($sp)
lw $17,124($sp)
lw $4,125($sp)
lw $17,125($sp)
lw $4,126($sp)
lw $17,126($sp)
lw $4,128($sp)
lw $17,128($sp)
lw $4,252($sp)
lw $17,252($sp)
lw $4,256($sp)
lw $17,256($sp)
lw $4,508($sp)
lw $17,508($sp)
lw $4,512($sp)
lw $17,512($sp)
lw $4,-4($sp)
lw $17,-4($sp)
lw $0,8($gp)
lw $at,8($gp)
lw $2,8($gp)
lw $3,8($gp)
lw $4,8($gp)
lw $5,8($gp)
lw $6,8($gp)
lw $7,8($gp)
lw $8,8($gp)
lw $16,8($gp)
lw $17,8($gp)
lw $18,8($gp)
lw $25,8($gp)
lw $28,8($gp)
lw $29,8($gp)
lw $30,8($gp)
lw $31,8($gp)
lw $zero,8($gp)
lw $sp,8($gp)
lw $gp,8($gp)
lw $ra,8($gp)
lw $s0,8($gp)
lw $s1,8($gp)
lw $v0,8($gp)
lw $a0,8($gp)
lw $4,-2($gp)
lw $17,-2($gp)
lw $4,-1($gp)
lw $17,-1($gp)
lw $4,0($gp)
lw $17,0($gp)
lw $4,1($gp)
lw $17,1($gp)
lw $4,2($gp)
lw $17,2($gp)
lw $4,3($gp)
lw $17,3($gp)
lw $4,4($gp)
lw $17,4($gp)
lw $4,5($gp)
lw $17,5($gp)
lw $4,6($gp)
lw $17,6($gp)
lw $4,7($gp)
lw $17,7($gp)
lw $4,12($gp)
lw $17,12($gp)
lw $4,14($gp)
lw $17,14($gp)
lw $4,15($gp)
lw $17,15($gp)
lw $4,16($gp)
lw $17,16($gp)
lw $4,28($gp)
lw $17,28($gp)
lw $4,30($gp)
lw $17,30($gp)
lw $4,31($gp)
lw $17,31($gp)
lw $4,32($gp)
lw $17,32($gp)
lw $4,60($gp)
lw $17,60($gp)
lw $4,62($gp)
lw $17,62($gp)
lw $4,64($gp)
lw $17,64($gp)
lw $4,120($gp)
lw $17,120($gp)
lw $4,124($gp)
lw $17,124($gp)
lw $4,125($gp)
lw $17,125($gp)
lw $4,126($gp)
lw $17,126($gp)
lw $4,128($gp)
lw $17,128($gp)
lw $4,252($gp)
lw $17,252($gp)
lw $4,256($gp)
lw $17,256($gp)
lw $4,508($gp)
lw $17,508($gp)
lw $4,512($gp)
lw $17,512($gp)
lw $4,-4($gp)
lw $17,-4($gp)
lw $0,8($29)
lw $at,8($29)
lw $2,8($29)
lw $3,8($29)
lw $4,8($29)
lw $5,8($29)
lw $6,8($29)
lw $7,8($29)
lw $8,8($29)
lw $16,8($29)
lw $17,8($29)
lw $18,8($29)
lw $25,8($29)
lw $28,8($29)
lw $29,8($29)
lw $30,8($29)
lw $31,8($29)
lw $zero,8($29)
lw $sp,8($29)
lw $gp,8($29)
lw $ra,8($29)
lw $s0,8($29)
lw $s1,8($29)
lw $v0,8($29)
lw $a0,8($29)
lw $4,-2($29)
lw $17,-2($29)
lw $4,-1($29)
lw $17,-1($29)
lw $4,0($29)
lw $17,0($29)
lw $4,1($29)
lw $17,1($29)
lw $4,2($29)
lw $17,2($29)
lw $4,3($29)
lw $17,3($29)
lw $4,4($29)
lw $17,4($29)
lw $4,5($29)
lw $17,5($29)
lw $4,6($29)
lw $17,6($29)
lw $4,7($29)
lw $17,7($29)
lw $4,12($29)
lw $17,12($29)
lw $4,14($29)
lw $17,14($29)
lw $4,15($29)
lw $17,15($29)
lw $4,16($29)
lw $17,16($29)
lw $4,28($29)
lw $17,28($29)
lw $4,30($29)
lw $17,30($29)
lw $4,31($29)
lw $17,31($29)
lw $4,32($29)
lw $17,32($29)
lw $4,60($29)
lw $17,60($29)
lw $4,62($29)
lw $17,62($29)
lw $4,64($29)
lw $17,64($29)
lw $4,120($29)
lw $17,120($29)
lw $4,124($29)
lw $17,124($29)
lw $4,125($29)
lw $17,125($29)
lw $4,126($29)
lw $17,126($29)
lw $4,128($29)
lw $17,128($29)
lw $4,252($29)
lw $17,252($29)
lw $4,256($29)
lw $17,256($29)
lw $4,508($29)
lw $17,508($29)
lw $4,512($29)
lw $17,512($29)
lw $4,-4($29)
lw $17,-4($29)
lw $0,8($28)
lw $at,8($28)
lw $2,8($28)
lw $3,8($28)
lw $4,8($28)
lw $5,8($28)
lw $6,8($28)
lw $7,8($28)
lw $8,8($28)
lw $16,8($28)
lw $17,8($28)
lw $18,8($28)
lw $25,8($28)
lw $28,8($28)
lw $29,8($28)
lw $30,8($28)
lw $31,8($28)
lw $zero,8($28)
lw $sp,8($28)
lw $gp,8($28)
lw $ra,8($28)
lw $s0,8($28)
lw $s1,8($28)
lw $v0,8($28)
lw $a0,8($28)
lw $4,-2($28)
lw $17,-2($28)
lw $4,-1($28)
lw $17,-1($28)
lw $4,0($28)
lw $17,0($28)
lw $4,1($28)
lw $17,1($28)
lw $4,2($28)
lw $17,2($28)
lw $4,3($28)
lw $17,3($28)
lw $4,4($28)
lw $17,4($28)
lw $4,5($28)
lw $17,5($28)
lw $4,6($28)
lw $17,6($28)
lw $4,7($28)
lw $17,7($28)
lw $4,12($28)
lw $17,12($28)
lw $4,14($28)
lw $17,14($28)
lw $4,15($28)
lw $17,15($28)
lw $4,16($28)
lw $17,16($28)
lw $4,28($28)
lw $17,28($28)
lw $4,30($28)
lw $17,30($28)
lw $4,31($28)
lw $17,31($28)
lw $4,32($28)
lw $17,32($28)
lw $4,60($28)
lw $17,60($28)
lw $4,62($28)
lw $17,62($28)
lw $4,64($28)
lw $17,64($28)
lw $4,120($28)
lw $17,120($28)
lw $4,124($28)
lw $17,124($28)
lw $4,125($28)
lw $17,125($28)
lw $4,126($28)
lw $17,126($28)
lw $4,128($28)
lw $17,128($28)
lw $4,252($28)
lw $17,252($28)
lw $4,256($28)
lw $17,256($28)
lw $4,508($28)
lw $17,508($28)
lw $4,512($28)
lw $17,512($28)
lw $4,-4($28)
lw $17,-4($28)
sw $0,8($sp)
sw $at,8($sp)
sw $2,8($sp)
sw $3,8($sp)
sw $4,8($sp)
sw $5,8($sp)
sw $6,8($sp)
sw $7,8($sp)
sw $8,8($sp)
sw $16,8($sp)
sw $17,8($sp)
sw $18,8($sp)
sw $25,8($sp)
sw $28,8($sp)
sw $29,8($sp)
sw $30,8($sp)
sw $31,8($sp)
sw $zero,8($sp)
sw $sp,8($sp)
sw $gp,8($sp)
sw $ra,8($sp)
sw $s0,8($sp)
sw $s1,8($sp)
sw $v0,8($sp)
sw $a0,8($sp)
sw $4,-2($sp)
sw $17,-2($sp)
sw $4,-1($sp)
sw $17,-1($sp)
sw $4,0($sp)
sw $17,0($sp)
sw $4,1($sp)
sw $17,1($sp)
sw $4,2($sp)
sw $17,2($sp)
sw $4,3($sp)
sw $17,3($sp)
sw $4,4($sp)
sw $17,4($sp)
sw $4,5($sp)
sw $17,5($sp)
sw $4,6($sp)
sw $17,6($sp)
sw $4,7($sp)
sw $17,7($sp)
sw $4,12($sp)
sw $17,12($sp)
sw $4,14($sp)
sw $17,14($sp)
sw $4,15($sp)
sw $17,15($sp)
sw $4,16($sp)
sw $17,16($sp)
sw $4,28($sp)
sw $17,28($sp)
sw $4,30($sp)
sw $17,30($sp)
sw $4,31($sp)
sw $17,31($sp)
sw $4,32($sp)
sw $17,32($sp)
sw $4,60($sp)
sw $17,60($sp)
sw $4,62($sp)
sw $17,62($sp)
sw $4,64($sp)
sw $17,64($sp)
sw $4,120($sp)
sw $17,120($sp)
sw $4,124($sp)
sw $17,124($sp)
sw $4,125($sp)
sw $17,125($sp)
sw $4,126($sp)
sw $17,126($sp)
sw $4,128($sp)
sw $17,128($sp)
sw $4,252($sp)
sw $17,252($sp)
sw $4,256($sp)
sw $17,256($sp)
sw $4,508($sp)
sw $17,508($sp)
sw $4,512($sp)
sw $17,512($sp)
sw $4,-4($sp)
sw $17,-4($sp)
sw $0,8($gp)
sw $at,8($gp)
sw $2,8($gp)
sw $3,8($gp)
sw $4,8($gp)
sw $5,8($gp)
sw $6,8($gp)
sw $7,8($gp)
sw $8,8($gp)
sw $16,8($gp)
sw $17,8($gp)
sw $18,8($gp)
sw $25,8($gp)
sw $28,8($gp)
sw $29,8($gp)
sw $30,8($gp)
sw $31,8($gp)
sw $zero,8($gp)
sw $sp,8($gp)
sw $gp,8($gp)
sw $ra,8($gp)
sw $s0,8($gp)
sw $s1,8($gp)
sw $v0,8($gp)
sw $a0,8($gp)
sw $4,-2($gp)
sw $17,-2($gp)
sw $4,-1($gp)
sw $17,-1($gp)
sw $4,0($gp)
sw $17,0($gp)
sw $4,1($gp)
sw $17,1($gp)
sw $4,2($gp)
sw $17,2($gp)
sw $4,3($gp)
sw $17,3($gp)
sw $4,4($gp)
sw $17,4($gp)
sw $4,5($gp)
sw $17,5($gp)
sw $4,6($gp)
sw $17,6($gp)
sw $4,7($gp)
sw $17,7($gp)
sw $4,12($gp)
sw $17,12($gp)
sw $4,14($gp)
sw $17,14($gp)
sw $4,15($gp)
sw $17,15($gp)
sw $4,16($gp)
sw $17,16($gp)
sw $4,28($gp)
sw $17,28($gp)
sw $4,30($gp)
sw $17,30($gp)
sw $4,31($gp)
sw $17,31($gp)
sw $4,32($gp)
sw $17,32($gp)
sw $4,60($gp)
sw $17,60($gp)
sw $4,62($gp)
sw $17,62($gp)
sw $4,64($gp)
sw $17,64($gp)
sw $4,120($gp)
sw $17,120($gp)
sw $4,124($gp)
sw $17,124($gp)
sw $4,125($gp)
sw $17,125($gp)
sw $4,126($gp)
sw $17,126($gp)
sw $4,128($gp)
sw $17,128($gp)
sw $4,252($gp)
sw $17,252($gp)
sw $4,256($gp)
sw $17,256($gp)
sw $4,508($gp)
sw $17,508($gp)
sw $4,512($gp)
sw $17,512($gp)
sw $4,-4($gp)
sw $17,-4($gp)
sw $0,8($29)
sw $at,8($29)
sw $2,8($29)
sw $3,8($29)
sw $4,8($29)
sw $5,8($29)
sw $6,8($29)
sw $7,8($29)
sw $8,8($29)
sw $16,8($29)
sw $17,8($29)
sw $18,8($29)
sw $25,8($29)
sw $28,8($29)
sw $29,8($29)
sw $30,8($29)
sw $31,8($29)
sw $zero,8($29)
sw $sp,8($29)
sw $gp,8($29)
sw $ra,8($29)
sw $s0,8($29)
sw $s1,8($29)
sw $v0,8($29)
sw $a0,8($29)
sw $4,-2($29)
sw $17,-2($29)
sw $4,-1($29)
sw $17,-1($29)
sw $4,0($29)
sw $17,0($29)
sw $4,1($29)
sw $17,1($29)
sw $4,2($29)
sw $17,2($29)
sw $4,3($29)
sw $17,3($29)
sw $4,4($29)
sw $17,4($29)
sw $4,5($29)
sw $17,5($29)
sw $4,6($29)
sw $17,6($29)
sw $4,7($29)
sw $17,7($29)
sw $4,12($29)
sw $17,12($29)
sw $4,14($29)
sw $17,14($29)
sw $4,15($29)
sw $17,15($29)
sw $4,16($29)
sw $17,16($29)
sw $4,28($29)
sw $17,28($29)
sw $4,30($29)
sw $17,30($29)
sw $4,31($29)
sw $17,31($29)
sw $4,32($29)
sw $17,32($29)
sw $4,60($29)
sw $17,60($29)
sw $4,62($29)
sw $17,62($29)
sw $4,64($29)
sw $17,64($29)
sw $4,120($29)
sw $17,120($29)
sw $4,124($29)
sw $17,124($29)
sw $4,125($29)
sw $17,125($29)
sw $4,126($29)
sw $17,126($29)
sw $4,128($29)
sw $17,128($29)
sw $4,252($29)
sw $17,252($29)
sw $4,256($29)
sw $17,256($29)
sw $4,508($29)
sw $17,508($29)
sw $4,512($29)
sw $17,512($29)
sw $4,-4($29)
sw $17,-4($29)
sw $0,8($28)
sw $at,8($28)
sw $2,8($28)
sw $3,8($28)
sw $4,8($28)
sw $5,8($28)
sw $6,8($28)
sw $7,8($28)
sw $8,8($28)
sw $16,8($28)
sw $17,8($28)
sw $18,8($28)
sw $25,8($28)
sw $28,8($28)
sw $29,8($28)
sw $30,8($28)
sw $31,8($28)
sw $zero,8($28)
sw $sp,8($28)
sw $gp,8($28)
sw $ra,8($28)
sw $s0,8($28)
sw $s1,8($28)
sw $v0,8($28)
sw $a0,8($28)
sw $4,-2($28)
sw $17,-2($28)
sw $4,-1($28)
sw $17,-1($28)
sw $4,0($28)
sw $17,0($28)
sw $4,1($28)
sw $17,1($28)
sw $4,2($28)
sw $17,2($28)
sw $4,3($28)
sw $17,3($28)
sw $4,4($28)
sw $17,4($28)
sw $4,5($28)
sw $17,5($28)
sw $4,6($28)
sw $17,6($28)
sw $4,7($28)
sw $17,7($28)
sw $4,12($28)
sw $17,12($28)
sw $4,14($28)
sw $17,14($28)
sw $4,15($28)
sw $17,15($28)
sw $4,16($28)
sw $17,16($28)
sw $4,28($28)
sw $17,28($28)
sw $4,30($28)
sw $17,30($28)
sw $4,31($28)
sw $17,31($28)
sw $4,32($28)
sw $17,32($28)
sw $4,60($28)
sw $17,60($28)
sw $4,62($28)
sw $17,62($28)
sw $4,64($28)
sw $17,64($28)
sw $4,120($28)
sw $17,120($28)
sw $4,124($28)
sw $17,124($28)
sw $4,125($28)
sw $17,125($28)
sw $4,126($28)
sw $17,126($28)
sw $4,128($28)
sw $17,128($28)
sw $4,252($28)
sw $17,252($28)
sw $4,256($28)
sw $17,256($28)
sw $4,508($28)
sw $17,508($28)
sw $4,512($28)
sw $17,512($28)
sw $4,-4($28)
sw $17,-4($28)
swsp $0,8($sp)
jr16 $0
jrc $0
jalrs16 $0
jalr $0
mfhi16 $0
mflo16 $0
jr $0
mfhi $0
mflo $0
swsp $at,8($sp)
jr16 $at
jrc $at
jalrs16 $at
jalr $at
mfhi16 $at
mflo16 $at
jr $at
mfhi $at
mflo $at
swsp $2,8($sp)
jr16 $2
jrc $2
jalrs16 $2
jalr $2
mfhi16 $2
mflo16 $2
jr $2
mfhi $2
mflo $2
swsp $3,8($sp)
jr16 $3
jrc $3
jalrs16 $3
jalr $3
mfhi16 $3
mflo16 $3
jr $3
mfhi $3
mflo $3
swsp $4,8($sp)
jr16 $4
jalrs16 $4
mfhi16 $4
mflo16 $4
swsp $5,8($sp)
jr16 $5
jrc $5
jalrs16 $5
mfhi16 $5
mflo16 $5
mfhi $5
mflo $5
swsp $6,8($sp)
jr16 $6
jalrs16 $6
jalr $6
mfhi16 $6
mflo16 $6
jr $6
mfhi $6
mflo $6
swsp $7,8($sp)
jr16 $7
jrc $7
jalrs16 $7
jalr $7
mfhi16 $7
mflo16 $7
jr $7
swsp $8,8($sp)
jr16 $8
jrc $8
jalrs16 $8
mfhi16 $8
mflo16 $8
mfhi $8
mflo $8
swsp $16,8($sp)
jr16 $16
jrc $16
jalrs16 $16
jalr $16
mfhi16 $16
mflo16 $16
jr $16
mfhi $16
mflo $16
swsp $17,8($sp)
jr16 $17
jrc $17
jalrs16 $17
jalr $17
mfhi16 $17
mflo16 $17
jr $17
mfhi $17
mflo $17
swsp $18,8($sp)
jr16 $18
jrc $18
jalrs16 $18
jalr $18
mfhi16 $18
mflo16 $18
jr $18
mfhi $18
mflo $18
swsp $25,8($sp)
jr16 $25
jrc $25
jalrs16 $25
jalr $25
mfhi16 $25
mflo16 $25
jr $25
mfhi $25
mflo $25
swsp $28,8($sp)
jr16 $28
jrc $28
jalrs16 $28
jalr $28
mfhi16 $28
mflo16 $28
jr $28
mfhi $28
mflo $28
swsp $29,8($sp)
jr16 $29
jrc $29
jalrs16 $29
jalr $29
mfhi16 $29
mflo16 $29
jr $29
mfhi $29
mflo $29
swsp $30,8($sp)
jr16 $30
jrc $30
jalrs16 $30
jalr $30
mfhi16 $30
mflo16 $30
jr $30
mfhi $30
mflo $30
swsp $31,8($sp)
jr16 $31
jrc $31
jalrs16 $31
jalr $31
mfhi16 $31
mflo16 $31
jr $31
mfhi $31
mflo $31
swsp $zero,8($sp)
jr16 $zero
jrc $zero
jalrs16 $zero
jalr $zero
mfhi16 $zero
mflo16 $zero
jr $zero
mfhi $zero
mflo $zero
swsp $sp,8($sp)
jr16 $sp
jrc $sp
jalrs16 $sp
jalr $sp
mfhi16 $sp
mflo16 $sp
jr $sp
mfhi $sp
mflo $sp
swsp $gp,8($sp)
jr16 $gp
jrc $gp
jalrs16 $gp
jalr $gp
mfhi16 $gp
mflo16 $gp
jr $gp
mfhi $gp
mflo $gp
swsp $ra,8($sp)
jr16 $ra
jrc $ra
jalrs16 $ra
jalr $ra
mfhi16 $ra
mflo16 $ra
mfhi $ra
mflo $ra
swsp $s0,8($sp)
jr16 $s0
jrc $s0
jalrs16 $s0
jalr $s0
mfhi16 $s0
mflo16 $s0
jr $s0
mfhi $s0
mflo $s0
swsp $s1,8($sp)
jr16 $s1
jrc $s1
jalrs16 $s1
jalr $s1
mfhi16 $s1
mflo16 $s1
jr $s1
mfhi $s1
mflo $s1
swsp $v0,8($sp)
jr16 $v0
jrc $v0
jalrs16 $v0
jalr $v0
mfhi16 $v0
mflo16 $v0
jr $v0
mfhi $v0
mflo $v0
swsp $a0,8($sp)
jr16 $a0
jrc $a0
jalrs16 $a0
jalr $a0
mfhi16 $a0
mflo16 $a0
jr $a0
mfhi $a0
mflo $a0
swsp $4,0($sp)
swsp $4,4($sp)
swsp $4,12($sp)
swsp $4,16($sp)
swsp $4,28($sp)
swsp $4,32($sp)
swsp $4,60($sp)
swsp $4,64($sp)
swsp $4,120($sp)
swsp $4,124($sp)
li16 $2,-1
li16 $2,0
li16 $2,1
li16 $2,2
li16 $2,3
li16 $2,4
li16 $2,5
li16 $2,6
li16 $2,7
li16 $2,8
li16 $2,9
li16 $2,12
li16 $2,15
li16 $2,16
li16 $2,17
li16 $2,24
li16 $2,31
li16 $2,32
li16 $2,33
li16 $2,63
li16 $2,64
li16 $2,65
li16 $2,126
li16 $3,-1
li16 $3,0
li16 $3,1
li16 $3,2
li16 $3,3
li16 $3,4
li16 $3,5
li16 $3,6
li16 $3,7
li16 $3,8
li16 $3,9
li16 $3,12
li16 $3,15
li16 $3,16
li16 $3,17
li16 $3,24
li16 $3,31
li16 $3,32
li16 $3,33
li16 $3,63
li16 $3,64
li16 $3,65
li16 $3,126
li16 $4,-1
li16 $4,0
li16 $4,1
li16 $4,2
li16 $4,3
li16 $4,4
li16 $4,5
li16 $4,6
li16 $4,7
li16 $4,8
li16 $4,9
li16 $4,12
li16 $4,15
li16 $4,16
li16 $4,17
li16 $4,24
li16 $4,31
li16 $4,32
li16 $4,33
li16 $4,63
li16 $4,64
li16 $4,65
li16 $4,126
li16 $5,-1
li16 $5,0
li16 $5,1
li16 $5,2
li16 $5,3
li16 $5,4
li16 $5,5
li16 $5,6
li16 $5,7
li16 $5,8
li16 $5,9
li16 $5,12
li16 $5,15
li16 $5,16
li16 $5,17
li16 $5,24
li16 $5,31
li16 $5,32
li16 $5,33
li16 $5,63
li16 $5,64
li16 $5,65
li16 $5,126
li16 $6,-1
li16 $6,0
li16 $6,1
li16 $6,2
li16 $6,3
li16 $6,4
li16 $6,5
li16 $6,6
li16 $6,7
li16 $6,8
li16 $6,9
li16 $6,12
li16 $6,15
li16 $6,16
li16 $6,17
li16 $6,24
li16 $6,31
li16 $6,32
li16 $6,33
li16 $6,63
li16 $6,64
li16 $6,65
li16 $6,126
li16 $7,-1
li16 $7,0
li16 $7,1
li16 $7,2
li16 $7,3
li16 $7,4
li16 $7,5
li16 $7,6
li16 $7,7
li16 $7,8
li16 $7,9
li16 $7,12
li16 $7,15
li16 $7,16
li16 $7,17
li16 $7,24
li16 $7,31
li16 $7,32
li16 $7,33
li16 $7,63
li16 $7,64
li16 $7,65
li16 $7,126
li16 $16,-1
li16 $16,0
li16 $16,1
li16 $16,2
li16 $16,3
li16 $16,4
li16 $16,5
li16 $16,6
li16 $16,7
li16 $16,8
li16 $16,9
li16 $16,12
li16 $16,15
li16 $16,16
li16 $16,17
li16 $16,24
li16 $16,31
li16 $16,32
li16 $16,33
li16 $16,63
li16 $16,64
li16 $16,65
li16 $16,126
li16 $17,-1
li16 $17,0
li16 $17,1
li16 $17,2
li16 $17,3
li16 $17,4
li16 $17,5
li16 $17,6
li16 $17,7
li16 $17,8
li16 $17,9
li16 $17,12
li16 $17,15
li16 $17,16
li16 $17,17
li16 $17,24
li16 $17,31
li16 $17,32
li16 $17,33
li16 $17,63
li16 $17,64
li16 $17,65
li16 $17,126
li16 $s0,-1
li16 $s0,0
li16 $s0,1
li16 $s0,2
li16 $s0,3
li16 $s0,4
li16 $s0,5
li16 $s0,6
li16 $s0,7
li16 $s0,8
li16 $s0,9
li16 $s0,12
li16 $s0,15
li16 $s0,16
li16 $s0,17
li16 $s0,24
li16 $s0,31
li16 $s0,32
li16 $s0,33
li16 $s0,63
li16 $s0,64
li16 $s0,65
li16 $s0,126
li16 $s1,-1
li16 $s1,0
li16 $s1,1
li16 $s1,2
li16 $s1,3
li16 $s1,4
li16 $s1,5
li16 $s1,6
li16 $s1,7
li16 $s1,8
li16 $s1,9
li16 $s1,12
li16 $s1,15
li16 $s1,16
li16 $s1,17
li16 $s1,24
li16 $s1,31
li16 $s1,32
li16 $s1,33
li16 $s1,63
li16 $s1,64
li16 $s1,65
li16 $s1,126
li16 $v0,-1
li16 $v0,0
li16 $v0,1
li16 $v0,2
li16 $v0,3
li16 $v0,4
li16 $v0,5
li16 $v0,6
li16 $v0,7
li16 $v0,8
li16 $v0,9
li16 $v0,12
li16 $v0,15
li16 $v0,16
li16 $v0,17
li16 $v0,24
li16 $v0,31
li16 $v0,32
li16 $v0,33
li16 $v0,63
li16 $v0,64
li16 $v0,65
li16 $v0,126
li16 $a0,-1
li16 $a0,0
li16 $a0,1
li16 $a0,2
li16 $a0,3
li16 $a0,4
li16 $a0,5
li16 $a0,6
li16 $a0,7
li16 $a0,8
li16 $a0,9
li16 $a0,12
li16 $a0,15
li16 $a0,16
li16 $a0,17
li16 $a0,24
li16 $a0,31
li16 $a0,32
li16 $a0,33
li16 $a0,63
li16 $a0,64
li16 $a0,65
li16 $a0,126
addiusp -128
addiusp -64
addiusp -32
addiusp -16
addius5 $4,-8
addius5 $17,-8
addius5 $2,-8
addius5 $8,-8
addius5 $29,-8
addius5 $0,-8
addius5 $4,-5
addius5 $17,-5
addius5 $2,-5
addius5 $8,-5
addius5 $29,-5
addius5 $0,-5
addius5 $4,-4
addius5 $17,-4
addius5 $2,-4
addius5 $8,-4
addius5 $29,-4
addius5 $0,-4
addius5 $4,-3
addius5 $17,-3
addius5 $2,-3
addius5 $8,-3
addius5 $29,-3
addius5 $0,-3
addius5 $4,-2
addius5 $17,-2
addius5 $2,-2
addius5 $8,-2
addius5 $29,-2
addius5 $0,-2
addius5 $4,-1
addiur2 $4,$5,-1
addiur2 $4,$4,-1
addius5 $17,-1
addiur2 $17,$5,-1
addiur2 $4,$17,-1
addius5 $2,-1
addiur2 $2,$5,-1
addiur2 $4,$2,-1
addius5 $8,-1
addius5 $29,-1
addius5 $0,-1
break16 0
sdbbp16 0
jraddiusp 0
addiur1sp $4,0
addius5 $4,0
addiur1sp $17,0
addius5 $17,0
addiur1sp $2,0
addius5 $2,0
addius5 $8,0
addius5 $29,0
addius5 $0,0
break16 1
sdbbp16 1
addius5 $4,1
addiur2 $4,$5,1
addiur2 $4,$4,1
andi16 $4,$5,1
sll16 $4,$5,1
srl16 $4,$5,1
andi16 $4,$4,1
sll16 $4,$4,1
srl16 $4,$4,1
addius5 $17,1
addiur2 $17,$5,1
addiur2 $4,$17,1
andi16 $17,$5,1
sll16 $17,$5,1
srl16 $17,$5,1
andi16 $4,$17,1
sll16 $4,$17,1
srl16 $4,$17,1
addius5 $2,1
addiur2 $2,$5,1
addiur2 $4,$2,1
andi16 $2,$5,1
sll16 $2,$5,1
srl16 $2,$5,1
andi16 $4,$2,1
sll16 $4,$2,1
srl16 $4,$2,1
addius5 $8,1
addius5 $29,1
addius5 $0,1
break16 2
sdbbp16 2
addius5 $4,2
andi16 $4,$5,2
sll16 $4,$5,2
srl16 $4,$5,2
andi16 $4,$4,2
sll16 $4,$4,2
srl16 $4,$4,2
addius5 $17,2
andi16 $17,$5,2
sll16 $17,$5,2
srl16 $17,$5,2
andi16 $4,$17,2
sll16 $4,$17,2
srl16 $4,$17,2
addius5 $2,2
andi16 $2,$5,2
sll16 $2,$5,2
srl16 $2,$5,2
andi16 $4,$2,2
sll16 $4,$2,2
srl16 $4,$2,2
addius5 $8,2
addius5 $29,2
addius5 $0,2
break16 3
sdbbp16 3
addius5 $4,3
andi16 $4,$5,3
sll16 $4,$5,3
srl16 $4,$5,3
andi16 $4,$4,3
sll16 $4,$4,3
srl16 $4,$4,3
addius5 $17,3
andi16 $17,$5,3
sll16 $17,$5,3
srl16 $17,$5,3
andi16 $4,$17,3
sll16 $4,$17,3
srl16 $4,$17,3
addius5 $2,3
andi16 $2,$5,3
sll16 $2,$5,3
srl16 $2,$5,3
andi16 $4,$2,3
sll16 $4,$2,3
srl16 $4,$2,3
addius5 $8,3
addius5 $29,3
addius5 $0,3
break16 4
sdbbp16 4
jraddiusp 4
addiur1sp $4,4
addius5 $4,4
addiur2 $4,$5,4
addiur2 $4,$4,4
andi16 $4,$5,4
sll16 $4,$5,4
srl16 $4,$5,4
andi16 $4,$4,4
sll16 $4,$4,4
srl16 $4,$4,4
addiur1sp $17,4
addius5 $17,4
addiur2 $17,$5,4
addiur2 $4,$17,4
andi16 $17,$5,4
sll16 $17,$5,4
srl16 $17,$5,4
andi16 $4,$17,4
sll16 $4,$17,4
srl16 $4,$17,4
addiur1sp $2,4
addius5 $2,4
addiur2 $2,$5,4
addiur2 $4,$2,4
andi16 $2,$5,4
sll16 $2,$5,4
srl16 $2,$5,4
andi16 $4,$2,4
sll16 $4,$2,4
srl16 $4,$2,4
addius5 $8,4
addius5 $29,4
addius5 $0,4
break16 5
sdbbp16 5
addius5 $4,5
sll16 $4,$5,5
srl16 $4,$5,5
sll16 $4,$4,5
srl16 $4,$4,5
addius5 $17,5
sll16 $17,$5,5
srl16 $17,$5,5
sll16 $4,$17,5
srl16 $4,$17,5
addius5 $2,5
sll16 $2,$5,5
srl16 $2,$5,5
sll16 $4,$2,5
srl16 $4,$2,5
addius5 $8,5
addius5 $29,5
addius5 $0,5
break16 6
sdbbp16 6
addius5 $4,6
sll16 $4,$5,6
srl16 $4,$5,6
sll16 $4,$4,6
srl16 $4,$4,6
addius5 $17,6
sll16 $17,$5,6
srl16 $17,$5,6
sll16 $4,$17,6
srl16 $4,$17,6
addius5 $2,6
sll16 $2,$5,6
srl16 $2,$5,6
sll16 $4,$2,6
srl16 $4,$2,6
addius5 $8,6
addius5 $29,6
addius5 $0,6
break16 7
sdbbp16 7
addius5 $4,7
andi16 $4,$5,7
sll16 $4,$5,7
srl16 $4,$5,7
andi16 $4,$4,7
sll16 $4,$4,7
srl16 $4,$4,7
addius5 $17,7
andi16 $17,$5,7
sll16 $17,$5,7
srl16 $17,$5,7
andi16 $4,$17,7
sll16 $4,$17,7
srl16 $4,$17,7
addius5 $2,7
andi16 $2,$5,7
sll16 $2,$5,7
srl16 $2,$5,7
andi16 $4,$2,7
sll16 $4,$2,7
srl16 $4,$2,7
addius5 $8,7
addius5 $29,7
addius5 $0,7
addiusp 8
break16 8
sdbbp16 8
jraddiusp 8
addiur1sp $4,8
addiur2 $4,$5,8
addiur2 $4,$4,8
andi16 $4,$5,8
sll16 $4,$5,8
srl16 $4,$5,8
andi16 $4,$4,8
sll16 $4,$4,8
srl16 $4,$4,8
addiur1sp $17,8
addiur2 $17,$5,8
addiur2 $4,$17,8
andi16 $17,$5,8
sll16 $17,$5,8
srl16 $17,$5,8
andi16 $4,$17,8
sll16 $4,$17,8
srl16 $4,$17,8
addiur1sp $2,8
addiur2 $2,$5,8
addiur2 $4,$2,8
andi16 $2,$5,8
sll16 $2,$5,8
srl16 $2,$5,8
andi16 $4,$2,8
sll16 $4,$2,8
srl16 $4,$2,8
break16 9
sdbbp16 9
addiusp 12
break16 12
sdbbp16 12
jraddiusp 12
addiur1sp $4,12
addiur2 $4,$5,12
addiur2 $4,$4,12
addiur1sp $17,12
addiur2 $17,$5,12
addiur2 $4,$17,12
addiur1sp $2,12
addiur2 $2,$5,12
addiur2 $4,$2,12
break16 15
sdbbp16 15
andi16 $4,$5,15
andi16 $4,$4,15
andi16 $17,$5,15
andi16 $4,$17,15
andi16 $2,$5,15
andi16 $4,$2,15
addiusp 16
jraddiusp 16
addiur1sp $4,16
addiur2 $4,$5,16
addiur2 $4,$4,16
andi16 $4,$5,16
andi16 $4,$4,16
addiur1sp $17,16
addiur2 $17,$5,16
addiur2 $4,$17,16
andi16 $17,$5,16
andi16 $4,$17,16
addiur1sp $2,16
addiur2 $2,$5,16
addiur2 $4,$2,16
andi16 $2,$5,16
andi16 $4,$2,16
addiusp 24
jraddiusp 24
addiur1sp $4,24
addiur2 $4,$5,24
addiur2 $4,$4,24
addiur1sp $17,24
addiur2 $17,$5,24
addiur2 $4,$17,24
addiur1sp $2,24
addiur2 $2,$5,24
addiur2 $4,$2,24
andi16 $4,$5,31
andi16 $4,$4,31
andi16 $17,$5,31
andi16 $4,$17,31
andi16 $2,$5,31
andi16 $4,$2,31
addiusp 32
jraddiusp 32
addiur1sp $4,32
andi16 $4,$5,32
andi16 $4,$4,32
addiur1sp $17,32
andi16 $17,$5,32
andi16 $4,$17,32
addiur1sp $2,32
andi16 $2,$5,32
andi16 $4,$2,32
andi16 $4,$5,63
andi16 $4,$4,63
andi16 $17,$5,63
andi16 $4,$17,63
andi16 $2,$5,63
andi16 $4,$2,63
addiusp 64
jraddiusp 64
addiur1sp $4,64
andi16 $4,$5,64
andi16 $4,$4,64
addiur1sp $17,64
andi16 $17,$5,64
andi16 $4,$17,64
addiur1sp $2,64
andi16 $2,$5,64
andi16 $4,$2,64
addiusp 128
addiur1sp $4,128
andi16 $4,$5,128
andi16 $4,$4,128
addiur1sp $17,128
andi16 $17,$5,128
andi16 $4,$17,128
addiur1sp $2,128
andi16 $2,$5,128
andi16 $4,$2,128
andi16 $4,$5,255
andi16 $4,$4,255
andi16 $17,$5,255
andi16 $4,$17,255
andi16 $2,$5,255
andi16 $4,$2,255
addiusp 256
addiusp 512
addiusp 1024
andi16 $4,$5,32768
andi16 $4,$4,32768
andi16 $17,$5,32768
andi16 $4,$17,32768
andi16 $2,$5,32768
andi16 $4,$2,32768
andi16 $4,$5,65535
andi16 $4,$4,65535
andi16 $17,$5,65535
andi16 $4,$17,65535
andi16 $2,$5,65535
andi16 $4,$2,65535
move $0,$4
move $4,$0
move $0,$29
move $29,$0
move $0,$0
move $0,$17
move $17,$0
move $0,$31
move $31,$0
move $at,$4
move $4,$at
move $at,$29
move $29,$at
move $at,$0
move $0,$at
move $at,$17
move $17,$at
move $at,$31
move $31,$at
move $2,$4
move $4,$2
move $2,$29
move $29,$2
move $2,$0
move $0,$2
move $2,$17
move $17,$2
move $2,$31
move $31,$2
move $3,$4
move $4,$3
move $3,$29
move $29,$3
move $3,$0
move $0,$3
move $3,$17
move $17,$3
move $3,$31
move $31,$3
move $4,$4
move $4,$29
move $29,$4
move $4,$17
move $17,$4
move $4,$31
move $31,$4
move $5,$4
move $4,$5
move $5,$29
move $29,$5
move $5,$0
move $0,$5
move $5,$17
move $17,$5
move $5,$31
move $31,$5
move $6,$4
move $4,$6
move $6,$29
move $29,$6
move $6,$0
move $0,$6
move $6,$17
move $17,$6
move $6,$31
move $31,$6
move $7,$4
move $4,$7
move $7,$29
move $29,$7
move $7,$0
move $0,$7
move $7,$17
move $17,$7
move $7,$31
move $31,$7
move $8,$4
move $4,$8
move $8,$29
move $29,$8
move $8,$0
move $0,$8
move $8,$17
move $17,$8
move $8,$31
move $31,$8
move $16,$4
move $4,$16
move $16,$29
move $29,$16
move $16,$0
move $0,$16
move $16,$17
move $17,$16
move $16,$31
move $31,$16
move $17,$29
move $29,$17
move $17,$17
move $17,$31
move $31,$17
move $18,$4
move $4,$18
move $18,$29
move $29,$18
move $18,$0
move $0,$18
move $18,$17
move $17,$18
move $18,$31
move $31,$18
move $25,$4
move $4,$25
move $25,$29
move $29,$25
move $25,$0
move $0,$25
move $25,$17
move $17,$25
move $25,$31
move $31,$25
move $28,$4
move $4,$28
move $28,$29
move $29,$28
move $28,$0
move $0,$28
move $28,$17
move $17,$28
move $28,$31
move $31,$28
move $29,$29
move $29,$31
move $31,$29
move $30,$4
move $4,$30
move $30,$29
move $29,$30
move $30,$0
move $0,$30
move $30,$17
move $17,$30
move $30,$31
move $31,$30
move $31,$31
move $zero,$4
move $4,$zero
move $zero,$29
move $29,$zero
move $zero,$0
move $0,$zero
move $zero,$17
move $17,$zero
move $zero,$31
move $31,$zero
move $sp,$4
move $4,$sp
move $sp,$29
move $29,$sp
move $sp,$0
move $0,$sp
move $sp,$17
move $17,$sp
move $sp,$31
move $31,$sp
move $gp,$4
move $4,$gp
move $gp,$29
move $29,$gp
move $gp,$0
move $0,$gp
move $gp,$17
move $17,$gp
move $gp,$31
move $31,$gp
move $ra,$4
move $4,$ra
move $ra,$29
move $29,$ra
move $ra,$0
move $0,$ra
move $ra,$17
move $17,$ra
move $ra,$31
move $31,$ra
move $s0,$4
move $4,$s0
move $s0,$29
move $29,$s0
move $s0,$0
move $0,$s0
move $s0,$17
move $17,$s0
move $s0,$31
move $31,$s0
move $s1,$4
move $4,$s1
move $s1,$29
move $29,$s1
move $s1,$0
move $0,$s1
move $s1,$17
move $17,$s1
move $s1,$31
move $31,$s1
move $v0,$4
move $4,$v0
move $v0,$29
move $29,$v0
move $v0,$0
move $0,$v0
move $v0,$17
move $17,$v0
move $v0,$31
move $31,$v0
move $a0,$4
move $4,$a0
move $a0,$29
move $29,$a0
move $a0,$0
move $0,$a0
move $a0,$17
move $17,$a0
move $a0,$31
move $31,$a0
beqz16 $2,8
bnez16 $2,8
beqz16 $3,8
bnez16 $3,8
beqz16 $4,8
bnez16 $4,8
beqz16 $5,8
bnez16 $5,8
beqz16 $6,8
bnez16 $6,8
beqz16 $7,8
bnez16 $7,8
beqz16 $16,8
bnez16 $16,8
beqz16 $17,8
bnez16 $17,8
beqz16 $s0,8
bnez16 $s0,8
beqz16 $s1,8
bnez16 $s1,8
beqz16 $v0,8
bnez16 $v0,8
beqz16 $a0,8
bnez16 $a0,8
jalx foo
beqz $4,foo
beqz $17,foo
bnez $4,foo
bnez $17,foo
bgez $4,foo
bgez $17,foo
bltz $4,foo
bltz $17,foo
bgtz $4,foo
bgtz $17,foo
blez $4,foo
blez $17,foo
bltzal $4,foo
bltzal $17,foo
bgezal $4,foo
bgezal $17,foo
beq $4,$5,foo
beq $4,$0,foo
beq $0,$4,foo
beq $17,$17,foo
bne $4,$5,foo
bne $4,$0,foo
bne $0,$4,foo
bne $17,$17,foo
b bar
bal bar
jal bar
jalx bar
bc1t bar
bc1f bar
beqz $4,bar
beqz $17,bar
bnez $4,bar
bnez $17,bar
bgez $4,bar
bgez $17,bar
bltz $4,bar
bltz $17,bar
bgtz $4,bar
bgtz $17,bar
blez $4,bar
blez $17,bar
bltzal $4,bar
bltzal $17,bar
bgezal $4,bar
bgezal $17,bar
beq $4,$5,bar
beq $4,$0,bar
beq $0,$4,bar
beq $17,$17,bar
bne $4,$5,bar
bne $4,$0,bar
bne $0,$4,bar
bne $17,$17,bar
b foo+2
bal foo+2
jal foo+2
jalx foo+2
bc1t foo+2
bc1f foo+2
beqz $4,foo+2
beqz $17,foo+2
bnez $4,foo+2
bnez $17,foo+2
bgez $4,foo+2
bgez $17,foo+2
bltz $4,foo+2
bltz $17,foo+2
bgtz $4,foo+2
bgtz $17,foo+2
blez $4,foo+2
blez $17,foo+2
bltzal $4,foo+2
bltzal $17,foo+2
bgezal $4,foo+2
bgezal $17,foo+2
beq $4,$5,foo+2
beq $4,$0,foo+2
beq $0,$4,foo+2
beq $17,$17,foo+2
bne $4,$5,foo+2
bne $4,$0,foo+2
bne $0,$4,foo+2
bne $17,$17,foo+2
b foo-2
bal foo-2
jal foo-2
jalx foo-2
bc1t foo-2
bc1f foo-2
beqz $4,foo-2
beqz $17,foo-2
bnez $4,foo-2
bnez $17,foo-2
bgez $4,foo-2
bgez $17,foo-2
bltz $4,foo-2
bltz $17,foo-2
bgtz $4,foo-2
bgtz $17,foo-2
blez $4,foo-2
blez $17,foo-2
bltzal $4,foo-2
bltzal $17,foo-2
bgezal $4,foo-2
bgezal $17,foo-2
beq $4,$5,foo-2
beq $4,$0,foo-2
beq $0,$4,foo-2
beq $17,$17,foo-2
bne $4,$5,foo-2
bne $4,$0,foo-2
bne $0,$4,foo-2
bne $17,$17,foo-2
b bar-4
bal bar-4
jal bar-4
jalx bar-4
bc1t bar-4
bc1f bar-4
beqz $4,bar-4
beqz $17,bar-4
bnez $4,bar-4
bnez $17,bar-4
bgez $4,bar-4
bgez $17,bar-4
bltz $4,bar-4
bltz $17,bar-4
bgtz $4,bar-4
bgtz $17,bar-4
blez $4,bar-4
blez $17,bar-4
bltzal $4,bar-4
bltzal $17,bar-4
bgezal $4,bar-4
bgezal $17,bar-4
beq $4,$5,bar-4
beq $4,$0,bar-4
beq $0,$4,bar-4
beq $17,$17,bar-4
bne $4,$5,bar-4
bne $4,$0,bar-4
bne $0,$4,bar-4
bne $17,$17,bar-4
b16 0
b 0
bal 0
j 0
jal 0
jals 0
jalx 0
bc1t 0
bc1f 0
beqz16 $4,0
beqz16 $17,0
bnez16 $4,0
bnez16 $17,0
beqz $4,0
beqz $17,0
bnez $4,0
bnez $17,0
bgez $4,0
bgez $17,0
bltz $4,0
bltz $17,0
bgtz $4,0
bgtz $17,0
blez $4,0
blez $17,0
bltzal $4,0
bltzal $17,0
bgezal $4,0
bgezal $17,0
beq $4,$5,0
beq $4,$0,0
beq $0,$4,0
beq $17,$17,0
bne $4,$5,0
bne $4,$0,0
bne $0,$4,0
bne $17,$17,0
b16 2
b 2
bal 2
j 2
jal 2
jals 2
jalx 2
bc1t 2
bc1f 2
beqz16 $4,2
beqz16 $17,2
bnez16 $4,2
bnez16 $17,2
beqz $4,2
beqz $17,2
bnez $4,2
bnez $17,2
bgez $4,2
bgez $17,2
bltz $4,2
bltz $17,2
bgtz $4,2
bgtz $17,2
blez $4,2
blez $17,2
bltzal $4,2
bltzal $17,2
bgezal $4,2
bgezal $17,2
beq $4,$5,2
beq $4,$0,2
beq $0,$4,2
beq $17,$17,2
bne $4,$5,2
bne $4,$0,2
bne $0,$4,2
bne $17,$17,2
b16 -2
b -2
bal -2
j -2
jal -2
jals -2
jalx -2
bc1t -2
bc1f -2
beqz16 $4,-2
beqz16 $17,-2
bnez16 $4,-2
bnez16 $17,-2
beqz $4,-2
beqz $17,-2
bnez $4,-2
bnez $17,-2
bgez $4,-2
bgez $17,-2
bltz $4,-2
bltz $17,-2
bgtz $4,-2
bgtz $17,-2
blez $4,-2
blez $17,-2
bltzal $4,-2
bltzal $17,-2
bgezal $4,-2
bgezal $17,-2
beq $4,$5,-2
beq $4,$0,-2
beq $0,$4,-2
beq $17,$17,-2
bne $4,$5,-2
bne $4,$0,-2
bne $0,$4,-2
bne $17,$17,-2
b16 4
b 4
bal 4
j 4
jal 4
jals 4
jalx 4
bc1t 4
bc1f 4
beqz16 $4,4
beqz16 $17,4
bnez16 $4,4
bnez16 $17,4
beqz $4,4
beqz $17,4
bnez $4,4
bnez $17,4
bgez $4,4
bgez $17,4
bltz $4,4
bltz $17,4
bgtz $4,4
bgtz $17,4
blez $4,4
blez $17,4
bltzal $4,4
bltzal $17,4
bgezal $4,4
bgezal $17,4
beq $4,$5,4
beq $4,$0,4
beq $0,$4,4
beq $17,$17,4
bne $4,$5,4
bne $4,$0,4
bne $0,$4,4
bne $17,$17,4
b16 126
b 126
bal 126
j 126
jal 126
jals 126
jalx 126
bc1t 126
bc1f 126
beqz16 $4,126
beqz16 $17,126
bnez16 $4,126
bnez16 $17,126
beqz $4,126
beqz $17,126
bnez $4,126
bnez $17,126
bgez $4,126
bgez $17,126
bltz $4,126
bltz $17,126
bgtz $4,126
bgtz $17,126
blez $4,126
blez $17,126
bltzal $4,126
bltzal $17,126
bgezal $4,126
bgezal $17,126
beq $4,$5,126
beq $4,$0,126
beq $0,$4,126
beq $17,$17,126
bne $4,$5,126
bne $4,$0,126
bne $0,$4,126
bne $17,$17,126
b16 128
b 128
bal 128
j 128
jal 128
jals 128
jalx 128
bc1t 128
bc1f 128
beqz $4,128
beqz $17,128
bnez $4,128
bnez $17,128
bgez $4,128
bgez $17,128
bltz $4,128
bltz $17,128
bgtz $4,128
bgtz $17,128
blez $4,128
blez $17,128
bltzal $4,128
bltzal $17,128
bgezal $4,128
bgezal $17,128
beq $4,$5,128
beq $4,$0,128
beq $0,$4,128
beq $17,$17,128
bne $4,$5,128
bne $4,$0,128
bne $0,$4,128
bne $17,$17,128
b16 -128
b -128
bal -128
j -128
jal -128
jals -128
jalx -128
bc1t -128
bc1f -128
beqz16 $4,-128
beqz16 $17,-128
bnez16 $4,-128
bnez16 $17,-128
beqz $4,-128
beqz $17,-128
bnez $4,-128
bnez $17,-128
bgez $4,-128
bgez $17,-128
bltz $4,-128
bltz $17,-128
bgtz $4,-128
bgtz $17,-128
blez $4,-128
blez $17,-128
bltzal $4,-128
bltzal $17,-128
bgezal $4,-128
bgezal $17,-128
beq $4,$5,-128
beq $4,$0,-128
beq $0,$4,-128
beq $17,$17,-128
bne $4,$5,-128
bne $4,$0,-128
bne $0,$4,-128
bne $17,$17,-128
b16 -130
b -130
bal -130
j -130
jal -130
jals -130
jalx -130
bc1t -130
bc1f -130
beqz $4,-130
beqz $17,-130
bnez $4,-130
bnez $17,-130
bgez $4,-130
bgez $17,-130
bltz $4,-130
bltz $17,-130
bgtz $4,-130
bgtz $17,-130
blez $4,-130
blez $17,-130
bltzal $4,-130
bltzal $17,-130
bgezal $4,-130
bgezal $17,-130
beq $4,$5,-130
beq $4,$0,-130
beq $0,$4,-130
beq $17,$17,-130
bne $4,$5,-130
bne $4,$0,-130
bne $0,$4,-130
bne $17,$17,-130
b16 1022
b 1022
bal 1022
j 1022
jal 1022
jals 1022
jalx 1022
bc1t 1022
bc1f 1022
beqz $4,1022
beqz $17,1022
bnez $4,1022
bnez $17,1022
bgez $4,1022
bgez $17,1022
bltz $4,1022
bltz $17,1022
bgtz $4,1022
bgtz $17,1022
blez $4,1022
blez $17,1022
bltzal $4,1022
bltzal $17,1022
bgezal $4,1022
bgezal $17,1022
beq $4,$5,1022
beq $4,$0,1022
beq $0,$4,1022
beq $17,$17,1022
bne $4,$5,1022
bne $4,$0,1022
bne $0,$4,1022
bne $17,$17,1022
b16 1024
b 1024
bal 1024
j 1024
jal 1024
jals 1024
jalx 1024
bc1t 1024
bc1f 1024
beqz $4,1024
beqz $17,1024
bnez $4,1024
bnez $17,1024
bgez $4,1024
bgez $17,1024
bltz $4,1024
bltz $17,1024
bgtz $4,1024
bgtz $17,1024
blez $4,1024
blez $17,1024
bltzal $4,1024
bltzal $17,1024
bgezal $4,1024
bgezal $17,1024
beq $4,$5,1024
beq $4,$0,1024
beq $0,$4,1024
beq $17,$17,1024
bne $4,$5,1024
bne $4,$0,1024
bne $0,$4,1024
bne $17,$17,1024
b16 -1024
b -1024
bal -1024
j -1024
jal -1024
jals -1024
jalx -1024
bc1t -1024
bc1f -1024
beqz $4,-1024
beqz $17,-1024
bnez $4,-1024
bnez $17,-1024
bgez $4,-1024
bgez $17,-1024
bltz $4,-1024
bltz $17,-1024
bgtz $4,-1024
bgtz $17,-1024
blez $4,-1024
blez $17,-1024
bltzal $4,-1024
bltzal $17,-1024
bgezal $4,-1024
bgezal $17,-1024
beq $4,$5,-1024
beq $4,$0,-1024
beq $0,$4,-1024
beq $17,$17,-1024
bne $4,$5,-1024
bne $4,$0,-1024
bne $0,$4,-1024
bne $17,$17,-1024
b16 -1026
b -1026
bal -1026
j -1026
jal -1026
jals -1026
jalx -1026
bc1t -1026
bc1f -1026
beqz $4,-1026
beqz $17,-1026
bnez $4,-1026
bnez $17,-1026
bgez $4,-1026
bgez $17,-1026
bltz $4,-1026
bltz $17,-1026
bgtz $4,-1026
bgtz $17,-1026
blez $4,-1026
blez $17,-1026
bltzal $4,-1026
bltzal $17,-1026
bgezal $4,-1026
bgezal $17,-1026
beq $4,$5,-1026
beq $4,$0,-1026
beq $0,$4,-1026
beq $17,$17,-1026
bne $4,$5,-1026
bne $4,$0,-1026
bne $0,$4,-1026
bne $17,$17,-1026
b16 0x10000
j 0x10000
jal 0x10000
jals 0x10000
jalx 0x10000
b16 1
b 1
j 1
jal 1
jals 1
jalx 1
b16 3
b 3
j 3
jal 3
jals 3
jalx 3
b16 .
b .
bal .
j .
jal .
jals .
jalx .
bc1t .
bc1f .
beqz $4,.
beqz $17,.
bnez $4,.
bnez $17,.
bgez $4,.
bgez $17,.
bltz $4,.
bltz $17,.
bgtz $4,.
bgtz $17,.
blez $4,.
blez $17,.
bltzal $4,.
bltzal $17,.
bgezal $4,.
bgezal $17,.
beq $4,$5,.
beq $4,$0,.
beq $0,$4,.
beq $17,$17,.
bne $4,$5,.
bne $4,$0,.
bne $0,$4,.
bne $17,$17,.
b16 .+2
b .+2
bal .+2
j .+2
jal .+2
jals .+2
jalx .+2
bc1t .+2
bc1f .+2
beqz $4,.+2
beqz $17,.+2
bnez $4,.+2
bnez $17,.+2
bgez $4,.+2
bgez $17,.+2
bltz $4,.+2
bltz $17,.+2
bgtz $4,.+2
bgtz $17,.+2
blez $4,.+2
blez $17,.+2
bltzal $4,.+2
bltzal $17,.+2
bgezal $4,.+2
bgezal $17,.+2
beq $4,$5,.+2
beq $4,$0,.+2
beq $0,$4,.+2
beq $17,$17,.+2
bne $4,$5,.+2
bne $4,$0,.+2
bne $0,$4,.+2
bne $17,$17,.+2
b16 .-2
b .-2
bal .-2
j .-2
jal .-2
jals .-2
jalx .-2
bc1t .-2
bc1f .-2
beqz $4,.-2
beqz $17,.-2
bnez $4,.-2
bnez $17,.-2
bgez $4,.-2
bgez $17,.-2
bltz $4,.-2
bltz $17,.-2
bgtz $4,.-2
bgtz $17,.-2
blez $4,.-2
blez $17,.-2
bltzal $4,.-2
bltzal $17,.-2
bgezal $4,.-2
bgezal $17,.-2
beq $4,$5,.-2
beq $4,$0,.-2
beq $0,$4,.-2
beq $17,$17,.-2
bne $4,$5,.-2
bne $4,$0,.-2
bne $0,$4,.-2
bne $17,$17,.-2
b16 .+4
b .+4
bal .+4
j .+4
jal .+4
jals .+4
jalx .+4
bc1t .+4
bc1f .+4
beqz $4,.+4
beqz $17,.+4
bnez $4,.+4
bnez $17,.+4
bgez $4,.+4
bgez $17,.+4
bltz $4,.+4
bltz $17,.+4
bgtz $4,.+4
bgtz $17,.+4
blez $4,.+4
blez $17,.+4
bltzal $4,.+4
bltzal $17,.+4
bgezal $4,.+4
bgezal $17,.+4
beq $4,$5,.+4
beq $4,$0,.+4
beq $0,$4,.+4
beq $17,$17,.+4
bne $4,$5,.+4
bne $4,$0,.+4
bne $0,$4,.+4
bne $17,$17,.+4
b16 .+128
b .+128
bal .+128
j .+128
jal .+128
jals .+128
jalx .+128
bc1t .+128
bc1f .+128
beqz $4,.+128
beqz $17,.+128
bnez $4,.+128
bnez $17,.+128
bgez $4,.+128
bgez $17,.+128
bltz $4,.+128
bltz $17,.+128
bgtz $4,.+128
bgtz $17,.+128
blez $4,.+128
blez $17,.+128
bltzal $4,.+128
bltzal $17,.+128
bgezal $4,.+128
bgezal $17,.+128
beq $4,$5,.+128
beq $4,$0,.+128
beq $0,$4,.+128
beq $17,$17,.+128
bne $4,$5,.+128
bne $4,$0,.+128
bne $0,$4,.+128
bne $17,$17,.+128
b16 .-128
b .-128
bal .-128
j .-128
jal .-128
jals .-128
jalx .-128
bc1t .-128
bc1f .-128
beqz $4,.-128
beqz $17,.-128
bnez $4,.-128
bnez $17,.-128
bgez $4,.-128
bgez $17,.-128
bltz $4,.-128
bltz $17,.-128
bgtz $4,.-128
bgtz $17,.-128
blez $4,.-128
blez $17,.-128
bltzal $4,.-128
bltzal $17,.-128
bgezal $4,.-128
bgezal $17,.-128
beq $4,$5,.-128
beq $4,$0,.-128
beq $0,$4,.-128
beq $17,$17,.-128
bne $4,$5,.-128
bne $4,$0,.-128
bne $0,$4,.-128
bne $17,$17,.-128
b16 .+1024
b .+1024
bal .+1024
j .+1024
jal .+1024
jals .+1024
jalx .+1024
bc1t .+1024
bc1f .+1024
beqz $4,.+1024
beqz $17,.+1024
bnez $4,.+1024
bnez $17,.+1024
bgez $4,.+1024
bgez $17,.+1024
bltz $4,.+1024
bltz $17,.+1024
bgtz $4,.+1024
bgtz $17,.+1024
blez $4,.+1024
blez $17,.+1024
bltzal $4,.+1024
bltzal $17,.+1024
bgezal $4,.+1024
bgezal $17,.+1024
beq $4,$5,.+1024
beq $4,$0,.+1024
beq $0,$4,.+1024
beq $17,$17,.+1024
bne $4,$5,.+1024
bne $4,$0,.+1024
bne $0,$4,.+1024
bne $17,$17,.+1024
b .-1024
bal .-1024
j .-1024
jal .-1024
jals .-1024
jalx .-1024
bc1t .-1024
bc1f .-1024
beqz $4,.-1024
beqz $17,.-1024
bnez $4,.-1024
bnez $17,.-1024
bgez $4,.-1024
bgez $17,.-1024
bltz $4,.-1024
bltz $17,.-1024
bgtz $4,.-1024
bgtz $17,.-1024
blez $4,.-1024
blez $17,.-1024
bltzal $4,.-1024
bltzal $17,.-1024
bgezal $4,.-1024
bgezal $17,.-1024
beq $4,$5,.-1024
beq $4,$0,.-1024
beq $0,$4,.-1024
beq $17,$17,.-1024
bne $4,$5,.-1024
bne $4,$0,.-1024
bne $0,$4,.-1024
bne $17,$17,.-1024
bgt $0,$5,foo
bgt $4,$5,bar
bgt $4,5,bar
bgt $0,$5,bar
bge $4,5,foo
bge $0,$5,foo
bge $4,$5,bar
bge $4,5,bar
bge $0,$5,bar
blt $4,5,foo
blt $0,$5,foo
blt $4,$5,bar
blt $4,5,bar
blt $0,$5,bar
ble $0,$5,foo
ble $4,$5,bar
ble $4,5,bar
ble $0,$5,bar
bgtu $4,5,foo
bgtu $0,$5,foo
bgtu $4,$5,bar
bgtu $4,5,bar
bgtu $0,$5,bar
bgeu $4,$5,foo
bgeu $0,$5,foo
bgeu $4,$5,bar
bgeu $4,5,bar
bgeu $0,$5,bar
bltu $4,$5,foo
bltu $0,$5,foo
bltu $4,$5,bar
bltu $4,5,bar
bltu $0,$5,bar
bleu $4,$5,foo
bleu $4,5,foo
bleu $0,$5,foo
bleu $4,$5,bar
bleu $4,5,bar
bleu $0,$5,bar
jalr $5,$4
jalr $4,$5
jalrs $5,$4
break 1
sdbbp 1
li $4,5
li $4,0x12345678
li $4,-1
li $4,0x8000
li $4,0x10000
la $4,foo
la $4,foo+4
la $4,bar
lw $4,foo
sw $4,foo
lw $4,foo+8($5)
lw $4,0x12345($5)
sw $4,0x12345($5)
lui $4,%hi(foo)
addiu $4,$4,%lo(foo)
ori $4,$4,%lo(foo)
ulw $4,0($5)
usw $4,0($5)
abs $4,$5
not $4,$5
div $4,$5
div $4,$5,$6
mul $4,$5,$6
rem $4,$5,$6
lwp $4,0($5)
lwp $4,8($5)
lwp $4,2047($5)
lwp $4,-2048($5)
lwp $4,8
lwp $4,($5)
lwp $3,0($5)
lwp $3,0($4)
lwp $3,8($5)
lwp $3,8($4)
lwp $3,2047($5)
lwp $3,2047($4)
lwp $3,-2048($5)
lwp $3,-2048($4)
lwp $3,8
lwp $3,($5)
lwp $0,0($5)
lwp $0,0($4)
lwp $0,8($5)
lwp $0,8($4)
lwp $0,2047($5)
lwp $0,2047($4)
lwp $0,-2048($5)
lwp $0,-2048($4)
lwp $0,($5)
lwp $30,0($5)
lwp $30,0($4)
lwp $30,8($5)
lwp $30,8($4)
lwp $30,2047($5)
lwp $30,2047($4)
lwp $30,-2048($5)
lwp $30,-2048($4)
lwp $30,8
lwp $30,($5)
lwp $5,0($4)
lwp $5,8($4)
lwp $5,2047($4)
lwp $5,-2048($4)
lwp $5,8
swp $4,0($5)
swp $4,0($4)
swp $4,8($5)
swp $4,8($4)
swp $4,2047($5)
swp $4,2047($4)
swp $4,-2048($5)
swp $4,-2048($4)
swp $4,8
swp $4,($5)
swp $3,0($5)
swp $3,0($4)
swp $3,8($5)
swp $3,8($4)
swp $3,2047($5)
swp $3,2047($4)
swp $3,-2048($5)
swp $3,-2048($4)
swp $3,8
swp $3,($5)
swp $0,0($5)
swp $0,0($4)
swp $0,8($5)
swp $0,8($4)
swp $0,2047($5)
swp $0,2047($4)
swp $0,-2048($5)
swp $0,-2048($4)
swp $0,8
swp $0,($5)
swp $30,0($5)
swp $30,0($4)
swp $30,8($5)
swp $30,8($4)
swp $30,2047($5)
swp $30,2047($4)
swp $30,-2048($5)
swp $30,-2048($4)
swp $30,8
swp $30,($5)
swp $5,0($5)
swp $5,0($4)
swp $5,8($5)
swp $5,8($4)
swp $5,2047($5)
swp $5,2047($4)
swp $5,-2048($5)
swp $5,-2048($4)
swp $5,8
swp $5,($5)
ext $4,$5,3,5
ext $4,$5,0,32
ext $4,$5,31,1
ext $4,$5,0,1
ext $0,$5,3,5
ext $4,$0,3,5
ins $4,$5,3,5
ins $4,$5,0,32
ins $4,$5,31,1
ins $4,$5,0,1
ins $0,$5,3,5
ins $4,$0,3,5
lwm32 $16, 8($sp)
lwm32 $16, $17, 8($sp)
lwm32 $16-$23, $30, $ra, 8($sp)
lwm32 $ra, 4($sp)
lwm32 $16, $ra, 2047($4)
swm32 $16, $17, $ra, -8($sp)
swm32 $16-$18, 12($5)
lwm $16, $17, 8($sp)
lwm $16, $ra, 8($sp)
swm $16, $17, $18, $ra, 16($sp)
swm $16-$23, $30, $ra, 8($sp)
lwm16 $16, $17, $ra, 8($sp)
lwm16 $16, $ra, 0($sp)
lwm16 $16-$19, $ra, 60($sp)
swm16 $16, $17, $ra, 8($sp)
swm16 $16-$19, $ra, 4($sp)
swm16 $16, $ra, 2($sp)
movep $4, $5, $2, $3
movep $4, $5, $16, $17
movep $5, $6, $0, $17
movep $6, $7, $18, $19
movep $4, $21, $20, $19
movep $4, $22, $2, $3
movep $4, $6, $2, $3
lwxs $4, $5($6)
lwxs $4, $5($4)
prefx 1, $5($6)
prefx 31, $0($6)
addiupc $4, 8
addiupc $4, -0x100
addiupc $16, 0x3ffffc
movz.d $f2, $f4, $5
movn.d $f2, $f4, $5
movz.s $f2, $f4, $5
movn.s $f2, $f4, $5
ceil.w.d $f2, $f4
floor.w.d $f2, $f4
round.w.d $f2, $f4
trunc.w.d $f2, $f4
ceil.w.s $f2, $f4
floor.w.s $f2, $f4
round.w.s $f2, $f4
trunc.w.s $f2, $f4
ll $4, 0x7ff($5)
ll $4, -0x800($5)
sc $4, 0x7ff($5)
pref 1, 0x7ff($5)
pref 1, -0x800($5)
cache 1, 0x7ff($5)
bgezals $4, foo
bltzals $4, foo
li.s $4, 1.5
cfc2 $4, $5
ctc2 $4, $5
wait 3
movf.d $f2, $f4, $fcc1
movt.d $f2, $f4, $fcc1
addu $4, $5, 0
addu $4, $4, 0
addu $0, $5, 0
addu $4, $0, 0
addu $1, $5, 0
addu $4, $1, 0
addu $0, $0, 0
addu $4, 0
add $4, $5, 0
add $4, $4, 0
add $0, $5, 0
add $4, $0, 0
add $1, $5, 0
add $4, $1, 0
add $0, $0, 0
add $4, 0
sub $4, $5, 0
sub $4, $4, 0
sub $0, $5, 0
sub $4, $0, 0
sub $1, $5, 0
sub $4, $1, 0
sub $0, $0, 0
sub $4, 0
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
div $4, $5, 0
div $4, $4, 0
div $0, $5, 0
div $4, $0, 0
div $1, $5, 0
div $4, $1, 0
div $0, $0, 0
div $4, 0
divu $4, $5, 0
divu $4, $4, 0
divu $0, $5, 0
divu $4, $0, 0
divu $1, $5, 0
divu $4, $1, 0
divu $0, $0, 0
divu $4, 0
rem $4, $5, 0
rem $4, $4, 0
rem $0, $5, 0
rem $4, $0, 0
rem $1, $5, 0
rem $4, $1, 0
rem $0, $0, 0
rem $4, 0
remu $4, $5, 0
remu $4, $4, 0
remu $0, $5, 0
remu $4, $0, 0
remu $1, $5, 0
remu $4, $1, 0
remu $0, $0, 0
remu $4, 0
mul $4, $5, 0
mul $4, $4, 0
mul $0, $5, 0
mul $4, $0, 0
mul $1, $5, 0
mul $4, $1, 0
mul $0, $0, 0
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
bltl $0, 0, foo
bgtul $0, 0, foo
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
add $4, $5, 1
add $4, $4, 1
add $0, $5, 1
add $4, $0, 1
add $1, $5, 1
add $4, $1, 1
add $0, $0, 1
add $4, 1
sub $4, $5, 1
sub $4, $4, 1
sub $0, $5, 1
sub $4, $0, 1
sub $1, $5, 1
sub $4, $1, 1
sub $0, $0, 1
sub $4, 1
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
div $4, $5, 1
div $4, $4, 1
div $0, $5, 1
div $4, $0, 1
div $1, $5, 1
div $4, $1, 1
div $0, $0, 1
div $4, 1
divu $4, $5, 1
divu $4, $4, 1
divu $0, $5, 1
divu $4, $0, 1
divu $1, $5, 1
divu $4, $1, 1
divu $0, $0, 1
divu $4, 1
rem $4, $5, 1
rem $4, $4, 1
rem $0, $5, 1
rem $4, $0, 1
rem $1, $5, 1
rem $4, $1, 1
rem $0, $0, 1
rem $4, 1
remu $4, $5, 1
remu $4, $4, 1
remu $0, $5, 1
remu $4, $0, 1
remu $1, $5, 1
remu $4, $1, 1
remu $0, $0, 1
remu $4, 1
mul $4, $5, 1
mul $4, $4, 1
mul $0, $5, 1
mul $4, $0, 1
mul $1, $5, 1
mul $4, $1, 1
mul $0, $0, 1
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
bltl $0, 1, foo
bgtul $0, 1, foo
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
add $4, $5, -1
add $4, $4, -1
add $0, $5, -1
add $4, $0, -1
add $1, $5, -1
add $4, $1, -1
add $0, $0, -1
add $4, -1
sub $4, $5, -1
sub $4, $4, -1
sub $0, $5, -1
sub $4, $0, -1
sub $1, $5, -1
sub $4, $1, -1
sub $0, $0, -1
sub $4, -1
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
div $4, $5, -1
div $4, $4, -1
div $0, $5, -1
div $4, $0, -1
div $1, $5, -1
div $4, $1, -1
div $0, $0, -1
div $4, -1
divu $4, $5, -1
divu $4, $4, -1
divu $0, $5, -1
divu $4, $0, -1
divu $1, $5, -1
divu $4, $1, -1
divu $0, $0, -1
divu $4, -1
rem $4, $5, -1
rem $4, $4, -1
rem $0, $5, -1
rem $4, $0, -1
rem $1, $5, -1
rem $4, $1, -1
rem $0, $0, -1
rem $4, -1
remu $4, $5, -1
remu $4, $4, -1
remu $0, $5, -1
remu $4, $0, -1
remu $1, $5, -1
remu $4, $1, -1
remu $0, $0, -1
remu $4, -1
mul $4, $5, -1
mul $4, $4, -1
mul $0, $5, -1
mul $4, $0, -1
mul $1, $5, -1
mul $4, $1, -1
mul $0, $0, -1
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
bltl $0, -1, foo
bgtul $0, -1, foo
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
add $4, $5, 2
add $4, $4, 2
add $0, $5, 2
add $4, $0, 2
add $1, $5, 2
add $4, $1, 2
add $0, $0, 2
add $4, 2
sub $4, $5, 2
sub $4, $4, 2
sub $0, $5, 2
sub $4, $0, 2
sub $1, $5, 2
sub $4, $1, 2
sub $0, $0, 2
sub $4, 2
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
div $4, $5, 2
div $4, $4, 2
div $0, $5, 2
div $4, $0, 2
div $1, $5, 2
div $4, $1, 2
div $0, $0, 2
div $4, 2
divu $4, $5, 2
divu $4, $4, 2
divu $0, $5, 2
divu $4, $0, 2
divu $1, $5, 2
divu $4, $1, 2
divu $0, $0, 2
divu $4, 2
rem $4, $5, 2
rem $4, $4, 2
rem $0, $5, 2
rem $4, $0, 2
rem $1, $5, 2
rem $4, $1, 2
rem $0, $0, 2
rem $4, 2
remu $4, $5, 2
remu $4, $4, 2
remu $0, $5, 2
remu $4, $0, 2
remu $1, $5, 2
remu $4, $1, 2
remu $0, $0, 2
remu $4, 2
mul $4, $5, 2
mul $4, $4, 2
mul $0, $5, 2
mul $4, $0, 2
mul $1, $5, 2
mul $4, $1, 2
mul $0, $0, 2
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
bltl $0, 2, foo
bgtul $0, 2, foo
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
add $4, $5, 32767
add $4, $4, 32767
add $0, $5, 32767
add $4, $0, 32767
add $1, $5, 32767
add $4, $1, 32767
add $0, $0, 32767
add $4, 32767
sub $4, $5, 32767
sub $4, $4, 32767
sub $0, $5, 32767
sub $4, $0, 32767
sub $1, $5, 32767
sub $4, $1, 32767
sub $0, $0, 32767
sub $4, 32767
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
div $4, $5, 32767
div $4, $4, 32767
div $0, $5, 32767
div $4, $0, 32767
div $1, $5, 32767
div $4, $1, 32767
div $0, $0, 32767
div $4, 32767
divu $4, $5, 32767
divu $4, $4, 32767
divu $0, $5, 32767
divu $4, $0, 32767
divu $1, $5, 32767
divu $4, $1, 32767
divu $0, $0, 32767
divu $4, 32767
rem $4, $5, 32767
rem $4, $4, 32767
rem $0, $5, 32767
rem $4, $0, 32767
rem $1, $5, 32767
rem $4, $1, 32767
rem $0, $0, 32767
rem $4, 32767
remu $4, $5, 32767
remu $4, $4, 32767
remu $0, $5, 32767
remu $4, $0, 32767
remu $1, $5, 32767
remu $4, $1, 32767
remu $0, $0, 32767
remu $4, 32767
mul $4, $5, 32767
mul $4, $4, 32767
mul $0, $5, 32767
mul $4, $0, 32767
mul $1, $5, 32767
mul $4, $1, 32767
mul $0, $0, 32767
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
bltl $0, 32767, foo
bgtul $0, 32767, foo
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
add $4, $5, 32768
add $4, $4, 32768
add $0, $5, 32768
add $4, $0, 32768
add $1, $5, 32768
add $4, $1, 32768
add $0, $0, 32768
add $4, 32768
sub $4, $4, 32768
sub $0, $5, 32768
sub $4, $0, 32768
sub $1, $5, 32768
sub $4, $1, 32768
sub $0, $0, 32768
sub $4, 32768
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
div $4, $5, 32768
div $4, $4, 32768
div $0, $5, 32768
div $4, $0, 32768
div $1, $5, 32768
div $4, $1, 32768
div $0, $0, 32768
div $4, 32768
divu $4, $5, 32768
divu $4, $4, 32768
divu $0, $5, 32768
divu $4, $0, 32768
divu $1, $5, 32768
divu $4, $1, 32768
divu $0, $0, 32768
divu $4, 32768
rem $4, $5, 32768
rem $4, $4, 32768
rem $0, $5, 32768
rem $4, $0, 32768
rem $1, $5, 32768
rem $4, $1, 32768
rem $0, $0, 32768
rem $4, 32768
remu $4, $5, 32768
remu $4, $4, 32768
remu $0, $5, 32768
remu $4, $0, 32768
remu $1, $5, 32768
remu $4, $1, 32768
remu $0, $0, 32768
remu $4, 32768
mul $4, $5, 32768
mul $4, $4, 32768
mul $0, $5, 32768
mul $4, $0, 32768
mul $1, $5, 32768
mul $4, $1, 32768
mul $0, $0, 32768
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
bltl $0, 32768, foo
bgtul $0, 32768, foo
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
add $4, $5, 65535
add $4, $4, 65535
add $0, $5, 65535
add $4, $0, 65535
add $1, $5, 65535
add $4, $1, 65535
add $0, $0, 65535
add $4, 65535
sub $4, $5, 65535
sub $4, $4, 65535
sub $0, $5, 65535
sub $4, $0, 65535
sub $1, $5, 65535
sub $4, $1, 65535
sub $0, $0, 65535
sub $4, 65535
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
div $4, $5, 65535
div $4, $4, 65535
div $0, $5, 65535
div $4, $0, 65535
div $1, $5, 65535
div $4, $1, 65535
div $0, $0, 65535
div $4, 65535
divu $4, $5, 65535
divu $4, $4, 65535
divu $0, $5, 65535
divu $4, $0, 65535
divu $1, $5, 65535
divu $4, $1, 65535
divu $0, $0, 65535
divu $4, 65535
rem $4, $5, 65535
rem $4, $4, 65535
rem $0, $5, 65535
rem $4, $0, 65535
rem $1, $5, 65535
rem $4, $1, 65535
rem $0, $0, 65535
rem $4, 65535
remu $4, $5, 65535
remu $4, $4, 65535
remu $0, $5, 65535
remu $4, $0, 65535
remu $1, $5, 65535
remu $4, $1, 65535
remu $0, $0, 65535
remu $4, 65535
mul $4, $5, 65535
mul $4, $4, 65535
mul $0, $5, 65535
mul $4, $0, 65535
mul $1, $5, 65535
mul $4, $1, 65535
mul $0, $0, 65535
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
bltl $0, 65535, foo
bgtul $0, 65535, foo
lw $4, 65535($5)
lw $4, 65535($4)
lw $4, 65535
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
add $4, $5, 65536
add $4, $4, 65536
add $0, $5, 65536
add $4, $0, 65536
add $1, $5, 65536
add $4, $1, 65536
add $0, $0, 65536
add $4, 65536
sub $4, $5, 65536
sub $4, $4, 65536
sub $0, $5, 65536
sub $4, $0, 65536
sub $1, $5, 65536
sub $4, $1, 65536
sub $0, $0, 65536
sub $4, 65536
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
div $4, $5, 65536
div $4, $4, 65536
div $0, $5, 65536
div $4, $0, 65536
div $1, $5, 65536
div $4, $1, 65536
div $0, $0, 65536
div $4, 65536
divu $4, $5, 65536
divu $4, $4, 65536
divu $0, $5, 65536
divu $4, $0, 65536
divu $1, $5, 65536
divu $4, $1, 65536
divu $0, $0, 65536
divu $4, 65536
rem $4, $5, 65536
rem $4, $4, 65536
rem $0, $5, 65536
rem $4, $0, 65536
rem $1, $5, 65536
rem $4, $1, 65536
rem $0, $0, 65536
rem $4, 65536
remu $4, $5, 65536
remu $4, $4, 65536
remu $0, $5, 65536
remu $4, $0, 65536
remu $1, $5, 65536
remu $4, $1, 65536
remu $0, $0, 65536
remu $4, 65536
mul $4, $5, 65536
mul $4, $4, 65536
mul $0, $5, 65536
mul $4, $0, 65536
mul $1, $5, 65536
mul $4, $1, 65536
mul $0, $0, 65536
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
bltl $0, 65536, foo
bgtul $0, 65536, foo
lw $4, 65536($5)
lw $4, 65536($4)
lw $4, 65536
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
add $4, $5, 2147483647
add $4, $4, 2147483647
add $0, $5, 2147483647
add $4, $0, 2147483647
add $1, $5, 2147483647
add $4, $1, 2147483647
add $0, $0, 2147483647
add $4, 2147483647
sub $4, $5, 2147483647
sub $4, $4, 2147483647
sub $0, $5, 2147483647
sub $4, $0, 2147483647
sub $1, $5, 2147483647
sub $4, $1, 2147483647
sub $0, $0, 2147483647
sub $4, 2147483647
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
div $4, $5, 2147483647
div $4, $4, 2147483647
div $0, $5, 2147483647
div $4, $0, 2147483647
div $1, $5, 2147483647
div $4, $1, 2147483647
div $0, $0, 2147483647
div $4, 2147483647
divu $4, $5, 2147483647
divu $4, $4, 2147483647
divu $0, $5, 2147483647
divu $4, $0, 2147483647
divu $1, $5, 2147483647
divu $4, $1, 2147483647
divu $0, $0, 2147483647
divu $4, 2147483647
rem $4, $5, 2147483647
rem $4, $4, 2147483647
rem $0, $5, 2147483647
rem $4, $0, 2147483647
rem $1, $5, 2147483647
rem $4, $1, 2147483647
rem $0, $0, 2147483647
rem $4, 2147483647
remu $4, $5, 2147483647
remu $4, $4, 2147483647
remu $0, $5, 2147483647
remu $4, $0, 2147483647
remu $1, $5, 2147483647
remu $4, $1, 2147483647
remu $0, $0, 2147483647
remu $4, 2147483647
mul $4, $5, 2147483647
mul $4, $4, 2147483647
mul $0, $5, 2147483647
mul $4, $0, 2147483647
mul $1, $5, 2147483647
mul $4, $1, 2147483647
mul $0, $0, 2147483647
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
bltl $0, 2147483647, foo
bgtul $0, 2147483647, foo
lw $4, 2147483647($5)
lw $4, 2147483647($4)
lw $4, 2147483647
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
add $4, $5, 2147483648
add $4, $4, 2147483648
add $0, $5, 2147483648
add $4, $0, 2147483648
add $1, $5, 2147483648
add $4, $1, 2147483648
add $0, $0, 2147483648
add $4, 2147483648
sub $4, $5, 2147483648
sub $4, $4, 2147483648
sub $0, $5, 2147483648
sub $4, $0, 2147483648
sub $1, $5, 2147483648
sub $4, $1, 2147483648
sub $0, $0, 2147483648
sub $4, 2147483648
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
rem $4, $5, 2147483648
rem $4, $4, 2147483648
rem $0, $5, 2147483648
rem $4, $0, 2147483648
rem $1, $5, 2147483648
rem $4, $1, 2147483648
rem $0, $0, 2147483648
rem $4, 2147483648
remu $4, $5, 2147483648
remu $4, $4, 2147483648
remu $0, $5, 2147483648
remu $4, $0, 2147483648
remu $1, $5, 2147483648
remu $4, $1, 2147483648
remu $0, $0, 2147483648
remu $4, 2147483648
mul $4, $5, 2147483648
mul $4, $4, 2147483648
mul $0, $5, 2147483648
mul $4, $0, 2147483648
mul $1, $5, 2147483648
mul $4, $1, 2147483648
mul $0, $0, 2147483648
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
bltl $0, 2147483648, foo
bgtul $0, 2147483648, foo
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
add $4, $5, 2147483649
add $4, $4, 2147483649
add $0, $5, 2147483649
add $4, $0, 2147483649
add $1, $5, 2147483649
add $4, $1, 2147483649
add $0, $0, 2147483649
add $4, 2147483649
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
rem $4, $5, 2147483649
rem $4, $4, 2147483649
rem $0, $5, 2147483649
rem $4, $0, 2147483649
rem $1, $5, 2147483649
rem $4, $1, 2147483649
rem $0, $0, 2147483649
rem $4, 2147483649
remu $4, $5, 2147483649
remu $4, $4, 2147483649
remu $0, $5, 2147483649
remu $4, $0, 2147483649
remu $1, $5, 2147483649
remu $4, $1, 2147483649
remu $0, $0, 2147483649
remu $4, 2147483649
mul $4, $5, 2147483649
mul $4, $4, 2147483649
mul $0, $5, 2147483649
mul $4, $0, 2147483649
mul $1, $5, 2147483649
mul $4, $1, 2147483649
mul $0, $0, 2147483649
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
bltl $0, 2147483649, foo
bgtul $0, 2147483649, foo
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
add $4, $5, 4294967294
add $4, $4, 4294967294
add $0, $5, 4294967294
add $4, $0, 4294967294
add $1, $5, 4294967294
add $4, $1, 4294967294
add $0, $0, 4294967294
add $4, 4294967294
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
rem $4, $5, 4294967294
rem $4, $4, 4294967294
rem $0, $5, 4294967294
rem $4, $0, 4294967294
rem $1, $5, 4294967294
rem $4, $1, 4294967294
rem $0, $0, 4294967294
rem $4, 4294967294
remu $4, $5, 4294967294
remu $4, $4, 4294967294
remu $0, $5, 4294967294
remu $4, $0, 4294967294
remu $1, $5, 4294967294
remu $4, $1, 4294967294
remu $0, $0, 4294967294
remu $4, 4294967294
mul $4, $5, 4294967294
mul $4, $4, 4294967294
mul $0, $5, 4294967294
mul $4, $0, 4294967294
mul $1, $5, 4294967294
mul $4, $1, 4294967294
mul $0, $0, 4294967294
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
bltl $0, 4294967294, foo
bgtul $0, 4294967294, foo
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
add $4, $5, 4294967295
add $4, $4, 4294967295
add $0, $5, 4294967295
add $4, $0, 4294967295
add $1, $5, 4294967295
add $4, $1, 4294967295
add $0, $0, 4294967295
add $4, 4294967295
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
rem $4, $5, 4294967295
rem $4, $4, 4294967295
rem $0, $5, 4294967295
rem $4, $0, 4294967295
rem $1, $5, 4294967295
rem $4, $1, 4294967295
rem $0, $0, 4294967295
rem $4, 4294967295
remu $4, $5, 4294967295
remu $4, $4, 4294967295
remu $0, $5, 4294967295
remu $4, $0, 4294967295
remu $1, $5, 4294967295
remu $4, $1, 4294967295
remu $0, $0, 4294967295
remu $4, 4294967295
mul $4, $5, 4294967295
mul $4, $4, 4294967295
mul $0, $5, 4294967295
mul $4, $0, 4294967295
mul $1, $5, 4294967295
mul $4, $1, 4294967295
mul $0, $0, 4294967295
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
bltl $0, 4294967295, foo
bgtul $0, 4294967295, foo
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
add $4, $5, 4294967296
add $4, $4, 4294967296
add $0, $5, 4294967296
add $4, $0, 4294967296
add $1, $5, 4294967296
add $4, $1, 4294967296
add $0, $0, 4294967296
add $4, 4294967296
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
rem $4, $5, 4294967296
rem $4, $4, 4294967296
rem $0, $5, 4294967296
rem $4, $0, 4294967296
rem $1, $5, 4294967296
rem $4, $1, 4294967296
rem $0, $0, 4294967296
rem $4, 4294967296
remu $4, $5, 4294967296
remu $4, $4, 4294967296
remu $0, $5, 4294967296
remu $4, $0, 4294967296
remu $1, $5, 4294967296
remu $4, $1, 4294967296
remu $0, $0, 4294967296
remu $4, 4294967296
mul $4, $5, 4294967296
mul $4, $4, 4294967296
mul $0, $5, 4294967296
mul $4, $0, 4294967296
mul $1, $5, 4294967296
mul $4, $1, 4294967296
mul $0, $0, 4294967296
addu $4, $5, 4886718345
addu $4, $4, 4886718345
addu $0, $5, 4886718345
addu $4, $0, 4886718345
addu $1, $5, 4886718345
addu $4, $1, 4886718345
addu $0, $0, 4886718345
addu $4, 4886718345
add $4, $5, 4886718345
add $4, $4, 4886718345
add $0, $5, 4886718345
add $4, $0, 4886718345
add $1, $5, 4886718345
add $4, $1, 4886718345
add $0, $0, 4886718345
add $4, 4886718345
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
rem $4, $5, 4886718345
rem $4, $4, 4886718345
rem $0, $5, 4886718345
rem $4, $0, 4886718345
rem $1, $5, 4886718345
rem $4, $1, 4886718345
rem $0, $0, 4886718345
rem $4, 4886718345
remu $4, $5, 4886718345
remu $4, $4, 4886718345
remu $0, $5, 4886718345
remu $4, $0, 4886718345
remu $1, $5, 4886718345
remu $4, $1, 4886718345
remu $0, $0, 4886718345
remu $4, 4886718345
mul $4, $5, 4886718345
mul $4, $4, 4886718345
mul $0, $5, 4886718345
mul $4, $0, 4886718345
mul $1, $5, 4886718345
mul $4, $1, 4886718345
mul $0, $0, 4886718345
addu $4, $5, -32768
addu $4, $4, -32768
addu $0, $5, -32768
addu $4, $0, -32768
addu $1, $5, -32768
addu $4, $1, -32768
addu $0, $0, -32768
addu $4, -32768
add $4, $5, -32768
add $4, $4, -32768
add $0, $5, -32768
add $4, $0, -32768
add $1, $5, -32768
add $4, $1, -32768
add $0, $0, -32768
add $4, -32768
sub $4, $5, -32768
sub $4, $4, -32768
sub $0, $5, -32768
sub $4, $0, -32768
sub $1, $5, -32768
sub $4, $1, -32768
sub $0, $0, -32768
sub $4, -32768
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
div $4, $5, -32768
div $4, $4, -32768
div $0, $5, -32768
div $4, $0, -32768
div $1, $5, -32768
div $4, $1, -32768
div $0, $0, -32768
div $4, -32768
divu $4, $5, -32768
divu $4, $4, -32768
divu $0, $5, -32768
divu $4, $0, -32768
divu $1, $5, -32768
divu $4, $1, -32768
divu $0, $0, -32768
divu $4, -32768
rem $4, $5, -32768
rem $4, $4, -32768
rem $0, $5, -32768
rem $4, $0, -32768
rem $1, $5, -32768
rem $4, $1, -32768
rem $0, $0, -32768
rem $4, -32768
remu $4, $5, -32768
remu $4, $4, -32768
remu $0, $5, -32768
remu $4, $0, -32768
remu $1, $5, -32768
remu $4, $1, -32768
remu $0, $0, -32768
remu $4, -32768
mul $4, $5, -32768
mul $4, $4, -32768
mul $0, $5, -32768
mul $4, $0, -32768
mul $1, $5, -32768
mul $4, $1, -32768
mul $0, $0, -32768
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
bltl $0, -32768, foo
bgtul $0, -32768, foo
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
add $4, $5, -32769
add $4, $4, -32769
add $0, $5, -32769
add $4, $0, -32769
add $1, $5, -32769
add $4, $1, -32769
add $0, $0, -32769
add $4, -32769
sub $4, $5, -32769
sub $4, $4, -32769
sub $0, $5, -32769
sub $4, $0, -32769
sub $1, $5, -32769
sub $4, $1, -32769
sub $0, $0, -32769
sub $4, -32769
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
div $4, $5, -32769
div $4, $4, -32769
div $0, $5, -32769
div $4, $0, -32769
div $1, $5, -32769
div $4, $1, -32769
div $0, $0, -32769
div $4, -32769
divu $4, $5, -32769
divu $4, $4, -32769
divu $0, $5, -32769
divu $4, $0, -32769
divu $1, $5, -32769
divu $4, $1, -32769
divu $0, $0, -32769
divu $4, -32769
rem $4, $5, -32769
rem $4, $4, -32769
rem $0, $5, -32769
rem $4, $0, -32769
rem $1, $5, -32769
rem $4, $1, -32769
rem $0, $0, -32769
rem $4, -32769
remu $4, $5, -32769
remu $4, $4, -32769
remu $0, $5, -32769
remu $4, $0, -32769
remu $1, $5, -32769
remu $4, $1, -32769
remu $0, $0, -32769
remu $4, -32769
mul $4, $5, -32769
mul $4, $4, -32769
mul $0, $5, -32769
mul $4, $0, -32769
mul $1, $5, -32769
mul $4, $1, -32769
mul $0, $0, -32769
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
bltl $0, -32769, foo
bgtul $0, -32769, foo
lw $4, -32769($4)
lw $4, -32769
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
add $4, $5, -2147483648
add $4, $4, -2147483648
add $0, $5, -2147483648
add $4, $0, -2147483648
add $1, $5, -2147483648
add $4, $1, -2147483648
add $0, $0, -2147483648
add $4, -2147483648
sub $4, $5, -2147483648
sub $4, $4, -2147483648
sub $0, $5, -2147483648
sub $4, $0, -2147483648
sub $1, $5, -2147483648
sub $4, $1, -2147483648
sub $0, $0, -2147483648
sub $4, -2147483648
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
div $4, $5, -2147483648
div $4, $4, -2147483648
div $0, $5, -2147483648
div $4, $0, -2147483648
div $1, $5, -2147483648
div $4, $1, -2147483648
div $0, $0, -2147483648
div $4, -2147483648
divu $4, $5, -2147483648
divu $4, $4, -2147483648
divu $0, $5, -2147483648
divu $4, $0, -2147483648
divu $1, $5, -2147483648
divu $4, $1, -2147483648
divu $0, $0, -2147483648
divu $4, -2147483648
rem $4, $5, -2147483648
rem $4, $4, -2147483648
rem $0, $5, -2147483648
rem $4, $0, -2147483648
rem $1, $5, -2147483648
rem $4, $1, -2147483648
rem $0, $0, -2147483648
rem $4, -2147483648
remu $4, $5, -2147483648
remu $4, $4, -2147483648
remu $0, $5, -2147483648
remu $4, $0, -2147483648
remu $1, $5, -2147483648
remu $4, $1, -2147483648
remu $0, $0, -2147483648
remu $4, -2147483648
mul $4, $5, -2147483648
mul $4, $4, -2147483648
mul $0, $5, -2147483648
mul $4, $0, -2147483648
mul $1, $5, -2147483648
mul $4, $1, -2147483648
mul $0, $0, -2147483648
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
bltl $0, -2147483648, foo
bgtul $0, -2147483648, foo
lw $4, -2147483648($5)
lw $4, -2147483648($4)
lw $4, -2147483648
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
add $4, $5, -2147483649
add $4, $4, -2147483649
add $0, $5, -2147483649
add $4, $0, -2147483649
add $1, $5, -2147483649
add $4, $1, -2147483649
add $0, $0, -2147483649
add $4, -2147483649
sub $4, $5, -2147483649
sub $4, $4, -2147483649
sub $0, $5, -2147483649
sub $4, $0, -2147483649
sub $1, $5, -2147483649
sub $4, $1, -2147483649
sub $0, $0, -2147483649
sub $4, -2147483649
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
rem $4, $5, -2147483649
rem $4, $4, -2147483649
rem $0, $5, -2147483649
rem $4, $0, -2147483649
rem $1, $5, -2147483649
rem $4, $1, -2147483649
rem $0, $0, -2147483649
rem $4, -2147483649
remu $4, $5, -2147483649
remu $4, $4, -2147483649
remu $0, $5, -2147483649
remu $4, $0, -2147483649
remu $1, $5, -2147483649
remu $4, $1, -2147483649
remu $0, $0, -2147483649
remu $4, -2147483649
mul $4, $5, -2147483649
mul $4, $4, -2147483649
mul $0, $5, -2147483649
mul $4, $0, -2147483649
mul $1, $5, -2147483649
mul $4, $1, -2147483649
mul $0, $0, -2147483649
addu $4, $5, 18446744073709551615
addu $4, $4, 18446744073709551615
addu $0, $5, 18446744073709551615
addu $4, $0, 18446744073709551615
addu $1, $5, 18446744073709551615
addu $4, $1, 18446744073709551615
addu $0, $0, 18446744073709551615
addu $4, 18446744073709551615
add $4, $5, 18446744073709551615
add $4, $4, 18446744073709551615
add $0, $5, 18446744073709551615
add $4, $0, 18446744073709551615
add $1, $5, 18446744073709551615
add $4, $1, 18446744073709551615
add $0, $0, 18446744073709551615
add $4, 18446744073709551615
sub $4, $5, 18446744073709551615
sub $4, $4, 18446744073709551615
sub $0, $5, 18446744073709551615
sub $4, $0, 18446744073709551615
sub $1, $5, 18446744073709551615
sub $4, $1, 18446744073709551615
sub $0, $0, 18446744073709551615
sub $4, 18446744073709551615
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
div $4, $5, 18446744073709551615
div $4, $4, 18446744073709551615
div $0, $5, 18446744073709551615
div $4, $0, 18446744073709551615
div $1, $5, 18446744073709551615
div $4, $1, 18446744073709551615
div $0, $0, 18446744073709551615
div $4, 18446744073709551615
divu $4, $5, 18446744073709551615
divu $4, $4, 18446744073709551615
divu $0, $5, 18446744073709551615
divu $4, $0, 18446744073709551615
divu $1, $5, 18446744073709551615
divu $4, $1, 18446744073709551615
divu $0, $0, 18446744073709551615
divu $4, 18446744073709551615
rem $4, $5, 18446744073709551615
rem $4, $4, 18446744073709551615
rem $0, $5, 18446744073709551615
rem $4, $0, 18446744073709551615
rem $1, $5, 18446744073709551615
rem $4, $1, 18446744073709551615
rem $0, $0, 18446744073709551615
rem $4, 18446744073709551615
remu $4, $5, 18446744073709551615
remu $4, $4, 18446744073709551615
remu $0, $5, 18446744073709551615
remu $4, $0, 18446744073709551615
remu $1, $5, 18446744073709551615
remu $4, $1, 18446744073709551615
remu $0, $0, 18446744073709551615
remu $4, 18446744073709551615
mul $4, $5, 18446744073709551615
mul $4, $4, 18446744073709551615
mul $0, $5, 18446744073709551615
mul $4, $0, 18446744073709551615
mul $1, $5, 18446744073709551615
mul $4, $1, 18446744073709551615
mul $0, $0, 18446744073709551615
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
bltl $0, 18446744073709551615, foo
bgtul $0, 18446744073709551615, foo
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
rem $4, $4, $5
rem $4, $5, $4
rem $0, $5, $6
rem $4, $0, $6
rem $4, $5, $0
rem $1, $5, $6
rem $4, $1, $6
rem $4, $5, $1
rem $0, $0, $0
rem $0, $5
rem $4, $0
remu $4, $4, $5
remu $4, $5, $4
remu $0, $5, $6
remu $4, $0, $6
remu $4, $5, $0
remu $1, $5, $6
remu $4, $1, $6
remu $4, $5, $1
remu $0, $0, $0
remu $0, $5
remu $4, $0
mul $4, $4, $5
mul $4, $5, $4
mul $0, $5, $6
mul $4, $0, $6
mul $4, $5, $0
mul $1, $5, $6
mul $4, $1, $6
mul $4, $5, $1
mul $0, $0, $0
mul $0, $5
mul $4, $0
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
mulo $4, $5, $6
mulo $4, $4, $5
mulo $0, $5, $6
mulo $4, $0, $6
mulo $4, $5, $0
mulo $1, $5, $6
mulo $0, $5
mulou $4, $5, $6
mulou $4, $4, $5
mulou $0, $5, $6
mulou $4, $0, $6
mulou $4, $5, $0
mulou $1, $5, $6
mulou $0, $5
neg $0, $5
negu $0, $5
not $0, $5
move $0, $5
abs $0, $5

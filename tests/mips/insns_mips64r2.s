add $4, $6, $8
add $7, $9, $11
addi $6, $6, 0x8000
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
bc1fl $fcc1, foo
bc1fl foo
bc1t $fcc1, foo
bc1t foo
bc1tl $fcc1, foo
bc1tl foo
beq $5, $7, foo
beq $8, $10, foo
beql $5, $7, foo
beql $8, $10, foo
bgez $5, foo
bgez $8, foo
bgezal $5, foo
bgezal $8, foo
bgezall $5, foo
bgezall $8, foo
bgezl $5, foo
bgezl $8, foo
bgtz $5, foo
bgtz $8, foo
bgtzl $5, foo
bgtzl $8, foo
blez $5, foo
blez $8, foo
blezl $5, foo
blezl $8, foo
bltz $5, foo
bltz $8, foo
bltzal $5, foo
bltzal $8, foo
bltzall $5, foo
bltzall $8, foo
bltzl $5, foo
bltzl $8, foo
bne $5, $7, foo
bne $8, $10, foo
bnel $5, $7, foo
bnel $8, $10, foo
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
daddi $6, $6, 100
daddi $9, $9, 0
daddiu $6, $6, -32768
daddiu $9, $9, -32768
daddu $4, $6, $8
daddu $7, $9, $11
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
dmfc0 $6, $5
dmfc0 $6, $5, 0
dmfc0 $9, $8
dmfc0 $9, $8, 0
dmfc1 $6, $f12
dmfc1 $9, $f18
dmfc2 $6, $5
dmfc2 $9, $8
dmtc0 $6, $5
dmtc0 $6, $5, 7
dmtc0 $9, $8
dmtc0 $9, $8, 1
dmtc1 $6, $f12
dmtc1 $9, $f18
dmtc2 $6, $5
dmtc2 $9, $8
dmul $4, $6, $8
dmul $7, $9, $11
dmult $5, $7
dmult $8, $10
dmultu $5, $7
dmultu $8, $10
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
jr $5
jr $8
jr.hb $5
jr.hb $8
lb $6, -0x8000($7)
lb $9, 8
lbu $6, 4($29)
lbu $9, 4($29)
ld $6, -0x8000($7)
ld $9, 8
ldc1 $f12, -0x8000($7)
ldc1 $f18, 4($29)
ldc2 $6, -0x8000($7)
ldc2 $9, 0($5)
ldl $6, 0($5)
ldl $9, 8
ldr $6, 0($5)
ldr $9, 4($29)
ldxc1 $f14, $5($6)
ldxc1 $f8, $5($6)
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
lui $6, 0x8000
lui $9, 0x8000
luxc1 $f14, $5($6)
luxc1 $f8, $5($6)
lw $6, 4($29)
lw $9, 8
lwc1 $f12, 8
lwc1 $f18, 4($29)
lwc2 $6, 0x7ffc($6)
lwc2 $9, 8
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
pref 31, 0x7ffc($6)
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
sdl $6, 0x7ffc($6)
sdl $9, 4($29)
sdr $6, -0x8000($7)
sdr $9, -8($4)
sdxc1 $f10, $5($6)
sdxc1 $f16, $5($6)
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
suxc1 $f10, $5($6)
suxc1 $f16, $5($6)
sw $6, 0x7ffc($6)
sw $9, -0x8000($7)
swc1 $f12, 4($29)
swc1 $f18, 0x7ffc($6)
swc2 $6, -8($4)
swc2 $9, 0x7ffc($6)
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
syscall 0xfffff
syscall 1
teq $5, $7
teq $5, $7, 77
teq $8, $10
teq $8, $10, 1
teqi $5, -32768
teqi $8, 0
tge $5, $7
tge $5, $7, 0x3ff
tge $8, $10
tge $8, $10, 1
tgei $5, 100
tgei $8, -1
tgeiu $5, 100
tgeiu $8, 100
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
tlti $5, -32768
tlti $8, -1
tltiu $5, -1
tltiu $8, 1
tltu $5, $7
tltu $5, $7, 77
tltu $8, $10
tltu $8, $10, 77
tne $5, $7
tne $5, $7, 1
tne $8, $10
tne $8, $10, 0x3ff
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
addiu $4, $5, 0x8000
addiu $4, $5, 0xffff
addiu $4, $5, -32768
addi $4, $5, 0x8000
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
jalr.hb $4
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
dadd $4, $5
dadd $4, 3
daddu $4, $5
daddu $4, 3
dsub $4, $5
dsub $4, 3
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
rem $4, $5
rem $4, 3
remu $4, $5
remu $4, 3
div $4, 3
divu $4, $5
divu $4, 3
ddiv $4, $5
ddiv $4, 3
ddivu $4, $5
ddivu $4, 3
drem $4, $5
drem $4, 3
dremu $4, $5
dremu $4, 3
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
addi $4, 3
addiu $4, 3
andi $4, 3
ori $4, 3
xori $4, 3
dmult $4, $5
daddi $4, 3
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
bgtl $4,$5,foo
bgel $4,$5,foo
bltl $4,$5,foo
blel $4,$5,foo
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
mfc0 $6,$5,0
mul $4,$6,$8
cache 31,0($5)
luxc1 $f8,$5($6)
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
sdxc1 $f2, $5($6)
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
add.ps $f0, $f2, $f4
cvt.ps.s $f0, $f2, $f4
pll.ps $f0, $f2, $f4
cfc1 $4, $0
mfc1 $4, $31
mtc2 $4, $5
sdc1 $f3, 0($5)
cvt.d.s $f1, $f3
cvt.s.d $f1, $f3
trunc.w.d $f1, $f3
trunc.l.d $f1, $f3
c.eq.d $f1, $f3
movz.d $f1, $f3, $4
mthc1 $4, $f3
sqrt.d $f1,$f3
lwxc1 $f1, $5($6)
ldxc1 $f1, $5($6)
madd.d $f1,$f3,$f5,$f7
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
c.eq.d $f1,$f2
mov.d $f1,$f2
mthc1 $4,$f1
ldc1 $f1,0($5)
round.l.s $f1,$f1
round.l.s $f0,$f1
ceil.w.d $f1,$f3
ceil.w.d $f1,$f2
sqrt.d $f1,$f2
add.ps $f1,$f2,$f4
ror $4,$5,3
rol $4,$4,3
ror $4,$5,0
rol $4,$5,0
ror $4,$4,$5
rol $4,$4,$4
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
nal
sdbbp 5
clz $4, $5
clo $4, $5
dclz $4, $5
bnezl $4, foo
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
beqzl $4, foo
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
ll $4, foo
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
bgtl $4,$0,foo
bgtl $0,$4,foo
bgtl $0,$0,foo
bgtl $4,$4,foo
bgel $4,$0,foo
bgel $0,$4,foo
bgel $0,$0,foo
bgel $4,$4,foo
bltl $4,$0,foo
bltl $0,$4,foo
bltl $0,$0,foo
bltl $4,$4,foo
blel $4,$0,foo
blel $0,$4,foo
blel $0,$0,foo
blel $4,$4,foo
bgtul $4,$0,foo
bgtul $0,$4,foo
bgtul $0,$0,foo
bgtul $4,$4,foo
bgeul $4,$0,foo
bgeul $0,$4,foo
bgeul $0,$0,foo
bgeul $4,$4,foo
bltul $4,$0,foo
bltul $0,$4,foo
bltul $0,$0,foo
bltul $4,$4,foo
bleul $4,$0,foo
bleul $0,$4,foo
bleul $0,$0,foo
bleul $4,$4,foo

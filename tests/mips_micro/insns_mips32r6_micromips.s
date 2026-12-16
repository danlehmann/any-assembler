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
bgezalc $4, foo
bgezc $4, foo
bgtzalc $6, foo
bgtzalc $9, foo
bgtzc $6, foo
bgtzc $9, foo
bitswap $4, $7
bitswap $7, $10
blezalc $6, foo
blezalc $9, foo
blezc $6, foo
blezc $9, foo
bltc $5, $7, foo
bltc $8, $10, foo
bltuc $5, $7, foo
bltuc $8, $10, foo
bltzalc $4, foo
bltzc $4, foo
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
jalr $5
jalr $8
jalr.hb $4, $6
jalr.hb $7, $9
jalrc $6
jalrc $9
jialc $6, 0x7fff
jialc $9, 1
jic $6, 100
jic $9, -1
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
mfc2 $9, $8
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
mtc2 $9, $8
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
syscall 1
teq $5, $7
teq $8, $10
teq $8, $10, 1
tge $5, $7
tge $8, $10
tge $8, $10, 1
tgeu $5, $7
tgeu $8, $10
tlbinv
tlbinvf
tlbp
tlbr
tlbwi
tlbwr
tlt $5, $7
tlt $5, $7, 0
tlt $8, $10
tlt $8, $10, 1
tltu $5, $7
tltu $8, $10
tne $5, $7
tne $5, $7, 1
tne $8, $10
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
subu $4, $5, 7
andi $4, $5, 0xffff
and $4, $5, 5
or $4, $5, 5
xor $4, $5, 0xffff
and $4, 5
slti $4, $5, -3
slt $4, $5, 7
sltu $4, $5, 7
sltu $4, $5, -1
lui $4, 0xffff
sll $4, $5, 31
sll $4, $5, $6
sll $4, 3
srl $4, 4
rotr $4, $5, 3
rotrv $4, $5, $6
sllv $4, $5, $6
nop
li $4, 0
li $4, 1
li $4, -1
li $4, 0xffff
li $4, 0xffffffff
li $4, -32768
li $4, 32768
neg $4, $5
negu $4, $5
not $4, $5
mul $4, $5, $6
div $4, $5, $6
div $zero, $5, $6
divu $4, $5, $6
lw $4, %lo(foo)($5)
lw $4, %hi(foo)($5)
lw $4, 0($0)
lw $4, 4
sw $4, 4
lw $4, ($5)
addiu $4, $5, %lo(foo)
addiu $4, $5, %lo(foo+4)
ori $4, $5, %lo(foo)
lui $4, %hi(foo)
lui $4, %hi(foo+0x8000)
lui $4, %hi(0x12348000)
lui $4, %higher(0x123456789abc)
la $4, 0x1234
la $4, ($5)
la $4, 8($5)
addu $4, $5
and $4, $5
sub $4, $5
sll $4, $5
mul $4, $5
div $4, $5
b foo
b 8
jal $4
jalr $4
jr.hb $4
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
divu $4, $5
slt $4, 3
sltu $4, 3
sgt $4, $5
sgtu $4, $5
addiu $4, 3
andi $4, 3
ori $4, 3
xori $4, 3
bltu $4,$0,foo
bgtu $0,$4,foo
jalr.hb $4,$6
rdhwr $6,$29
mfc0 $6,$5,0
mul $4,$6,$8
cache 31,0($5)
pref 0,8
seb $4,$5
lui $4,1
li.s $f1, 0.0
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
ceil.w.d $f1,$f2
sqrt.d $f1,$f2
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
jrc $4
jalrc $4
nal
sdbbp 5
clz $4, $5
clo $4, $5
li $4, 5
sigrie 5
eretnc
mfc0 $4, $12
mfc0 $4, $12, 2
mthc0 $4, $12
mfhc0 $4, $12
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
cache 1, 300($5)
ll $4, 255($5)
ll $4, -256($5)
ext $4, $5, 3, 4
ins $4, $5, 3, 4
ext $4, $5, 0, 32
ins $4, $5, 31, 1
bovc $4, $4, foo
bltu $0,$0,foo
and $4,$5,0xffffffff
or $4,$5,0xffffffff
nor $4,$5,0xfffffffe
sltu $4,$4,0xffffffff
li.d $4,0.0
addu $4,$5,0xffffffff
slt $4,$4,0xffffffff
div $4,$5,$0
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
li.s $f2, 0.0
li.d $4, 0.0
ldc1 $f1, 0($4)
sdc1 $f3, 0($4)
mfhc1 $4, $f3
abs.d $f1, $f2
cvt.d.s $f3, $f1
mov.d $f1, $f3
cvt.d.w $f3, $f1
jic $4, 0x8000
jic $4, 0xffff
jialc $4, 0x8000
li.s $4, -1
li.s $4, -2
li.s $f2, 0
li.s $f4, 0
li.s $4, 0
li.s $4, -256
li.s $5, 0
li.s $5, -1
li.s $5, -2
li.s $5, -256
li.s $31, 0
li.s $31, -1
li.s $31, -2
li.s $31, -256
li.d $4, 0
li.d $5, 0
subu $4, $5, -0xffffffff
subu $4, $4, -0xffffffff
subu $4, $5, -0xffff8000
subu $4, $4, -0xffff8000
subu $4, $5, -0xffff8001
subu $4, $4, -0xffff8001
subu $4, $5, -0x8000
subu $4, $4, -0x8000
subu $4, $5, -0x8001
subu $4, $4, -0x8001
subu $4, $5, 0x7fff
subu $4, $4, 0x7fff
subu $4, $5, 0x8000
subu $4, $4, 0x8000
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
jrc $0
jalr $0
jrc $at
jalr $at
jrc $2
jalr $2
jrc $3
jalr $3
jrc $5
jalr $6
jrc $7
jalr $7
jrc $8
jrc $16
jalr $16
jrc $17
jalr $17
jrc $18
jalr $18
jrc $25
jalr $25
jrc $28
jalr $28
jrc $29
jalr $29
jrc $30
jalr $30
jrc $31
jalr $31
jrc $zero
jalr $zero
jrc $sp
jalr $sp
jrc $gp
jalr $gp
jrc $ra
jalr $ra
jrc $s0
jalr $s0
jrc $s1
jalr $s1
jrc $v0
jalr $v0
jrc $a0
jalr $a0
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
sll16 $4,$5,-129
srl16 $4,$5,-129
sll16 $4,$4,-129
srl16 $4,$4,-129
sll16 $17,$5,-129
srl16 $17,$5,-129
sll16 $4,$17,-129
srl16 $4,$17,-129
sll16 $2,$5,-129
srl16 $2,$5,-129
sll16 $4,$2,-129
srl16 $4,$2,-129
addiusp -128
sll16 $4,$5,-128
srl16 $4,$5,-128
sll16 $4,$4,-128
srl16 $4,$4,-128
sll16 $17,$5,-128
srl16 $17,$5,-128
sll16 $4,$17,-128
srl16 $4,$17,-128
sll16 $2,$5,-128
srl16 $2,$5,-128
sll16 $4,$2,-128
srl16 $4,$2,-128
sll16 $4,$5,-65
srl16 $4,$5,-65
sll16 $4,$4,-65
srl16 $4,$4,-65
sll16 $17,$5,-65
srl16 $17,$5,-65
sll16 $4,$17,-65
srl16 $4,$17,-65
sll16 $2,$5,-65
srl16 $2,$5,-65
sll16 $4,$2,-65
srl16 $4,$2,-65
addiusp -64
sll16 $4,$5,-64
srl16 $4,$5,-64
sll16 $4,$4,-64
srl16 $4,$4,-64
sll16 $17,$5,-64
srl16 $17,$5,-64
sll16 $4,$17,-64
srl16 $4,$17,-64
sll16 $2,$5,-64
srl16 $2,$5,-64
sll16 $4,$2,-64
srl16 $4,$2,-64
sll16 $4,$5,-33
srl16 $4,$5,-33
sll16 $4,$4,-33
srl16 $4,$4,-33
sll16 $17,$5,-33
srl16 $17,$5,-33
sll16 $4,$17,-33
srl16 $4,$17,-33
sll16 $2,$5,-33
srl16 $2,$5,-33
sll16 $4,$2,-33
srl16 $4,$2,-33
addiusp -32
sll16 $4,$5,-32
srl16 $4,$5,-32
sll16 $4,$4,-32
srl16 $4,$4,-32
sll16 $17,$5,-32
srl16 $17,$5,-32
sll16 $4,$17,-32
srl16 $4,$17,-32
sll16 $2,$5,-32
srl16 $2,$5,-32
sll16 $4,$2,-32
srl16 $4,$2,-32
sll16 $4,$5,-17
srl16 $4,$5,-17
sll16 $4,$4,-17
srl16 $4,$4,-17
sll16 $17,$5,-17
srl16 $17,$5,-17
sll16 $4,$17,-17
srl16 $4,$17,-17
sll16 $2,$5,-17
srl16 $2,$5,-17
sll16 $4,$2,-17
srl16 $4,$2,-17
addiusp -16
sll16 $4,$5,-16
srl16 $4,$5,-16
sll16 $4,$4,-16
srl16 $4,$4,-16
sll16 $17,$5,-16
srl16 $17,$5,-16
sll16 $4,$17,-16
srl16 $4,$17,-16
sll16 $2,$5,-16
srl16 $2,$5,-16
sll16 $4,$2,-16
srl16 $4,$2,-16
sll16 $4,$5,-9
srl16 $4,$5,-9
sll16 $4,$4,-9
srl16 $4,$4,-9
sll16 $17,$5,-9
srl16 $17,$5,-9
sll16 $4,$17,-9
srl16 $4,$17,-9
sll16 $2,$5,-9
srl16 $2,$5,-9
sll16 $4,$2,-9
srl16 $4,$2,-9
addius5 $4,-8
sll16 $4,$5,-8
srl16 $4,$5,-8
sll16 $4,$4,-8
srl16 $4,$4,-8
addius5 $17,-8
sll16 $17,$5,-8
srl16 $17,$5,-8
sll16 $4,$17,-8
srl16 $4,$17,-8
addius5 $2,-8
sll16 $2,$5,-8
srl16 $2,$5,-8
sll16 $4,$2,-8
srl16 $4,$2,-8
addius5 $8,-8
addius5 $29,-8
addius5 $0,-8
addius5 $4,-5
sll16 $4,$5,-5
srl16 $4,$5,-5
sll16 $4,$4,-5
srl16 $4,$4,-5
addius5 $17,-5
sll16 $17,$5,-5
srl16 $17,$5,-5
sll16 $4,$17,-5
srl16 $4,$17,-5
addius5 $2,-5
sll16 $2,$5,-5
srl16 $2,$5,-5
sll16 $4,$2,-5
srl16 $4,$2,-5
addius5 $8,-5
addius5 $29,-5
addius5 $0,-5
addius5 $4,-4
sll16 $4,$5,-4
srl16 $4,$5,-4
sll16 $4,$4,-4
srl16 $4,$4,-4
addius5 $17,-4
sll16 $17,$5,-4
srl16 $17,$5,-4
sll16 $4,$17,-4
srl16 $4,$17,-4
addius5 $2,-4
sll16 $2,$5,-4
srl16 $2,$5,-4
sll16 $4,$2,-4
srl16 $4,$2,-4
addius5 $8,-4
addius5 $29,-4
addius5 $0,-4
addius5 $4,-3
sll16 $4,$5,-3
srl16 $4,$5,-3
sll16 $4,$4,-3
srl16 $4,$4,-3
addius5 $17,-3
sll16 $17,$5,-3
srl16 $17,$5,-3
sll16 $4,$17,-3
srl16 $4,$17,-3
addius5 $2,-3
sll16 $2,$5,-3
srl16 $2,$5,-3
sll16 $4,$2,-3
srl16 $4,$2,-3
addius5 $8,-3
addius5 $29,-3
addius5 $0,-3
addius5 $4,-2
sll16 $4,$5,-2
srl16 $4,$5,-2
sll16 $4,$4,-2
srl16 $4,$4,-2
addius5 $17,-2
sll16 $17,$5,-2
srl16 $17,$5,-2
sll16 $4,$17,-2
srl16 $4,$17,-2
addius5 $2,-2
sll16 $2,$5,-2
srl16 $2,$5,-2
sll16 $4,$2,-2
srl16 $4,$2,-2
addius5 $8,-2
addius5 $29,-2
addius5 $0,-2
addius5 $4,-1
addiur2 $4,$5,-1
addiur2 $4,$4,-1
sll16 $4,$5,-1
srl16 $4,$5,-1
sll16 $4,$4,-1
srl16 $4,$4,-1
addius5 $17,-1
addiur2 $17,$5,-1
addiur2 $4,$17,-1
sll16 $17,$5,-1
srl16 $17,$5,-1
sll16 $4,$17,-1
srl16 $4,$17,-1
addius5 $2,-1
addiur2 $2,$5,-1
addiur2 $4,$2,-1
sll16 $2,$5,-1
srl16 $2,$5,-1
sll16 $4,$2,-1
srl16 $4,$2,-1
addius5 $8,-1
addius5 $29,-1
addius5 $0,-1
break16 0
sdbbp16 0
addiur1sp $4,0
addius5 $4,0
sll16 $4,$5,0
srl16 $4,$5,0
sll16 $4,$4,0
srl16 $4,$4,0
addiur1sp $17,0
addius5 $17,0
sll16 $17,$5,0
srl16 $17,$5,0
sll16 $4,$17,0
srl16 $4,$17,0
addiur1sp $2,0
addius5 $2,0
sll16 $2,$5,0
srl16 $2,$5,0
sll16 $4,$2,0
srl16 $4,$2,0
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
sll16 $4,$5,9
srl16 $4,$5,9
sll16 $4,$4,9
srl16 $4,$4,9
sll16 $17,$5,9
srl16 $17,$5,9
sll16 $4,$17,9
srl16 $4,$17,9
sll16 $2,$5,9
srl16 $2,$5,9
sll16 $4,$2,9
srl16 $4,$2,9
addiusp 12
break16 12
sdbbp16 12
addiur1sp $4,12
addiur2 $4,$5,12
addiur2 $4,$4,12
sll16 $4,$5,12
srl16 $4,$5,12
sll16 $4,$4,12
srl16 $4,$4,12
addiur1sp $17,12
addiur2 $17,$5,12
addiur2 $4,$17,12
sll16 $17,$5,12
srl16 $17,$5,12
sll16 $4,$17,12
srl16 $4,$17,12
addiur1sp $2,12
addiur2 $2,$5,12
addiur2 $4,$2,12
sll16 $2,$5,12
srl16 $2,$5,12
sll16 $4,$2,12
srl16 $4,$2,12
break16 15
sdbbp16 15
andi16 $4,$5,15
sll16 $4,$5,15
srl16 $4,$5,15
andi16 $4,$4,15
sll16 $4,$4,15
srl16 $4,$4,15
andi16 $17,$5,15
sll16 $17,$5,15
srl16 $17,$5,15
andi16 $4,$17,15
sll16 $4,$17,15
srl16 $4,$17,15
andi16 $2,$5,15
sll16 $2,$5,15
srl16 $2,$5,15
andi16 $4,$2,15
sll16 $4,$2,15
srl16 $4,$2,15
addiusp 16
addiur1sp $4,16
addiur2 $4,$5,16
addiur2 $4,$4,16
andi16 $4,$5,16
sll16 $4,$5,16
srl16 $4,$5,16
andi16 $4,$4,16
sll16 $4,$4,16
srl16 $4,$4,16
addiur1sp $17,16
addiur2 $17,$5,16
addiur2 $4,$17,16
andi16 $17,$5,16
sll16 $17,$5,16
srl16 $17,$5,16
andi16 $4,$17,16
sll16 $4,$17,16
srl16 $4,$17,16
addiur1sp $2,16
addiur2 $2,$5,16
addiur2 $4,$2,16
andi16 $2,$5,16
sll16 $2,$5,16
srl16 $2,$5,16
andi16 $4,$2,16
sll16 $4,$2,16
srl16 $4,$2,16
sll16 $4,$5,17
srl16 $4,$5,17
sll16 $4,$4,17
srl16 $4,$4,17
sll16 $17,$5,17
srl16 $17,$5,17
sll16 $4,$17,17
srl16 $4,$17,17
sll16 $2,$5,17
srl16 $2,$5,17
sll16 $4,$2,17
srl16 $4,$2,17
addiusp 24
addiur1sp $4,24
addiur2 $4,$5,24
addiur2 $4,$4,24
sll16 $4,$5,24
srl16 $4,$5,24
sll16 $4,$4,24
srl16 $4,$4,24
addiur1sp $17,24
addiur2 $17,$5,24
addiur2 $4,$17,24
sll16 $17,$5,24
srl16 $17,$5,24
sll16 $4,$17,24
srl16 $4,$17,24
addiur1sp $2,24
addiur2 $2,$5,24
addiur2 $4,$2,24
sll16 $2,$5,24
srl16 $2,$5,24
sll16 $4,$2,24
srl16 $4,$2,24
andi16 $4,$5,31
sll16 $4,$5,31
srl16 $4,$5,31
andi16 $4,$4,31
sll16 $4,$4,31
srl16 $4,$4,31
andi16 $17,$5,31
sll16 $17,$5,31
srl16 $17,$5,31
andi16 $4,$17,31
sll16 $4,$17,31
srl16 $4,$17,31
andi16 $2,$5,31
sll16 $2,$5,31
srl16 $2,$5,31
andi16 $4,$2,31
sll16 $4,$2,31
srl16 $4,$2,31
addiusp 32
addiur1sp $4,32
andi16 $4,$5,32
sll16 $4,$5,32
srl16 $4,$5,32
andi16 $4,$4,32
sll16 $4,$4,32
srl16 $4,$4,32
addiur1sp $17,32
andi16 $17,$5,32
sll16 $17,$5,32
srl16 $17,$5,32
andi16 $4,$17,32
sll16 $4,$17,32
srl16 $4,$17,32
addiur1sp $2,32
andi16 $2,$5,32
sll16 $2,$5,32
srl16 $2,$5,32
andi16 $4,$2,32
sll16 $4,$2,32
srl16 $4,$2,32
sll16 $4,$5,33
srl16 $4,$5,33
sll16 $4,$4,33
srl16 $4,$4,33
sll16 $17,$5,33
srl16 $17,$5,33
sll16 $4,$17,33
srl16 $4,$17,33
sll16 $2,$5,33
srl16 $2,$5,33
sll16 $4,$2,33
srl16 $4,$2,33
andi16 $4,$5,63
sll16 $4,$5,63
srl16 $4,$5,63
andi16 $4,$4,63
sll16 $4,$4,63
srl16 $4,$4,63
andi16 $17,$5,63
sll16 $17,$5,63
srl16 $17,$5,63
andi16 $4,$17,63
sll16 $4,$17,63
srl16 $4,$17,63
andi16 $2,$5,63
sll16 $2,$5,63
srl16 $2,$5,63
andi16 $4,$2,63
sll16 $4,$2,63
srl16 $4,$2,63
addiusp 64
addiur1sp $4,64
andi16 $4,$5,64
sll16 $4,$5,64
srl16 $4,$5,64
andi16 $4,$4,64
sll16 $4,$4,64
srl16 $4,$4,64
addiur1sp $17,64
andi16 $17,$5,64
sll16 $17,$5,64
srl16 $17,$5,64
andi16 $4,$17,64
sll16 $4,$17,64
srl16 $4,$17,64
addiur1sp $2,64
andi16 $2,$5,64
sll16 $2,$5,64
srl16 $2,$5,64
andi16 $4,$2,64
sll16 $4,$2,64
srl16 $4,$2,64
sll16 $4,$5,65
srl16 $4,$5,65
sll16 $4,$4,65
srl16 $4,$4,65
sll16 $17,$5,65
srl16 $17,$5,65
sll16 $4,$17,65
srl16 $4,$17,65
sll16 $2,$5,65
srl16 $2,$5,65
sll16 $4,$2,65
srl16 $4,$2,65
sll16 $4,$5,126
srl16 $4,$5,126
sll16 $4,$4,126
srl16 $4,$4,126
sll16 $17,$5,126
srl16 $17,$5,126
sll16 $4,$17,126
srl16 $4,$17,126
sll16 $2,$5,126
srl16 $2,$5,126
sll16 $4,$2,126
srl16 $4,$2,126
sll16 $4,$5,127
srl16 $4,$5,127
sll16 $4,$4,127
srl16 $4,$4,127
sll16 $17,$5,127
srl16 $17,$5,127
sll16 $4,$17,127
srl16 $4,$17,127
sll16 $2,$5,127
srl16 $2,$5,127
sll16 $4,$2,127
srl16 $4,$2,127
addiusp 128
addiur1sp $4,128
andi16 $4,$5,128
sll16 $4,$5,128
srl16 $4,$5,128
andi16 $4,$4,128
sll16 $4,$4,128
srl16 $4,$4,128
addiur1sp $17,128
andi16 $17,$5,128
sll16 $17,$5,128
srl16 $17,$5,128
andi16 $4,$17,128
sll16 $4,$17,128
srl16 $4,$17,128
addiur1sp $2,128
andi16 $2,$5,128
sll16 $2,$5,128
srl16 $2,$5,128
andi16 $4,$2,128
sll16 $4,$2,128
srl16 $4,$2,128
sll16 $4,$5,129
srl16 $4,$5,129
sll16 $4,$4,129
srl16 $4,$4,129
sll16 $17,$5,129
srl16 $17,$5,129
sll16 $4,$17,129
srl16 $4,$17,129
sll16 $2,$5,129
srl16 $2,$5,129
sll16 $4,$2,129
srl16 $4,$2,129
andi16 $4,$5,255
sll16 $4,$5,255
srl16 $4,$5,255
andi16 $4,$4,255
sll16 $4,$4,255
srl16 $4,$4,255
andi16 $17,$5,255
sll16 $17,$5,255
srl16 $17,$5,255
andi16 $4,$17,255
sll16 $4,$17,255
srl16 $4,$17,255
andi16 $2,$5,255
sll16 $2,$5,255
srl16 $2,$5,255
andi16 $4,$2,255
sll16 $4,$2,255
srl16 $4,$2,255
addiusp 256
sll16 $4,$5,256
srl16 $4,$5,256
sll16 $4,$4,256
srl16 $4,$4,256
sll16 $17,$5,256
srl16 $17,$5,256
sll16 $4,$17,256
srl16 $4,$17,256
sll16 $2,$5,256
srl16 $2,$5,256
sll16 $4,$2,256
srl16 $4,$2,256
sll16 $4,$5,511
srl16 $4,$5,511
sll16 $4,$4,511
srl16 $4,$4,511
sll16 $17,$5,511
srl16 $17,$5,511
sll16 $4,$17,511
srl16 $4,$17,511
sll16 $2,$5,511
srl16 $2,$5,511
sll16 $4,$2,511
srl16 $4,$2,511
addiusp 512
sll16 $4,$5,512
srl16 $4,$5,512
sll16 $4,$4,512
srl16 $4,$4,512
sll16 $17,$5,512
srl16 $17,$5,512
sll16 $4,$17,512
srl16 $4,$17,512
sll16 $2,$5,512
srl16 $2,$5,512
sll16 $4,$2,512
srl16 $4,$2,512
sll16 $4,$5,1023
srl16 $4,$5,1023
sll16 $4,$4,1023
srl16 $4,$4,1023
sll16 $17,$5,1023
srl16 $17,$5,1023
sll16 $4,$17,1023
srl16 $4,$17,1023
sll16 $2,$5,1023
srl16 $2,$5,1023
sll16 $4,$2,1023
srl16 $4,$2,1023
addiusp 1024
sll16 $4,$5,1024
srl16 $4,$5,1024
sll16 $4,$4,1024
srl16 $4,$4,1024
sll16 $17,$5,1024
srl16 $17,$5,1024
sll16 $4,$17,1024
srl16 $4,$17,1024
sll16 $2,$5,1024
srl16 $2,$5,1024
sll16 $4,$2,1024
srl16 $4,$2,1024
sll16 $4,$5,1025
srl16 $4,$5,1025
sll16 $4,$4,1025
srl16 $4,$4,1025
sll16 $17,$5,1025
srl16 $17,$5,1025
sll16 $4,$17,1025
srl16 $4,$17,1025
sll16 $2,$5,1025
srl16 $2,$5,1025
sll16 $4,$2,1025
srl16 $4,$2,1025
sll16 $4,$5,4095
srl16 $4,$5,4095
sll16 $4,$4,4095
srl16 $4,$4,4095
sll16 $17,$5,4095
srl16 $17,$5,4095
sll16 $4,$17,4095
srl16 $4,$17,4095
sll16 $2,$5,4095
srl16 $2,$5,4095
sll16 $4,$2,4095
srl16 $4,$2,4095
sll16 $4,$5,4096
srl16 $4,$5,4096
sll16 $4,$4,4096
srl16 $4,$4,4096
sll16 $17,$5,4096
srl16 $17,$5,4096
sll16 $4,$17,4096
srl16 $4,$17,4096
sll16 $2,$5,4096
srl16 $2,$5,4096
sll16 $4,$2,4096
srl16 $4,$2,4096
sll16 $4,$5,32767
srl16 $4,$5,32767
sll16 $4,$4,32767
srl16 $4,$4,32767
sll16 $17,$5,32767
srl16 $17,$5,32767
sll16 $4,$17,32767
srl16 $4,$17,32767
sll16 $2,$5,32767
srl16 $2,$5,32767
sll16 $4,$2,32767
srl16 $4,$2,32767
andi16 $4,$5,32768
sll16 $4,$5,32768
srl16 $4,$5,32768
andi16 $4,$4,32768
sll16 $4,$4,32768
srl16 $4,$4,32768
andi16 $17,$5,32768
sll16 $17,$5,32768
srl16 $17,$5,32768
andi16 $4,$17,32768
sll16 $4,$17,32768
srl16 $4,$17,32768
andi16 $2,$5,32768
sll16 $2,$5,32768
srl16 $2,$5,32768
andi16 $4,$2,32768
sll16 $4,$2,32768
srl16 $4,$2,32768
andi16 $4,$5,65535
sll16 $4,$5,65535
srl16 $4,$5,65535
andi16 $4,$4,65535
sll16 $4,$4,65535
srl16 $4,$4,65535
andi16 $17,$5,65535
sll16 $17,$5,65535
srl16 $17,$5,65535
andi16 $4,$17,65535
sll16 $4,$17,65535
srl16 $4,$17,65535
andi16 $2,$5,65535
sll16 $2,$5,65535
srl16 $2,$5,65535
andi16 $4,$2,65535
sll16 $4,$2,65535
srl16 $4,$2,65535
sll16 $4,$5,65536
srl16 $4,$5,65536
sll16 $4,$4,65536
srl16 $4,$4,65536
sll16 $17,$5,65536
srl16 $17,$5,65536
sll16 $4,$17,65536
srl16 $4,$17,65536
sll16 $2,$5,65536
srl16 $2,$5,65536
sll16 $4,$2,65536
srl16 $4,$2,65536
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
b bar
bal bar
jal bar
b foo+2
bal foo+2
jal foo+2
b foo-2
bal foo-2
jal foo-2
b bar-4
bal bar-4
jal bar-4
b16 0
b 0
bal 0
jal 0
beqz16 $4,0
beqz16 $17,0
bnez16 $4,0
bnez16 $17,0
b16 2
b 2
bal 2
jal 2
beqz16 $4,2
beqz16 $17,2
bnez16 $4,2
bnez16 $17,2
b16 -2
b -2
bal -2
jal -2
beqz16 $4,-2
beqz16 $17,-2
bnez16 $4,-2
bnez16 $17,-2
b16 4
b 4
bal 4
jal 4
beqz16 $4,4
beqz16 $17,4
bnez16 $4,4
bnez16 $17,4
b16 126
b 126
bal 126
jal 126
beqz16 $4,126
beqz16 $17,126
bnez16 $4,126
bnez16 $17,126
b16 128
b 128
bal 128
jal 128
b16 -128
b -128
bal -128
jal -128
beqz16 $4,-128
beqz16 $17,-128
bnez16 $4,-128
bnez16 $17,-128
b16 -130
b -130
bal -130
jal -130
b16 1022
b 1022
bal 1022
jal 1022
b16 1024
b 1024
bal 1024
jal 1024
b16 -1024
b -1024
bal -1024
jal -1024
b16 -1026
b -1026
bal -1026
jal -1026
b16 0x10000
bal 0x10000
jal 0x10000
b16 1
b 1
bal 1
jal 1
b16 3
b 3
bal 3
jal 3
b16 .
b .
bal .
jal .
b16 .+2
b .+2
bal .+2
jal .+2
b16 .-2
b .-2
bal .-2
jal .-2
b16 .+4
b .+4
bal .+4
jal .+4
b16 .+128
b .+128
bal .+128
jal .+128
b16 .-128
b .-128
bal .-128
jal .-128
b16 .+1024
b .+1024
bal .+1024
jal .+1024
b .-1024
bal .-1024
jal .-1024
bgtu $0,$5,foo
bgtu $0,$5,bar
break 1
sdbbp 1
li $4,5
li $4,-1
li $4,0x8000
lui $4,%hi(foo)
addiu $4,$4,%lo(foo)
ori $4,$4,%lo(foo)
not $4,$5
div $4,$5
div $4,$5,$6
mul $4,$5,$6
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
addiupc $4, 8
addiupc $4, -0x100
ceil.w.d $f2, $f4
floor.w.d $f2, $f4
round.w.d $f2, $f4
trunc.w.d $f2, $f4
ceil.w.s $f2, $f4
floor.w.s $f2, $f4
round.w.s $f2, $f4
trunc.w.s $f2, $f4
jrcaddiusp 16
jrcaddiusp 124
move16 $4, $5
move16 $16, $31
sdc2 $4, -8($5)
lwc2 $4, 0x3ff($5)
pref 1, 0x7ff($5)
pref 1, -0x800($5)
cache 1, 0x7ff($5)
bovc $4, $5, 8
beqzc $4, 0x3ffffc
bnezc $4, -0x400000
jic $4, -0x8000
bc1eqzc $f2, foo
bc1nezc $f2, foo
bc2eqzc $2, foo
bc2nezc $2, foo
cfc2 $4, $5
ctc2 $4, $5
wait 3
rdpgpr $4, $5
wrpgpr $4, $5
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
bgtu $0, 0, foo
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
seq $4, $0, 1
seq $0, $0, 1
sne $4, $0, 1
sne $0, $0, 1
bgtu $0, 1, foo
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
seq $4, $0, -1
seq $0, $0, -1
sne $4, $0, -1
sne $0, $0, -1
bgtu $0, -1, foo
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
seq $4, $0, 2
seq $0, $0, 2
sne $4, $0, 2
sne $0, $0, 2
bgtu $0, 2, foo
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
seq $4, $0, 32767
seq $0, $0, 32767
sne $4, $0, 32767
sne $0, $0, 32767
bgtu $0, 32767, foo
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
seq $4, $0, 32768
seq $0, $0, 32768
sne $4, $0, 32768
sne $0, $0, 32768
bgtu $0, 32768, foo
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
seq $4, $0, 65535
seq $0, $0, 65535
sne $4, $0, 65535
sne $0, $0, 65535
bgtu $0, 65535, foo
li $4, 65535
li $0, 65535
seq $4, $0, 65536
seq $0, $0, 65536
sne $4, $0, 65536
sne $0, $0, 65536
seq $4, $0, 2147483647
seq $0, $0, 2147483647
sne $4, $0, 2147483647
sne $0, $0, 2147483647
seq $4, $0, 2147483648
seq $0, $0, 2147483648
sne $4, $0, 2147483648
sne $0, $0, 2147483648
seq $4, $0, 2147483649
seq $0, $0, 2147483649
sne $4, $0, 2147483649
sne $0, $0, 2147483649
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
seq $4, $0, 4294967294
seq $0, $0, 4294967294
sne $4, $0, 4294967294
sne $0, $0, 4294967294
bgtu $0, 4294967294, foo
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
seq $4, $0, 4294967295
seq $0, $0, 4294967295
sne $4, $0, 4294967295
sne $0, $0, 4294967295
bgtu $0, 4294967295, foo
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
seq $4, $0, 4886718345
seq $0, $0, 4886718345
sne $4, $0, 4886718345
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
seq $4, $0, -32768
seq $0, $0, -32768
sne $4, $0, -32768
sne $0, $0, -32768
bgtu $0, -32768, foo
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
subu $4, $5, -32769
subu $4, $4, -32769
subu $0, $5, -32769
subu $4, $0, -32769
subu $1, $5, -32769
subu $4, $1, -32769
subu $0, $0, -32769
subu $4, -32769
seq $4, $0, -32769
seq $0, $0, -32769
sne $4, $0, -32769
sne $0, $0, -32769
seq $4, $0, -2147483648
seq $0, $0, -2147483648
sne $4, $0, -2147483648
sne $0, $0, -2147483648
seq $4, $0, -2147483649
seq $0, $0, -2147483649
sne $4, $0, -2147483649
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
seq $4, $0, 18446744073709551615
seq $0, $0, 18446744073709551615
sne $4, $0, 18446744073709551615
sne $0, $0, 18446744073709551615
bgtu $0, 18446744073709551615, foo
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
neg $0, $5
negu $0, $5
not $0, $5

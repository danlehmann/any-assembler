and $4,$5,0xffffffff
or $4,$5,0xffffffff
xor $4,$5,0x80000000
nor $4,$5,0xfffffffe
sltu $4,$4,0xffffffff
sge $4,$5,0xffffffff
sgtu $4,$5,0xffffffff
blt $4,0xffffffff,foo
bgeu $4,0x80000000,foo
bleul $4,0x80000000,foo
ddivu $4,$5,0xffffffff
ddiv $4,$5,0x80000000
li.s $4,1.0
li.d $4,1.0
li.d $4,0.0
li.s $f2,1.0
li.d $f3,0.5
li.d $f2,0.0
li.d $f2,-1
li.s $f2,1e300
li.s $f2,0.1
beqzc $0,foo
bnezc $0,foo
bgezc $0,foo
blezc $0,foo
bgtzc $0,foo
bltzc $0,foo
addu $4,$5,0xffffffff
add $4,$5,0xffffffff
slt $4,$4,0xffffffff
sltu $4,$4,0xffffffff
seq $4,$5,0xffffffff
rem $4,$5,0xffffffff
div $4,$5,$0
div $4,$5,0
rem $0,$5,$6
remu $0,$5,$6
drem $0,$5,$6
drem $4,$5,$0
ddiv $0,$6
ddivu $0,$6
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
daddiu $4,$4,%higher(0x0000900000000000)
lui $4,%highest(0x1234567890abcdef)
daddiu $4,$4,%higher(0x1234567890abcdef)
lui $4,%hi(0x12348000)
lw $4,%lo(0x8000)($5)
ori $4,$4,%lo(%hi(foo))
add.d $f1,$f3,$f5
ldc1 $f1,0($4)
neg $4
negu $4
not $4
dneg $4
dnegu $4
dmulo $4,$5,$6
dmulou $4,$5,$6
dmul $4,$5,7
beql $4,5,foo
bnel $4,5,foo
beql $4,0x12345,foo
drol $4,$5,3
dror $4,$5,3
drol $4,$5,$6
jr.hb $4
jalr.hb $4
dmfc0 $4,$5,1
dmtc0 $4,$5,1
dror $4,$5,40
drol $4,$5,40
drol $4,$5,32
dror $4,$5,$6
drol $4,$5,0
rol $4,$5,$4
neg $4,$5
dmulo $4,$4,$6
li.s $4, 1.0
li.s $f2, 1.0
li.s $f2, 0.0
li.s $f2, -0.0
li.s $f2, 1.5
li.s $f2, 1e300
li.s $f3, 2.0
li.d $f2, 1.0
li.d $f3, 0.5
li.d $f2, 0.0
li.d $f2, -1
li.d $4, 1.0
li.d $4, 0.0
li.d $f2, -0.0
li.d $f2, 0.1
li.d $f2, 3.0
li.d $5, 1.0
ldc1 $f1, 0($4)
sdc1 $f3, 0($4)
mthc1 $4, $f3
mfhc1 $4, $f3
add.d $f1, $f2, $f4
abs.d $f1, $f2
cvt.s.d $f1, $f3
cvt.d.s $f3, $f1
c.eq.d $f1, $f2
mov.d $f1, $f3
cvt.d.w $f3, $f1
trunc.w.d $f1, $f3
ldxc1 $f1, $4($5)
madd.d $f1, $f2, $f4, $f6
lwc1 $f2, 32768($5)
l.s $f2, 32768($5)
l.d $f2, 32768($5)
ldc1 $f2, 32768($5)
lwc2 $4, 32768($5)
lw $4, 32768($4)
lw $4, 32768($5)
lw $4, 32768
sw $4, 32768($4)
swc1 $f2, 40000($5)
jic $4, 0x8000
jic $4, 0xffff
jic $4, 0x10000
jic $4, -0x8001
jialc $4, 0x8000
li.s $4, -1
li.s $4, -2
li.s $4, 0x7fffffff
li $5, foo-bar

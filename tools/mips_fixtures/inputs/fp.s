li.s $f0, 1.5
li.s $f1, 0.0
li.s $f2, -1.0
li.s $f2, 3.14159
li.d $f0, 1.5
li.d $f2, 0.0
li.d $f2, 3.14159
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
movf $4, $5
movf.s $f0, $f2, $fcc2
movt.d $f0, $f2
movn.s $f0, $f2, $4
bc1t foo
bc1f $fcc3, foo
bc1tl foo
madd.s $f0, $f2, $f4, $f6
msub.d $f0, $f2, $f4, $f6
lwxc1 $f0, $5($6)
sdxc1 $f2, $5($6)
l.s $f0, 4($5)
s.d $f2, foo
l.d $f2, 0($5)
mfc1 $4, $f31
cfc1 $4, $31
ctc1 $4, $f31
ctc1 $4, $31
cfc1 $4, $fcsr
abs.s $f0, $f2
neg.d $f0, $f2
sqrt.d $f2, $f4
round.w.s $f0, $f1
recip.d $f0, $f2
add.ps $f0, $f2, $f4
cvt.ps.s $f0, $f2, $f4
pll.ps $f0, $f2, $f4
alnv.ps $f0, $f2, $f4, $5

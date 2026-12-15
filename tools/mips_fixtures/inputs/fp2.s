cfc1 $4, $f31
cfc1 $4, $31
cfc1 $4, $fcsr
ctc1 $4, $31
ctc1 $4, $f31
cfc1 $4, $0
mfc1 $4, $31
mfc1 $4, $f31
mfc1 $f4, $f3
mfc0 $4, $f3
mtc2 $4, $5
ldc1 $f1, 0($5)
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

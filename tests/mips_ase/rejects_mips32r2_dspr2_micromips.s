addq.ph $32, $5, $6
addq_s.ph $ac1, $5, $6
addq_s.w $4, $32, $6
addsc $4, $ac1, $6
addu.qb $4, $5, $32
addu_s.qb $4, $5, $ac1
addwc $4, $5
modsub $4, $5, $6, 1
subq_s.ph $32, $5, $6
subq_s.w $ac1, $5, $6
subu.qb $4, $32, $6
subu_s.qb $4, $ac1, $6
mul.ph $4, $5, $32
mul_s.ph $4, $5, $ac1
mulq_rs.ph $4, $5
mulq_s.ph $4, $5, $6, 1
mulq_rs.w $32, $5, $6
muleq_s.w.phl $ac1, $5, $6
muleq_s.w.phr $4, $32, $6
muleu_s.ph.qbl $4, $ac1, $6
muleu_s.ph.qbr $4, $5, $32
pick.ph $4, $5, $ac1
pick.qb $4, $5
packrl.ph $4, $5, $6, 1
precrq.ph.w $32, $5, $6
precrq_rs.ph.w $ac1, $5, $6
precrqu_s.qb.ph $4, $32, $6
precr.qb.ph $4, $ac1, $6
precr_sra.ph.w $4, $5, 32
precr_sra_r.ph.w $4, $32, 1
shllv.ph $32, $5, $6
shllv.qb $ac1, $5, $6
shllv_s.ph $4, $32, $6
shllv_s.w $4, $ac1, $6
shrav.ph $4, $5, $32
shrav.qb $4, $5, $ac1
shrav_r.ph $4, $5
shrav_r.qb $4, $5, $6, 1
shrlv.qb $32, $5, $6
shrlv.ph $ac1, $5, $6
shll.ph $4, $32, 1
shll.qb $32, $5, 1
shll.qb $4, $5
shll_s.ph $4, $5, foo
shll_s.w $4, $5, -1
shra.ph $4, $ac1, 1
shra.qb $ac1, $5, 1
shra.qb $4, $5, 1, 1
shra_r.ph $4, $5, %lo(foo)
shra_r.qb $4, $5, 9
shra_r.w $4, $5, 32
shrl.qb $4, $32, 1
shrl.ph $32, $5, 1
shrl.ph $4, $5
addqh.ph $4, $5, $6, 1
addqh.w $32, $5, $6
addqh_r.w $ac1, $5, $6
adduh.qb $4, $32, $6
adduh_r.qb $4, $ac1, $6
addu.ph $4, $5, $32
addu_s.ph $4, $5, $ac1
subqh.ph $4, $5
subqh_r.ph $4, $5, $6, 1
subqh_r.w $32, $5, $6
subuh.qb $ac1, $5, $6
subuh_r.qb $4, $32, $6
subu.ph $4, $ac1, $6
subu_s.ph $4, $5, $32
cmpgu.eq.qb $4, $5, $ac1
cmpgu.lt.qb $4, $5
cmpgu.le.qb $4, $5, $6, 1
cmpgdu.lt.qb $32, $5, $6
cmpgdu.le.qb $ac1, $5, $6
cmp.eq.ph $4, $32
cmp.lt.ph $4, $5, 1
cmpu.eq.qb $4, $32
cmpu.lt.qb $4, $5, 1
absq_s.ph $4, $32
absq_s.qb $4, $5, 1
bitrev $4, $32
preceq.w.phl $4, $5, 1
precequ.ph.qbl $4, $32
precequ.ph.qbla $4, $5, 1
precequ.ph.qbra $4, $32
preceu.ph.qbl $4, $5, 1
preceu.ph.qbr $4, $32
preceu.ph.qbra $4, $5, 1
replv.ph $4, $32
replv.qb $4, $5, 1
repl.ph $4, 512
repl.qb $4, -1
dpa.w.ph $lo, $5, $6
dps.w.ph $hi, $5, $6
dpaq_s.w.ph $4, $5, $6
dpaq_sa.l.w $ac4, $5, $6
dpaq_sa.l.w $ac1, $5, $6, 1
dpau.h.qbl $ac1, $5
dpau.h.qbr $ac1, $5, $ac1
dpsq_s.w.ph $ac1, $5, $32
dpsq_sa.l.w $ac1, $ac1, $6
dpsu.h.qbl $ac1, $32, $6
dpsu.h.qbr $lo, $5, $6
dpax.w.ph $hi, $5, $6
dpsx.w.ph $4, $5, $6
dpaqx_s.w.ph $ac4, $5, $6
dpaqx_s.w.ph $ac1, $5, $6, 1
dpaqx_sa.w.ph $ac1, $5
dpsqx_s.w.ph $ac1, $5, $ac1
dpsqx_sa.w.ph $ac1, $5, $32
madd $ac1, $ac1, $6
maddu $ac1, $32, $6
msub $lo, $5, $6
msubu $hi, $5, $6
mult $4, $5, $6
multu $ac4, $5, $6
multu $ac1, $5, $6, 1
maq_s.w.phl $ac1, $5
maq_s.w.phr $ac1, $5, $ac1
maq_sa.w.phl $ac1, $5, $32
maq_sa.w.phr $ac1, $ac1, $6
mulsa.w.ph $ac1, $32, $6
mulsaq_s.w.ph $lo, $5, $6
extp $4, $ac4, 1
extp $4, $ac1
extpdp $4, $ac1, -1
extr.w $4, $4, 1
extr.w $4, $ac1, 1, 1
extr_r.w $4, $ac1, 33
extr_rs.w $4, $hi, 1
extr_s.h $32, $ac1, 1
extr_s.h $4, $ac1, foo
extpv $4, $lo, $6
extpdpv $4, $hi, $6
extrv.w $4, $4, $6
extrv_r.w $4, $ac4, $6
extrv_rs.w $ac1, $ac1, $6
extrv_s.h $32, $ac1, $6
extrv_s.h $4, $ac1, $6, 1
mflo $ac1, $ac1
mthi $4, $4
mtlo $4, $lo
mthlip $4, $ac1, 1
shilo $ac1
shilov $ac1, $5, 1
lhx $ac1, $5($6)
lwx $4, $5
append $4, $5, -1
prepend $4, $ac1, 1
balign $ac1, $5, 1
balign $4, $5, 1, 1
rddsp $4, 1, 1
wrdsp $4, 1025

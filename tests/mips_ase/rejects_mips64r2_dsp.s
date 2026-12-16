addq.ph $32, $5, $6
addq_s.w $32, $5, $6
addu.qb $32, $5, $6
addwc $32, $5, $6
subq.ph $32, $5, $6
subq_s.w $32, $5, $6
subu_s.qb $32, $5, $6
mul.ph $32, $5, $6
mul.ph $4, $5, $zero
mul_s.ph $zero, $5, $6
mul_s.ph $4, $5, $31
mulq_rs.ph $4, $5, $32
mulq_s.ph $4, $2, $6
mulq_s.ph $0, $0, $0
mulq_s.w $4, $0, $6
mulq_s.w $4, $5, $32
mulq_rs.w $32, $5, $6
mulq_rs.w $4, $5, $zero
muleq_s.w.phl $4, $5
muleu_s.ph.qbl $4, $5
pick.ph $4, $5
packrl.ph $4, $5
precrq.ph.w $4, $5
precrqu_s.qb.ph $4, $5
precr.qb.ph $4, $at, $6
precr.qb.ph $31, $31, $31
precr_sra.ph.w $4, $2, 1
precr_sra.ph.w $31, $31, 1
precr_sra_r.ph.w $4, $2, 1
precr_sra_r.ph.w $31, $31, 1
shllv.qb $4, $5, $32
shllv_s.w $4, $5, $32
shrav.qb $31, $5, $6
shrav.qb $4, $5, $1
shrav_r.ph $4, $32, $6
shrav_r.qb $4, $0, $6
shrav_r.qb $4, $5, $32
shrlv.qb $32, $5, $6
shrlv.ph $32, $5, $6
shrlv.ph $4, $5, $zero
shll.ph $4, $5, 17
shll_s.ph $32, $5, 1
shll_s.w $4, $5, -1
shra.ph $4, $5, 1, 1
shra.qb $4, $zero, 1
shra.qb $4, $5, 1, 1
shra_r.qb $31, $5, 1
shra_r.qb $4, $5, 7
shra_r.w $4, $5, 32
shrl.qb $4, $5
shrl.ph $4, $at, 1
shrl.ph $4, $5
addqh.ph $4, $at, $6
addqh.ph $31, $31, $31
addqh_r.ph $4, $2, $6
addqh_r.ph $0, $0, $0
addqh.w $4, $0, $6
addqh.w $4, $5, $32
addqh_r.w $32, $5, $6
addqh_r.w $4, $5, $zero
adduh.qb $zero, $5, $6
adduh.qb $4, $5, $31
adduh_r.qb $31, $5, $6
adduh_r.qb $4, $5, $1
addu.ph $1, $5, $6
addu.ph $4, $ac1, $6
addu_s.ph $4, $5, $6
addu_s.ph $4, $ra, $6
addu_s.ph $4, $5
subqh.ph $4, $at, $6
subqh.ph $31, $31, $31
subqh_r.ph $4, $2, $6
subqh_r.ph $0, $0, $0
subqh.w $4, $0, $6
subqh.w $4, $5, $32
subqh_r.w $32, $5, $6
subqh_r.w $4, $5, $zero
subuh.qb $zero, $5, $6
subuh.qb $4, $5, $31
subuh_r.qb $31, $5, $6
subuh_r.qb $4, $5, $1
subu.ph $1, $5, $6
subu.ph $4, $ac1, $6
subu_s.ph $4, $5, $6
subu_s.ph $4, $ra, $6
subu_s.ph $4, $5
cmpgu.lt.qb $4, $5
cmpgdu.eq.qb $zero, $5, $6
cmpgdu.eq.qb $4, $5, $31
cmpgdu.lt.qb $31, $5, $6
cmpgdu.lt.qb $4, $5, $1
cmpgdu.le.qb $1, $5, $6
cmpgdu.le.qb $4, $ac1, $6
cmp.eq.ph $32, $5
cmp.le.ph $4
cmpu.le.qb $4, $32
absq_s.qb $zero, $5
absq_s.qb $4, $4
preceq.w.phl $ac1, $5
precequ.ph.qbl $4, $5, 1
precequ.ph.qbra $4, $ac1
preceu.ph.qbr $ac1, $5
raddu.w.qb $4, $5, 1
insv $4, $ac1
repl.qb $4, foo
dpa.w.ph $ac1, $at, $6
dpa.w.ph $ac1, $31, $31
dps.w.ph $ac1, $at, $6
dps.w.ph $ac1, $31, $31
dpaq_sa.l.w $hi, $5, $6
dpau.h.qbl $ac1, $5
dpsq_s.w.ph $ac1, $32, $6
dpsu.h.qbl $ac4, $5, $6
dpsu.h.qbr $ac1, $5, $32
dpax.w.ph $ac1, $at, $6
dpax.w.ph $ac1, $31, $31
dpsx.w.ph $ac1, $at, $6
dpsx.w.ph $ac1, $31, $31
dpaqx_s.w.ph $ac1, $at, $6
dpaqx_s.w.ph $ac1, $31, $31
dpaqx_sa.w.ph $ac1, $at, $6
dpaqx_sa.w.ph $ac1, $31, $31
dpsqx_s.w.ph $ac1, $at, $6
dpsqx_s.w.ph $ac1, $31, $31
dpsqx_sa.w.ph $ac1, $at, $6
dpsqx_sa.w.ph $ac1, $31, $31
maddu $hi, $5, $6
msub $ac1, $5
mult $ac1, $32, $6
maq_s.w.phl $ac4, $5, $6
maq_s.w.phr $ac1, $5, $32
maq_sa.w.phr $hi, $5, $6
mulsa.w.ph $ac1, $0, $6
mulsa.w.ph $ac1, $5, $32
mulsaq_s.w.ph $ac1, $5
extpdp $ac1, $ac1, 1
extr.w $4, $hi, 1
extr_r.w $4, $ac1, -1
extr_rs.w $4, $ac1, %lo(foo)
extpv $32, $ac1, $6
extpdpv $4, $ac1, $32
extrv_r.w $4, $ac4, $6
extrv_rs.w $4, $ac1
mfhi $4, $hi
mthi $4, $ac1, 1
shilo $ac4, -3
shilov $ac1
lwx $32, $5($6)
append $ac1, $5, 1
append $4, $5, %lo(foo)
prepend $ac1, $5, 1
prepend $4, $5, %lo(foo)
balign $ac1, $5, 1
balign $4, $5, %lo(foo)
wrdsp $32

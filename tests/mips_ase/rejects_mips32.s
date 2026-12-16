addq.ph $4, $5, $6
addq.ph $4, $5
addq_s.ph $31, $31, $31
addq_s.w $0, $0, $0
addsc $4, $5, $32
addu.qb $4, $5, $zero
addu_s.qb $4, $5, $31
addwc $4, $5, $1
modsub $4, $ac1, $6
subq.ph $4, $ra, $6
subq_s.ph $4, $at, $6
subq_s.w $4, $2, $6
subu.qb $4, $0, $6
subu_s.qb $32, $5, $6
mul.ph $zero, $5, $6
mul_s.ph $31, $5, $6
mulq_rs.ph $1, $5, $6
mulq_s.ph $4, $5, $6
mulq_s.ph $4, $5
mulq_s.w $31, $31, $31
mulq_rs.w $0, $0, $0
muleq_s.w.phl $4, $5, $32
muleq_s.w.phr $4, $5, $zero
muleu_s.ph.qbl $4, $5, $31
muleu_s.ph.qbr $4, $5, $1
pick.ph $4, $ac1, $6
pick.qb $4, $ra, $6
packrl.ph $4, $at, $6
precrq.qb.ph $4, $2, $6
precrq.ph.w $4, $0, $6
precrq_rs.ph.w $32, $5, $6
precrqu_s.qb.ph $zero, $5, $6
precr.qb.ph $31, $5, $6
precr_sra.ph.w $1, $5, 1
precr_sra_r.ph.w $1, $5, 1
shllv.ph $1, $5, $6
shllv.qb $4, $5, $6
shllv.qb $4, $5
shllv_s.ph $31, $31, $31
shllv_s.w $0, $0, $0
shrav.ph $4, $5, $32
shrav.qb $4, $5, $zero
shrav_r.ph $4, $5, $31
shrav_r.qb $4, $5, $1
shrav_r.w $4, $ac1, $6
shrlv.qb $4, $ra, $6
shrlv.ph $4, $at, $6
shll.ph $4, $2, 1
shll.qb $4, $2, 1
shll_s.ph $4, $2, 1
shll_s.w $4, $2, 1
shra.ph $4, $2, 1
shra.qb $4, $2, 1
shra_r.ph $4, $2, 1
shra_r.qb $4, $2, 1
shra_r.w $4, $2, 1
shrl.qb $4, $2, 1
shrl.ph $4, $2, 1
addqh.ph $4, $2, $6
addqh_r.ph $4, $0, $6
addqh.w $32, $5, $6
addqh_r.w $zero, $5, $6
adduh.qb $31, $5, $6
adduh_r.qb $1, $5, $6
addu.ph $4, $5, $6
addu.ph $4, $5
addu_s.ph $31, $31, $31
subqh.ph $0, $0, $0
subqh_r.ph $4, $5, $32
subqh.w $4, $5, $zero
subqh_r.w $4, $5, $31
subuh.qb $4, $5, $1
subuh_r.qb $4, $ac1, $6
subu.ph $4, $ra, $6
subu_s.ph $4, $at, $6
cmpgu.eq.qb $4, $2, $6
cmpgu.lt.qb $4, $0, $6
cmpgu.le.qb $32, $5, $6
cmpgdu.eq.qb $zero, $5, $6
cmpgdu.lt.qb $31, $5, $6
cmpgdu.le.qb $1, $5, $6
cmp.eq.ph $4, $5
cmp.lt.ph $ra, $5
cmp.le.ph $4, $at
cmpu.eq.qb $31, $31
cmpu.le.qb $2, $5
absq_s.ph $4, $0
absq_s.qb $4, $32
absq_s.w $4, $5, 1
preceq.w.phl $zero, $5
preceq.w.phr $4, $31
precequ.ph.qbl $1, $1
precequ.ph.qbr $1, $5
precequ.ph.qbra $ac1, $5
preceu.ph.qbl $4, $ra
preceu.ph.qbla $4
preceu.ph.qbra $at, $5
raddu.w.qb $4, $2
replv.ph $0, $0
insv $0, $5
repl.ph $32, 1
dpa.w.ph $ac0, $5, $6
dps.w.ph $ac0, $5, $6
dpaq_s.w.ph $ac0, $5, $6
dpaq_sa.l.w $ac0, $5, $6
dpau.h.qbl $ac0, $5, $6
dpau.h.qbr $ac0, $5, $6
dpsq_s.w.ph $ac0, $5, $6
dpsq_sa.l.w $ac0, $5, $6
dpsu.h.qbl $ac0, $5, $6
dpsu.h.qbr $ac0, $5, $6
dpax.w.ph $ac0, $5, $6
dpsx.w.ph $ac0, $5, $6
dpaqx_s.w.ph $ac0, $5, $6
dpaqx_sa.w.ph $ac0, $5, $6
dpsqx_s.w.ph $ac0, $5, $6
dpsqx_sa.w.ph $ac0, $5, $6
madd $ac0, $5, $6
maddu $ac0, $5, $6
msub $ac0, $5, $6
msubu $ac0, $5, $6
mult $ac0, $5, $6
multu $ac0, $5, $6
maq_s.w.phl $ac0, $5, $6
maq_s.w.phr $ac0, $5, $6
maq_sa.w.phl $ac0, $5, $6
maq_sa.w.phr $ac0, $5, $6
mulsa.w.ph $ac0, $5, $6
mulsaq_s.w.ph $ac0, $5, $6
extp $0, $ac1, 1
extpdp $ra, $ac1, 1
extr.w $4, $ac4, 1
extr_r.w $4, $ac1, 32
extr_rs.w $4, $ac1, 1, 1
extpv $at, $ac1, $6
extpdpv $at, $ac1, $6
extrv.w $at, $ac1, $6
extrv_r.w $at, $ac1, $6
extrv_rs.w $at, $ac1, $6
extrv_s.h $at, $ac1, $6
mfhi $at, $ac1
mthi $0, $ac1
mtlo $4, $hi
shilo $ac1, -1
lbux $31, $5($6)
lwx $4, $5($6)
append $4, $at, 1
prepend $4, $at, 1
balign $4, $at, 1
rddsp $4, 1025
wrdsp $4, %lo(foo)

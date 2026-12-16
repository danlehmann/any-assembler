add_a.b $w32, $w5, $w6
add_a.d $w4, $w4[1], $w6
adds_a.d $w32, $w5, $w6
adds_s.w $w4, $w4[1], $w6
adds_u.w $w32, $w5, $w6
addv.h $w4, $w4[1], $w6
ave_s.h $w32, $w5, $w6
ave_u.b $w4, $w4[1], $w6
aver_s.b $w32, $w5, $w6
aver_s.d $w4, $w4[1], $w6
aver_u.d $w32, $w5, $w6
bclr.w $w4, $w4[1], $w6
binsl.w $w32, $w5, $w6
binsr.h $w4, $w4[1], $w6
bneg.h $w32, $w5, $w6
bset.b $w4, $w4[1], $w6
ceq.b $w32, $w5, $w6
ceq.d $w4, $w4[1], $w6
clt_s.d $w32, $w5, $w6
clt_u.w $w4, $w4[1], $w6
cle_s.w $w32, $w5, $w6
cle_u.h $w4, $w4[1], $w6
div_s.h $w32, $w5, $w6
div_u.b $w4, $w4[1], $w6
dotp_s.b $w4, $w5, $w6
dotp_s.w $f4, $w5, $w6
dotp_u.b $w4, $w5, $w32
dotp_u.d $w4, $w5, $f4
dpadd_s.h $w4, $w5, $at
dpadd_u.b $w4, $at, $w6
dpadd_u.d $w4, $w32, $w6
dpsub_s.h $w4, $f4, $w6
dpsub_u.b $w4, $w31, $w6
dpsub_u.w $w4, $w5, $w6, 1
hadd_s.h $w32, $w5, $w6
hadd_u.b $31, $w5, $w6
hadd_u.w $w4, $w5, $w32
hsub_s.b $w1, $w1, $w1
hsub_u.b $w1, $w5, $w6
hsub_u.w $w4[1], $w5, $w6
ilvev.h $w4, $w5, $at
ilvl.h $w4[1], $w5, $w6
ilvod.b $w4, $w5, $at
ilvr.b $w4[1], $w5, $w6
ilvr.d $w4, $w5, $at
max_a.d $w4[1], $w5, $w6
max_s.w $w4, $w5, $at
max_u.w $w4[1], $w5, $w6
min_a.h $w4, $w5, $at
min_s.h $w4[1], $w5, $w6
min_u.b $w4, $w5, $at
mod_s.b $w4[1], $w5, $w6
mod_s.d $w4, $w5, $at
mod_u.d $w4[1], $w5, $w6
maddv.w $w4, $w5, $at
msubv.w $w4[1], $w5, $w6
mulv.h $w4, $w5, $at
pckev.h $w4[1], $w5, $w6
pckod.b $w4, $w5, $at
sll.b $w4[1], $w5, $w6
sll.d $w4, $w5, $at
sra.d $w4[1], $w5, $w6
srar.w $w4, $w5, $at
srl.w $w4[1], $w5, $w6
srlr.h $w4, $w5, $at
subs_s.h $w4[1], $w5, $w6
subs_u.b $w4, $w5, $at
subsus_u.b $w4[1], $w5, $w6
subsus_u.d $w4, $w5, $at
subsuu_s.d $w4[1], $w5, $w6
subv.w $w4, $w5, $at
vshf.w $w4[1], $w5, $w6
asub_s.h $w4, $w5, $at
asub_u.h $w4[1], $w5, $w6
madd_q.h $w4, $w5, $at
msub_q.h $w4[1], $w5, $w6
msubr_q.w $w4, $w5, $at
mulr_q.w $w4[1], $w5, $w6
ftq.h $w4, $w5, $at
fsub.w $w4[1], $w5, $w6
fmul.d $w4, $w5, $at
fmadd.d $w4[1], $w5, $w6
fmax.w $w4, $w5, $at
fmin.w $w4[1], $w5, $w6
fmin_a.d $w4, $w5, $at
fcle.d $w4[1], $w5, $w6
fcne.w $w4, $w5, $at
fcueq.w $w4[1], $w5, $w6
fcule.d $w4, $w5, $at
fcun.d $w4[1], $w5, $w6
fsaf.w $w4, $w5, $at
fsle.w $w4[1], $w5, $w6
fslt.d $w4, $w5, $at
fsor.d $w4[1], $w5, $w6
fsule.w $w4, $w5, $at
fsun.w $w4[1], $w5, $w6
fsune.d $w4, $w5, $at
nloc.h $w4, $w4[1]
nlzc.w $w4, $at
pcnt.d $w4, $f4
fclass.d $at, $w5
frcp.w $f4, $w5
fsqrt.d $w32, $w5
ffint_u.d $w4, $w5, 1
ftrunc_s.w $w4
ffql.d $w4, $w4[1]
fexupr.w $w4, $at
binsri.b $w4, $f4, 1
sat_s.b $w4, $w5, -1
srai.b $w4, $w5
addvi.b $at, $w5, 1
maxi_u.b $w4, $at, 1
ceqi.b $w4, $w5, foo
mini_s.b $w4[1], $w5, 1
st.b $w4, 512($5)
sldi.b $at, $w5[1]
copy_u.b $4, $w4[$4]
binsri.h $w4[1], $w5, 1
sat_s.h $w4, $w4[1], 1
srai.h $w4, $w5, foo
addvi.h $w32, $w5, 1
maxi_u.h $w4, $w32, 1
ceqi.h $w4, $w5, 16
mini_s.h $f4, $w5, 1
st.h $w4[1], 4($5)
splati.h $w4, $w4[-1]
copy_s.h $4
binsli.w $w4, $w5, 33
bseti.w $w4, $w5, 1, 1
srai.w $w4[1], $w5, 1
srlri.w $w4, $w4[1], 1
clti_u.w $w4, $w5, foo
ceqi.w $w32, $w5, 1
maxi_s.w $w4, $w4[1], 1
ld.w $w4, 2048($5)
splati.w $f4, $w5[1]
copy_s.w $4, $f4[0]
binsli.d $w4, $w32, 1
bseti.d $w4, $w5, 64
slli.d $w4, $w5, %lo(foo)
srlri.d $f4, $w5, 1
clti_u.d $w4, $f4, 1
subvi.d $w4, $w5, -1
maxi_s.d $f4, $w5, 1
ld.d $w4, 2($5)
splat.d $w4, $w4[$f4]
insve.d $w4[2], $w5[1]
insert.d $f4[0], $5
ori.b $w4, $w5, -1
bmzi.b $w4, $w5
shf.w $at, $w5, 1
or.v $w4, $w5, $w32
bsel.v $f4, $w5, $w6

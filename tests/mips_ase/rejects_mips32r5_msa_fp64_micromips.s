add_a.b $w32, $w5, $w6
add_a.d $w4, $w5, $w32
adds_a.d $at, $w5, $w6
adds_s.w $w4, $w5, $at
adds_u.w $w4, $w32, $w6
addv.h $w4, $w5
ave_s.h $w4, $at, $w6
ave_u.h $w32, $w5, $w6
aver_s.b $w4, $w5, $w32
aver_u.b $at, $w5, $w6
aver_u.d $w4, $w5, $at
bclr.d $w4, $w32, $w6
binsl.w $w4, $w5
binsr.w $w4, $at, $w6
bneg.w $w32, $w5, $w6
bset.h $w4, $w5, $w32
ceq.h $at, $w5, $w6
clt_s.b $w4, $w5, $at
clt_u.b $w4, $w32, $w6
clt_u.d $w4, $w5
cle_s.d $w4, $at, $w6
cle_u.d $w32, $w5, $w6
div_s.w $w4, $w5, $w32
div_u.w $at, $w5, $w6
dotp_s.b $w4, $w5, $f4
dotp_s.d $w4, $w5
dotp_u.w $w32, $w5, $w6
dpadd_s.b $w4, $w5, $w32
dpadd_s.d $w4, $w5, $at
dpadd_u.h $w4, $w5
dpsub_s.b $w4, $w5, $w1
dpsub_s.d $w4, $w5, $w32
dpsub_u.h $w4, $w5, $at
hadd_s.b $w4, $w4[1], $w6
hadd_s.d $w4, $at, $w6
hadd_u.h $w4, $w5, $w32
hsub_s.b $w4, $31, $w6
hsub_s.d $w4, $w32, $w6
hsub_u.h $w4, $at, $w6
ilvev.h $w32, $w5, $w6
ilvl.b $w4, $w5, $w32
ilvod.b $at, $w5, $w6
ilvod.d $w4, $w5, $at
ilvr.d $w4, $w32, $w6
max_a.w $w4, $w5
max_s.w $w4, $at, $w6
max_u.w $w32, $w5, $w6
min_a.h $w4, $w5, $w32
min_s.h $at, $w5, $w6
min_u.b $w4, $w5, $at
mod_s.b $w4, $w32, $w6
mod_s.d $w4, $w5
mod_u.d $w4, $at, $w6
maddv.d $w32, $w5, $w6
msubv.w $w4, $w5, $w32
mulv.w $at, $w5, $w6
pckev.h $w4, $w5, $at
pckod.h $w4, $w32, $w6
sll.b $w4, $w5
sra.b $w4, $at, $w6
srar.b $w32, $w5, $w6
srar.d $w4, $w5, $w32
srl.d $at, $w5, $w6
srlr.w $w4, $w5, $at
subs_s.w $w4, $w32, $w6
subs_u.h $w4, $w5
subsus_u.h $w4, $at, $w6
subsuu_s.h $w32, $w5, $w6
subv.b $w4, $w5, $w32
vshf.b $at, $w5, $w6
vshf.d $w4, $w5, $at
asub_s.d $w4, $w32, $w6
asub_u.w $w4, $w5
maddr_q.h $w4, $at, $w6
msubr_q.h $w32, $w5, $w6
mul_q.w $w4, $w5, $w32
fexdo.w $at, $w5, $w6
fadd.w $w4, $w5, $at
fmul.w $w4, $w32, $w6
fdiv.d $w4, $w5
fmsub.d $w4, $at, $w6
fmax_a.d $w32, $w5, $w6
fmin_a.w $w4, $w5, $w32
fcle.w $at, $w5, $w6
fclt.d $w4, $w5, $at
fcor.d $w4, $w32, $w6
fcule.w $w4, $w5
fcun.w $w4, $at, $w6
fsaf.w $w32, $w5, $w6
fseq.d $w4, $w5, $w32
fslt.d $at, $w5, $w6
fsor.w $w4, $w5, $at
fsule.w $w4, $w32, $w6
fsult.d $w4, $w5
fsune.d $w4, $at, $w6
nloc.h $w4, $w32
nlzc.w $w4, $w32
pcnt.d $w4, $w32
fill.d $w1, $1
frint.w $w4, $f4
frsqrt.d $w4, $f4
ffint_u.w $w4, $f4
ftint_u.d $w4, $f4
ffql.w $w4, $f4
fexupl.d $w4, $f4
binsli.b $w4, $w5, 9
sat_s.b $w32, $w5, 1
srai.b $w4, $f4, 1
srlri.b $w4, $w5, 9
maxi_u.b $w32, $w5, 1
ceqi.b $w4, $f4, 1
maxi_s.b $w4, $w5, 1, 1
st.b $w4, 0x7fff($5)
sldi.b $w32, $w5[1]
copy_u.b $4, $w4[-1]
binsri.h $w4[1], $w5, 1
sat_s.h $w4, $w5, 16
srai.h $w4, $w5
addvi.h $w4[1], $w5, 1
maxi_u.h $w4, $w5, 32
ceqi.h $w4, $w5, 1, 1
mini_s.h $w4, $w4[1], 1
st.h $w4, 255($5)
sldi.h $at, $w5[1]
copy_u.h $4, $w4
binsri.w $w4, $f4, 1
sat_s.w $w4, $w5, 33
srari.w $w32, $w5, 1
addvi.w $w4, $f4, 1
maxi_u.w $w4, $w5, 33
clei_s.w $f4, $w5, 1
mini_s.w $w4, $w5, -17
st.w $w4, 511($5)
sldi.w $w4, $w4[4]
copy_u.w $4, $w31[0]
binsli.d $w4, $w5, %lo(foo)
sat_s.d $at, $w5, 1
srai.d $w4, $w4[1], 1
srlri.d $w4, $w5, %lo(foo)
maxi_u.d $at, $w5, 1
ceqi.d $w4, $w4[1], 1
mini_s.d $f4, $w5, 1
ld.d $w4, 4($5), 1
sld.d $w4, $w5[$4], 1
copy_s.d $2, $w5[1]
insert.d $w4[-1], $5
ori.b $w4, $f4, 1
bmzi.b $w4, $w5, 257
shf.w $w32, $w5, 1
or.v $w4, $w4[1], $w6
bsel.v $f4, $w5, $w6

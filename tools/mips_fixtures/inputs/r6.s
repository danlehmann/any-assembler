lsa $4, $5, $6, 2
dlsa $4, $5, $6, 3
selnez $4, $5, $6
seleqz $4, $5, $6
bitswap $4, $5
dbitswap $4, $5
align $4, $5, $6, 2
dalign $4, $5, $6, 5
aui $4, $5, 1
daui $4, $5, 1
dahi $4, $4, 1
dati $4, $4, 1
addiupc $4, foo
lwpc $4, foo
lwupc $4, foo
ldpc $4, foo
auipc $4, 1
aluipc $4, 1
bc foo
balc foo
beqzc $4, foo
bnezc $4, foo
jic $4, 8
jialc $4, 8
blezalc $4, foo
bgezalc $4, foo
bgtzalc $4, foo
bltzalc $4, foo
blezc $4, foo
bgezc $4, foo
bgtzc $4, foo
bltzc $4, foo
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
blec $4, $5, foo
bgtc $4, $5, foo
bleuc $4, $5, foo
bgtuc $4, $5, foo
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
cmp.or.s $f0, $f2, $f4
cmp.une.s $f0, $f2, $f4
cmp.ne.s $f0, $f2, $f4
cmp.sor.s $f0, $f2, $f4
cmp.sune.s $f0, $f2, $f4
cmp.sne.s $f0, $f2, $f4
bc1eqz $f4, foo
bc1nez $f4, foo
mul $4, $5, $6
muh $4, $5, $6
mulu $4, $5, $6
muhu $4, $5, $6
div $4, $5, $6
mod $4, $5, $6
divu $4, $5, $6
modu $4, $5, $6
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
jr $4
jalr $4
jalr $5, $4
jrc $4
jalrc $4
jr.hb $4
bal foo
bgezal $4, foo
nal
sync
sdbbp
sdbbp 5
clz $4, $5
clo $4, $5
dclz $4, $5
bnezl $4, foo
mfhi $4
tgei $4, 5
movz $4, $5, $6
lwl $4, 0($5)

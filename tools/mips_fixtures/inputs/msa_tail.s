bz.b $w1, foo
bz.h $w1, bar
bz.w $w31, foo
bz.d $w0, bar
bz.v $w1, foo
bnz.b $w1, foo
bnz.h $w1, bar
bnz.w $w1, .+8
bnz.d $w1, 0
bnz.v $w1, foo+4
bz.b $w1, 2
bz.b $w1, 131072
bz.b $w1, -131072
bz.b $w1, 131076
bz.b $4, foo
bz.v $4, bar
bz.b $w1
bz.b foo
fcaf.w $w1, $w2, $w3
fcaf.d $w1, $w2, $w3
fcaf.w $w31, $w0, $w31

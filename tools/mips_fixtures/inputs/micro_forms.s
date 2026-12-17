lwm32 $16, 8($sp)
lwm32 $16, $17, 8($sp)
lwm32 $16-$23, $30, $ra, 8($sp)
lwm32 $ra, 4($sp)
lwm32 $16, $ra, 2047($4)
lwm32 $16, $ra, 4096($4)
swm32 $16, $17, $ra, -8($sp)
swm32 $16-$18, 12($5)
lwm $16, $17, 8($sp)
lwm $16, $ra, 8($sp)
swm $16, $17, $18, $ra, 16($sp)
swm $16-$23, $30, $ra, 8($sp)
lwm16 $16, $17, $ra, 8($sp)
lwm16 $16, $ra, 0($sp)
lwm16 $16-$19, $ra, 60($sp)
lwm16 $16, $ra, 64($sp)
swm16 $16, $17, $ra, 8($sp)
swm16 $16-$19, $ra, 4($sp)
swm16 $16, $ra, 2($sp)
movep $4, $5, $2, $3
movep $4, $5, $16, $17
movep $5, $6, $0, $17
movep $6, $7, $18, $19
movep $4, $21, $20, $19
movep $4, $22, $2, $3
movep $4, $6, $2, $3
lwxs $4, $5($6)
lwxs $4, $5($4)
prefx 1, $5($6)
prefx 31, $0($6)
addiupc $4, 8
addiupc $4, -0x100
addiupc $16, 0x3ffffc
addiupc $4, 6
movz.d $f2, $f4, $5
movn.d $f2, $f4, $5
movz.s $f2, $f4, $5
movn.s $f2, $f4, $5
ceil.w.d $f2, $f4
floor.w.d $f2, $f4
round.w.d $f2, $f4
trunc.w.d $f2, $f4
ceil.w.s $f2, $f4
floor.w.s $f2, $f4
round.w.s $f2, $f4
trunc.w.s $f2, $f4
jrc $ra
jrc $4
jrcaddiusp 16
jrcaddiusp 124
move16 $4, $5
move16 $16, $31
lwc2 $4, 8($5)
swc2 $4, 8($5)
ldc2 $4, 8($5)
sdc2 $4, -8($5)
lwc2 $4, 0x3ff($5)
lwc2 $4, 0x400($5)
ll $4, 0x7ff($5)
ll $4, 0x800($5)
ll $4, -0x800($5)
ll $4, -0x801($5)
sc $4, 0x7ff($5)
sc $4, 0x1000($5)
pref 1, 0x7ff($5)
pref 1, 0x800($5)
pref 1, -0x800($5)
cache 1, 0x7ff($5)
cache 1, 0x1000($5)
bgezals $4, foo
bltzals $4, foo
bovc $4, $5, 8
bovc $4, $5, 9
bnvc $4, $5, 0x1fffe
bnvc $4, $5, 0x20000
bovc $4, $5, -0x20000
beqzc $4, 0x3ffffc
beqzc $4, 0x400000
bnezc $4, -0x400000
bnezc $4, -0x400004
jic $4, 0x8000
jic $4, 0xffff
jic $4, 0x10000
jic $4, -0x8000
jic $4, -0x8001
jialc $4, 0x8000
li $5, foo-bar
li.s $4, -1
li.s $4, -2
li.s $4, 1
li.s $4, 0x7fffffff
li.s $4, 1.5
bc1eqzc $f2, foo
bc1nezc $f2, foo
bc2eqzc $2, foo
bc2nezc $2, foo
cfc2 $4, $5
ctc2 $4, $5
wait
wait 3
rdpgpr $4, $5
wrpgpr $4, $5
movf.d $f2, $f4, $fcc1
movt.d $f2, $f4, $fcc1

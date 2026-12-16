hypcall 1024
hypcall 1, 1
mfgc0 $4, $ra
mfgc0 $ac1, $5, 1
mfgc0 $4, $ac1, 1
mfgc0 $4, $5, %lo(foo)
mtgc0 $4, $zero
mtgc0 $32, $5, 1
mtgc0 $4, $32, 1
mtgc0 $4, $5, foo
mfhgc0 $4, $at
mfhgc0 $4
mfhgc0 $4, $ra, 1
mfhgc0 $4, $5, 9
mthgc0 $ac1, $5
mthgc0 $4, $ac1
mthgc0 $4, $zero, 1
mthgc0 $4, $5, -1
tlbgp 1
tlbginvf 1
lbe $4, -0x8000($5)
lbe $4, 512($5)
lbe $4, -1024($5)
lbe $4, -2049($5)
lbue $4, $5
lbue $4, -257($5)
lbue $4, -512($5)
lbue $4, 2048($5)
lhe $32, 4($5)
lhe $4, 0x8000($5)
lhe $4, 1023($5)
lhe $4, -1025($5)
lhe $4
lhue $4, 0x7fff($5)
lhue $4, 511($5)
lhue $4, -513($5)
lhue $4, -2048($5)
lle $ac1, 4($5)
lle $4, 256($5)
lle $4, 1024($5)
lle $4, 2047($5)
lle $4, 4($5), 1
lwe $4, -0x8000($5)
lwe $4, 512($5)
lwe $4, -1024($5)
lwe $4, -2049($5)
lwle $4, $5
lwle $4, -257($5)
lwle $4, -512($5)
lwle $4, 2048($5)
lwle $4, 4($5), 1
lwre $4, -0x8000($5)
lwre $4, 512($5)
lwre $4, -1024($5)
lwre $4, -2049($5)
sbe $ac1, 4($5)
sbe $4, 256($5)
sbe $4, 1024($5)
sbe $4, 2047($5)
sbe $4, 4($5), 1
sce $4, -0x8000($5)
sce $4, 512($5)
sce $4, -1024($5)
sce $4, -2049($5)
she $4, $5
she $4, -257($5)
she $4, -512($5)
she $4, 2048($5)
swe $32, 4($5)
swe $4, 0x8000($5)
swe $4, 1023($5)
swe $4, -1025($5)
swe $4
swle $4, 0x7fff($5)
swle $4, 511($5)
swle $4, -513($5)
swle $4, -2048($5)
swre $ac1, 4($5)
swre $4, 256($5)
swre $4, 1024($5)
swre $4, 2047($5)
swre $4, 4($5), 1
cachee %lo(foo), 4($5)
cachee 1, 256($5)
cachee 1, 1024($5)
cachee 1, 2047($5)
cachee 1
prefe foo, 4($5)
prefe 1, 0x8000($5)
prefe 1, 1023($5)
prefe 1, -1025($5)
prefe 1, foo($5)
ginvi $1
ginvi $ra
ginvt $4, 1
ginvt $at, 1
ginvt $4, 0
ginvt $4, foo
crc32b $0, $5, $6
crc32b $zero, $5, $6
crc32b $4, $1, $6
crc32b $4, $ra, $6
crc32b $4, $5, $2
crc32b $4, $5, $32
crc32b $4, $4, $4
crc32h $1, $5, $6
crc32h $ra, $5, $6
crc32h $4, $2, $6
crc32h $4, $32, $6
crc32h $4, $5, $31
crc32h $4, $5, $ac1
crc32h $4, $5
crc32w $2, $5, $6
crc32w $32, $5, $6
crc32w $4, $31, $6
crc32w $4, $ac1, $6
crc32w $4, $5, $at
crc32w $0, $0, $0
crc32w $4, $5, $6, 1
crc32d $31, $5, $6
crc32d $ac1, $5, $6
crc32d $4, $at, $6
crc32d $4, $5, $0
crc32d $4, $5, $zero
crc32d $1, $1, $1
crc32cb $4, $5, $6
crc32cb $at, $5, $6
crc32cb $4, $0, $6
crc32cb $4, $zero, $6
crc32cb $4, $5, $1
crc32cb $4, $5, $ra
crc32cb $31, $31, $31
crc32ch $0, $5, $6
crc32ch $zero, $5, $6
crc32ch $4, $1, $6
crc32ch $4, $ra, $6
crc32ch $4, $5, $2
crc32ch $4, $5, $32
crc32ch $4, $4, $4
crc32cw $1, $5, $6
crc32cw $ra, $5, $6
crc32cw $4, $2, $6
crc32cw $4, $32, $6
crc32cw $4, $5, $31
crc32cw $4, $5, $ac1
crc32cw $4, $5
crc32cd $2, $5, $6
crc32cd $32, $5, $6
crc32cd $4, $31, $6
crc32cd $4, $ac1, $6
crc32cd $4, $5, $at
crc32cd $0, $0, $0
crc32cd $4, $5, $6, 1
dvp

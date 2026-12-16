hypcall 1024
hypcall %lo(foo)
mfgc0 $4, $at
mfgc0 $4, $ac1
mfgc0 $4, $at, 1
mfgc0 $4, $ac1, 1
mfgc0 $4, $5, foo
mtgc0 $ac1, $5
mtgc0 $4, $32
mtgc0 $ac1, $5, 1
mtgc0 $4, $32, 1
mtgc0 $4, $5, 9
mfhgc0 $32, $5
mfhgc0 $4, $ra
mfhgc0 $32, $5, 1
mfhgc0 $4, $ra, 1
mfhgc0 $4, $5, -1
mfhgc0 $4, $5, 1, 1
mthgc0 $4, $zero
mthgc0 $4
mthgc0 $4, $zero, 1
mthgc0 $4, $5, 8
mthgc0 $4, $5, %lo(foo)
tlbgwi 1
lbe $32, 4($5)
lbe $4, 4($5), 1
lbue $4
lhe $4, $5
lhe $4, 256($5)
lhe $4, 1023($5)
lhe $4, -1024($5)
lhe $4, -2048($5)
lhue $32, 4($5)
lhue $4, -0x8000($5)
lhue $4, 511($5)
lhue $4, -512($5)
lhue $4, 2047($5)
lhue $4
lle $4, $5
lle $4, 256($5)
lle $4, 1023($5)
lle $4, -1024($5)
lle $4, -2048($5)
lwe $32, 4($5)
lwe $4, -0x8000($5)
lwe $4, 511($5)
lwe $4, -512($5)
lwe $4, 2047($5)
lwe $4
lwle $4, $5
lwle $4, 256($5)
lwle $4, 1023($5)
lwle $4, -1024($5)
lwle $4, -2048($5)
lwle $4, 4($5), 1
lwre $4, 0x7fff($5)
lwre $4, -257($5)
lwre $4, 1024($5)
lwre $4, -1025($5)
lwre $4, -2049($5)
sbe $32, 4($5)
sbe $4, -0x8000($5)
sbe $4, 511($5)
sbe $4, -512($5)
sbe $4, 2047($5)
sbe $4
sce $4, $5
sce $4, 256($5)
sce $4, 1023($5)
sce $4, -1024($5)
sce $4, -2048($5)
she $32, 4($5)
she $4, -0x8000($5)
she $4, 511($5)
she $4, -512($5)
she $4, 2047($5)
she $4
swe $4, $5
swe $4, 256($5)
swe $4, 1023($5)
swe $4, -1024($5)
swe $4, -2048($5)
swle $32, 4($5)
swle $4, -0x8000($5)
swle $4, 511($5)
swle $4, -512($5)
swle $4, 2047($5)
swle $4
swre $4, $5
swre $4, 256($5)
swre $4, 1023($5)
swre $4, -1024($5)
swre $4, -2048($5)
cachee 32, 4($5)
cachee %lo(foo), 4($5)
cachee 1, 0x8000($5)
cachee 1, 512($5)
cachee 1, -513($5)
cachee 1, 2048($5)
cachee 1
prefe 33, 4($5)
prefe 1, 0x7fff($5)
prefe 1, -257($5)
prefe 1, 1024($5)
prefe 1, -1025($5)
prefe 1, -2049($5)
ginvi $4
ginvi $31
ginvi $32
ginvt $4, 1
ginvt $31, 1
ginvt $32, 1
ginvt $4, 4
ginvt $4, %lo(foo)
crc32b $0, $5, $6
crc32b $at, $5, $6
crc32b $ac1, $5, $6
crc32b $4, $31, $6
crc32b $4, $32, $6
crc32b $4, $5, $2
crc32b $4, $5, $ra
crc32b $1, $1, $1
crc32b $4, $5, $6, 1
crc32h $2, $5, $6
crc32h $ra, $5, $6
crc32h $4, $1, $6
crc32h $4, $zero, $6
crc32h $4, $5, $0
crc32h $4, $5, $at
crc32h $4, $5, $ac1
crc32h $4, $4, $4
crc32w $0, $5, $6
crc32w $at, $5, $6
crc32w $ac1, $5, $6
crc32w $4, $31, $6
crc32w $4, $32, $6
crc32w $4, $5, $2
crc32w $4, $5, $ra
crc32w $1, $1, $1
crc32w $4, $5, $6, 1
crc32d $2, $5, $6
crc32d $ra, $5, $6
crc32d $4, $1, $6
crc32d $4, $zero, $6
crc32d $4, $5, $0
crc32d $4, $5, $at
crc32d $4, $5, $ac1
crc32d $4, $4, $4
crc32cb $0, $5, $6
crc32cb $at, $5, $6
crc32cb $ac1, $5, $6
crc32cb $4, $31, $6
crc32cb $4, $32, $6
crc32cb $4, $5, $2
crc32cb $4, $5, $ra
crc32cb $1, $1, $1
crc32cb $4, $5, $6, 1
crc32ch $2, $5, $6
crc32ch $ra, $5, $6
crc32ch $4, $1, $6
crc32ch $4, $zero, $6
crc32ch $4, $5, $0
crc32ch $4, $5, $at
crc32ch $4, $5, $ac1
crc32ch $4, $4, $4
crc32cw $0, $5, $6
crc32cw $at, $5, $6
crc32cw $ac1, $5, $6
crc32cw $4, $31, $6
crc32cw $4, $32, $6
crc32cw $4, $5, $2
crc32cw $4, $5, $ra
crc32cw $1, $1, $1
crc32cw $4, $5, $6, 1
crc32cd $2, $5, $6
crc32cd $ra, $5, $6
crc32cd $4, $1, $6
crc32cd $4, $zero, $6
crc32cd $4, $5, $0
crc32cd $4, $5, $at
crc32cd $4, $5, $ac1
crc32cd $4, $4, $4
dmtgc0 $4, $5, 1
evp

hypcall
hypcall 1025
mfgc0 $1, $5
mfgc0 $32, $5
mfgc0 $4, $at
mfgc0 $1, $1
mfgc0 $1, $5, 1
mfgc0 $32, $5, 1
mfgc0 $4, $at, 1
mfgc0 $4, $5, 7
mfgc0 $0, $0, 1
mtgc0 $0, $5
mtgc0 $ra, $5
mtgc0 $4, $31
mtgc0 $0, $0
mtgc0 $0, $5, 1
mtgc0 $ra, $5, 1
mtgc0 $4, $31, 1
mtgc0 $4, $5, 0
mtgc0 $4, $5, %lo(foo)
mfhgc0 $4, $5
mfhgc0 $zero, $5
mfhgc0 $4, $2
mfhgc0 $4, $ac1
mfhgc0 $4, $5, 1
mfhgc0 $zero, $5, 1
mfhgc0 $4, $2, 1
mfhgc0 $4, $ac1, 1
mfhgc0 $4, $5, foo
mfhgc0 $4, $5, 1, 1
mthgc0 $at, $5
mthgc0 $4, $1
mthgc0 $4, $32
mthgc0 $4
mthgc0 $at, $5, 1
mthgc0 $4, $1, 1
mthgc0 $4, $32, 1
mthgc0 $4, $5, 9
mthgc0 $4, $4, 1
tlbgwi
tlbginvf
lbe $4, -0x8000($5)
lbe $4, 1023($5)
lbe $4, 2047($5)
lbue $32, 4($5)
lbue $4, 256($5)
lbue $4, -512($5)
lbue $4, -2048($5)
lhe $4, $5
lhe $4, 511($5)
lhe $4, -1024($5)
lhe $4
lhue $4, -0x8000($5)
lhue $4, 1023($5)
lhue $4, 2047($5)
lle $32, 4($5)
lle $4, 256($5)
lle $4, -512($5)
lle $4, -2048($5)
lwe $4, $5
lwe $4, 511($5)
lwe $4, -1024($5)
lwe $4
lwle $31, 4($5)
lwle $4, 0($5)
lwle $4, -4($5)
lwle $4, 0x8000($5)
lwle $4, 512($5)
lwle $4, -1025($5)
lwle $4, %lo(foo)($5)
lwre $2, 4($5)
lwre $ac1, 4($5)
lwre $4, 16($5)
lwre $4, -0x8000($5)
lwre $4, 511($5)
lwre $4, -1024($5)
lwre $4, foo($5)
sbe $4, $5
sbe $4, 511($5)
sbe $4, -1024($5)
sbe $4
sce $4, -0x8000($5)
sce $4, 1023($5)
sce $4, 2047($5)
she $32, 4($5)
she $4, 256($5)
she $4, -512($5)
she $4, -2048($5)
swe $4, $5
swe $4, 511($5)
swe $4, -1024($5)
swe $4
swle $31, 4($5)
swle $4, 0($5)
swle $4, -4($5)
swle $4, 0x8000($5)
swle $4, 512($5)
swle $4, -1025($5)
swle $4, %lo(foo)($5)
swre $2, 4($5)
swre $ac1, 4($5)
swre $4, 16($5)
swre $4, -0x8000($5)
swre $4, 511($5)
swre $4, -1024($5)
swre $4, foo($5)
cachee 33, 4($5)
cachee 1, 0x8000($5)
cachee 1, 1024($5)
cachee 1, 2048($5)
prefe 32, 4($5)
prefe 1, 0x7fff($5)
prefe 1, 512($5)
prefe 1, -1025($5)
prefe 1
ginvt $32, 1
ginvt $4, %lo(foo)
crc32b $2, $5, $6
crc32b $ac1, $5, $6
crc32b $4, $zero, $6
crc32b $4, $5, $2
crc32b $4, $5, $ac1
crc32h $2, $5, $6
crc32h $ac1, $5, $6
crc32h $4, $zero, $6
crc32h $4, $5, $2
crc32h $4, $5, $ac1
crc32w $2, $5, $6
crc32w $ac1, $5, $6
crc32w $4, $zero, $6
crc32w $4, $5, $2
crc32w $4, $5, $ac1
crc32d $2, $5, $6
crc32d $ac1, $5, $6
crc32d $4, $zero, $6
crc32d $4, $5, $2
crc32d $4, $5, $ac1
crc32cb $2, $5, $6
crc32cb $ac1, $5, $6
crc32cb $4, $zero, $6
crc32cb $4, $5, $2
crc32cb $4, $5, $ac1
crc32ch $2, $5, $6
crc32ch $ac1, $5, $6
crc32ch $4, $zero, $6
crc32ch $4, $5, $2
crc32ch $4, $5, $ac1
crc32cw $2, $5, $6
crc32cw $ac1, $5, $6
crc32cw $4, $zero, $6
crc32cw $4, $5, $2
crc32cw $4, $5, $ac1
crc32cd $2, $5, $6
crc32cd $ac1, $5, $6
crc32cd $4, $zero, $6
crc32cd $4, $5, $2
crc32cd $4, $5, $ac1

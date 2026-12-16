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
lbe $4, 4($5), 1
lhe $32, 4($5)
lhe $4, 256($5)
lhe $4, -512($5)
lhe $4, -2048($5)
lhue $4, $5
lhue $4, 511($5)
lhue $4, -1024($5)
lhue $4
lle $4, -0x8000($5)
lle $4, 1023($5)
lle $4, 2047($5)
lwe $32, 4($5)
lwe $4, 256($5)
lwe $4, -512($5)
lwe $4, -2048($5)
lwle $1, 4($5)
lwle $32, 4($5)
lwle $4, 8($5)
lwle $4, 0x7fff($5)
lwle $4, -257($5)
lwle $4, -513($5)
lwle $4, -2049($5)
lwre $0, 4($5)
lwre $ra, 4($5)
lwre $4, 2($5)
lwre $4, $5
lwre $4, -256($5)
lwre $4, -512($5)
lwre $4, -2048($5)
sbe $32, 4($5)
sbe $4, 256($5)
sbe $4, -512($5)
sbe $4, -2048($5)
sce $4, $5
sce $4, 511($5)
sce $4, -1024($5)
sce $4
she $4, -0x8000($5)
she $4, 1023($5)
she $4, 2047($5)
swe $32, 4($5)
swe $4, 256($5)
swe $4, -512($5)
swe $4, -2048($5)
swle $1, 4($5)
swle $32, 4($5)
swle $4, 8($5)
swle $4, 0x7fff($5)
swle $4, -257($5)
swle $4, -513($5)
swle $4, -2049($5)
swre $0, 4($5)
swre $ra, 4($5)
swre $4, 2($5)
swre $4, $5
swre $4, -256($5)
swre $4, -512($5)
swre $4, -2048($5)
cachee 32, 4($5)
cachee 1, 0x7fff($5)
cachee 1, 512($5)
cachee 1, -1025($5)
cachee 1
prefe %lo(foo), 4($5)
prefe 1, -257($5)
prefe 1, -513($5)
prefe 1, -2049($5)
ginvi
ginvt $4, 5
crc32b $0, $5, $6
crc32b $ra, $5, $6
crc32b $4, $31, $6
crc32b $4, $5, $0
crc32b $4, $5, $ra
crc32b $4, $4, $4
crc32h $2, $5, $6
crc32h $ac1, $5, $6
crc32h $4, $zero, $6
crc32h $4, $5, $2
crc32h $4, $5, $ac1
crc32h $4, $5, $6, 1
crc32w $at, $5, $6
crc32w $4, $1, $6
crc32w $4, $32, $6
crc32w $4, $5, $at
crc32w $1, $1, $1
crc32d $0, $5, $6
crc32d $ra, $5, $6
crc32d $4, $31, $6
crc32d $4, $5, $0
crc32d $4, $5, $ra
crc32d $4, $4, $4
crc32cb $2, $5, $6
crc32cb $ac1, $5, $6
crc32cb $4, $zero, $6
crc32cb $4, $5, $2
crc32cb $4, $5, $ac1
crc32cb $4, $5, $6, 1
crc32ch $at, $5, $6
crc32ch $4, $1, $6
crc32ch $4, $32, $6
crc32ch $4, $5, $at
crc32ch $1, $1, $1
crc32cw $0, $5, $6
crc32cw $ra, $5, $6
crc32cw $4, $31, $6
crc32cw $4, $5, $0
crc32cw $4, $5, $ra
crc32cw $4, $4, $4
crc32cd $2, $5, $6
crc32cd $ac1, $5, $6
crc32cd $4, $zero, $6
crc32cd $4, $5, $2
crc32cd $4, $5, $ac1
crc32cd $4, $5, $6, 1

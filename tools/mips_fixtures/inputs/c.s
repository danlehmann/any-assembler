addiu $4, $5, 0x7fff
addiu $4, $5, 0x8000
addiu $4, $5, 0xffff
addiu $4, $5, 0x10000
addiu $4, $5, -32768
addiu $4, $5, -32769
addi $4, $5, 0x8000
addi $4, $5, 0x10000
addu $4, $5, 7
add $4, $5, 7
add $4, $5, 0x10000
subu $4, $5, 7
sub $4, $5, 7
sub $4, $5, 32768
andi $4, $5, 0xffff
andi $4, $5, -1
and $4, $5, 0x10000
and $4, $5, 5
or $4, $5, 5
ori $4, $5, 0x10000
xor $4, $5, 0xffff
and $4, 5
slti $4, $5, 0xffff
slti $4, $5, -3
slti $4, $5, 0x10000
slt $4, $5, 7
sltu $4, $5, 7
sltu $4, $5, -1
sltiu $4, $5, 0xffff
lui $4, 0xffff
lui $4, -1
lui $4, 0x10000
lui $4, -32768
sll $4, $5, 31
sll $4, $5, 32
sll $4, $5, $6
sll $4, 3
sll $4, $5, -1
srl $4, 4
rol $4, $5, 3
ror $4, $5, 3
rol $4, $5, $6
ror $4, $5, $6
rotr $4, $5, 3
rotrv $4, $5, $6
sllv $4, $5, $6

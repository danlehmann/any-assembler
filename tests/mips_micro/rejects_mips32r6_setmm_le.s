addi $6, $6, 0x8000
dati $8, $9, -32768
dsra $4, $7, 0
movn $7, $9, $11
slti $4, $5, 0xffff
dsrl $4, 3
dli $4, 0xffff
cfc1 $4, $fcsr
teq $4, 5
blezc $0,foo
rol $4, $5, 32768
addu16 $4,$5,$gp
and16 $sp,$5
not16 $4,$8
lw16 $4,125($5)
lbu16 $4,4($at)
lhu16 $zero,4($5)
sb16 $4,32($5)
sh16 $4,foo
lwsp $6,8($sp)
jr16 $25
mflo $zero
jrc.hb $v0
swsp $4,126($sp)
li16 $0,65535
li16 $2,-9
li16 $4,-4
li16 $6,127
li16 $8,2
li16 $16,32768
li16 $18,31
li16 $25,255
li16 $28,32768
li16 $30,-16
li16 $31,2
li16 $zero,16
li16 $sp,127
li16 $gp,4095
li16 $s0,-33
li16 $v0,-16
addiur1sp $17,-129
addiur1sp $8,-128
addius5 $29,-65
addiur2 $4,$0,-64
addius5 $4,-32
addiur1sp $2,-17
srl16 $8,$5,-16
andi16 $4,$29,-9
addiur1sp $4,-5
addiur2 $4,$8,-4
addiur2 $0,$5,-3
andi16 $4,$17,-1
addiur1sp $0,0
addiur2 $4,$29,2
sll16 $4,$8,4
srl16 $4,$0,5
sll16 $4,$8,7
addius5 $17,9
addiur2 $29,$5,12
sdbbp16 16
srl16 $8,$5,17
andi16 $4,$0,24
addiur2 $8,$5,32
addiur2 $4,$29,33
break16 64
andi16 $4,$2,65
addiur1sp $29,126
addius5 $0,127
addiur2 $17,$5,129
andi16 $4,$8,255
srl16 $4,$29,256
break16 512
addiur2 $17,$5,1023
addiur2 $8,$5,1024
addiur2 $4,$29,1025
andi16 $0,$5,4095
addius5 $4,32767
addiur1sp $8,32768
andi16 $4,$29,65535
sll16 $4,$0,65536
move $0,$6
move $29,$28
move $s0,$29
bnez16 $ra,8
bc1t foo+2
bc1f bar-4
bltzal 2
bgezal 4
bltzals 128
bc1f -130
bne $4,$0,1022
bposge32 $4,-1024
bgez $4,0x10000
jalx 3
beq $17,$17,.
bne $4,$5,.-2
bne $4,$0,.+128
bne $0,$4,.+1024
lwp $0,0x12345($4)
swp $31,8($4)
sle $0, $0, 0
mul $4, $1, 0
div $4, $5, 1
sgt $4, $0, -1
remu $0, $5, -1
sgtu $4, $1, 2
sge $4, $5, 32767
divu $4, 32767
sgeu $0, $5, 32768
rol $0, $5, 32768
sle $0, $0, 65535
mul $4, $1, 65535
sle $4, $5, 65536
remu $4, 65536
sgt $0, $5, 2147483647
remu $4, $4, 2147483647
sge $1, $5, 2147483648
rem $4, $0, 2147483648
sb $4, 2147483648
sgeu $4, $1, 2147483649
rol $1, $5, 2147483649
sub $4, 4294967294
div $0, $0, 4294967294
lw $4, 4294967294($4)
sle $4, $5, 4294967295
remu $4, 4294967295
lbu $4, 4294967295
sgtu $4, 4294967296
ror $0, $0, 4294967296
lh $0, 4294967296($4)
sgeu $0, $0, 4886718345
rol $4, $1, 4886718345
sw $4, 4886718345
sgeu $4, -32768
bltl $4, -32768, foo
div $4, $4, -32769
bltl $1, -32769, foo
sleu $4, $0, -2147483648
beql $1, -2147483648, foo
sgtu $4, $0, -2147483649
ror $0, $5, -2147483649
sb $0, -2147483649($4)
or $0, $0, 9223372036854775807
sgt $4, $1, 9223372036854775807
remu $1, $5, 9223372036854775807
bnel $1, 9223372036854775807, foo
sle $0, $0, 18446744073709551615
mul $4, $1, 18446744073709551615
sleu $1, $5, $6
ulw $4, $0, $6
move $4, $0, $6

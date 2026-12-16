start:
b start
b 1f
nop
1:
beq $4, $5, 1b
bne $4, $5, 1f
nop
1:
bal 1f
nop
1:
jal func
j func
j start
jr $ra
jalr $t9
jalr $ra, $t9
beqz $4, func
bnez $4, start
bgtz $4, func
blez $4, func
bltz $4, 2f
bgez $4, 2f
2:
bltzal $4, func
bgezal $4, func
bc1t func
bc1f func
bc1t $fcc1, func
bgt $4, $5, func
ble $4, $5, func
bge $4, 100, func
blt $4, $5, start
.align 4
func:
nop
jal start
jal 0x1100
j 0x1200
b func + 8
beq $4, $5, func - 4

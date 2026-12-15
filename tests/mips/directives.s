.set noreorder
b 1f
nop
beq $4, $5, 1f
addiu $4, $4, 1
1:
j 1b
jal foo
div $4, $5, $6
mulo $4, $5, $6
bge $4, $5, 1b
bge $4, 5, 1b
abs $4, $5
abs $4, $4
.set reorder
j foo
jr $31
jalr $25
.set noat
.set at
.set at=$5
li $4, 0x12345678
.set noat
addiu $1, $1, 1
.set at
.set push
.set noreorder
b foo
.set pop
b foo
.align 4
foo: .word 1, 2, 3
.byte 1,2,3
.hword 5
.align 2
.asciz "hi"
.ascii "a", "b"
.align 3
.space 4, 0xaa
.fill 2, 2, 0x1234
.dword 0x1122334455667788
.word foo+4
.word foo - .
.float 1.5
.double 2.5
.balign 8
.set mips64r2
dli $4, 0x123456789

msg: .ascii "hello"
.equ len, . - msg
.p2align 2
addiu $2, $zero, len
.word len
ori $3, $zero, len
.word 0, .+4, .
here: .set after, . - here
.word after
.word foo+4
lui $4, %hi(foo+4)
addiu $4, $4, %lo(foo+4)
lui $4, %hi(foo-0x9000)
addiu $4, $4, %lo(foo-0x9000)
lui $4, %hi(0x8000)
addiu $4, $4, %lo(0x8000)
lui $4, %hi(-1)
addiu $4, $4, %lo(-1)
lui $4, %hi(0x12348000)
addiu $4, $4, %lo(foo+0x7ffc)
lui $4, %hi(foo+0x7ffc)
lui $4, %hi(bar-foo)
lw $4, %lo(foo+0x8000)($5)
b foo
nop

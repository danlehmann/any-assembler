//## -
.macro m a, b
add x0, \a, \b
.endm
m x1, x2
//## -
.macro m a, b
add x0, \a, \b
.endm
m x1 x2
//## -
.macro m a, b=x5
add x0, \a, \b
.endm
m x1
m x1, x6
m x1, b=x7
//## -
.macro m a, b:req
add x0, \a, \b
.endm
m b=x3, a=x4
//## -
.macro m a:vararg
.irp r, \a
add \r, \r, #1
.endr
.endm
m x1,x2,x3
//## -
.macro m a
l\@: b l\@
.endm
m 1
m 2
//## -
.macro m a
x\a\().s: nop
.endm
m 1
b x1.s
//## -
.macro m a
nop
.exitm
nop
.endm
m 1
//## -
.macro add2 a
add x0, x0, \a
.endm
add2 #3
//## -
.macro nop
add x0,x0,#1
.endm
nop
//## -
.irp r, x1, x2
add \r, \r, #1
.endr
//## -
.irpc c, 123
add x\c, x\c, #1
.endr
//## -
.irp r, x1, x2
.irp s, x3, x4
add \r, \r, \s
.endr
.endr
//## -
.if 1
nop
.else
nop
nop
.endif
//## -
.if 0
nop
.else
nop
nop
.endif
//## -
.set k, 3
.if k == 3
nop
.endif
.ifdef k
nop
.endif
.ifndef zz
nop
.endif
//## -
.ifc a, a
nop
.endif
.ifnc a,b
nop
nop
.endif
.ifeqs "a","a"
nop
.endif
.ifnes "a","a"
nop
.endif
.ifb
nop
.endif
.ifnb x
nop
.endif
//## -
.if 0
nop
.elseif 1
nop
nop
.else
nop
nop
nop
.endif
//## -
.if 0
nop
.elseif 0
nop
nop
.else
nop
nop
nop
.endif
//## -
l: nop
.ifdef l
nop
.endif
.ifdef f
nop
nop
.endif
f: nop
//## -
.macro m a
.macro n b
nop
.endm
.endm
m 1
n 2
//## -
.if 0
.if 1
nop
.else
nop
nop
.endif
.else
nop
nop
nop
.endif
//## -
.if 1
.if 0
nop
.else
nop
nop
.endif
.endif
//## -
.set n, 3
.rept n
nop
.endr
//## -
.set i, 0
.rept 4
.if i == 2
brk #1
.else
nop
.endif
.set i, i + 1
.endr
//## -
.ifne 2
nop
.endif
.ifeq 0
nop
.endif
.ifge 0
nop
.endif
.ifgt 0
nop
.endif
.ifle 0
nop
.endif
.iflt -1
nop
.endif
.iflt 1
nop
.endif
//## -
.macro rep3 insn
.rept 3
\insn
.endr
.endm
rep3 nop
rep3 "add x0, x0, #1"
//## -
.macro ld r, off=0
ldr \r, [sp, #\off]
.endm
ld x1
ld x2, 8
ld x3, off=16
//## -
.macro op name, a, b
\name x0, \a, \b
.endm
op add, x1, x2
op sub, x1, #3
//## -
.macro m x
.if \x
nop
.else
nop
nop
.endif
.endm
m 1
m 0
//## -
.macro fact n
.if \n > 1
.set acc, acc * \n
fact "(\n - 1)"
.endif
.endm
.set acc, 1
fact 4
.rept acc
nop
.endr
//## -
.equ a1, 5
.if a1 > 4 && a1 < 6
nop
.endif
.if !(a1 == 5)
nop
nop
.endif
//## -
x = 3
.if x == 3
nop
.endif
x = 4
.if x == 3
nop
nop
.endif
//## -
.ifdef undefined_sym
nop
.endif
.ifndef undefined_sym
nop
nop
.endif
//## -
mac: nop
.macro mac
nop
nop
.endm
mac
//## -
.if 1 ; nop ; .endif
//## -
.macro m a ; add x0, x0, \a ; .endm
m #1
//## -
.ifc x1, x1
nop
.endif
.ifc x1,x2
nop
nop
.endif
.ifc "x1", x1
nop
nop
nop
.endif

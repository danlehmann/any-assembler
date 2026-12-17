//## -
.macro m a
.ifb \a
nop
.else
nop
nop
.endif
.endm
m
m x1
//## -
.macro m a
.ifnb \a
nop
.endif
.endm
m
m x1
//## -
.macro m a
.if \a == 1
nop
.endif
.endm
m 1
m 2
//## -
.macro m a
.if \a
.exitm
.endif
nop
.endm
m 1
m 0
//## -
.if 1
.macro m
nop
.endm
.endif
m
//## -
.macro m n
\n:
nop
.endm
m foo
b foo
//## -
.macro m n, v
.set \n, \v
.endm
m q, 3
.rept q
nop
.endr
//## -
.macro outer a
inner \a
inner \a
.endm
.macro inner b
add x0, x0, \b
.endm
outer #1
//## -
.macro inner b
add x0, x0, \b
.endm
.macro outer a
inner \a
inner \a
.endm
outer #1
//## -
.macro m a
add x0, x0, \a
.endm
m (1 + 2)
//## -
.macro m a
add x0, x0, \a
.endm
m #1 + 2
//## -
.macro m a, b
add x0, x0, \a
add x0, x0, \b
.endm
m #1, #2
m #1 #2
//## -
.macro m.n a
nop
.endm
m.n 1
//## -
.macro endmacro_test
nop
.endmacro
endmacro_test
//## -
.IF 1
nop
.ENDIF
//## -
.macro m a
\a
.endm
m nop
m "add x0, x0, #1"
//## -
.macro m a
.rept \a
nop
.endr
.endm
m 2
m 3
//## -
.irp a, 1, 2, 3
.set v\a, \a
.endr
.rept v3
nop
.endr
//## -
.irp a, 1, 2
l\a: nop
.endr
b l2
b l1
//## -
.rept 2
.rept 2
nop
.endr
.endr
//## -
.rept 0
nop
.endr
nop
//## -
.if (2 > 1) && (3 < 4)
nop
.endif
.if 5 % 3 == 2
nop
.endif
.if 1 << 3 == 8
nop
.endif
//## -
.macro m a
.irpc c, \a
add x\c, x\c, #1
.endr
.endm
m 12
//## -
.if 1
nop
.endif
.if 0
this is not valid asm at all $$$
.endif
nop
//## -
.ifdef x
nop
.endif
.set x, 1
.ifdef x
nop
nop
.endif
//## -
.ifc x0 , x0
nop
.endif
//## -
.ifc  x0,x0 
nop
.endif
//## -
.ifb  
nop
.endif
//## -
.macro m a b
add x0, \a, \b
.endm
m x1 x2
//## -
.macro m a b c
add \a, \b, \c
.endm
m x1, x2, x3
//## -
.macro m a=1 b=2
add x0, x0, #\a
add x0, x0, #\b
.endm
m
m 5
m 5, 6
//## -
.macro m a = 1
add x0, x0, #\a
.endm
m
//## -
.macro m a:vararg
nop
.endm
m
m 1, 2, 3
//## -
.macro m args:vararg
.irp r, \args
mov \r, #1
.endr
.endm
m x1, x2
m
//## -
.macro m a
nop // comment \a
.endm
m 1
//## -
.macro m a
.ascii "\a"
.endm
m foo
//## -
.macro m a
.ascii "x\@"
.endm
m 1
m 2
//## -
.set one, 1
.macro m
.if one
nop
.endif
.endm
m
.set one, 0
m
//## -
.macro m
.set cnt, cnt + 1
.endm
.set cnt, 0
m
m
m
.rept cnt
nop
.endr
//## -
.if 1
.elseif 1
nop
.else
nop
nop
.endif
//## -
.macro m, a
nop
.endm
m 1
//## -
.irp r,
nop
.endr
//## -
.irp r, ,
nop
.endr

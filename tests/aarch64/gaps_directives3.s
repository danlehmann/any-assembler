//## -
.rept 3
nop
.endr
.macro m
.byte \@
.endm
m
m
//## -
.macro m
.rept 2
.byte \@
.endr
.endm
m
m
//## -
.macro m
.irp x,1,2
.byte \@
.endr
.endm
m
m
//## -
.irp x,1,2
.byte \@
.endr
//## -
.rept 3
nop
.exitm
.endr
mov x0,#1
//## -
.macro m
.rept 2
.byte 1
.exitm
.endr
.byte 2
.endm
m
//## -
.irp x,1,2
.byte \x
.exitm
.endr
.byte 9
//## -
.macro m a
.irp ab,2
.byte \ab
.endr
.endm
m 0x1
//## -
.ifc (a,b),(a,b)
nop
.endif
//## -
.ifc a,b,c
nop
.endif
//## -
.byte ';'
.p2align 2
.rept 1
.endr
//## -
.byte '"'
.rept 2
nop
.endr
//## -
.ascii ".rept 2"
nop
//## -
// .rept 2
nop
//## -
.byte 1
.if 0
nop
.endif
.byte 2
//## -
.REPT 2
nop
.endr
//## -
.MACRO m
nop
.endm
m
//## -
.macro m s:vararg
.ascii \s
.endm
m "abcd"
//## -
.macro m s:vararg
.byte \s
.endm
m 1, 2, 3
//## -
.macro m a, s:vararg
.byte \a
.byte \s
.endm
m 1, 2
//## -
x=3
.if x == 3
nop
.endif
//## -
x = 3
.if x == 3
nop
.endif

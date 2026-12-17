//## -
.rept 2
.byte \@
.endr
//## -
.exitm
nop
//## -
.macro m a
.byte \ab
.endm
m 0x1
//## -
.macro m r
add \r.4s, \r.4s, \r.4s
.endm
m v1
//## -
nop
.if . == 0
nop
.endif
//## -
.rept 2
nop
.ENDR
//## -
.macro m
nop
.ENDM
//## -
.rept 2
nop
y: .endr
//## -
.macro m
nop
x: .endm
m
//## -
.macro m s:vararg
.byte \s
.endm
m 1,2 3 4
//## -
.ifeqs a,a
nop
.endif
//## -
.macro m a:foo
.endm
//## -
.ifdef 1
nop
.endif

//## -
.macro m a
ldr x0, \a
.endm
m [x1, #8]
//## -
.macro m a, b
ldr x0, \a
nop
.endm
m [x1, #8], 3
//## -
.if 0
.macro m
nop
.endm
.endif
m
//## -
.macro M a
nop
.endm
m 1
//## -
.rept -1
nop
.endr
//## -
.rept 2
nop
//## -
.endr
//## -
.macro m a
nop
.endm
.macro m a
nop
nop
.endm
m 1
//## -
.if 1 == 1
nop
.endif
.if 1 = 1
nop
nop
.endif
//## -
.if 0
.macro m
//## -
.endif
//## -
x: nop
.if x
nop
.endif
//## -
.macro m a:req=3
nop
.endm
m
//## -
.macro m a:vararg, b
nop
.endm
m
//## -
.if 0
.elseif
nop
.endif
//## -
.if
nop
.endif
//## -
.ifdef
nop
.endif
//## -
.ifc a
nop
.endif
//## -
.macro
.endm
//## -
.irp
.endr
//## -
.irp r, a,, b
.set \r, 1
.endr

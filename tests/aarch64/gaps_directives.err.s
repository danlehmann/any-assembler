//## -
.macro m a, b
add x0, \a, \b
.endm
m x1,x2,x3
//## -
.macro m a, b
add x0, \a, \c
.endm
m x1,x2
//## -
.macro m a, b:req
add x0, \a, \b
.endm
m x1
//## -
.macro m
nop
.endm
.purgem m
m
//## -
.macro m
nop
.endm
.purgem q
//## -
.irp r
nop
.endr
//## -
.irpc r
nop
.endr
//## -
.if x
nop
.endif
//## -
.if 1
nop
//## -
.endif
//## -
.else
//## -
.if 1
.else
.else
.endif
//## -
.if 1
.else
.elseif 1
.endif
//## -
.macro m a
nop
//## -
.endm
//## -
.macro m a,a
.endm
//## -
.macro m
m
.endm
m
//## -
.irp r, x1, x2
.if \r == x1
nop
.endif
.endr

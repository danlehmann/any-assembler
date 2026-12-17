//## -
.macro m
.if 1
nop
.exitm
.endif
.endm
m
//## -
.macro m
nop
.ENDM
nop
.endm
m
nop
//## -
.macro m
nop
.ENDMACRO
nop
.endm
m
nop
//## -
.macro m
.rept 2
nop
.ENDM
.endr
nop
.endm
m

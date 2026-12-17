//## -
.macro m
.if 1
nop
.ENDM
.endif
.endm
m
//## -
.macro m
.if 1
nop
.ENDR
.endif
.endm
m
//## -
.rept 2
.if 1
nop
.ENDR
.endif
.endr
//## -
.ENDM
//## -
.ENDMACRO

//## +cssc
abs x0, sp
abs x0, w0
abs x0, w9
abs x0, wzr
abs x0, wsp
abs x1, sp
abs x1, w0
abs x1, w9
abs x1, wzr
abs x1, wsp
abs x7, sp
abs x7, w0
abs x7, w9
abs x7, wzr
abs x7, wsp
abs x30, sp
abs x30, w0
abs x30, w9
abs x30, wzr
abs x30, wsp
abs xzr, sp
abs xzr, w0
abs xzr, w9
abs xzr, wzr
abs xzr, wsp
abs sp, x0
abs sp, x1
abs sp, x7
abs sp, x30
abs sp, xzr
abs sp, sp
abs sp, w0
abs sp, w9
abs sp, wzr
abs sp, wsp
abs w0, x0
abs w0, x1
abs w0, x7
abs w0, x30
abs w0, xzr
abs w0, sp
abs w0, wsp
abs w9, x0
abs w9, x1
abs w9, x7
abs w9, x30
abs w9, xzr
abs w9, sp
abs w9, wsp
abs wzr, x0
abs wzr, x1
abs wzr, x7
abs wzr, x30
abs wzr, xzr
abs wzr, sp
abs wzr, wsp
abs wsp, x0
abs wsp, x1
abs wsp, x7
abs wsp, x30
abs wsp, xzr
abs wsp, sp
abs wsp, w0
abs wsp, w9
abs wsp, wzr
abs wsp, wsp
cnt x0, sp
cnt x0, w0
cnt x0, w9
cnt x0, wzr
cnt x0, wsp
cnt x1, sp
cnt x1, w0
cnt x1, w9
cnt x1, wzr
cnt x1, wsp
cnt x7, sp
cnt x7, w0
cnt x7, w9
cnt x7, wzr
cnt x7, wsp
cnt x30, sp
cnt x30, w0
cnt x30, w9
cnt x30, wzr
cnt x30, wsp
cnt xzr, sp
cnt xzr, w0
cnt xzr, w9
cnt xzr, wzr
cnt xzr, wsp
cnt sp, x0
cnt sp, x1
cnt sp, x7
cnt sp, x30
cnt sp, xzr
cnt sp, sp
cnt sp, w0
cnt sp, w9
cnt sp, wzr
cnt sp, wsp
cnt w0, x0
cnt w0, x1
cnt w0, x7
cnt w0, x30
cnt w0, xzr
cnt w0, sp
cnt w0, wsp
cnt w9, x0
cnt w9, x1
cnt w9, x7
cnt w9, x30
cnt w9, xzr
cnt w9, sp
cnt w9, wsp
cnt wzr, x0
cnt wzr, x1
cnt wzr, x7
cnt wzr, x30
cnt wzr, xzr
cnt wzr, sp
cnt wzr, wsp
cnt wsp, x0
cnt wsp, x1
cnt wsp, x7
cnt wsp, x30
cnt wsp, xzr
cnt wsp, sp
cnt wsp, w0
cnt wsp, w9
cnt wsp, wzr
cnt wsp, wsp
ctz x0, sp
ctz x0, w0
ctz x0, w9
ctz x0, wzr
ctz x0, wsp
ctz x1, sp
ctz x1, w0
ctz x1, w9
ctz x1, wzr
ctz x1, wsp
ctz x7, sp
ctz x7, w0
ctz x7, w9
ctz x7, wzr
ctz x7, wsp
ctz x30, sp
ctz x30, w0
ctz x30, w9
ctz x30, wzr
ctz x30, wsp
ctz xzr, sp
ctz xzr, w0
ctz xzr, w9
ctz xzr, wzr
ctz xzr, wsp
ctz sp, x0
ctz sp, x1
ctz sp, x7
ctz sp, x30
ctz sp, xzr
ctz sp, sp
ctz sp, w0
ctz sp, w9
ctz sp, wzr
ctz sp, wsp
ctz w0, x0
ctz w0, x1
ctz w0, x7
ctz w0, x30
ctz w0, xzr
ctz w0, sp
ctz w0, wsp
ctz w9, x0
ctz w9, x1
ctz w9, x7
ctz w9, x30
ctz w9, xzr
ctz w9, sp
ctz w9, wsp
ctz wzr, x0
ctz wzr, x1
ctz wzr, x7
ctz wzr, x30
ctz wzr, xzr
ctz wzr, sp
ctz wzr, wsp
ctz wsp, x0
ctz wsp, x1
ctz wsp, x7
ctz wsp, x30
ctz wsp, xzr
ctz wsp, sp
ctz wsp, w0
ctz wsp, w9
ctz wsp, wzr
ctz wsp, wsp
smax sp, x7, w0
smax x0, x1, wzr
smax x1, sp, wsp
smax x0, wzr, x30
smax x0, x1, w0
smax w0, x1, x30
smax x1, wzr, w0
smax x0, wsp, x1
smax x30, wsp, x0
smax wsp, wsp, w0
smax wzr, x7, xzr
smax w0, x7, wzr
smax x1, wsp, xzr
smax wzr, x7, x1
smax wsp, wsp, x30
smax sp, x1, wzr
smax x1, wsp, x0
smax wsp, x30, w9
smax wzr, w0, sp
smax w9, wsp, w9
smax sp, xzr, x30
smax wsp, xzr, wzr
smax w9, sp, w9
smax xzr, wsp, x1
smax x1, wzr, w0
smax x7, sp, x7
smax w9, w0, x0
smax x1, wzr, wsp
smax sp, sp, sp
smax wsp, w9, wsp
smax w9, x1, x1
smax xzr, w9, x1
smax x0, xzr, wsp
smax w9, xzr, w0
smax sp, x0, w9
smax sp, x7, wsp
smax x1, w9, x0
smax sp, x1, #0
smax w1, x2, #0
smax sp, x1, #1
smax w1, x2, #1
smax sp, x1, #127
smax w1, x2, #127
smax x1, x2, #128
smax w3, w4, #128
smax xzr, x2, #128
smax x3, xzr, #128
smax sp, x1, #128
smax w1, x2, #128
smax x1, x2, #255
smax w3, w4, #255
smax xzr, x2, #255
smax x3, xzr, #255
smax sp, x1, #255
smax w1, x2, #255
smax x1, x2, #256
smax w3, w4, #256
smax xzr, x2, #256
smax x3, xzr, #256
smax sp, x1, #256
smax w1, x2, #256
smax sp, x1, #-1
smax w1, x2, #-1
smax sp, x1, #-128
smax w1, x2, #-128
smax x1, x2, #-129
smax w3, w4, #-129
smax xzr, x2, #-129
smax x3, xzr, #-129
smax sp, x1, #-129
smax w1, x2, #-129
smax sp, x1, #127
smax w1, x2, #127
smax x1, x2, #128
smax w3, w4, #128
smax xzr, x2, #128
smax x3, xzr, #128
smax sp, x1, #128
smax w1, x2, #128
smax x1, x2, #255
smax w3, w4, #255
smax xzr, x2, #255
smax x3, xzr, #255
smax sp, x1, #255
smax w1, x2, #255
smax sp, x1, #0x10
smax w1, x2, #0x10
smax sp, x1, #-0x80
smax w1, x2, #-0x80
smax x1, x2, #2147483648
smax w3, w4, #2147483648
smax xzr, x2, #2147483648
smax x3, xzr, #2147483648
smax sp, x1, #2147483648
smax w1, x2, #2147483648
smin x30, w0, w0
smin w9, x1, x7
smin xzr, x7, w0
smin wzr, xzr, w0
smin sp, w0, x30
smin x0, w9, wsp
smin x0, x7, w0
smin wzr, sp, wsp
smin wsp, sp, x7
smin wzr, wsp, x0
smin x1, w9, w0
smin x30, w9, x7
smin x1, sp, wsp
smin wsp, x7, wzr
smin x1, sp, wsp
smin wsp, w0, x7
smin xzr, sp, wsp
smin sp, w9, x1
smin x1, w9, w9
smin w9, w9, xzr
smin sp, xzr, w9
smin x7, wzr, x0
smin x30, wzr, sp
smin x7, wzr, x0
smin wzr, xzr, x1
smin xzr, wzr, sp
smin x7, sp, x30
smin sp, x30, wsp
smin x30, x30, w0
smin sp, x1, #0
smin w1, x2, #0
smin sp, x1, #1
smin w1, x2, #1
smin sp, x1, #127
smin w1, x2, #127
smin x1, x2, #128
smin w3, w4, #128
smin xzr, x2, #128
smin x3, xzr, #128
smin sp, x1, #128
smin w1, x2, #128
smin x1, x2, #255
smin w3, w4, #255
smin xzr, x2, #255
smin x3, xzr, #255
smin sp, x1, #255
smin w1, x2, #255
smin x1, x2, #256
smin w3, w4, #256
smin xzr, x2, #256
smin x3, xzr, #256
smin sp, x1, #256
smin w1, x2, #256
smin sp, x1, #-1
smin w1, x2, #-1
smin sp, x1, #-128
smin w1, x2, #-128
smin x1, x2, #-129
smin w3, w4, #-129
smin xzr, x2, #-129
smin x3, xzr, #-129
smin sp, x1, #-129
smin w1, x2, #-129
smin sp, x1, #127
smin w1, x2, #127
smin x1, x2, #128
smin w3, w4, #128
smin xzr, x2, #128
smin x3, xzr, #128
smin sp, x1, #128
smin w1, x2, #128
smin x1, x2, #255
smin w3, w4, #255
smin xzr, x2, #255
smin x3, xzr, #255
smin sp, x1, #255
smin w1, x2, #255
smin sp, x1, #0x10
smin w1, x2, #0x10
smin sp, x1, #-0x80
smin w1, x2, #-0x80
smin x1, x2, #2147483648
smin w3, w4, #2147483648
smin xzr, x2, #2147483648
smin x3, xzr, #2147483648
smin sp, x1, #2147483648
smin w1, x2, #2147483648
umax x30, x30, wzr
umax w9, sp, x0
umax x0, xzr, w9
umax xzr, x30, wsp
umax sp, w9, sp
umax sp, x1, x30
umax x1, x30, w9
umax x30, sp, x30
umax w9, wsp, wsp
umax x0, w9, sp
umax x1, x1, w0
umax x30, w9, x7
umax w0, sp, x1
umax wsp, w9, x7
umax wsp, wsp, w9
umax sp, x7, wzr
umax wzr, x7, x0
umax x0, x1, wzr
umax x7, w0, x30
umax x30, xzr, wzr
umax x30, wsp, sp
umax xzr, wzr, w0
umax x7, x0, sp
umax w9, wsp, wzr
umax w0, wzr, x7
umax wzr, x7, wzr
umax wzr, x0, w9
umax x7, wsp, x0
umax w9, wsp, x1
umax wzr, x0, sp
umax w9, x1, wzr
umax sp, x1, #0
umax w1, x2, #0
umax sp, x1, #1
umax w1, x2, #1
umax sp, x1, #127
umax w1, x2, #127
umax sp, x1, #128
umax w1, x2, #128
umax sp, x1, #255
umax w1, x2, #255
umax x1, x2, #256
umax w3, w4, #256
umax xzr, x2, #256
umax x3, xzr, #256
umax sp, x1, #256
umax w1, x2, #256
umax x1, x2, #-1
umax w3, w4, #-1
umax xzr, x2, #-1
umax x3, xzr, #-1
umax sp, x1, #-1
umax w1, x2, #-1
umax x1, x2, #-128
umax w3, w4, #-128
umax xzr, x2, #-128
umax x3, xzr, #-128
umax sp, x1, #-128
umax w1, x2, #-128
umax x1, x2, #-129
umax w3, w4, #-129
umax xzr, x2, #-129
umax x3, xzr, #-129
umax sp, x1, #-129
umax w1, x2, #-129
umax sp, x1, #127
umax w1, x2, #127
umax sp, x1, #128
umax w1, x2, #128
umax sp, x1, #255
umax w1, x2, #255
umax sp, x1, #0x10
umax w1, x2, #0x10
umax x1, x2, #-0x80
umax w3, w4, #-0x80
umax xzr, x2, #-0x80
umax x3, xzr, #-0x80
umax sp, x1, #-0x80
umax w1, x2, #-0x80
umax x1, x2, #2147483648
umax w3, w4, #2147483648
umax xzr, x2, #2147483648
umax x3, xzr, #2147483648
umax sp, x1, #2147483648
umax w1, x2, #2147483648
umin x0, x1, w9
umin sp, wsp, wzr
umin wsp, wzr, x30
umin xzr, w9, wzr
umin x30, wzr, xzr
umin wzr, x30, w9
umin x7, w0, x1
umin w0, w9, sp
umin x1, x30, w0
umin x1, x7, sp
umin w9, x30, x1
umin w0, w9, x7
umin x30, x7, w0
umin wzr, w0, sp
umin w0, x30, sp
umin sp, x1, sp
umin x0, sp, wzr
umin w9, w9, x0
umin w0, sp, wzr
umin wsp, xzr, wzr
umin xzr, x7, w0
umin xzr, w0, x7
umin wzr, wzr, wsp
umin w9, sp, x1
umin w0, x1, xzr
umin x1, wsp, x30
umin w9, x0, sp
umin wzr, w0, xzr
umin wsp, x7, x0
umin wzr, x30, x1
umin sp, x1, #0
umin w1, x2, #0
umin sp, x1, #1
umin w1, x2, #1
umin sp, x1, #127
umin w1, x2, #127
umin sp, x1, #128
umin w1, x2, #128
umin sp, x1, #255
umin w1, x2, #255
umin x1, x2, #256
umin w3, w4, #256
umin xzr, x2, #256
umin x3, xzr, #256
umin sp, x1, #256
umin w1, x2, #256
umin x1, x2, #-1
umin w3, w4, #-1
umin xzr, x2, #-1
umin x3, xzr, #-1
umin sp, x1, #-1
umin w1, x2, #-1
umin x1, x2, #-128
umin w3, w4, #-128
umin xzr, x2, #-128
umin x3, xzr, #-128
umin sp, x1, #-128
umin w1, x2, #-128
umin x1, x2, #-129
umin w3, w4, #-129
umin xzr, x2, #-129
umin x3, xzr, #-129
umin sp, x1, #-129
umin w1, x2, #-129
umin sp, x1, #127
umin w1, x2, #127
umin sp, x1, #128
umin w1, x2, #128
umin sp, x1, #255
umin w1, x2, #255
umin sp, x1, #0x10
umin w1, x2, #0x10
umin x1, x2, #-0x80
umin w3, w4, #-0x80
umin xzr, x2, #-0x80
umin x3, xzr, #-0x80
umin sp, x1, #-0x80
umin w1, x2, #-0x80
umin x1, x2, #2147483648
umin w3, w4, #2147483648
umin xzr, x2, #2147483648
umin x3, xzr, #2147483648
umin sp, x1, #2147483648
umin w1, x2, #2147483648
abs x0
abs x0, x1, x2
smax x0, x1
smax x0, x1, x2, x3
cnt x0, #1
ctz x0, w1
smax x0, x1, x2, lsl #1
umin x0, x1, #x2
//## -
abs x0, x0
abs x1, x1
abs x7, x7
abs x30, x30
abs xzr, xzr
abs sp, sp
abs w0, w0
abs w9, w9
abs wzr, wzr
abs wsp, wsp
cnt x1, x0
cnt x7, x1
cnt x30, x7
cnt xzr, x30
cnt sp, xzr
cnt w0, sp
cnt w9, w0
cnt wzr, w9
cnt wsp, wzr
ctz x0, wsp
ctz x7, x0
ctz x30, x1
ctz xzr, x7
ctz sp, x30
ctz w0, xzr
ctz w9, sp
ctz wzr, w0
ctz wsp, w9
smax x30, wsp, x0
smax wzr, w0, sp
smax sp, sp, sp
smax w3, w4, #0
smax x1, x2, #127
smax w1, x2, #128
smax sp, x1, #256
smax x3, xzr, #-128
smax xzr, x2, #127
smax w3, w4, #255
smax x1, x2, #-0x80
smax w1, x2, #2147483648
smin x0, x7, w0
smin wsp, x7, wzr
smin x30, wzr, sp
smin x3, xzr, #0
smin xzr, x2, #127
smin w3, w4, #255
smin x1, x2, #-1
smin w1, x2, #-128
smin sp, x1, #127
smin x3, xzr, #255
smin xzr, x2, #-0x80
umax w9, sp, x0
umax w0, sp, x1
umax x30, xzr, wzr
umax wzr, x0, sp
umax w1, x2, #0
umax sp, x1, #127
umax x3, xzr, #255
umax xzr, x2, #-1
umax w3, w4, #-129
umax x1, x2, #128
umax w1, x2, #255
umax sp, x1, #-0x80
umin xzr, w9, wzr
umin w0, w9, x7
umin xzr, x0, x7
umin wzr, w0, xzr
umin w3, w4, #1
umin x1, x2, #128
umin w1, x2, #255
umin sp, x1, #-1
umin x3, xzr, #-129
umin xzr, x2, #128
umin w3, w4, #0x10
umin x1, x2, #2147483648
smax x0, x1, x2, x3
//## +cpa
addpt xzr, sp, x2
addpt x15, x15, w1
addpt x0, x0, sp
addpt xzr, xzr, x2
addpt xzr, x30, x2
addpt x30, x0, sp
addpt sp, x30, sp
addpt x30, xzr, w1
addpt x30, xzr, x15
addpt x15, x2, w1
addpt sp, sp, sp
addpt x0, sp, sp
addpt x0, x0, sp
addpt x30, xzr, sp
addpt x15, xzr, x2
addpt xzr, x15, x2
addpt xzr, x0, x0
addpt x30, xzr, x0
addpt x0, xzr, xzr
addpt x2, sp, sp
addpt x0, x1, x2, lsl #-1
addpt x0, x1, x2, lsl #8
addpt x0, x1, x2, lsl #9
addpt x0, x1, x2, lsr #1
addpt x0, x1, x2, uxtx #1
addpt x0, x1, x2, lsl
addpt x0, x1, #2
addpt x0, x1
addpt x0, x1, x2, lsl #1, #2
subpt xzr, x30, w1
subpt x2, x15, sp
subpt xzr, sp, x2
subpt sp, x30, sp
subpt sp, xzr, x2
subpt xzr, xzr, xzr
subpt sp, sp, sp
subpt sp, xzr, sp
subpt x0, x30, w1
subpt xzr, x0, sp
subpt xzr, x0, sp
subpt x0, xzr, sp
subpt xzr, x2, x15
subpt x15, sp, sp
subpt xzr, x2, x0
subpt sp, x2, sp
subpt x30, x15, sp
subpt xzr, x15, x30
subpt x30, x30, w1
subpt x0, xzr, x2
subpt x0, x1, x2, lsl #-1
subpt x0, x1, x2, lsl #8
subpt x0, x1, x2, lsl #9
subpt x0, x1, x2, lsr #1
subpt x0, x1, x2, uxtx #1
subpt x0, x1, x2, lsl
subpt x0, x1, #2
subpt x0, x1
subpt x0, x1, x2, lsl #1, #2
maddpt x15, x30, x0, w0
maddpt x0, x2, sp, xzr
maddpt w0, sp, xzr, x15
maddpt x0, sp, x15, x2
maddpt x2, x0, x30, sp
maddpt x30, x30, x15, sp
maddpt x15, x0, w0, x15
maddpt x0, x15, w0, x15
maddpt w0, x30, x0, x2
maddpt sp, x0, sp, x15
maddpt x30, w0, xzr, x0
maddpt x15, x30, w0, x15
maddpt w0, x0, x15, x0
maddpt x0, w0, sp, x15
maddpt sp, x2, x2, x15
maddpt w0, x15, w0, x30
maddpt x0, w0, w0, sp
maddpt sp, x0, x0, sp
maddpt x30, x30, xzr, w0
maddpt x2, sp, w0, x15
maddpt x15, x15, x15, sp
maddpt sp, sp, x15, x30
maddpt sp, x2, x15, x30
maddpt xzr, sp, x30, x0
maddpt x2, sp, x2, x0
maddpt x2, xzr, w0, x30
maddpt w0, x30, x30, x2
maddpt x0, x1, x2
maddpt x0, x1, x2, x3, x4
maddpt x0, x1, x2, #3
msubpt w0, xzr, x2, x0
msubpt sp, w0, x30, x30
msubpt x30, sp, xzr, x2
msubpt x30, x15, x15, w0
msubpt x15, x2, sp, xzr
msubpt xzr, sp, w0, w0
msubpt w0, x2, x0, x15
msubpt x2, x30, x30, sp
msubpt x30, x30, x15, w0
msubpt w0, w0, x0, x2
msubpt x0, x30, sp, w0
msubpt w0, x30, xzr, x30
msubpt x0, x0, x30, w0
msubpt xzr, w0, x30, x30
msubpt x2, w0, x0, x2
msubpt x2, x2, xzr, sp
msubpt x0, w0, sp, sp
msubpt sp, w0, w0, x30
msubpt x0, xzr, w0, x0
msubpt x0, w0, x2, x2
msubpt xzr, x0, sp, sp
msubpt x15, x2, sp, x15
msubpt xzr, sp, x30, sp
msubpt w0, x0, x0, x0
msubpt x30, x15, x2, w0
msubpt sp, w0, x2, x30
msubpt x0, x30, sp, sp
msubpt x30, sp, sp, x30
msubpt x0, x15, x2, sp
msubpt x0, sp, x15, sp
msubpt x30, x15, sp, x30
msubpt x0, x1, x2
msubpt x0, x1, x2, x3, x4
msubpt x0, x1, x2, #3
//## -
addpt x2, x2, x15
addpt sp, x2, x2
addpt x15, x15, x15
addpt x2, sp, sp
addpt x0, x1, x2, uxtx #1
subpt x0, sp, xzr
subpt sp, x30, x15
subpt x15, sp, x0
subpt x0, x1, x2, lsl #6
maddpt x2, x2, x0, xzr
maddpt x15, x15, x0, x30
maddpt x30, x0, xzr, x2
maddpt x0, x1, x2, #3
msubpt w0, w0, x0, x2
msubpt xzr, sp, x30, sp
msubpt x0, sp, x15, sp
//## +wfxt
wfet sp
wfet w0
wfet w9
wfet wzr
wfet wsp
wfet
wfet #1
wfet x0, x1
wfit sp
wfit w0
wfit w9
wfit wzr
wfit wsp
wfit
wfit #1
wfit x0, x1
//## -
wfet x0
wfet x1
wfet x7
wfet x30
wfet xzr
wfet sp
wfet w0
wfet w9
wfet wzr
wfet wsp
wfet x16
wfet x29
wfet
wfet #1
wfet x0, x1
wfit x0
wfit x1
wfit x7
wfit x30
wfit xzr
wfit sp
wfit w0
wfit w9
wfit wzr
wfit wsp
wfit x16
wfit x29
wfit
wfit #1
wfit x0, x1
//## -
chkfeat x0
chkfeat xzr
chkfeat w16
chkfeat
chkfeat x16, x16
chkfeat sp
chkfeat #16
//## -
rprfm #64, x1, [x2]
rprfm #-1, x1, [x2]
rprfm plil1keep, x1, [x2]
rprfm pldl1keep, x1, [x2]
rprfm pstl1keep, x1, [x2]
rprfm pldkeep, sp, [x3]
rprfm pldkeep, w0, [x3]
rprfm pldkeep, w9, [x3]
rprfm pldkeep, wzr, [x3]
rprfm pldkeep, wsp, [x3]
rprfm #9, x2, [xzr]
rprfm #9, x2, [w3]
rprfm #9, x2, [x3, #0]
rprfm #9, x2, [x3, #8]
rprfm #9, x2, [x3, x4]
rprfm #9, x2, [x3]!
rprfm #9, x2, [x3], #8
rprfm #9, x2, x3
rprfm #9, x2, [x3, x4, lsl #2]
rprfm pldkeep, x1
rprfm pldkeep
rprfm pldkeep, x1, [x2], x3
//## +xs
dsb oshnxsx
dsb nxs
dsb #17
dsb #18
dsb #19
dsb #21
dsb #22
dsb #23
dsb #25
dsb #26
dsb #27
dsb #29
dsb #30
dsb #31
dsb #32
dsb #33
dsb #35
dsb #36
dsb #40
dsb #44
dsb #-1
dsb #-4
dsb #64
dmb oshnxs
dmb #16
isb #16
isb oshnxs
dsb
dsb #16, #20
dsb sy, sy
//## -
dsb oshnxs
dsb nshnxs
dsb ishnxs
dsb synxs
dsb OSHNXS
dsb oshnxsx
dsb nxs
dsb #16
dsb #17
dsb #18
dsb #19
dsb #20
dsb #21
dsb #22
dsb #23
dsb #24
dsb #25
dsb #26
dsb #27
dsb #28
dsb #29
dsb #30
dsb #31
dsb #32
dsb #33
dsb #35
dsb #36
dsb #40
dsb #44
dsb #-1
dsb #-4
dsb #64
dmb oshnxs
dmb #16
isb #16
isb oshnxs
dsb
dsb #16, #20
dsb sy, sy
//## +hbc
bc.xx .
bc. .
bc.ne .+1048576
bc.ne .-1048580
bc.ne .+2
bc.ne .+1
bc.ne x0
bceq .
bc .
bc.eq
bc.eq ., .
bc.eq #4,#8
//## -
bc.eq .
bc.ne .
bc.cs .
bc.hs .
bc.cc .
bc.lo .
bc.mi .
bc.pl .
bc.vs .
bc.vc .
bc.hi .
bc.ls .
bc.ge .
bc.lt .
bc.gt .
bc.le .
bc.al .
bc.nv .
bc.xx .
bc. .
bc.EQ .
bc.ne .+4
bc.ne .-4
bc.ne .+8
bc.ne .+1048572
bc.ne .-1048576
bc.ne .+1048576
bc.ne .-1048580
bc.ne .+2
bc.ne .+1
bc.ne .+0x7fffc
bc.ne #8
bc.ne 8
bc.ne #-4
bc.ne x0
bceq .
bc .
bc.eq
bc.eq ., .
bc.eq #4,#8

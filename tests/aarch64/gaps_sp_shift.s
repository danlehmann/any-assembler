//## -
add sp, sp, x2, lsl #2
add x0, sp, x2, lsl #2
add sp, x1, x2, lsl #2
add wsp, wsp, w2, lsl #2
add w0, wsp, w2, lsl #2
adds x0, sp, x2, lsl #2
adds w0, wsp, w2, lsl #2
sub sp, sp, x2, lsl #2
sub x0, sp, x2, lsl #2
sub sp, x1, x2, lsl #2
sub wsp, wsp, w2, lsl #2
sub w0, wsp, w2, lsl #2
subs x0, sp, x2, lsl #2
subs w0, wsp, w2, lsl #2
cmp sp, x2, lsl #1
cmp wsp, w2, lsl #1
cmn sp, x2, lsl #1
cmn wsp, w2, lsl #1
add x0, x1, x2, lsr #2
adds x0, x1, x2, asr #1
add sp, sp, x2
add sp, sp, x2, uxtx #1
add x0, sp, x2, lsl #1

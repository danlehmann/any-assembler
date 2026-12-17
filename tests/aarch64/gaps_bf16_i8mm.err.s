//## +bf16
bfcvt s0, s1
bfcvt h0, d1
bfcvt h0, h1
bfcvt s0, h1
bfcvt h0, w1
bfcvt h0
bfcvt h0, s1, s2
bfcvt v0.4h, v1.4s
bfcvtn v0.4h, v1.8h
bfcvtn v0.4h, v1.2s
bfcvtn v0.4h, v1.2d
bfcvtn v0.8h, v1.4s
bfcvtn v0.8h, v1.8h
bfcvtn v0.8h, v1.2s
bfcvtn v0.8h, v1.2d
bfcvtn v0.2s, v1.4s
bfcvtn v0.2s, v1.8h
bfcvtn v0.2s, v1.2s
bfcvtn v0.2s, v1.2d
bfcvtn v0.4s, v1.4s
bfcvtn v0.4s, v1.8h
bfcvtn v0.4s, v1.2s
bfcvtn v0.4s, v1.2d
bfcvtn2 v0.4h, v1.4s
bfcvtn2 v0.4h, v1.8h
bfcvtn2 v0.4h, v1.2s
bfcvtn2 v0.4h, v1.2d
bfcvtn2 v0.8h, v1.8h
bfcvtn2 v0.8h, v1.2s
bfcvtn2 v0.8h, v1.2d
bfcvtn2 v0.2s, v1.4s
bfcvtn2 v0.2s, v1.8h
bfcvtn2 v0.2s, v1.2s
bfcvtn2 v0.2s, v1.2d
bfcvtn2 v0.4s, v1.4s
bfcvtn2 v0.4s, v1.8h
bfcvtn2 v0.4s, v1.2s
bfcvtn2 v0.4s, v1.2d
bfdot v0.2s, v1.4h, v2.2h[4]
bfdot v0.2s, v1.8h, v2.4h
bfdot v0.4s, v1.4h, v2.4h
bfdot v0.4s, v1.8h, v2.h[1]
bfdot v0.4s, v1.8h, v2.4h
bfdot v0.2d, v1.4h, v2.4h
bfdot v0.4s, v1.8h
bfdot v0.4s, v1.8h, v2.8h, v3.8h
bfdot v0.4s, v1.8h, v2.2h
bfdot v0.4s, v1.8h, v2.2h[-1]
bfmmla v0.2s, v1.4h, v2.4h
bfmmla v0.4s, v1.4h, v2.4h
bfmmla v0.4s, v1.8h, v2.4s
bfmmla v0.4s, v1.16b, v2.16b
bfmlalb v30.4s, v1.8h, v3.h[-1]
bfmlalb v30.4s, v30.8h, v3.h[8]
bfmlalb v0.4s, v1.8h, v16.h[0]
bfmlalb v0.4s, v1.8h, v31.h[7]
bfmlalb v0.4s, v1.4h, v2.4h
bfmlalb v0.2s, v1.4h, v2.4h
bfmlalb v0.4s, v1.8h, v2.8h[1]
bfmlalb v0.4s, v1.8h, v2.s[1]
bfmlalb v0.4s, v1.8h, v2.h
bfmlalb v0.8h, v1.8h, v2.8h
bfmlalt v31.4s, v16.8h, v15.h[-1]
bfmlalt v30.4s, v30.8h, v15.h[8]
bfmlalt v0.4s, v1.8h, v16.h[0]
bfmlalt v0.4s, v1.8h, v31.h[7]
bfmlalt v0.4s, v1.4h, v2.4h
bfmlalt v0.2s, v1.4h, v2.4h
bfmlalt v0.4s, v1.8h, v2.8h[1]
bfmlalt v0.4s, v1.8h, v2.s[1]
bfmlalt v0.4s, v1.8h, v2.h
bfmlalt v0.8h, v1.8h, v2.8h
//## +fp16,+neon
bfcvt h15, s31
bfcvt h1, s1
bfcvt s0, s1
bfcvt h0
bfcvtn v16.4h, v31.4s
bfcvtn v0.4h, v1.2s
bfcvtn v0.8h, v1.2d
bfcvtn v0.4s, v1.4s
bfcvtn2 v30.8h, v30.4s
bfcvtn2 v0.4h, v1.8h
bfcvtn2 v0.8h, v1.2s
bfcvtn2 v0.2s, v1.2d
bfdot v16.2s, v0.4h, v0.4h
bfdot v2.4s, v15.8h, v0.8h
bfdot v2.2s, v0.4h, v0.2h[0]
bfdot v15.4s, v30.8h, v15.2h[3]
bfdot v1.2s, v1.4h, v30.4h
bfdot v31.4s, v1.8h, v15.8h
bfdot v1.2s, v15.4h, v31.2h[0]
bfdot v0.4s, v1.8h, v2.h[1]
bfdot v0.4s, v1.8h, v2.2h
bfmmla v0.4s, v0.8h, v1.8h
bfmmla v0.4s, v1.16b, v2.16b
bfmlalb v31.4s, v15.8h, v1.8h
bfmlalb v16.4s, v1.8h, v15.h[3]
bfmlalb v30.4s, v30.8h, v3.h[8]
bfmlalb v0.4s, v1.8h, v2.8h[1]
bfmlalt v16.4s, v15.8h, v2.8h
bfmlalt v0.4s, v2.8h, v0.h[0]
bfmlalt v2.4s, v16.8h, v15.h[5]
bfmlalt v0.4s, v1.8h, v31.h[7]
bfmlalt v0.4s, v1.8h, v2.h
//## -
bfcvt h15, s31
bfcvt h15, s30
bfcvt h0, w1
bfcvtn v30.4h, v30.4s
bfcvtn v0.8h, v1.8h
bfcvtn v0.4s, v1.4s
bfcvtn2 v1.8h, v16.4s
bfcvtn2 v0.8h, v1.8h
bfcvtn2 v0.4s, v1.4s
bfdot v2.4s, v15.8h, v16.2h[1]
bfdot v2.2s, v0.4h, v0.2h[0]
bfdot v1.4s, v31.8h, v30.8h
bfdot v16.2s, v1.4h, v30.4h
bfdot v0.4s, v1.8h, v1.2h[3]
bfdot v0.4s, v1.8h
bfmmla v0.4s, v0.8h, v1.8h
bfmlalb v2.4s, v16.8h, v15.8h
bfmlalb v1.4s, v30.8h, v15.h[2]
bfmlalb v0.4s, v1.8h, v16.h[0]
bfmlalb v0.8h, v1.8h, v2.8h
bfmlalt v0.4s, v2.8h, v0.h[0]
bfmlalt v1.4s, v15.8h, v3.h[7]
bfmlalt v0.4s, v1.8h, v2.s[1]
//## +i8mm
bfcvt h15, s31
bfcvt h31, s16
bfcvt h0, h1
bfcvtn v15.4h, v2.4s
bfcvtn v0.4h, v1.8h
bfcvtn v0.8h, v1.2d
bfcvtn v0.4s, v1.8h
bfcvtn2 v1.8h, v16.4s
bfcvtn2 v0.8h, v1.4s
bfcvtn2 v0.2s, v1.2s
bfdot v16.2s, v0.4h, v0.4h
bfdot v30.2s, v0.4h, v15.2h[2]
bfdot v15.2s, v0.4h, v0.4h
bfdot v2.2s, v2.4h, v0.2h[2]
bfdot v16.2s, v1.4h, v30.4h
bfdot v1.2s, v15.4h, v31.2h[0]
bfdot v0.4s, v1.8h, v2.4h
bfmmla v2.4s, v0.8h, v31.8h
bfmmla v0.4s, v1.4h, v2.4h
bfmlalb v31.4s, v16.8h, v1.8h
bfmlalb v16.4s, v1.8h, v15.h[3]
bfmlalb v0.4s, v1.8h, v16.h[0]
bfmlalb v0.4s, v1.8h, v2.h
bfmlalt v15.4s, v16.8h, v30.8h
bfmlalt v0.4s, v1.8h, v3.h[4]
bfmlalt v0.4s, v1.8h, v31.h[7]
bfmlalt v0.8h, v1.8h, v2.8h
//## +i8mm
smmla v0.2s, v1.8b, v2.8b
smmla v0.4s, v1.8b, v2.8b
smmla v0.4s, v1.16b, v2.8b
smmla v0.4s, v1.16b, v2.4s
smmla v0.4s, v1.16b
smmla v0.4s, v1.16b, v2.16b, v3.16b
smmla v0.4s, v1.16b, v2.4b[0]
ummla v0.2s, v1.8b, v2.8b
ummla v0.4s, v1.8b, v2.8b
ummla v0.4s, v1.16b, v2.8b
ummla v0.4s, v1.16b, v2.4s
ummla v0.4s, v1.16b
ummla v0.4s, v1.16b, v2.16b, v3.16b
ummla v0.4s, v1.16b, v2.4b[0]
usmmla v0.2s, v1.8b, v2.8b
usmmla v0.4s, v1.8b, v2.8b
usmmla v0.4s, v1.16b, v2.8b
usmmla v0.4s, v1.16b, v2.4s
usmmla v0.4s, v1.16b
usmmla v0.4s, v1.16b, v2.16b, v3.16b
usmmla v0.4s, v1.16b, v2.4b[0]
usdot v15.2s, v0.8b, v1.4b[-1]
usdot v30.4s, v0.16b, v15.4b[-1]
usdot v1.2s, v30.8b, v15.4b[4]
usdot v31.4s, v31.16b, v31.4b[4]
usdot v1.2s, v1.8b, v15.4b[5]
usdot v1.4s, v16.16b, v2.4b[5]
usdot v0.2s, v1.16b, v2.4b[0]
usdot v0.4s, v1.8b, v2.4b[0]
usdot v0.4s, v1.16b, v2.4b
usdot v0.4s, v1.16b, v2.b[0]
usdot v0.2d, v1.16b, v2.4b[0]
usdot v0.4s, v1.16b, v2.16b[1]
usdot v0.4s, v1.16b, v32.4b[1]
sudot v1.2s, v1.8b, v1.4b[-1]
sudot v15.4s, v2.16b, v31.4b[-1]
sudot v15.2s, v2.8b, v0.4b[4]
sudot v31.4s, v0.16b, v2.4b[4]
sudot v31.2s, v16.8b, v0.4b[5]
sudot v30.4s, v30.16b, v2.4b[5]
sudot v0.2s, v1.16b, v2.4b[0]
sudot v0.4s, v1.8b, v2.4b[0]
sudot v0.4s, v1.16b, v2.16b
sudot v0.4s, v1.16b, v2.4b
sudot v0.4s, v1.16b, v2.b[0]
sudot v0.2d, v1.16b, v2.4b[0]
sudot v0.4s, v1.16b, v2.16b[1]
sudot v0.4s, v1.16b, v32.4b[1]
//## +bf16
smmla v16.4s, v16.16b, v1.16b
smmla v16.4s, v30.16b, v0.16b
smmla v0.4s, v1.16b, v2.4s
ummla v15.4s, v0.16b, v30.16b
ummla v0.4s, v30.16b, v30.16b
ummla v0.4s, v1.16b, v2.4s
usmmla v30.4s, v1.16b, v31.16b
usmmla v31.4s, v0.16b, v31.16b
usmmla v0.4s, v1.16b, v2.4s
usdot v15.2s, v16.8b, v0.8b
usdot v0.2s, v30.8b, v0.8b
usdot v15.2s, v15.8b, v31.8b
usdot v15.2s, v0.8b, v1.4b[-1]
usdot v2.2s, v2.8b, v1.4b[1]
usdot v15.2s, v1.8b, v2.4b[3]
usdot v1.2s, v1.8b, v15.4b[5]
usdot v0.4s, v1.16b, v2.16b
usdot v0.4s, v1.16b, v2.16b[1]
sudot v31.2s, v0.8b, v30.4b[0]
sudot v31.2s, v15.8b, v15.4b[2]
sudot v15.2s, v2.8b, v0.4b[4]
sudot v0.2s, v1.16b, v2.4b[0]
sudot v0.4s, v1.16b, v2.b[0]
//## -
smmla v16.4s, v16.16b, v1.16b
smmla v0.4s, v1.8b, v2.8b
ummla v15.4s, v0.16b, v30.16b
ummla v0.4s, v1.8b, v2.8b
usmmla v30.4s, v1.16b, v31.16b
usmmla v0.4s, v1.8b, v2.8b
usdot v15.2s, v16.8b, v0.8b
usdot v2.2s, v15.8b, v30.8b
usdot v15.2s, v0.8b, v1.4b[-1]
usdot v16.2s, v1.8b, v31.4b[2]
usdot v1.2s, v1.8b, v15.4b[5]
usdot v0.4s, v1.16b, v2.b[0]
sudot v31.2s, v0.8b, v30.4b[0]
sudot v30.2s, v2.8b, v30.4b[3]
sudot v0.2s, v1.16b, v2.4b[0]
sudot v0.4s, v1.16b, v2.16b[1]
//## +dotprod
smmla v16.4s, v16.16b, v1.16b
smmla v0.2s, v1.8b, v2.8b
smmla v0.4s, v1.16b, v2.16b, v3.16b
ummla v16.4s, v2.16b, v30.16b
ummla v0.4s, v1.16b, v2.4s
usmmla v2.4s, v2.16b, v0.16b
usmmla v0.4s, v1.8b, v2.8b
usmmla v0.4s, v1.16b, v2.4b[0]
usdot v0.2s, v30.8b, v0.8b
usdot v16.4s, v0.16b, v16.16b
usdot v31.2s, v16.8b, v30.4b[0]
usdot v2.4s, v30.16b, v15.4b[2]
usdot v1.2s, v1.8b, v15.4b[5]
usdot v0.4s, v1.16b, v2.4b
sudot v1.2s, v1.8b, v1.4b[-1]
sudot v15.4s, v2.16b, v1.4b[1]
sudot v15.2s, v2.8b, v0.4b[4]
sudot v0.4s, v1.8b, v2.4b[0]
sudot v0.4s, v1.16b, v2.16b[1]
//## +fptoint
frint32z v0.1d, v30.1d
frint32z v1.4h, v15.4h
frint32z v15.8h, v1.8h
frint32z v0.8b, v31.8b
frint32z v31.16b, v2.16b
frint32z v1.1s, v31.1s
frint32z v0.4s, v1.2s
frint32z h0, h1
frint32z v0.4s
frint32z v0.4s, v1.4s, v2.4s
frint32z d0, s1
frint32z x0, x1
frint32z v0.d, v1.d
frint32z v0.4s, #0
frint32x v0.1d, v30.1d
frint32x v16.4h, v30.4h
frint32x v30.8h, v31.8h
frint32x v2.8b, v0.8b
frint32x v30.16b, v1.16b
frint32x v1.1s, v31.1s
frint32x v0.4s, v1.2s
frint32x h0, h1
frint32x v0.4s
frint32x v0.4s, v1.4s, v2.4s
frint32x d0, s1
frint32x x0, x1
frint32x v0.d, v1.d
frint32x v0.4s, #0
frint64z v15.1d, v16.1d
frint64z v30.4h, v0.4h
frint64z v1.8h, v1.8h
frint64z v2.8b, v31.8b
frint64z v2.16b, v16.16b
frint64z v30.1s, v16.1s
frint64z v0.4s, v1.2s
frint64z h0, h1
frint64z v0.4s
frint64z v0.4s, v1.4s, v2.4s
frint64z d0, s1
frint64z x0, x1
frint64z v0.d, v1.d
frint64z v0.4s, #0
frint64x v31.1d, v30.1d
frint64x v1.4h, v0.4h
frint64x v15.8h, v30.8h
frint64x v15.8b, v1.8b
frint64x v15.16b, v15.16b
frint64x v1.1s, v30.1s
frint64x v0.4s, v1.2s
frint64x h0, h1
frint64x v0.4s
frint64x v0.4s, v1.4s, v2.4s
frint64x d0, s1
frint64x x0, x1
frint64x v0.d, v1.d
frint64x v0.4s, #0
//## -
frint32z v16.2s, v2.2s
frint32z v15.8h, v1.8h
frint32z d0, d1
frint32z d0, s1
frint32x v0.4s, v30.4s
frint32x v2.8b, v0.8b
frint32x s0, s1
frint32x x0, x1
frint64z v0.2d, v31.2d
frint64z v2.16b, v16.16b
frint64z h0, h1
frint64z v0.d, v1.d
frint64x v31.1d, v30.1d
frint64x v1.1s, v30.1s
frint64x v0.4s
frint64x v0.4s, #0
//## +fp16
frint32z v16.2s, v2.2s
frint32z v1.4h, v15.4h
frint32z v1.1s, v31.1s
frint32z h0, h1
frint32z x0, x1
frint32x v0.4s, v30.4s
frint32x v30.8h, v31.8h
frint32x v0.4s, v1.2s
frint32x v0.4s
frint32x v0.d, v1.d
frint64z v0.2d, v31.2d
frint64z v2.8b, v31.8b
frint64z d0, d1
frint64z v0.4s, v1.4s, v2.4s
frint64z v0.4s, #0
frint64x v31.1d, v30.1d
frint64x v15.16b, v15.16b
frint64x s0, s1
frint64x d0, s1

//## +bf16
bfcvt h15, s31
bfcvt h16, s31
bfcvt h31, s15
bfcvt h15, s16
bfcvt h31, s16
bfcvt h1, s1
bfcvt h31, s16
bfcvt h15, s30
bfcvt h16, s31
bfcvt h1, s0
bfcvtn v15.4h, v2.4s
bfcvtn v1.4h, v0.4s
bfcvtn v16.4h, v31.4s
bfcvtn v30.4h, v30.4s
bfcvtn v0.4h, v16.4s
bfcvtn v0.4h, v1.4s
bfcvtn2 v15.8h, v15.4s
bfcvtn2 v30.8h, v30.4s
bfcvtn2 v16.8h, v30.4s
bfcvtn2 v1.8h, v16.4s
bfcvtn2 v0.8h, v31.4s
bfcvtn2 v0.8h, v1.4s
bfdot v16.2s, v0.4h, v0.4h
bfdot v0.4s, v1.8h, v1.8h
bfdot v16.2s, v0.4h, v31.2h[3]
bfdot v2.4s, v15.8h, v16.2h[1]
bfdot v16.2s, v1.4h, v30.4h
bfdot v2.4s, v15.8h, v0.8h
bfdot v30.2s, v0.4h, v15.2h[2]
bfdot v15.4s, v16.8h, v31.2h[0]
bfdot v30.2s, v2.4h, v2.4h
bfdot v31.4s, v1.8h, v16.8h
bfdot v2.2s, v0.4h, v0.2h[0]
bfdot v15.4s, v0.8h, v31.2h[2]
bfdot v15.2s, v0.4h, v0.4h
bfdot v31.4s, v30.8h, v0.8h
bfdot v1.2s, v1.4h, v0.2h[3]
bfdot v15.4s, v30.8h, v15.2h[3]
bfdot v0.2s, v16.4h, v30.4h
bfdot v1.4s, v31.8h, v30.8h
bfdot v2.2s, v2.4h, v0.2h[2]
bfdot v2.4s, v0.8h, v15.2h[0]
bfdot v1.2s, v1.4h, v30.4h
bfdot v0.4s, v0.8h, v0.8h
bfdot v15.2s, v31.4h, v15.2h[1]
bfdot v30.4s, v16.8h, v1.2h[3]
bfdot v16.2s, v1.4h, v30.4h
bfdot v31.4s, v1.8h, v15.8h
bfdot v30.2s, v15.4h, v0.2h[3]
bfdot v15.4s, v1.8h, v0.2h[2]
bfdot v31.2s, v31.4h, v16.4h
bfdot v2.4s, v0.8h, v1.8h
bfdot v1.2s, v15.4h, v31.2h[0]
bfdot v0.4s, v1.8h, v1.2h[3]
bfmmla v2.4s, v0.8h, v31.8h
bfmmla v16.4s, v2.8h, v31.8h
bfmmla v2.4s, v15.8h, v0.8h
bfmmla v0.4s, v0.8h, v1.8h
bfmmla v16.4s, v30.8h, v1.8h
bfmlalb v0.4s, v16.8h, v2.8h
bfmlalb v2.4s, v16.8h, v15.8h
bfmlalb v1.4s, v16.8h, v15.8h
bfmlalb v31.4s, v16.8h, v1.8h
bfmlalb v31.4s, v15.8h, v1.8h
bfmlalb v1.4s, v31.8h, v15.h[0]
bfmlalb v1.4s, v30.8h, v0.h[1]
bfmlalb v1.4s, v30.8h, v15.h[2]
bfmlalb v16.4s, v1.8h, v15.h[3]
bfmlalb v15.4s, v15.8h, v15.h[4]
bfmlalb v0.4s, v15.8h, v0.h[5]
bfmlalb v0.4s, v0.8h, v0.h[6]
bfmlalb v16.4s, v2.8h, v0.h[7]
bfmlalt v2.4s, v15.8h, v31.8h
bfmlalt v16.4s, v15.8h, v2.8h
bfmlalt v16.4s, v1.8h, v30.8h
bfmlalt v0.4s, v1.8h, v1.8h
bfmlalt v15.4s, v16.8h, v30.8h
bfmlalt v0.4s, v2.8h, v0.h[0]
bfmlalt v1.4s, v30.8h, v0.h[1]
bfmlalt v0.4s, v2.8h, v3.h[2]
bfmlalt v15.4s, v1.8h, v0.h[3]
bfmlalt v0.4s, v1.8h, v3.h[4]
bfmlalt v2.4s, v16.8h, v15.h[5]
bfmlalt v1.4s, v0.8h, v3.h[6]
bfmlalt v1.4s, v15.8h, v3.h[7]
//## +i8mm
smmla v16.4s, v16.16b, v1.16b
smmla v16.4s, v0.16b, v0.16b
smmla v15.4s, v2.16b, v30.16b
smmla v2.4s, v0.16b, v0.16b
smmla v16.4s, v30.16b, v0.16b
ummla v15.4s, v0.16b, v30.16b
ummla v2.4s, v2.16b, v1.16b
ummla v0.4s, v0.16b, v15.16b
ummla v16.4s, v2.16b, v30.16b
ummla v0.4s, v30.16b, v30.16b
usmmla v30.4s, v1.16b, v31.16b
usmmla v2.4s, v2.16b, v0.16b
usmmla v30.4s, v15.16b, v0.16b
usmmla v31.4s, v31.16b, v15.16b
usmmla v31.4s, v0.16b, v31.16b
usdot v15.2s, v16.8b, v0.8b
usdot v16.4s, v30.16b, v15.16b
usdot v15.2s, v16.8b, v0.8b
usdot v16.4s, v0.16b, v0.16b
usdot v0.2s, v30.8b, v0.8b
usdot v2.4s, v15.16b, v30.16b
usdot v2.2s, v15.8b, v30.8b
usdot v30.4s, v16.16b, v15.16b
usdot v15.2s, v15.8b, v31.8b
usdot v16.4s, v0.16b, v16.16b
usdot v31.2s, v16.8b, v0.8b
usdot v2.4s, v16.16b, v0.16b
usdot v31.2s, v16.8b, v30.4b[0]
usdot v15.4s, v2.16b, v0.4b[0]
usdot v2.2s, v2.8b, v1.4b[1]
usdot v30.4s, v16.16b, v1.4b[1]
usdot v16.2s, v1.8b, v31.4b[2]
usdot v2.4s, v30.16b, v15.4b[2]
usdot v15.2s, v1.8b, v2.4b[3]
usdot v15.4s, v30.16b, v2.4b[3]
usdot v0.4s, v1.16b, v2.16b
sudot v31.2s, v0.8b, v30.4b[0]
sudot v0.4s, v2.16b, v31.4b[0]
sudot v1.2s, v0.8b, v15.4b[1]
sudot v15.4s, v2.16b, v1.4b[1]
sudot v31.2s, v15.8b, v15.4b[2]
sudot v30.4s, v16.16b, v15.4b[2]
sudot v30.2s, v2.8b, v30.4b[3]
sudot v31.4s, v31.16b, v16.4b[3]
//## +fptoint
frint32z v16.2s, v2.2s
frint32z v2.4s, v30.4s
frint32z v31.2d, v16.2d
frint32z d0, d1
frint32z s0, s1
frint32x v1.2s, v31.2s
frint32x v0.4s, v30.4s
frint32x v0.2d, v15.2d
frint32x d0, d1
frint32x s0, s1
frint64z v15.2s, v2.2s
frint64z v1.4s, v30.4s
frint64z v0.2d, v31.2d
frint64z d0, d1
frint64z s0, s1
frint64x v16.2s, v16.2s
frint64x v31.4s, v1.4s
frint64x v15.2d, v31.2d
frint64x d0, d1
frint64x s0, s1

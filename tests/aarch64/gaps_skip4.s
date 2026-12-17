//## -
.skip (e - s)
s: .skip (f - e)
e: nop
nop
f: nop
//## -
.skip (d - c)
c: .skip (e - d)
d: .skip (f - e)
e: .skip (g - f)
f: nop
g: nop
//## -
.skip (c - b)
b: .skip (d - c)
c: .skip (e - d)
d: .skip (f - e)
e: .skip (g - f)
f: .skip (h - g)
g: nop
h: nop
//## -
.skip (b - a)
a: .skip (c - b)
b: .skip (d - c)
c: .skip (e - d)
d: .skip (f - e)
e: .skip (g - f)
f: .skip (h - g)
g: .skip (i - h)
h: .skip (j - i)
i: nop
nop
j: nop

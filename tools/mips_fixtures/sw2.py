import sys
w=int(sys.argv[1])
vals=[0,1,-1,2,0x7fff,0x8000,0xffff,0x10000,0x7fffffff,0x80000000,0x80000001,0xfffffffe,0xffffffff,0x100000000,0x123456789,-0x8000,-0x8001,-0x80000000,-0x80000001,0x7fffffffffffffff,0xffffffffffffffff]
ms3=["addu","add","sub","subu","and","or","xor","nor","slt","sltu","seq","sne","sge","sgt","sle","sgeu","sgtu","sleu","div","divu","rem","remu","mul","rol","ror"]
ms64=["daddu","dadd","dsub","dsubu","ddiv","ddivu","drem","dremu","dmul","drol","dror"]
regs=[("$4","$5"),("$4","$4"),("$0","$5"),("$4","$0"),("$1","$5"),("$4","$1"),("$0","$0")]
out=[]
for v in vals:
    for m in ms3+(ms64 if w==64 else []):
        for d,s in regs: out.append(f"{m} {d}, {s}, {v}")
        out.append(f"{m} $4, {v}")
    for m in ["beq","bne","blt","ble","bgt","bge","bltu","bleu","bgtu","bgeu","beql","bnel","bltl","bgtul"]:
        out.append(f"{m} $4, {v}, foo"); out.append(f"{m} $0, {v}, foo"); out.append(f"{m} $1, {v}, foo")
    for m in ["lw","lb","sw","sb","lh","lhu","lbu","sh"]+(["ld","sd","lwu"] if w==64 else []):
        out.append(f"{m} $4, {v}($5)"); out.append(f"{m} $4, {v}($4)"); out.append(f"{m} $4, {v}"); out.append(f"{m} $0, {v}($4)")
    out.append(f"li $4, {v}"); out.append(f"li $0, {v}")
    if w==64: out.append(f"dli $4, {v}")
# register-register forms with $0/$at
for m in ms3+(ms64 if w==64 else []):
    for a,b,c in [("$4","$5","$6"),("$4","$4","$5"),("$4","$5","$4"),("$0","$5","$6"),("$4","$0","$6"),("$4","$5","$0"),("$1","$5","$6"),("$4","$1","$6"),("$4","$5","$1"),("$0","$0","$0")]:
        out.append(f"{m} {a}, {b}, {c}")
    out.append(f"{m} $4, $5"); out.append(f"{m} $0, $5"); out.append(f"{m} $4, $0")
for m in ["mulo","mulou","dmulo","dmulou","ulw","usw","ulh","ulhu","ush","neg","negu","not","move","abs","dneg","dnegu"]:
    for a,b,c in [("$4","$5","$6"),("$4","$4","$5"),("$0","$5","$6"),("$4","$0","$6"),("$4","$5","$0"),("$1","$5","$6")]:
        out.append(f"{m} {a}, {b}, {c}")
    out.append(f"{m} $4, $5"); out.append(f"{m} $4"); out.append(f"{m} $0, $5")
seen=set(); res=[]
for l in out:
    if l not in seen: seen.add(l); res.append(l)
print('\n'.join(res))

//! System, virtualisation and small ISA-extension instructions: far-pointer loads, VMX/SVM,
//! SSE4a, CET extras, WAITPKG, UINTR, Key Locker, PTWRITE, USER_MSR and friends.
//!
//! Hand-written in the DSL of `table.rs`; every line was checked against `llc` by
//! `tests/x86_64_sys_reference.rs`.  Instructions LLVM does not gate on a feature use `@base`.

pub const SYS: &str = r#"
lfs Gv,M : 0F B4
lgs Gv,M : 0F B5
lss Gv,M : 0F B2
fcompi - : DF F1
fucompi - : DF E9
fcompi ST0,STi : DF F0 +r @x87
fcompi STi : DF F0 +r @x87
fucompi ST0,STi : DF E8 +r @x87
fucompi STi : DF E8 +r @x87
vmclear M64 : p66 0F C7 /6
vmptrld M64 : 0F C7 /6
vmptrst M64 : 0F C7 /7
vmxon M64 : pf3 0F C7 /6
vmread Eq,Gq : 0F 78
vmwrite Gq,Eq : 0F 79
vmcall - : 0F 01 C1
vmlaunch - : 0F 01 C2
vmresume - : 0F 01 C3
vmxoff - : 0F 01 C4
vmfunc - : 0F 01 D4
vmrun - : 0F 01 D8
vmmcall - : 0F 01 D9
vmload - : 0F 01 DA
vmsave - : 0F 01 DB
stgi - : 0F 01 DC
clgi - : 0F 01 DD
skinit - : 0F 01 DE
invlpga - : 0F 01 DF
invlpgb - : 0F 01 FE
tlbsync - : 0F 01 FF
extrq UX,Ib,Ib : p66 0F 78 /0 @sse4a
extrq VX,UX : p66 0F 79 @sse4a
insertq VX,UX,Ib,Ib : pf2 0F 78 @sse4a
insertq VX,UX : pf2 0F 79 @sse4a
movntss M32,VX : pf3 0F 2B @sse4a
movntsd M64,VX : pf2 0F 2B @sse4a
ptwrite Ey : pf3 0F AE /4 @ptwrite
tpause Rd : p66 0F AE /6 @waitpkg
tpause Rq : p66 0F AE /6 @waitpkg
umwait Rd : pf2 0F AE /6 @waitpkg
umwait Rq : pf2 0F AE /6 @waitpkg
umonitor Rq : pf3 0F AE /6 @waitpkg
umonitor Rd : a32 pf3 0F AE /6 @waitpkg
incsspd Rd : pf3 0F AE /5 @shstk
incsspq Rq : pf3 w 0F AE /5 @shstk
rdsspd Rd : pf3 0F 1E /1 @shstk
rdsspq Rq : pf3 w 0F 1E /1 @shstk
rstorssp M32 : pf3 0F 01 /5 @shstk
saveprevssp - : pf3 0F 01 EA @shstk
setssbsy - : pf3 0F 01 E8 @shstk
clrssbsy M32 : pf3 0F AE /6 @shstk
prefetchit0 M8 : 0F 18 /7 @prefetchi
prefetchit1 M8 : 0F 18 /6 @prefetchi
prefetchrst2 M8 : 0F 18 /4 @prefetchi
hreset Ib : pf3 0F 3A F0 C0 @hreset
getsec - : 0F 37
wrmsrns - : 0F 01 C6
urdmsr Gq,Rq : pf2 0F 38 F8 @usermsr
uwrmsr Gq,Rq : pf3 0F 38 F8 @usermsr
lkgs Ew : pf2 0F 00 /6
senduipi Rq : pf3 0F C7 /6 @uintr
uiret - : pf3 0F 01 EC @uintr
testui - : pf3 0F 01 ED @uintr
clui - : pf3 0F 01 EE @uintr
stui - : pf3 0F 01 EF @uintr
aesenc128kl VX,M : pf3 0F 38 DC @kl
aesdec128kl VX,M : pf3 0F 38 DD @kl
aesenc256kl VX,M : pf3 0F 38 DE @kl
aesdec256kl VX,M : pf3 0F 38 DF @kl
aesencwide128kl M : pf3 0F 38 D8 /0 @widekl
aesdecwide128kl M : pf3 0F 38 D8 /1 @widekl
aesencwide256kl M : pf3 0F 38 D8 /2 @widekl
aesdecwide256kl M : pf3 0F 38 D8 /3 @widekl
encodekey128 Gd,Rd : pf3 0F 38 FA @kl
encodekey256 Gd,Rd : pf3 0F 38 FB @kl
loadiwkey VX,UX : pf3 0F 38 DC @kl
xsusldtrk - : pf2 0F 01 E8 @tsxldtrk
xresldtrk - : pf2 0F 01 E9 @tsxldtrk
enclv - : 0F 01 C0 @sgx
encls - : 0F 01 CF @sgx
enclu - : 0F 01 D7 @sgx
movrs Gb,M : 0F 38 8A @movrs
movrs Gv,M : 0F 38 8B @movrs
femms - : 0F 0E
xstorerng - : 0F A7 C0
xcryptecb - : pf3 0F A7 C8
xcryptcbc - : pf3 0F A7 D0
xcryptctr - : pf3 0F A7 D8
xcryptcfb - : pf3 0F A7 E0
xcryptofb - : pf3 0F A7 E8
montmul - : pf3 0F A6 C0
xsha1 - : pf3 0F A6 C8
xsha256 - : pf3 0F A6 D0
clzero - : 0F 01 FC @clzero
monitorx - : 0F 01 FA @mwaitx
mwaitx - : 0F 01 FB @mwaitx
rdpru - : 0F 01 FD @rdpru
pconfig - : 0F 01 C5 @pconfig
rdpkru - : 0F 01 EE @pku
wrpkru - : 0F 01 EF @pku
tdcall - : p66 0F 01 CC
seamcall - : p66 0F 01 CF
seamret - : p66 0F 01 CD
rmpadjust - : pf3 0F 01 FE
rmpupdate - : pf2 0F 01 FE
pvalidate - : pf2 0F 01 FF
psmash - : pf3 0F 01 FF
rmpquery - : pf3 0F 01 FD
clzero RAX : 0F 01 FC @clzero
psmash RAX : pf3 0F 01 FF
skinit EAX : 0F 01 DE
vmload RAX : 0F 01 DA
vmrun RAX : 0F 01 D8
vmsave RAX : 0F 01 DB
rdmsr Rq,Id : v0 pf2 map7 F6 /0
wrmsrns Id,Rq : v0 pf3 map7 F6 /0
urdmsr Rq,Id : v0 pf2 map7 F8 /0 @usermsr
uwrmsr Id,Rq : v0 pf3 map7 F8 /0 @usermsr
"#;

/// VEX instructions of newer extensions, in the alternation syntax of `tablevec` (expanded
/// with it): AVX-VNNI-INT8/INT16, AVX-NE-CONVERT, SHA512, SM3 and SM4.
pub const VEX_NEW: &str = r#"
vpdpb[ss,su,uu]d{,s} VX,HX,WX:128 : v128 [pf2,pf3,] 0F 38 {50,51} @avxvnniint8 +y
vpdpw[su,us,uu]d{,s} VX,HX,WX:128 : v128 [pf3,p66,] 0F 38 {D2,D3} @avxvnniint16 +y
vbcstnebf162ps VX,M16 : v128 pf3 0F 38 B1 @avxneconvert +y
vbcstnesh2ps VX,M16 : v128 p66 0F 38 B1 @avxneconvert +y
vcvtneebf162ps VX,M128 : v128 pf3 0F 38 B0 @avxneconvert +y
vcvtneeph2ps VX,M128 : v128 p66 0F 38 B0 @avxneconvert +y
vcvtneobf162ps VX,M128 : v128 pf2 0F 38 B0 @avxneconvert +y
vcvtneoph2ps VX,M128 : v128 0F 38 B0 @avxneconvert +y
vsha512msg1 VY,UX : v256 pf2 0F 38 CC @sha512
vsha512msg2 VY,UY : v256 pf2 0F 38 CD @sha512
vsha512rnds2 VY,HY,UX : v256 pf2 0F 38 CB @sha512
vsm3msg1 VX,HX,WX:128 : v128 0F 38 DA @sm3
vsm3msg2 VX,HX,WX:128 : v128 p66 0F 38 DA @sm3
vsm3rnds2 VX,HX,WX:128,Ib : v128 p66 0F 3A DE @sm3
vsm4key4 VX,HX,WX:128 : v128 pf3 0F 38 DA @sm4 +y
vsm4rnds4 VX,HX,WX:128 : v128 pf2 0F 38 DA @sm4 +y
"#;

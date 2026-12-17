//! Table lines for the general-purpose integer instructions.

use std::fmt::Write;

pub const CC: [(&str, u8); 16] = [
    ("o", 0),
    ("no", 1),
    ("b/c/nae", 2),
    ("ae/nb/nc", 3),
    ("e/z", 4),
    ("ne/nz", 5),
    ("be/na", 6),
    ("a/nbe", 7),
    ("s", 8),
    ("ns", 9),
    ("p/pe", 10),
    ("np/po", 11),
    ("l/nge", 12),
    ("ge/nl", 13),
    ("le/ng", 14),
    ("g/nle", 15),
];

fn cc_names(prefix: &str, names: &str) -> String {
    names
        .split('/')
        .map(|n| format!("{prefix}{n}"))
        .collect::<Vec<_>>()
        .join("/")
}

/// Lines produced from loops.
pub fn generated(t: &mut String) {
    let alu = ["add", "or", "adc", "sbb", "and", "sub", "xor", "cmp"];
    for (n, name) in alu.iter().enumerate() {
        let b = (n * 8) as u8;
        let _ = writeln!(t, "{name} Eb,Gb : {:02X}", b);
        let _ = writeln!(t, "{name} Ev,Gv : {:02X}", b + 1);
        let _ = writeln!(t, "{name} Gb,Eb : {:02X}", b + 2);
        let _ = writeln!(t, "{name} Gv,Ev : {:02X}", b + 3);
        let _ = writeln!(t, "{name} AL,Ibl : {:02X}", b + 4);
        let _ = writeln!(t, "{name} Ev,Ibs : 83 /{n}");
        let _ = writeln!(t, "{name} eAX,Iz : {:02X}", b + 5);
        let _ = writeln!(t, "{name} Eb,Ibl : 80 /{n}");
        let _ = writeln!(t, "{name} Ev,Iz : 81 /{n}");
    }
    let shifts = [
        ("rol", 0),
        ("ror", 1),
        ("rcl", 2),
        ("rcr", 3),
        ("shl/sal", 4),
        ("shr", 5),
        ("sar", 7),
    ];
    for (name, n) in shifts {
        let _ = writeln!(t, "{name} Eb,1 : D0 /{n}");
        let _ = writeln!(t, "{name} Eb,CL : D2 /{n}");
        let _ = writeln!(t, "{name} Eb,Ib : C0 /{n}");
        let _ = writeln!(t, "{name} Ev,1 : D1 /{n}");
        let _ = writeln!(t, "{name} Ev,CL : D3 /{n}");
        let _ = writeln!(t, "{name} Ev,Ib : C1 /{n}");
        let _ = writeln!(t, "{name} Eb : D0 /{n}");
        let _ = writeln!(t, "{name} Ev : D1 /{n}");
    }
    for (names, cc) in CC {
        let _ = writeln!(t, "{} Jb : {:02X}", cc_names("j", names), 0x70 + cc);
        let _ = writeln!(t, "{} Jz : 0F {:02X}", cc_names("j", names), 0x80 + cc);
        let _ = writeln!(t, "{} Eb : 0F {:02X} /0", cc_names("set", names), 0x90 + cc);
        let _ = writeln!(
            t,
            "{} Gv,Ev : 0F {:02X}",
            cc_names("cmov", names),
            0x40 + cc
        );
    }
    // Bit tests.
    for (name, op, digit) in [
        ("bt", 0xA3u8, 4),
        ("bts", 0xAB, 5),
        ("btr", 0xB3, 6),
        ("btc", 0xBB, 7),
    ] {
        let _ = writeln!(t, "{name} Ev,Gv : 0F {op:02X}");
        let _ = writeln!(t, "{name} Ev,Ib : dflt32 0F BA /{digit}");
    }
    // Sized string instructions.
    for (name, op) in [
        ("movs", 0xA4u8),
        ("cmps", 0xA6),
        ("stos", 0xAA),
        ("lods", 0xAC),
        ("scas", 0xAE),
    ] {
        let ops = match name {
            "movs" => "Yv,Xv",
            "cmps" => "Xv,Yv",
            "stos" => "Yv,eAX",
            "lods" => "eAX,Xv",
            _ => "eAX,Yv",
        };
        let opsb = ops.replace('v', "b").replace("eAX", "AL");
        let _ = writeln!(t, "{name} {opsb} : {op:02X}");
        let _ = writeln!(t, "{name} {ops} : {:02X}", op + 1);
        let b = name.to_string() + "b";
        let _ = writeln!(t, "{b} {opsb} : {op:02X}");
        let _ = writeln!(t, "{b} - : {op:02X}");
        for (sfx, osz, v, acc) in [
            ("w", "o16", "w", "AX"),
            ("l/d", "o32", "d", "EAX"),
            ("q", "w", "q", "RAX"),
        ] {
            let o = ops.replace('v', v).replace("eAX", acc);
            let names = sfx
                .split('/')
                .map(|x| format!("{name}{x}"))
                .collect::<Vec<_>>()
                .join("/");
            let _ = writeln!(t, "{names} {o} : {osz} {:02X}", op + 1);
            let _ = writeln!(t, "{names} - : {osz} {:02X}", op + 1);
            if let Some(one) = one_operand(name, v) {
                let _ = writeln!(t, "{names} {one} : {osz} {:02X}", op + 1);
            }
        }
        if let Some(one) = one_operand(name, "v") {
            let _ = writeln!(t, "{name} {one} : {:02X}", op + 1);
        }
        if let Some(one) = one_operand(name, "b") {
            let _ = writeln!(t, "{name} {one} : {op:02X}");
            let _ = writeln!(t, "{b} {one} : {op:02X}");
        }
    }
}

/// The single-operand spelling of a string instruction (`lodsq (%rsi)`).
fn one_operand(name: &str, size: &str) -> Option<String> {
    match name {
        "lods" => Some(format!("X{size}")),
        "stos" | "scas" => Some(format!("Y{size}")),
        _ => None,
    }
}

pub const GPR: &str = r#"
test Eb,Gb : 84
test Ev,Gv : 85
test Gb,Eb : 84
test Gv,Ev : 85
test AL,Ibl : A8
test eAX,Iz : A9
test Eb,Ibl : F6 /0
test Ev,Iz : F7 /0
inc Eb : FE /0
inc Ev : FF /0
dec Eb : FE /1
dec Ev : FF /1
not Eb : F6 /2
not Ev : F7 /2
neg Eb : F6 /3
neg Ev : F7 /3
mul Eb : F6 /4
mul Ev : F7 /4
imul Eb : F6 /5
imul Ev : F7 /5
div Eb : F6 /6
div Ev : F7 /6
idiv Eb : F6 /7
idiv Ev : F7 /7
imul Gv,Ev : 0F AF
imul Gv,Ev,Ibs : 6B
imul Gv,Ev,Iz : 69
imul Gv,Ibs : 6B dup
imul Gv,Iz : 69 dup
shld Ev,Gv,Ib : 0F A4
shld Ev,Gv,CL : 0F A5
shld Ev,Gv : 0F A5
shrd Ev,Gv,Ib : 0F AC
shrd Ev,Gv,CL : 0F AD
shrd Ev,Gv : 0F AD
mov Eb,Gb : 88
mov Ev,Gv : 89
mov Gb,Eb : 8A
mov Gv,Ev : 8B
mov M16,Sw : 8C
mov Rv,Sw : 8C
mov.intel Ew,Sw : 8C
mov.intel Sw,Ew : o16 8E
mov Sw,Rw : 8E
mov Sw,Rd : 8E
mov Sw,M16 : 8E
mov Sw,Rq : w 8E
mov Ob,Ibl : B0 +r
mov Ow,Iw : o16 B8 +r
mov Od,Id : o32 B8 +r
mov Eb,Ibl : C6 /0
mov Ev,Iz : C7 /0
mov Oq,Iq : w B8 +r
mov Rq,CR : o64 0F 20
mov CR,Rq : o64 0F 22
mov Rq,DR : o64 0F 21
mov DR,Rq : o64 0F 23
mov AL,Mob : A0
mov eAX,Mov : A1
mov Mob,AL : A2
mov Mov,eAX : A3
movabs AL,Mob : A0
movabs eAX,Mov : A1
movabs Mob,AL : A2
movabs Mov,eAX : A3
movabs Oq,Iq : w B8 +r
lea Gv,M : 8D
xchg Ov,eAX : 90 +r
xchg eAX,Ov : 90 +r
xchg Gb,Eb : 86
xchg Gv,Ev : 87
xchg Eb,Gb : 86
xchg Ev,Gv : 87
push Ov : d64 50 +r
push Ibs : o64 6A
push Is : o64 68
push Ibs : o16 6A
push Iw : o16 68
push Ev : d64 FF /6
push FS : o64 0F A0
push FS : o16 0F A0
push GS : o64 0F A8
push GS : o16 0F A8
pop Ov : d64 58 +r
pop Ev : d64 8F /0
pop FS : o64 0F A1
pop FS : o16 0F A1
pop GS : o64 0F A9
pop GS : o16 0F A9
call Jz : E8
call Eq : o64 FF /2
jmp Jb : EB
jmp Jz : E9
jmp Eq : o64 FF /4
ret - : C3
ret Iw : C2
xlat/xlatb Xl : D7
ljmp M : FF /5
ljmpl M : FF /5
ljmpq M : w FF /5
ljmpw M : o16 FF /5
lcall M : FF /3
lcalll M : FF /3
lcallq M : w FF /3
lcallw M : o16 FF /3
retq - : C3
retq Iw : C2
retw - : o16 C3
lret/retf - : CB
lret/retf Iw : CA
lretq - : w CB
lretl - : CB
lretw - : o16 CB
lretq Iw : w CA
lretl Iw : CA
lretw Iw : o16 CA
leave - : C9
leaveq - : C9
enter Iw,Ibl : C8
loop Jb : E2
loope/loopz Jb : E1
loopne/loopnz Jb : E0
jrcxz Jb : E3
jecxz Jb : a32 E3
xbegin Jz : C7 F8
xabort Ib : C6 F8
xend - : 0F 01 D5 @rtm
xtest - : 0F 01 D6 @rtm
int Ib : CD
int3 - : CC
iret/iretl - : CF
iretq - : w CF
iretw - : o16 CF
movzx Gv,Eb : 0F B6
movzx Gy,Ew : 0F B7
movzbw Gw,Eb : o16 0F B6
movzbl Gd,Eb : 0F B6
movzbq Gq,Eb : w 0F B6
movzwl Gd,Ew : 0F B7
movzwq Gq,Ew : w 0F B7
movsx Gv,Eb : 0F BE
movsx Gy,Ew : 0F BF
movsbw Gw,Eb : o16 0F BE
movsbl Gd,Eb : 0F BE
movsbq Gq,Eb : w 0F BE
movswl Gd,Ew : 0F BF
movswq Gq,Ew : w 0F BF
movslq Gq,Ed : w 63
movsl Gq,Ed : w 63
movzb Gv,Eb : 0F B6
movzw Gy,Ew : 0F B7
movsb Gv,Eb : 0F BE
movsw Gy,Ew : 0F BF
movsxd Gq,Ed : w 63
movsx Gq,Ed : w 63 attonly
ud2b Gv,Ev : 0F B9
retw Iw : o16 C2
mov VX,M64 : pf3 0F 7E @sse2 attonly
mov M64,VX : p66 0F D6 @sse2 attonly
mov VQ,M64 : 0F 6F @mmx attonly
mov M64,VQ : 0F 7F @mmx attonly
lar Gw,Rd : o16 0F 02
lar Gw,Rq : o16 0F 02
lar Gd,Rq : 0F 02
lar Gq,Rd : w 0F 02
lsl Gw,Rd : o16 0F 03
lsl Gw,Rq : o16 0F 03
lsl Gd,Rq : 0F 03
lsl Gq,Rd : w 0F 03
div AL,Eb : F6 /6
div eAX,Ev : F7 /6
idiv AL,Eb : F6 /7
idiv eAX,Ev : F7 /7
bsf Gv,Ev : 0F BC
bsr Gv,Ev : 0F BD
tzcnt Gv,Ev : pf3 0F BC @bmi
lzcnt Gv,Ev : pf3 0F BD @lzcnt
popcnt Gv,Ev : pf3 0F B8 @popcnt
bswap Oy : 0F C8 +r
movbe Gv,M : 0F 38 F0 @movbe
movbe M,Gv : 0F 38 F1 @movbe
crc32 Gd,Eb : pf2 0F 38 F0 @sse4.2
crc32 Gd,Ew : o16 pf2 0F 38 F1 @sse4.2
crc32 Gd,Ed : pf2 0F 38 F1 @sse4.2
crc32 Gq,Eb : w pf2 0F 38 F0 @sse4.2
crc32 Gq,Eq : w pf2 0F 38 F1 @sse4.2
crc32b Gd,Eb : pf2 0F 38 F0 @sse4.2
crc32b Gq,Eb : w pf2 0F 38 F0 @sse4.2
crc32w Gd,Ew : o16 pf2 0F 38 F1 @sse4.2
crc32l Gd,Ed : pf2 0F 38 F1 @sse4.2
crc32q Gq,Eq : w pf2 0F 38 F1 @sse4.2
xadd Eb,Gb : 0F C0
xadd Ev,Gv : 0F C1
cmpxchg Eb,Gb : 0F B0
cmpxchg Ev,Gv : 0F B1
cmpxchg8b M64 : 0F C7 /1
cmpxchg16b M128 : w 0F C7 /1 @cx16
in AL,Ib : E4
in AX,Ib : o16 E5
in EAX,Ib : E5
in AL,DX : EC
in AX,DX : o16 ED
in EAX,DX : ED
out Ib,AL : E6
out Ib,AX : o16 E7
out Ib,EAX : E7
out DX,AL : EE
out DX,AX : o16 EF
out DX,EAX : EF
ins/insb Yb,DX : 6C
ins Yw,DX : o16 6D
ins Yd,DX : 6D
insb - : 6C
insw Yw,DX : o16 6D
insw - : o16 6D
insl/insd Yd,DX : 6D
insl/insd - : 6D
outs/outsb DX,Xb : 6E
outsb - : 6E
outs DX,Xw : o16 6F
outs DX,Xd : 6F
outsw DX,Xw : o16 6F
outsw - : o16 6F
outsl/outsd DX,Xd : 6F
outsl/outsd - : 6F
nop - : 90
nop Ev : 0F 1F /0
nopw Ew : o16 0F 1F /0
nopl Ed : 0F 1F /0
nopq Eq : w 0F 1F /0
pause - : pf3 90
hlt - : F4
cmc - : F5
clc - : F8
stc - : F9
cli - : FA
sti - : FB
cld - : FC
std - : FD
lahf - : 9F
sahf - : 9E
cbtw/cbw - : o16 98
cwtl/cwde - : 98
cltq/cdqe - : w 98
cwtd/cwd - : o16 99
cltd/cdq - : 99
cqto/cqo - : w 99
pushf/pushfq - : o64 9C
popf/popfq - : o64 9D
pushfw - : o16 9C
popfw - : o16 9D
xlat/xlatb - : D7
wait/fwait - : 9B
syscall - : 0F 05
sysret/sysretl - : 0F 07
sysretq - : w 0F 07
sysenter - : 0F 34
sysexit/sysexitl - : 0F 35
sysexitq - : w 0F 35
cpuid - : 0F A2
rdtsc - : 0F 31
rdtscp - : 0F 01 F9
rdmsr - : 0F 32
wrmsr - : 0F 30
rdpmc - : 0F 33
ud2 - : 0F 0B
ud1 Gv,Ev : 0F B9
emms - : 0F 77 @mmx
lfence - : 0F AE E8
mfence - : 0F AE F0
sfence - : 0F AE F8
swapgs - : 0F 01 F8
wbinvd - : 0F 09
invd - : 0F 08
clts - : 0F 06
rsm - : 0F AA
xgetbv - : 0F 01 D0 @xsave
xsetbv - : 0F 01 D1 @xsave
monitor - : 0F 01 C8 @sse3
mwait - : 0F 01 C9 @sse3
clac - : 0F 01 CA
stac - : 0F 01 CB
serialize - : 0F 01 E8 @serialize
rdpid Rq : pf3 0F C7 /7 @rdpid
endbr64 - : pf3 0F 1E FA @shstk
endbr32 - : pf3 0F 1E FB @shstk
wbnoinvd - : pf3 0F 09 @wbnoinvd
rdfsbase Ry : pf3 0F AE /0 @fsgsbase
rdgsbase Ry : pf3 0F AE /1 @fsgsbase
wrfsbase Ry : pf3 0F AE /2 @fsgsbase
wrgsbase Ry : pf3 0F AE /3 @fsgsbase
rdrand Rv : 0F C7 /6 @rdrnd
rdseed Rv : 0F C7 /7 @rdseed
clflush M8 : 0F AE /7
clflushopt M8 : p66 0F AE /7 @clflushopt
clwb M8 : p66 0F AE /6 @clwb
cldemote M8 : 0F 1C /0 @cldemote
prefetchnta M8 : 0F 18 /0
prefetcht0 M8 : 0F 18 /1
prefetcht1 M8 : 0F 18 /2
prefetcht2 M8 : 0F 18 /3
prefetch M8 : 0F 0D /0
prefetchw M8 : 0F 0D /1 @prfchw
prefetchwt1 M8 : 0F 0D /2
fxsave M : 0F AE /0
fxrstor M : 0F AE /1
fxsave64 M : w 0F AE /0
fxrstor64 M : w 0F AE /1
ldmxcsr M32 : 0F AE /2 @sse
stmxcsr M32 : 0F AE /3 @sse
xsave M : 0F AE /4 @xsave
xrstor M : 0F AE /5 @xsave
xsaveopt M : 0F AE /6 @xsaveopt
xsave64 M : w 0F AE /4 @xsave
xrstor64 M : w 0F AE /5 @xsave
xsaveopt64 M : w 0F AE /6 @xsaveopt
xsavec M : 0F C7 /4 @xsavec
xsavec64 M : w 0F C7 /4 @xsavec
xsaves M : 0F C7 /5 @xsaves
xsaves64 M : w 0F C7 /5 @xsaves
xrstors M : 0F C7 /3 @xsaves
xrstors64 M : w 0F C7 /3 @xsaves
invlpg M : 0F 01 /7
lgdt M : 0F 01 /2
lidt M : 0F 01 /3
sgdt M : 0F 01 /0
sidt M : 0F 01 /1
lldt Ew : 0F 00 /2
ltr Ew : 0F 00 /3
sldt M16 : 0F 00 /0
sldt Rv : 0F 00 /0
str M16 : 0F 00 /1
str Rv : 0F 00 /1
verr Ew : 0F 00 /4
verw Ew : 0F 00 /5
lmsw Ew : 0F 01 /6
lmsww Ew : 0F 01 /6
setbb Eb : 0F 92 /0
setnbb Eb : 0F 93 /0
smsw M16 : 0F 01 /4
smsw Rv : 0F 01 /4
lar Gv,Ew : 0F 02
lar Gv,Rv : 0F 02
lsl Gv,Ew : 0F 03
lsl Gv,Rv : 0F 03
movnti M,Gy : 0F C3
invpcid Gq,M : p66 0F 38 82 @invpcid
invept Gq,M : p66 0F 38 80
invvpid Gq,M : p66 0F 38 81
movdir64b Gq,M : p66 0F 38 F8 @movdir64b
movdir64b Gd,M : p66 0F 38 F8 @movdir64b
enqcmd Gq,M : pf2 0F 38 F8 @enqcmd
enqcmd Gd,M : pf2 0F 38 F8 @enqcmd
enqcmds Gq,M : pf3 0F 38 F8 @enqcmd
enqcmds Gd,M : pf3 0F 38 F8 @enqcmd
movdiri M,Gy : 0F 38 F9 @movdiri
wrssd M,Gd : 0F 38 F6 @shstk
wrssq M,Gq : w 0F 38 F6 @shstk
wrss M,Gq : w 0F 38 F6 attonly @shstk
wrussd M,Gd : p66 0F 38 F5 @shstk
wrussq M,Gq : p66 w 0F 38 F5 @shstk
aadd M,Gy : 0F 38 FC @raoint
aand M,Gy : p66 0F 38 FC @raoint
aor M,Gy : pf2 0F 38 FC @raoint
axor M,Gy : pf3 0F 38 FC @raoint
adcx Gy,Ey : p66 0F 38 F6 @adx
adox Gy,Ey : pf3 0F 38 F6 @adx
"#;

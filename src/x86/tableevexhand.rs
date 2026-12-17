//! Hand-written AVX-512 table entries: opmask instructions (VEX encoded), EVEX gathers and
//! scatters, and the VEX spellings of instructions that also exist in EVEX form.

use std::fmt::Write;

/// Append the VEX spellings; they must precede the EVEX table so that they win the selection.
pub fn append_vex(t: &mut String) {
    t.push_str(VEX_DUP);
}

/// Append the opmask, gather and scatter lines.
pub fn append(t: &mut String) {
    opmask(t);
    gathers(t);
}

/// Mask instruction sizes: (suffix, bits, prefix token, W token, feature).
const SIZES: [(&str, u16, &str, &str, &str); 4] = [
    ("b", 8, "p66", "", "avx512dq"),
    ("w", 16, "", "", "avx512f"),
    ("d", 32, "p66", " vw1", "avx512bw"),
    ("q", 64, "", " vw1", "avx512bw"),
];

fn opmask(t: &mut String) {
    for (sfx, bits, pp, w, feat) in SIZES {
        for (name, op) in [
            ("kand", 0x41u8),
            ("kandn", 0x42),
            ("kor", 0x45),
            ("kxnor", 0x46),
            ("kxor", 0x47),
        ] {
            let _ = writeln!(t, "{name}{sfx} VK,HK,UK : v256 {pp}{w} 0F {op:02X} @{feat}");
        }
        // kadd and ktest need DQ for the 8/16-bit sizes.
        let f2 = if sfx == "w" { "avx512dq" } else { feat };
        let _ = writeln!(t, "kadd{sfx} VK,HK,UK : v256 {pp}{w} 0F 4A @{f2}");
        for (name, op) in [("knot", 0x44u8), ("kortest", 0x98), ("ktest", 0x99)] {
            let f = if name == "ktest" { f2 } else { feat };
            let _ = writeln!(t, "{name}{sfx} VK,UK : v128 {pp}{w} 0F {op:02X} @{f}");
        }
        let _ = writeln!(t, "kmov{sfx} VK,WK:{bits} : v128 {pp}{w} 0F 90 @{feat}");
        let _ = writeln!(t, "kmov{sfx} M{bits},VK : v128 {pp}{w} 0F 91 @{feat}");
        let (gpp, gw, g) = match sfx {
            "b" => ("p66", "", "d"),
            "w" => ("", "", "d"),
            "d" => ("pf2", "", "d"),
            _ => ("pf2", " vw1", "q"),
        };
        let _ = writeln!(t, "kmov{sfx} VK,R{g} : v128 {gpp}{gw} 0F 92 @{feat}");
        let _ = writeln!(t, "kmov{sfx} G{g},UK : v128 {gpp}{gw} 0F 93 @{feat}");
    }
    // kshiftr/kshiftl: opcode 30/32 (b, w) and 31/33 (d, q), W selects the second of each pair.
    for (name, base) in [("kshiftr", 0x30u8), ("kshiftl", 0x32)] {
        for (sfx, op, w, feat) in [
            ("b", base, "", "avx512dq"),
            ("w", base, " vw1", "avx512f"),
            ("d", base + 1, "", "avx512bw"),
            ("q", base + 1, " vw1", "avx512bw"),
        ] {
            let _ = writeln!(
                t,
                "{name}{sfx} VK,UK,Ib : v128 p66{w} 0F 3A {op:02X} @{feat}"
            );
        }
    }
    t.push_str("kunpckbw VK,HK,UK : v256 p66 0F 4B @avx512f\n");
    t.push_str("kunpckwd VK,HK,UK : v256 0F 4B @avx512bw\n");
    t.push_str("kunpckdq VK,HK,UK : v256 vw1 0F 4B @avx512bw\n");
}

fn gathers(t: &mut String) {
    // (name, opcode, W, element bytes, destination class, index class) per vector length.
    // Scatters swap the operands and use opcodes 0xA0..0xA3.
    let classes = |dw: bool, qidx: bool| -> [(char, char); 3] {
        match (dw, qidx) {
            // dword indices, dword elements: same class
            (false, false) => [('X', 'X'), ('Y', 'Y'), ('Z', 'Z')],
            // dword indices, qword elements: index half the width
            (true, false) => [('X', 'X'), ('Y', 'X'), ('Z', 'Y')],
            // qword indices, dword elements: destination half the width
            (false, true) => [('X', 'X'), ('X', 'Y'), ('Y', 'Z')],
            // qword indices, qword elements: same class
            (true, true) => [('X', 'X'), ('Y', 'Y'), ('Z', 'Z')],
        }
    };
    let shapes = [
        ("dps", false, false),
        ("dpd", true, false),
        ("qps", false, true),
        ("qpd", true, true),
    ];
    for (scatter, int) in [(false, false), (false, true), (true, false), (true, true)] {
        for (sfx, qw, qidx) in shapes {
            let name = if int {
                let b = if scatter { "vpscatter" } else { "vpgather" };
                format!("{b}{}{}", &sfx[..1], if qw { "q" } else { "d" })
            } else if scatter {
                format!("vscatter{sfx}")
            } else {
                format!("vgather{sfx}")
            };
            let op = match (scatter, int, qidx) {
                (false, true, false) => 0x90u8,
                (false, true, true) => 0x91,
                (false, false, false) => 0x92,
                (false, false, true) => 0x93,
                (true, true, false) => 0xa0,
                (true, true, true) => 0xa1,
                (true, false, false) => 0xa2,
                (true, false, true) => 0xa3,
            };
            let elem = if qw { 8 } else { 4 };
            for (ll, (dc, ic)) in classes(qw, qidx).into_iter().enumerate() {
                let vl = if ll < 2 { "+avx512vl" } else { "" };
                let w = if qw { " evw1" } else { "" };
                let ops = if scatter {
                    format!("VS{ic},V{dc}")
                } else {
                    format!("V{dc},VS{ic}")
                };
                let _ = writeln!(
                    t,
                    "{name} {ops} : ev{ll}{w} p66 0F 38 {op:02X} n={elem} k kreq @avx512f{vl}"
                );
            }
        }
    }
}

/// VEX spellings of instructions that have EVEX forms as well.  LLVM prefers VEX for these
/// when the operands allow it, except for AVX-VNNI / AVX-IFMA, which need `{vex}`.
const VEX_DUP: &str = r#"
vaesenc VY,HY,WY:256 : v256 p66 0F 38 DC @vaes
vaesenclast VY,HY,WY:256 : v256 p66 0F 38 DD @vaes
vaesdec VY,HY,WY:256 : v256 p66 0F 38 DE @vaes
vaesdeclast VY,HY,WY:256 : v256 p66 0F 38 DF @vaes
vpclmulqdq VY,HY,WY:256,Ib : v256 p66 0F 3A 44 @vpclmulqdq
vpclmullqlqdq VY,HY,WY:256 : v256 p66 0F 3A 44 imm=00 @vpclmulqdq
vpclmulhqlqdq VY,HY,WY:256 : v256 p66 0F 3A 44 imm=01 @vpclmulqdq
vpclmullqhqdq VY,HY,WY:256 : v256 p66 0F 3A 44 imm=10 @vpclmulqdq
vpclmulhqhqdq VY,HY,WY:256 : v256 p66 0F 3A 44 imm=11 @vpclmulqdq
gf2p8mulb VX,WX:128 : p66 0F 38 CF @gfni
gf2p8affineqb VX,WX:128,Ib : p66 0F 3A CE @gfni
gf2p8affineinvqb VX,WX:128,Ib : p66 0F 3A CF @gfni
vgf2p8mulb VX,HX,WX:128 : v128 p66 0F 38 CF @gfni+avx
vgf2p8mulb VY,HY,WY:256 : v256 p66 0F 38 CF @gfni+avx
vgf2p8affineqb VX,HX,WX:128,Ib : v128 p66 vw1 0F 3A CE @gfni+avx
vgf2p8affineqb VY,HY,WY:256,Ib : v256 p66 vw1 0F 3A CE @gfni+avx
vgf2p8affineinvqb VX,HX,WX:128,Ib : v128 p66 vw1 0F 3A CF @gfni+avx
vgf2p8affineinvqb VY,HY,WY:256,Ib : v256 p66 vw1 0F 3A CF @gfni+avx
vpdpbusd VX,HX,WX:128 : vexp v128 p66 0F 38 50 @avxvnni
vpdpbusd VY,HY,WY:256 : vexp v256 p66 0F 38 50 @avxvnni
vpdpbusds VX,HX,WX:128 : vexp v128 p66 0F 38 51 @avxvnni
vpdpbusds VY,HY,WY:256 : vexp v256 p66 0F 38 51 @avxvnni
vpdpwssd VX,HX,WX:128 : vexp v128 p66 0F 38 52 @avxvnni
vpdpwssd VY,HY,WY:256 : vexp v256 p66 0F 38 52 @avxvnni
vpdpwssds VX,HX,WX:128 : vexp v128 p66 0F 38 53 @avxvnni
vpdpwssds VY,HY,WY:256 : vexp v256 p66 0F 38 53 @avxvnni
vcvtneps2bf16 VX,WX:128 : vexp v128 pf3 0F 38 72 @avxneconvert
vcvtneps2bf16 VX,WY:256 : vexp v256 pf3 0F 38 72 @avxneconvert
vcvtneps2bf16x VX,M128 : vexp v128 pf3 0F 38 72 attonly @avxneconvert
vcvtneps2bf16x VX,UX : vexp v128 pf3 0F 38 72 attonly @avxneconvert
vcvtneps2bf16y VX,M256 : vexp v256 pf3 0F 38 72 attonly @avxneconvert
vcvtneps2bf16y VX,UY : vexp v256 pf3 0F 38 72 attonly @avxneconvert
vpmadd52luq VX,HX,WX:128 : vexp v128 p66 vw1 0F 38 B4 @avxifma
vpmadd52luq VY,HY,WY:256 : vexp v256 p66 vw1 0F 38 B4 @avxifma
vpmadd52huq VX,HX,WX:128 : vexp v128 p66 vw1 0F 38 B5 @avxifma
vpmadd52huq VY,HY,WY:256 : vexp v256 p66 vw1 0F 38 B5 @avxifma
"#;

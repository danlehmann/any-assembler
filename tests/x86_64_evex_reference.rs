//! Differential tests of the AVX-512 / EVEX support against LLVM's integrated assembler.
//!
//! `x86_evex_forms.txt` is a compact corpus derived from LLVM (see `tools/x86_evex`): one line
//! per EVEX instruction form (Intel text with registers 1/2/3, a memory operand `[rax]`) plus
//! flags.  It is independent of our instruction table.  The tests expand every line into
//! register, write-mask, zeroing, broadcast, rounding and displacement variants, in both
//! syntaxes, and compare the bytes of whole batches with `llc`; on a mismatch the batch is
//! bisected down to the offending line.
//!
//! `x86_evex_hand_ok.txt` / `x86_evex_hand_err.txt` hold hand-written AT&T lines (opmask
//! instructions, gathers and scatters, VEX duplicates, pseudo prefixes, decoration errors)
//! that LLVM accepts / rejects.

mod common;

use any_assembler::{AsmConfig, Target, X86Target, assemble};
use common::{LlcTarget, llc_bytes};
use std::panic::{AssertUnwindSafe, catch_unwind};

const FORMS: &str = include_str!("x86_evex_forms.txt");
const HAND_OK: &str = include_str!("x86_evex_hand_ok.txt");
const HAND_ERR: &str = include_str!("x86_evex_hand_err.txt");

/// Lines per `llc` run.
const CHUNK: usize = 4000;

const AVX512_ALL: &str = "+avx2,+avx512f,+avx512cd,+avx512bw,+avx512dq,+avx512vl,+avx512ifma,\
+avx512vbmi,+avx512vbmi2,+avx512vnni,+avx512bitalg,+avx512vpopcntdq,+avx512bf16,+avx512fp16,\
+avx512vp2intersect,+gfni,+vaes,+vpclmulqdq,+avxvnni,+avxifma";

fn llc_target() -> LlcTarget {
    LlcTarget {
        triple: "x86_64-unknown-none-elf",
        cpu: Some("x86-64"),
        mattr: Some(AVX512_ALL),
        emulation: "elf_x86_64",
    }
}

fn mine_with(source: &str, cpu: Option<&str>, ext: Option<&str>) -> Result<Vec<u8>, String> {
    let target = X86Target::from_cli("x86_64", None, cpu, ext).map_err(|e| e.to_string())?;
    let config = AsmConfig::new(Target::X86_64(target));
    assemble(source, &config)
        .map(|o| o.text_bytes().to_vec())
        .map_err(|e| e.to_string())
}

fn mine(source: &str) -> Result<Vec<u8>, String> {
    mine_with(source, Some("max"), None)
}

fn llc_ok(source: &str) -> Option<Vec<u8>> {
    catch_unwind(AssertUnwindSafe(|| {
        llc_bytes(source, &llc_target(), 0, &[])
    }))
    .ok()
}

fn source(lines: &[String], intel: bool) -> String {
    let mut s = String::new();
    if intel {
        s.push_str(".intel_syntax noprefix\n");
    }
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s
}

/// The first line of `lines` whose bytes differ from LLVM's, or `Ok` when all agree.
fn find_mismatch(lines: &[String], intel: bool) -> Result<(), String> {
    if lines.is_empty() {
        return Ok(());
    }
    let src = source(lines, intel);
    let expected = llc_ok(&src);
    let actual = mine(&src);
    match (&expected, &actual) {
        (Some(e), Ok(a)) if e == a => return Ok(()),
        _ => {}
    }
    if lines.len() == 1 {
        return Err(format!(
            "{}{}\n  llc:  {:02x?}\n  ours: {:02x?}",
            if intel { "[intel] " } else { "" },
            lines[0],
            expected,
            actual
        ));
    }
    let (a, b) = lines.split_at(lines.len() / 2);
    find_mismatch(a, intel)?;
    find_mismatch(b, intel)
}

/// Compare every line; collects up to a few mismatches before failing.
fn check_lines(lines: &[String], intel: bool) {
    assert!(!lines.is_empty());
    let mut failures = Vec::new();
    for chunk in lines.chunks(CHUNK) {
        if let Err(e) = find_mismatch(chunk, intel) {
            failures.push(e);
            if failures.len() >= 5 {
                break;
            }
        }
    }
    assert!(failures.is_empty(), "mismatches:\n{}", failures.join("\n"));
}

// ---- corpus ----

#[derive(Debug, Clone)]
enum Op {
    Reg(String),
    /// Size keyword (`xmmword`, `dword`, ...) of the memory operand.
    Mem(String),
    Imm(String),
}

#[derive(Debug, Clone)]
struct Form {
    mnem: String,
    att_mnem: String,
    ops: Vec<Op>,
    mem: bool,
    /// Displacement scale.
    n: i64,
    mask: bool,
    zero: bool,
    er: bool,
    sae: bool,
    rcp: usize,
    /// Broadcast element bytes and natural element count.
    bcst: Option<(u32, u32)>,
    /// Counts the suffixed AT&T spelling accepts (`None`: natural).
    abn: Option<Vec<u32>>,
}

fn forms() -> Vec<Form> {
    let mut out = Vec::new();
    for line in FORMS.lines() {
        let mut fields = line.split('\t');
        let text = fields.next().unwrap();
        let (mnem, rest) = text.split_once(' ').unwrap_or((text, ""));
        let ops = if rest.is_empty() {
            Vec::new()
        } else {
            rest.split(", ")
                .map(|o| {
                    if let Some((kw, _)) = o.split_once(" ptr [") {
                        Op::Mem(kw.to_string())
                    } else if o.starts_with(|c: char| c.is_ascii_digit()) {
                        Op::Imm(o.to_string())
                    } else {
                        Op::Reg(o.to_string())
                    }
                })
                .collect()
        };
        let mut f = Form {
            mnem: mnem.to_string(),
            att_mnem: mnem.to_string(),
            mem: ops.iter().any(|o| matches!(o, Op::Mem(_))),
            ops,
            n: 0,
            mask: false,
            zero: false,
            er: false,
            sae: false,
            rcp: 0,
            bcst: None,
            abn: None,
        };
        let (mut b, mut bc) = (0, 0);
        for fl in fields {
            match fl.split_once('=') {
                Some(("n", v)) => f.n = v.parse().unwrap(),
                Some(("rcp", v)) => f.rcp = v.parse().unwrap(),
                Some(("b", v)) => b = v.parse().unwrap(),
                Some(("bc", v)) => bc = v.parse().unwrap(),
                Some(("att", v)) => f.att_mnem = v.to_string(),
                Some(("abn", "-")) => f.abn = Some(Vec::new()),
                Some(("abn", v)) => {
                    f.abn = Some(v.split(',').map(|x| x.parse().unwrap()).collect());
                }
                None => match fl {
                    "k" => f.mask = true,
                    "z" => f.zero = true,
                    "e" => f.er = true,
                    "s" => f.sae = true,
                    "r" | "m" => {}
                    _ => panic!("bad flag {fl}"),
                },
                _ => panic!("bad flag {fl}"),
            }
        }
        if b != 0 {
            f.bcst = Some((b, bc));
        }
        out.push(f);
    }
    assert!(out.len() > 3000, "corpus truncated: {}", out.len());
    out
}

/// How a form's registers and memory operand are rendered.
#[derive(Clone)]
struct Style {
    /// Added to vector register numbers 1..=3.
    vec_add: [u32; 3],
    /// Use the r8-r11 spellings of eax/ecx/edx.
    gpr_hi: bool,
}

const PLAIN: Style = Style {
    vec_add: [0, 0, 0],
    gpr_hi: false,
};

fn reg_name(name: &str, st: &Style) -> String {
    for p in ["xmm", "ymm", "zmm"] {
        if let Some(n) = name.strip_prefix(p) {
            let n: u32 = n.parse().unwrap();
            let add = match n {
                1..=3 => st.vec_add[n as usize - 1],
                _ => 0,
            };
            return format!("{p}{}", n + add);
        }
    }
    if st.gpr_hi {
        let hi = match name {
            "eax" => "r9d",
            "ecx" => "r10d",
            "edx" => "r11d",
            "rax" => "r9",
            "rcx" => "r10",
            "rdx" => "r11",
            _ => name,
        };
        return hi.to_string();
    }
    name.to_string()
}

fn elem_kw(bytes: u32) -> &'static str {
    match bytes {
        2 => "word",
        4 => "dword",
        8 => "qword",
        _ => panic!("element size {bytes}"),
    }
}

/// Address in both syntaxes: `(intel, att)`.
fn address(shape: usize, disp: i64) -> (String, String) {
    const SHAPES: [(&str, Option<(&str, u32)>); 6] = [
        ("rax", None),
        ("rbp", Some(("rcx", 2))),
        ("rsp", Some(("r9", 4))),
        ("r13", None),
        ("r12", Some(("rdi", 8))),
        ("rbx", Some(("r15", 1))),
    ];
    let (base, idx) = SHAPES[shape % SHAPES.len()];
    match idx {
        None => (format!("{base} + {disp}"), format!("{disp}(%{base})")),
        Some((i, s)) => (
            format!("{base} + {i}*{s} + {disp}"),
            format!("{disp}(%{base},%{i},{s})"),
        ),
    }
}

/// What to add to a form: decorations and the memory operand's shape.
#[derive(Clone, Default)]
struct Variant {
    /// Write mask register number (0 = none) and zeroing.
    mask: u8,
    zero: bool,
    /// Broadcast count.
    bcst: Option<u32>,
    /// `{rn-sae}`-style token (without braces).
    rc: Option<&'static str>,
    /// Displacement and address shape of the memory operand.
    disp: i64,
    shape: usize,
    evex: bool,
}

fn render(f: &Form, st: &Style, v: &Variant, intel: bool) -> String {
    let (ia, aa) = address(v.shape, v.disp);
    // A zeroing mask is not accepted on a memory destination (stores).
    let zero = v.zero && !matches!(f.ops.first(), Some(Op::Mem(_)));
    let mut ops: Vec<String> = f
        .ops
        .iter()
        .map(|o| match o {
            Op::Reg(r) => {
                let r = reg_name(r, st);
                if intel { r } else { format!("%{r}") }
            }
            Op::Imm(i) => {
                if intel {
                    i.clone()
                } else {
                    format!("${i}")
                }
            }
            Op::Mem(kw) => {
                let (kw, bc) = match v.bcst {
                    Some(c) => (elem_kw(f.bcst.unwrap().0), format!("{{1to{c}}}")),
                    None => (kw.as_str(), String::new()),
                };
                if intel {
                    format!("{kw} ptr [{ia}]{bc}")
                } else {
                    format!("{aa}{bc}")
                }
            }
        })
        .collect();
    if v.mask != 0 || zero {
        let deco = match (intel, v.mask) {
            (_, 0) => String::new(),
            (true, k) => format!("{{k{k}}}"),
            (false, k) => format!("{{%k{k}}}"),
        };
        ops[0].push_str(&deco);
        if zero {
            ops[0].push_str("{z}");
        }
    }
    if let Some(rc) = v.rc {
        ops.insert(f.rcp, format!("{{{rc}}}"));
    }
    let mnem = if intel { &f.mnem } else { &f.att_mnem };
    let mut line = String::new();
    if v.evex {
        line.push_str("{evex} ");
    }
    line.push_str(mnem);
    if !ops.is_empty() {
        line.push(' ');
        if !intel {
            ops.reverse();
        }
        line.push_str(&ops.join(", "));
    }
    line
}

/// Run `make` over every form and compare each resulting line in one syntax.
fn sweep(intel: bool, make: impl Fn(usize, &Form, &mut Vec<String>)) {
    let mut lines = Vec::new();
    for (i, f) in forms().iter().enumerate() {
        make(i, f, &mut lines);
    }
    lines.sort();
    lines.dedup();
    eprintln!("{} lines", lines.len());
    check_lines(&lines, intel);
}

fn plain_variants(intel: bool) {
    sweep(intel, |_, f, out| {
        for evex in [false, true] {
            let v = Variant {
                evex,
                ..Default::default()
            };
            out.push(render(f, &PLAIN, &v, intel));
        }
    });
}

fn high_register_variants(intel: bool) {
    sweep(intel, |i, f, out| {
        let add = [
            [16, 16, 16],
            [8, 8, 8],
            [28, 28, 28],
            [0, 16, 8],
            [24, 0, 16],
            [16, 24, 0],
        ];
        for (j, a) in add.iter().enumerate() {
            let st = Style {
                vec_add: *a,
                gpr_hi: (i + j) % 2 == 0,
            };
            let v = Variant {
                shape: i + j,
                disp: 0,
                evex: j % 3 == 0,
                ..Default::default()
            };
            out.push(render(f, &st, &v, intel));
        }
    });
}

fn mask_variants(intel: bool) {
    sweep(intel, |i, f, out| {
        if !f.mask {
            return;
        }
        let km = [1u8, 2, 7][i % 3];
        let base = Variant {
            mask: km,
            ..Default::default()
        };
        out.push(render(f, &PLAIN, &base, intel));
        if f.zero {
            let z = Variant {
                zero: true,
                ..base.clone()
            };
            out.push(render(f, &PLAIN, &z, intel));
        }
        let st = Style {
            vec_add: [16, 8, 24],
            gpr_hi: true,
        };
        out.push(render(
            f,
            &st,
            &Variant {
                mask: 3,
                zero: f.zero,
                ..Default::default()
            },
            intel,
        ));
    });
}

fn memory_variants(intel: bool) {
    sweep(intel, |i, f, out| {
        if !f.mem {
            return;
        }
        let n = f.bcst.map_or(f.n, |(b, _)| b as i64).max(1);
        // Compressed displacement boundaries: 127*N and -128*N compress, the next ones do not.
        let disps = [
            0,
            n,
            -n,
            n - 1,
            n + 1,
            64 * n - 1,
            64 * n,
            127 * n,
            127 * n + 1,
            128 * n,
            -128 * n,
            -129 * n,
            -128 * n - 1,
            1 << 20,
        ];
        for (j, d) in disps.iter().enumerate() {
            let v = Variant {
                disp: *d,
                shape: i + j,
                evex: j % 4 == 0,
                ..Default::default()
            };
            let st = Style {
                vec_add: [(j as u32 % 3) * 8, 16, 0],
                gpr_hi: false,
            };
            out.push(render(f, &st, &v, intel));
        }
    });
}

fn broadcast_variants(intel: bool) {
    sweep(intel, |i, f, out| {
        let Some((_, natural)) = f.bcst else { return };
        let counts = if intel {
            vec![natural]
        } else {
            match &f.abn {
                None => vec![natural],
                Some(c) => c.clone(),
            }
        };
        for c in counts {
            for (j, (mask, zero)) in [(0u8, false), (1, false), (2, true)]
                .into_iter()
                .enumerate()
            {
                if (mask != 0 && !f.mask) || (zero && !f.zero) {
                    continue;
                }
                let v = Variant {
                    bcst: Some(c),
                    mask,
                    zero,
                    disp: [0, 4, 8, 252, 508, -512, 1024][(i + j) % 7],
                    shape: i,
                    ..Default::default()
                };
                out.push(render(f, &PLAIN, &v, intel));
            }
        }
    });
}

fn rounding_variants(intel: bool) {
    sweep(intel, |i, f, out| {
        if f.mem {
            return;
        }
        let rcs: &[&'static str] = if f.er {
            &["rn-sae", "rd-sae", "ru-sae", "rz-sae"]
        } else if f.sae {
            &["sae"]
        } else {
            return;
        };
        for (j, rc) in rcs.iter().enumerate() {
            let v = Variant {
                rc: Some(rc),
                ..Default::default()
            };
            out.push(render(f, &PLAIN, &v, intel));
            if f.mask {
                let v = Variant {
                    rc: Some(rc),
                    mask: 1 + ((j + i) % 7) as u8,
                    zero: f.zero,
                    ..Default::default()
                };
                out.push(render(f, &PLAIN, &v, intel));
            }
        }
        let st = Style {
            vec_add: [16, 20, 28],
            gpr_hi: true,
        };
        out.push(render(
            f,
            &st,
            &Variant {
                rc: Some(rcs[0]),
                ..Default::default()
            },
            intel,
        ));
    });
}

#[test]
fn corpus_plain_intel() {
    plain_variants(true);
}

#[test]
fn corpus_plain_att() {
    plain_variants(false);
}

#[test]
fn corpus_high_registers_intel() {
    high_register_variants(true);
}

#[test]
fn corpus_high_registers_att() {
    high_register_variants(false);
}

#[test]
fn corpus_masks_intel() {
    mask_variants(true);
}

#[test]
fn corpus_masks_att() {
    mask_variants(false);
}

#[test]
fn corpus_memory_intel() {
    memory_variants(true);
}

#[test]
fn corpus_memory_att() {
    memory_variants(false);
}

#[test]
fn corpus_broadcast_intel() {
    broadcast_variants(true);
}

#[test]
fn corpus_broadcast_att() {
    broadcast_variants(false);
}

#[test]
fn corpus_rounding_intel() {
    rounding_variants(true);
}

#[test]
fn corpus_rounding_att() {
    rounding_variants(false);
}

// ---- hand-written lines ----

fn hand(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

#[test]
fn hand_written_accepted_lines() {
    let lines = hand(HAND_OK);
    assert!(lines.len() > 250);
    check_lines(&lines, false);
}

#[test]
fn hand_written_rejected_lines() {
    for line in hand(HAND_ERR) {
        let src = format!("{line}\n");
        assert!(llc_ok(&src).is_none(), "llc accepts: {line}");
        assert!(mine(&src).is_err(), "we accept: {line}");
    }
}

/// Intel-syntax spellings of the opmask, gather and scatter instructions.
#[test]
fn hand_written_intel() {
    let lines: Vec<String> = [
        "vgatherdps zmm2{k1}, [rax + zmm1*4 + 8]",
        "vgatherdps xmm3{k1}, [rax + xmm17*4 + 4]",
        "vgatherqpd zmm3{k2}, qword ptr [r9 + zmm20*8 - 256]",
        "vpgatherdd zmm3{k1}, dword ptr [rax + zmm1*4 + 4]",
        "vpgatherqq ymm3{k1}, [rax + ymm1*4 + 4]",
        "vscatterdps [rax + zmm1*4 + 508]{k1}, zmm3",
        "vscatterdps [rax + zmm1*4 + 512]{k1}, zmm3",
        "vpscatterqd [rbp + zmm31*2]{k7}, ymm30",
        "vp2intersectd k2, zmm1, zmm2",
        "vp2intersectq k7, ymm17, [rax]",
        "kmovw k1, k2",
        "kmovw k1, word ptr [rax]",
        "kmovw word ptr [rax + 2], k1",
        "kmovb k1, eax",
        "kmovd k1, eax",
        "kmovq k1, rax",
        "kmovq rax, k1",
        "kmovd r8d, k1",
        "kandw k3, k2, k1",
        "kunpckdq k3, k2, k1",
        "knotq k2, k1",
        "ktestb k2, k1",
        "kortestd k2, k1",
        "kshiftlw k2, k1, 1",
        "kshiftrq k2, k1, 255",
        "vaesenc ymm3, ymm2, ymm1",
        "vaesenc zmm3, zmm2, zmm1",
        "vaesdeclast xmm3, xmm2, xmm17",
        "vpclmulqdq ymm3, ymm2, ymm1, 1",
        "vpclmulqdq zmm3, zmm2, zmm1, 17",
        "vgf2p8affineqb ymm3, ymm2, ymm1, 1",
        "vgf2p8mulb zmm3, zmm2, zmm1",
        "vgf2p8mulb xmm3, xmm2, xmm1",
        "{vex} vpdpbusd xmm3, xmm2, xmm1",
        "{vex} vpmadd52luq ymm3, ymm2, ymm1",
        "vpdpbusd xmm3, xmm2, xmm1",
        "vpmadd52huq ymm3, ymm2, ymm1",
        "vcmpltps k1, zmm2, zmm1",
        "vpcmpltd k1, zmm2, zmm1",
        "vpcmpnequb k1{k2}, zmm2, zmm1",
        "vaddps xmm3, xmm2, xmm1",
        "vaddps xmm3, xmm2, xmm17",
        "{evex} vaddps xmm3, xmm2, xmm1",
        "{vex} vaddps xmm3, xmm2, xmm1",
        "{vex3} vaddps xmm3, xmm2, xmm1",
        "{evex} {vex} vaddps xmm3, xmm2, xmm1",
        "{vex} {evex} vaddps xmm3, xmm2, xmm1",
        "vaddps zmm3{k1}{z}, zmm2, zmm1",
        "vaddps zmm3, zmm2, zmm1, {rn-sae}",
        "vaddps zmm3, zmm2, dword ptr [rax]{1to16}",
        "vcvtsi2ss xmm2, xmm1, {rn-sae}, eax",
        "vcvtsi2ss xmm2, xmm1, {rz-sae}, rax",
        "vcvtss2si eax, xmm1, {rd-sae}",
        "vcmpps k1, zmm2, zmm1, {sae}, 1",
        "vucomiss xmm2, xmm1, {sae}",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    check_lines(&lines, true);
}

// ---- errors ----

/// Both assemblers reject; our message contains `needle`.
fn rejected(src: &str, needle: &str) {
    assert!(llc_ok(src).is_none(), "llc accepts: {src}");
    match mine(src) {
        Ok(b) => panic!("we accept {src}: {b:02x?}"),
        Err(e) => assert!(e.contains(needle), "{e}\nfor {src}"),
    }
}

#[test]
fn decoration_errors() {
    rejected("vaddps %zmm1,%zmm2,%zmm3{%k0}\n", "k0");
    rejected("vaddps %zmm1,%zmm2{%k1},%zmm3\n", "invalid operand");
    rejected("vaddps (%rax){1to8},%zmm2,%zmm3\n", "invalid operand");
    rejected("vaddps {rn-sae},(%rax),%zmm2,%zmm3\n", "invalid operand");
    rejected("vaddps %zmm1,%zmm2,%zmm3{%k1}{%k2}\n", "duplicate");
    rejected("vmovups %zmm1,(%rax){%k1}{z}\n", "invalid operand");
    // Zeroing a memory destination is invalid for every store-like form.
    for src in [
        "vcompressps %zmm1, (%rax){%k1}{z}",
        "vpcompressd %zmm1, (%rax){%k1}{z}",
        "vpmovqd %zmm1,(%rax){%k1}{z}",
        "vextracti64x4 $1,%zmm1,(%rax){%k1}{z}",
        "vcvtps2ph $1,%zmm1,(%rax){%k1}{z}",
    ] {
        rejected(&format!("{src}\n"), "invalid operand");
        rejected(
            &format!("{src}\n").replace("{%k1}{z}", "{%k1}{z}"),
            "invalid operand",
        );
    }
    rejected(
        ".intel_syntax noprefix\nvcompressps zmmword ptr [rax]{k1}{z}, zmm1\n",
        "invalid operand",
    );
    // Without a mask `{z}` is ignored, as in LLVM.
    assert_eq!(
        mine("vcompressps %zmm1, (%rax){z}\n").unwrap(),
        mine("vcompressps %zmm1, (%rax)\n").unwrap()
    );
}

#[test]
fn vsib_size_keywords_and_ambiguity_in_intel_syntax() {
    let intel = ".intel_syntax noprefix\n";
    for src in [
        "vpgatherdd zmm1 {k1}, zmmword ptr [rax+zmm2*4]",
        "vpgatherdd zmm1 {k1}, byte ptr [rax+zmm2*4]",
        "vpgatherdd zmm1 {k1}, qword ptr [rax+zmm2*4]",
        "vgatherdpd zmm1 {k1}, dword ptr [rax+ymm2*8]",
        "vpscatterdd zmmword ptr [rax+zmm2*4] {k1}, zmm1",
        "vpgatherdd ymm1, qword ptr [rax+ymm2*4], ymm3",
        "vcvtusi2sd xmm1, xmm2, [rax]",
        "vcvtusi2ss xmm1, xmm2, [rax]",
        "vcvtusi2sh xmm1, xmm2, [rax]",
        "vcvtsi2ss xmm1, xmm17, [rax]",
    ] {
        rejected(&format!("{intel}{src}\n"), "");
    }
    let ok: Vec<String> = [
        "vpgatherdd zmm1 {k1}, dword ptr [rax+zmm2*4]",
        "vpgatherqq zmm1 {k1}, qword ptr [rax+zmm2*8]",
        "vgatherdpd zmm1 {k1}, qword ptr [rax+ymm2*8]",
        "vpscatterdd dword ptr [rax+zmm2*4] {k1}, zmm1",
        "vgatherdps ymm1, dword ptr [rax+ymm2*4], ymm3",
        "vcvtusi2sd xmm1, xmm2, dword ptr [rax]",
        "vcvtusi2sd xmm1, xmm2, qword ptr [rax]",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    check_lines(&ok, true);
}

/// LLVM maps these spellings in AT&T syntax only.
#[test]
fn att_only_aliases_are_rejected_in_intel_syntax() {
    let intel = ".intel_syntax noprefix\n";
    for src in [
        "vpand zmm3, zmm2, zmmword ptr [rax]",
        "vpand xmm17, xmm2, xmmword ptr [rax]",
        "vpand ymm3 {k1}, ymm2, [rax]",
        "vpor ymm3, ymm18, ymmword ptr [rax]",
        "vpandn xmm3, xmm2, [rax]{1to2}",
        "vpxor zmm3, zmm2, zmmword ptr [rax]",
        "vcvtss2usil eax, xmm1",
        "vcvtsd2usiq rax, qword ptr [rax]",
        "vcvttsh2usil eax, xmm1",
        "vcvtdq2phx xmm1, xmmword ptr [rax]",
        "vcvtsi2ssl xmm1, xmm17, dword ptr [rax]",
    ] {
        rejected(&format!("{intel}{src}\n"), "invalid");
    }
    // The AT&T spellings and the Intel ones that LLVM does accept.
    check_lines(
        &[
            "vpand (%rax),%zmm2,%zmm3".to_string(),
            "vcvtss2usil %xmm1,%eax".to_string(),
            "vpclmullqlqdq %zmm1,%zmm2,%zmm3".to_string(),
        ],
        false,
    );
    check_lines(
        &[
            "vpclmullqlqdq zmm3, zmm2, zmm1".to_string(),
            "vcvtneps2bf16x xmm1, xmmword ptr [rax]".to_string(),
            "vcvtneps2bf16y xmm1, ymmword ptr [rax]".to_string(),
            "vpandq zmm3, zmm2, zmmword ptr [rax]".to_string(),
        ],
        true,
    );
}

/// The AVX10.2 instructions (and the AVX10.2-only forms of `vmovd`/`vmovw`/`vmpsadbw`) are
/// supported, gated by `avx10.2`; the exhaustive comparison is in `x86_64_gaps_reference.rs`.
#[test]
fn avx10_2_forms_need_the_feature() {
    for src in [
        "vmovd %xmm1,%xmm2\n",
        "vmovw %xmm1,%xmm2\n",
        "{evex} vmpsadbw $1,%xmm1,%xmm2,%xmm3\n",
        "vminmaxps $1,%xmm1,%xmm2,%xmm3\n",
    ] {
        assert!(llc_ok(src).is_some(), "llc rejects: {src}");
        assert!(mine_with(src, Some("x86-64"), None).is_err(), "{src}");
        assert!(
            mine_with(src, Some("x86-64"), Some("+avx10.2")).is_ok(),
            "{src}"
        );
        assert_eq!(mine(src).ok(), llc_ok(src), "{src}");
    }
}

/// LLVM accepts these, we report a clear error for the unsupported family.
fn unsupported(src: &str, needle: &str) {
    assert!(llc_ok(src).is_some(), "llc rejects: {src}");
    match mine(src) {
        Ok(b) => panic!("we accept {src}: {b:02x?}"),
        Err(e) => assert!(e.contains(needle), "{e}\nfor {src}"),
    }
}

#[test]
fn unsupported_families_are_clear_errors() {
    unsupported("v4fmaddps (%rax),%zmm4,%zmm1\n", "Xeon Phi");
    unsupported("vexp2ps %zmm1,%zmm2\n", "Xeon Phi");
    unsupported("vrcp28ps %zmm1,%zmm2\n", "Xeon Phi");
    unsupported("vgatherpf0dps (%rax,%zmm1,4){%k1}\n", "Xeon Phi");
}

// ---- gating ----

fn gated(src: &str, cpu: Option<&str>, ext: Option<&str>, ok: bool) {
    let r = mine_with(src, cpu, ext);
    assert_eq!(r.is_ok(), ok, "{src} with cpu {cpu:?} ext {ext:?}: {r:?}");
}

#[test]
fn cpu_and_extension_gating() {
    let z = "vaddps %zmm1,%zmm2,%zmm3\n";
    let x = "vaddps %xmm17,%xmm2,%xmm3\n";
    gated(z, Some("x86-64"), None, false);
    gated(z, Some("skylake"), None, false);
    gated(z, Some("skylake-avx512"), None, true);
    gated(z, Some("x86-64"), Some("+avx512f"), true);
    gated(z, Some("max"), None, true);
    // xmm/ymm EVEX forms need AVX512VL.
    gated(x, Some("knl"), None, false);
    gated(x, Some("x86-64"), Some("+avx512f"), false);
    gated(x, Some("x86-64"), Some("+avx512f,+avx512vl"), true);
    gated(x, Some("skylake-avx512"), None, true);
    // Subfeatures and their implications.
    let sub = [
        ("vpmadd52luq %zmm1,%zmm2,%zmm3\n", "+avx512ifma"),
        ("vpermb %zmm1,%zmm2,%zmm3\n", "+avx512vbmi"),
        ("vpshldvd %zmm1,%zmm2,%zmm3\n", "+avx512vbmi2"),
        ("vpdpbusd %zmm1,%zmm2,%zmm3\n", "+avx512vnni"),
        ("vpopcntb %zmm1,%zmm2\n", "+avx512bitalg"),
        ("vpopcntd %zmm1,%zmm2\n", "+avx512vpopcntdq"),
        ("vdpbf16ps %zmm1,%zmm2,%zmm3\n", "+avx512bf16"),
        ("vaddph %zmm1,%zmm2,%zmm3\n", "+avx512fp16"),
        ("vp2intersectd %zmm1,%zmm2,%k1\n", "+avx512vp2intersect"),
        ("vplzcntd %zmm1,%zmm2\n", "+avx512cd"),
        ("vpmullq %zmm1,%zmm2,%zmm3\n", "+avx512dq"),
        ("vpaddb %zmm1,%zmm2,%zmm3\n", "+avx512bw"),
        ("vaesenc %zmm1,%zmm2,%zmm3\n", "+vaes,+avx512f"),
        ("vpclmulqdq $1,%zmm1,%zmm2,%zmm3\n", "+vpclmulqdq,+avx512f"),
        ("vgf2p8mulb %zmm1,%zmm2,%zmm3\n", "+gfni,+avx512bw"),
    ];
    for (src, feat) in sub {
        gated(src, Some("x86-64"), Some("+avx512f"), false);
        gated(
            src,
            Some("x86-64"),
            Some(&format!("+avx512f,+avx512bw,{feat}")),
            true,
        );
    }
    // Implied features: FP16 brings BW, DQ and VL; VBMI brings BW.
    gated(
        "vpaddb %zmm1,%zmm2,%zmm3\n",
        Some("x86-64"),
        Some("+avx512fp16"),
        true,
    );
    gated(
        "vpermb %zmm1,%zmm2,%zmm3\n",
        Some("x86-64"),
        Some("+avx512vbmi"),
        true,
    );
    // AVX10.1 enables AVX512 F/CD/BW/DQ/VL and the subfeatures, but not VP2INTERSECT.
    gated(z, Some("x86-64"), Some("+avx10.1"), true);
    gated(z, Some("x86-64"), Some("+avx10.1-512"), true);
    gated(
        "vaddph %zmm1,%zmm2,%zmm3\n",
        Some("x86-64"),
        Some("+avx10.1"),
        true,
    );
    gated(
        "vp2intersectd %zmm1,%zmm2,%k1\n",
        Some("x86-64"),
        Some("+avx10.1"),
        false,
    );
    // Opmask instructions.
    gated("kmovw %k1,%k2\n", Some("x86-64"), None, false);
    gated("kmovw %k1,%k2\n", Some("x86-64"), Some("+avx512f"), true);
    gated("kmovb %k1,%k2\n", Some("x86-64"), Some("+avx512f"), false);
    gated("kmovb %k1,%k2\n", Some("x86-64"), Some("+avx512dq"), true);
    gated("kmovd %k1,%k2\n", Some("x86-64"), Some("+avx512bw"), true);
    // CPUs.
    gated(z, Some("icelake-server"), None, true);
    gated("vpopcntd %zmm1,%zmm2\n", Some("icelake-server"), None, true);
    gated(
        "vp2intersectd %zmm1,%zmm2,%k1\n",
        Some("tigerlake"),
        None,
        true,
    );
    gated(
        "vp2intersectd %zmm1,%zmm2,%k1\n",
        Some("icelake-server"),
        None,
        false,
    );
    gated(
        "vaddph %zmm1,%zmm2,%zmm3\n",
        Some("sapphirerapids"),
        None,
        true,
    );
    gated(
        "vaddph %zmm1,%zmm2,%zmm3\n",
        Some("icelake-server"),
        None,
        false,
    );
    gated(
        "vdpbf16ps %zmm1,%zmm2,%zmm3\n",
        Some("cooperlake"),
        None,
        true,
    );
    gated(
        "vdpbf16ps %zmm1,%zmm2,%zmm3\n",
        Some("cascadelake"),
        None,
        false,
    );
}

#[test]
fn full_length_of_known_encodings() {
    // 62 P0 P1 P2 opcode modrm: a fixed spot check of prefix fields.
    let cases: &[(&str, &[u8])] = &[
        (
            "vaddps %zmm1,%zmm2,%zmm3",
            &[0x62, 0xf1, 0x6c, 0x48, 0x58, 0xd9],
        ),
        (
            "vaddps %zmm17,%zmm2,%zmm3{%k1}{z}",
            &[0x62, 0xb1, 0x6c, 0xc9, 0x58, 0xd9],
        ),
        (
            "vaddps {rz-sae},%zmm1,%zmm2,%zmm3",
            &[0x62, 0xf1, 0x6c, 0x78, 0x58, 0xd9],
        ),
        ("vaddps %xmm1,%xmm2,%xmm3", &[0xc5, 0xe8, 0x58, 0xd9]),
        (
            "vaddps 128(%rax),%zmm2,%zmm3",
            &[0x62, 0xf1, 0x6c, 0x48, 0x58, 0x58, 0x02],
        ),
        (
            "vaddps 4(%rax){1to16},%zmm2,%zmm3",
            &[0x62, 0xf1, 0x6c, 0x58, 0x58, 0x58, 0x01],
        ),
    ];
    for (src, bytes) in cases {
        let got = mine(&format!("{src}\n")).unwrap();
        let exp = llc_ok(&format!("{src}\n")).unwrap();
        assert_eq!(exp, got, "{src}");
        assert_eq!(exp, *bytes, "{src}");
    }
}

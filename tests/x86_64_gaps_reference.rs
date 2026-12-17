//! Differential tests for the bug-fix and gap-filling round of the x86-64 backend: Intel-syntax
//! rejection of AT&T-only spellings, memory-operand size checks, and the newer instruction
//! set extensions (AVX10.2, TBM, AMX, SHA512/SM3/SM4, VNNI-INT8/16, ...).  Every case is
//! compared against `llc` with a pinned `-mcpu` and the `-mattr` the extension needs.

mod common;

use any_assembler::{AsmConfig, Target, X86Target, assemble};
use common::{LlcTarget, llc_bytes};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn llc_target(cpu: &'static str, mattr: Option<&'static str>) -> LlcTarget {
    LlcTarget {
        triple: "x86_64-unknown-none-elf",
        cpu: Some(cpu),
        mattr,
        emulation: "elf_x86_64",
    }
}

fn mine(source: &str, cpu: &str, ext: Option<&str>) -> Result<Vec<u8>, String> {
    let target = X86Target::from_cli("x86_64", None, Some(cpu), ext)?;
    assemble(source, &AsmConfig::new(Target::X86_64(target)))
        .map(|o| o.text_bytes().to_vec())
        .map_err(|e| e.to_string())
}

/// The bytes of `source` from `llc`, or its error text.
fn llc(source: &str, cpu: &'static str, mattr: Option<&'static str>) -> Result<Vec<u8>, String> {
    catch_unwind(AssertUnwindSafe(|| {
        llc_bytes(source, &llc_target(cpu, mattr), 0, &[])
    }))
    .map_err(|e| {
        e.downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default()
    })
}

/// Both assemblers produce the same bytes.  `ext` is passed as `--extensions` and `mattr` as
/// llc's `-mattr` (the same feature list).
fn check(source: &str, cpu: &'static str, mattr: Option<&'static str>) {
    let expected = llc(source, cpu, mattr).unwrap_or_else(|e| panic!("llc failed: {e}\n{source}"));
    let actual = mine(source, cpu, mattr).unwrap_or_else(|e| panic!("{e}\n{source}"));
    assert_eq!(
        actual, expected,
        "mismatch for:\n{source}\nexpected: {expected:02x?}\nactual:   {actual:02x?}"
    );
}

/// Both assemblers reject `source`; ours with `needle` in the message.
fn check_rejects(source: &str, needle: &str, cpu: &'static str, mattr: Option<&'static str>) {
    match mine(source, cpu, mattr) {
        Ok(b) => panic!("accepted {source:?}: {b:02x?}"),
        Err(e) => assert!(e.contains(needle), "{e:?} lacks {needle:?} for {source:?}"),
    }
    assert!(llc(source, cpu, mattr).is_err(), "llc accepts {source:?}");
}

const INTEL: &str = ".intel_syntax noprefix\n";

/// Lines per `llc` run of the corpora.
const CHUNK: usize = 3000;

fn corpus_source(lines: &[&str], intel: bool) -> String {
    let mut s = String::new();
    if intel {
        s.push_str(INTEL);
    }
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s
}

/// Every line of `corpus` (instructions LLVM accepts) assembles to LLVM's bytes.  A failing
/// batch is bisected down to the offending line.
fn check_corpus(corpus: &str, intel: bool, cpu: &'static str, mattr: Option<&'static str>) {
    let lines: Vec<&str> = corpus.lines().filter(|l| !l.trim().is_empty()).collect();
    for chunk in lines.chunks(CHUNK) {
        let src = corpus_source(chunk, intel);
        let expected = llc(&src, cpu, mattr).unwrap_or_else(|e| panic!("llc failed: {e}"));
        if mine(&src, cpu, mattr).ok().as_deref() == Some(expected.as_slice()) {
            continue;
        }
        for line in chunk {
            let one = corpus_source(&[line], intel);
            let want = llc(&one, cpu, mattr).unwrap_or_else(|e| panic!("llc failed: {e}"));
            let got = mine(&one, cpu, mattr);
            assert_eq!(
                got.as_ref().ok(),
                Some(&want),
                "{line}: ours {got:02x?}, llc {want:02x?}"
            );
        }
        panic!("batch mismatch without a line mismatch");
    }
}

/// Every line of `corpus` is rejected by LLVM (one error per line) and by this assembler.
fn check_corpus_err(corpus: &str, intel: bool, cpu: &'static str, mattr: Option<&'static str>) {
    let lines: Vec<&str> = corpus.lines().filter(|l| !l.trim().is_empty()).collect();
    for chunk in lines.chunks(CHUNK) {
        let err = llc(&corpus_source(chunk, intel), cpu, mattr).expect_err("llc accepts");
        assert_eq!(
            err.matches("error:").count(),
            chunk.len(),
            "llc accepts some of:\n{chunk:#?}"
        );
    }
    for line in &lines {
        if let Ok(b) = mine(&corpus_source(&[line], intel), cpu, mattr) {
            panic!("{line}: accepted as {b:02x?}");
        }
    }
}

/// Mnemonics only spelled in AT&T syntax: llc says "invalid instruction mnemonic" in Intel
/// syntax, and this assembler must too (one batch per list; llc reports every line).
#[test]
fn intel_rejects_att_only_mnemonics() {
    const NAMES: &str = "cbtw cltd cltq cmpsl cqto crc32b crc32l crc32q crc32w cvtsi2sdl cvtsi2sdq \
        cvtsi2ssl cvtsi2ssq cwtd cwtl faddl fadds fcoml fcompl fcomps fcoms fdivl fdivrl fdivrs \
        fdivs fiaddl fiadds ficoml ficompl ficomps ficoms fidivl fidivrl fidivrs fidivs fildl \
        fildll fildq filds fimull fimuls fistl fistpl fistpll fistpq fistps fists fisttpl \
        fisttpll fisttpq fisttps fisubl fisubrl fisubrs fisubs fldl flds fldt fmull fmuls fstl \
        fstpl fstps fstpt fsts fsubl fsubrl fsubrs fsubs insl iretl iretw lcalll lcallq lcallw \
        leaveq ljmpl ljmpq ljmpw lmsww lodsl lret lretl lretq lretw movsbl movsbq movsbw movsl \
        movslq movswl movswq movzb movzbl movzbq movzbw movzw movzwl movzwq nopl nopq nopw outsl \
        pcmpestril pcmpestrml retq retw scasl stosl sysexitl sysretl vcvtdq2phx vcvtdq2phy \
        vcvtpd2dqx vcvtpd2dqy vcvtpd2phx vcvtpd2phy vcvtpd2phz vcvtpd2psx vcvtpd2psy vcvtpd2udqx \
        vcvtpd2udqy vcvtps2phxx vcvtps2phxy vcvtqq2phx vcvtqq2phy vcvtqq2phz vcvtqq2psx \
        vcvtqq2psy vcvtsd2usil vcvtsd2usiq vcvtsh2usil vcvtsh2usiq vcvtsi2sdl vcvtsi2sdq \
        vcvtsi2shl vcvtsi2shq vcvtsi2ssl vcvtsi2ssq vcvtss2usil vcvtss2usiq vcvttpd2dqx \
        vcvttpd2dqy vcvttpd2udqx vcvttpd2udqy vcvttsd2usil vcvttsd2usiq vcvttsh2usil \
        vcvttsh2usiq vcvttss2usil vcvttss2usiq vcvtudq2phx vcvtudq2phy vcvtuqq2phx vcvtuqq2phy \
        vcvtuqq2phz vcvtuqq2psx vcvtuqq2psy vcvtusi2sdl vcvtusi2sdq vcvtusi2shl vcvtusi2shq \
        vcvtusi2ssl vcvtusi2ssq vfpclasspdx vfpclasspdy vfpclasspdz vfpclassphx vfpclassphy \
        vfpclassphz vfpclasspsx vfpclasspsy vfpclasspsz vpcmpestril vpcmpestrml ud2b";
    let names: Vec<&str> = NAMES.split_whitespace().collect();
    assert_eq!(names.len(), 176);
    let source = format!("{INTEL}{}\n", names.join("\n"));
    let err = llc(&source, "x86-64", None).expect_err("llc accepts");
    assert_eq!(
        err.matches("invalid instruction mnemonic").count(),
        names.len(),
        "{err}"
    );
    for name in &names {
        let e = mine(&format!("{INTEL}{name}\n"), "max", None).expect_err(name);
        assert!(e.contains("invalid instruction mnemonic"), "{name}: {e}");
    }
}

/// The AT&T spellings stay accepted, byte for byte.
#[test]
fn att_spellings_still_assemble() {
    let src = "
    vcvtpd2psx (%rax), %xmm1
    vcvtpd2psy (%rax), %xmm1
    vcvtpd2dqx (%rax), %xmm1
    vcvtpd2dqy (%rax), %xmm1
    vcvttpd2dqx (%rax), %xmm1
    vcvttpd2dqy (%rax), %xmm1
    vcvtsi2ssl %eax, %xmm2, %xmm1
    vcvtsi2ssq %rax, %xmm2, %xmm1
    vcvtsi2sdl %eax, %xmm2, %xmm1
    vcvtsi2sdq %rax, %xmm2, %xmm1
    cvtsi2ssl %eax, %xmm1
    cvtsi2sdq (%rax), %xmm1
    fadds (%rax)
    fildll (%rax)
    movsbl %al, %eax
    movzwq %ax, %rax
    movslq %eax, %rax
    cltq
    cqto
    lodsl
    retq
    leaveq
    lretq
    nopw (%rax)
    crc32b %al, %eax
    movsl
    xlat
    lret
";
    check(src, "x86-64", Some("+avx,+sse4.2"));
}

/// Mnemonics only spelled in Intel syntax.
#[test]
fn att_rejects_intel_only_mnemonics() {
    for name in [
        "insd", "lodsd", "outsd", "retf", "scasd", "stosd", "movsxd", "movsd", "cmpsd",
    ] {
        let src = format!("{name}\n");
        if llc(&src, "x86-64", None).is_ok() {
            // `movsd` alone is not an error in LLVM's AT&T syntax; skip the shared spellings.
            continue;
        }
        let e = mine(&src, "max", None).expect_err(name);
        assert!(e.contains("invalid"), "{name}: {e}");
    }
    check_rejects("movsxd %eax, %rax\n", "invalid", "x86-64", None);
    check_rejects("movsd (%rsi), (%rdi)\n", "invalid", "x86-64", None);
    check_rejects("cmpsd (%rsi), (%rdi)\n", "invalid", "x86-64", None);
    check_rejects("ud0 %eax, %eax\n", "invalid", "x86-64", None);
    check_rejects("ud0l (%rax), %eax\n", "invalid", "x86-64", None);
    check_rejects(
        "movdiril %eax, (%rax)\n",
        "invalid",
        "x86-64",
        Some("+movdiri"),
    );
    check_rejects("wrssdl %eax, (%rax)\n", "invalid", "x86-64", Some("+shstk"));
    check_rejects(
        "wrussdl %eax, (%rax)\n",
        "invalid",
        "x86-64",
        Some("+shstk"),
    );
    // The Intel spellings of the string instructions stay.
    check(
        &format!(
            "{INTEL}insd\noutsd\nlodsd\nscasd\nstosd\nmovsd dword ptr [rdi], dword ptr [rsi]\nretf\nretf 4\nmovsxd rax, eax\n"
        ),
        "x86-64",
        None,
    );
}

/// `cmp<cc>xadd` memory operands have the size of the register operands.
#[test]
fn cmpccxadd_memory_size() {
    let mattr = Some("+cmpccxadd");
    check(
        &format!(
            "{INTEL}cmpaxadd dword ptr [rax], ecx, edx\ncmpaxadd qword ptr [rax], rcx, rdx\ncmpaxadd [rax], rcx, rdx\n"
        ),
        "x86-64",
        mattr,
    );
    for bad in [
        "cmpaxadd qword ptr [rax], ecx, edx",
        "cmpaxadd dword ptr [rax], rcx, rdx",
        "cmpbexadd xmmword ptr [rax], ecx, edx",
    ] {
        check_rejects(
            &format!("{INTEL}{bad}\n"),
            "invalid operand",
            "x86-64",
            mattr,
        );
    }
}

/// Memory operands whose explicit `ptr` size must match what the instruction reads.
#[test]
fn memory_operand_sizes() {
    let ok = "
    movbe eax, dword ptr [rax]
    movbe word ptr [rax], ax
    movbe rax, qword ptr [rax]
    movnti dword ptr [rax], eax
    movnti qword ptr [rax], rax
    movdiri qword ptr [rax], rax
    invlpg byte ptr [rax]
    invpcid rax, xmmword ptr [rax]
    invept rax, xmmword ptr [rax]
    movdir64b rax, zmmword ptr [rax]
    enqcmd rax, zmmword ptr [rax]
    punpcklbw mm1, dword ptr [rax]
    xlatb
    xlat byte ptr [rbx]
";
    check(
        &format!("{INTEL}{ok}"),
        "x86-64",
        Some("+movbe,+movdiri,+invpcid,+movdir64b,+enqcmd,+mmx"),
    );
    let attr = Some("+movbe,+movdiri,+invpcid,+movdir64b,+enqcmd,+raoint,+shstk");
    for bad in [
        "movbe eax, byte ptr [rax]",
        "movbe qword ptr [rax], eax",
        "movnti byte ptr [rax], eax",
        "movnti qword ptr [rax], eax",
        "movdiri word ptr [rax], eax",
        "aadd byte ptr [rax], eax",
        "wrssd qword ptr [rax], eax",
        "invlpg dword ptr [rax]",
        "invpcid rax, qword ptr [rax]",
        "invept rax, dword ptr [rax]",
        "movdir64b rax, xmmword ptr [rax]",
        "enqcmds rax, qword ptr [rax]",
        "punpcklbw mm1, qword ptr [rax]",
        "xlatb dword ptr [rbx]",
        "movsb eax, al",
        "movsw eax, ax",
        "movsxd eax, eax",
    ] {
        check_rejects(&format!("{INTEL}{bad}\n"), "invalid", "max", attr);
    }
}

/// AT&T aliases LLVM accepts that were rejected before.
#[test]
fn att_aliases() {
    let src = "
    div %ecx, %eax
    div %cl, %al
    div (%rax), %rax
    divl (%rax), %eax
    idivb (%rax), %al
    idivw %cx, %ax
    mov %xmm1, (%rax)
    mov (%rax), %xmm1
    mov %mm1, (%rax)
    mov (%rax), %mm1
    movsx %eax, %rax
    retw $1
    ud2b (%rax), %eax
    ud2b %ax, %ax
    lar %eax, %ax
    lar %eax, %rax
    lar %rax, %eax
    lar %ax, %rax
    lsl %eax, %rax
    lsl %rax, %ax
    pinsrb $1, %rax, %xmm1
    pinsrw $1, %rax, %xmm1
    pinsrw $1, %rax, %mm1
";
    check(src, "x86-64", Some("+sse4.1"));
    for bad in [
        "mul %ecx, %eax",
        "div %ecx, %edx",
        "mov %xmm1, %xmm2",
        "movsx (%rax), %rax",
    ] {
        check_rejects(&format!("{bad}\n"), "", "x86-64", Some("+sse4.1"));
    }
    // Intel syntax has the two-operand `div` too, but neither the `mov` nor the `movsx` alias.
    check(
        &format!("{INTEL}div eax, ecx\ndiv eax, dword ptr [rax]\nidiv al, cl\nlar eax, eax\n"),
        "x86-64",
        None,
    );
    check_rejects(
        &format!("{INTEL}mov xmm1, qword ptr [rax]\n"),
        "invalid",
        "x86-64",
        None,
    );
    check_rejects(
        &format!("{INTEL}movsx rax, eax\n"),
        "invalid",
        "x86-64",
        None,
    );
}

/// `x`/`y`/`z`-suffixed conversions take a register of that width as well as memory.
#[test]
fn suffixed_register_conversions() {
    let src = "
    vcvtpd2psx %xmm1, %xmm2
    vcvtpd2psy %ymm1, %xmm2
    vcvtpd2dqx %xmm1, %xmm2
    vcvtpd2dqy %ymm1, %xmm2
    vcvttpd2dqx %xmm1, %xmm2
    vcvttpd2dqy %ymm1, %xmm2
    vcvtpd2udqx %xmm1, %xmm2
    vcvtpd2udqy %ymm1, %xmm2
    vcvtpd2phx %xmm1, %xmm2
    vcvtpd2phy %ymm1, %xmm2
    vcvtpd2phz %zmm1, %xmm2
    vcvtqq2psx %xmm1, %xmm2
    vcvtqq2psy %ymm1, %xmm2
    vcvtdq2phx %xmm1, %xmm2
    vcvtdq2phy %ymm1, %xmm2
    vcvtps2phxx %xmm1, %xmm2
    vcvtps2phxy %ymm1, %xmm2
    vcvtuqq2phz %zmm1, %xmm2
    vcvtpd2psx %xmm1, %xmm2 {%k1}
    vcvtpd2psx %xmm17, %xmm2
    vcvtpd2psx %xmm1, %xmm20
    vfpclasspdx $1, %xmm1, %k1
    vfpclasspsy $1, %ymm1, %k1
    vfpclassphz $1, %zmm1, %k1
    vcvtneps2bf16x %xmm1, %xmm2
    vcvtneps2bf16y %ymm1, %xmm2
    {vex} vcvtneps2bf16x %xmm1, %xmm2
";
    let features = "+avx512f,+avx512vl,+avx512fp16,+avx512dq,+avx512bf16,+avxneconvert";
    check(src, "x86-64", Some(features));
    for bad in [
        "vcvtpd2psx %ymm1, %xmm2",
        "vcvtpd2psy %xmm1, %xmm2",
        "vcvtpd2psz %zmm1, %ymm2",
    ] {
        check_rejects(&format!("{bad}\n"), "invalid", "x86-64", Some(features));
    }
    // The Intel syntax has no such spellings, with registers or memory.
    check_rejects(
        &format!("{INTEL}vcvtpd2psx xmm1, xmm2\n"),
        "invalid instruction mnemonic",
        "x86-64",
        Some(features),
    );
    check(
        &format!("{INTEL}vcvtneps2bf16x xmm1, xmm2\nvcvtneps2bf16y xmm1, ymm2\n"),
        "x86-64",
        Some(features),
    );
}

/// LLVM maps `call`/`jmp` with a non-qword `ptr` size to the far forms (`call byte ptr [rax]`
/// is `lcall`, FF /3); this assembler rejects such operands instead.
#[test]
fn indirect_branch_sizes_documented_difference() {
    assert!(mine(&format!("{INTEL}call byte ptr [rax]\n"), "x86-64", None).is_err());
    assert_eq!(
        llc(&format!("{INTEL}call byte ptr [rax]\n"), "x86-64", None).unwrap(),
        [0xff, 0x18]
    );
}

/// The `{rex}` pseudo prefix and the raw `rex64` prefix.
#[test]
fn rex_prefixes() {
    let src = "
    {rex} add %eax, %ebx
    {rex} mov %eax, (%rax)
    {rex} nop
    {rex} ret
    {rex} movb %al, (%rax)
    {rex} movzbl %al, %eax
    {rex} push %rax
    {rex} jmp *%rax
    {rex} addps %xmm1, %xmm2
    {rex} mov %r8d, %eax
    {rex} mov %rax, %rbx
    {rex} add %sil, %al
    {rex} movsl
    {rex} lodsb
    {rex} cmpxchg %eax, (%rbx)
    {rex} lock xadd %eax, (%rbx)
    {rex} data16 nop
    {rex} addr32 nop
    {rex} cs nop
    {rex} addr32 mov (%eax), %ebx
    {rex} data16 mov %r8d, %eax
    {rex} fs mov %eax, (%rax)
    {rex} xacquire lock add %eax, (%rax)
    {rex} cs rep movsl
    {rex} rep stosb
    {rex} data16 rep stosb
    {rex} rex64 nop
    {rex} {evex} add %eax, %ebx
    {evex} {rex} add %eax, %ebx
    rex64 mov %rax, %rbx
    rex64 mov %eax, %ebx
    rex64 nop
    rex64 ret
    rex64 jmp *%rax
    rex64 movsl
    rex64 add %eax, %ebx
    rex64 syscall
    rex64 pushq %rax
    rex64 vaddps %xmm1, %xmm2, %xmm3
    rex64 data16 nop
    data16 rex64 nop
    rex64 rex64 nop
    rex64 addr32 nop
";
    check(src, "x86-64", Some("+avx,+apxf"));
    check(
        &format!(
            "{INTEL}{{rex}} add eax, ebx\n{{rex}} nop\n{{rex}} mov rax, rbx\n{{rex}} movzx eax, al\n"
        ),
        "x86-64",
        None,
    );
    for bad in [
        "{rex} add %ah, %bl",
        "{rex} vaddps %xmm1, %xmm2, %xmm3",
        "{rex} movzbl %ah, %eax",
    ] {
        check_rejects(&format!("{bad}\n"), "", "x86-64", Some("+avx,+apxf"));
    }
}

/// The other encoding pseudo prefixes agree with LLVM too (`{vex}`, `{vex2}`, `{vex3}`, `{evex}`,
/// `{disp8}`, `{disp32}`, `{rex2}`).
#[test]
fn encoding_pseudo_prefixes() {
    let src = "
    {vex} vaddps %xmm1, %xmm2, %xmm3
    {vex2} vaddps %xmm1, %xmm2, %xmm3
    {vex3} vaddps %xmm1, %xmm2, %xmm3
    {vex3} vmovaps %xmm1, %xmm2
    {vex} vmovaps %xmm1, %xmm2
    {vex} vpdpbusd %xmm1, %xmm2, %xmm3
    {vex} andn %eax, %ebx, %ecx
    {vex} vcvtneps2bf16 %xmm1, %xmm2
    {vex} vcvtneps2bf16x %xmm1, %xmm2
    {evex} vaddps %xmm1, %xmm2, %xmm3
    {evex} vmovaps %xmm1, %xmm2
    {evex} vpdpbusd %xmm1, %xmm2, %xmm3
    {evex} vextractps $1, %xmm1, %rax
    {disp8} movl %eax, (%rax)
    {disp8} movl %eax, 4(%rax)
    {disp32} movl %eax, (%rax)
    {disp32} movl %eax, 4(%rax)
    {disp32} movl %eax, (%rbp)
    {disp32} movl %eax, (%rsp)
    {disp32} movl %eax, 4(%rax,%rbx,2)
    {disp32} vaddps 4(%rax), %xmm1, %xmm2
    {disp32} vaddps 64(%rax), %zmm1, %zmm2
    {disp32} leaq 4(%rax), %rax
    {rex2} add %eax, %ebx
    {rex2} nop
    {rex2} mov %r8, %r9
    {rex2} movzbl %al, %eax
";
    let features = "+avx512f,+avx512vl,+avx512vnni,+avxvnni,+avxneconvert,+avx512bf16,+bmi,+egpr";
    check(src, "x86-64", Some(features));
    check_rejects(
        &format!("{INTEL}{{vex}} vcvtneps2bf16x xmm1, xmm1\n"),
        "",
        "x86-64",
        Some(features),
    );
}

/// A prefix alone on a line is emitted as its byte.
#[test]
fn prefix_only_lines() {
    check(
        "rep\nrepne\nlock\ndata16\naddr32\nrex64\nxacquire\nxrelease\ncs\nds\nes\nfs\ngs\nss\nrepz\nrepe\nrepnz\nnop\n",
        "x86-64",
        None,
    );
    check(
        &format!("{INTEL}rep\nlock\ndata16\nfs\nnop\n"),
        "x86-64",
        None,
    );
    check_rejects("notrack\n", "", "x86-64", None);
}

const SYSVEX_MATTR: &str = "+sse4.1,+sse4a,+avx2,+ptwrite,+waitpkg,+shstk,+prefetchi,+hreset,+usermsr,+uintr,+kl,+widekl,+tsxldtrk,+sgx,+movrs,+clzero,+mwaitx,+rdpru,+pconfig,+pku,+avxvnniint8,+avxvnniint16,+avxneconvert,+sha512,+sm3,+sm4,+avx10.2-512";

/// System, virtualisation and small-extension instructions plus the new VEX families
/// (AVX-VNNI-INT8/INT16, AVX-NE-CONVERT, SHA512, SM3, SM4): operand-shape grids.
#[test]
fn system_and_new_vex_instructions() {
    let m = Some(SYSVEX_MATTR);
    check_corpus(
        include_str!("x86_gaps/sysvex_att_ok.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus(
        include_str!("x86_gaps/sysvex_intel_ok.txt"),
        true,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/sysvex_att_err.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/sysvex_intel_err.txt"),
        true,
        "x86-64",
        m,
    );
}

const AVX102_MATTR: &str = "+avx10.2-512,+avx512fp16,+movrs,+avxvnniint8,+avxvnniint16,+sm4,+avx2";

/// The AVX10.2 instructions (generated table `tableavx102.rs`): operand-shape grids.  LLVM also
/// accepts a bare `$1` / trailing `1` as an embedded-rounding operand of a few conversions
/// (`vcvtph2ibs $1, %zmm1, %zmm1`); those spellings are not supported and not in the corpora.
#[test]
fn avx10_2_instructions() {
    let m = Some(AVX102_MATTR);
    check_corpus(
        include_str!("x86_gaps/avx102_att_ok.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus(
        include_str!("x86_gaps/avx102_intel_ok.txt"),
        true,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/avx102_att_err.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/avx102_intel_err.txt"),
        true,
        "x86-64",
        m,
    );
}

/// TBM (`blcfill`, `tzmsk`, immediate `bextr`, ...) and LWP (`llwpcb`, `lwpins`, ...), both
/// XOP-encoded (0x8f prefix).
#[test]
fn tbm_and_lwp() {
    let m = Some("+tbm,+lwp,+bmi");
    check_corpus(include_str!("x86_gaps/tbm_att_ok.txt"), false, "x86-64", m);
    check_corpus(include_str!("x86_gaps/tbm_intel_ok.txt"), true, "x86-64", m);
    check_corpus_err(include_str!("x86_gaps/tbm_att_err.txt"), false, "x86-64", m);
    check_corpus_err(
        include_str!("x86_gaps/tbm_intel_err.txt"),
        true,
        "x86-64",
        m,
    );
}

/// AMD XOP (0x8f prefix: `vpcmov`, `vpperm`, `vpcom*`, `vprot*`, `vpsha*`, `vpshl*`, `vphadd*`,
/// `vpmac*`, `vfrcz*`) and FMA4.  `vpermil2ps/pd` (is4 plus a 4-bit immediate) is not supported.
#[test]
fn xop_and_fma4() {
    let m = Some("+xop,+fma4");
    check_corpus(include_str!("x86_gaps/xop_att_ok.txt"), false, "x86-64", m);
    check_corpus(include_str!("x86_gaps/xop_intel_ok.txt"), true, "x86-64", m);
    check_corpus_err(include_str!("x86_gaps/xop_att_err.txt"), false, "x86-64", m);
    check_corpus_err(
        include_str!("x86_gaps/xop_intel_err.txt"),
        true,
        "x86-64",
        m,
    );
}

/// AMX: tile configuration, loads and stores (mandatory SIB byte), the int8/bf16/fp16/complex/fp8
/// dot products and the AMX-AVX512 row moves.  The AT&T corpus also holds addressing-mode edge
/// cases of `tileloadd`.
#[test]
fn amx() {
    let m = Some(
        "+amx-tile,+amx-int8,+amx-bf16,+amx-fp16,+amx-complex,+amx-fp8,+amx-avx512,+avx10.2-512",
    );
    check_corpus(include_str!("x86_gaps/amx_att_ok.txt"), false, "x86-64", m);
    check_corpus(include_str!("x86_gaps/amx_intel_ok.txt"), true, "x86-64", m);
    check_corpus_err(include_str!("x86_gaps/amx_att_err.txt"), false, "x86-64", m);
    check_corpus_err(
        include_str!("x86_gaps/amx_intel_err.txt"),
        true,
        "x86-64",
        m,
    );
}

/// Instructions without an LLVM feature flag (`rdmsrlist`, FRED, TDX/SEAM, `invlpga`) and the
/// AT&T-only `rdssp`/`incssp` spellings.
#[test]
fn ungated_system_instructions() {
    const SRC: &str = "rdmsrlist\nwrmsrlist\neretu\nerets\npbndkb\nseamops\nseamcall\nseamret\ntdcall\ninvlpga\ninvlpgb\n";
    check(SRC, "x86-64", None);
    check(&format!("{INTEL}{SRC}"), "x86-64", None);
    check("invlpga %rax, %ecx\n", "x86-64", None);
    check(&format!("{INTEL}invlpga rax, ecx\n"), "x86-64", None);
    for bad in [
        "invlpga %eax, %ecx",
        "invlpga %ecx, %rax",
        "invlpga %rax",
        "invlpga %rax, %rcx",
    ] {
        check_rejects(bad, "", "x86-64", None);
    }
    check(
        "rdssp %rax\nincssp %rax\nrdsspq %rax\nincsspq %rax\n",
        "x86-64",
        Some("+shstk"),
    );
    for bad in ["rdssp %eax", "incssp %eax", "rdsspd %rax"] {
        check_rejects(bad, "", "x86-64", Some("+shstk"));
    }
    check_rejects(&format!("{INTEL}rdssp rax"), "", "x86-64", Some("+shstk"));
}

/// The XOP-encoded TBM `bextr $imm` has no APX (EVEX) promotion: extended registers are an error.
#[test]
fn tbm_bextr_has_no_apx_form() {
    let m = Some("+egpr,+tbm");
    check("bextr $1, %r9d, %eax\nbextr $1, %eax, %r15d\n", "x86-64", m);
    check_rejects("bextr $1, %r16d, %eax", "", "x86-64", m);
    check_rejects("bextr $1, %eax, %r16d", "", "x86-64", m);
}

/// `--cpu max` enables every new extension; without it they are rejected.
#[test]
fn new_extensions_are_gated() {
    let src = "tdpbssd %tmm1, %tmm2, %tmm3\nvpdpbssd %xmm1, %xmm2, %xmm3\nblcfill %ecx, %eax\n\
               vpcmov %xmm1, %xmm2, %xmm3, %xmm4\nvfmaddps %xmm1, %xmm2, %xmm3, %xmm4\n\
               vaddbf16 %zmm1, %zmm2, %zmm3\nvsm3msg1 %xmm1, %xmm2, %xmm3\nrdssp %rax\n";
    let expected = llc(
        src,
        "x86-64",
        Some("+amx-tile,+amx-int8,+avxvnniint8,+tbm,+xop,+fma4,+avx10.2-512,+sm3,+shstk"),
    )
    .unwrap();
    assert_eq!(mine(src, "max", None).unwrap(), expected);
    for line in src.lines() {
        assert!(
            mine(line, "x86-64", None).is_err(),
            "{line} needs its feature"
        );
    }
}

const PREFIX_MATTR: &str = "+egpr,+avx,+nf,+avx512f,+avx512vl";

/// Prefix handling: `data16`/`addr32`/`rex64`/segment/`xacquire`/`xrelease` are instructions of
/// their own (written order), `lock`/`rep`/`repne`/`notrack` are flags emitted in LLVM's fixed
/// order, the `{rex}`/`{rex2}`/`{disp8}` ... pseudo prefixes attach to the next standalone
/// prefix or, failing that, to the instruction; the padlock `rep` form and `fwait` come first.
/// Sampled from a sweep of every ordering of up to three prefixes over 24 instructions.
#[test]
fn prefix_orderings() {
    let m = Some(PREFIX_MATTR);
    check_corpus(
        include_str!("x86_gaps/prefix_att_ok.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus(
        include_str!("x86_gaps/prefix_intel_ok.txt"),
        true,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/prefix_att_err.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/prefix_intel_err.txt"),
        true,
        "x86-64",
        m,
    );
}

#[test]
fn prefix_reviewer_cases() {
    let m = Some(PREFIX_MATTR);
    for src in [
        "rep xsha1",
        "repne montmul",
        "lock xsha1",
        "notrack montmul",
        "rep fclex",
        "rex64 {rex} movl %eax, %ecx",
        "data16 {rex} movl %eax, %ecx",
        "addr32 {rex} rep movl 1(%rax), %ecx",
        "{rex} data16 movb %al, %sil",
        "{rex} data16 {rex2} movl 1(%rax), %ecx",
        "{disp32} data16 addl $1, 1(%rax)",
    ] {
        check(&format!("{src}\n"), "x86-64", m);
    }
}

/// The 64-bit forms with an imm32 take a sign-extended 32-bit value (`0xffffffff` is invalid).
#[test]
fn imm32_sign_extended_range() {
    let m = Some("+usermsr,+tbm");
    for ok in [
        "rdmsr $-1, %rax",
        "rdmsr $0x7fffffff, %rax",
        "urdmsr $-0x80000000, %rax",
        "uwrmsr %rax, $0x7fffffff",
        "wrmsrns %rax, $-1",
        "bextr $0x7fffffff, %rax, %rax",
        "bextr $0xffffffff, %eax, %eax",
    ] {
        check(&format!("{ok}\n"), "x86-64", m);
    }
    for bad in [
        "rdmsr $0xffffffff, %rax",
        "rdmsr $0x80000000, %rax",
        "urdmsr $0xffffffff, %rax",
        "uwrmsr %rax, $0xffffffff",
        "wrmsrns %rax, $0x100000000",
        "bextr $0xffffffff, %rax, %rax",
    ] {
        check_rejects(&format!("{bad}\n"), "", "x86-64", m);
    }
    for ok in [
        "rdmsr rax, 0x7fffffff",
        "uwrmsr -1, rax",
        "bextr rax, rax, 0x7fffffff",
    ] {
        check(&format!("{INTEL}{ok}\n"), "x86-64", m);
    }
    for bad in [
        "rdmsr rax, 0xffffffff",
        "wrmsrns 0xffffffff, rax",
        "bextr rax, rax, 0xffffffff",
    ] {
        check_rejects(&format!("{INTEL}{bad}\n"), "", "x86-64", m);
    }
}

/// AT&T size suffixes are not accepted on instructions without a suffixed spelling in LLVM.
#[test]
fn no_size_suffix_on_fixed_size_instructions() {
    let m = Some("+egpr,+usermsr,+lwp,+waitpkg,+uintr,+kl,+shstk,+clzero,+movdir64b,+enqcmd");
    for bad in [
        "tpausel %eax",
        "vmrunq %rax",
        "vmloadq %rax",
        "rdmsrq $1, %rax",
        "clzeroq %rax",
        "encodekey128l %eax, %ecx",
        "incsspdl %eax",
        "invlpgaq %rax, %ecx",
        "llwpcbl %eax",
        "llwpcbq %rax",
        "lwpinsl $1, %ecx, %eax",
        "lwpvalq $1, %ecx, %rax",
        "psmashq %rax",
        "rdsspdl %eax",
        "senduipiq %rax",
        "skinitl %eax",
        "slwpcbq %rax",
        "umonitorq %rax",
        "umwaitl %eax",
        "urdmsrq %rax, %rcx",
        "uwrmsrq %rax, %rcx",
        "wrmsrnsq %rax, $1",
        "enqcmdq (%rax), %rax",
        "inveptq (%rax), %rax",
        "movdir64bq (%rax), %rax",
        "cwtdw",
        "pushpq %rax",
        "push2l %rax, %rcx",
    ] {
        check_rejects(&format!("{bad}\n"), "", "x86-64", m);
    }
}

/// The suffixed register spellings of the narrowing conversions take no write mask in LLVM
/// (only the memory forms and the unsuffixed spellings do).
#[test]
fn suffixed_conversion_masks() {
    let m = Some("+avx10.2-512,+avx512bf16,+avx512vl,+avxneconvert");
    check_corpus(include_str!("x86_gaps/mask_att_ok.txt"), false, "x86-64", m);
    check_corpus_err(
        include_str!("x86_gaps/mask_att_err.txt"),
        false,
        "x86-64",
        m,
    );
}

/// `{vex}`, `{vex2}` and `{vex3}` do not apply to the XOP-encoded instructions (FMA4 is VEX).
#[test]
fn vex_pseudo_on_xop() {
    let m = Some("+tbm,+lwp,+xop,+fma4");
    for p in ["{vex}", "{vex2}", "{vex3}"] {
        for bad in [
            "blcfill %ecx, %eax",
            "bextr $1, %ecx, %eax",
            "llwpcb %eax",
            "lwpins $1, %ecx, %eax",
            "vpcmov %xmm1,%xmm2,%xmm3,%xmm4",
            "vprotb $3,%xmm1,%xmm2",
            "vphaddbw %xmm1,%xmm2",
        ] {
            check_rejects(&format!("{p} {bad}\n"), "", "x86-64", m);
        }
        check(
            &format!("{p} vfmaddps %xmm1,%xmm2,%xmm3,%xmm4\n"),
            "x86-64",
            m,
        );
    }
}

/// AVX10.2 allows `{sae}` on the 256-bit forms of a few truncating conversions (EVEX.U clear).
#[test]
fn avx10_2_256_bit_sae() {
    let m = Some("+avx10.2-512,+avx512vl");
    check_corpus(
        include_str!("x86_gaps/sae256_att_ok.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/sae256_att_err.txt"),
        false,
        "x86-64",
        m,
    );
}

/// Non-ASCII text in an expression is an error (it used to panic); `mov.intel` is not an
/// instruction; the APX promotion of BMI instructions takes no mask or rounding control.
#[test]
fn rejects_non_ascii_and_internal_names_and_bmi_decorations() {
    for bad in [
        "addl $'é', %eax\n",
        "movl $1é, %eax\n",
        "movl $'ab', %eax\n",
        "mov.intel %ds, %ax\n",
    ] {
        check_rejects(bad, "", "x86-64", None);
    }
    for bad in ["mov eax, é\n", "mov eax, 1 shl é\n", "mov.intel ds, ax\n"] {
        check_rejects(&format!("{INTEL}{bad}"), "", "x86-64", None);
    }
    check("movl $'a', %eax\n", "x86-64", None);
    let m = Some("+egpr,+bmi,+bmi2,+nf");
    for bad in [
        "bextr %eax, %r16d, %ecx {%k1}",
        "bextr %eax, %ebx, %ecx {%k1}",
        "bextr {rn-sae}, %eax, %ebx, %ecx",
        "andn %eax, %ebx, %ecx {%k1}",
        "{nf} andn %eax, %ebx, %ecx {%k1}",
    ] {
        check_rejects(&format!("{bad}\n"), "", "x86-64", m);
    }
    check(
        "bextr %eax, %r16d, %ecx\nandn %eax, %r16d, %ecx\n",
        "x86-64",
        m,
    );
}

/// Lines that hold nothing but prefixes assemble to the prefix bytes in written order; a
/// pseudo prefix is consumed by the next prefix.  (Combinations with `lock`/`rep` among
/// several prefixes are rejected here although LLVM accepts some of them.)
#[test]
fn prefix_only_lines_in_order() {
    let m = Some("+egpr,+nf");
    check_corpus(
        include_str!("x86_gaps/prefixonly_att_ok.txt"),
        false,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/prefixonly_att_err.txt"),
        false,
        "x86-64",
        m,
    );
}

/// Intel syntax takes no mask on the suffixed memory spellings (AT&T does).
#[test]
fn suffixed_conversion_masks_intel() {
    let m = Some("+avx10.2-512,+avx512vl");
    check_corpus(
        include_str!("x86_gaps/mask_intel_ok.txt"),
        true,
        "x86-64",
        m,
    );
    check_corpus_err(
        include_str!("x86_gaps/mask_intel_err.txt"),
        true,
        "x86-64",
        m,
    );
}

/// Character escapes `\b` and `\f`; `\n`, `\t`, `\r`, `\\` and unknown escapes as in LLVM.
#[test]
fn character_literal_escapes() {
    check(
        "movl $'\\b', %eax\nmovl $'\\f', %eax\nmovl $'\\n', %eax\nmovl $'\\t', %eax\nmovl $'\\r', %eax\nmovl $'\\\\', %eax\nmovl $'\\a', %eax\n",
        "x86-64",
        None,
    );
    // Known difference (a bug in LLVM): `'\0'` is 0 here, LLVM gives 0x30 ('0').
    assert_eq!(
        mine("movl $'\\0', %eax\n", "x86-64", None).unwrap(),
        [0xb8, 0, 0, 0, 0]
    );
    assert_eq!(
        llc("movl $'\\0', %eax\n", "x86-64", None).unwrap(),
        [0xb8, 0x30, 0, 0, 0]
    );
}

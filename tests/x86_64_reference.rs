//! Differential tests for the x86-64 backend against LLVM's integrated
//! assembler (through `llc`); see `common` for how the reference is produced.

mod common;

use any_assembler::{AsmConfig, Target, X86Target, assemble};
use common::{LlcTarget, llc_bytes};

/// A target for `llc` with the given `-mattr` features on top of the baseline CPU.
fn llc_target(mattr: Option<&'static str>) -> LlcTarget {
    LlcTarget {
        triple: "x86_64-unknown-none-elf",
        cpu: Some("x86-64"),
        mattr,
        emulation: "elf_x86_64",
    }
}

fn target(extensions: Option<&str>) -> X86Target {
    X86Target::from_cli("x86_64", None, Some("x86-64"), extensions).unwrap()
}

fn mine(source: &str, extensions: Option<&str>, base: u64) -> Result<Vec<u8>, String> {
    let config = AsmConfig::new(Target::X86_64(target(extensions))).with_base_address(base);
    assemble(source, &config)
        .map(|o| o.text_bytes().to_vec())
        .map_err(|e| e.to_string())
}

/// Compare against LLVM; `features` is the `-mattr` string (`+avx2,+fma`).
fn check_with(source: &str, features: Option<&'static str>, base: u64) {
    let expected = llc_bytes(source, &llc_target(features), base, &[]);
    let actual = mine(source, features, base).unwrap_or_else(|e| panic!("{e}\n{source}"));
    assert_eq!(
        actual, expected,
        "mismatch for:\n{source}\nexpected: {expected:02x?}\nactual:   {actual:02x?}"
    );
}

fn check(source: &str) {
    check_with(source, None, 0);
}

/// Check AT&T source, and the same instructions in Intel syntax.
fn check_both(att: &str, intel: &str, features: Option<&'static str>) {
    check_with(att, features, 0);
    let intel_src = format!(".intel_syntax noprefix\n{intel}");
    check_with(&intel_src, features, 0);
}

/// Whether `llc` rejects the source (its tool run fails).
fn llc_rejects(source: &str, features: Option<&'static str>) -> bool {
    std::panic::catch_unwind(|| llc_bytes(source, &llc_target(features), 0, &[])).is_err()
}

/// Our assembler errors with a message containing `needle`; so does LLVM.
fn check_error_with(source: &str, needle: &str, features: Option<&'static str>) {
    match mine(source, features, 0) {
        Ok(bytes) => panic!("expected an error containing {needle:?}, got {bytes:02x?}"),
        Err(e) => assert!(
            e.contains(needle),
            "expected {needle:?} in error, got: {e}\nfor: {source}"
        ),
    }
    assert!(llc_rejects(source, features), "llc accepts: {source}");
}

fn check_error(source: &str, needle: &str) {
    check_error_with(source, needle, None);
}

/// Our assembler errors although LLVM accepts the source (an unsupported
/// feature, not a mismatch).
fn check_unsupported(source: &str, needle: &str, features: Option<&'static str>) {
    match mine(source, features, 0) {
        Ok(bytes) => panic!("expected an error containing {needle:?}, got {bytes:02x?}"),
        Err(e) => assert!(
            e.contains(needle),
            "expected {needle:?} in error, got: {e}\nfor: {source}"
        ),
    }
}

/// Compare the bytes of `.data` content against LLVM's (assembled into the
/// reference section, where data directives produce the same bytes).
fn check_data(data_source: &str) {
    let expected = llc_bytes(data_source, &llc_target(None), 0, &[]);
    let config = AsmConfig::new(Target::X86_64(target(None)));
    let out = assemble(&format!(".data\n{data_source}\n"), &config)
        .unwrap_or_else(|e| panic!("{e}\n{data_source}"));
    let data = out
        .sections
        .iter()
        .find(|s| s.name == ".data")
        .expect(".data section");
    assert_eq!(data.data, expected, "data mismatch for:\n{data_source}");
}

#[test]
fn branches_and_relaxation() {
    check(
        r#"
start:
    jmp end
    nop
    je start
    jne end
    call start
    call end
    jmp *%rax
    loop start
    jrcxz end
    jecxz end
end:
    ret
"#,
    );
    // A forward jump of exactly 127 bytes stays short, 128 bytes relaxes.
    for pad in [126, 127, 128, 129] {
        check(&format!(
            "jmp 1f\n.space {pad}, 0x90\n1:\nje 2f\n.space {pad}, 0x90\n2: nop"
        ));
    }
    // Backward jumps.
    for pad in [125, 126, 127, 128, 129] {
        check(&format!("1:\n.space {pad}, 0x90\njmp 1b\nje 1b"));
    }
    // Relaxation of one jump pushes another over the edge.
    check("jmp a\njmp b\n.space 124, 0x90\na: .space 1, 0x90\nb: nop");
}

#[test]
fn alignment_padding() {
    for n in 1..=40 {
        check(&format!(".space {n}, 0x90\n.p2align 4\nret"));
        check(&format!(".space {n}, 0x90\n.align 16\nret"));
    }
    check(".byte 1\n.p2align 5, 0xcc\nret\n.balign 8, 0\nnop\n.p2align 3, , 2\nnop");
    check("nop\n.p2align 6\nnop\n.p2align 7");
}

#[test]
fn rip_relative_and_absolute() {
    check(
        r#"
    movl foo(%rip), %eax
    leaq foo(%rip), %rax
    movq %rax, bar(%rip)
    addl $5, foo(%rip)
    cmpb $1, bar+1(%rip)
    movl 16(%rip), %eax
    movl foo, %eax
    movl $foo, %eax
    movq $foo, %rax
    movabsq $foo, %rax
foo: .long 1
bar: .quad 2
"#,
    );
}

#[test]
fn rip_relative_intel() {
    check_with(
        r#".intel_syntax noprefix
    mov eax, dword ptr [rip + foo]
    lea rax, [rip + foo]
    mov qword ptr [rip + bar], rax
    add dword ptr [rip + foo], 5
    mov eax, [foo]
    mov eax, offset foo
    mov rax, qword ptr [rip + 16]
foo: .long 1
bar: .quad 2
"#,
        None,
        0,
    );
}

#[test]
fn data_directives() {
    check(
        r#"
.byte 1, 2, -1, 255
.word 0x1234, -2
.short 5
.long 0x12345678, -1
.int 7
.quad 0x123456789abcdef0, -1
.ascii "hi\n\t\"\\"
.asciz "x"
.string "yz"
.space 3
.space 2, 0xab
.fill 3, 2, 0x1234
.zero 4
.octa 0x0123456789abcdef0123456789abcdef
.uleb128 624485
.sleb128 -123456
.long end - start
start: .byte 1
end:
"#,
    );
}

#[test]
fn equ_and_expressions() {
    check(
        r#"
.equ FOO, 5
.set BAR, FOO * 2 + 1
    addl $FOO, %eax
    addl $BAR, %ebx
    addl $(1 << 10), %ecx
    movl $-(3 + 4), %edx
    leal BAR(%rax), %ecx
l1:
    nop
l2:
    addl $(l2 - l1), %eax
    addl $(l3 - l2), %eax
l3:
    .long l3 - l1
"#,
    );
}

#[test]
fn base_address() {
    check_with(
        "movl foo(%rip), %eax\njmp foo\nmovl $foo, %eax\ncall foo\n.p2align 4\nfoo: nop",
        None,
        0x1000,
    );
}

#[test]
fn rejects_non_64bit_and_garbage() {
    check_unsupported(".code32\nnop", "64-bit", None);
    check_unsupported(".code16\nnop", "64-bit", None);
    check_error("foo %eax", "mnemonic");
    check_error("addl $1", "invalid");
    check_error("movl (%rax), (%rbx)", "invalid");
    check_unsupported("jmp nowhere", "undefined", None);
}

// ---------------------------------------------------------------------------
// Instruction sweeps in both syntaxes
// ---------------------------------------------------------------------------

/// All extensions the sweeps use, as an `llc -mattr` string.
const ALL_FEATURES: &str = "+sse4.2,+avx2,+fma,+f16c,+bmi,+bmi2,+aes,+pclmul,+sha,+popcnt,+lzcnt,\
+movbe,+adx,+rdrnd,+rdseed,+cx16,+rtm,+xsave,+clflushopt,+clwb,+fsgsbase,+prfchw,+mwait,\
+cldemote,+invpcid,+rdpid,+smap,+shstk,+serialize,+wbnoinvd,+xsaveopt,+xsavec,+xsaves";

/// One operand rendered in both syntaxes.
#[derive(Clone)]
struct Operand {
    att: String,
    intel: String,
}

fn reg(name: &str) -> Operand {
    Operand {
        att: format!("%{name}"),
        intel: name.to_string(),
    }
}

fn imm(value: i64) -> Operand {
    Operand {
        att: format!("${value}"),
        intel: value.to_string(),
    }
}

/// Memory forms: (AT&T, Intel body).
const MEMORIES: &[(&str, &str)] = &[
    ("(%rax)", "rax"),
    ("8(%rbx)", "rbx+8"),
    ("(%rsp)", "rsp"),
    ("(%r13)", "r13"),
    ("(%rax,%rcx,4)", "rax+rcx*4"),
    ("-4(%rbp,%r15,1)", "rbp+r15-4"),
    ("0x1000(%r12)", "r12+0x1000"),
    ("0x100(,%rcx,8)", "rcx*8+0x100"),
    ("0x1234", "0x1234"),
    ("%fs:(%rax)", "fs:[rax]"),
    ("(%eax)", "eax"),
];

fn mem(i: usize, bits: u32) -> Operand {
    let (att, body) = MEMORIES[i % MEMORIES.len()];
    let size = match bits {
        0 => "",
        8 => "byte ptr ",
        16 => "word ptr ",
        32 => "dword ptr ",
        64 => "qword ptr ",
        80 => "tbyte ptr ",
        128 => "xmmword ptr ",
        256 => "ymmword ptr ",
        _ => unreachable!(),
    };
    let intel = match body.strip_prefix("fs:") {
        Some(rest) => format!("{size}fs:{rest}"),
        None if body == "0x1234" => format!("{size}[0x1234]"),
        None => format!("{size}[{body}]"),
    };
    Operand {
        att: att.to_string(),
        intel,
    }
}

const GPR: [[&str; 8]; 4] = [
    ["al", "cl", "r9b", "sil", "r15b", "bl", "r12b", "r13b"],
    ["ax", "cx", "r9w", "si", "r15w", "bx", "r12w", "r13w"],
    ["eax", "ecx", "r9d", "esi", "r15d", "ebx", "r12d", "r13d"],
    ["rax", "rcx", "r9", "rsi", "r15", "rbx", "r12", "r13"],
];

fn gpr(bits: u32, i: usize) -> Operand {
    let table = &GPR[match bits {
        8 => 0,
        16 => 1,
        32 => 2,
        _ => 3,
    }];
    reg(table[i % 8])
}

struct Sweep {
    att: String,
    intel: String,
}

impl Sweep {
    fn new() -> Self {
        Sweep {
            att: String::new(),
            intel: String::from(".intel_syntax noprefix\n"),
        }
    }

    /// Add an instruction; `ops` are in Intel order, `att_mn` is the AT&T mnemonic.
    fn add(&mut self, att_mn: &str, intel_mn: &str, ops: &[Operand]) {
        let att_ops: Vec<&str> = ops.iter().rev().map(|o| o.att.as_str()).collect();
        let intel_ops: Vec<&str> = ops.iter().map(|o| o.intel.as_str()).collect();
        self.att
            .push_str(&format!("{att_mn} {}\n", att_ops.join(", ")));
        self.intel
            .push_str(&format!("{intel_mn} {}\n", intel_ops.join(", ")));
    }

    fn check(&self, features: Option<&'static str>) {
        check_with(&self.att, features, 0);
        check_with(&self.intel, features, 0);
    }
}

const SUFFIX: [&str; 4] = ["b", "w", "l", "q"];
const BITS: [u32; 4] = [8, 16, 32, 64];

#[test]
fn sweep_integer_alu() {
    let mut s = Sweep::new();
    let immediates = [
        0i64,
        1,
        -1,
        127,
        128,
        -128,
        -129,
        255,
        256,
        0x7fff,
        0x8000,
        0xffff,
        0x7fffffff,
        0x80000000,
        0xffffffff,
        -0x80000000,
    ];
    for mn in [
        "add", "or", "adc", "sbb", "and", "sub", "xor", "cmp", "test", "mov",
    ] {
        for (k, bits) in BITS.into_iter().enumerate() {
            let at = format!("{mn}{}", SUFFIX[k]);
            for i in 0..8 {
                s.add(&at, mn, &[gpr(bits, i), gpr(bits, i + 2)]);
                s.add(&at, mn, &[mem(i, bits), gpr(bits, i + 1)]);
                s.add(&at, mn, &[gpr(bits, i + 3), mem(i + 2, bits)]);
            }
            for (j, v) in immediates.iter().enumerate() {
                if bits == 64 && !(-0x8000_0000..=0x7fff_ffff).contains(v) {
                    continue;
                }
                s.add(&at, mn, &[gpr(bits, j), imm(*v)]);
                s.add(&at, mn, &[mem(j, bits), imm(*v)]);
            }
        }
    }
    s.check(None);
}

#[test]
fn sweep_integer_unary_shifts_and_moves() {
    let mut s = Sweep::new();
    for mn in ["inc", "dec", "not", "neg", "mul", "imul", "div", "idiv"] {
        for (k, bits) in BITS.into_iter().enumerate() {
            let at = format!("{mn}{}", SUFFIX[k]);
            for i in 0..8 {
                s.add(&at, mn, &[gpr(bits, i)]);
                s.add(&at, mn, &[mem(i, bits)]);
            }
        }
    }
    for mn in ["rol", "ror", "rcl", "rcr", "shl", "shr", "sar"] {
        for (k, bits) in BITS.into_iter().enumerate() {
            let at = format!("{mn}{}", SUFFIX[k]);
            for i in 0..3 {
                for count in [1i64, 3, 31] {
                    s.add(&at, mn, &[gpr(bits, i), imm(count)]);
                    s.add(&at, mn, &[mem(i, bits), imm(count)]);
                }
                s.add(&at, mn, &[gpr(bits, i), reg("cl")]);
                s.add(&at, mn, &[mem(i, bits), reg("cl")]);
            }
        }
    }
    for mn in ["shld", "shrd"] {
        for bits in [16u32, 32, 64] {
            for i in 0..3 {
                s.add(mn, mn, &[gpr(bits, i), gpr(bits, i + 1), imm(5)]);
                s.add(mn, mn, &[mem(i, 0), gpr(bits, i + 1), reg("cl")]);
            }
        }
    }
    for (name, dst, src) in [
        ("movzbl", 32u32, 8u32),
        ("movzbw", 16, 8),
        ("movzbq", 64, 8),
        ("movzwl", 32, 16),
        ("movzwq", 64, 16),
        ("movsbl", 32, 8),
        ("movsbw", 16, 8),
        ("movsbq", 64, 8),
        ("movswl", 32, 16),
        ("movswq", 64, 16),
        ("movslq", 64, 32),
    ] {
        let intel = match (&name[..4], name) {
            (_, "movslq") => "movsxd",
            ("movz", _) => "movzx",
            _ => "movsx",
        };
        for i in 0..8 {
            s.add(name, intel, &[gpr(dst, i), gpr(src, i + 1)]);
            s.add(name, intel, &[gpr(dst, i), mem(i, src)]);
        }
    }
    for bits in [16u32, 32, 64] {
        for i in 0..8 {
            for mn in ["bsf", "bsr", "imul", "lea", "popcnt", "lzcnt", "tzcnt"] {
                if mn != "lea" {
                    s.add(mn, mn, &[gpr(bits, i), gpr(bits, i + 2)]);
                }
                let m = if mn == "lea" { mem(i, 0) } else { mem(i, bits) };
                s.add(mn, mn, &[gpr(bits, i + 1), m]);
            }
            for mn in ["bt", "bts", "btr", "btc"] {
                s.add(mn, mn, &[gpr(bits, i), gpr(bits, i + 1)]);
                s.add(mn, mn, &[gpr(bits, i), imm(5)]);
            }
            for v in [0i64, 5, 127, 128, 1000, 0x12345] {
                s.add("imul", "imul", &[gpr(bits, i), gpr(bits, i + 1), imm(v)]);
                s.add("imul", "imul", &[gpr(bits, i), imm(v)]);
            }
            s.add("xchg", "xchg", &[gpr(bits, i), gpr(bits, i + 1)]);
            s.add("xchg", "xchg", &[mem(i, bits), gpr(bits, i + 2)]);
            s.add("cmpxchg", "cmpxchg", &[mem(i, bits), gpr(bits, i + 1)]);
            s.add("xadd", "xadd", &[gpr(bits, i), gpr(bits, i + 1)]);
        }
    }
    for cc in [
        "o", "no", "b", "ae", "e", "ne", "be", "a", "s", "ns", "p", "np", "l", "ge", "le", "g",
        "z", "nz", "c", "nc", "pe", "po",
    ] {
        s.add(&format!("set{cc}"), &format!("set{cc}"), &[reg("al")]);
        s.add(&format!("set{cc}"), &format!("set{cc}"), &[reg("r9b")]);
        for bits in [16u32, 32, 64] {
            s.add(
                &format!("cmov{cc}"),
                &format!("cmov{cc}"),
                &[gpr(bits, 0), gpr(bits, 3)],
            );
            s.add(
                &format!("cmov{cc}"),
                &format!("cmov{cc}"),
                &[gpr(bits, 2), mem(4, bits)],
            );
        }
    }
    for bits in [8u32, 16, 32, 64] {
        let k = BITS.iter().position(|b| *b == bits).unwrap_or(0);
        let at = format!("mov{}", SUFFIX[k]);
        for v in [0i64, 1, -1, 0x7f, 0x80, 0x1234, 0x12345678, -0x1000] {
            for i in 0..3 {
                s.add(&at, "mov", &[gpr(bits, i), imm(v)]);
                s.add(&at, "mov", &[mem(i, bits), imm(v)]);
            }
        }
    }
    s.check(Some(ALL_FEATURES));
}

#[test]
fn sweep_stack_and_control_flow() {
    let mut s = Sweep::new();
    for i in 0..8 {
        s.add("pushq", "push", &[gpr(64, i)]);
        s.add("popq", "pop", &[gpr(64, i)]);
        s.add("pushw", "push", &[gpr(16, i)]);
        s.add("popw", "pop", &[gpr(16, i)]);
        s.add("pushq", "push", &[mem(i, 64)]);
        s.add("popq", "pop", &[mem(i, 64)]);
    }
    for v in [0i64, 1, -1, 127, 128, -129, 0x1234, 0x7fffffff] {
        s.add("pushq", "push", &[imm(v)]);
    }
    let mut att_only = String::new();
    for i in 0..8 {
        att_only.push_str(&format!("call *%{}\njmp *%{}\n", GPR[3][i], GPR[3][i]));
        att_only.push_str(&format!(
            "call *{}\njmp *{}\n",
            MEMORIES[i].0, MEMORIES[i].0
        ));
    }
    s.att.push_str(&att_only);
    for i in 0..8 {
        s.intel
            .push_str(&format!("call {}\njmp {}\n", GPR[3][i], GPR[3][i]));
        s.intel.push_str(&format!(
            "call qword ptr [{}]\njmp qword ptr [{}]\n",
            MEMORIES[i].1, MEMORIES[i].1
        ));
    }
    s.check(None);
}

#[test]
fn zero_operand_and_system_instructions() {
    let names = [
        "nop", "ret", "leave", "cpuid", "syscall", "rdtsc", "hlt", "cld", "std", "clc", "stc",
        "cmc", "cli", "sti", "lahf", "sahf", "pause", "ud2", "int3", "lfence", "mfence", "sfence",
        "rdtscp", "swapgs", "sysret", "sysenter", "emms", "pushfq", "popfq", "iretq", "xgetbv",
        "xend", "xtest", "endbr64", "endbr32", "rdmsr", "wrmsr", "wbinvd", "invd", "clts", "fchs",
        "fabs", "fld1", "fldz", "fsqrt", "fsin", "fcos", "fnop", "fninit", "fucompp", "fprem",
        "fscale", "frndint",
    ];
    let att = names.join("\n");
    check_both(&att, &att, Some(ALL_FEATURES));
    check_both(
        "cltq\ncqto\ncltd\ncwtl\ncwtd\ncbtw\nlret\nretq\nint $0x80\nint $3\nret $8\nbswapl %eax\nbswapq %r9\nmovabsq $0x123456789abcdef0, %rax\nxlatb\nrep stosb\nrep movsq\nrepne scasb\nrepe cmpsw\nlock incl (%rax)\nlock cmpxchgq %rcx, (%rdx)\nxchg %rax, %rax\nxchg %eax, %eax\nxchg %ax, %bx\nxchg %r8, %rax\ncmpxchg16b (%rax)\ncmpxchg8b 8(%rbx)\nlock xaddl %eax, (%rbx)\nnopw 0(%rax,%rax,1)\nnopl 8(%rax)\nnop %eax\n",
        "cdqe\ncqo\ncdq\ncwde\ncwd\ncbw\nint 0x80\nint 3\nret 8\nbswap eax\nbswap r9\nmovabs rax, 0x123456789abcdef0\nrep stosb\nrep movsq\nrepne scasb\nrepe cmpsw\nlock inc dword ptr [rax]\nlock cmpxchg qword ptr [rdx], rcx\nxchg rax, rax\nxchg eax, eax\nxchg bx, ax\nxchg rax, r8\ncmpxchg16b xmmword ptr [rax]\ncmpxchg8b qword ptr [rbx+8]\nlock xadd dword ptr [rbx], eax\nnop word ptr [rax+rax]\nnop dword ptr [rax+8]\nnop eax\n",
        Some("+cx16"),
    );
}

#[test]
fn prefixes_and_addressing() {
    check_both(
        "movq %fs:0x28, %rax\nmov %gs:0x10(%rax,%rbx,2), %ecx\nmov %cs:(%rax), %eax\nmov %ds:(%rax), %eax\nmov %es:(%rax), %eax\nmov (%eax), %ecx\nmov 4(%eax,%ebx,2), %ecx\nmov 0x10, %eax\nmov %eax, 0x10\nmov (,%rax,4), %eax\nmov 8(,%rax,2), %eax\nlea (%rax,%rax,2), %rax\nlea (%rax,%riz), %rax\nmov (%rsp,%rax), %eax\nmov (%rbp), %eax\nmov (%r13), %eax\nmov (%r12), %eax\nmov 127(%rax), %eax\nmov 128(%rax), %eax\nmov -128(%rax), %eax\nmov -129(%rax), %eax\nlock addl $1, %fs:(%ebx)\nlock addw %ax, (%rax)\nrep stosq\nrep stosw\nnotrack jmp *%rax\nxacquire lock addl $1, (%rax)\nxrelease lock addl $1, (%rax)\ndata16 nop\naddr32 nop\n{vex3} vaddps %xmm0, %xmm1, %xmm2\n{vex} vmovaps %xmm0, %xmm1\n{disp8} mov (%rax), %eax\n{disp32} mov 8(%rax), %eax\n{disp8} mov (%rbp), %eax\n",
        "mov rax, qword ptr fs:[0x28]\nmov rax, fs:[0x28]\nmov ecx, gs:[rax+rbx*2+0x10]\nmov eax, cs:[rax]\nmov eax, [eax]\nmov ecx, [eax+ebx*2+4]\nmov eax, [0x10]\nmov [0x10], eax\nmov eax, [rax*4]\nmov eax, [rax*2+8]\nlea rax, [rax+rax*2]\nmov eax, [rsp+rax]\nmov eax, [4*rax+rbx]\nmov eax, [rax+4*rbx-8]\nmov eax, [rbp]\nmov eax, [r13]\nmov eax, [r12]\nmov eax, [rax+127]\nmov eax, [rax+128]\nmov eax, [rax-128]\nmov eax, [rax-129]\n",
        Some(ALL_FEATURES),
    );
}

#[test]
fn intel_syntax_expressions() {
    check(
        r#".intel_syntax noprefix
    mov eax, 0x10 + 4
    mov eax, (1 shl 4) or 3
    mov eax, 7 and 3
    mov eax, 5 xor 1
    mov eax, 0x100 shr 4
    mov eax, 17 mod 5
    mov eax, 2 * 3 + 4
    mov al, 'a'
    mov rax, 0x123456789abcdef0
    mov byte ptr [rax], 1
    mov word ptr [rax], 1
    mov qword ptr [rax], -1
    movzx eax, byte ptr [rbx]
    movsx rax, word ptr [rbx]
    movsxd rax, dword ptr [rbx]
    movsxd rax, ebx
    cmp byte ptr [rax], 5
    lea rax, [rbx+rcx*4+8]
    lea rax, [rip + here]
here:
    call here
    jmp here
    mov eax, offset here
    mov eax, here
    .att_syntax
    movl $5, %eax
    "#,
    );
}

#[test]
fn local_labels_and_misc_directives() {
    check(
        r#"
1:  nop
    jmp 1b
    jmp 2f
    .skip 3, 0x90
2:  jne 1b
    call 3f
3:  .fill 2, 3, 0x010203
    .org 40, 0xcc
    .rept 3
    nop
    .endr
    .p2align 3, 0x90
    .byte 1
    .balign 4
    .word 3
    .p2align 4, 0, 3
    ret
"#,
    );
}

#[test]
fn pseudo_branch_ranges() {
    // jecxz/jrcxz/loop only have a short form.
    check("1: nop\njrcxz 1b\njecxz 1b\nloop 1b\nloope 1b\nloopne 1b\nxbegin 1b\nxbegin 2f\n2: nop");
    check_error(".skip 200\n1: jrcxz 2f\n.skip 200\n2: nop", "out of range");
    check_error("loop 1f\n.skip 200\n1: nop", "out of range");
}

#[test]
fn sweep_x87_and_mmx() {
    let mut att = String::new();
    let mut intel = String::from(".intel_syntax noprefix\n");
    for (a, i) in [
        ("flds (%rax)", "fld dword ptr [rax]"),
        ("fldl 8(%rbx)", "fld qword ptr [rbx+8]"),
        ("fldt (%rax)", "fld tbyte ptr [rax]"),
        ("fstps (%rax)", "fstp dword ptr [rax]"),
        ("fstpl (%rax)", "fstp qword ptr [rax]"),
        ("fstpt (%rax)", "fstp tbyte ptr [rax]"),
        ("filds (%rax)", "fild word ptr [rax]"),
        ("fildl (%rax)", "fild dword ptr [rax]"),
        ("fildll (%rax)", "fild qword ptr [rax]"),
        ("fistpll (%rax)", "fistp qword ptr [rax]"),
        ("fisttpl (%rax)", "fisttp dword ptr [rax]"),
        ("fadds (%rax)", "fadd dword ptr [rax]"),
        ("faddl (%rax)", "fadd qword ptr [rax]"),
        ("fsubrl (%rax)", "fsubr qword ptr [rax]"),
        ("fdivs (%rax)", "fdiv dword ptr [rax]"),
        ("fimull (%rax)", "fimul dword ptr [rax]"),
        ("fiadds (%rax)", "fiadd word ptr [rax]"),
        ("fadd %st(1), %st", "fadd st, st(1)"),
        ("fadd %st, %st(2)", "fadd st(2), st"),
        ("faddp %st, %st(2)", "faddp st(2), st"),
        ("fmul %st(3), %st", "fmul st, st(3)"),
        ("fmulp", "fmulp"),
        ("fsub %st(1), %st", "fsub st, st(1)"),
        ("fsubr %st(1), %st", "fsubr st, st(1)"),
        ("fdiv %st(1), %st", "fdiv st, st(1)"),
        ("fxch %st(1)", "fxch st(1)"),
        ("fxch", "fxch"),
        ("fucomi %st(1), %st", "fucomi st, st(1)"),
        ("fucomip %st(1), %st", "fucomip st, st(1)"),
        ("fcomi %st(2), %st", "fcomi st, st(2)"),
        ("fcmovb %st(1), %st", "fcmovb st, st(1)"),
        ("fcmovnbe %st(3), %st", "fcmovnbe st, st(3)"),
        ("fstp %st(1)", "fstp st(1)"),
        ("fld %st(2)", "fld st(2)"),
        ("ffree %st(1)", "ffree st(1)"),
        ("fnstsw %ax", "fnstsw ax"),
        ("fstsw %ax", "fstsw ax"),
        ("fnstcw (%rax)", "fnstcw word ptr [rax]"),
        ("fldcw 8(%rax)", "fldcw word ptr [rax+8]"),
        ("fstcw (%r13)", "fstcw word ptr [r13]"),
        ("fnstenv (%rax)", "fnstenv [rax]"),
        ("fsave (%rax)", "fsave [rax]"),
        ("frstor (%rax)", "frstor [rax]"),
        ("finit", "finit"),
        ("fwait", "fwait"),
        ("fcompp", "fcompp"),
        ("fbld (%rax)", "fbld tbyte ptr [rax]"),
        ("paddb %mm1, %mm0", "paddb mm0, mm1"),
        ("psubd (%rax), %mm3", "psubd mm3, qword ptr [rax]"),
        ("pmullw %mm1, %mm2", "pmullw mm2, mm1"),
        ("pxor %mm7, %mm7", "pxor mm7, mm7"),
        ("psllw $3, %mm1", "psllw mm1, 3"),
        ("movq %mm1, %mm2", "movq mm2, mm1"),
        ("movq (%rax), %mm2", "movq mm2, qword ptr [rax]"),
        ("movq %mm2, (%rax)", "movq qword ptr [rax], mm2"),
        ("movd %eax, %mm1", "movd mm1, eax"),
        ("movq %rax, %mm1", "movq mm1, rax"),
        ("pshufw $27, %mm1, %mm2", "pshufw mm2, mm1, 27"),
        ("pshufb %mm1, %mm2", "pshufb mm2, mm1"),
        ("palignr $3, %mm1, %mm2", "palignr mm2, mm1, 3"),
        ("pmovmskb %mm1, %eax", "pmovmskb eax, mm1"),
        ("emms", "emms"),
    ] {
        att.push_str(a);
        att.push('\n');
        intel.push_str(i);
        intel.push('\n');
    }
    check_both(&att, &intel, Some(ALL_FEATURES));
}

/// Templates for vector instructions in Intel operand order.  `X`/`Y` are
/// xmm/ymm registers, `Mn` is an n-bit memory operand, `G32`/`G64` general
/// registers and `I` an immediate.  `|` separates alternatives per operand.
const VECTOR_TEMPLATES: &str = "
addps X,X|M128; addpd X,X|M128; addss X,X|M32; addsd X,X|M64; subps X,M128; mulss X,X; divsd X,M64
minps X,X; maxpd X,M128; sqrtps X,X|M128; sqrtsd X,X|M64; rcpps X,X; rsqrtss X,M32
andps X,X|M128; andnpd X,X; orps X,X; xorpd X,M128; unpcklps X,X; unpckhpd X,M128
cmpps X,X|M128,I; cmpsd X,X|M64,I; cmpeqps X,X; cmpltsd X,X; cmpunordpd X,M128; cmpneqss X,X
comiss X,X|M32; ucomisd X,X|M64; shufps X,X|M128,I; shufpd X,X,I
movaps X,X|M128; movaps M128,X; movups X,M128; movups M128,X; movapd X,X; movupd M128,X
movdqa X,X|M128; movdqa M128,X; movdqu X,M128; movdqu M128,X
movss X,X|M32; movss M32,X; movsd X,X|M64; movsd M64,X
movlps X,M64; movlps M64,X; movhps X,M64; movhpd M64,X; movlhps X,X; movhlps X,X
movmskps G32,X; movmskpd G32,X; movntps M128,X; movntdq M128,X; movntdqa X,M128; lddqu X,M128
movddup X,X|M64; movshdup X,X|M128; movsldup X,X
movd X,G32; movd G32,X; movd X,M32; movq X,G64; movq G64,X; movq X,X; movq X,M64; movq M64,X
cvtps2pd X,X|M64; cvtpd2ps X,X|M128; cvtdq2ps X,X|M128; cvtps2dq X,X; cvttps2dq X,X
cvtdq2pd X,X|M64; cvtpd2dq X,X|M128; cvttpd2dq X,X; cvtss2sd X,X|M32; cvtsd2ss X,X|M64
cvtsi2ss X,G32; cvtsi2sd X,G64; cvttss2si G32,X|M32; cvttsd2si G64,X|M64; cvtss2si G32,X; cvtsd2si G64,M64
paddb X,X|M128; paddw X,X; paddd X,X; paddq X,X; psubb X,X; psubw X,X; psubd X,M128; psubq X,X
paddsb X,X; paddusw X,X; psubsb X,X; psubusw X,M128; pmullw X,X; pmulhw X,X; pmulhuw X,X
pmuludq X,X; pmaddwd X,X; pavgb X,X; pavgw X,X; pmaxsw X,X; pmaxub X,X; pminsw X,X; pminub X,X
psadbw X,X; pand X,X|M128; pandn X,X; por X,X; pxor X,X|M128
pcmpeqb X,X; pcmpeqw X,X; pcmpeqd X,X; pcmpgtb X,X; pcmpgtw X,X; pcmpgtd X,M128
packsswb X,X; packssdw X,X; packuswb X,X; punpcklbw X,X; punpcklwd X,X; punpckldq X,X
punpckhbw X,X; punpckhwd X,X; punpckhdq X,X; punpcklqdq X,X; punpckhqdq X,X
psllw X,X|M128; pslld X,X; psllq X,X; psrlw X,X; psrld X,X; psrlq X,X; psraw X,X; psrad X,X
psllw X,I; pslld X,I; psllq X,I; psrlw X,I; psrld X,I; psrlq X,I; psraw X,I; psrad X,I
pslldq X,I; psrldq X,I; pshufd X,X|M128,I; pshufhw X,X,I; pshuflw X,X,I
pmovmskb G32,X; maskmovdqu X,X; pextrw G32,X,I; pinsrw X,G32,I
addsubps X,X; addsubpd X,X; haddps X,X|M128; haddpd X,X; hsubps X,X; hsubpd X,X
pshufb X,X|M128; phaddw X,X; phaddd X,X; phaddsw X,X; pmaddubsw X,X; phsubw X,X; phsubd X,X
phsubsw X,X; psignb X,X; psignw X,X; psignd X,X; pmulhrsw X,X; pabsb X,X; pabsw X,X; pabsd X,M128
palignr X,X|M128,I
pmuldq X,X; pcmpeqq X,X; packusdw X,X; pminsb X,X; pminsd X,X; pminuw X,X; pminud X,X
pmaxsb X,X; pmaxsd X,X; pmaxuw X,X; pmaxud X,X; pmulld X,X; pcmpgtq X,X
pmovsxbw X,X|M64; pmovsxbd X,X|M32; pmovsxbq X,X; pmovsxwd X,X; pmovsxwq X,X; pmovsxdq X,X
pmovzxbw X,X; pmovzxbd X,X; pmovzxbq X,M16; pmovzxwd X,X; pmovzxwq X,X; pmovzxdq X,X
ptest X,X|M128; phminposuw X,X; pcmpestri X,X|M128,I; pcmpistrm X,X,I; pcmpestrm X,X,I; pcmpistri X,X,I
roundps X,X|M128,I; roundpd X,X,I; roundss X,X|M32,I; roundsd X,X,I
blendps X,X,I; blendpd X,X|M128,I; pblendw X,X,I; dpps X,X,I; dppd X,X,I; mpsadbw X,X,I; insertps X,X|M32,I
blendvps X,X,X0; blendvpd X,X; pblendvb X,X|M128,X0
pextrb G32,X,I; pextrd G32,X,I; pextrq G64,X,I; extractps G32,X,I; pextrw G32,X,I
pinsrb X,G32,I; pinsrd X,G32,I; pinsrq X,G64,I
aesenc X,X|M128; aesenclast X,X; aesdec X,X; aesdeclast X,X; aesimc X,X; aeskeygenassist X,X,I; pclmulqdq X,X,I
pclmullqlqdq X,X; pclmulhqhqdq X,X
sha1rnds4 X,X,I; sha1nexte X,X; sha1msg1 X,X; sha1msg2 X,X; sha256rnds2 X,X,X0; sha256msg1 X,X; sha256msg2 X,X
";

const AVX_TEMPLATES: &str = "
vaddps X,X,X|M128; vaddps Y,Y,Y|M256; vaddpd Y,Y,M256; vaddss X,X,X|M32; vaddsd X,X,M64
vsubps X,X,X; vmulps Y,Y,Y; vdivpd X,X,M128; vminps X,X,X; vmaxpd Y,Y,Y; vsqrtps X,X|M128; vsqrtps Y,Y|M256
vsqrtss X,X,X; vrcpps X,X; vrsqrtps Y,Y; vrcpss X,X,X
vandps X,X,X|M128; vandps Y,Y,Y; vandnpd X,X,X; vorps Y,Y,M256; vxorpd X,X,X
vunpcklps X,X,X; vunpckhpd Y,Y,Y
vcmpps X,X,X|M128,I; vcmppd Y,Y,Y,I; vcmpss X,X,X,I; vcmpsd X,X,M64,I
vcmpeqps X,X,X; vcmpltpd Y,Y,Y; vcmpeq_uqps X,X,X; vcmptrue_uspd X,X,X; vcmpgt_oqsd X,X,X; vcmpord_sps Y,Y,Y
vcomiss X,X|M32; vucomisd X,X; vshufps X,X,X,I; vshufpd Y,Y,Y,I
vmovaps X,X|M128; vmovaps Y,Y|M256; vmovaps M128,X; vmovaps M256,Y; vmovups Y,M256; vmovupd X,X
vmovdqa X,X|M128; vmovdqa Y,Y|M256; vmovdqa M256,Y; vmovdqu X,X; vmovdqu M128,X; vmovdqu Y,M256
vmovss X,X,X; vmovss X,M32; vmovss M32,X; vmovsd X,X,X; vmovsd X,M64; vmovsd M64,X
vmovlps X,X,M64; vmovlps M64,X; vmovhps X,X,M64; vmovhpd M64,X; vmovlhps X,X,X; vmovhlps X,X,X
vmovmskps G32,X; vmovmskpd G32,Y; vmovntps M256,Y; vmovntdq M128,X; vmovntdqa X,M128; vlddqu Y,M256
vmovddup X,X; vmovddup Y,Y|M256; vmovshdup Y,Y; vmovsldup X,M128
vmovd X,G32; vmovd G32,X; vmovq X,G64; vmovq G64,X; vmovq X,X; vmovq X,M64; vmovq M64,X
vcvtps2pd X,X|M64; vcvtps2pd Y,X|M128; vcvtdq2ps Y,Y; vcvtps2dq X,X; vcvttps2dq Y,M256
vcvtdq2pd Y,X; vcvtpd2dq X,Y; vcvttpd2dq X,Y; vcvtpd2ps X,Y
vcvtss2sd X,X,X; vcvtsd2ss X,X,M64; vcvtsi2ss X,X,G32; vcvtsi2sd X,X,G64
vcvttss2si G32,X; vcvtsd2si G64,X|M64
vpaddb X,X,X|M128; vpaddw Y,Y,Y|M256; vpaddd X,X,X; vpaddq Y,Y,Y; vpsubb Y,Y,Y; vpsubd X,X,X; vpsubq X,X,M128
vpaddsb X,X,X; vpaddusw Y,Y,Y; vpsubsb X,X,X; vpsubusw Y,Y,Y; vpmullw X,X,X; vpmulhw Y,Y,Y; vpmulhuw X,X,X
vpmuludq X,X,X; vpmaddwd Y,Y,Y; vpavgb X,X,X; vpmaxsw X,X,X; vpmaxub Y,Y,Y; vpminsw X,X,X; vpminub X,X,X
vpsadbw X,X,X; vpand X,X,X|M128; vpand Y,Y,Y; vpandn Y,Y,Y; vpor X,X,X; vpxor Y,Y,M256
vpcmpeqb X,X,X; vpcmpeqw Y,Y,Y; vpcmpeqd X,X,X; vpcmpgtb Y,Y,Y; vpcmpgtq X,X,X
vpacksswb X,X,X; vpackssdw Y,Y,Y; vpackuswb X,X,X; vpunpcklbw Y,Y,Y; vpunpckhdq X,X,X; vpunpcklqdq X,X,X
vpsllw X,X,X; vpslld Y,Y,X; vpsllq X,X,X; vpsrlw X,X,I; vpsrld Y,Y,I; vpsraw X,X,I; vpsrad Y,Y,X
vpslldq X,X,I; vpsrldq Y,Y,I; vpshufd X,X,I; vpshufd Y,Y|M256,I; vpshufhw X,X,I; vpshuflw Y,Y,I
vpmovmskb G32,X; vpmovmskb G32,Y; vpextrw G32,X,I; vpinsrw X,X,G32,I; vpinsrb X,X,G32,I; vpinsrd X,X,G32,I; vpinsrq X,X,G64,I
vpextrb G32,X,I; vpextrd G32,X,I; vpextrq G64,X,I; vextractps G32,X,I
vpshufb X,X,X; vpshufb Y,Y,Y; vphaddw X,X,X; vphaddd Y,Y,Y; vpsignb X,X,X; vpmulhrsw Y,Y,Y; vpabsb X,X; vpabsd Y,Y; vpalignr X,X,X,I; vpalignr Y,Y,Y,I
vpmuldq X,X,X; vpmulld Y,Y,Y; vpminsd X,X,X; vpmaxud Y,Y,Y; vpackusdw X,X,X
vpmovsxbw X,X; vpmovsxbw Y,X|M128; vpmovzxbd Y,X; vpmovzxdq Y,X|M128; vpmovsxwq Y,X
vptest X,X; vptest Y,Y|M256; vroundps X,X,I; vroundpd Y,Y,I; vroundss X,X,X,I; vroundsd X,X,M64,I
vblendps X,X,X,I; vblendpd Y,Y,Y,I; vpblendw X,X,X,I; vpblendw Y,Y,Y,I; vdpps Y,Y,Y,I; vdppd X,X,X,I
vmpsadbw X,X,X,I; vinsertps X,X,X,I; vblendvps X,X,X,X; vblendvpd Y,Y,Y,Y; vpblendvb X,X,X,X; vpblendvb Y,Y,Y,Y
vhaddps X,X,X; vhaddpd Y,Y,Y; vhsubps X,X,X; vaddsubps Y,Y,Y; vaddsubpd X,X,X
vaesenc X,X,X; vaesdeclast X,X,M128; vaesimc X,X; vaeskeygenassist X,X,I; vpclmulqdq X,X,X,I; vpclmulhqlqdq X,X,X
vbroadcastss X,M32; vbroadcastss Y,M32; vbroadcastss Y,X; vbroadcastsd Y,M64; vbroadcastsd Y,X; vbroadcastf128 Y,M128; vbroadcasti128 Y,M128
vpbroadcastb X,X; vpbroadcastw Y,X; vpbroadcastd Y,M32; vpbroadcastq X,M64
vextractf128 X,Y,I; vextractf128 M128,Y,I; vextracti128 X,Y,I; vinsertf128 Y,Y,X,I; vinserti128 Y,Y,M128,I
vperm2f128 Y,Y,Y,I; vperm2i128 Y,Y,M256,I; vpermilps X,X,X; vpermilps Y,Y,I; vpermilpd Y,Y,Y; vpermq Y,Y,I; vpermpd Y,M256,I
vpermd Y,Y,Y; vpermps Y,Y,M256; vpblendd X,X,X,I; vpblendd Y,Y,Y,I; vtestps X,X; vtestpd Y,Y
vmaskmovps X,X,M128; vmaskmovps M256,Y,Y; vmaskmovpd Y,Y,M256; vpmaskmovd X,X,M128; vpmaskmovq M256,Y,Y
vpsllvd X,X,X; vpsllvq Y,Y,Y; vpsrlvd Y,Y,Y; vpsrlvq X,X,X; vpsravd Y,Y,Y
vcvtph2ps X,X; vcvtph2ps Y,X|M128; vcvtps2ph X,X,I; vcvtps2ph M128,Y,I
vzeroupper; vzeroall; vldmxcsr M32; vstmxcsr M32
vfmadd132ps X,X,X|M128; vfmadd213pd Y,Y,Y; vfmadd231ss X,X,X; vfmadd231sd X,X,M64; vfmsub132ps Y,Y,Y
vfnmadd213ps X,X,X; vfnmsub231pd X,X,X; vfmaddsub132ps Y,Y,Y; vfmsubadd231pd X,X,X
";

const GPR_VEX_TEMPLATES: &str = "
andn G32,G32,G32|M32; andn G64,G64,G64; blsi G32,G32; blsmsk G64,G64|M64; blsr G32,M32; bextr G32,G32,G32; bextr G64,M64,G64
bzhi G32,G32,G32; bzhi G64,G64,G64; mulx G32,G32,G32; mulx G64,G64,M64; pdep G32,G32,G32; pext G64,G64,G64
rorx G32,G32,I; rorx G64,M64,I; sarx G32,G32,G32; shlx G64,G64,G64; shrx G32,M32,G32
crc32 G32,G32; adcx G32,G32|M32; adox G64,G64; rdrand G32; rdrand G64; rdseed G16; popcnt G32,G32
";

fn vector_operand(token: &str, i: usize, bits: u32) -> Option<Operand> {
    let x = ["xmm0", "xmm7", "xmm8", "xmm15", "xmm3", "xmm12"];
    let y = ["ymm1", "ymm6", "ymm9", "ymm14", "ymm2", "ymm13"];
    let g32 = ["eax", "ecx", "r9d", "r15d", "esi", "edx"];
    let g64 = ["rax", "rcx", "r9", "r15", "rsi", "rdx"];
    let g16 = ["ax", "cx", "r9w", "r15w", "si", "dx"];
    Some(match token {
        "X" => reg(x[i % 6]),
        "Y" => reg(y[i % 6]),
        "X0" => reg("xmm0"),
        "G16" => reg(g16[i % 6]),
        "G32" => reg(g32[i % 6]),
        "G64" => reg(g64[i % 6]),
        "I" => imm([5, 0x1b, 200, 1, 255, 0][i % 6]),
        t if t.starts_with('M') => mem(i, t[1..].parse().ok().filter(|_| bits != 1)?),
        _ => return None,
    })
}

fn vector_sweep(templates: &str, features: Option<&'static str>) {
    let mut s = Sweep::new();
    for line in templates.lines() {
        for template in line.split(';').map(str::trim).filter(|t| !t.is_empty()) {
            let (mn, rest) = template.split_once(' ').unwrap_or((template, ""));
            let tokens: Vec<&str> = if rest.is_empty() {
                Vec::new()
            } else {
                rest.split(',').collect()
            };
            // Expand alternatives (`X|M128`) into every combination, then rotate registers.
            let mut combos: Vec<Vec<&str>> = vec![Vec::new()];
            for tok in &tokens {
                let alts: Vec<&str> = tok.split('|').collect();
                combos = combos
                    .into_iter()
                    .flat_map(|c| {
                        alts.iter().map(move |a| {
                            let mut c = c.clone();
                            c.push(*a);
                            c
                        })
                    })
                    .collect();
            }
            for combo in combos {
                for i in 0..3 {
                    let ops: Vec<Operand> = combo
                        .iter()
                        .enumerate()
                        .map(|(k, t)| {
                            vector_operand(t, i + k, 0)
                                .unwrap_or_else(|| panic!("bad template token {t} in {template}"))
                        })
                        .collect();
                    s.add(mn, mn, &ops);
                }
            }
        }
    }
    s.check(features);
}

#[test]
fn sweep_sse() {
    vector_sweep(VECTOR_TEMPLATES, Some(ALL_FEATURES));
}

#[test]
fn sweep_avx() {
    vector_sweep(AVX_TEMPLATES, Some(ALL_FEATURES));
}

#[test]
fn sweep_gpr_vex_and_extensions() {
    vector_sweep(GPR_VEX_TEMPLATES, Some(ALL_FEATURES));
}

#[test]
fn gathers() {
    check_with(
        "vgatherdps %xmm2, (%rax,%xmm1,4), %xmm0\nvgatherdps %ymm2, 8(%rax,%ymm9,2), %ymm0\nvgatherdpd %ymm2, (%rax,%xmm1,8), %ymm0\nvgatherqps %xmm2, (%rax,%ymm1,4), %xmm0\nvpgatherdd %xmm12, 0x10(,%xmm1,4), %xmm0\nvpgatherqq %ymm2, (%rax,%ymm1,4), %ymm0\n",
        Some(ALL_FEATURES),
        0,
    );
}

#[test]
fn x86_feature_gating() {
    // The baseline CPU rejects SSE4/AVX instructions, as LLVM does.
    let baseline = X86Target::from_cli("x86_64", None, Some("x86-64"), None).unwrap();
    let config = AsmConfig::new(Target::X86_64(baseline));
    assert!(assemble("addps %xmm0, %xmm1", &config).is_ok());
    for src in [
        "vaddps %xmm0, %xmm1, %xmm2",
        "pshufb %xmm0, %xmm1",
        "popcnt %eax, %ebx",
        "pblendw $1, %xmm0, %xmm1",
        "andn %eax, %ebx, %ecx",
    ] {
        let error = assemble(src, &config).unwrap_err();
        assert!(error.message.contains("feature"), "{src}: {error}");
    }
    // `--extensions` adds to the CPU, and bare names enable.
    let avx = X86Target::from_cli("x86_64", None, Some("x86-64"), Some("avx2,-fma")).unwrap();
    let config = AsmConfig::new(Target::X86_64(avx));
    assert!(assemble("vpaddd %ymm0, %ymm1, %ymm2", &config).is_ok());
    assert!(assemble("vfmadd231ps %xmm0, %xmm1, %xmm2", &config).is_err());
    // The default enables everything.
    let all = AsmConfig::new(Target::X86_64(X86Target::default()));
    assert!(
        assemble(
            "vfmadd231ps %xmm0, %xmm1, %xmm2\nsha1msg1 %xmm0, %xmm1",
            &all
        )
        .is_ok()
    );
}

#[test]
fn x86_cli_validation() {
    assert!(X86Target::from_cli("x86_64", None, None, None).is_ok());
    assert!(X86Target::from_cli("i386", None, None, None).is_err());
    assert!(X86Target::from_cli("x86_64", Some("x86-64"), None, None).is_err());
    assert!(X86Target::from_cli("x86_64", None, Some("not-a-cpu"), None).is_err());
    assert!(X86Target::from_cli("x86_64", None, None, Some("+not-a-feature")).is_err());
    assert!(X86Target::from_cli("x86_64", None, Some("x86-64-v3"), Some("+bmi2")).is_ok());
}

#[test]
fn error_cases() {
    check_error("mov %ah, %r8b", "REX");
    check_error("movl $1, (%rax,%rsp)", "stack pointer");
    check_error("mov %eax, (%ax)", "16-bit");
    check_error("mov (%rax,%ebx), %eax", "same size");
    check_error("inc (%rax)", "ambiguous");
    check_error("push %eax", "invalid");
    check_error("jmp 1f", "undefined");
    check_error("mov %rax, %eax", "invalid");
    check_error("addq $0x100000000, %rax", "invalid");
    check_unsupported("movl $1, foo@PLT", "relocation", None);
    check_error(".byte 256", "does not fit");
    check_error(".word 70000", "does not fit");
    check_error("l: nop\nl: nop", "already defined");
    check_error(".align 3", "power of 2");
    check_error("mov $1", "instruction");
    check_unsupported("vaddps %zmm0, %zmm1, %zmm2", "feature", None);
    check_unsupported("vaddps %xmm16, %xmm1, %xmm2", "feature", None);
}

#[test]
fn sections_symbols_and_bases() {
    let config = AsmConfig::new(Target::X86_64(X86Target::default()))
        .with_base_address(0x1000)
        .with_section_base(".data", 0x8000);
    let out = assemble(
        r#"
.globl start
start:
    movl $value, %eax
    movl value(%rip), %ebx
    jmp start
.data
value: .long 0x11223344
other: .byte 1, 2
.text
    nop
"#,
        &config,
    )
    .unwrap();
    assert_eq!(out.symbol_address("start"), Some(0x1000));
    assert_eq!(out.symbol_address("value"), Some(0x8000));
    assert_eq!(out.symbol_address("other"), Some(0x8004));
    let text = out.text_bytes();
    // movl $0x8000, %eax; movl 0x8000(%rip), %ebx; jmp start; nop
    assert_eq!(&text[..5], &[0xb8, 0x00, 0x80, 0x00, 0x00]);
    assert_eq!(&text[5..7], &[0x8b, 0x1d]);
    assert_eq!(
        i32::from_le_bytes(text[7..11].try_into().unwrap()),
        0x8000 - 0x100b
    );
    assert_eq!(&text[11..13], &[0xeb, 0xf3]);
    let data = out.sections.iter().find(|s| s.name == ".data").unwrap();
    assert_eq!(data.base_address, 0x8000);
    assert_eq!(data.data, [0x44, 0x33, 0x22, 0x11, 1, 2]);
    assert!(out.symbols.iter().any(|s| s.name == "start" && s.global));
}

#[test]
fn dot_in_equ_and_data() {
    check("msg: .ascii \"hello\"\n.equ len, . - msg\n.p2align 2\nmov $len, %eax\n");
    check("a: .byte 1\nsym = . - a\n.byte 7\nmov $sym, %eax\n");
    check(".quad 0, .+4, .\n.long ., .+1\n.byte .\n");
    check_with(".quad 0, .+4, .\n.long ., .+1\n", None, 0x1000);
}

#[test]
fn nonzero_base_and_sections() {
    let src = "lea d(%rip), %rax\njmp t\nt: movl d(%rip), %eax\ncall t\nmovl $d, %ebx\n.data\n.byte 1\nd: .quad d\n";
    for (base, data_base) in [(0u64, 0x2000u64), (0x1000, 0x80_0000), (0x40_0000, 0x1000)] {
        let expected = llc_bytes(src, &llc_target(None), base, &[(".data", data_base)]);
        let config = AsmConfig::new(Target::X86_64(target(None)))
            .with_base_address(base)
            .with_section_base(".data", data_base);
        let out = assemble(src, &config).unwrap();
        assert_eq!(out.text_bytes(), expected, "bytes at base {base:#x}");
    }
    check_with(
        "jmp t\n.skip 300\nt: ret\nlea t(%rip), %rax\n",
        None,
        0x20_0000,
    );
}

#[test]
fn set_redefinition_and_align_max_skip() {
    check(".set x, 1\nmov $x, %eax\n.set x, 2\nmov $x, %eax\n.set x, 0x1000\nmov $x, %eax\n");
    check("mov $y, %eax\n.set y, 1\nmov $y, %eax\n.set y, 2\n");
    check(".byte 1\n.p2align 3,,2\nnop\n");
    check(".byte 1\n.p2align 3,,8\nnop\n");
    check(".byte 1\n.balign 16,0x90,3\nnop\n");
    check(".byte 1\n.p2align 4,,15\n.byte 2\n");
}

#[test]
fn deep_expressions_do_not_overflow() {
    let terms = vec!["1"; 100_000].join("+");
    let src = format!(".quad {terms}\n");
    let config = AsmConfig::new(Target::X86_64(target(None)));
    // Either evaluates correctly or fails with an error; it must not crash.
    if let Ok(out) = assemble(&src, &config) {
        assert_eq!(out.text_bytes(), &100_000u64.to_le_bytes());
    }
    let nested = format!(".quad {}1{}\n", "(".repeat(100_000), ")".repeat(100_000));
    let _ = assemble(&nested, &config);
}

// ---------------------------------------------------------------------------
// Regressions from review: each test names the behaviour it pins down.
// ---------------------------------------------------------------------------

#[test]
fn size_suffix_only_selects_forms_of_that_size() {
    check_with(
        "fildq (%rax)\nfildll (%rax)\nfildl (%rax)\nfilds (%rax)\nfistpq (%rax)\nfisttpq (%rax)\nfisttpll (%rax)\nfaddl (%rax)\nfldt (%rax)\nfnstcww (%rax)\nfldcww (%rax)\nfnstsww (%rax)\nfxsaveq (%rax)\nfxrstorq (%rax)\nlgdtq (%rax)\nretq\nretw\nleaveq\nlretq\nlretl\nlretw\nmovw %ds,(%rax)\ncvtsi2sdl %eax,%xmm0\ncvtsi2sdq %rax,%xmm0\nrdrandq %rax\ncallq *%rax\njmpq *(%rax)\n",
        Some(ALL_FEATURES),
        0,
    );
    for src in [
        "fildw (%rax)",
        "fistq (%rax)",
        "fldq (%rax)",
        "faddw (%rax)",
        "fiaddq (%rax)",
        "addpsq %xmm0,%xmm1",
        "insq %dx,(%rdi)",
        "outsq (%rsi),%dx",
        "nopb",
        "movq %ds,(%rax)",
        "movl %ds,(%rax)",
        "movdl %eax,%xmm0",
        "pextrdl $1,%xmm0,%eax",
        "clflushb (%rax)",
        "lealb (%rax),%eax",
    ] {
        check_error_with(src, "", Some(ALL_FEATURES));
    }
    check_error("jmpb 1f\n1:", "");
    check_error("jeq 1f\n1:", "");
    check_error("callw 1f\n1:", "");
    check_error_with("vaddpsb %xmm0,%xmm1,%xmm2", "", Some(ALL_FEATURES));
}

#[test]
fn evex_and_decorations() {
    // EVEX forms are covered by `x86_64_evex_reference.rs`; here only the gating and the
    // interplay with `{vex}`.
    let avx512 = Some("+avx512f,+avx512vl");
    for src in [
        "vaddps %xmm0,%xmm1,%xmm2{%k1}",
        "vaddps %xmm0,%xmm1,%xmm2{%k1}{z}",
        "vaddps (%rax){1to4},%xmm1,%xmm2",
        "{evex} vaddps %xmm0,%xmm1,%xmm2",
    ] {
        check_with(src, avx512, 0);
        check_unsupported(src, "feature", Some("+avx2"));
    }
    check_error_with("vaddps %xmm0,%xmm1,%xmm2{%k0}", "k0", avx512);
    check_with(
        ".intel_syntax noprefix\nvaddps xmm2{k1}, xmm1, xmm0",
        avx512,
        0,
    );
    check_error_with("{vex} movl %eax,%ebx", "{vex}", Some(ALL_FEATURES));
    check_error_with("{vex3} movl %eax,%ebx", "{vex}", Some(ALL_FEATURES));
    check_with("{vex} vaddps %xmm0,%xmm1,%xmm2", Some(ALL_FEATURES), 0);
}

#[test]
fn rip_is_not_an_index_register() {
    check_error("movl (%rax,%rip), %r9d", "index");
    check_error("movl 4(,%rip,8), %r9d", "index");
    check_error(".intel_syntax noprefix\nmov r9d, [rax+rip]", "index");
    check_error(".intel_syntax noprefix\nmov r9d, [rip*8+4]", "index");
}

#[test]
fn displacements_are_range_checked() {
    for src in [
        "movl 0x80000000(%rax), %r9d",
        "movl 0xffffffff(%rax,%rax), %r9d",
        "movl 0x80000000(,%rax), %r9d",
        "movl -0x80000001(%rax), %r9d",
        "leaq 0x80000000(%rip),%rax",
        ".intel_syntax noprefix\nmov r9d, [rax+0xffffffff]",
    ] {
        check_error(src, "displacement");
    }
    check(
        "movl 0x7fffffff(%rax), %r9d\nmovl -0x80000000(%rax), %r9d\nmovl 0x7fffffff(,%rax,2), %eax\nleaq 0x7fffffff(%rip),%rax\nleaq -0x80000000(%rip),%rax\nmovl -0x80000000, %eax\nmovl 0xffffffff80000000, %eax\n",
    );
}

#[test]
fn immediate_ranges() {
    for src in [
        "int $256",
        "int $-129",
        "shll $256,%eax",
        "shlb $-129,%al",
        "pshufd $256,%xmm0,%xmm1",
        "pshufd $-129,%xmm0,%xmm1",
        "btl $256,%eax",
        "inb $256,%al",
        "pushq $0x100000000",
        "pushq $0x80000000",
        "addq $0x80000000,%rax",
        "movq $0x80000000,(%rax)",
        "addb $0x10000000000000000,%al",
    ] {
        check_error_with(src, "", Some(ALL_FEATURES));
    }
    check_error_with("vpermq $0x100,%ymm0,%ymm1", "", Some(ALL_FEATURES));
    check_error(".intel_syntax noprefix\npush 0x80000000", "");
    check_with(
        "int $255\nint $-1\nint $-128\nshll $255,%eax\npshufd $-128,%xmm0,%xmm1\nmovb $256,%al\naddb $256,%al\naddb $-129,(%rax)\nmovw $65536,%ax\naddw $0x123456789,%ax\nmovl $0x100000000,%eax\nretq $65536\nret $-1\nenter $65536,$256\npush $0xffffffff\npushw $0x1ffff\npush $0x80000000\npush $0x100000000\npush $-0x80000001\npushq $-0x80000000\nmovq $0xffffffff,%rbx\nmovq $-0x80000001,%rax\nimull $0x100000000,%eax,%ebx\n",
        Some(ALL_FEATURES),
        0,
    );
}

#[test]
fn intel_equated_constants_are_immediates() {
    check(
        ".intel_syntax noprefix\ny = 5\n.equ yy, 6\n.set ys, 7\nmov eax, y\nadd eax, yy\npush ys\nmov rax, y\nz = y + 1\nmov eax, z\ncmp byte ptr [rax], y\nmov eax, dword ptr y\nmov eax, [y]\n",
    );
    check(
        ".intel_syntax noprefix\na: nop\ny = a\nmov eax, y\nmov eax, a\nmov eax, offset a\nmov eax, a + 4\nmov eax, [a + 4]\n",
    );
    check_error(
        ".intel_syntax noprefix\na: nop\nb: nop\nmov eax, b - a",
        "symbol",
    );
}

#[test]
fn att_expression_precedence_and_int64_semantics() {
    check_data(
        ".long 1+2<<1\n.long 1+3&1\n.long 5|3&1\n.long 6^3&5\n.long 8-2|1\n.quad -16>>2\n.quad 1&&2\n.quad 0||0\n.quad 3==3\n.quad 3<4\n.quad 3>4\n.quad 5!=5\n.quad 0x8000000000000000/2\n.quad 0xffffffffffffffff+1\n.quad -9/2\n.quad -9%4\n.quad 1<<63\n.quad 1<<64\n.quad 7-2*3\n.quad 2*3+1<<1\n.quad 1||0&&0\n.quad 1<2==1\n.long 0xffffffffffffffff\n.byte 1+2<<1\n",
    );
    check(
        "andq $0xfffffffffffffff0,%rsp\naddq $0xffffffffffffffff,%rax\naddl $0xffffffffffffffff,%ecx\naddw $0xffffffffffffff80,%ax\npushq $0xffffffffffffff80\nmovq $0xffffffff80000000,%rax\nmovl 0xffffffff80000000,%eax\n",
    );
    check(
        ".intel_syntax noprefix\nand rsp, 0xfffffffffffffff0\nmov eax, 1+2 shl 1\nmov eax, 6 xor 3 and 5\nmov eax, 7 - 2 * 3\n",
    );
    check_error(".quad 0x10000000000000000", "");
    check_error("addb $0x10000000000000000,%al", "");
}

#[test]
fn ambiguous_operand_sizes_are_errors() {
    for src in [
        "fadd (%rax)",
        "fld (%rax)",
        "fst (%rax)",
        "fcom (%rax)",
        "fild (%rax)",
        "fist (%rax)",
        "fistp (%rax)",
        "ficom (%rax)",
        "fisttp (%rax)",
        "movzx (%rax),%eax",
        "movsx (%rax),%eax",
        "crc32 (%rax),%eax",
        "vcvtpd2ps (%rax),%xmm0",
        "vcvtpd2dq (%rax),%xmm0",
        "vcvttpd2dq (%rax),%xmm0",
        "movs (%rsi),(%rdi)",
        "inc (%rax)",
    ] {
        check_error_with(src, "ambiguous", Some(ALL_FEATURES));
    }
    for src in [
        "movzx eax,[rax]",
        "movsx eax,[rax]",
        "fld [rax]",
        "fadd [rax]",
        "fild [rax]",
        "fstp [rax]",
        "fisttp [rax]",
        "cvtsi2sd xmm0,[rax]",
        "cvtsi2ss xmm0,[rax]",
        "vcvtsi2sd xmm0,xmm1,[rax]",
        "vcvtpd2ps xmm0,[rax]",
        "vcvtpd2dq xmm0,[rax]",
        "vcvttpd2dq xmm0,[rax]",
        "crc32 eax,[rax]",
        "bt [rax],1",
    ] {
        check_error_with(
            &format!(".intel_syntax noprefix\n{src}"),
            "ambiguous",
            Some(ALL_FEATURES),
        );
    }
    // Unambiguous spellings and the AT&T defaults still work.
    check_with(
        "cvtsi2sd (%rax),%xmm0\nvcvtsi2sd (%rax),%xmm0,%xmm0\nbt $1,(%rax)\npinsrb $1,(%rax),%xmm0\npinsrw $1,(%rax),%xmm0\nmov (%rsp),%fs\nvcvtpd2psx (%rax),%xmm0\nvcvtpd2psy (%rax),%xmm0\nmovsl\nmovsb %ds:(%rsi),%es:(%rdi)\nfadds (%rax)\nfaddl (%rax)\n",
        Some(ALL_FEATURES),
        0,
    );
    check_with(
        ".intel_syntax noprefix\nmovzx eax, byte ptr [rax]\nfld dword ptr [rax]\ncvtsi2sd xmm0, dword ptr [rax]\nvcvtpd2ps xmm0, xmmword ptr [rax]\npinsrb xmm0,[rax],1\npinsrw xmm0,[rax],1\nmov fs,[rsp]\n",
        Some(ALL_FEATURES),
        0,
    );
}

#[test]
fn relaxation_follows_llvm_step_by_step() {
    check(
        "movq (%rsp),%rax\n.skip 50\njbe L11\nmovq (%rsp),%rax\nmovl $1,%eax\njmp L7\n.skip 300\njmp L5\n.p2align 5\nja 1f\n.p2align 4\n.skip 100\nL5:\nL7:\nL11:\n1:\n",
    );
    check(".skip 130\nL0: cmpb $(L1-L0), %al\nL1:\n");
    check(".skip 130\nL0: addl $(L1-L0), %ecx\nL1:\n");
    check("{disp32} jmp 1f\n1:\n{disp32} jne 1f\n1:\n");
    check("jmp 0x1000\njne 0x1005\nje 0x10\n");
}

#[test]
fn set_may_refer_to_its_previous_value() {
    check(".set a,1\n.set a,a+1\n.byte a\n");
    check("c=0\n.rept 3\nc=c+1\n.byte c\n.endr\n");
    check("x = 1\nmov $x,%eax\nx = x + 5\nmov $x,%eax\n");
}

#[test]
fn prefix_order_and_addressing_details() {
    check(
        "rep movsb %fs:(%rsi),%es:(%rdi)\nrep movsb %fs:(%esi),%es:(%edi)\nrepne cmpsb %es:(%rdi),%fs:(%rsi)\nrep lodsb %fs:(%rsi),%al\nrep movsw %fs:(%rsi),%es:(%rdi)\nrep movsq %fs:(%esi),%es:(%edi)\nlock addl $1,%fs:(%eax)\nxacquire lock addl $1,%fs:(%rax)\ndata16 movb %fs:(%rax),%al\nfs rep movsb\nfs lock incl (%rax)\nmovl (%rax,%riz,4), %eax\nmovl (%rax,%riz), %eax\n",
    );
    check(".intel_syntax noprefix\nmov eax, [rax+rsp]\nmov eax, [rbp+rsp]\nmov eax, [rsp+rax*2]\n");
}

#[test]
fn x87_att_operand_conventions() {
    check(
        "fsubp %st(0),%st\nfdivp %st(0),%st\nfsubrp %st(0),%st\nfdivrp %st(0),%st\nfsubp %st,%st(1)\nfsubp %st(1),%st\nfsub %st(0),%st\nfsub %st,%st(2)\nfsubr %st,%st(2)\nfadd %st(1)\nfadd %st(2)\nfsub %st(1)\nfsubr %st(1)\nfdiv %st(1)\nfdivr %st(1)\nfmul %st(1)\nfadd\nfmul\nfsub\nfsubr\nfdiv\nfdivr\nfaddp %st(1)\nfaddp %st(2)\nfsubp %st(2)\nfsubp\nfdivrp\nfucomi\nfucomip\nfcomi\nfcomip\n",
    );
}

#[test]
fn float_literals_comments_and_directives() {
    check_data(
        ".float nan\n.float -nan\n.float +nan\n.double nan\n.double -nan\n.float NaN\n.float inf\n.float -inf\n.double inf\n.float 0x1p3\n.double 0x1.8p1\n.float 1.5, 2.5\n.double -0.0\n",
    );
    check(
        "/* c */ nop\nnop /* c */\n/* a\nb */ nop\nnop # /* not a comment start\n.nops 5\n.nops 10, 1\n.nops 3, 2\n.balign 0\n.balign 1\n.p2align 0\nnop\n",
    );
    check_error("/* unterminated\nnop", "");
    check_error(".intel_syntax prefix\nmov %eax, %ebx", "prefix");
    check_error(".att_syntax noprefix\nmov eax, ebx", "prefix");
    check(
        "ljmp *(%rax)\nlcall *(%rax)\nljmpl *(%rax)\nljmpq *(%rax)\nlcallq *(%rax)\nlodsq (%rsi)\nlodsb (%rsi)\nstosq (%rdi)\nscasb (%rdi)\nlodsw (%rsi)\n",
    );
    check(
        ".intel_syntax noprefix\nlods byte ptr [rsi]\nstos dword ptr [rdi]\nscas word ptr [rdi]\n",
    );
}

#[test]
fn data_sections_match_llvm() {
    check_data(
        ".byte 1, 2, 0xff\n.word 0x1234\n.long -1\n.quad 0x123456789abcdef0\n.ascii \"ab\"\n.asciz \"c\"\n.string \"de\"\n.fill 3, 2, 0x0102\n.space 4, 9\n.octa 0x0123456789abcdef0123456789abcdef\n.uleb128 300\n.sleb128 -300\n",
    );
}

#[test]
fn suffixed_call_and_jmp_take_relative_targets() {
    check("f: nop\ncallq f\n");
    check("callq 0x1000\n");
    check("f: nop\ncallq f+4\n");
    check("f: nop\ncallq *f\ncall *%rax\ncallq *(%rax)\n");
    check_error("f: nop\njmpq f\n", "");
}

#[test]
fn intel_expressions_shift_arithmetically() {
    check(
        ".intel_syntax noprefix\nmov rax, -16 shr 2\nmov rax, -16 >> 2\nmov rax, -1 >> 60\nmov rax, 0x8000000000000000 >> 63\nmov eax, 7 % 4\n",
    );
    check_data(
        ".intel_syntax noprefix\n.quad 1 + 2 << 1\n.quad 5 || 0\n.quad -16 >> 2\n.quad 7 % 4\n",
    );
    check(".intel_syntax noprefix\ny = 3 + 2 << 1\nmov eax, y\n");
    // AT&T operands and directives stay logical.
    check("movq $-16 >> 2, %rax\n");
}

#[test]
fn suffixed_spellings_llvm_accepts() {
    check(
        "cvtsd2siq %xmm0,%rax\ncvtsd2sil %xmm0,%eax\ncvtss2siq %xmm0,%rax\ncvttsd2siq %xmm0,%rax\ncvttss2sil %xmm0,%eax\nlretq $8\nlretl $8\nlretw $8\nlarl %eax,%eax\nlarq %rax,%rax\nsldtw (%rax)\nsmsww (%rax)\n",
    );
    check_with(
        "vcvtsd2siq %xmm0,%rax\nvcvttss2siq %xmm0,%rax\n",
        Some(ALL_FEATURES),
        0,
    );
    check(
        "lodsb %es:(%rdi)\nlodsb (%rdi)\ncmpsb (%rsi),(%rdi)\nstosb (%rsi)\nscasb (%rsi)\nxlat (%rbx)\nxlat %fs:(%rbx)\nmovsb (%rdi),(%rsi)\n",
    );
    check(
        "movzb (%rax),%eax\nmovsb (%rax),%rax\nmovzw (%rax),%rax\nmovsw (%rax),%eax\nmovsl (%rax),%rax\nmovzb %al,%ax\n",
    );
}

#[test]
fn guessed_operand_sizes_are_rejected() {
    for src in [
        "movsxl (%rax),%eax\n",
        "movzxq (%rax),%rax\n",
        "crc32l %al,%eax\n",
        "crc32q %al,%rax\n",
        "movzbll (%rax),%eax\n",
        "movsww (%rax),%ax\n",
        "crc32qq %rax,%rax\n",
        "nopww (%rax)\n",
        "pushfqq\n",
    ] {
        check_error(src, "");
    }
}

#[test]
fn segment_and_repeat_prefix_order() {
    check(
        "rep addl $1, %fs:(%rax)\nrepne addl $1, %fs:(%rax)\nrep addw $1, %fs:(%rax)\nrep movq %fs:(%rax), %xmm0\nrep pushw %fs:(%rax)\n",
    );
    check(
        "data16 rep movsb (%esi),%es:(%edi)\nfs data16 addw $1, (%eax)\ndata16 fs addl $1, %fs:(%eax)\naddr32 rep movsb (%esi),%es:(%edi)\n",
    );
    check_with("lock vaddps (%rax),%xmm1,%xmm2\n", Some(ALL_FEATURES), 0);
    check_error(".intel_syntax noprefix\nmov eax,[rax+rsp*1]\n", "");
    check_error(".intel_syntax noprefix\nmov eax,[rsp*1+rax]\n", "");
    check(".intel_syntax noprefix\nmov eax,[rax+rsp]\nmov eax,[rsp+rax]\n");
}

#[test]
fn relaxation_matches_llvm_on_aligned_programs() {
    check("jne 2f\naddq $(L1-L0), %rax\n1:\n.p2align 5\n.skip 100\njg 2f\nje 1b\nL0:\nL1:\n2:\n");
    check(
        "movl $1, %eax\njne L7\nmovq (%rsp), %rax\njne L6\naddq %rax, %rbx\njmp L1\naddq %rax, %rbx\njbe L8\ncmpb $(L1-L0), %al\nje 2f\nL0:\njrcxz L8\njg 2f\naddq $(L1-L0), %rax\n.skip 100\njg L7\n.p2align 3,0xcc\nL1:\njmp 2f\n.balign 8\naddq %rax, %rbx\npushq $(L2-L0)\nL2:\nL6:\nL7:\nL8:\n2:\n",
    );
    check(
        "1:\n.skip 30\npushq %rbp\nnop\nmovq (%rsp), %rax\n.skip 90\ncall L2\ncmpb $(L1-L0), %al\njl L3\nL0:\n.skip 90\nret\nmovl $1, %eax\naddq $(L1-L0), %rax\nnop\ncall L1\ncall 1f\n.p2align 5\n2:\n2:\nmovl $1, %eax\nret\nje L9\n1:\nL1:\njmp L6\njmp L3\n.long L1-L0\n.p2align 4\nL2:\nL3:\nL4:\nL5:\nL6:\nL7:\nL8:\nL9:\n1:\n2:\nnop\n",
    );
    check_unsupported(
        "1:\n.p2align 4,,3\njg L10\n.balign 16,,7\nL0:\n.balign 8\ncall L9\nL1:\n.p2align 4,,3\nja L7\njbe L7\njrcxz L10\nL2:\n.p2align 5\njmp L3\npushq %rbp\nnop\n.skip 30\ncall L8\naddq %rax, %rbx\nja L8\nnop\naddq %rax, %rbx\n.fill (L2-L3)/64+2\njg L5\nja L2\nL3:\n.p2align 5\naddq %rax, %rbx\nnop\nnop\njne L7\nloop L4\nL4:\nL5:\nL6:\nL7:\nL8:\nL9:\nL10:\nL11:\n1:\n2:\nnop\n",
        "depends on its own position",
        None,
    );
    check(".skip 200\nL1:\n.skip (L2-L1)/32\nnop\nL2:\nnop\n");
    check(".skip 20\nL1:\n.skip (L2-L1)/2\nnop\nL2:\nnop\n");
}

#[test]
fn intel_x87_short_forms_and_far_branches() {
    check(
        ".intel_syntax noprefix\nfadd st(3)\nfadd\nfaddp st(3)\nfmul st(2)\nfsub st(2)\nfsubr\nfdivp\nfdivrp st(1)\nfaddp st, st(2)\nfsubp st(0), st(1)\nfdivrp st, st(2)\n",
    );
    check("ljmpw *(%rax)\nlcallw *(%rax)\nljmpl *(%rax)\nljmpq *(%rax)\n");
    check(
        ".intel_syntax noprefix\nlods byte ptr [rsi]\nstos dword ptr [rdi]\ncmps byte ptr [rsi], byte ptr [rdi]\nscas byte ptr [rdi]\nmovs dword ptr [rdi], dword ptr [rsi]\n",
    );
}

#[test]
fn undefined_symbols_in_sizes_are_errors() {
    check_error("nop\n.skip (L2-L1)/32\nL1:\nnop\n", "undefined symbol");
    check_error("nop\n.skip L2\nnop\n", "undefined symbol");
}

#[test]
fn string_compare_instructions_take_size_suffixes() {
    check_with(
        "pcmpestril $0x80, %xmm0, %xmm0\npcmpestriq $0x80, %xmm0, %xmm0\npcmpestrmq $0x80, (%rax), %xmm0\nvpcmpestriq $0x80, %xmm0, %xmm0\n",
        Some(ALL_FEATURES),
        0,
    );
}

#[test]
fn string_operands_need_matching_index_registers() {
    for src in [
        "movsb (%rsi), %es:(%edi)\n",
        "movsb (%esi), %es:(%rdi)\n",
        "cmpsb %es:(%edi), (%rsi)\n",
        "lodsb 0\n",
        "lodsb sym\nsym:\n",
        "stosb sym\nsym:\n",
        "outsb sym,%dx\nsym:\n",
        "movsb sym,(%rdi)\nsym:\n",
        ".intel_syntax noprefix\nmovs byte ptr es:[edi], byte ptr [rsi]\n",
    ] {
        check_error(src, "");
    }
    check(
        "movsb (%rsi), %es:(%rdi)\nmovsb (%esi), %es:(%edi)\nlodsb %fs:(%esi)\nlodsb (%rax)\nxlat 0\nxlat %fs:(%ebx)\n",
    );
}

#[test]
fn doubled_suffixes_and_riz_scale() {
    for src in [
        "crc32bl %al,%eax\n",
        "crc32bq %al,%rax\n",
        "movsll\n",
        "movsww\n",
        "lodsbb\n",
        "scasqq\n",
        "stosbb\n",
        "cwdw\n",
        "cmpsdl\n",
        "invpcidq (%rax),%rax\n",
        "rdpidq %rax\n",
    ] {
        check_error(src, "");
    }
    check(
        "movl 8(,%riz,2), %eax\nmovl 8(,%eiz,4), %eax\nmovl 8(,%riz), %eax\nmovl (%rax,%riz,2), %eax\n",
    );
}

#[test]
fn label_dependent_sizes_must_be_self_consistent() {
    check_unsupported(
        "start:\njmp end\n.skip 100\n.fill 128-(end-start), 1, 0x90\nend:\nret\n.quad end\n",
        "depends on its own position",
        None,
    );
}

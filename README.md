# any-assembler

A library and command-line tool that assembles source for several
architectures into raw machine code, tested byte for byte against LLVM.

## Cargo features

Each architecture backend is an optional cargo feature. All are enabled by
default.

| Feature   | Backend                 |
|-----------|-------------------------|
| `arm`     | ARM (A32 and Thumb)     |
| `riscv`   | RISC-V (RV32/RV64)      |
| `aarch64` | AArch64                 |
| `x86`     | x86-64                  |
| `mips`    | MIPS (32/64, either endianness) |
| `powerpc` | PowerPC (32/64, either endianness) |

To compile only the backends you need, for example RISC-V:

```toml
any-assembler = { version = "0.1", default-features = false, features = ["riscv"] }
```

`Target` and the per-architecture types (`ArmTarget`, `RiscVTarget`, ...) exist
only for enabled features, and the CLI accepts and lists only the compiled-in
`--target` names. With no features the library still builds, but there is
nothing to assemble. The tests under `tests/` require the feature of the
backend they exercise.

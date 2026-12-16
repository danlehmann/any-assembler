//! The ARM backend: A32 and Thumb assembly.
//!
//! Source is tokenized by [`lexer`], parsed into [`ast`] statements by
//! [`parser`], and encoded (with label resolution and relaxation) by
//! [`encode`].  Other backends are self-contained in the same way.

pub(crate) mod ast;
mod encode;
mod lexer;
mod parser;

pub use ast::{Cpu, Isa};

use crate::{AsmConfig, AsmError, AsmOutput};

/// ARM target details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmTarget {
    pub cpu: Cpu,
    pub isa: Isa,
}

impl ArmTarget {
    pub fn new(cpu: Cpu, isa: Isa) -> Self {
        Self { cpu, isa }
    }

    /// Use the CPU's default ISA.
    pub fn for_cpu(cpu: Cpu) -> Self {
        Self {
            cpu,
            isa: cpu.default_isa(),
        }
    }
}

/// Assemble `code` for an ARM target.
pub(crate) fn assemble(
    code: &str,
    target: ArmTarget,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    let tokens = lexer::tokenize(code)?;
    let statements = parser::parse(&tokens)?;
    encode::assemble(&statements, target, config)
}

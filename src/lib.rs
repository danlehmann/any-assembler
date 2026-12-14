mod ast;
mod encode;
mod error;
mod lexer;
mod parser;

use std::collections::HashMap;

pub use ast::{Cpu, Isa};
pub use error::AsmError;

/// Configuration for the assembler.
#[derive(Debug, Clone)]
pub struct AsmConfig {
    /// Default instruction set. Can be overridden by `.thumb` / `.arm` directives.
    pub default_isa: Isa,
    /// Base address of the `.text` section. Defaults to 0.
    ///
    /// This is the address the first byte of `.text` will have at runtime. It is
    /// added to labels and other absolute values (`.word label`, `ldr r0, =label`,
    /// the symbol table), while PC-relative encodings are unaffected.
    ///
    /// ARM section bases must be 4-byte aligned.
    ///
    /// Sections must end below 2^32; a section ending exactly at 2^32 is
    /// rejected because addresses are 32-bit.
    pub base_address: u32,
    /// Per-section base address overrides, keyed by section name (e.g. `".data"`).
    ///
    /// Sections not listed here use 0, except `.text`, which uses
    /// [`base_address`](Self::base_address).
    ///
    /// ARM section bases must be 4-byte aligned.
    pub section_bases: HashMap<String, u32>,
}

impl Default for AsmConfig {
    fn default() -> Self {
        Self {
            default_isa: Isa::A32,
            base_address: 0,
            section_bases: HashMap::new(),
        }
    }
}

impl AsmConfig {
    /// Create a config with the given default ISA and no base addresses.
    pub fn new(default_isa: Isa) -> Self {
        Self {
            default_isa,
            ..Default::default()
        }
    }

    /// Set the base address of the `.text` section.
    pub fn with_base_address(mut self, base_address: u32) -> Self {
        self.base_address = base_address;
        self
    }

    /// Set the base address of a specific section.
    pub fn with_section_base(mut self, section: impl Into<String>, base_address: u32) -> Self {
        self.section_bases.insert(section.into(), base_address);
        self
    }

    /// Return the base address configured for `section`.
    pub fn section_base(&self, section: &str) -> u32 {
        self.section_bases
            .get(section)
            .copied()
            .unwrap_or(if section == ".text" {
                self.base_address
            } else {
                0
            })
    }
}

/// A named section in the output.
#[derive(Debug, Clone)]
pub struct Section {
    pub name: String,
    /// Address of the first byte of the section at runtime.
    pub base_address: u32,
    pub data: Vec<u8>,
}

/// A symbol (label) defined in the assembly.
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub section_index: usize,
    /// Offset of the symbol from the start of its section.
    pub offset: u32,
    pub global: bool,
}

/// Output of the assembler.
#[derive(Debug, Clone)]
pub struct AsmOutput {
    pub sections: Vec<Section>,
    pub symbols: Vec<Symbol>,
}

impl AsmOutput {
    /// Convenience: get the `.text` section bytes.
    pub fn text_bytes(&self) -> &[u8] {
        self.sections
            .iter()
            .find(|s| s.name == ".text")
            .map(|s| s.data.as_slice())
            .unwrap_or(&[])
    }

    /// Return the runtime address of a symbol, including its section's base address.
    pub fn symbol_address(&self, name: &str) -> Option<u32> {
        let symbol = self.symbols.iter().find(|s| s.name == name)?;
        let section = self.sections.get(symbol.section_index)?;
        Some(section.base_address.wrapping_add(symbol.offset))
    }
}

/// Assemble ARM source code into machine code.
pub fn assemble(code: &str, config: &AsmConfig) -> Result<AsmOutput, AsmError> {
    let tokens = lexer::tokenize(code)?;
    let statements = parser::parse(&tokens)?;
    encode::assemble(&statements, config)
}

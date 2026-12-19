use std::collections::HashMap;

use crate::arm::ast::*;
use crate::arm::lexer::{Token, TokenKind};
use crate::error::AsmError;

/// Upper bound on the statements `.rept` may expand to, so that a huge
/// repeat count is an error rather than exhausting memory.
const MAX_STATEMENTS: usize = 1 << 22;

pub fn parse(tokens: &[Token]) -> Result<Vec<Statement>, AsmError> {
    let mut parser = Parser {
        tokens,
        pos: 0,
        if_stack: Vec::new(),
        consts: HashMap::new(),
        ended: false,
        coprocessor_option: false,
        exclusive_double: false,
        explicit_zero_offset: false,
    };
    parser.parse_program()
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    /// Stack of `.if` condition states: true = emitting, false = skipping.
    if_stack: Vec<IfState>,
    /// Absolute values of `.equ`/`.set`/`=` symbols defined so far.  As in
    /// LLVM, a symbol defined earlier can be used where a constant is
    /// required, such as an immediate operand.
    consts: HashMap<String, i64>,
    /// Set by `.end`: the rest of the input is ignored.
    ended: bool,
    /// Parsing the operands of LDC or STC, whose `[Rn], {option}` is an operand.
    coprocessor_option: bool,
    exclusive_double: bool,
    explicit_zero_offset: bool,
}

/// State of a single `.if`/`.else`/`.endif` block.
#[derive(Clone, Copy)]
struct IfState {
    /// Whether the `.if` condition was true (the "then" branch should emit).
    condition: bool,
    /// Whether we're currently in the `.else` branch.
    in_else: bool,
}

impl<'a> Parser<'a> {
    fn cur(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.cur().kind
    }

    /// Returns true if we should emit code (all `.if` conditions on the stack are active).
    fn emitting(&self) -> bool {
        self.if_stack
            .iter()
            .all(|s| if s.in_else { !s.condition } else { s.condition })
    }

    fn line(&self) -> usize {
        self.cur().line
    }

    fn advance(&mut self) -> &Token {
        let t = &self.tokens[self.pos.min(self.tokens.len() - 1)];
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn expect(&mut self, kind: &TokenKind) -> Result<(), AsmError> {
        if std::mem::discriminant(self.peek_kind()) == std::mem::discriminant(kind) {
            self.advance();
            Ok(())
        } else {
            Err(AsmError::new(
                self.line(),
                format!(
                    "expected {}, got {}",
                    kind.describe(),
                    self.peek_kind().describe()
                ),
            ))
        }
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if std::mem::discriminant(self.peek_kind()) == std::mem::discriminant(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn at_end_of_statement(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Newline | TokenKind::Eof)
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek_kind(), TokenKind::Newline) {
            self.advance();
        }
    }

    fn parse_program(&mut self) -> Result<Vec<Statement>, AsmError> {
        let mut stmts = Vec::new();
        self.parse_block(usize::MAX, &mut stmts)?;

        if !self.if_stack.is_empty() {
            return Err(AsmError::new(self.line(), "unterminated .if block"));
        }

        Ok(stmts)
    }

    /// `.rept count` ... `.endr`: assemble the body `count` times.
    fn parse_rept(&mut self, stmts: &mut Vec<Statement>) -> Result<(), AsmError> {
        let line = self.line();
        self.advance(); // .rept
        let count = self.parse_number()?;
        let count = u32::try_from(count)
            .map_err(|_| AsmError::new(line, ".rept count must be non-negative"))?;
        if !self.at_end_of_statement() {
            return Err(AsmError::new(line, "unexpected token after .rept count"));
        }
        let body_start = self.pos;
        // Find the matching `.endr`, allowing nested `.rept` blocks.
        let mut depth = 0usize;
        let mut at_statement_start = true;
        let body_end = loop {
            match &self.tokens[self.pos.min(self.tokens.len() - 1)].kind {
                TokenKind::Eof => return Err(AsmError::new(line, ".rept without matching .endr")),
                TokenKind::Newline => at_statement_start = true,
                TokenKind::Ident(name) if at_statement_start => {
                    at_statement_start = false;
                    if name.eq_ignore_ascii_case(".rept") {
                        depth += 1;
                    } else if name.eq_ignore_ascii_case(".endr") {
                        if depth == 0 {
                            break self.pos;
                        }
                        depth -= 1;
                    }
                }
                _ => at_statement_start = false,
            }
            self.pos += 1;
        };
        for _ in 0..count {
            self.pos = body_start;
            self.parse_block(body_end, stmts)?;
            if stmts.len() > MAX_STATEMENTS {
                return Err(AsmError::new(
                    line,
                    format!(".rept expands to more than {MAX_STATEMENTS} statements"),
                ));
            }
        }
        self.pos = body_end + 1; // skip `.endr`
        Ok(())
    }

    /// Parse statements until token position `end` (exclusive) or the end of
    /// the input.
    fn parse_block(&mut self, end: usize, stmts: &mut Vec<Statement>) -> Result<(), AsmError> {
        loop {
            self.skip_newlines();
            if self.ended || self.pos >= end || matches!(self.peek_kind(), TokenKind::Eof) {
                break;
            }

            // Check for conditional assembly directives before anything else
            if let TokenKind::Ident(ref name) = self.peek_kind().clone() {
                match name.as_str() {
                    ".if" => {
                        self.advance();
                        let val = self.parse_number()?;
                        self.if_stack.push(IfState {
                            condition: val != 0,
                            in_else: false,
                        });
                        continue;
                    }
                    ".else" => {
                        let line = self.line();
                        self.advance();
                        let top = self
                            .if_stack
                            .last_mut()
                            .ok_or_else(|| AsmError::new(line, ".else without matching .if"))?;
                        if top.in_else {
                            return Err(AsmError::new(line, "duplicate .else"));
                        }
                        top.in_else = true;
                        continue;
                    }
                    ".endif" => {
                        self.advance();
                        if self.if_stack.pop().is_none() {
                            return Err(AsmError::new(self.line(), ".endif without matching .if"));
                        }
                        continue;
                    }
                    _ => {}
                }
            }

            if self.emitting() {
                if let TokenKind::Ident(name) = self.peek_kind()
                    && name.eq_ignore_ascii_case(".rept")
                {
                    self.parse_rept(stmts)?;
                    continue;
                }
                self.parse_line(stmts)?;
                if !self.at_end_of_statement() {
                    return Err(AsmError::new(
                        self.line(),
                        format!(
                            "unexpected {} at end of statement",
                            self.peek_kind().describe()
                        ),
                    ));
                }
            } else {
                // Skip this line
                while !self.at_end_of_statement() {
                    self.advance();
                }
            }
        }
        Ok(())
    }

    fn parse_line(&mut self, stmts: &mut Vec<Statement>) -> Result<(), AsmError> {
        // Labels: an identifier (possibly starting with `.`, as in `.Lloop`)
        // followed by a colon.  Several may share a line.
        while let TokenKind::Ident(ref name) = self.peek_kind().clone()
            && let Some(Token {
                kind: TokenKind::Colon,
                ..
            }) = self.tokens.get(self.pos + 1)
        {
            let label = name.clone();
            let line = self.line();
            self.advance(); // ident
            self.advance(); // colon
            stmts.push(Statement::Label(label, line));

            if self.at_end_of_statement() {
                return Ok(());
            }
        }

        // Assignment: `name = expr`, equivalent to `.set name, expr`.
        if let TokenKind::Ident(ref name) = self.peek_kind().clone()
            && let Some(Token {
                kind: TokenKind::Eq,
                ..
            }) = self.tokens.get(self.pos + 1)
        {
            let name = name.clone();
            let line = self.line();
            self.advance(); // ident
            self.advance(); // =
            let value = self.parse_full_expr()?;
            self.define_symbol(&name, &value);
            stmts.push(Statement::Directive(Directive::Equ(name, value), line));
            return Ok(());
        }

        // Check for numeric (local) label: number followed by colon
        if let TokenKind::Number(n) = *self.peek_kind()
            && let Some(Token {
                kind: TokenKind::Colon,
                ..
            }) = self.tokens.get(self.pos + 1)
        {
            let label = n.to_string();
            let line = self.line();
            self.advance(); // number
            self.advance(); // colon
            stmts.push(Statement::Label(label, line));

            if self.at_end_of_statement() {
                return Ok(());
            }
        }

        // Check for directive
        if let TokenKind::Ident(ref name) = self.peek_kind().clone()
            && name.starts_with('.')
        {
            let line = self.line();
            let dir = self.parse_directive()?;
            stmts.push(Statement::Directive(dir, line));
            return Ok(());
        }

        // Parse instruction
        if !self.at_end_of_statement() {
            let inst = self.parse_instruction()?;
            stmts.push(Statement::Instruction(inst));
        }

        Ok(())
    }

    fn parse_directive(&mut self) -> Result<Directive, AsmError> {
        let line = self.line();
        let name = match self.advance().kind.clone() {
            TokenKind::Ident(s) => s.to_ascii_lowercase(),
            _ => return Err(AsmError::new(line, "expected directive")),
        };

        match name.as_str() {
            ".text" => Ok(Directive::Section {
                name: ".text".into(),
                code: true,
            }),
            ".data" => Ok(Directive::Section {
                name: ".data".into(),
                code: false,
            }),
            ".bss" => Ok(Directive::Section {
                name: ".bss".into(),
                code: false,
            }),
            ".section" => {
                let name = self.parse_section_name()?;
                let mut flags = None;
                if self.eat(&TokenKind::Comma) {
                    flags = Some(String::from_utf8_lossy(&self.parse_string()?).into_owned());
                    // The section type and any further arguments do not
                    // affect the bytes produced.
                    self.skip_to_end_of_statement();
                }
                // As in LLVM, a section without explicit flags is code only
                // when its name says so.
                let code = match flags {
                    Some(flags) => flags.contains('x'),
                    None => name == ".text" || name.starts_with(".text."),
                };
                Ok(Directive::Section { name, code })
            }
            ".global" | ".globl" | ".weak" => {
                let mut names = vec![self.parse_ident()?];
                while self.eat(&TokenKind::Comma) {
                    names.push(self.parse_ident()?);
                }
                Ok(Directive::Global(names))
            }
            ".align" | ".p2align" | ".balign" => {
                let value = self.parse_number()?;
                let alignment = if name == ".balign" {
                    u32::try_from(value)
                        .ok()
                        .filter(|value| value.is_power_of_two())
                        .ok_or_else(|| AsmError::new(line, "alignment must be a power of 2"))?
                } else {
                    u32::try_from(value)
                        .ok()
                        .filter(|power| *power < 32)
                        .map(|power| 1u32 << power)
                        .ok_or_else(|| {
                            AsmError::new(line, "alignment power must be in the range 0..=31")
                        })?
                };
                let mut fill = None;
                let mut max_skip = None;
                if self.eat(&TokenKind::Comma) {
                    if !matches!(self.peek_kind(), TokenKind::Comma) {
                        fill = Some(self.parse_byte_value(".align fill")?);
                    }
                    if self.eat(&TokenKind::Comma) {
                        let max = self.parse_number()?;
                        max_skip = Some(u32::try_from(max).map_err(|_| {
                            AsmError::new(line, "alignment maximum must be non-negative")
                        })?);
                    }
                }
                Ok(Directive::Align {
                    alignment,
                    fill,
                    max_skip,
                })
            }
            ".word" | ".long" | ".4byte" | ".int" => Ok(Directive::Word(self.parse_expr_list()?)),
            ".short" | ".hword" | ".2byte" => Ok(Directive::Short(self.parse_expr_list()?)),
            ".byte" => Ok(Directive::Byte(self.parse_expr_list()?)),
            ".quad" | ".8byte" => Ok(Directive::Quad(self.parse_expr_list()?)),
            ".space" | ".skip" | ".zero" => {
                let size = self.parse_number()?;
                let size = u32::try_from(size).map_err(|_| {
                    AsmError::new(line, format!("{name} size must be non-negative"))
                })?;
                let fill = if self.eat(&TokenKind::Comma) {
                    self.parse_byte_value(&format!("{name} fill"))?
                } else {
                    0
                };
                Ok(Directive::Space(size, fill))
            }
            ".fill" => {
                let count = self.parse_number()?;
                let count = u32::try_from(count)
                    .map_err(|_| AsmError::new(line, ".fill count must be non-negative"))?;
                let mut size = 1;
                let mut value = 0;
                if self.eat(&TokenKind::Comma) {
                    let raw = self.parse_number()?;
                    // LLVM clamps sizes above 8 to 8.
                    size = u32::try_from(raw)
                        .map_err(|_| AsmError::new(line, ".fill size must be non-negative"))?
                        .min(8);
                    if self.eat(&TokenKind::Comma) {
                        value = self.parse_number()?;
                    }
                }
                Ok(Directive::Fill { count, size, value })
            }
            ".ascii" | ".asciz" | ".string" => {
                let terminate = name != ".ascii";
                let mut bytes = Vec::new();
                loop {
                    bytes.extend(self.parse_string()?);
                    if terminate {
                        bytes.push(0);
                    }
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                Ok(Directive::Bytes(bytes))
            }
            ".thumb" => Ok(Directive::Thumb),
            ".code16" | ".force_thumb" => Ok(Directive::CodeThumb),
            ".arm" => Ok(Directive::Arm),
            ".code32" => Ok(Directive::CodeArm),
            ".code" => match self.parse_number()? {
                16 => Ok(Directive::CodeThumb),
                32 => Ok(Directive::CodeArm),
                _ => Err(AsmError::new(line, ".code expects 16 or 32")),
            },
            ".syntax" => {
                let syntax = self.parse_ident()?;
                if syntax.eq_ignore_ascii_case("unified") {
                    Ok(Directive::Ignored)
                } else {
                    Err(AsmError::new(line, "only .syntax unified is supported"))
                }
            }
            ".equ" | ".set" => {
                let name = self.parse_ident()?;
                self.expect(&TokenKind::Comma)?;
                let val = self.parse_full_expr()?;
                self.define_symbol(&name, &val);
                Ok(Directive::Equ(name, val))
            }
            ".pool" | ".ltorg" => Ok(Directive::Pool),
            ".end" => {
                self.ended = true;
                Ok(Directive::Ignored)
            }
            // Directives that only affect symbol attributes, debug/unwind
            // information or object-file metadata, none of which is part of
            // the raw output.
            ".type" | ".size" | ".thumb_func" | ".fnstart" | ".fnend" | ".cantunwind"
            | ".personality" | ".personalityindex" | ".handlerdata" | ".save" | ".vsave"
            | ".setfp" | ".pad" | ".movsp" | ".unwind_raw" | ".ident" | ".file" | ".loc"
            | ".local" | ".hidden" | ".protected" | ".internal" | ".extern" | ".fpu" | ".cpu"
            | ".arch" | ".arch_extension" | ".object_arch" | ".eabi_attribute" | ".addrsig"
            | ".addrsig_sym" => {
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            _ if name.starts_with(".cfi_") => {
                self.skip_to_end_of_statement();
                Ok(Directive::Ignored)
            }
            _ => Err(AsmError::new(line, format!("unknown directive `{name}`"))),
        }
    }

    fn skip_to_end_of_statement(&mut self) {
        while !self.at_end_of_statement() {
            self.advance();
        }
    }

    /// A section name: a string, or the source text up to the next comma
    /// (names such as `.note.GNU-stack` contain characters that are not part
    /// of an identifier).
    fn parse_section_name(&mut self) -> Result<String, AsmError> {
        if let TokenKind::StringLit(bytes) = self.peek_kind().clone() {
            self.advance();
            return Ok(String::from_utf8_lossy(&bytes).into_owned());
        }
        let mut name = String::new();
        while !self.at_end_of_statement() && !matches!(self.peek_kind(), TokenKind::Comma) {
            match self.advance().kind.clone() {
                TokenKind::Ident(s) => name.push_str(&s),
                TokenKind::Number(n) => name.push_str(&n.to_string()),
                TokenKind::Minus => name.push('-'),
                other => {
                    return Err(AsmError::new(
                        self.line(),
                        format!("unexpected {} in section name", other.describe()),
                    ));
                }
            }
        }
        if name.is_empty() {
            return Err(AsmError::new(self.line(), "expected section name"));
        }
        Ok(name)
    }

    /// A constant that must fit in a byte (signed or unsigned).
    fn parse_byte_value(&mut self, what: &str) -> Result<u8, AsmError> {
        let line = self.line();
        let value = self.parse_number()?;
        if !(-128..=255).contains(&value) {
            return Err(AsmError::new(
                line,
                format!("{what} value {value} does not fit in a byte"),
            ));
        }
        Ok(value as u8)
    }

    /// Record a symbol assignment.  A constant value can be substituted into
    /// later expressions; a non-constant one hides any earlier constant.
    fn define_symbol(&mut self, name: &str, value: &Expr) {
        match value {
            Expr::Num(n) => {
                self.consts.insert(name.to_string(), *n);
            }
            _ => {
                self.consts.remove(name);
            }
        }
    }

    fn parse_instruction(&mut self) -> Result<Instruction, AsmError> {
        let line = self.line();
        let raw = match self.advance().kind.clone() {
            TokenKind::Ident(s) => s,
            _ => return Err(AsmError::new(line, "expected instruction mnemonic")),
        };

        let (raw, data_type) = split_data_type(&raw);
        let (mnemonic, condition, mut set_flags, wide, fp_size, vcvt_kind) =
            parse_mnemonic(&raw, line)?;
        check_data_type(mnemonic, fp_size, data_type, line)?;
        let narrow = raw.to_ascii_lowercase().ends_with(".n");
        if set_flags && !mnemonic.accepts_flag_suffix() {
            return Err(AsmError::new(
                line,
                format!(
                    "{}: there is no flag-setting form (`s` suffix)",
                    mnemonic.name()
                ),
            ));
        }

        // Special handling for IT blocks: parse T/E pattern and condition operand
        if mnemonic == Mnemonic::It {
            let upper = raw.to_ascii_uppercase();
            // Strip .W/.N suffix if present
            let main = if let Some(dot_pos) = upper.rfind('.') {
                &upper[..dot_pos]
            } else {
                upper.as_str()
            };
            let it_pattern = &main[2..]; // chars after "IT"

            // Parse the condition code (next token)
            let cond_str = match self.advance().kind.clone() {
                TokenKind::Ident(s) => s.to_ascii_uppercase(),
                _ => return Err(AsmError::new(line, "IT: expected condition code")),
            };
            let cond = Condition::from_str(&cond_str).ok_or_else(|| {
                AsmError::new(line, format!("IT: unknown condition '{cond_str}'"))
            })?;

            let firstcond = cond.bits();
            let n = it_pattern.len();
            let mut mask: u8 = 0;
            for (i, ch) in it_pattern.chars().enumerate() {
                let bit_pos = 3 - i;
                let bit = match ch {
                    'T' => firstcond & 1,
                    'E' => (firstcond & 1) ^ 1,
                    _ => return Err(AsmError::new(line, "IT: invalid then/else pattern")),
                };
                mask |= bit << bit_pos;
            }
            // Set terminator bit
            mask |= 1 << (3 - n);

            return Ok(Instruction {
                mnemonic,
                condition: Some(cond),
                set_flags: false,
                wide,
                narrow,
                writeback: false,
                operands: vec![Operand::Imm(mask as i64)],
                line,
                fp_size: None,
                vcvt_kind: None,
                explicit_zero_offset: false,
                data_type: None,
            });
        }

        // MRS Rd, sysreg  / MSR sysreg, Rn — special operand parsing
        if mnemonic == Mnemonic::Mrs {
            let rd = self.parse_reg()?;
            self.expect(&TokenKind::Comma)?;
            let sysm = self.parse_sysreg()?;
            return Ok(Instruction {
                mnemonic,
                condition,
                set_flags,
                wide,
                narrow,
                writeback: false,
                operands: vec![Operand::Reg(rd), Operand::SysReg(sysm)],
                line,
                fp_size,
                vcvt_kind,
                explicit_zero_offset: false,
                data_type: None,
            });
        }
        if mnemonic == Mnemonic::Msr {
            let sysm = self.parse_sysreg()?;
            self.expect(&TokenKind::Comma)?;
            // ARM state also writes a constant (`msr cpsr_c, #0x13`).
            let source = if self.eat(&TokenKind::Hash) {
                let value = self.parse_number()?;
                // `msr cpsr_c, #imm8, #rot`
                if self.peek_is_comma_hash() {
                    self.advance();
                    self.advance();
                    let rotation = self.parse_number()?;
                    if !(0..=255).contains(&value)
                        || !(0..=30).contains(&rotation)
                        || rotation % 2 != 0
                    {
                        return Err(AsmError::new(line, "MSR: bad immediate and rotation"));
                    }
                    Operand::RotImm(value as u8, rotation as u8)
                } else {
                    Operand::Imm(value)
                }
            } else {
                Operand::Reg(self.parse_reg()?)
            };
            return Ok(Instruction {
                mnemonic,
                condition,
                set_flags,
                wide,
                narrow,
                writeback: false,
                operands: vec![Operand::SysReg(sysm), source],
                line,
                fp_size,
                vcvt_kind,
                explicit_zero_offset: false,
                data_type: None,
            });
        }

        // VMRS / VMSR — special operand parsing
        if mnemonic == Mnemonic::Vmrs {
            // VMRS Rd, FPSCR  or  VMRS APSR_nzcv, FPSCR
            let first = self.parse_vfp_or_core_operand()?;
            self.expect(&TokenKind::Comma)?;
            let second = self.parse_vfp_or_core_operand()?;
            return Ok(Instruction {
                mnemonic,
                condition,
                set_flags,
                wide,
                narrow,
                writeback: false,
                operands: vec![first, second],
                line,
                fp_size,
                vcvt_kind,
                explicit_zero_offset: false,
                data_type: None,
            });
        }
        if mnemonic == Mnemonic::Vmsr {
            // VMSR FPSCR, Rn
            let first = self.parse_vfp_or_core_operand()?;
            self.expect(&TokenKind::Comma)?;
            let second = self.parse_vfp_or_core_operand()?;
            return Ok(Instruction {
                mnemonic,
                condition,
                set_flags,
                wide,
                narrow,
                writeback: false,
                operands: vec![first, second],
                line,
                fp_size,
                vcvt_kind,
                explicit_zero_offset: false,
                data_type: None,
            });
        }

        let mut operands = Vec::new();
        let mut writeback = false;
        let is_vfp = is_vfp_mnemonic(mnemonic);
        let coprocessor = is_coprocessor_mnemonic(mnemonic);
        self.coprocessor_option = matches!(
            mnemonic,
            Mnemonic::Ldc
                | Mnemonic::Ldcl
                | Mnemonic::Ldc2
                | Mnemonic::Ldc2l
                | Mnemonic::Stc
                | Mnemonic::Stcl
                | Mnemonic::Stc2
                | Mnemonic::Stc2l
        );
        self.exclusive_double = matches!(mnemonic, Mnemonic::Ldrexd | Mnemonic::Strexd);
        self.explicit_zero_offset = false;
        while !self.at_end_of_statement() {
            if !operands.is_empty() {
                self.expect(&TokenKind::Comma)?;
            }
            // The target of B and BL is always a symbol, even one spelled like
            // a register (`b sb`, `bl v1`).
            let op = if matches!(mnemonic, Mnemonic::B | Mnemonic::Bl)
                && matches!(self.peek_kind(), TokenKind::Ident(_))
            {
                Operand::Expr(self.parse_full_expr()?)
            } else if is_vfp {
                self.parse_vfp_operand()?
            } else {
                self.parse_operand()?
            };
            // Coprocessor and register names (`p15`, `c1`, `cr1`) are numbers.
            let op = if coprocessor {
                coprocessor_name(&op, mnemonic, operands.len(), line)?
            } else {
                op
            };
            operands.push(op);

            // Check for ! (writeback) after a register operand (for LDM/STM)
            if let Some(&Operand::Reg(_)) = operands.last()
                && matches!(self.peek_kind(), TokenKind::Bang)
            {
                // Only the base register of a block transfer takes `!`.
                if operands.len() != 1 || !accepts_base_writeback(mnemonic) {
                    return Err(AsmError::new(
                        line,
                        format!("{}: unexpected `!` after a register", mnemonic.name()),
                    ));
                }
                self.advance();
                writeback = true;
            }

            // `ldm Rn, {list}^`: the user-mode registers or an exception
            // return.  It travels in `set_flags`, which these never otherwise use.
            if matches!(operands.last(), Some(Operand::RegList(_)))
                && matches!(self.peek_kind(), TokenKind::Caret)
                && accepts_base_writeback(mnemonic)
                && !matches!(
                    mnemonic,
                    Mnemonic::Rfe
                        | Mnemonic::Rfeia
                        | Mnemonic::Rfeib
                        | Mnemonic::Rfeda
                        | Mnemonic::Rfedb
                        | Mnemonic::Srs
                        | Mnemonic::Srsia
                        | Mnemonic::Srsib
                        | Mnemonic::Srsda
                        | Mnemonic::Srsdb
                )
            {
                self.advance();
                set_flags = true;
            }

            // `srs #mode!` writes back to the banked SP.
            if matches!(self.peek_kind(), TokenKind::Bang)
                && operands.len() == 1
                && matches!(operands.last(), Some(Operand::Imm(_)))
                && matches!(
                    mnemonic,
                    Mnemonic::Srs
                        | Mnemonic::Srsia
                        | Mnemonic::Srsib
                        | Mnemonic::Srsda
                        | Mnemonic::Srsdb
                )
            {
                self.advance();
                writeback = true;
            }

            // Check for shift suffix on the last register operand
            if let Some(&Operand::Reg(reg)) = operands.last()
                && self.peek_is_comma_shift()
            {
                self.advance(); // consume comma
                let shifted = self.parse_shift(
                    reg,
                    is_extend(mnemonic),
                    matches!(mnemonic, Mnemonic::Ssat | Mnemonic::Usat),
                )?;
                *operands.last_mut().unwrap() = shifted;
            }
        }

        self.coprocessor_option = false;
        self.exclusive_double = false;
        // `mov r1, #imm8, #rot`: the two halves of a modified immediate.
        if matches!(
            mnemonic,
            Mnemonic::Mov
                | Mnemonic::Mvn
                | Mnemonic::Add
                | Mnemonic::Adc
                | Mnemonic::Sub
                | Mnemonic::Sbc
                | Mnemonic::Rsb
                | Mnemonic::Rsc
                | Mnemonic::And
                | Mnemonic::Orr
                | Mnemonic::Eor
                | Mnemonic::Bic
                | Mnemonic::Cmp
                | Mnemonic::Cmn
                | Mnemonic::Tst
                | Mnemonic::Teq
        ) && let [
            ..,
            Operand::Imm(value @ 0..=255),
            Operand::Imm(rotation @ 0..=30),
        ] = operands.as_slice()
            && rotation % 2 == 0
        {
            let rotated = Operand::RotImm(*value as u8, *rotation as u8);
            operands.truncate(operands.len() - 2);
            operands.push(rotated);
        }
        if let Some(max) = mnemonic.max_operands()
            && operands.len() > max
        {
            return Err(AsmError::new(
                line,
                format!("{}: too many operands", mnemonic.name()),
            ));
        }
        // `srs sp!, #mode` is `srs #mode!`; only SP can be named.
        if matches!(
            mnemonic,
            Mnemonic::Srs | Mnemonic::Srsia | Mnemonic::Srsib | Mnemonic::Srsda | Mnemonic::Srsdb
        ) && let [Operand::Reg(base), Operand::Imm(_)] = operands.as_slice()
        {
            if *base != 13 {
                return Err(AsmError::new(
                    line,
                    format!("{}: the base must be SP", mnemonic.name()),
                ));
            }
            operands.remove(0);
        }
        check_operand_forms(mnemonic, &operands, line)?;

        // As in LLVM, `pkhtb Rd, Rn, Rm` with no shift is `pkhbt Rd, Rm, Rn`.
        let mut mnemonic = mnemonic;
        if mnemonic == Mnemonic::Pkhtb
            && operands.len() == 3
            && !matches!(operands[2], Operand::Shifted(..))
        {
            mnemonic = Mnemonic::Pkhbt;
            operands.swap(1, 2);
        }

        Ok(Instruction {
            mnemonic,
            condition,
            set_flags,
            wide,
            narrow,
            writeback,
            operands,
            line,
            fp_size,
            vcvt_kind,
            explicit_zero_offset: self.explicit_zero_offset,
            data_type,
        })
    }

    fn peek_is_comma_hash(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Comma)
            && self
                .tokens
                .get(self.pos + 1)
                .is_some_and(|t| matches!(t.kind, TokenKind::Hash))
    }

    fn peek_is_comma_shift(&self) -> bool {
        if !matches!(self.peek_kind(), TokenKind::Comma) {
            return false;
        }
        if let Some(t) = self.tokens.get(self.pos + 1)
            && let TokenKind::Ident(ref s) = t.kind
        {
            return is_shift_type(s);
        }
        false
    }

    fn parse_shift(
        &mut self,
        reg: Reg,
        keep_ror_zero: bool,
        no_asr_zero: bool,
    ) -> Result<Operand, AsmError> {
        let shift_str = match self.advance().kind.clone() {
            TokenKind::Ident(s) => s,
            _ => return Err(AsmError::new(self.line(), "expected shift type")),
        };
        let shift_type = match shift_str.to_ascii_uppercase().as_str() {
            "LSL" => ShiftType::Lsl,
            "LSR" => ShiftType::Lsr,
            "ASR" => ShiftType::Asr,
            "ROR" => ShiftType::Ror,
            "RRX" => {
                return Ok(Operand::Shifted(
                    reg,
                    ShiftType::Rrx,
                    Box::new(Operand::Imm(0)),
                ));
            }
            _ => return Err(AsmError::new(self.line(), "unknown shift type")),
        };

        // Parse shift amount: #imm or register
        if self.eat(&TokenKind::Hash) {
            let line = self.line();
            let number = self.parse_number()?;
            // The extend instructions take `ror #0` (no rotation) as it is;
            // everywhere else it is a plain register.
            if keep_ror_zero && shift_type == ShiftType::Ror && number == 0 {
                return Ok(Operand::Shifted(
                    reg,
                    ShiftType::Ror,
                    Box::new(Operand::Imm(0)),
                ));
            }
            // SSAT and USAT have no `asr #0`: that field value means ASR #32.
            if no_asr_zero && shift_type == ShiftType::Asr && number == 0 {
                return Err(AsmError::new(
                    line,
                    "'asr' shift amount must be in range [1,32]",
                ));
            }
            let (shift_type, amount) = check_shift(shift_type, number, line)?;
            Ok(Operand::Shifted(
                reg,
                shift_type,
                Box::new(Operand::Imm(i64::from(amount))),
            ))
        } else {
            let amount_reg = self.parse_reg()?;
            Ok(Operand::Shifted(
                reg,
                shift_type,
                Box::new(Operand::Reg(amount_reg)),
            ))
        }
    }

    /// A memory offset immediate, which must fit in 32 bits.
    /// Parse an immediate memory offset.
    ///
    /// Like LLVM, `#-0` means "subtract zero" and is represented as
    /// `i32::MIN`, as is any negative multiple of 2^32 (LLVM keeps only the
    /// low 32 bits there) and -2^31 itself.  No offset field is anywhere near
    /// that wide, so every other out-of-range value is an error.
    fn parse_offset(&mut self) -> Result<i32, AsmError> {
        let line = self.line();
        let minus = *self.peek_kind() == TokenKind::Minus;
        let value = self.parse_number()?;
        if (minus && value == 0)
            || (value < 0 && (value == i64::from(i32::MIN) || value as i32 == 0))
        {
            return Ok(i32::MIN);
        }
        i32::try_from(value)
            .map_err(|_| AsmError::new(line, format!("memory offset {value} is out of range")))
    }

    fn parse_operand(&mut self) -> Result<Operand, AsmError> {
        match self.peek_kind().clone() {
            TokenKind::LBrace => self.parse_reglist(),
            TokenKind::LBracket => self.parse_memory(),
            TokenKind::Eq => {
                self.advance();
                let expr = self.parse_full_expr()?;
                Ok(Operand::Pool(expr))
            }
            TokenKind::Hash => {
                self.advance();
                let minus = *self.peek_kind() == TokenKind::Minus;
                let val = self.parse_number()?;
                Ok(Operand::Imm(if minus && val == 0 {
                    NEGATIVE_ZERO
                } else {
                    val
                }))
            }
            TokenKind::Minus => {
                self.advance();
                let val = self.parse_number()?;
                Ok(Operand::Imm(val.wrapping_neg()))
            }
            TokenKind::Ident(ref s) => {
                let s = s.clone();
                let upper = s.to_ascii_uppercase();
                // Check FP registers and special names
                if let Some(n) = parse_sreg(&upper) {
                    self.advance();
                    return Ok(Operand::SReg(n));
                }
                if let Some(n) = parse_dreg(&upper) {
                    self.advance();
                    return Ok(Operand::DReg(n));
                }
                if upper == "FPSCR" {
                    self.advance();
                    return Ok(Operand::Fpscr);
                }
                if upper == "APSR_NZCV" {
                    self.advance();
                    return Ok(Operand::ApsrNzcv);
                }
                if let Some(reg) = parse_register(&s) {
                    self.advance();
                    Ok(Operand::Reg(reg))
                } else {
                    let expr = self.parse_full_expr()?;
                    Ok(Operand::Expr(expr))
                }
            }
            TokenKind::Number(_) => {
                let expr = self.parse_full_expr()?;
                match expr {
                    Expr::Num(n) => Ok(Operand::Imm(n)),
                    _ => Ok(Operand::Expr(expr)),
                }
            }
            _ => Err(AsmError::new(
                self.line(),
                format!(
                    "unexpected token in operand: {}",
                    self.peek_kind().describe()
                ),
            )),
        }
    }

    fn parse_memory(&mut self) -> Result<Operand, AsmError> {
        self.expect(&TokenKind::LBracket)?;
        let base = self.parse_reg()?;

        if self.eat(&TokenKind::RBracket) {
            // [Rn]! or [Rn], post-index
            if self.eat(&TokenKind::Bang) {
                return Ok(Operand::Memory {
                    base,
                    offset: MemOffset::Imm(0),
                    pre_index: true,
                    writeback: true,
                });
            }
            // Check for post-index: [Rn], #imm or [Rn], Rm{, shift #amt}
            if self.eat(&TokenKind::Comma) {
                // `[Rn], {option}` of LDC and STC: an unindexed offset.
                if self.coprocessor_option && self.eat(&TokenKind::LBrace) {
                    let option = self.parse_number()?;
                    self.expect(&TokenKind::RBrace)?;
                    if !(0..=255).contains(&option) {
                        return Err(AsmError::new(
                            self.line(),
                            "coprocessor option must be 0..255",
                        ));
                    }
                    return Ok(Operand::Memory {
                        base,
                        offset: MemOffset::Imm(option as i32),
                        pre_index: false,
                        writeback: false,
                    });
                }
                let offset = if self.eat(&TokenKind::Hash) {
                    let val = self.parse_offset()?;
                    MemOffset::Imm(val)
                } else {
                    let neg = self.eat(&TokenKind::Minus);
                    // `+rm` is `rm`.
                    if !neg {
                        self.eat(&TokenKind::Plus);
                    }
                    let rm = self.parse_reg()?;
                    // Check for shift on register offset
                    if self.eat(&TokenKind::Comma) {
                        self.parse_register_shift(rm, neg)?
                    } else {
                        MemOffset::Reg(rm, neg)
                    }
                };
                return Ok(Operand::Memory {
                    base,
                    offset,
                    pre_index: false,
                    writeback: true,
                });
            }
            return Ok(Operand::Memory {
                base,
                offset: MemOffset::Imm(0),
                pre_index: true,
                writeback: false,
            });
        }

        self.expect(&TokenKind::Comma)?;

        let offset = if self.eat(&TokenKind::Hash) {
            let val = self.parse_offset()?;
            if val == 0 {
                self.explicit_zero_offset = true;
            }
            // LDREXD and STREXD take no offset at all, not even `#0`.
            if self.exclusive_double && (val == 0 || val == i32::MIN) {
                return Err(AsmError::new(
                    self.line(),
                    "exclusive loads and stores take no offset",
                ));
            }
            MemOffset::Imm(val)
        } else {
            let neg = self.eat(&TokenKind::Minus);
            if !neg {
                self.eat(&TokenKind::Plus);
            }
            let rm = self.parse_reg()?;
            // Check for shift on register offset
            if self.eat(&TokenKind::Comma) {
                self.parse_register_shift(rm, neg)?
            } else {
                MemOffset::Reg(rm, neg)
            }
        };

        self.expect(&TokenKind::RBracket)?;
        let writeback = self.eat(&TokenKind::Bang);

        Ok(Operand::Memory {
            base,
            offset,
            pre_index: true,
            writeback,
        })
    }

    /// The `, <shift> #<amount>` after the index register of a load or store
    /// (`RRX` takes no amount).
    fn parse_register_shift(&mut self, rm: Reg, neg: bool) -> Result<MemOffset, AsmError> {
        let shift_str = self.parse_ident()?;
        let shift_type = match shift_str.to_ascii_uppercase().as_str() {
            "LSL" => ShiftType::Lsl,
            "LSR" => ShiftType::Lsr,
            "ASR" => ShiftType::Asr,
            "ROR" => ShiftType::Ror,
            "RRX" => return Ok(MemOffset::RegShift(rm, ShiftType::Rrx, 0, neg)),
            _ => return Err(AsmError::new(self.line(), "expected shift type")),
        };
        self.eat(&TokenKind::Hash);
        let line = self.line();
        let (shift_type, amount) = check_shift(shift_type, self.parse_number()?, line)?;
        Ok(MemOffset::RegShift(rm, shift_type, amount, neg))
    }

    fn parse_reglist(&mut self) -> Result<Operand, AsmError> {
        self.expect(&TokenKind::LBrace)?;
        let mut mask: u16 = 0;

        loop {
            let reg = self.parse_reg()?;
            if self.eat(&TokenKind::Minus) {
                let end_reg = self.parse_reg()?;
                if end_reg < reg {
                    return Err(AsmError::new(self.line(), "bad range in register list"));
                }
                for r in reg..=end_reg {
                    mask |= 1 << r;
                }
            } else {
                mask |= 1 << reg;
            }

            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }

        self.expect(&TokenKind::RBrace)?;
        Ok(Operand::RegList(mask))
    }

    fn parse_reg(&mut self) -> Result<Reg, AsmError> {
        let line = self.line();
        match self.advance().kind.clone() {
            TokenKind::Ident(s) => parse_register(&s)
                .ok_or_else(|| AsmError::new(line, format!("expected register, got '{s}'"))),
            _ => Err(AsmError::new(line, "expected register")),
        }
    }

    fn parse_ident(&mut self) -> Result<String, AsmError> {
        match self.advance().kind.clone() {
            TokenKind::Ident(s) => Ok(s),
            _ => Err(AsmError::new(self.line(), "expected identifier")),
        }
    }

    fn parse_string(&mut self) -> Result<Vec<u8>, AsmError> {
        match self.advance().kind.clone() {
            TokenKind::StringLit(s) => Ok(s),
            _ => Err(AsmError::new(self.line(), "expected string literal")),
        }
    }

    fn parse_number(&mut self) -> Result<i64, AsmError> {
        let expr = self.parse_full_expr()?;
        match expr {
            Expr::Num(n) => Ok(n),
            _ => Err(AsmError::new(self.line(), "expected numeric constant")),
        }
    }

    /// Parse an expression with LLVM's GNU-style precedence, lowest first:
    /// `||`; `&&`; comparisons; `+ -`; `& | ^`; `* / % << >>`; unary
    /// `- + ~ !`.  Constant subexpressions are folded, and symbols defined
    /// earlier as constants are substituted.
    fn parse_full_expr(&mut self) -> Result<Expr, AsmError> {
        self.parse_binary_level(0)
    }

    fn parse_binary_level(&mut self, level: usize) -> Result<Expr, AsmError> {
        const LEVELS: usize = 6;
        if level == LEVELS {
            return self.parse_unary();
        }
        let mut left = self.parse_binary_level(level + 1)?;
        loop {
            let op = match (level, self.peek_kind()) {
                (0, TokenKind::OrOr) => BinaryOp::LogicalOr,
                (1, TokenKind::AndAnd) => BinaryOp::LogicalAnd,
                (2, TokenKind::EqEq) => BinaryOp::Eq,
                (2, TokenKind::NotEq) => BinaryOp::Ne,
                (2, TokenKind::Lt) => BinaryOp::Lt,
                (2, TokenKind::Gt) => BinaryOp::Gt,
                (2, TokenKind::Le) => BinaryOp::Le,
                (2, TokenKind::Ge) => BinaryOp::Ge,
                (3, TokenKind::Plus) => BinaryOp::Add,
                (3, TokenKind::Minus) => BinaryOp::Sub,
                (4, TokenKind::Amp) => BinaryOp::And,
                (4, TokenKind::Pipe) => BinaryOp::Or,
                (4, TokenKind::Caret) => BinaryOp::Xor,
                (5, TokenKind::Star) => BinaryOp::Mul,
                (5, TokenKind::Slash) => BinaryOp::Div,
                (5, TokenKind::Percent) => BinaryOp::Mod,
                (5, TokenKind::ShiftLeft) => BinaryOp::Shl,
                (5, TokenKind::ShiftRight) => BinaryOp::Shr,
                _ => break,
            };
            let line = self.line();
            self.advance();
            let right = self.parse_binary_level(level + 1)?;
            left = match (&left, &right) {
                (Expr::Num(a), Expr::Num(b)) => Expr::Num(
                    op.apply(*a, *b)
                        .map_err(|message| AsmError::new(line, message))?,
                ),
                _ => Expr::Binary(op, Box::new(left), Box::new(right)),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, AsmError> {
        let op = match self.peek_kind() {
            TokenKind::Minus => UnaryOp::Neg,
            TokenKind::Tilde => UnaryOp::Not,
            TokenKind::Bang => UnaryOp::LogicalNot,
            TokenKind::Plus => {
                self.advance();
                return self.parse_unary();
            }
            _ => return self.parse_atom(),
        };
        self.advance();
        let inner = self.parse_unary()?;
        Ok(match inner {
            Expr::Num(n) => Expr::Num(op.apply(n)),
            _ => Expr::Unary(op, Box::new(inner)),
        })
    }

    /// atom = Number | Ident | '(' expr ')'
    fn parse_atom(&mut self) -> Result<Expr, AsmError> {
        if self.eat(&TokenKind::LParen) {
            let expr = self.parse_full_expr()?;
            if !self.eat(&TokenKind::RParen) {
                return Err(AsmError::new(self.line(), "expected ')'"));
            }
            return Ok(expr);
        }
        match self.peek_kind().clone() {
            TokenKind::Number(n) => {
                // Check for local label reference: Number followed by Ident("f"/"b")
                if let Some(Token {
                    kind: TokenKind::Ident(dir),
                    ..
                }) = self.tokens.get(self.pos + 1)
                    && (dir == "f" || dir == "b")
                    && let Ok(number) = u32::try_from(n)
                {
                    let is_forward = dir == "f";
                    self.advance(); // number
                    self.advance(); // f/b
                    return Ok(Expr::LocalLabel(number, is_forward));
                }
                self.advance();
                Ok(Expr::Num(n))
            }
            TokenKind::Ident(ref s) => {
                let s = s.clone();
                self.advance();
                Ok(match self.consts.get(&s) {
                    Some(value) => Expr::Num(*value),
                    None => Expr::Symbol(s),
                })
            }
            other => Err(AsmError::new(
                self.line(),
                format!("expected number or symbol, got {}", other.describe()),
            )),
        }
    }

    /// Parse an operand that can be an FP register, core register, FP register list,
    /// memory, FP immediate, or label/expression. Used for VFP instructions.
    fn parse_vfp_operand(&mut self) -> Result<Operand, AsmError> {
        match self.peek_kind().clone() {
            TokenKind::LBrace => self.parse_fp_reglist(),
            TokenKind::LBracket => self.parse_memory(),
            TokenKind::Hash => {
                self.advance();
                // Try to parse as floating-point immediate: #1.0, #-0.5, etc.
                // After '#', we may see a Number followed by an Ident starting with '.'
                // (because the lexer treats '.0' as an ident), or just a plain integer.
                let neg = self.eat(&TokenKind::Minus);
                match self.peek_kind().clone() {
                    TokenKind::Float(value) => {
                        self.advance();
                        Ok(Operand::FpImm(if neg { -value } else { value }))
                    }
                    TokenKind::Number(int_part) => {
                        self.advance();
                        // Plain integer immediate
                        let val = if neg && int_part == 0 {
                            NEGATIVE_ZERO
                        } else if neg {
                            int_part.wrapping_neg()
                        } else {
                            int_part
                        };
                        Ok(Operand::Imm(val))
                    }
                    _ => {
                        let val = self.parse_number()?;
                        let val = if neg { val.wrapping_neg() } else { val };
                        Ok(Operand::Imm(val))
                    }
                }
            }
            TokenKind::Ident(ref s) => {
                let s = s.clone();
                let upper = s.to_ascii_uppercase();
                // FP registers
                if let Some(n) = parse_sreg(&upper) {
                    self.advance();
                    return Ok(Operand::SReg(n));
                }
                if let Some(n) = parse_dreg(&upper) {
                    self.advance();
                    // A lane: `d1[0]`.
                    if self.eat(&TokenKind::LBracket) {
                        let line = self.line();
                        let lane = self.parse_number()?;
                        self.expect(&TokenKind::RBracket)?;
                        let lane = u8::try_from(lane)
                            .ok()
                            .filter(|lane| *lane < 8)
                            .ok_or_else(|| AsmError::new(line, "lane index out of range"))?;
                        return Ok(Operand::DRegLane(n, lane));
                    }
                    return Ok(Operand::DReg(n));
                }
                // Special registers
                if upper == "FPSCR" {
                    self.advance();
                    return Ok(Operand::Fpscr);
                }
                if upper == "APSR_NZCV" {
                    self.advance();
                    return Ok(Operand::ApsrNzcv);
                }
                // Core registers
                if let Some(reg) = parse_register(&s) {
                    self.advance();
                    return Ok(Operand::Reg(reg));
                }
                // Label / expression
                let expr = self.parse_full_expr()?;
                Ok(Operand::Expr(expr))
            }
            TokenKind::Minus => {
                self.advance();
                let val = self.parse_number()?;
                Ok(Operand::Imm(val.wrapping_neg()))
            }
            TokenKind::Number(_) => {
                let expr = self.parse_full_expr()?;
                match expr {
                    Expr::Num(n) => Ok(Operand::Imm(n)),
                    _ => Ok(Operand::Expr(expr)),
                }
            }
            _ => Err(AsmError::new(
                self.line(),
                format!(
                    "unexpected token in VFP operand: {}",
                    self.peek_kind().describe()
                ),
            )),
        }
    }

    /// Parse an operand for VMRS/VMSR: can be APSR_nzcv, FPSCR, or a core register.
    fn parse_vfp_or_core_operand(&mut self) -> Result<Operand, AsmError> {
        let line = self.line();
        match self.peek_kind().clone() {
            TokenKind::Ident(ref s) => {
                let s = s.clone();
                let upper = s.to_ascii_uppercase();
                if upper == "FPSCR" {
                    self.advance();
                    Ok(Operand::Fpscr)
                } else if upper == "APSR_NZCV" {
                    self.advance();
                    Ok(Operand::ApsrNzcv)
                } else if let Some(selector) = match upper.as_str() {
                    "FPSID" => Some(0),
                    "MVFR1" => Some(6),
                    "MVFR0" => Some(7),
                    "FPEXC" => Some(8),
                    "FPINST" => Some(9),
                    "FPINST2" => Some(10),
                    _ => None,
                } {
                    // The other VFP system registers, by their selector.
                    self.advance();
                    Ok(Operand::SysReg(selector))
                } else if let Some(reg) = parse_register(&s) {
                    self.advance();
                    Ok(Operand::Reg(reg))
                } else {
                    Err(AsmError::new(
                        line,
                        format!("expected register, FPSCR, or APSR_nzcv, got '{s}'"),
                    ))
                }
            }
            _ => Err(AsmError::new(
                line,
                "expected register or special VFP operand",
            )),
        }
    }

    /// Parse an FP register list: {S0-S3} or {S0, S1, S2} or {D0-D3} etc.
    /// Only contiguous ranges are valid for VPUSH/VPOP.
    fn parse_fp_reglist(&mut self) -> Result<Operand, AsmError> {
        self.expect(&TokenKind::LBrace)?;
        let line = self.line();

        // One register or a range, all of the S or all of the D kind; the
        // items must be ascending and make up one contiguous run.
        let fp_register =
            |parser: &mut Self, double: Option<bool>| -> Result<(u8, bool), AsmError> {
                let TokenKind::Ident(name) = parser.peek_kind().clone() else {
                    return Err(AsmError::new(line, "expected FP register in register list"));
                };
                let upper = name.to_ascii_uppercase();
                let found = match double {
                    Some(true) => parse_dreg(&upper).map(|n| (n, true)),
                    Some(false) => parse_sreg(&upper).map(|n| (n, false)),
                    None => parse_sreg(&upper)
                        .map(|n| (n, false))
                        .or_else(|| parse_dreg(&upper).map(|n| (n, true))),
                };
                match found {
                    Some(register) => {
                        parser.advance();
                        Ok(register)
                    }
                    None if double.is_some() => {
                        Err(AsmError::new(line, "invalid register in register list"))
                    }
                    None => Err(AsmError::new(line, "expected FP register in register list")),
                }
            };
        let (first_reg, is_double) = fp_register(self, None)?;
        let mut end = first_reg;
        let mut item_start = first_reg;
        loop {
            if self.eat(&TokenKind::Minus) {
                let (range_end, _) = fp_register(self, Some(is_double))?;
                if range_end < item_start {
                    return Err(AsmError::new(line, "bad range in register list"));
                }
                end = range_end;
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
            let (next, _) = fp_register(self, Some(is_double))?;
            if next <= end {
                return Err(AsmError::new(line, "register list not in ascending order"));
            }
            if next != end + 1 {
                return Err(AsmError::new(line, "non-contiguous register range"));
            }
            item_start = next;
            end = next;
        }
        self.expect(&TokenKind::RBrace)?;
        Ok(Operand::FpRegList {
            start: first_reg,
            count: end - first_reg + 1,
            double: is_double,
        })
    }

    /// Parse a system register name.
    ///
    /// Encoding for M-profile registers: raw SYSm value (0..20).
    /// Encoding for A-profile CPSR/SPSR: bit 7 set, bit 4 = R (1=SPSR),
    /// bits 3:0 = field mask (c=1, x=2, s=4, f=8).
    fn parse_sysreg(&mut self) -> Result<u8, AsmError> {
        let name = self.parse_ident()?;
        let upper = name.to_ascii_uppercase();
        // Consume optional _suffix (e.g. APSR_nzcvq)
        let full = upper.clone();
        while self.eat(&TokenKind::Ident("_".into())) || {
            // check for underscore-prefixed token (lexer may split at _)
            false
        } {
            // shouldn't normally happen since _ is part of ident
        }

        // A-profile CPSR/SPSR with optional field mask suffix
        if let Some(code) = parse_cpsr_spsr(&full) {
            return Ok(code);
        }

        // The APSR spellings of CPSR_s and CPSR_fs (the DSP extension's
        // GE flags, with and without the arithmetic flags).
        match full.as_str() {
            "APSR_G" => return Ok(0x84),
            "APSR_NZCVQG" => return Ok(0x8C),
            _ => {}
        }

        // M-profile system registers
        let code = match full.as_str() {
            "APSR" | "APSR_NZCVQ" => 0,
            "IAPSR" => 1,
            "EAPSR" => 2,
            "XPSR" => 3,
            "IPSR" => 5,
            "EPSR" => 6,
            "IEPSR" => 7,
            "MSP" => 8,
            "PSP" => 9,
            "PRIMASK" => 16,
            "BASEPRI" => 17,
            "BASEPRI_MAX" => 18,
            "FAULTMASK" => 19,
            "CONTROL" => 20,
            _ => {
                return Err(AsmError::new(
                    self.line(),
                    format!("unknown system register: {name}"),
                ));
            }
        };
        Ok(code)
    }

    fn parse_expr_list(&mut self) -> Result<Vec<Expr>, AsmError> {
        let mut vals = vec![self.parse_full_expr()?];
        while self.eat(&TokenKind::Comma) {
            vals.push(self.parse_full_expr()?);
        }
        Ok(vals)
    }
}

fn parse_register(s: &str) -> Option<Reg> {
    match s.to_ascii_uppercase().as_str() {
        // The AAPCS names: argument registers a1-a4, variable registers v1-v8,
        // and the static base `sb` and stack limit `sl`.
        "R0" | "A1" => Some(0),
        "R1" | "A2" => Some(1),
        "R2" | "A3" => Some(2),
        "R3" | "A4" => Some(3),
        "R4" | "V1" => Some(4),
        "R5" | "V2" => Some(5),
        "R6" | "V3" => Some(6),
        "R7" | "V4" => Some(7),
        "R8" | "V5" => Some(8),
        "R9" | "V6" | "SB" => Some(9),
        "R10" | "V7" | "SL" => Some(10),
        "R11" | "V8" | "FP" => Some(11),
        "R12" | "IP" => Some(12),
        "R13" | "SP" => Some(13),
        "R14" | "LR" => Some(14),
        "R15" | "PC" => Some(15),
        _ => None,
    }
}

/// The sign- and zero-extend instructions, whose rotation is `ror #n`.
fn is_extend(mnemonic: Mnemonic) -> bool {
    use Mnemonic::*;
    matches!(
        mnemonic,
        Sxth | Sxtb
            | Uxth
            | Uxtb
            | Sxtb16
            | Uxtb16
            | Sxtah
            | Sxtab
            | Uxtah
            | Uxtab
            | Sxtab16
            | Uxtab16
    )
}

/// Mnemonics whose first register operand can carry a `!` (write-back).
fn accepts_base_writeback(mnemonic: Mnemonic) -> bool {
    use Mnemonic::*;
    matches!(
        mnemonic,
        Rfe | Rfeia
            | Rfeib
            | Rfeda
            | Rfedb
            | Srs
            | Srsia
            | Srsib
            | Srsda
            | Srsdb
            | Ldm
            | Ldmia
            | Ldmfd
            | Ldmib
            | Ldmda
            | Ldmdb
            | Ldmea
            | Stm
            | Stmia
            | Stmea
            | Stmib
            | Stmda
            | Stmdb
            | Stmfd
            | Vldm
            | Vldmdb
            | Vstm
            | Vstmdb
            | Fldmiax
            | Fldmdbx
            | Fstmiax
            | Fstmdbx
    )
}

fn is_shift_type(s: &str) -> bool {
    matches!(
        s.to_ascii_uppercase().as_str(),
        "LSL" | "LSR" | "ASR" | "ROR" | "RRX"
    )
}

/// Parsed VFP type suffix information.
struct FpSuffix {
    fp_size: Option<FpSize>,
    vcvt_kind: Option<VcvtKind>,
}

/// Try to parse VFP type suffixes from a dot-separated tail string.
/// `tail` is the portion after the mnemonic base, e.g. ".F32" or ".F32.S32".
fn parse_fp_suffix(tail: &str) -> Option<FpSuffix> {
    // Split on dots (tail starts with '.', so first element is empty)
    let parts: Vec<&str> = tail.split('.').filter(|s| !s.is_empty()).collect();
    match parts.len() {
        1 => match parts[0] {
            "F32" => Some(FpSuffix {
                fp_size: Some(FpSize::F32),
                vcvt_kind: None,
            }),
            "F64" => Some(FpSuffix {
                fp_size: Some(FpSize::F64),
                vcvt_kind: None,
            }),
            _ => None,
        },
        2 => {
            // Double suffix for VCVT: .F32.S32, .F64.F32, etc.
            let kind = match (parts[0], parts[1]) {
                ("F32", "F64") => VcvtKind::F32ToF64,
                ("F64", "F32") => VcvtKind::F64ToF32,
                ("F32", "S32") => VcvtKind::F32ToS32,
                ("F32", "U32") => VcvtKind::F32ToU32,
                ("F64", "S32") => VcvtKind::F64ToS32,
                ("F64", "U32") => VcvtKind::F64ToU32,
                ("S32", "F32") => VcvtKind::S32ToF32,
                ("U32", "F32") => VcvtKind::U32ToF32,
                ("S32", "F64") => VcvtKind::S32ToF64,
                ("U32", "F64") => VcvtKind::U32ToF64,
                ("F32", "S16") => VcvtKind::F32ToS16,
                ("F32", "U16") => VcvtKind::F32ToU16,
                ("F64", "S16") => VcvtKind::F64ToS16,
                ("F64", "U16") => VcvtKind::F64ToU16,
                ("S16", "F32") => VcvtKind::S16ToF32,
                ("U16", "F32") => VcvtKind::U16ToF32,
                ("S16", "F64") => VcvtKind::S16ToF64,
                ("U16", "F64") => VcvtKind::U16ToF64,
                ("F32", "F16") => VcvtKind::F32ToF16,
                ("F16", "F32") => VcvtKind::F16ToF32,
                _ => return None,
            };
            // For double suffixes, fp_size is derived from the destination type (first suffix)
            let fp_size = match parts[0] {
                "F32" | "S32" | "U32" | "S16" | "U16" | "F16" => Some(FpSize::F32),
                "F64" => Some(FpSize::F64),
                _ => None,
            };
            Some(FpSuffix {
                fp_size,
                vcvt_kind: Some(kind),
            })
        }
        _ => None,
    }
}

/// Split a trailing data type (`.32`, `.s16`, `.u8`, `.i32`, ...) off a
/// mnemonic.  `.f32` and `.f64` are not split off: they are the floating-point
/// suffixes `parse_mnemonic` knows.
fn split_data_type(raw: &str) -> (String, Option<DataType>) {
    let Some(dot) = raw.find('.') else {
        return (raw.to_string(), None);
    };
    let tail = raw[dot + 1..].to_ascii_uppercase();
    if tail.contains('.') {
        return (raw.to_string(), None);
    }
    let (class, digits) = match tail.chars().next() {
        Some(c @ ('I' | 'S' | 'U' | 'F' | 'P')) => (Some(c), &tail[1..]),
        _ => (None, tail.as_str()),
    };
    let bits = match digits {
        "8" => 8,
        "16" => 16,
        "32" => 32,
        "64" => 64,
        _ => return (raw.to_string(), None),
    };
    if class == Some('F') && matches!(bits, 32 | 64) {
        return (raw.to_string(), None);
    }
    (raw[..dot].to_string(), Some(DataType { class, bits }))
}

/// Where a data type suffix is allowed: the VFP loads and stores, whose size
/// is part of the name, and VMOV between a core register and a D register
/// lane.
fn check_data_type(
    mnemonic: Mnemonic,
    fp_size: Option<FpSize>,
    data_type: Option<DataType>,
    line: usize,
) -> Result<(), AsmError> {
    use Mnemonic::*;
    if matches!(mnemonic, Fldmiax | Fldmdbx | Fstmiax | Fstmdbx)
        && (data_type.is_some() || fp_size.is_some())
    {
        return Err(AsmError::new(
            line,
            format!("{}: no data type suffix is allowed", mnemonic.name()),
        ));
    }
    let Some(data_type) = data_type else {
        return Ok(());
    };
    let allowed = match mnemonic {
        Vldr | Vstr => matches!(data_type.bits, 32 | 64) && data_type.class != Some('P'),
        Vldm | Vldmdb | Vstm | Vstmdb | Vpush | Vpop => data_type.class != Some('F'),
        Vmov => true,
        _ => false,
    };
    if allowed {
        Ok(())
    } else {
        Err(AsmError::new(
            line,
            format!("{}: invalid data type suffix", mnemonic.name()),
        ))
    }
}

type ParsedMnemonic = (
    Mnemonic,
    Option<Condition>,
    bool,
    bool,
    Option<FpSize>,
    Option<VcvtKind>,
);

fn parse_mnemonic(raw: &str, line: usize) -> Result<ParsedMnemonic, AsmError> {
    let upper = raw.to_ascii_uppercase();

    // Split width suffix (.W, .N) — but only if not a VFP suffix.
    // VFP suffixes like .F32, .F64, .F32.S32 are handled separately.
    // Strategy: find the first dot. Everything before it is the "main" part
    // (which may contain condition codes etc). Everything from the first dot
    // onward is the suffix (.W, .N, .F32, .F64, .F32.S32, etc).
    let (main, wide, fp_size, vcvt_kind) = if let Some(dot_pos) = upper.find('.') {
        let tail = &upper[dot_pos..]; // e.g. ".F32" or ".F32.S32" or ".W"
        let base = &upper[..dot_pos];
        match tail {
            ".W" => (base, true, None, None),
            ".N" => (base, false, None, None),
            _ => {
                if let Some(fps) = parse_fp_suffix(tail) {
                    (base, false, fps.fp_size, fps.vcvt_kind)
                } else {
                    return Err(AsmError::new(line, format!("unknown suffix: {tail}")));
                }
            }
        }
    } else {
        (upper.as_str(), false, None, None)
    };

    // Special case: IT block (IT, ITE, ITT, ITTE, ITET, etc.)
    // The T/E pattern is part of the mnemonic, not condition codes.
    if main.len() >= 2 && main.starts_with("IT") {
        let suffix = &main[2..];
        if suffix.is_empty() || (suffix.len() <= 3 && suffix.chars().all(|c| c == 'T' || c == 'E'))
        {
            return Ok((Mnemonic::It, None, false, wide, fp_size, vcvt_kind));
        }
    }

    // Try: base + cond
    if main.len() >= 3 {
        let cond_str = &main[main.len() - 2..];
        if let Some(cond) = Condition::from_str(cond_str) {
            let base = &main[..main.len() - 2];
            if let Some(mnemonic) = lookup_mnemonic(base) {
                return Ok((mnemonic, Some(cond), false, wide, fp_size, vcvt_kind));
            }
            // Unified syntax: base + S + cond (e.g. ANDSEQ)
            if let Some(without_s) = base.strip_suffix('S')
                && let Some(mnemonic) = lookup_mnemonic(without_s)
            {
                return Ok((mnemonic, Some(cond), true, wide, fp_size, vcvt_kind));
            }
        }
    }

    // Try: base + S
    if main.len() >= 2 && main.ends_with('S') {
        let base = &main[..main.len() - 1];
        if let Some(mnemonic) = lookup_mnemonic(base) {
            return Ok((mnemonic, None, true, wide, fp_size, vcvt_kind));
        }
    }

    // Try: just base
    if let Some(mnemonic) = lookup_mnemonic(main) {
        return Ok((mnemonic, None, false, wide, fp_size, vcvt_kind));
    }

    Err(AsmError::new(line, format!("unknown instruction: {raw}")))
}

fn lookup_mnemonic(s: &str) -> Option<Mnemonic> {
    MNEMONICS
        .iter()
        .find(|(name, _)| *name == s)
        .map(|(_, m)| *m)
}

/// Parse a single-precision register name (S0-S31). Input must be uppercase.
fn parse_sreg(s: &str) -> Option<u8> {
    if s.starts_with('S') && s.len() >= 2 {
        let num: u8 = s[1..].parse().ok()?;
        if num <= 31 {
            return Some(num);
        }
    }
    None
}

/// Parse a double-precision register name (D0-D31). Input must be uppercase.
fn parse_dreg(s: &str) -> Option<u8> {
    if s.starts_with('D') && s.len() >= 2 {
        let num: u8 = s[1..].parse().ok()?;
        if num <= 31 {
            return Some(num);
        }
    }
    None
}

/// Check an immediate shift amount as LLVM does: LSL takes 0..=31, LSR and
/// ASR 1..=32, ROR 1..=31.  LSR, ASR or ROR by 0 is no shift (LSL #0).
fn check_shift(shift: ShiftType, amount: i64, line: usize) -> Result<(ShiftType, u8), AsmError> {
    let range = match shift {
        ShiftType::Lsl => 0..=31,
        ShiftType::Lsr | ShiftType::Asr => 0..=32,
        ShiftType::Ror => 0..=31,
        ShiftType::Rrx => 0..=0,
    };
    if !range.contains(&amount) {
        return Err(AsmError::new(
            line,
            format!("immediate shift value {amount} is out of range"),
        ));
    }
    if amount == 0 && shift != ShiftType::Rrx {
        return Ok((ShiftType::Lsl, 0));
    }
    Ok((shift, amount as u8))
}

/// Parse A-profile CPSR/SPSR with optional field mask suffix.
/// Returns encoded u8: bit 7 set (A-profile), bit 4 = R (1=SPSR),
/// bits 3:0 = field mask (c=1, x=2, s=4, f=8).
fn parse_cpsr_spsr(name: &str) -> Option<u8> {
    let (base, rest) = if let Some(suffix) = name.strip_prefix("CPSR") {
        (0x80u8, suffix) // R=0
    } else {
        let suffix = name.strip_prefix("SPSR")?;
        (0x90u8, suffix) // R=1
    };

    if rest.is_empty() {
        // Bare CPSR/SPSR: MRS reads all of it; MSR writes the control and
        // flags fields (bit 5 marks the bare name).
        return Some(base | 0x20 | 0x0F);
    }

    // Must have underscore then field letters: _f, _fs, _cxsf, etc.
    let fields = rest.strip_prefix('_')?;
    if fields.is_empty() {
        return None;
    }
    let mut mask = 0u8;
    for ch in fields.chars() {
        match ch {
            'C' => mask |= 1, // control
            'X' => mask |= 2, // extension
            'S' => mask |= 4, // status
            'F' => mask |= 8, // flags
            _ => return None,
        }
    }
    Some(base | mask)
}

/// Whether a mnemonic is a coprocessor instruction.
fn is_coprocessor_mnemonic(m: Mnemonic) -> bool {
    use Mnemonic::*;
    matches!(
        m,
        Mcr | Mcr2
            | Mrc
            | Mrc2
            | Mcrr
            | Mcrr2
            | Mrrc
            | Mrrc2
            | Cdp
            | Cdp2
            | Ldc
            | Ldcl
            | Ldc2
            | Ldc2l
            | Stc
            | Stcl
            | Stc2
            | Stc2l
    )
}

/// What a coprocessor instruction wants at an operand position.
#[derive(PartialEq)]
enum CoprocessorOperand {
    /// A coprocessor name, `p0`-`p15`.
    Coprocessor,
    /// A coprocessor register name, `c0`-`c15` or `cr0`-`cr15`.
    Register,
    /// Anything else (an opcode, a core register, an address).
    Other,
}

fn coprocessor_operand_kind(mnemonic: Mnemonic, index: usize) -> CoprocessorOperand {
    use CoprocessorOperand::*;
    use Mnemonic::*;
    match (mnemonic, index) {
        (_, 0) => Coprocessor,
        (Mcr | Mcr2 | Mrc | Mrc2, 3 | 4) => Register,
        (Mcrr | Mcrr2 | Mrrc | Mrrc2, 4) => Register,
        (Cdp | Cdp2, 2..=4) => Register,
        (Ldc | Ldcl | Ldc2 | Ldc2l | Stc | Stcl | Stc2 | Stc2l, 1) => Register,
        _ => Other,
    }
}

/// `p0`-`p15` and `c0`-`c15` (or `cr0`-`cr15`) as plain numbers, in the
/// places that call for one.
fn coprocessor_name(
    operand: &Operand,
    mnemonic: Mnemonic,
    index: usize,
    line: usize,
) -> Result<Operand, AsmError> {
    let kind = coprocessor_operand_kind(mnemonic, index);
    let name = match operand {
        Operand::Expr(Expr::Symbol(name)) => Some(name),
        _ => None,
    };
    if kind == CoprocessorOperand::Other {
        return match name {
            Some(name) if parse_register(name).is_none() => Err(AsmError::new(
                line,
                format!("{}: unexpected name {name}", mnemonic.name()),
            )),
            _ => Ok(operand.clone()),
        };
    }
    let Some(name) = name else {
        return Err(AsmError::new(
            line,
            format!(
                "{}: expected a {} name",
                mnemonic.name(),
                if kind == CoprocessorOperand::Coprocessor {
                    "coprocessor (p0-p15)"
                } else {
                    "coprocessor register (c0-c15)"
                }
            ),
        ));
    };
    let lower = name.to_ascii_lowercase();
    let digits = if kind == CoprocessorOperand::Coprocessor {
        lower.strip_prefix('p')
    } else {
        lower.strip_prefix("cr").or_else(|| lower.strip_prefix('c'))
    };
    match digits.and_then(|d| d.parse::<u8>().ok()) {
        Some(number) if number <= 15 => Ok(Operand::Imm(i64::from(number))),
        _ => Err(AsmError::new(
            line,
            format!("invalid coprocessor or register name: {name}"),
        )),
    }
}

/// Whether a mnemonic is a VFP instruction (uses FP register operands).
fn is_vfp_mnemonic(m: Mnemonic) -> bool {
    matches!(
        m,
        Mnemonic::Vadd
            | Mnemonic::Vsub
            | Mnemonic::Vmul
            | Mnemonic::Vdiv
            | Mnemonic::Vmla
            | Mnemonic::Vmls
            | Mnemonic::Vnmla
            | Mnemonic::Vnmls
            | Mnemonic::Vnmul
            | Mnemonic::Vfma
            | Mnemonic::Vfms
            | Mnemonic::Vfnma
            | Mnemonic::Vfnms
            | Mnemonic::Vsqrt
            | Mnemonic::Vabs
            | Mnemonic::Vneg
            | Mnemonic::Vmov
            | Mnemonic::Vcmp
            | Mnemonic::Vcmpe
            | Mnemonic::Vcvt
            | Mnemonic::Vcvtr
            | Mnemonic::Vldr
            | Mnemonic::Vstr
            | Mnemonic::Vpush
            | Mnemonic::Vpop
            | Mnemonic::Vcvtb
            | Mnemonic::Vcvtt
            | Mnemonic::Vldm
            | Mnemonic::Vldmdb
            | Mnemonic::Vstm
            | Mnemonic::Vstmdb
            | Mnemonic::Fldmiax
            | Mnemonic::Fldmdbx
            | Mnemonic::Fstmiax
            | Mnemonic::Fstmdbx
    )
}

/// Operand shapes that no form of `mnemonic` accepts, which LLVM rejects but
/// the encoders would otherwise silently reinterpret or ignore.
fn check_operand_forms(
    mnemonic: Mnemonic,
    operands: &[Operand],
    line: usize,
) -> Result<(), AsmError> {
    use Mnemonic::*;
    let name = mnemonic.name();
    let error = |message: &str| Err(AsmError::new(line, format!("{name}: {message}")));
    match mnemonic {
        // The two destination halves of a long multiply must differ.
        Umull | Smull | Umlal | Smlal | Umaal | Smlalbb | Smlalbt | Smlaltb | Smlaltt | Smlald
        | Smlaldx | Smlsld | Smlsldx => {
            if let [Operand::Reg(lo), Operand::Reg(hi), ..] = operands
                && lo == hi
            {
                return error("RdLo and RdHi must be different registers");
            }
        }
        // PKHBT shifts left and PKHTB shifts right (by 1 to 32).
        Pkhbt | Pkhtb => {
            if let Some(Operand::Shifted(_, shift, amount)) = operands.get(2) {
                let wanted = if mnemonic == Pkhbt {
                    ShiftType::Lsl
                } else {
                    ShiftType::Asr
                };
                let zero = matches!(**amount, Operand::Imm(0));
                if *shift != wanted || (mnemonic == Pkhtb && zero) {
                    return error("invalid shift");
                }
            }
        }
        // Only LDR has the `=constant` pseudo-instruction form.
        _ if mnemonic != Ldr && operands.iter().any(|o| matches!(o, Operand::Pool(_))) => {
            return error("`=value` operands are only valid on LDR");
        }
        // The shifted register of a shift instruction must be a register.
        Lsl | Lsr | Asr | Ror => {
            if let [_, source, _] = operands
                && !matches!(source, Operand::Reg(_))
            {
                return error("the register to shift must be a register");
            }
        }
        // These accept [Rn] only, never a post-indexed or written-back form.
        Ldrex | Ldrexb | Ldrexh | Ldrexd | Strex | Strexb | Strexh | Strexd | Pld | Pldw | Pli => {
            for operand in operands {
                if let Operand::Memory {
                    pre_index,
                    writeback,
                    ..
                } = operand
                    && (!pre_index || *writeback)
                {
                    return error("post-indexed and written-back addressing is not allowed");
                }
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arm::lexer::tokenize;

    fn parse_one(src: &str) -> Instruction {
        let tokens = tokenize(src).unwrap();
        let stmts = parse(&tokens).unwrap();
        match stmts.into_iter().next().unwrap() {
            Statement::Instruction(inst) => inst,
            other => panic!("expected instruction, got {:?}", other),
        }
    }

    #[test]
    fn vfp_vadd_f32() {
        let inst = parse_one("VADD.F32 S0, S1, S2\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vadd);
        assert_eq!(inst.fp_size, Some(FpSize::F32));
        assert_eq!(
            inst.operands,
            vec![Operand::SReg(0), Operand::SReg(1), Operand::SReg(2)]
        );
    }

    #[test]
    fn vfp_vadd_f64() {
        let inst = parse_one("VADD.F64 D0, D1, D2\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vadd);
        assert_eq!(inst.fp_size, Some(FpSize::F64));
        assert_eq!(
            inst.operands,
            vec![Operand::DReg(0), Operand::DReg(1), Operand::DReg(2)]
        );
    }

    #[test]
    fn vfp_conditional() {
        let inst = parse_one("VADDNE.F64 D0, D1, D2\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vadd);
        assert_eq!(inst.condition, Some(Condition::Ne));
        assert_eq!(inst.fp_size, Some(FpSize::F64));
    }

    #[test]
    fn vfp_vcvt_double_suffix() {
        let inst = parse_one("VCVT.F32.S32 S0, S1\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vcvt);
        assert_eq!(inst.vcvt_kind, Some(VcvtKind::F32ToS32));

        let inst = parse_one("VCVT.S32.F64 S0, D1\n");
        assert_eq!(inst.vcvt_kind, Some(VcvtKind::S32ToF64));

        let inst = parse_one("VCVT.F64.F32 D0, S1\n");
        assert_eq!(inst.vcvt_kind, Some(VcvtKind::F64ToF32));
    }

    #[test]
    fn vfp_vpush_range() {
        let inst = parse_one("VPUSH {S0-S3}\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vpush);
        assert_eq!(
            inst.operands,
            vec![Operand::FpRegList {
                start: 0,
                count: 4,
                double: false
            }]
        );
    }

    #[test]
    fn vfp_vpop_dregs() {
        let inst = parse_one("VPOP {D4-D7}\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vpop);
        assert_eq!(
            inst.operands,
            vec![Operand::FpRegList {
                start: 4,
                count: 4,
                double: true
            }]
        );
    }

    #[test]
    fn vfp_vpush_comma_list() {
        let inst = parse_one("VPUSH {S0, S1, S2}\n");
        assert_eq!(
            inst.operands,
            vec![Operand::FpRegList {
                start: 0,
                count: 3,
                double: false
            }]
        );
    }

    #[test]
    fn vfp_vmrs_apsr() {
        let inst = parse_one("VMRS APSR_nzcv, FPSCR\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vmrs);
        assert_eq!(inst.operands, vec![Operand::ApsrNzcv, Operand::Fpscr]);
    }

    #[test]
    fn vfp_vmrs_reg() {
        let inst = parse_one("VMRS R0, FPSCR\n");
        assert_eq!(inst.operands[0], Operand::Reg(0));
        assert_eq!(inst.operands[1], Operand::Fpscr);
    }

    #[test]
    fn vfp_vmsr() {
        let inst = parse_one("VMSR FPSCR, R0\n");
        assert_eq!(inst.operands[0], Operand::Fpscr);
        assert_eq!(inst.operands[1], Operand::Reg(0));
    }

    #[test]
    fn vfp_vldr_memory() {
        let inst = parse_one("VLDR S0, [R1, #8]\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vldr);
        assert_eq!(inst.operands[0], Operand::SReg(0));
        assert!(matches!(inst.operands[1], Operand::Memory { .. }));
    }

    #[test]
    fn vfp_vmov_fp_imm() {
        let inst = parse_one("VMOV.F32 S0, #1.0\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vmov);
        assert_eq!(inst.fp_size, Some(FpSize::F32));
        assert_eq!(inst.operands[0], Operand::SReg(0));
        assert_eq!(inst.operands[1], Operand::FpImm(1.0));
    }

    #[test]
    fn vfp_vmov_neg_fp_imm() {
        let inst = parse_one("VMOV.F32 S0, #-0.5\n");
        assert_eq!(inst.operands[1], Operand::FpImm(-0.5));
    }

    #[test]
    fn vfp_vcmp_f32() {
        let inst = parse_one("VCMP.F32 S0, S1\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vcmp);
        assert_eq!(inst.fp_size, Some(FpSize::F32));
        assert_eq!(inst.operands, vec![Operand::SReg(0), Operand::SReg(1)]);
    }

    #[test]
    fn vfp_sreg_boundaries() {
        let inst = parse_one("VMOV.F32 S31, S0\n");
        assert_eq!(inst.operands[0], Operand::SReg(31));
    }

    #[test]
    fn vfp_dreg_boundaries() {
        let inst = parse_one("VMOV.F64 D15, D0\n");
        assert_eq!(inst.operands[0], Operand::DReg(15));
    }

    #[test]
    fn vfp_vcmpe_f64() {
        let inst = parse_one("VCMPE.F64 D0, D1\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vcmpe);
        assert_eq!(inst.fp_size, Some(FpSize::F64));
    }

    #[test]
    fn vfp_vsqrt() {
        let inst = parse_one("VSQRT.F32 S0, S1\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vsqrt);
        assert_eq!(inst.fp_size, Some(FpSize::F32));
    }

    #[test]
    fn vfp_vmov_core_to_sreg() {
        // VMOV S0, R0 — core register to FP register
        let inst = parse_one("VMOV S0, R0\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vmov);
        assert_eq!(inst.operands[0], Operand::SReg(0));
        assert_eq!(inst.operands[1], Operand::Reg(0));
    }

    #[test]
    fn existing_sp_still_works() {
        // Make sure SP is not confused with S-register parsing
        let inst = parse_one("MOV R0, SP\n");
        assert_eq!(inst.operands[1], Operand::Reg(13));
    }

    #[test]
    fn vfp_vcvt_u32_f32() {
        let inst = parse_one("VCVT.U32.F32 S0, S1\n");
        assert_eq!(inst.vcvt_kind, Some(VcvtKind::U32ToF32));
    }

    #[test]
    fn vfp_no_suffix() {
        // VPUSH/VPOP don't need .F32/.F64
        let inst = parse_one("VPUSH {D0-D3}\n");
        assert_eq!(inst.fp_size, None);
        assert_eq!(inst.mnemonic, Mnemonic::Vpush);
    }

    #[test]
    fn vfp_vcvtr() {
        let inst = parse_one("VCVTR.S32.F32 S0, S1\n");
        assert_eq!(inst.mnemonic, Mnemonic::Vcvtr);
        assert_eq!(inst.vcvt_kind, Some(VcvtKind::S32ToF32));
    }
}

//! Layout and encoding for the RISC-V backend.
//!
//! Assembly is done in two passes.  The first pass walks the statements and
//! assigns every label an absolute address, while recording the size of every
//! instruction (pseudo-instructions can expand to several real instructions).
//! The second pass emits bytes using the fully resolved symbol table.

use std::collections::{HashMap, HashSet};

use crate::target::{Extensions, RiscVTarget, Xlen};

use crate::{AsmConfig, AsmError, AsmOutput, Section, Symbol};
use matint::load_const_ops;

use super::ast::{
    BinaryOp, Directive, Expr, Instruction, Label, Operand, Reg, RelocKind, Statement,
    StatementKind, UnaryOp,
};

/// Width of an uncompressed RISC-V instruction.
#[path = "fp_encode.rs"]
mod fp_encode;
#[path = "vector_encode.rs"]
mod vector_encode;

use super::{fp, vector};
mod bitmanip;
mod crypto;
mod csr;
mod ext;
mod matint;
mod misc;
mod zc;

const INSN_SIZE: u64 = 4;
/// Width of a compressed (C extension) instruction.
const C_INSN_SIZE: u64 = 2;

/// Upper bound of one instruction's signed B-type immediate.
const B_IMM_MIN: i128 = -4096;
const B_IMM_MAX: i128 = 4094;
/// Upper bound of one instruction's signed J-type immediate.
const J_IMM_MIN: i128 = -1_048_576;
const J_IMM_MAX: i128 = 1_048_574;

fn contains_current_location(expr: &Expr) -> bool {
    match expr {
        Expr::CurrentLocation => true,
        Expr::Const(_) | Expr::Symbol(_) | Expr::Local { .. } => false,
        Expr::Unary { value, .. } => contains_current_location(value),
        Expr::Binary { lhs, rhs, .. } => {
            contains_current_location(lhs) || contains_current_location(rhs)
        }
        Expr::Reloc { value, .. } => contains_current_location(value),
    }
}

fn contains_pcrel_current_location(expr: &Expr) -> bool {
    match expr {
        Expr::Reloc {
            kind: RelocKind::PcrelHi | RelocKind::PcrelLo,
            value,
        } => contains_current_location(value),
        Expr::Reloc { value, .. } => contains_pcrel_current_location(value),
        Expr::Unary { value, .. } => contains_pcrel_current_location(value),
        Expr::Binary { lhs, rhs, .. } => {
            contains_pcrel_current_location(lhs) || contains_pcrel_current_location(rhs)
        }
        Expr::Const(_) | Expr::Symbol(_) | Expr::Local { .. } | Expr::CurrentLocation => false,
    }
}

fn bind_current_location(expr: &Expr, address: u64) -> Expr {
    match expr {
        Expr::CurrentLocation => Expr::Const(address as i128),
        Expr::Const(value) => Expr::Const(*value),
        Expr::Symbol(name) => Expr::Symbol(name.clone()),
        Expr::Local { number, forward } => Expr::Local {
            number: *number,
            forward: *forward,
        },
        Expr::Unary { op, value } => Expr::Unary {
            op: *op,
            value: Box::new(bind_current_location(value, address)),
        },
        Expr::Binary { op, lhs, rhs } => Expr::Binary {
            op: *op,
            lhs: Box::new(bind_current_location(lhs, address)),
            rhs: Box::new(bind_current_location(rhs, address)),
        },
        Expr::Reloc { kind, value } => Expr::Reloc {
            kind: *kind,
            value: Box::new(bind_current_location(value, address)),
        },
    }
}

fn expression_uses_current_location_equ(expr: &Expr, layout: &Layout, order: usize) -> bool {
    match expr {
        Expr::CurrentLocation => true,
        Expr::Symbol(name) => layout
            .equs
            .get(name)
            .and_then(|defs| select_equ_any(defs, name, order, &[]))
            .is_some_and(|def| def.current_location),
        Expr::Const(_) | Expr::Local { .. } => false,
        Expr::Unary { value, .. } => expression_uses_current_location_equ(value, layout, order),
        Expr::Binary { lhs, rhs, .. } => {
            expression_uses_current_location_equ(lhs, layout, order)
                || expression_uses_current_location_equ(rhs, layout, order)
        }
        Expr::Reloc { value, .. } => expression_uses_current_location_equ(value, layout, order),
    }
}

fn is_label_difference(expr: &Expr) -> bool {
    match expr {
        Expr::Binary {
            op: BinaryOp::Sub,
            lhs,
            rhs,
        } if is_label_term(lhs) && is_label_term(rhs) => true,
        Expr::Binary { lhs, rhs, .. } => is_label_difference(lhs) || is_label_difference(rhs),
        Expr::Unary { value, .. } => is_label_difference(value),
        _ => false,
    }
}

fn is_label_term(expr: &Expr) -> bool {
    matches!(expr, Expr::Symbol(_) | Expr::Local { .. })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExprLocation {
    Address,
    /// A difference of two addresses is a constant, but `jump` still accepts
    /// such symbols as targets (as LLVM does).
    AddressDifference,
    /// Arithmetic derived from an address difference, such as `z + 4`.
    AddressDerivedConstant,
    Constant,
}

/// Classify an expression as an address, an address difference, or a plain
/// constant.  Symbol values are inspected using their original, unbound
/// expressions so a `.`-containing difference is not mistaken for an address.
fn expr_location(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    resolving: &mut Vec<(String, usize)>,
) -> ExprLocation {
    match expr {
        Expr::Const(_) => ExprLocation::Constant,
        Expr::CurrentLocation | Expr::Local { .. } => ExprLocation::Address,
        Expr::Symbol(name) => {
            if layout.labels.contains_key(name) {
                return ExprLocation::Address;
            }
            let def = layout
                .equs
                .get(name)
                .and_then(|defs| select_equ(defs, name, order, resolving));
            let Some(def) = def else {
                return ExprLocation::Address;
            };
            if resolving
                .iter()
                .any(|(other, other_order)| other == name && *other_order == def.order)
            {
                return ExprLocation::Address;
            }
            resolving.push((name.clone(), def.order));
            let location = expr_location(&def.original, layout, def.order, resolving);
            resolving.pop();
            location
        }
        Expr::Unary { op, value } => match op {
            UnaryOp::LogicalNot => ExprLocation::Constant,
            UnaryOp::Plus => expr_location(value, layout, order, resolving),
            UnaryOp::Neg | UnaryOp::Not => match expr_location(value, layout, order, resolving) {
                ExprLocation::Address => ExprLocation::Address,
                ExprLocation::AddressDifference | ExprLocation::AddressDerivedConstant => {
                    ExprLocation::AddressDerivedConstant
                }
                ExprLocation::Constant => ExprLocation::Constant,
            },
        },
        Expr::Binary { op, lhs, rhs } => match op {
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Gt
            | BinaryOp::Le
            | BinaryOp::Ge
            | BinaryOp::LogicalAnd
            | BinaryOp::LogicalOr => ExprLocation::Constant,
            BinaryOp::Sub => {
                let lhs = expr_location(lhs, layout, order, resolving);
                let rhs = expr_location(rhs, layout, order, resolving);
                match (lhs, rhs) {
                    (ExprLocation::Address, ExprLocation::Address) => {
                        ExprLocation::AddressDifference
                    }
                    (ExprLocation::Address, _) | (_, ExprLocation::Address) => {
                        ExprLocation::Address
                    }
                    (ExprLocation::Constant, ExprLocation::Constant) => ExprLocation::Constant,
                    _ => ExprLocation::AddressDerivedConstant,
                }
            }
            _ => {
                let lhs = expr_location(lhs, layout, order, resolving);
                let rhs = expr_location(rhs, layout, order, resolving);
                if lhs == ExprLocation::Address || rhs == ExprLocation::Address {
                    ExprLocation::Address
                } else if lhs != ExprLocation::Constant || rhs != ExprLocation::Constant {
                    ExprLocation::AddressDerivedConstant
                } else {
                    ExprLocation::Constant
                }
            }
        },
        Expr::Reloc { kind, value } => match kind {
            RelocKind::Hi | RelocKind::Lo => match expr_location(value, layout, order, resolving) {
                ExprLocation::Address => ExprLocation::Address,
                ExprLocation::AddressDifference | ExprLocation::AddressDerivedConstant => {
                    ExprLocation::AddressDerivedConstant
                }
                ExprLocation::Constant => ExprLocation::Constant,
            },
            RelocKind::PcrelHi | RelocKind::PcrelLo => ExprLocation::Address,
        },
    }
}

fn expr_is_address(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    resolving: &mut Vec<(String, usize)>,
) -> bool {
    expr_location(expr, layout, order, resolving) == ExprLocation::Address
}

fn expr_has_address_provenance(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    resolving: &mut Vec<(String, usize)>,
) -> bool {
    expr_location(expr, layout, order, resolving) != ExprLocation::Constant
}

/// Classification used by data directives.  LLVM's data parser accepts a
/// constant expression or a linear relocatable expression (`symbol + addend`,
/// `symbol - addend`, ...), but rejects non-linear uses of a relocatable
/// symbol such as `symbol * 2`.  An address difference is an absolute
/// constant and may be used in arbitrary constant arithmetic.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DataExprClass {
    Absolute,
    /// A linear expression whose address symbol has a positive coefficient.
    PositiveAddress,
    /// A linear expression whose address symbol has a negative coefficient,
    /// such as `4 - label`.
    NegativeAddress,
    Invalid,
}

fn data_expr_class(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    resolving: &mut Vec<(String, usize)>,
) -> DataExprClass {
    match expr {
        Expr::Const(_) => DataExprClass::Absolute,
        Expr::CurrentLocation | Expr::Local { .. } => DataExprClass::PositiveAddress,
        Expr::Symbol(name) => {
            if layout.labels.contains_key(name) {
                return DataExprClass::PositiveAddress;
            }
            let Some(def) = layout
                .equs
                .get(name)
                .and_then(|defs| select_equ(defs, name, order, resolving))
            else {
                return DataExprClass::PositiveAddress;
            };
            if resolving
                .iter()
                .any(|(other, other_order)| other == name && *other_order == def.order)
            {
                return DataExprClass::Invalid;
            }
            resolving.push((name.clone(), def.order));
            let class = data_expr_class(&def.original, layout, def.order, resolving);
            resolving.pop();
            class
        }
        Expr::Unary { op, value } => {
            let value = data_expr_class(value, layout, order, resolving);
            match (op, value) {
                (UnaryOp::Plus, class) => class,
                (_, DataExprClass::Absolute) => DataExprClass::Absolute,
                _ => DataExprClass::Invalid,
            }
        }
        Expr::Binary { op, lhs, rhs } => {
            let lhs = data_expr_class(lhs, layout, order, resolving);
            let rhs = data_expr_class(rhs, layout, order, resolving);
            match op {
                BinaryOp::Add => match (lhs, rhs) {
                    (DataExprClass::Absolute, DataExprClass::Absolute) => {
                        DataExprClass::Absolute
                    }
                    (DataExprClass::PositiveAddress, DataExprClass::Absolute)
                    | (DataExprClass::Absolute, DataExprClass::PositiveAddress) => {
                        DataExprClass::PositiveAddress
                    }
                    (DataExprClass::NegativeAddress, DataExprClass::Absolute)
                    | (DataExprClass::Absolute, DataExprClass::NegativeAddress) => {
                        DataExprClass::NegativeAddress
                    }
                    _ => DataExprClass::Invalid,
                },
                BinaryOp::Sub => match (lhs, rhs) {
                    (DataExprClass::Absolute, DataExprClass::Absolute)
                    | (
                        DataExprClass::PositiveAddress,
                        DataExprClass::PositiveAddress,
                    ) => {
                        DataExprClass::Absolute
                    }
                    (DataExprClass::PositiveAddress, DataExprClass::Absolute) => {
                        DataExprClass::PositiveAddress
                    }
                    (DataExprClass::Absolute, DataExprClass::PositiveAddress) => {
                        DataExprClass::NegativeAddress
                    }
                    (DataExprClass::NegativeAddress, DataExprClass::Absolute) => {
                        DataExprClass::NegativeAddress
                    }
                    (DataExprClass::Absolute, DataExprClass::NegativeAddress) => {
                        DataExprClass::PositiveAddress
                    }
                    _ => DataExprClass::Invalid,
                },
                _ => {
                    if lhs == DataExprClass::Absolute && rhs == DataExprClass::Absolute {
                        DataExprClass::Absolute
                    } else {
                        DataExprClass::Invalid
                    }
                }
            }
        }
        // Data directives accept the relocation syntax but perform the
        // operation on the enclosed expression; LLVM emits the raw value.
        Expr::Reloc { value, .. } => data_expr_class(value, layout, order, resolving),
    }
}

fn expr_contains_reloc(expr: &Expr) -> bool {
    match expr {
        Expr::Reloc { .. } => true,
        Expr::Unary { value, .. } => expr_contains_reloc(value),
        Expr::Binary { lhs, rhs, .. } => {
            expr_contains_reloc(lhs) || expr_contains_reloc(rhs)
        }
        _ => false,
    }
}

fn strip_reloc_modifiers(expr: &Expr) -> Expr {
    match expr {
        Expr::Reloc { value, .. } => strip_reloc_modifiers(value),
        Expr::Unary { op, value } => Expr::Unary {
            op: *op,
            value: Box::new(strip_reloc_modifiers(value)),
        },
        Expr::Binary { op, lhs, rhs } => Expr::Binary {
            op: *op,
            lhs: Box::new(strip_reloc_modifiers(lhs)),
            rhs: Box::new(strip_reloc_modifiers(rhs)),
        },
        other => other.clone(),
    }
}

fn pure_constant_instruction_expr(
    expr: &Expr,
    layout: &Layout,
    order: usize,
) -> Option<i128> {
    if contains_current_location(expr)
        || expression_uses_current_location_equ(expr, layout, order)
    {
        return None;
    }
    let ctx = EvalContext {
        layout,
        section: layout.current_section,
        pc: 0,
        order,
        line: 0,
        column: 0,
        allow_labels: false,
        pcrel_records: None,
        last_pcrel: None,
    };
    eval_expr(&ctx, expr, &mut Vec::new()).ok()
}

fn reloc_target_is_valid(expr: &Expr, layout: &Layout, order: usize) -> bool {
    if expr_contains_reloc(expr) {
        return false;
    }
    matches!(
        data_expr_class(expr, layout, order, &mut Vec::new()),
        DataExprClass::Absolute | DataExprClass::PositiveAddress
    )
}

fn instruction_reloc_shape_is_valid(expr: &Expr, layout: &Layout, order: usize) -> bool {
    match expr {
        Expr::Reloc { value, .. } => reloc_target_is_valid(value, layout, order),
        Expr::Binary {
            op: BinaryOp::Add | BinaryOp::Sub,
            lhs,
            rhs,
        } if expr_contains_reloc(expr) => {
            instruction_reloc_shape_is_valid(lhs, layout, order)
                && !expr_contains_reloc(rhs)
                && pure_constant_instruction_expr(rhs, layout, order).is_some()
        }
        _ if expr_contains_reloc(expr) => false,
        _ => true,
    }
}

fn reloc_kinds_are_allowed(expr: &Expr, allowed: &[RelocKind]) -> bool {
    match expr {
        Expr::Reloc { kind, value } => {
            allowed.contains(kind) && reloc_kinds_are_allowed(value, allowed)
        }
        Expr::Unary { value, .. } => reloc_kinds_are_allowed(value, allowed),
        Expr::Binary { lhs, rhs, .. } => {
            reloc_kinds_are_allowed(lhs, allowed) && reloc_kinds_are_allowed(rhs, allowed)
        }
        _ => true,
    }
}

fn instruction_expr_is_valid(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    allowed_relocs: &[RelocKind],
) -> bool {
    if !expr_contains_reloc(expr) {
        return pure_constant_instruction_expr(expr, layout, order).is_some();
    }
    instruction_reloc_shape_is_valid(expr, layout, order)
        && reloc_kinds_are_allowed(expr, allowed_relocs)
}

/// LLVM folds a trailing constant of a relocation expression into the
/// relocation target: `%hi(sym) + 4` is `%hi(sym + 4)`.
fn fold_reloc_addends(expr: &Expr, layout: &Layout, order: usize) -> Expr {
    match expr {
        Expr::Binary { op, lhs, rhs }
            if matches!(op, BinaryOp::Add | BinaryOp::Sub)
                && expr_contains_reloc(lhs)
                && !expr_contains_reloc(rhs) =>
        {
            let Some(value) = pure_constant_instruction_expr(rhs, layout, order) else {
                return expr.clone();
            };
            let lhs = fold_reloc_addends(lhs, layout, order);
            if let Expr::Reloc { kind, value: target } = lhs {
                let target = Expr::Binary {
                    op: *op,
                    lhs: target,
                    rhs: Box::new(Expr::Const(value)),
                };
                Expr::Reloc {
                    kind,
                    value: Box::new(target),
                }
            } else {
                expr.clone()
            }
        }
        _ => expr.clone(),
    }
}

fn eval_li_expression(
    layout: &Layout,
    section: usize,
    pc: u64,
    order: usize,
    line: usize,
    column: usize,
    expr: &Expr,
) -> Result<i128, AsmError> {
    let (allow_labels, expr) = if expr_contains_reloc(expr) {
        if !instruction_expr_is_valid(expr, layout, order, &[RelocKind::Lo]) {
            return Err(AsmError::at(
                line,
                column,
                "`li` requires an absolute constant expression",
            ));
        }
        (true, fold_reloc_addends(expr, layout, order))
    } else if data_expr_class(expr, layout, order, &mut Vec::new())
        == DataExprClass::Absolute
    {
        (true, expr.clone())
    } else {
        // Keep accepting `.` in `li` (a documented LLVM difference) while
        // rejecting bare addresses and label arithmetic.
        (false, expr.clone())
    };
    let ctx = EvalContext {
        layout,
        section,
        pc,
        order,
        line,
        column,
        allow_labels,
        pcrel_records: None,
        last_pcrel: None,
    };
    eval_expr(&ctx, &expr, &mut Vec::new())
}

fn reject_current_location(
    expr: &Expr,
    line: usize,
    column: usize,
    directive: &str,
) -> Result<(), AsmError> {
    if expr_contains_reloc(expr) {
        return Err(AsmError::at(
            line,
            column,
            format!("relocation operator is not valid in {directive}"),
        ));
    }
    if contains_current_location(expr) {
        return Err(AsmError::at(
            line,
            column,
            format!("`.` is not valid in a `{directive}` operand"),
        ));
    }
    Ok(())
}

fn reject_address_expression(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    line: usize,
    column: usize,
    directive: &str,
) -> Result<(), AsmError> {
    if data_expr_class(expr, layout, order, &mut Vec::new()) != DataExprClass::Absolute {
        return Err(AsmError::at(
            line,
            column,
            format!("{directive} requires an absolute expression"),
        ));
    }
    Ok(())
}

fn reject_reloc_expression(
    expr: &Expr,
    line: usize,
    column: usize,
    directive: &str,
) -> Result<(), AsmError> {
    if expr_contains_reloc(expr) {
        return Err(AsmError::at(
            line,
            column,
            format!("relocation operator is not valid in {directive}"),
        ));
    }
    Ok(())
}

fn reject_invalid_data_expression(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    line: usize,
    column: usize,
    directive: &str,
) -> Result<(), AsmError> {
    if data_expr_class(expr, layout, order, &mut Vec::new()) == DataExprClass::Invalid {
        return Err(AsmError::at(
            line,
            column,
            format!("expected relocatable expression in {directive}"),
        ));
    }
    Ok(())
}

fn reject_narrow_data_expression(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    line: usize,
    column: usize,
    directive: &str,
) -> Result<(), AsmError> {
    let class = data_expr_class(expr, layout, order, &mut Vec::new());
    if !matches!(
        class,
        DataExprClass::Absolute | DataExprClass::NegativeAddress
    ) {
        return Err(AsmError::at(
            line,
            column,
            format!("{directive} requires an absolute expression"),
        ));
    }
    Ok(())
}

fn reject_equ_expression(
    expr: &Expr,
    layout: &Layout,
    order: usize,
    line: usize,
    column: usize,
) -> Result<(), AsmError> {
    let class = data_expr_class(expr, layout, order, &mut Vec::new());
    if matches!(
        class,
        DataExprClass::Invalid | DataExprClass::NegativeAddress
    ) {
        return Err(AsmError::at(
            line,
            column,
            "invalid expression in `.equ`/`.set`",
        ));
    }
    Ok(())
}

pub fn assemble(
    statements: &[Statement],
    target: RiscVTarget,
    config: &AsmConfig,
) -> Result<AsmOutput, AsmError> {
    // Like LLVM, branches whose target is out of range are relaxed to longer
    // sequences; each relaxation redoes the layout until it is stable.
    let mut relax = HashMap::new();
    loop {
        match assemble_with_relaxation(statements, target, config, &relax)? {
            Emitted::Done(output) => return Ok(output),
            Emitted::Relax(indices) => {
                for index in indices {
                    *relax.entry(index).or_insert(0) += 1;
                }
            }
        }
    }
}

enum Emitted<T> {
    Done(T),
    /// The branches at these statement indices must be relaxed one more
    /// level.
    Relax(Vec<usize>),
}

fn assemble_with_relaxation(
    statements: &[Statement],
    target: RiscVTarget,
    config: &AsmConfig,
    relax: &HashMap<usize, u8>,
) -> Result<Emitted<AsmOutput>, AsmError> {
    let mut layout = Layout::new(target, config)?;
    layout.relax = relax.clone();

    // `.equ`/`.set` names form one assembler-wide constant namespace.  Keep
    // every definition with its statement order so a use sees the definition
    // that was active at that point, not merely the last one in the file.
    for (order, statement) in statements.iter().enumerate() {
        if let StatementKind::Directive(Directive::Equ { name, value }) = &statement.kind {
            layout.equs.entry(name.clone()).or_default().push(EquDef {
                order,
                original: value.clone(),
                value: value.clone(),
                // A definition containing `.` cannot be evaluated until its
                // address is known during layout.
                bound: !contains_current_location(value),
                current_location: contains_current_location(value),
            });
        }
    }
    // Propagate "depends on `.`" through chained definitions.  This is a
    // pre-pass so even a forward `la` can predict the PC-relative form.
    // Definitions can reference each other in any order, so iterate to a
    // fixed point rather than making a single forward pass.
    loop {
        let mut changed = false;
        for (order, statement) in statements.iter().enumerate() {
            if let StatementKind::Directive(Directive::Equ { name, value }) = &statement.kind {
                let current_location = contains_current_location(value)
                    || expression_uses_current_location_equ(value, &layout, order);
                if let Some(def) = layout
                    .equs
                    .get_mut(name)
                    .and_then(|defs| defs.iter_mut().find(|def| def.order == order))
                    && def.current_location != current_location
                {
                    def.current_location = current_location;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let instruction_sizes = layout_pass(statements, &mut layout, target)?;
    let sections = layout.check_sections(target)?;
    let symbol_order = layout.symbol_order.clone();
    let labels = layout.labels.clone();
    let globals = layout.globals.clone();

    let output_sections =
        match emit_pass(statements, &layout, target, &instruction_sizes, sections)? {
            Emitted::Done(sections) => sections,
            Emitted::Relax(indices) => return Ok(Emitted::Relax(indices)),
        };

    let symbols = symbol_order
        .into_iter()
        .filter_map(|name| {
            let info = labels.get(&name)?;
            Some(Symbol {
                name: name.clone(),
                section_index: info.section,
                offset: info.offset,
                global: globals.contains(&name),
            })
        })
        .collect();

    Ok(Emitted::Done(AsmOutput {
        sections: output_sections,
        symbols,
    }))
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct SectionLayout {
    name: String,
    base: u64,
    size: u64,
    /// Location of the last source statement that contributed bytes.
    line: usize,
    column: usize,
}

#[derive(Debug, Clone)]
struct EquDef {
    order: usize,
    /// The source expression before `.` was bound to an address.
    original: Expr,
    value: Expr,
    bound: bool,
    current_location: bool,
}

#[derive(Debug, Clone)]
struct LabelInfo {
    section: usize,
    offset: u64,
    address: u64,
    /// Statement index, used to resolve numeric `1f`/`1b` references.
    order: usize,
}

struct Layout {
    sections: Vec<SectionLayout>,
    current_section: usize,
    xlen: Xlen,
    text_base: u64,
    section_bases: HashMap<String, u64>,
    labels: HashMap<String, LabelInfo>,
    local_labels: HashMap<u64, Vec<LabelInfo>>,
    globals: HashSet<String>,
    equs: HashMap<String, Vec<EquDef>>,
    symbol_order: Vec<String>,
    options: OptionState,
    /// Branches (by statement index) that LLVM-style relaxation expanded:
    /// level 1 is the 32-bit form (or an inverted branch over a `jal` for a
    /// 32-bit branch), level 2 an inverted compressed branch over a `jal`.
    relax: HashMap<usize, u8>,
}

/// Extension state controlled by `.option`, tracked identically by the
/// layout and emit passes.
#[derive(Debug, Clone)]
struct OptionState {
    extensions: Extensions,
    stack: Vec<Extensions>,
}

impl OptionState {
    fn new(target: RiscVTarget) -> Self {
        Self {
            extensions: target.extensions.with_implied_for(target.xlen),
            stack: Vec::new(),
        }
    }

    fn check_scalar_extensions(
        &self,
        xlen: Xlen,
        line: usize,
        column: usize,
    ) -> Result<(), AsmError> {
        // `Zcd`/`Zcf` that `C` implies count here even after `-zcd`.
        let implied = self.extensions.with_implied_for(xlen);
        implied
            .scalar_conflicts()
            .and_then(|()| implied.scalar_xlen_check(xlen))
            .map_err(|message| {
                AsmError::at(
                    line,
                    column,
                    format!("`.option arch` is invalid: {message}"),
                )
            })
    }

    fn c_enabled(&self) -> bool {
        self.extensions.has_compressed()
    }

    /// Apply an `.option` directive.  Returns `false` for other directives.
    fn apply(
        &mut self,
        directive: &Directive,
        target_xlen: Xlen,
        line: usize,
        column: usize,
    ) -> Result<bool, AsmError> {
        match directive {
            Directive::OptionRvc(true) => {
                self.extensions.insert(Extensions::C | Extensions::ZCA);
                self.extensions = self.extensions.with_implied_for(target_xlen);
            }
            Directive::OptionRvc(false) => self.extensions.remove(Extensions::C | Extensions::ZCA),
            Directive::OptionArchModify(changes) => {
                for (enable, extension) in changes {
                    if *enable {
                        if extension.contains(Extensions::ZCF) && target_xlen == Xlen::X64 {
                            return Err(AsmError::at(
                                line,
                                column,
                                "`.option arch` is invalid: 'zcf' is only supported for 'rv32'",
                            ));
                        }
                        // Enabling what is already on changes nothing, in
                        // particular it does not re-derive `Zcd`/`Zcf`.
                        if !self.extensions.contains(*extension) {
                            let had_zca = self.extensions.contains(Extensions::ZCA);
                            self.extensions.insert(extension.with_implied());
                            self.extensions = self.extensions.with_implied_for(target_xlen);
                            // LLVM derives `Zcd`/`Zcf` when `D`/`F` is enabled
                            // while `Zca` is already on, but not the other way
                            // round.
                            if had_zca {
                                if extension.contains(Extensions::D) {
                                    self.extensions.insert(Extensions::ZCD);
                                }
                                if extension.contains(Extensions::F) && target_xlen == Xlen::X32 {
                                    self.extensions.insert(Extensions::ZCF);
                                }
                            }
                        }
                        continue;
                    }
                    // As in LLVM, removing an extension keeps the subsets it
                    // implied (`-c` leaves Zca, `-m` leaves Zmmul), and a
                    // subset cannot be removed while its superset is on.
                    for (superset, name, subsets) in [
                        (Extensions::M, "m", Extensions::ZMMUL),
                        (Extensions::C, "c", Extensions::ZCA),
                        (Extensions::A, "a", Extensions::ZAAMO | Extensions::ZALRSC),
                    ] {
                        if self.extensions.contains(superset)
                            && !extension.contains(superset)
                            && extension.intersects(subsets)
                        {
                            return Err(AsmError::at(
                                line,
                                column,
                                format!(
                                    "`.option arch` cannot disable a subset of the `{name}` \
                                     extension while `{name}` is enabled"
                                ),
                            ));
                        }
                    }
                    self.extensions.remove(*extension);
                }
                self.extensions.insert(Extensions::I);
                if let Some(message) = self.extensions.conflict() {
                    return Err(AsmError::at(
                        line,
                        column,
                        format!("`.option arch` is invalid: {message}"),
                    ));
                }
                self.check_scalar_extensions(target_xlen, line, column)?;
                if let Some(message) = self.extensions.missing_dependency() {
                    return Err(AsmError::at(
                        line,
                        column,
                        format!("`.option arch` is invalid: {message}"),
                    ));
                }
            }
            Directive::OptionArchSet { xlen, extensions } => {
                if *xlen != target_xlen {
                    return Err(AsmError::at(
                        line,
                        column,
                        format!(
                            "`.option arch` ISA string is RV{}, but the target is RV{}",
                            xlen.bits(),
                            target_xlen.bits()
                        ),
                    ));
                }
                self.extensions = *extensions;
                self.check_scalar_extensions(target_xlen, line, column)?;
            }
            Directive::OptionPush => self.stack.push(self.extensions),
            Directive::OptionPop => {
                self.extensions = self.stack.pop().ok_or_else(|| {
                    AsmError::at(
                        line,
                        column,
                        "`.option pop` without a matching `.option push`",
                    )
                })?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl Layout {
    fn new(target: RiscVTarget, config: &AsmConfig) -> Result<Self, AsmError> {
        let base = config.section_base(".text");
        check_base(base, target.xlen, 0, 0)?;
        Ok(Self {
            sections: vec![SectionLayout {
                name: ".text".into(),
                base,
                size: 0,
                line: 0,
                column: 0,
            }],
            current_section: 0,
            xlen: target.xlen,
            text_base: base,
            section_bases: config.section_bases.clone(),
            labels: HashMap::new(),
            local_labels: HashMap::new(),
            globals: HashSet::new(),
            equs: HashMap::new(),
            symbol_order: Vec::new(),
            options: OptionState::new(target),
            relax: HashMap::new(),
        })
    }

    fn current(&self) -> &SectionLayout {
        &self.sections[self.current_section]
    }

    fn current_offset(&self) -> u64 {
        self.current().size
    }

    fn address(&self, line: usize, column: usize) -> Result<u64, AsmError> {
        self.current()
            .base
            .checked_add(self.current_offset())
            .ok_or_else(|| AsmError::at(line, column, "section address overflows u64"))
    }

    fn switch_section(&mut self, name: &str, line: usize, column: usize) -> Result<(), AsmError> {
        if let Some(index) = self.sections.iter().position(|s| s.name == name) {
            self.current_section = index;
            return Ok(());
        }
        let base = if let Some(base) = self.section_bases.get(name).copied() {
            base
        } else if name == ".text" {
            self.text_base
        } else {
            return Err(AsmError::at(
                line,
                column,
                format!(
                    "section `{name}` requires a configured base address; \
                     use `AsmConfig::with_section_base`"
                ),
            ));
        };
        check_base(base, self.xlen, line, column)?;
        self.sections.push(SectionLayout {
            name: name.to_string(),
            base,
            size: 0,
            line,
            column,
        });
        self.current_section = self.sections.len() - 1;
        Ok(())
    }

    /// Code needs a 2-byte aligned section base (LLVM places no other
    /// alignment requirement on instructions); data sections may start anywhere.
    fn check_code_base(&self, line: usize, column: usize) -> Result<(), AsmError> {
        let section = &self.sections[self.current_section];
        if !section.base.is_multiple_of(2) {
            return Err(AsmError::at(
                line,
                column,
                format!(
                    "section `{}` contains code but its base address {:#x} is not 2-byte aligned",
                    section.name, section.base
                ),
            ));
        }
        Ok(())
    }

    fn advance(&mut self, amount: u64, line: usize, column: usize) -> Result<(), AsmError> {
        self.sections[self.current_section]
            .size
            .checked_add(amount)
            .ok_or_else(|| AsmError::at(line, column, "section size overflows u64"))?;
        self.sections[self.current_section].size += amount;
        self.sections[self.current_section].line = line;
        self.sections[self.current_section].column = column;
        Ok(())
    }

    fn add_label(
        &mut self,
        label: &Label,
        order: usize,
        line: usize,
        column: usize,
    ) -> Result<(), AsmError> {
        let section = self.current_section;
        let offset = self.current_offset();
        let address = self.sections[section]
            .base
            .checked_add(offset)
            .ok_or_else(|| AsmError::at(line, column, "label address overflows u64"))?;

        let info = LabelInfo {
            section,
            offset,
            address,
            order,
        };
        match label {
            Label::Named(name) => {
                if self.labels.contains_key(name) {
                    return Err(AsmError::at(
                        line,
                        column,
                        format!("duplicate label `{name}`"),
                    ));
                }
                self.labels.insert(name.clone(), info);
                self.symbol_order.push(name.clone());
            }
            Label::Local(number) => {
                self.local_labels.entry(*number).or_default().push(info);
            }
        }
        Ok(())
    }

    fn check_sections(&self, target: RiscVTarget) -> Result<Vec<SectionLayout>, AsmError> {
        for section in &self.sections {
            check_section_end(section.base, section.size, target.xlen).map_err(|message| {
                AsmError::at(
                    section.line,
                    section.column,
                    format!("section `{}`: {message}", section.name),
                )
            })?;
        }
        Ok(self.sections.clone())
    }
}

fn check_base(base: u64, xlen: Xlen, line: usize, column: usize) -> Result<(), AsmError> {
    if xlen == Xlen::X32 && base > u32::MAX as u64 {
        return Err(AsmError::at(
            line,
            column,
            format!("section base address {base:#x} exceeds the RV32 address space"),
        ));
    }
    Ok(())
}

fn check_section_end(base: u64, size: u64, xlen: Xlen) -> Result<(), String> {
    let end = base
        .checked_add(size)
        .ok_or_else(|| format!("base {base:#x} plus size {size} overflows u64"))?;
    if xlen == Xlen::X32 && end > u32::MAX as u64 + 1 {
        return Err(format!(
            "extends past the RV32 address space (base {base:#x}, size {size})"
        ));
    }
    Ok(())
}

fn layout_pass(
    statements: &[Statement],
    layout: &mut Layout,
    target: RiscVTarget,
) -> Result<Vec<u64>, AsmError> {
    let mut sizes = vec![0u64; statements.len()];
    for (index, statement) in statements.iter().enumerate() {
        match &statement.kind {
            StatementKind::Label(label) => {
                layout.add_label(label, index, statement.line, statement.column)?
            }
            StatementKind::Instruction(instruction) => {
                layout.check_code_base(statement.line, statement.column)?;
                let address = layout.address(statement.line, statement.column)?;
                let size = instruction_size(
                    instruction,
                    layout,
                    target,
                    layout.current_section,
                    address,
                    index,
                    statement.line,
                    statement.column,
                )?;
                if size == 0 {
                    return Err(AsmError::at(
                        statement.line,
                        statement.column,
                        "instruction expanded to zero bytes",
                    ));
                }
                layout.advance(size, statement.line, statement.column)?;
                sizes[index] = size;
            }
            StatementKind::Directive(directive) => {
                apply_layout_directive(directive, layout, index, statement.line, statement.column)?;
            }
        }
    }

    Ok(sizes)
}

fn apply_layout_directive(
    directive: &Directive,
    layout: &mut Layout,
    order: usize,
    line: usize,
    column: usize,
) -> Result<(), AsmError> {
    match directive {
        Directive::Section(name) => layout.switch_section(name, line, column)?,
        Directive::Global(names) => {
            for name in names {
                layout.globals.insert(name.clone());
            }
        }
        Directive::Align {
            power,
            fill,
            max_skip,
        } => {
            reject_current_location(power, line, column, ".align")?;
            if let Some(fill) = fill {
                reject_current_location(fill, line, column, ".align fill")?;
                reject_address_expression(fill, layout, order, line, column, ".align fill")?;
            }
            if let Some(max_skip) = max_skip {
                reject_current_location(max_skip, line, column, ".align maximum skip")?;
                reject_address_expression(
                    max_skip,
                    layout,
                    order,
                    line,
                    column,
                    ".align maximum skip",
                )?;
            }
            reject_address_expression(power, layout, order, line, column, ".align")?;
            let power = eval_in_layout(layout, power, order, line, column)?;
            let power = u32::try_from(power)
                .ok()
                .filter(|p| *p < 64)
                .ok_or_else(|| AsmError::at(line, column, ".align power must be in 0..63"))?;
            let alignment = 1u64 << power;
            let mut padding = padding_for(layout.current_offset(), alignment);
            if let Some(max_skip) = max_skip {
                let max_skip = eval_in_layout(layout, max_skip, order, line, column)?;
                padding = apply_max_skip(padding, max_skip, line, column)?;
            }
            if padding > 0
                && fill.is_none()
                && layout.sections[layout.current_section].name == ".text"
            {
                layout.check_code_base(line, column)?;
            }
            layout.advance(padding, line, column)?;
        }
        Directive::Balign {
            alignment,
            fill,
            max_skip,
        } => {
            reject_current_location(alignment, line, column, ".balign")?;
            reject_address_expression(alignment, layout, order, line, column, ".balign")?;
            if let Some(fill) = fill {
                reject_current_location(fill, line, column, ".balign fill")?;
                reject_address_expression(fill, layout, order, line, column, ".balign fill")?;
            }
            if let Some(max_skip) = max_skip {
                reject_current_location(max_skip, line, column, ".balign maximum skip")?;
                reject_address_expression(
                    max_skip,
                    layout,
                    order,
                    line,
                    column,
                    ".balign maximum skip",
                )?;
            }
            let alignment = eval_in_layout(layout, alignment, order, line, column)?;
            let alignment = balign_alignment(alignment, line, column)?;
            let mut padding = if alignment == 0 {
                0
            } else {
                padding_for(layout.current_offset(), alignment)
            };
            if let Some(max_skip) = max_skip {
                let max_skip = eval_in_layout(layout, max_skip, order, line, column)?;
                padding = apply_max_skip(padding, max_skip, line, column)?;
            }
            if padding > 0
                && fill.is_none()
                && layout.sections[layout.current_section].name == ".text"
            {
                layout.check_code_base(line, column)?;
            }
            layout.advance(padding, line, column)?;
        }
        Directive::Byte(values) => layout.advance(values.len() as u64, line, column)?,
        Directive::Short(values) => {
            layout.advance((values.len() as u64).saturating_mul(2), line, column)?
        }
        Directive::Word(values) => {
            layout.advance((values.len() as u64).saturating_mul(4), line, column)?
        }
        Directive::Dword(values) => {
            layout.advance((values.len() as u64).saturating_mul(8), line, column)?
        }
        Directive::Space { size, fill } => {
            reject_current_location(size, line, column, ".space")?;
            reject_address_expression(size, layout, order, line, column, ".space")?;
            if let Some(fill) = fill {
                reject_current_location(fill, line, column, ".space fill")?;
                reject_address_expression(fill, layout, order, line, column, ".space fill")?;
            }
            let size = eval_in_layout(layout, size, order, line, column)?;
            let size = u64::try_from(size)
                .map_err(|_| AsmError::at(line, column, ".space size must be non-negative"))?;
            layout.advance(size, line, column)?;
        }
        Directive::Fill { count, size, value } => {
            reject_current_location(count, line, column, ".fill count")?;
            reject_address_expression(count, layout, order, line, column, ".fill count")?;
            let count = eval_in_layout(layout, count, order, line, column)?;
            let count = u64::try_from(count)
                .map_err(|_| AsmError::at(line, column, ".fill count must be non-negative"))?;
            let size = match size {
                Some(size) => {
                    reject_current_location(size, line, column, ".fill size")?;
                    reject_address_expression(size, layout, order, line, column, ".fill size")?;
                    let size = eval_in_layout(layout, size, order, line, column)?;
                    if size < 0 {
                        0
                    } else {
                        u64::try_from(size)
                        .ok()
                        .filter(|size| *size > 0)
                        .ok_or_else(|| AsmError::at(line, column, ".fill size must be positive"))?
                    }
                }
                None => 1,
            };
            if let Some(value) = value {
                reject_current_location(value, line, column, ".fill value")?;
            }
            layout.advance(
                count
                    .checked_mul(size.min(8))
                    .ok_or_else(|| AsmError::at(line, column, ".fill size is too large"))?,
                line,
                column,
            )?;
        }
        Directive::Ascii(strings) => {
            let size = strings.iter().map(|s| s.len() as u64).sum::<u64>();
            layout.advance(size, line, column)?;
        }
        Directive::Asciz(strings) => {
            let size = strings.iter().map(|s| s.len() as u64 + 1).sum::<u64>();
            layout.advance(size, line, column)?;
        }
        Directive::Equ { name, value } => {
            reject_reloc_expression(value, line, column, "`.equ`/`.set`")?;
            reject_equ_expression(value, layout, order, line, column)?;
            if contains_pcrel_current_location(value) {
                return Err(AsmError::at(
                    line,
                    column,
                    "`.` in a PC-relative relocation is not valid in `.equ`/`.set`",
                ));
            }
            let address = layout.address(line, column)?;
            let current_location = contains_current_location(value)
                || expression_uses_current_location_equ(value, layout, order);
            let original = value.clone();
            let value = bind_current_location(value, address);
            let defs = layout.equs.entry(name.clone()).or_default();
            if let Some(def) = defs.iter_mut().find(|def| def.order == order) {
                def.value = value;
                def.bound = true;
                def.current_location = current_location;
            } else {
                defs.push(EquDef {
                    order,
                    original,
                    value,
                    bound: true,
                    current_location,
                });
            }
        }
        Directive::OptionRvc(_)
        | Directive::OptionArchModify(_)
        | Directive::OptionArchSet { .. }
        | Directive::OptionPush
        | Directive::OptionPop => {
            let xlen = layout.xlen;
            layout.options.apply(directive, xlen, line, column)?;
        }
        Directive::Ignored => {}
    }
    Ok(())
}

/// LLVM's maximum-skip rule: a limit below 1 is an error, and padding longer
/// than the limit is not emitted at all.
fn apply_max_skip(
    padding: u64,
    max_skip: i128,
    line: usize,
    column: usize,
) -> Result<u64, AsmError> {
    if max_skip < 1 {
        return Err(AsmError::at(
            line,
            column,
            "alignment directive can never be satisfied in this many bytes",
        ));
    }
    Ok(if i128::from(padding) > max_skip {
        0
    } else {
        padding
    })
}

fn padding_for(offset: u64, alignment: u64) -> u64 {
    (alignment - (offset % alignment)) % alignment
}

fn balign_alignment(value: i128, line: usize, column: usize) -> Result<u64, AsmError> {
    if value == 0 {
        return Ok(0);
    }
    u64::try_from(value)
        .ok()
        .filter(|alignment| alignment.is_power_of_two())
        .ok_or_else(|| AsmError::at(line, column, ".balign alignment must be a power of 2"))
}

fn is_compressed_mnemonic(mnemonic: &str) -> bool {
    mnemonic.starts_with("c.") || mnemonic.starts_with("cm.")
}

/// Append alignment bytes for code.  LLVM fills code alignment with the
/// smallest valid NOP sequence: an odd byte is zero-filled, a 2-byte `c.nop`
/// closes the gap to a 4-byte boundary, and the rest are 4-byte NOPs.
fn append_code_padding(data: &mut Vec<u8>, mut padding: u64) {
    if padding % 2 == 1 {
        data.push(0);
        padding -= 1;
    }
    while !padding.is_multiple_of(4) {
        data.extend_from_slice(&0x0001u16.to_le_bytes());
        padding -= 2;
    }
    while padding >= 4 {
        data.extend_from_slice(&0x0000_0013u32.to_le_bytes());
        padding -= 4;
    }
}

// ---------------------------------------------------------------------------
// Expression evaluation
// ---------------------------------------------------------------------------

struct EvalContext<'a> {
    layout: &'a Layout,
    section: usize,
    pc: u64,
    order: usize,
    line: usize,
    column: usize,
    allow_labels: bool,
    pcrel_records: Option<&'a HashMap<(usize, u64), PcrelRecord>>,
    last_pcrel: Option<&'a HashMap<usize, PcrelRecord>>,
}

#[derive(Debug, Clone, Copy)]
struct PcrelRecord {
    pc: u64,
    target: i128,
}

fn eval_in_layout(
    layout: &Layout,
    expr: &Expr,
    order: usize,
    line: usize,
    column: usize,
) -> Result<i128, AsmError> {
    let ctx = EvalContext {
        layout,
        section: layout.current_section,
        pc: layout.address(line, column)?,
        order,
        line,
        column,
        allow_labels: true,
        pcrel_records: None,
        last_pcrel: None,
    };
    eval_expr(&ctx, expr, &mut Vec::new())
}

fn eval_expr(
    ctx: &EvalContext<'_>,
    expr: &Expr,
    resolving: &mut Vec<(String, usize)>,
) -> Result<i128, AsmError> {
    match expr {
        Expr::Const(value) => Ok(*value),
        Expr::CurrentLocation => Ok(ctx.pc as i128),
        Expr::Symbol(name) => resolve_symbol(ctx, name, resolving),
        Expr::Local { number, forward } => resolve_local(ctx, *number, *forward),
        Expr::Unary { op, value } => {
            let value = eval_expr(ctx, value, resolving)?;
            match op {
                UnaryOp::Plus => Ok(value),
                UnaryOp::Neg => Ok((value as i64).wrapping_neg() as i128),
                UnaryOp::Not => Ok((!(value as u64) as i64) as i128),
                UnaryOp::LogicalNot => Ok(if value as i64 == 0 { 1 } else { 0 }),
            }
        }
        Expr::Binary { op, lhs, rhs } => {
            let lhs = eval_expr(ctx, lhs, resolving)?;
            let rhs = eval_expr(ctx, rhs, resolving)?;
            match op {
                BinaryOp::Add => Ok((lhs as i64).wrapping_add(rhs as i64) as i128),
                BinaryOp::Sub => Ok((lhs as i64).wrapping_sub(rhs as i64) as i128),
                BinaryOp::Mul => Ok((lhs as i64).wrapping_mul(rhs as i64) as i128),
                BinaryOp::Div => {
                    let rhs = rhs as i64;
                    if rhs == 0 {
                        Err(AsmError::at(
                            ctx.line,
                            ctx.column,
                            "division by zero in expression",
                        ))
                    } else {
                        Ok((lhs as i64).checked_div(rhs).unwrap_or(i64::MIN) as i128)
                    }
                }
                BinaryOp::Mod => {
                    let rhs = rhs as i64;
                    if rhs == 0 {
                        Err(AsmError::at(
                            ctx.line,
                            ctx.column,
                            "remainder by zero in expression",
                        ))
                    } else {
                        Ok((lhs as i64).checked_rem(rhs).unwrap_or(0) as i128)
                    }
                }
                BinaryOp::Shl | BinaryOp::Shr => {
                    let shift = (rhs as u64 & 63) as u32;
                    let value = lhs as u64;
                    Ok(if *op == BinaryOp::Shl {
                        value.wrapping_shl(shift) as i64 as i128
                    } else {
                        (value >> shift) as i64 as i128
                    })
                }
                BinaryOp::And => Ok(((lhs as u64) & (rhs as u64)) as i64 as i128),
                BinaryOp::Or => Ok(((lhs as u64) | (rhs as u64)) as i64 as i128),
                BinaryOp::OrNot => Ok(((lhs as u64) | !(rhs as u64)) as i64 as i128),
                BinaryOp::Xor => Ok(((lhs as u64) ^ (rhs as u64)) as i64 as i128),
                BinaryOp::Eq => Ok(if (lhs as i64) == (rhs as i64) { -1 } else { 0 }),
                BinaryOp::Ne => Ok(if (lhs as i64) != (rhs as i64) { -1 } else { 0 }),
                BinaryOp::Lt => Ok(if (lhs as i64) < (rhs as i64) { -1 } else { 0 }),
                BinaryOp::Gt => Ok(if (lhs as i64) > (rhs as i64) { -1 } else { 0 }),
                BinaryOp::Le => Ok(if (lhs as i64) <= (rhs as i64) { -1 } else { 0 }),
                BinaryOp::Ge => Ok(if (lhs as i64) >= (rhs as i64) { -1 } else { 0 }),
                BinaryOp::LogicalAnd => Ok(if (lhs as i64) != 0 && (rhs as i64) != 0 {
                    1
                } else {
                    0
                }),
                BinaryOp::LogicalOr => Ok(if (lhs as i64) != 0 || (rhs as i64) != 0 {
                    1
                } else {
                    0
                }),
            }
        }
        Expr::Reloc { kind, value } => match kind {
            RelocKind::Hi => {
                let value = eval_expr(ctx, value, resolving)?;
                Ok(high_part(value))
            }
            RelocKind::Lo => {
                let value = eval_expr(ctx, value, resolving)?;
                Ok(low_part(value))
            }
            RelocKind::PcrelHi => {
                let target = eval_expr(ctx, value, resolving)?;
                Ok(high_part(target - ctx.pc as i128))
            }
            RelocKind::PcrelLo => eval_pcrel_lo(ctx, value, resolving),
        },
    }
}

fn resolve_symbol(
    ctx: &EvalContext<'_>,
    name: &str,
    resolving: &mut Vec<(String, usize)>,
) -> Result<i128, AsmError> {
    if let Some(label) = ctx.layout.labels.get(name) {
        if ctx.allow_labels {
            return Ok(label.address as i128);
        }
        return Err(AsmError::at(
            ctx.line,
            ctx.column,
            format!("symbol `{name}` has no absolute value at layout time"),
        ));
    }

    if let Some(defs) = ctx.layout.equs.get(name)
        && let Some(def) = select_equ(defs, name, ctx.order, resolving)
    {
        if resolving
            .iter()
            .any(|(n, order)| n == name && *order == def.order)
        {
            return Err(AsmError::at(
                ctx.line,
                ctx.column,
                format!("recursive `.equ` definition involving `{name}`"),
            ));
        }
        resolving.push((name.to_string(), def.order));
        // Evaluate the definition at its own statement order.  Definitions
        // already being resolved are excluded from selection, which makes
        // `.set y, y + 1` refer to the previous `y`, not itself, while still
        // allowing a numeric label immediately before the definition.
        let equ_ctx = EvalContext {
            layout: ctx.layout,
            section: ctx.section,
            pc: ctx.pc,
            order: def.order,
            line: ctx.line,
            column: ctx.column,
            allow_labels: ctx.allow_labels,
            pcrel_records: ctx.pcrel_records,
            last_pcrel: ctx.last_pcrel,
        };
        let result = eval_expr(&equ_ctx, &def.value, resolving);
        resolving.pop();
        return result;
    }

    Err(AsmError::at(
        ctx.line,
        ctx.column,
        format!("undefined symbol `{name}`"),
    ))
}

fn select_equ<'a>(
    defs: &'a [EquDef],
    name: &str,
    order: usize,
    resolving: &[(String, usize)],
) -> Option<&'a EquDef> {
    let not_resolving = |def: &EquDef| {
        !resolving
            .iter()
            .any(|(other, other_order)| other == name && *other_order == def.order)
    };
    defs.iter()
        .filter(|def| def.bound && def.order <= order && not_resolving(def))
        .max_by_key(|def| def.order)
        // Preserve the existing forward-reference behavior for ordinary
        // constants by falling back to the earliest bound definition.
        .or_else(|| {
            defs.iter()
                .filter(|def| def.bound && not_resolving(def))
                .min_by_key(|def| def.order)
        })
}

fn select_equ_any<'a>(
    defs: &'a [EquDef],
    name: &str,
    order: usize,
    resolving: &[(String, usize)],
) -> Option<&'a EquDef> {
    let not_resolving = |def: &EquDef| {
        !resolving
            .iter()
            .any(|(other, other_order)| other == name && *other_order == def.order)
    };
    defs.iter()
        .filter(|def| def.order <= order && not_resolving(def))
        .max_by_key(|def| def.order)
        .or_else(|| {
            defs.iter()
                .filter(|def| not_resolving(def))
                .min_by_key(|def| def.order)
        })
}

fn resolve_local(ctx: &EvalContext<'_>, number: u64, forward: bool) -> Result<i128, AsmError> {
    if !ctx.allow_labels {
        return Err(AsmError::at(
            ctx.line,
            ctx.column,
            format!(
                "local label `{number}{}` is not a constant",
                if forward { "f" } else { "b" }
            ),
        ));
    }
    let candidates = ctx.layout.local_labels.get(&number).ok_or_else(|| {
        AsmError::at(
            ctx.line,
            ctx.column,
            format!(
                "undefined local label `{number}{}`",
                if forward { "f" } else { "b" }
            ),
        )
    })?;

    let chosen = if forward {
        candidates
            .iter()
            .filter(|label| label.section == ctx.section && label.order > ctx.order)
            .min_by_key(|label| label.order)
    } else {
        candidates
            .iter()
            .filter(|label| label.section == ctx.section && label.order < ctx.order)
            .max_by_key(|label| label.order)
    };

    chosen.map(|label| label.address as i128).ok_or_else(|| {
        AsmError::at(
            ctx.line,
            ctx.column,
            format!(
                "undefined local label `{number}{}` (wrong direction or section)",
                if forward { "f" } else { "b" }
            ),
        )
    })
}

fn eval_pcrel_lo(
    ctx: &EvalContext<'_>,
    value: &Expr,
    resolving: &mut Vec<(String, usize)>,
) -> Result<i128, AsmError> {
    let anchor = eval_expr(ctx, value, resolving)?;
    let records = ctx.pcrel_records.ok_or_else(|| {
        AsmError::at(
            ctx.line,
            ctx.column,
            "%pcrel_lo is not valid in this context",
        )
    })?;

    if let Ok(anchor_u64) = u64::try_from(anchor)
        && let Some(record) = records.get(&(ctx.section, anchor_u64))
    {
        return Ok(low_part(record.target - record.pc as i128));
    }

    // LLVM requires `%pcrel_lo` to name the label attached to the matching
    // AUIPC.  Be slightly more forgiving and also accept the target symbol
    // itself, which is a common hand-written idiom.
    if let Some(last) = ctx.last_pcrel.and_then(|map| map.get(&ctx.section))
        && last.target == anchor
    {
        return Ok(low_part(last.target - last.pc as i128));
    }

    Err(AsmError::at(
        ctx.line,
        ctx.column,
        format!("%pcrel_lo operand resolves to {anchor:#x}, which has no matching %pcrel_hi"),
    ))
}

fn high_part(value: i128) -> i128 {
    (value + 0x800) & !0xfff
}

fn low_part(value: i128) -> i128 {
    value - high_part(value)
}

fn pcrel_delta_fits(delta: i128) -> bool {
    (i128::from(i32::MIN)..=i128::from(i32::MAX)).contains(&high_part(delta))
}

// ---------------------------------------------------------------------------
// Instruction sizing and pseudo-expansion
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn instruction_size(
    instruction: &Instruction,
    layout: &Layout,
    target: RiscVTarget,
    section: usize,
    address: u64,
    order: usize,
    line: usize,
    column: usize,
) -> Result<u64, AsmError> {
    let compressing = layout.options.c_enabled();
    if compressing && let Some(branch) = auto_compressed_branch(instruction, target.xlen) {
        let level = layout.relax.get(&order).copied().unwrap_or(0);
        return Ok(compressed_branch_size(&branch.mnemonic, level));
    }
    let size = raw_instruction_size(
        instruction,
        layout,
        target,
        section,
        address,
        order,
        line,
        column,
    )?;
    if compressing
        && !is_compressed_mnemonic(&instruction.mnemonic)
        && instruction.mnemonic != "unimp"
        && compressible_operands(instruction, layout, order)
    {
        // Size the instruction as it will be emitted: each word of its
        // expansion that has a compressed form takes two bytes.
        let mut records = HashMap::new();
        let mut last_pcrel = HashMap::new();
        let mut encoder = Encoder {
            layout,
            target,
            section,
            extensions: layout.options.extensions,
            pc: address,
            order,
            expected_size: size,
            line,
            column,
            records: &mut records,
            last_pcrel: &mut last_pcrel,
            relax_level: 0,
            relax_request: false,
        };
        if let Ok(words) = encoder.encode_uncompressed(instruction, address) {
            return Ok(words
                .into_iter()
                .map(|word| {
                    if encoder
                        .compress_instruction_word(instruction, word)
                        .is_some()
                    {
                        C_INSN_SIZE
                    } else {
                        INSN_SIZE
                    }
                })
                .sum());
        }
    }
    Ok(size)
}

/// Size of a compressible branch or jump at a relaxation level: the
/// 16-bit form, then the 32-bit one, then (for a conditional branch) an
/// inverted 16-bit branch over a `jal`.
fn compressed_branch_size(mnemonic: &str, level: u8) -> u64 {
    match (mnemonic, level) {
        (_, 0) => C_INSN_SIZE,
        ("c.beqz" | "c.bnez", 2..) => C_INSN_SIZE + INSN_SIZE,
        _ => INSN_SIZE,
    }
}

/// The 16-bit branch or jump LLVM emits (and relaxes as needed) for a
/// branch or jump to a label when compression is enabled.
fn auto_compressed_branch(instruction: &Instruction, xlen: Xlen) -> Option<Instruction> {
    let compressed_reg = |reg: &Reg| (8..=15).contains(&reg.0);
    let (mnemonic, operands): (&str, Vec<Operand>) = match (
        instruction.mnemonic.as_str(),
        instruction.operands.as_slice(),
    ) {
        ("j", [target]) => ("c.j", vec![target.clone()]),
        ("jal", [target]) if xlen == Xlen::X32 => ("c.jal", vec![target.clone()]),
        ("jal", [Operand::Reg(Reg(0)), target]) => ("c.j", vec![target.clone()]),
        ("jal", [Operand::Reg(Reg(1)), target]) if xlen == Xlen::X32 => {
            ("c.jal", vec![target.clone()])
        }
        ("beqz" | "bnez", [Operand::Reg(reg), target]) if compressed_reg(reg) => (
            if instruction.mnemonic == "beqz" {
                "c.beqz"
            } else {
                "c.bnez"
            },
            vec![Operand::Reg(*reg), target.clone()],
        ),
        ("beq" | "bne", [Operand::Reg(reg), Operand::Reg(Reg(0)), target])
        | ("beq" | "bne", [Operand::Reg(Reg(0)), Operand::Reg(reg), target])
            if compressed_reg(reg) =>
        {
            (
                if instruction.mnemonic == "beq" {
                    "c.beqz"
                } else {
                    "c.bnez"
                },
                vec![Operand::Reg(*reg), target.clone()],
            )
        }
        _ => return None,
    };
    let Some(Operand::Expr(target)) = operands.last() else {
        return None;
    };
    // As in LLVM, a bare symbol (relaxed later if out of range) or a
    // constant offset that fits; other expressions keep the 32-bit form.
    match target {
        Expr::Symbol(_) | Expr::Local { .. } => {}
        _ => {
            let mut offset = constant_value(target)?;
            if xlen == Xlen::X32 && (0..=i128::from(u32::MAX)).contains(&offset) {
                offset = i128::from(offset as u32 as i32);
            }
            let (min, max) = if mnemonic.starts_with("c.b") {
                (-256, 254)
            } else {
                (-2048, 2046)
            };
            if !(min..=max).contains(&offset) || offset % 2 != 0 {
                return None;
            }
        }
    }
    Some(Instruction {
        mnemonic: mnemonic.to_string(),
        operands,
    })
}

/// The value of an expression made only of literals.
fn constant_value(expr: &Expr) -> Option<i128> {
    match expr {
        Expr::Const(value) => Some(*value),
        Expr::Unary {
            op: UnaryOp::Neg,
            value,
        } => constant_value(value).map(|value| -value),
        Expr::Unary {
            op: UnaryOp::Plus,
            value,
        } => constant_value(value),
        _ => None,
    }
}

/// Whether every immediate is a constant when the instruction is parsed,
/// which is when LLVM compresses it.  Labels, `.`, relocation operators and
/// symbols not yet defined as constants leave the instruction uncompressed.
fn compressible_operands(instruction: &Instruction, layout: &Layout, order: usize) -> bool {
    fn constant(expr: &Expr, layout: &Layout, order: usize) -> bool {
        match expr {
            Expr::Const(_) => true,
            Expr::CurrentLocation | Expr::Local { .. } | Expr::Reloc { .. } => false,
            Expr::Symbol(name) => {
                !layout.labels.contains_key(name)
                    && layout
                        .equs
                        .get(name)
                        .is_some_and(|defs| defs.iter().any(|def| def.order < order))
                    && expr_location(expr, layout, order, &mut Vec::new()) == ExprLocation::Constant
            }
            Expr::Unary { value, .. } => constant(value, layout, order),
            Expr::Binary { lhs, rhs, .. } => {
                constant(lhs, layout, order) && constant(rhs, layout, order)
            }
        }
    }
    instruction.operands.iter().all(|operand| match operand {
        Operand::Reg(_) | Operand::FpReg(_) | Operand::Real(_) | Operand::RegList { .. } => true,
        Operand::VReg(_) | Operand::VMask => false,
        Operand::Expr(expr) | Operand::Mem { offset: expr, .. } => constant(expr, layout, order),
    })
}

#[allow(clippy::too_many_arguments)]
fn raw_instruction_size(
    instruction: &Instruction,
    layout: &Layout,
    target: RiscVTarget,
    section: usize,
    address: u64,
    order: usize,
    line: usize,
    column: usize,
) -> Result<u64, AsmError> {
    if let Some(level) = layout.relax.get(&order) {
        match instruction.mnemonic.as_str() {
            "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu" | "beqz" | "bnez" | "blez" | "bgez"
            | "bltz" | "bgtz" | "bgt" | "ble" | "bgtu" | "bleu" => return Ok(2 * INSN_SIZE),
            "c.beqz" | "c.bnez" if *level >= 2 => return Ok(C_INSN_SIZE + INSN_SIZE),
            "c.beqz" | "c.bnez" | "c.j" | "c.jal" => return Ok(INSN_SIZE),
            _ => {}
        }
    }
    if is_compressed_mnemonic(&instruction.mnemonic) {
        if !layout.options.c_enabled() {
            return Err(AsmError::at(
                line,
                column,
                format!(
                    "compressed instruction `{}` requires `.option rvc` or a target with the C extension",
                    instruction.mnemonic
                ),
            ));
        }
        return Ok(C_INSN_SIZE);
    }
    match instruction.mnemonic.as_str() {
        "li" => {
            if instruction.operands.len() != 2 {
                return Err(AsmError::at(line, column, "`li` expects two operands"));
            }
            let expr = expect_expr(&instruction.operands[1], line, column)?;
            let value = eval_li_expression(
                layout,
                section,
                address,
                order,
                line,
                column,
                expr,
            )
            .map_err(|_| {
                AsmError::at(
                    line,
                    column,
                    "`li` requires an absolute constant expression",
                )
            })?;
            check_li_range(value, target.xlen, line, column)?;
            let value = normalize_constant(value, target.xlen);
            Ok(load_const_ops(
                reg_from_operand(&instruction.operands[0], line, column)?,
                value,
                target.xlen,
                layout.options.extensions,
            )
            .len() as u64
                * INSN_SIZE)
        }
        "la" | "lla" => {
            if instruction.operands.len() != 2 {
                return Err(AsmError::at(line, column, "`la` expects two operands"));
            }
            let expr = expect_expr(&instruction.operands[1], line, column)?;
            if contains_current_location(expr)
                || expression_uses_current_location_equ(expr, layout, order)
            {
                return Ok(2 * INSN_SIZE);
            }
            if is_label_difference(expr) {
                let ctx = EvalContext {
                    layout,
                    section,
                    pc: address,
                    order,
                    line,
                    column,
                    allow_labels: true,
                    pcrel_records: None,
                    last_pcrel: None,
                };
                if let Ok(value) = eval_expr(&ctx, expr, &mut Vec::new()) {
                    if pcrel_delta_fits(value - address as i128) {
                        return Ok(2 * INSN_SIZE);
                    }
                    let value = normalize_constant(value, target.xlen);
                    return Ok(load_const_ops(
                        reg_from_operand(&instruction.operands[0], line, column)?,
                        value,
                        target.xlen,
                        layout.options.extensions,
                    )
                    .len() as u64
                        * INSN_SIZE);
                }
            }
            let ctx = EvalContext {
                layout,
                section,
                pc: address,
                order,
                line,
                column,
                allow_labels: false,
                pcrel_records: None,
                last_pcrel: None,
            };
            if let Ok(value) = eval_expr(&ctx, expr, &mut Vec::new()) {
                let value = normalize_constant(value, target.xlen);
                Ok(load_const_ops(
                    reg_from_operand(&instruction.operands[0], line, column)?,
                    value,
                    target.xlen,
                    layout.options.extensions,
                )
                .len() as u64
                    * INSN_SIZE)
            } else {
                Ok(2 * INSN_SIZE)
            }
        }
        "call" | "tail" | "jump" => Ok(2 * INSN_SIZE),
        "zext.h" | "zext.w" | "sext.b" | "sext.h" => {
            let enabled =
                layout
                    .options
                    .extensions
                    .intersects(match instruction.mnemonic.as_str() {
                        "zext.h" => Extensions::ZBB | Extensions::ZBKB,
                        "zext.w" => Extensions::ZBA,
                        _ => Extensions::ZBB,
                    });
            Ok(if enabled { INSN_SIZE } else { 2 * INSN_SIZE })
        }
        "lw" | "lh" | "lb" | "lhu" | "lbu" | "ld" | "lwu"
            if instruction.operands.len() == 2
                && matches!(instruction.operands[1], Operand::Expr(_)) =>
        {
            Ok(2 * INSN_SIZE)
        }
        "sw" | "sh" | "sb" | "sd"
            if instruction.operands.len() == 3
                && matches!(instruction.operands[1], Operand::Expr(_)) =>
        {
            Ok(2 * INSN_SIZE)
        }
        _ if fp_encode::is_symbolic_fp_memory(instruction) => Ok(2 * INSN_SIZE),
        _ if vector::is_vmsge_vx(&instruction.mnemonic) => {
            Ok(vector_encode::vmsge_vx_words(instruction) * INSN_SIZE)
        }
        "unimp" => Ok(if layout.options.c_enabled() {
            C_INSN_SIZE
        } else {
            INSN_SIZE
        }),
        _ => Ok(INSN_SIZE),
    }
}

fn check_li_range(value: i128, xlen: Xlen, line: usize, column: usize) -> Result<(), AsmError> {
    if xlen == Xlen::X32 && !(-(1i128 << 31)..=(i128::from(u32::MAX))).contains(&value) {
        return Err(AsmError::at(
            line,
            column,
            format!("RV32 constant {value} is out of range (-2147483648..=4294967295)"),
        ));
    }
    if xlen == Xlen::X64 && !(-(1i128 << 63)..=((1i128 << 64) - 1)).contains(&value) {
        return Err(AsmError::at(
            line,
            column,
            format!("RV64 constant {value} does not fit in 64 bits"),
        ));
    }
    Ok(())
}

fn normalize_constant(value: i128, xlen: Xlen) -> i64 {
    match xlen {
        Xlen::X32 => {
            // As in LLVM, a literal that fits in 32 bits is a signed RV32
            // value; wider literals are rejected before this point.
            if (-(1i128 << 31)..=(u32::MAX as i128)).contains(&value) {
                (value as u32) as i32 as i64
            } else {
                value as i64
            }
        }
        Xlen::X64 => value as u64 as i64,
    }
}

// ---------------------------------------------------------------------------
// Encoding
// ---------------------------------------------------------------------------

fn emit_pass(
    statements: &[Statement],
    layout: &Layout,
    target: RiscVTarget,
    instruction_sizes: &[u64],
    section_layouts: Vec<SectionLayout>,
) -> Result<Emitted<Vec<Section>>, AsmError> {
    let mut sections: Vec<Section> = section_layouts
        .into_iter()
        .map(|section| {
            // Reserve the final size so that output too large for memory is
            // an error rather than an abort.
            let mut data = Vec::new();
            usize::try_from(section.size)
                .ok()
                .filter(|size| *size as u64 <= crate::MAX_SECTION_SIZE)
                .and_then(|size| data.try_reserve_exact(size).ok())
                .ok_or_else(|| {
                    AsmError::new(
                        0,
                        format!(
                            "section `{}` is too large to assemble ({} bytes)",
                            section.name, section.size
                        ),
                    )
                })?;
            Ok(Section {
                name: section.name,
                base_address: section.base,
                data,
            })
        })
        .collect::<Result<_, AsmError>>()?;
    let mut current_section = 0usize;
    let mut records: HashMap<(usize, u64), PcrelRecord> = HashMap::new();
    let mut last_pcrel: HashMap<usize, PcrelRecord> = HashMap::new();
    let mut options = OptionState::new(target);
    let mut relax = Vec::new();

    for (index, statement) in statements.iter().enumerate() {
        match &statement.kind {
            StatementKind::Label(_) => {}
            StatementKind::Directive(directive) => {
                if options.apply(directive, target.xlen, statement.line, statement.column)? {
                    continue;
                }
                emit_directive(
                    directive,
                    &mut sections,
                    &mut current_section,
                    layout,
                    index,
                    statement.line,
                    statement.column,
                )?;
            }
            StatementKind::Instruction(instruction) => {
                let base = sections[current_section].base_address;
                let offset = sections[current_section].data.len() as u64;
                let address = base.checked_add(offset).ok_or_else(|| {
                    AsmError::at(
                        statement.line,
                        statement.column,
                        "instruction address overflows u64",
                    )
                })?;
                let mut encoder = Encoder {
                    layout,
                    target,
                    section: current_section,
                    extensions: options.extensions,
                    pc: address,
                    order: index,
                    expected_size: instruction_sizes[index],
                    line: statement.line,
                    column: statement.column,
                    records: &mut records,
                    last_pcrel: &mut last_pcrel,
                    relax_level: layout.relax.get(&index).copied().unwrap_or(0),
                    relax_request: false,
                };
                let bytes = match encoder.encode_bytes(instruction, address) {
                    Ok(bytes) => bytes,
                    // As in LLVM, every branch is checked against the same
                    // layout: one that does not fit keeps its size for the
                    // rest of this pass and is relaxed afterwards.
                    Err(_) if encoder.relax_request => {
                        relax.push(index);
                        vec![0; instruction_sizes[index] as usize]
                    }
                    Err(error) => return Err(error),
                };
                let actual_size = bytes.len() as u64;
                if actual_size != instruction_sizes[index] {
                    return Err(AsmError::at(
                        statement.line,
                        statement.column,
                        format!(
                            "internal error: instruction `{}` predicted {} bytes but encoded {}",
                            instruction.mnemonic, instruction_sizes[index], actual_size
                        ),
                    ));
                }
                sections[current_section].data.extend_from_slice(&bytes);
            }
        }
    }

    // `.equ` entries can be collected before layout and are not output.
    for (index, section) in sections.iter().enumerate() {
        let expected = layout.sections[index].size;
        if section.data.len() as u64 != expected {
            return Err(AsmError::new(
                0,
                format!(
                    "internal error: section `{}` has {} bytes, expected {}",
                    section.name,
                    section.data.len(),
                    expected
                ),
            ));
        }
    }

    if !relax.is_empty() {
        return Ok(Emitted::Relax(relax));
    }
    Ok(Emitted::Done(sections))
}

#[allow(clippy::too_many_arguments)]
fn emit_directive(
    directive: &Directive,
    sections: &mut [Section],
    current_section: &mut usize,
    layout: &Layout,
    order: usize,
    line: usize,
    column: usize,
) -> Result<(), AsmError> {
    match directive {
        Directive::Section(name) => {
            *current_section = layout
                .sections
                .iter()
                .position(|section| section.name == *name)
                .ok_or_else(|| AsmError::at(line, column, format!("unknown section `{name}`")))?;
        }
        Directive::Global(_)
        | Directive::Equ { .. }
        | Directive::Ignored
        | Directive::OptionRvc(_)
        | Directive::OptionArchModify(_)
        | Directive::OptionArchSet { .. }
        | Directive::OptionPush
        | Directive::OptionPop => {}
        Directive::Align {
            power,
            fill,
            max_skip,
        }
        | Directive::Balign {
            alignment: power,
            fill,
            max_skip,
        } => {
            let offset = sections[*current_section].data.len() as u64;
            let pc = sections[*current_section]
                .base_address
                .checked_add(offset)
                .ok_or_else(|| AsmError::at(line, column, "directive address overflows u64"))?;
            let ctx = EvalContext {
                layout,
                section: *current_section,
                pc,
                order,
                line,
                column,
                allow_labels: true,
                pcrel_records: None,
                last_pcrel: None,
            };
            let value = eval_expr(&ctx, power, &mut Vec::new())?;
            let is_align = matches!(directive, Directive::Align { .. });
            let alignment = if is_align {
                let power = u32::try_from(value)
                    .ok()
                    .filter(|p| *p < 64)
                    .ok_or_else(|| AsmError::at(line, column, ".align power must be in 0..63"))?;
                1u64 << power
            } else {
                balign_alignment(value, line, column)?
            };
            let mut padding = if alignment == 0 {
                0
            } else {
                padding_for(offset, alignment)
            };
            if let Some(max_skip) = max_skip {
                let max_skip = eval_expr(&ctx, max_skip, &mut Vec::new())?;
                padding = apply_max_skip(padding, max_skip, line, column)?;
            }
            let explicit_fill = if let Some(fill) = fill {
                Some(eval_expr(&ctx, fill, &mut Vec::new())? as u8)
            } else {
                None
            };
            if let Some(fill) = explicit_fill {
                sections[*current_section]
                    .data
                    .extend(std::iter::repeat_n(fill, padding as usize));
            } else if sections[*current_section].name == ".text" {
                append_code_padding(&mut sections[*current_section].data, padding);
            } else {
                sections[*current_section]
                    .data
                    .extend(std::iter::repeat_n(0u8, padding as usize));
            }
        }
        Directive::Byte(values) => {
            for value in values {
                let ctx = directive_ctx(layout, sections, *current_section, order, line, column)?;
                reject_narrow_data_expression(value, layout, order, line, column, ".byte")?;
                let had_reloc = expr_contains_reloc(value);
                let stripped = strip_reloc_modifiers(value);
                let value = eval_expr(&ctx, &stripped, &mut Vec::new())?;
                if !had_reloc {
                    check_data_range(value, 8, ".byte", line, column)?;
                }
                sections[*current_section].data.push(value as u8);
            }
        }
        Directive::Short(values) => {
            for value in values {
                let ctx = directive_ctx(layout, sections, *current_section, order, line, column)?;
                reject_narrow_data_expression(value, layout, order, line, column, ".half")?;
                let had_reloc = expr_contains_reloc(value);
                let stripped = strip_reloc_modifiers(value);
                let value = eval_expr(&ctx, &stripped, &mut Vec::new())?;
                if !had_reloc {
                    check_data_range(value, 16, ".half", line, column)?;
                }
                sections[*current_section]
                    .data
                    .extend_from_slice(&(value as u16).to_le_bytes());
            }
        }
        Directive::Word(values) => {
            for value in values {
                let ctx = directive_ctx(layout, sections, *current_section, order, line, column)?;
                reject_invalid_data_expression(
                    value,
                    layout,
                    order,
                    line,
                    column,
                    ".word",
                )?;
                let stripped = strip_reloc_modifiers(value);
                let value = eval_expr(&ctx, &stripped, &mut Vec::new())?;
                check_data_range(value, 32, ".word", line, column)?;
                sections[*current_section]
                    .data
                    .extend_from_slice(&(value as u32).to_le_bytes());
            }
        }
        Directive::Dword(values) => {
            for value in values {
                let ctx = directive_ctx(layout, sections, *current_section, order, line, column)?;
                reject_invalid_data_expression(
                    value,
                    layout,
                    order,
                    line,
                    column,
                    ".dword",
                )?;
                let stripped = strip_reloc_modifiers(value);
                let value = eval_expr(&ctx, &stripped, &mut Vec::new())?;
                check_data_range(value, 64, ".dword", line, column)?;
                sections[*current_section]
                    .data
                    .extend_from_slice(&(value as u64).to_le_bytes());
            }
        }
        Directive::Space { size, fill } => {
            let ctx = directive_ctx(layout, sections, *current_section, order, line, column)?;
            let size = eval_expr(&ctx, size, &mut Vec::new())?;
            let size = usize::try_from(size)
                .map_err(|_| AsmError::at(line, column, ".space size must be non-negative"))?;
            let fill = if let Some(fill) = fill {
                eval_expr(&ctx, fill, &mut Vec::new())? as u8
            } else {
                0
            };
            sections[*current_section]
                .data
                .extend(std::iter::repeat_n(fill, size));
        }
        Directive::Fill { count, size, value } => {
            let ctx = directive_ctx(layout, sections, *current_section, order, line, column)?;
            let count = eval_expr(&ctx, count, &mut Vec::new())?;
            let count = usize::try_from(count)
                .map_err(|_| AsmError::at(line, column, ".fill count must be non-negative"))?;
            let size = match size {
                Some(size) => {
                    let value = eval_expr(&ctx, size, &mut Vec::new())?;
                    if value < 0 {
                        0
                    } else {
                        usize::try_from(value)
                            .ok()
                            .filter(|size| *size > 0)
                            .ok_or_else(|| {
                                AsmError::at(line, column, ".fill size must be positive")
                            })?
                            .min(8)
                    }
                }
                None => 1,
            };
            let value = match value {
                Some(value) => {
                    // The fill value must be absolute: constants and label
                    // differences are fine, a bare address is not.
                    let mut value_ctx =
                        directive_ctx(layout, sections, *current_section, order, line, column)?;
                    value_ctx.allow_labels = data_expr_class(
                        value,
                        layout,
                        order,
                        &mut Vec::new(),
                    ) == DataExprClass::Absolute;
                    eval_expr(&value_ctx, value, &mut Vec::new())? as u64
                }
                None => 0,
            };
            for _ in 0..count {
                sections[*current_section]
                    .data
                    .extend_from_slice(&value.to_le_bytes()[..size]);
            }
        }
        Directive::Ascii(strings) => {
            for string in strings {
                sections[*current_section].data.extend_from_slice(string);
            }
        }
        Directive::Asciz(strings) => {
            for string in strings {
                sections[*current_section].data.extend_from_slice(string);
                sections[*current_section].data.push(0);
            }
        }
    }
    Ok(())
}

fn directive_ctx<'a>(
    layout: &'a Layout,
    sections: &[Section],
    section: usize,
    order: usize,
    line: usize,
    column: usize,
) -> Result<EvalContext<'a>, AsmError> {
    let offset = sections[section].data.len() as u64;
    let pc = sections[section]
        .base_address
        .checked_add(offset)
        .ok_or_else(|| AsmError::at(line, column, "directive address overflows u64"))?;
    Ok(EvalContext {
        layout,
        section,
        pc,
        order,
        line,
        column,
        allow_labels: true,
        pcrel_records: None,
        last_pcrel: None,
    })
}

fn check_data_range(
    value: i128,
    bits: u32,
    directive: &str,
    line: usize,
    column: usize,
) -> Result<(), AsmError> {
    let signed_min = -(1i128 << (bits - 1));
    let unsigned_max = (1i128 << bits) - 1;
    if (signed_min..=unsigned_max).contains(&value) {
        Ok(())
    } else {
        Err(AsmError::at(
            line,
            column,
            format!("{directive} value {value} is out of range ({signed_min}..={unsigned_max})"),
        ))
    }
}

struct Encoder<'a> {
    layout: &'a Layout,
    target: RiscVTarget,
    section: usize,
    /// Extensions enabled at this instruction (target plus `.option`).
    extensions: Extensions,
    pc: u64,
    order: usize,
    expected_size: u64,
    line: usize,
    column: usize,
    records: &'a mut HashMap<(usize, u64), PcrelRecord>,
    last_pcrel: &'a mut HashMap<usize, PcrelRecord>,
    /// Relaxation level of this instruction (see `Layout::relax`).
    relax_level: u8,
    /// Set when a branch target is out of range and relaxation can help.
    relax_request: bool,
}

impl Encoder<'_> {
    fn err(&self, message: impl Into<String>) -> AsmError {
        AsmError::at(self.line, self.column, message)
    }

    fn eval(&self, expr: &Expr, pc: u64) -> Result<i128, AsmError> {
        let ctx = EvalContext {
            layout: self.layout,
            section: self.section,
            pc,
            order: self.order,
            line: self.line,
            column: self.column,
            allow_labels: true,
            pcrel_records: Some(self.records),
            last_pcrel: Some(self.last_pcrel),
        };
        eval_expr(&ctx, expr, &mut Vec::new())
    }

    /// LLVM's `fixImmediateForRV32`: on RV32 a value that fits in 32 bits
    /// unsigned is taken as its sign-extended 32-bit value, before the range
    /// check of a signed immediate field (so `0xffffffff` is `-1`).
    fn signed_imm(&self, value: i128) -> i128 {
        if self.target.xlen == Xlen::X32 && (0..=i128::from(u32::MAX)).contains(&value) {
            i128::from(value as u32 as i32)
        } else {
            value
        }
    }

    fn eval_constant(&self, expr: &Expr) -> Result<i128, AsmError> {
        let ctx = EvalContext {
            layout: self.layout,
            section: self.section,
            pc: self.pc,
            // `eval_constant` is used for `li`/`la`, where `.` is the
            // current instruction address.
            order: self.order,
            line: self.line,
            column: self.column,
            allow_labels: false,
            pcrel_records: None,
            last_pcrel: None,
        };
        eval_expr(&ctx, expr, &mut Vec::new())
    }

    fn eval_operand_checked(
        &self,
        expr: &Expr,
        allowed_relocs: &[RelocKind],
        message: &str,
    ) -> Result<i128, AsmError> {
        if !instruction_expr_is_valid(expr, self.layout, self.order, allowed_relocs) {
            return Err(self.err(message));
        }
        let expr = fold_reloc_addends(expr, self.layout, self.order);
        self.eval(&expr, self.pc)
    }

    fn record_pcrel(&mut self, pc: u64, target: i128) {
        let record = PcrelRecord { pc, target };
        self.records.insert((self.section, pc), record);
        self.last_pcrel.insert(self.section, record);
    }

    fn require_rv64(&self, mnemonic: &str) -> Result<(), AsmError> {
        if self.target.xlen != Xlen::X64 {
            return Err(self.err(format!("`{mnemonic}` is only available on RV64")));
        }
        Ok(())
    }

    fn require_extension(&self, extension: Extensions, name: &str) -> Result<(), AsmError> {
        // Modern RISC-V toolchains imply Zicsr and Zifencei; keep the
        // flags in `Extensions` for callers but do not require explicit
        // spelling in an ISA string.
        if extension == Extensions::ZICSR || extension == Extensions::ZIFENCEI {
            return Ok(());
        }
        if !self.extensions.contains(extension) {
            return Err(self.err(format!(
                "instruction requires the `{name}` extension (not enabled for this target)"
            )));
        }
        Ok(())
    }

    /// Multiplication is available with `M` or its `Zmmul` subset.
    fn require_multiply(&self) -> Result<(), AsmError> {
        if !self
            .extensions
            .intersects(Extensions::M | Extensions::ZMMUL)
        {
            return Err(self.err(
                "instruction requires the `M` or `Zmmul` extension (not enabled for this target)",
            ));
        }
        Ok(())
    }

    fn encode_bytes(&mut self, instruction: &Instruction, pc: u64) -> Result<Vec<u8>, AsmError> {
        if self.extensions.contains(Extensions::E) {
            self.check_embedded_registers(instruction)?;
        }
        let compressing = self.extensions.has_compressed();
        if compressing && let Some(branch) = auto_compressed_branch(instruction, self.target.xlen) {
            return self.encode_bytes(&branch, pc);
        }
        if self.relax_level > 0
            && let Some(bytes) = self.encode_relaxed(instruction, pc)?
        {
            return Ok(bytes);
        }
        if is_compressed_mnemonic(&instruction.mnemonic) {
            if !self.extensions.has_compressed() {
                return Err(self.err(format!(
                    "compressed instruction `{}` requires `.option rvc` or a target with the C extension",
                    instruction.mnemonic
                )));
            }
            let halfword = self.encode_compressed(instruction, pc)?;
            return Ok(halfword.to_le_bytes().to_vec());
        }
        if instruction.mnemonic == "unimp" {
            self.expect_operands(instruction, 0)?;
            if self.extensions.has_compressed() {
                return Ok(0u16.to_le_bytes().to_vec());
            }
            return Ok(0xc000_1073u32.to_le_bytes().to_vec());
        }
        let words = self.encode_uncompressed(instruction, pc)?;
        let compress = compressing && compressible_operands(instruction, self.layout, self.order);
        let mut bytes = Vec::with_capacity(words.len() * 4);
        for word in words {
            match compress
                .then(|| self.compress_instruction_word(instruction, word))
                .flatten()
            {
                Some(halfword) => bytes.extend_from_slice(&halfword.to_le_bytes()),
                None => bytes.extend_from_slice(&word.to_le_bytes()),
            }
        }
        Ok(bytes)
    }

    /// RV32E/RV64E have only `x0`-`x15`.
    fn check_embedded_registers(&self, instruction: &Instruction) -> Result<(), AsmError> {
        let high = |reg: &Reg| reg.0 >= 16;
        let bad = instruction.operands.iter().any(|operand| match operand {
            Operand::Reg(reg) => high(reg),
            Operand::Mem { base, .. } => high(base),
            Operand::RegList { items, .. } => items
                .iter()
                .any(|(first, last)| high(first) || last.as_ref().is_some_and(high)),
            Operand::Expr(_)
            | Operand::FpReg(_)
            | Operand::Real(_)
            | Operand::VReg(_)
            | Operand::VMask => false,
        });
        if bad {
            return Err(self.err("register x16-x31 does not exist on RV32E/RV64E"));
        }
        Ok(())
    }

    /// The 16-bit encoding LLVM's compression patterns give a 32-bit
    /// instruction word, if any.
    fn compress_word(&mut self, word: u32) -> Option<u16> {
        if let Some(candidate) = self.zcb_candidate(word) {
            return self.encode_compressed(&candidate, self.pc).ok();
        }
        let opcode = word & 0x7f;
        if matches!(opcode, 0x07 | 0x27) {
            return self.compress_fp_word(word);
        }
        let rd = ((word >> 7) & 31) as u8;
        let funct3 = (word >> 12) & 7;
        let rs1 = ((word >> 15) & 31) as u8;
        let rs2 = ((word >> 20) & 31) as u8;
        let funct7 = word >> 25;
        let imm_i = i128::from((word as i32) >> 20);
        let imm_s = i128::from((((word & 0xfe00_0000) as i32) >> 20) | ((word >> 7) & 31) as i32);
        let shamt = i128::from((word >> 20) & 0x3f);
        // The function field of the shift-immediate encodings.
        let top6 = word >> 26;
        let rv64 = self.target.xlen == Xlen::X64;
        let c = |r: u8| (8..=15).contains(&r);
        // `ld`/`sd` exist on RV32 as even-register pairs with Zclsd.
        let pair =
            |r: u8| rv64 || (self.extensions.contains(Extensions::ZCLSD) && r.is_multiple_of(2));
        let reg = |r: u8| Operand::Reg(Reg(r));
        let imm = |v: i128| Operand::Expr(Expr::Const(v));
        let mem = |base: u8, offset: i128| Operand::Mem {
            base: Reg(base),
            offset: Expr::Const(offset),
        };
        let simm6 = |v: i128| (-32..=31).contains(&v);
        let fits = |v: i128, max: i128, scale: i128| (0..=max).contains(&v) && v % scale == 0;
        let (mnemonic, operands): (&str, Vec<Operand>) = match (opcode, funct3, funct7) {
            (0x13, 0, _) => {
                if rd == 0 && rs1 == 0 && imm_i == 0 {
                    ("c.nop", vec![])
                } else if c(rd) && rs1 == 2 && imm_i != 0 && fits(imm_i, 1020, 4) {
                    ("c.addi4spn", vec![reg(rd), reg(2), imm(imm_i)])
                } else if rd != 0 && rs1 == 0 && simm6(imm_i) {
                    ("c.li", vec![reg(rd), imm(imm_i)])
                } else if rd != 0 && rd == rs1 && imm_i != 0 && simm6(imm_i) {
                    ("c.addi", vec![reg(rd), imm(imm_i)])
                } else if rd == 2
                    && rs1 == 2
                    && imm_i != 0
                    && imm_i % 16 == 0
                    && (-512..=496).contains(&imm_i)
                {
                    ("c.addi16sp", vec![reg(2), imm(imm_i)])
                } else if rd != 0 && rs1 != 0 && imm_i == 0 {
                    ("c.mv", vec![reg(rd), reg(rs1)])
                } else {
                    return None;
                }
            }
            (0x1b, 0, _) if rv64 && rd != 0 && rs1 == 0 && simm6(imm_i) => {
                ("c.li", vec![reg(rd), imm(imm_i)])
            }
            (0x1b, 0, _) if rv64 && rd != 0 && rd == rs1 && simm6(imm_i) => {
                ("c.addiw", vec![reg(rd), imm(imm_i)])
            }
            (0x37, _, _) => {
                let upper = i128::from(word >> 12);
                if rd == 0 || rd == 2 || !((1..=31).contains(&upper) || upper >= 0xfffe0) {
                    return None;
                }
                ("c.lui", vec![reg(rd), imm(upper)])
            }
            (0x13, 1, _)
                if top6 == 0 && rd != 0 && rd == rs1 && shamt != 0 && (rv64 || shamt < 32) =>
            {
                ("c.slli", vec![reg(rd), imm(shamt)])
            }
            (0x13, 5, _)
                if (top6 == 0 || top6 == 0x10)
                    && c(rd)
                    && rd == rs1
                    && shamt != 0
                    && (rv64 || shamt < 32) =>
            {
                let name = if top6 != 0 { "c.srai" } else { "c.srli" };
                (name, vec![reg(rd), imm(shamt)])
            }
            (0x13, 7, _) if c(rd) && rd == rs1 && simm6(imm_i) => {
                ("c.andi", vec![reg(rd), imm(imm_i)])
            }
            (0x33, 0, 0) => {
                if rd != 0 && rs1 == 0 && rs2 != 0 {
                    ("c.mv", vec![reg(rd), reg(rs2)])
                } else if rd != 0 && rs2 == 0 && rs1 != 0 {
                    ("c.mv", vec![reg(rd), reg(rs1)])
                } else if rd != 0 && rd == rs1 && rs2 != 0 {
                    ("c.add", vec![reg(rd), reg(rs2)])
                } else if rd != 0 && rd == rs2 && rs1 != 0 {
                    ("c.add", vec![reg(rd), reg(rs1)])
                } else {
                    return None;
                }
            }
            (0x33, 0, 0x20) if c(rd) && rd == rs1 && c(rs2) => ("c.sub", vec![reg(rd), reg(rs2)]),
            (0x33, 4 | 6 | 7, 0) | (0x3b, 0, 0) => {
                let name = match (opcode, funct3) {
                    (0x33, 4) => "c.xor",
                    (0x33, 6) => "c.or",
                    (0x33, 7) => "c.and",
                    _ if rv64 => "c.addw",
                    _ => return None,
                };
                if c(rd) && rd == rs1 && c(rs2) {
                    (name, vec![reg(rd), reg(rs2)])
                } else if c(rd) && rd == rs2 && c(rs1) {
                    (name, vec![reg(rd), reg(rs1)])
                } else {
                    return None;
                }
            }
            (0x3b, 0, 0x20) if rv64 && c(rd) && rd == rs1 && c(rs2) => {
                ("c.subw", vec![reg(rd), reg(rs2)])
            }
            (0x03, 2, _) if c(rd) && c(rs1) && fits(imm_i, 124, 4) => {
                ("c.lw", vec![reg(rd), mem(rs1, imm_i)])
            }
            (0x03, 2, _) if rd != 0 && rs1 == 2 && fits(imm_i, 252, 4) => {
                ("c.lwsp", vec![reg(rd), mem(2, imm_i)])
            }
            (0x03, 3, _) if pair(rd) && c(rd) && c(rs1) && fits(imm_i, 248, 8) => {
                ("c.ld", vec![reg(rd), mem(rs1, imm_i)])
            }
            (0x03, 3, _) if pair(rd) && rd != 0 && rs1 == 2 && fits(imm_i, 504, 8) => {
                ("c.ldsp", vec![reg(rd), mem(2, imm_i)])
            }
            (0x23, 2, _) if c(rs2) && c(rs1) && fits(imm_s, 124, 4) => {
                ("c.sw", vec![reg(rs2), mem(rs1, imm_s)])
            }
            (0x23, 2, _) if rs1 == 2 && fits(imm_s, 252, 4) => {
                ("c.swsp", vec![reg(rs2), mem(2, imm_s)])
            }
            (0x23, 3, _) if pair(rs2) && c(rs2) && c(rs1) && fits(imm_s, 248, 8) => {
                ("c.sd", vec![reg(rs2), mem(rs1, imm_s)])
            }
            (0x23, 3, _) if pair(rs2) && rs1 == 2 && fits(imm_s, 504, 8) => {
                ("c.sdsp", vec![reg(rs2), mem(2, imm_s)])
            }
            (0x67, 0, _) if imm_i == 0 && rs1 != 0 && rd <= 1 => {
                (if rd == 0 { "c.jr" } else { "c.jalr" }, vec![reg(rs1)])
            }
            _ if word == 0x0010_0073 => ("c.ebreak", vec![]),
            _ => return None,
        };
        let instruction = Instruction {
            mnemonic: mnemonic.to_string(),
            operands,
        };
        self.encode_compressed(&instruction, self.pc).ok()
    }

    fn encode_compressed(&mut self, instruction: &Instruction, pc: u64) -> Result<u16, AsmError> {
        if let Some(result) = self.encode_zc(instruction) {
            return result;
        }
        let mnemonic = instruction.mnemonic.as_str();
        match mnemonic {
            "c.nop" if instruction.operands.len() == 1 => {
                // `c.nop imm` with a non-zero imm is a HINT (`c.addi x0, imm`).
                let imm = self.c_immediate(instruction, 0, "c.nop immediate", -32, 31, 1)?;
                if imm == 0 {
                    return Err(self.err("`c.nop` immediate must be non-zero (use `c.nop`)"));
                }
                let bits = imm as u32 & 0x3f;
                Ok(0x0001 | (((bits >> 5) & 1) << 12) as u16 | ((bits & 0x1f) << 2) as u16)
            }
            "c.nop" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x0001)
            }
            "c.unimp" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x0000)
            }
            "c.ebreak" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x9002)
            }
            "c.fld" | "c.fsd" | "c.fldsp" | "c.fsdsp" | "c.flw" | "c.fsw" | "c.flwsp"
            | "c.fswsp" => self.encode_compressed_fp(instruction),
            "c.addi4spn" => {
                self.expect_operands(instruction, 3)?;
                let rd = self.compressed_reg_operand(instruction, 0)?;
                let base = self.reg_operand(instruction, 1)?;
                if base != 2 {
                    return Err(self.err("`c.addi4spn` base must be `sp`"));
                }
                let imm = self.c_immediate(instruction, 2, "c.addi4spn immediate", 4, 1020, 4)?;
                let u = imm as u32;
                Ok((((u >> 4) & 3) << 11
                    | ((u >> 6) & 0xf) << 7
                    | ((u >> 2) & 1) << 6
                    | ((u >> 3) & 1) << 5
                    | (rd as u32) << 2) as u16)
            }
            "c.lw" | "c.sw" => {
                self.expect_operands(instruction, 2)?;
                let reg = self.compressed_reg_operand(instruction, 0)?;
                let base_raw = self.mem_operand(instruction, 1)?.1;
                let base = compressed_reg(base_raw).ok_or_else(|| {
                    self.err("memory base must be a compressed register (x8..x15)")
                })?;
                let imm = self.c_mem_immediate(instruction, 1, 0, 124, 4)?;
                let u = imm as u32;
                let funct3 = if mnemonic == "c.lw" { 2u16 } else { 6u16 };
                Ok(funct3 << 13
                    | (((u >> 3) & 7) << 10) as u16
                    | (((u >> 2) & 1) << 6) as u16
                    | (((u >> 6) & 1) << 5) as u16
                    | (base as u16) << 7
                    | (reg as u16) << 2)
            }
            "c.ld" | "c.sd" => {
                self.expect_operands(instruction, 2)?;
                let reg = self.compressed_reg_operand(instruction, 0)?;
                self.require_rv64_or_pair(mnemonic, reg + 8)?;
                let base_raw = self.mem_operand(instruction, 1)?.1;
                let base = compressed_reg(base_raw).ok_or_else(|| {
                    self.err("memory base must be a compressed register (x8..x15)")
                })?;
                let imm = self.c_mem_immediate(instruction, 1, 0, 248, 8)?;
                let u = imm as u32;
                let funct3 = if mnemonic == "c.ld" { 3u16 } else { 7u16 };
                Ok(funct3 << 13
                    | (((u >> 3) & 7) << 10) as u16
                    | (((u >> 6) & 3) << 5) as u16
                    | (base as u16) << 7
                    | (reg as u16) << 2)
            }
            "c.addi" | "c.li" | "c.slli" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                let (imm, funct3, opcode) = if mnemonic == "c.slli" {
                    let max = self.shamt_limit();
                    (
                        self.c_immediate(instruction, 1, "c.slli shift amount", 0, max as i128, 1)?,
                        0u16,
                        2u16,
                    )
                } else {
                    let imm = self.c_immediate(
                        instruction,
                        1,
                        if mnemonic == "c.addi" {
                            "c.addi immediate"
                        } else {
                            "c.li immediate"
                        },
                        -32,
                        31,
                        1,
                    )?;
                    (imm, if mnemonic == "c.addi" { 0u16 } else { 2u16 }, 1u16)
                };
                let bits = imm as u32 & 0x3f;
                Ok(funct3 << 13
                    | (((bits >> 5) & 1) << 12) as u16
                    | (rd as u16) << 7
                    | ((bits & 0x1f) << 2) as u16
                    | opcode)
            }
            "c.slli64" => {
                self.expect_operands(instruction, 1)?;
                let rd = self.reg_operand(instruction, 0)?;
                Ok(0x0002 | (rd as u16) << 7)
            }
            "c.addi16sp" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                if rd != 2 {
                    return Err(self.err("`c.addi16sp` requires `sp`"));
                }
                let imm =
                    self.c_immediate(instruction, 1, "c.addi16sp immediate", -512, 496, 16)?;
                if imm == 0 {
                    return Err(self.err("`c.addi16sp` immediate must be non-zero"));
                }
                let u = imm as u32;
                Ok(0x6001
                    | (((u >> 9) & 1) << 12) as u16
                    | (2u16 << 7)
                    | (((u >> 4) & 1) << 6) as u16
                    | (((u >> 6) & 1) << 5) as u16
                    | (((u >> 7) & 3) << 3) as u16
                    | (((u >> 5) & 1) << 2) as u16)
            }
            "c.addiw" => {
                self.require_rv64(mnemonic)?;
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                if rd == 0 {
                    return Err(self.err("`c.addiw` destination must be non-zero"));
                }
                let imm = self.c_immediate(instruction, 1, "c.addiw immediate", -32, 31, 1)?;
                let bits = imm as u32 & 0x3f;
                Ok(0x2001
                    | (((bits >> 5) & 1) << 12) as u16
                    | (rd as u16) << 7
                    | ((bits & 0x1f) << 2) as u16)
            }
            "c.lui" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                // `c.lui x0, imm` is a HINT.
                if rd == 2 {
                    return Err(self.err("`c.lui` destination must not be `sp`"));
                }
                let expr = self.expr_operand(instruction, 1)?;
                let value = self.eval_operand_checked(
                    expr,
                    &[],
                    "`c.lui` immediate must be an integer constant",
                )?;
                let in_range = (1..=31).contains(&value) || (0xfffe0..=0xfffff).contains(&value);
                if !in_range {
                    return Err(self.err(format!(
                        "`c.lui` immediate {value} is out of range (1..=31 or 0xfffe0..=0xfffff)"
                    )));
                }
                let u = value as u32 & 0x3f;
                Ok(0x6001
                    | (((u >> 5) & 1) << 12) as u16
                    | (rd as u16) << 7
                    | ((u & 0x1f) << 2) as u16)
            }
            "c.srli" | "c.srai" | "c.andi" => {
                self.expect_operands(instruction, 2)?;
                let rs1 = self.compressed_reg_operand(instruction, 0)?;
                let base = 0x8000u16 | (rs1 as u16) << 7;
                if mnemonic == "c.andi" {
                    let imm = self.c_immediate(instruction, 1, "c.andi immediate", -32, 31, 1)?;
                    let u = imm as u32 & 0x3f;
                    Ok(
                        base | 0x0800
                            | (((u >> 5) & 1) << 12) as u16
                            | ((u & 0x1f) << 2) as u16
                            | 1,
                    )
                } else {
                    let max = self.shamt_limit();
                    let imm = self.c_immediate(
                        instruction,
                        1,
                        if mnemonic == "c.srli" {
                            "c.srli shift amount"
                        } else {
                            "c.srai shift amount"
                        },
                        0,
                        max as i128,
                        1,
                    )?;
                    let funct2 = if mnemonic == "c.srai" { 0x0400 } else { 0 };
                    Ok(base
                        | funct2
                        | (((imm as u32 >> 5) & 1) << 12) as u16
                        | ((imm as u32 & 0x1f) << 2) as u16
                        | 1)
                }
            }
            "c.srli64" | "c.srai64" => {
                self.expect_operands(instruction, 1)?;
                let rs1 = self.compressed_reg_operand(instruction, 0)?;
                let funct2 = if mnemonic == "c.srai64" { 0x0400 } else { 0 };
                Ok(0x8001 | funct2 | (rs1 as u16) << 7)
            }
            "c.sub" | "c.xor" | "c.or" | "c.and" | "c.subw" | "c.addw" => {
                if matches!(mnemonic, "c.subw" | "c.addw") {
                    self.require_rv64(mnemonic)?;
                }
                self.expect_operands(instruction, 2)?;
                let rd = self.compressed_reg_operand(instruction, 0)?;
                let rs2 = self.compressed_reg_operand(instruction, 1)?;
                let (word, funct) = match mnemonic {
                    "c.sub" => (0, 0),
                    "c.xor" => (0, 1),
                    "c.or" => (0, 2),
                    "c.and" => (0, 3),
                    "c.subw" => (1, 0),
                    "c.addw" => (1, 1),
                    _ => unreachable!(),
                };
                Ok(0x8001
                    | (word << 12)
                    | 0x0c00
                    | (rd as u16) << 7
                    | (funct << 5)
                    | (rs2 as u16) << 2)
            }
            "c.j" | "c.jal" => {
                if mnemonic == "c.jal" && self.target.xlen != Xlen::X32 {
                    return Err(self.err("`c.jal` is only available on RV32"));
                }
                self.expect_operands(instruction, 1)?;
                let target = self.expr_operand(instruction, 0)?;
                let delta = self.c_target(target, pc, -2048, 2046, mnemonic)?;
                let funct3 = if mnemonic == "c.jal" { 1u16 } else { 5u16 };
                Ok(enc_cj(funct3, delta))
            }
            "c.beqz" | "c.bnez" => {
                self.expect_operands(instruction, 2)?;
                let rs1 = self.compressed_reg_operand(instruction, 0)?;
                let target = self.expr_operand(instruction, 1)?;
                let delta = self.c_target(target, pc, -256, 254, mnemonic)?;
                let funct3 = if mnemonic == "c.beqz" { 6u16 } else { 7u16 };
                Ok(enc_cb(funct3, rs1, delta))
            }
            "c.jr" => {
                self.expect_operands(instruction, 1)?;
                let rs = self.reg_operand(instruction, 0)?;
                if rs == 0 {
                    return Err(self.err("`c.jr` source must be non-zero"));
                }
                Ok(0x8002 | (rs as u16) << 7)
            }
            "c.jalr" => {
                self.expect_operands(instruction, 1)?;
                let rs = self.reg_operand(instruction, 0)?;
                if rs == 0 {
                    return Err(self.err("`c.jalr` source must be non-zero"));
                }
                Ok(0x9002 | (rs as u16) << 7)
            }
            "c.mv" | "c.add" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                let rs = self.reg_operand(instruction, 1)?;
                if rs == 0 {
                    return Err(self.err(format!("`{mnemonic}` source must be non-zero")));
                }
                let base = if mnemonic == "c.mv" {
                    0x8002u16
                } else {
                    0x9002u16
                };
                Ok(base | (rd as u16) << 7 | (rs as u16) << 2)
            }
            "c.lwsp" | "c.ldsp" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                if mnemonic == "c.ldsp" {
                    self.require_rv64_or_pair(mnemonic, rd)?;
                }
                if rd == 0 {
                    return Err(self.err(format!("`{mnemonic}` destination must be non-zero")));
                }
                self.stack_base(instruction, 1)?;
                let (max, step, funct3) = if mnemonic == "c.lwsp" {
                    (252, 4, 2u16)
                } else {
                    (504, 8, 3u16)
                };
                let imm = self.c_mem_immediate(instruction, 1, 0, max, step)?;
                let u = imm as u32;
                if mnemonic == "c.lwsp" {
                    Ok(funct3 << 13
                        | (((u >> 5) & 1) << 12) as u16
                        | (rd as u16) << 7
                        | (((u >> 2) & 7) << 4) as u16
                        | (((u >> 6) & 3) << 2) as u16
                        | 2)
                } else {
                    Ok(funct3 << 13
                        | (((u >> 5) & 1) << 12) as u16
                        | (rd as u16) << 7
                        | (((u >> 3) & 3) << 5) as u16
                        | (((u >> 6) & 7) << 2) as u16
                        | 2)
                }
            }
            "c.swsp" | "c.sdsp" => {
                self.expect_operands(instruction, 2)?;
                let rs = self.reg_operand(instruction, 0)?;
                if mnemonic == "c.sdsp" {
                    self.require_rv64_or_pair(mnemonic, rs)?;
                }
                self.stack_base(instruction, 1)?;
                let (max, step, funct3) = if mnemonic == "c.swsp" {
                    (252, 4, 6u16)
                } else {
                    (504, 8, 7u16)
                };
                let imm = self.c_mem_immediate(instruction, 1, 0, max, step)?;
                let u = imm as u32;
                if mnemonic == "c.swsp" {
                    Ok(funct3 << 13
                        | (((u >> 2) & 0xf) << 9) as u16
                        | (((u >> 6) & 3) << 7) as u16
                        | (rs as u16) << 2
                        | 2)
                } else {
                    Ok(funct3 << 13
                        | (((u >> 3) & 7) << 10) as u16
                        | (((u >> 6) & 7) << 7) as u16
                        | (rs as u16) << 2
                        | 2)
                }
            }
            _ => Err(self.err(format!("unknown RISC-V instruction `{mnemonic}`"))),
        }
    }

    fn encode_uncompressed(
        &mut self,
        instruction: &Instruction,
        pc: u64,
    ) -> Result<Vec<u32>, AsmError> {
        if let Some(word) = self.encode_ext(instruction) {
            return word.map(|word| vec![word]);
        }
        let mnemonic = instruction.mnemonic.as_str();
        match mnemonic {
            _ if fp::is_fp_mnemonic(mnemonic) => self.encode_fp(instruction),
            _ if vector::is_vector_mnemonic(mnemonic) => self.encode_vector(instruction),
            "nop" => {
                self.expect_operands(instruction, 0)?;
                Ok(vec![enc_i(0x13, 0, 0, 0, 0)])
            }
            "mv" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                let rs = self.reg_operand(instruction, 1)?;
                Ok(vec![enc_i(0x13, 0, rd, rs, 0)])
            }
            "not" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                let rs = self.reg_operand(instruction, 1)?;
                Ok(vec![enc_i(0x13, 4, rd, rs, -1)])
            }
            "neg" => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                let rs = self.reg_operand(instruction, 1)?;
                Ok(vec![enc_r(0x33, 0, 0x20, rd, 0, rs)])
            }
            "j" => {
                self.expect_operands(instruction, 1)?;
                let target = self.expr_operand(instruction, 0)?;
                Ok(vec![self.encode_jal(0, target, pc)?])
            }
            "jr" => self.encode_jr(instruction),
            "ret" => {
                self.expect_operands(instruction, 0)?;
                Ok(vec![enc_i(0x67, 0, 0, 1, 0)])
            }
            "rdcycle" | "rdtime" | "rdinstret" | "rdcycleh" | "rdtimeh" | "rdinstreth" => {
                self.encode_counter_read(instruction)
            }
            "zext.b" => {
                self.expect_operands(instruction, 2)?;
                Ok(vec![enc_i(
                    0x13,
                    7,
                    self.reg_operand(instruction, 0)?,
                    self.reg_operand(instruction, 1)?,
                    255,
                )])
            }
            "zext.h" | "sext.b" | "sext.h" => self.encode_extend_pseudo(instruction, mnemonic),
            "zext.w" => {
                self.require_rv64(mnemonic)?;
                self.encode_extend_pseudo(instruction, mnemonic)
            }
            "li" => self.encode_li(instruction),
            "la" | "lla" => self.encode_la(instruction, pc),
            "call" => self.encode_call(instruction, pc, 1),
            "tail" => {
                // With Zicfilp, indirect tail calls must use `t2` (x7).
                let temp = if self.extensions.contains(Extensions::ZICFILP) {
                    7
                } else {
                    6
                };
                self.encode_call(instruction, pc, temp)
            }
            "jump" => self.encode_jump(instruction, pc),
            "beqz" | "bnez" | "blez" | "bgez" | "bltz" | "bgtz" => {
                self.encode_branch_zero(instruction, pc)
            }
            "bgt" | "ble" | "bgtu" | "bleu" => self.encode_branch_swapped(instruction, pc),
            "seqz" | "snez" | "sltz" | "sgtz" => self.encode_set_zero(instruction),
            "sgt" | "sgtu" => self.encode_sgt(instruction),
            "csrr" | "csrw" | "csrs" | "csrc" | "csrwi" | "csrsi" | "csrci" => {
                self.encode_csr_pseudo(instruction)
            }
            "lb" | "lh" | "lw" | "ld" | "lbu" | "lhu" | "lwu"
                if instruction.operands.len() == 2
                    && matches!(instruction.operands[1], Operand::Expr(_)) =>
            {
                self.encode_symbol_load(instruction)
            }
            "sb" | "sh" | "sw" | "sd"
                if instruction.operands.len() == 3
                    && matches!(instruction.operands[1], Operand::Expr(_)) =>
            {
                self.encode_symbol_store(instruction)
            }
            _ => {
                let word = self.encode_real(instruction, pc)?;
                Ok(vec![word])
            }
        }
    }

    fn encode_li(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        let expr = self.expr_operand(instruction, 1)?;
        let value = eval_li_expression(
            self.layout,
            self.section,
            self.pc,
            self.order,
            self.line,
            self.column,
            expr,
        )
            .map_err(|_| self.err("`li` requires an absolute constant expression"))?;
        check_li_range(value, self.target.xlen, self.line, self.column)?;
        let value = normalize_constant(value, self.target.xlen);
        Ok(load_const_ops(rd, value, self.target.xlen, self.extensions))
    }

    fn encode_la(&mut self, instruction: &Instruction, pc: u64) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        let expr = self.expr_operand(instruction, 1)?;
        if is_label_difference(expr) {
            let value = self.eval(expr, self.pc)?;
            let delta = value - self.pc as i128;
            if pcrel_delta_fits(delta) {
                let high = high_part(delta);
                let low = low_part(delta);
                self.record_pcrel(self.pc, value);
                let ops = vec![
                    enc_u(0x17, rd, ((high >> 12) & 0xfffff) as u32),
                    enc_i(0x13, 0, rd, rd, low as i32),
                ];
                return Ok(ops);
            }
            let value = normalize_constant(value, self.target.xlen);
            let mut ops = load_const_ops(rd, value, self.target.xlen, self.extensions);
            let expected = self.expected_size as usize;
            if ops.len() * INSN_SIZE as usize > expected {
                return Err(self.err(format!(
                    "label difference requires {} bytes, but only {expected} were predicted",
                    ops.len() * INSN_SIZE as usize
                )));
            }
            while ops.len() * (INSN_SIZE as usize) < expected {
                ops.push(enc_i(0x13, 0, 0, 0, 0));
            }
            return Ok(ops);
        }
        if !contains_current_location(expr)
            && !expression_uses_current_location_equ(expr, self.layout, self.order)
            && let Ok(value) = self.eval_constant(expr)
        {
            check_li_range(value, self.target.xlen, self.line, self.column)?;
            let value = normalize_constant(value, self.target.xlen);
            return Ok(load_const_ops(rd, value, self.target.xlen, self.extensions));
        }

        let (target, high, low) = self.pcrel_parts(expr, pc)?;
        self.record_pcrel(pc, target);
        Ok(vec![enc_u(0x17, rd, high), enc_i(0x13, 0, rd, rd, low)])
    }

    fn encode_call(
        &mut self,
        instruction: &Instruction,
        pc: u64,
        temp_reg: u8,
    ) -> Result<Vec<u32>, AsmError> {
        let operands = instruction.operands.len();
        let (target_expr, temp_reg) = match operands {
            1 => (self.expr_operand(instruction, 0)?, temp_reg),
            2 => (
                self.expr_operand(instruction, 1)?,
                self.reg_operand(instruction, 0)?,
            ),
            _ => {
                return Err(self.err(format!(
                    "`{}` expects one or two operands",
                    instruction.mnemonic
                )));
            }
        };
        if operands == 2 && instruction.mnemonic == "tail" {
            return Err(self.err("`tail` expects one operand"));
        }
        if !matches!(target_expr, Expr::Symbol(_) | Expr::Local { .. }) {
            return Err(self.err(format!(
                "`{}` target must be a symbol",
                instruction.mnemonic
            )));
        }
        if contains_current_location(target_expr) {
            return Err(self.err(format!(
                "`.` is not a valid target for `{}`",
                instruction.mnemonic
            )));
        }
        // Constants and differences of addresses are offsets from the call;
        // labels and `.`-derived symbols are addresses.
        let target_is_address =
            expr_is_address(target_expr, self.layout, self.order, &mut Vec::new());
        let (target, high, low) = self.pcrel_parts_with_kind(target_expr, pc, target_is_address)?;
        self.record_pcrel(pc, target);
        let dest = if operands == 2 {
            temp_reg
        } else if instruction.mnemonic == "call" {
            1
        } else {
            0
        };
        Ok(vec![
            enc_u(0x17, temp_reg, high),
            enc_i(0x67, 0, dest, temp_reg, low),
        ])
    }

    fn encode_jump(&mut self, instruction: &Instruction, pc: u64) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 2)?;
        let target_expr = self.expr_operand(instruction, 0)?;
        if !matches!(target_expr, Expr::Symbol(_) | Expr::Local { .. }) {
            return Err(self.err("`jump` target must be a symbol"));
        }
        let temp_reg = self.reg_operand(instruction, 1)?;
        let location = expr_location(target_expr, self.layout, self.order, &mut Vec::new());
        if location == ExprLocation::Constant {
            return Err(self.err("operand must be a valid jump target"));
        }
        let target_is_address = location == ExprLocation::Address;
        let (target, high, low) = self.pcrel_parts_with_kind(target_expr, pc, target_is_address)?;
        self.record_pcrel(pc, target);
        Ok(vec![
            enc_u(0x17, temp_reg, high),
            enc_i(0x67, 0, 0, temp_reg, low),
        ])
    }

    fn encode_extend_pseudo(
        &mut self,
        instruction: &Instruction,
        mnemonic: &str,
    ) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        let rs = self.reg_operand(instruction, 1)?;
        let width = u32::from(self.target.xlen.bits());
        let (shift, signed) = match mnemonic {
            "zext.h" => (width - 16, false),
            "zext.w" => (width - 32, false),
            "sext.b" => (width - 8, true),
            "sext.h" => (width - 16, true),
            _ => unreachable!(),
        };
        let shift = shift as i32;
        let second = if signed {
            enc_i(0x13, 5, rd, rd, shift | 0x400)
        } else {
            enc_i(0x13, 5, rd, rd, shift)
        };
        Ok(vec![enc_i(0x13, 1, rd, rs, shift), second])
    }

    fn encode_counter_read(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        self.require_extension(Extensions::ZICSR, "Zicsr")?;
        self.expect_operands(instruction, 1)?;
        let rd = self.reg_operand(instruction, 0)?;
        let csr = match instruction.mnemonic.as_str() {
            "rdcycle" => 0xc00,
            "rdtime" => 0xc01,
            "rdinstret" => 0xc02,
            "rdcycleh" => 0xc80,
            "rdtimeh" => 0xc81,
            "rdinstreth" => 0xc82,
            _ => unreachable!(),
        };
        if csr >= 0xc80 && self.target.xlen != Xlen::X32 {
            return Err(self.err(format!(
                "`{}` is only available on RV32",
                instruction.mnemonic
            )));
        }
        Ok(vec![enc_i(0x73, 2, rd, 0, csr)])
    }

    fn encode_branch_zero(
        &mut self,
        instruction: &Instruction,
        pc: u64,
    ) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 2)?;
        let rs = self.reg_operand(instruction, 0)?;
        let target = self.expr_operand(instruction, 1)?;
        let (funct3, rs1, rs2) = match instruction.mnemonic.as_str() {
            "beqz" => (0, rs, 0),
            "bnez" => (1, rs, 0),
            "blez" => (5, 0, rs),
            "bgez" => (5, rs, 0),
            "bltz" => (4, rs, 0),
            "bgtz" => (4, 0, rs),
            _ => unreachable!(),
        };
        Ok(vec![self.encode_branch(funct3, rs1, rs2, target, pc)?])
    }

    fn encode_branch_swapped(
        &mut self,
        instruction: &Instruction,
        pc: u64,
    ) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 3)?;
        let funct3 = match instruction.mnemonic.as_str() {
            "bgt" => 4,
            "ble" => 5,
            "bgtu" => 6,
            "bleu" => 7,
            _ => unreachable!(),
        };
        let left = self.reg_operand(instruction, 0)?;
        let right = self.reg_operand(instruction, 1)?;
        let target = self.expr_operand(instruction, 2)?;
        Ok(vec![self.encode_branch(funct3, right, left, target, pc)?])
    }

    fn encode_set_zero(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        let rs = self.reg_operand(instruction, 1)?;
        let word = match instruction.mnemonic.as_str() {
            "seqz" => enc_i(0x13, 3, rd, rs, 1),
            "snez" => enc_r(0x33, 3, 0, rd, 0, rs),
            "sltz" => enc_r(0x33, 2, 0, rd, rs, 0),
            "sgtz" => enc_r(0x33, 2, 0, rd, 0, rs),
            _ => unreachable!(),
        };
        Ok(vec![word])
    }

    fn encode_sgt(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        self.expect_operands(instruction, 3)?;
        let funct3 = if instruction.mnemonic == "sgt" { 2 } else { 3 };
        Ok(vec![enc_r(
            0x33,
            funct3,
            0,
            self.reg_operand(instruction, 0)?,
            self.reg_operand(instruction, 2)?,
            self.reg_operand(instruction, 1)?,
        )])
    }

    fn encode_csr_pseudo(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        self.require_extension(Extensions::ZICSR, "Zicsr")?;
        self.expect_operands(instruction, 2)?;
        let word = match instruction.mnemonic.as_str() {
            "csrr" => {
                let rd = self.reg_operand(instruction, 0)?;
                let csr = self.csr_operand(instruction, 1)?;
                enc_i(0x73, 2, rd, 0, csr)
            }
            "csrw" | "csrs" | "csrc" => {
                let csr = self.csr_operand(instruction, 0)?;
                match instruction.operands.get(1) {
                    Some(Operand::Reg(reg)) => {
                        let funct3 = match instruction.mnemonic.as_str() {
                            "csrw" => 1,
                            "csrs" => 2,
                            "csrc" => 3,
                            _ => unreachable!(),
                        };
                        enc_i(0x73, funct3, 0, reg.0, csr)
                    }
                    Some(Operand::Expr(_)) => {
                        let zimm = self.zimm_operand(instruction, 1)?;
                        let funct3 = match instruction.mnemonic.as_str() {
                            "csrw" => 5,
                            "csrs" => 6,
                            "csrc" => 7,
                            _ => unreachable!(),
                        };
                        enc_i(0x73, funct3, 0, zimm, csr)
                    }
                    _ => {
                        return Err(self.err(format!(
                            "operand 2 of `{}` must be a register or immediate",
                            instruction.mnemonic
                        )));
                    }
                }
            }
            "csrwi" | "csrsi" | "csrci" => {
                let csr = self.csr_operand(instruction, 0)?;
                let zimm = self.zimm_operand(instruction, 1)?;
                let funct3 = match instruction.mnemonic.as_str() {
                    "csrwi" => 5,
                    "csrsi" => 6,
                    "csrci" => 7,
                    _ => unreachable!(),
                };
                enc_i(0x73, funct3, 0, zimm, csr)
            }
            _ => unreachable!(),
        };
        Ok(vec![word])
    }

    fn encode_real(&mut self, instruction: &Instruction, pc: u64) -> Result<u32, AsmError> {
        let mnemonic = instruction.mnemonic.as_str();

        // R-type integer operations.
        let r_type = |funct3: u32, funct7: u32| -> Result<u32, AsmError> {
            self.expect_operands(instruction, 3)?;
            Ok(enc_r(
                0x33,
                funct3,
                funct7,
                self.reg_operand(instruction, 0)?,
                self.reg_operand(instruction, 1)?,
                self.reg_operand(instruction, 2)?,
            ))
        };

        let rv64_r_type = |funct3: u32, funct7: u32| -> Result<u32, AsmError> {
            self.require_rv64(mnemonic)?;
            self.expect_operands(instruction, 3)?;
            Ok(enc_r(
                0x3b,
                funct3,
                funct7,
                self.reg_operand(instruction, 0)?,
                self.reg_operand(instruction, 1)?,
                self.reg_operand(instruction, 2)?,
            ))
        };

        match mnemonic {
            "add" => r_type(0, 0),
            "sub" => r_type(0, 0x20),
            "sll" => r_type(1, 0),
            "slt" => r_type(2, 0),
            "sltu" => r_type(3, 0),
            "xor" => r_type(4, 0),
            "srl" => r_type(5, 0),
            "sra" => r_type(5, 0x20),
            "or" => r_type(6, 0),
            "and" => r_type(7, 0),
            "addw" => rv64_r_type(0, 0),
            "subw" => rv64_r_type(0, 0x20),
            "sllw" => rv64_r_type(1, 0),
            "srlw" => rv64_r_type(5, 0),
            "sraw" => rv64_r_type(5, 0x20),
            "mul" => {
                self.require_multiply()?;
                r_type(0, 1)
            }
            "mulh" => {
                self.require_multiply()?;
                r_type(1, 1)
            }
            "mulhsu" => {
                self.require_multiply()?;
                r_type(2, 1)
            }
            "mulhu" => {
                self.require_multiply()?;
                r_type(3, 1)
            }
            "div" => {
                self.require_extension(Extensions::M, "M")?;
                r_type(4, 1)
            }
            "divu" => {
                self.require_extension(Extensions::M, "M")?;
                r_type(5, 1)
            }
            "rem" => {
                self.require_extension(Extensions::M, "M")?;
                r_type(6, 1)
            }
            "remu" => {
                self.require_extension(Extensions::M, "M")?;
                r_type(7, 1)
            }
            "mulw" | "divw" | "divuw" | "remw" | "remuw" => {
                self.require_rv64(mnemonic)?;
                if mnemonic == "mulw" {
                    self.require_multiply()?;
                } else {
                    self.require_extension(Extensions::M, "M")?;
                }
                self.expect_operands(instruction, 3)?;
                let funct3 = match mnemonic {
                    "mulw" => 0,
                    "divw" => 4,
                    "divuw" => 5,
                    "remw" => 6,
                    "remuw" => 7,
                    _ => unreachable!(),
                };
                Ok(enc_r(
                    0x3b,
                    funct3,
                    1,
                    self.reg_operand(instruction, 0)?,
                    self.reg_operand(instruction, 1)?,
                    self.reg_operand(instruction, 2)?,
                ))
            }
            "addi" | "slti" | "sltiu" | "xori" | "ori" | "andi" => {
                self.expect_operands(instruction, 3)?;
                let funct3 = match mnemonic {
                    "addi" => 0,
                    "slti" => 2,
                    "sltiu" => 3,
                    "xori" => 4,
                    "ori" => 6,
                    "andi" => 7,
                    _ => unreachable!(),
                };
                let immediate = self.immediate_i12(instruction, 2)?;
                Ok(enc_i(
                    0x13,
                    funct3,
                    self.reg_operand(instruction, 0)?,
                    self.reg_operand(instruction, 1)?,
                    immediate,
                ))
            }
            "addiw" => {
                self.require_rv64(mnemonic)?;
                self.expect_operands(instruction, 3)?;
                let immediate = self.immediate_i12(instruction, 2)?;
                Ok(enc_i(
                    0x1b,
                    0,
                    self.reg_operand(instruction, 0)?,
                    self.reg_operand(instruction, 1)?,
                    immediate,
                ))
            }
            "slli" | "srli" | "srai" => self.encode_shift_imm(instruction, false),
            "slliw" | "srliw" | "sraiw" => self.encode_shift_imm(instruction, true),
            "lui" => self.encode_lui(instruction),
            "auipc" => self.encode_auipc(instruction, pc),
            "lb" | "lh" | "lw" | "ld" | "lbu" | "lhu" | "lwu" => self.encode_load(instruction),
            "sb" | "sh" | "sw" | "sd" => self.encode_store(instruction),
            "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu" => {
                self.expect_operands(instruction, 3)?;
                let funct3 = match mnemonic {
                    "beq" => 0,
                    "bne" => 1,
                    "blt" => 4,
                    "bge" => 5,
                    "bltu" => 6,
                    "bgeu" => 7,
                    _ => unreachable!(),
                };
                let rs1 = self.reg_operand(instruction, 0)?;
                let rs2 = self.reg_operand(instruction, 1)?;
                let target = self.expr_operand(instruction, 2)?;
                self.encode_branch(funct3, rs1, rs2, target, pc)
            }
            "jal" => {
                if instruction.operands.len() == 1 {
                    let target = self.expr_operand(instruction, 0)?;
                    self.encode_jal(1, target, pc)
                } else if instruction.operands.len() == 2 {
                    let rd = self.reg_operand(instruction, 0)?;
                    let target = self.expr_operand(instruction, 1)?;
                    self.encode_jal(rd, target, pc)
                } else {
                    Err(self.err("`jal` expects one or two operands"))
                }
            }
            "jalr" => self.encode_jalr(instruction),
            "ecall" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x0000_0073)
            }
            "ebreak" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x0010_0073)
            }
            "mret" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x3020_0073)
            }
            "sret" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x1020_0073)
            }
            "wfi" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x1050_0073)
            }
            "dret" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x7b20_0073)
            }
            "pause" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x0100_000f)
            }
            "sfence.vma" => {
                // `sfence.vma`, `sfence.vma rs1`, or `sfence.vma rs1, rs2`.
                if instruction.operands.len() > 2 {
                    return Err(self.err("`sfence.vma` expects at most two operands"));
                }
                let rs1 = match instruction.operands.len() {
                    0 => 0,
                    _ => self.reg_operand(instruction, 0)?,
                };
                let rs2 = match instruction.operands.len() {
                    2 => self.reg_operand(instruction, 1)?,
                    _ => 0,
                };
                Ok(enc_r(0x73, 0, 0x09, 0, rs1, rs2))
            }
            "fence" => self.encode_fence(instruction),
            "fence.tso" => {
                self.expect_operands(instruction, 0)?;
                Ok(0x8330_000f)
            }
            "fence.i" => {
                self.expect_operands(instruction, 0)?;
                self.require_extension(Extensions::ZIFENCEI, "Zifencei")?;
                Ok(0x0000_100f)
            }
            "csrrw" | "csrrs" | "csrrc" | "csrrwi" | "csrrsi" | "csrrci" => {
                self.encode_csr_real(instruction)
            }
            "sext.w" => {
                self.require_rv64(mnemonic)?;
                self.expect_operands(instruction, 2)?;
                Ok(enc_i(
                    0x1b,
                    0,
                    self.reg_operand(instruction, 0)?,
                    self.reg_operand(instruction, 1)?,
                    0,
                ))
            }
            "negw" => {
                self.require_rv64(mnemonic)?;
                self.expect_operands(instruction, 2)?;
                Ok(enc_r(
                    0x3b,
                    0,
                    0x20,
                    self.reg_operand(instruction, 0)?,
                    0,
                    self.reg_operand(instruction, 1)?,
                ))
            }
            _ => {
                if let Some(spec) = parse_amo_mnemonic(mnemonic) {
                    return self.encode_amo(instruction, spec);
                }
                Err(self.err(format!("unknown RISC-V instruction `{mnemonic}`")))
            }
        }
    }

    fn encode_shift_imm(
        &mut self,
        instruction: &Instruction,
        word_ops: bool,
    ) -> Result<u32, AsmError> {
        if word_ops {
            self.require_rv64(&instruction.mnemonic)?;
        }
        self.expect_operands(instruction, 3)?;
        let mnemonic = instruction.mnemonic.as_str();
        let (funct3, funct7, max_shamt) = match mnemonic {
            "slli" | "slliw" => (1, 0, if word_ops { 31 } else { self.shamt_limit() }),
            "srli" | "srliw" => (5, 0, if word_ops { 31 } else { self.shamt_limit() }),
            "srai" | "sraiw" => (5, 0x20, if word_ops { 31 } else { self.shamt_limit() }),
            _ => unreachable!(),
        };
        let shamt_expr = self.expr_operand(instruction, 2)?;
        let shamt = self.eval_operand_checked(
            shamt_expr,
            &[],
            &format!("shift amount for `{mnemonic}` must be an integer constant"),
        )?;
        let shamt = u32::try_from(shamt)
            .ok()
            .filter(|value| *value <= max_shamt)
            .ok_or_else(|| {
                self.err(format!(
                    "shift amount for `{mnemonic}` must be in 0..={max_shamt}"
                ))
            })?;
        let opcode = if word_ops { 0x1b } else { 0x13 };
        Ok(enc_i(
            opcode,
            funct3,
            self.reg_operand(instruction, 0)?,
            self.reg_operand(instruction, 1)?,
            (funct7 << 5) | shamt as i32,
        ))
    }

    fn shamt_limit(&self) -> u32 {
        if self.target.xlen == Xlen::X64 {
            63
        } else {
            31
        }
    }

    fn compressed_reg_operand(
        &self,
        instruction: &Instruction,
        index: usize,
    ) -> Result<u8, AsmError> {
        let reg = self.reg_operand(instruction, index)?;
        compressed_reg(reg).ok_or_else(|| {
            self.err(format!(
                "operand {} of `{}` must be a compressed register (x8..x15)",
                index + 1,
                instruction.mnemonic
            ))
        })
    }

    fn c_immediate(
        &mut self,
        instruction: &Instruction,
        index: usize,
        description: &str,
        min: i128,
        max: i128,
        step: u32,
    ) -> Result<i32, AsmError> {
        let expr = self.expr_operand(instruction, index)?;
        self.c_value(expr, description, min, max, step)
    }

    fn c_mem_immediate(
        &mut self,
        instruction: &Instruction,
        index: usize,
        min: i128,
        max: i128,
        step: u32,
    ) -> Result<i32, AsmError> {
        let (offset, _) = self.mem_operand(instruction, index)?;
        self.c_value(offset, "compressed memory offset", min, max, step)
    }

    fn c_value(
        &mut self,
        expr: &Expr,
        description: &str,
        min: i128,
        max: i128,
        step: u32,
    ) -> Result<i32, AsmError> {
        let value = self.eval_operand_checked(
            expr,
            &[],
            &format!("{description} must be an integer constant"),
        )?;
        let value = if min < 0 {
            self.signed_imm(value)
        } else {
            value
        };
        if value < min || value > max || value.rem_euclid(step as i128) != 0 {
            return Err(self.err(format!(
                "{description} {value} is out of range ({min}..={max}, multiple of {step})"
            )));
        }
        i32::try_from(value).map_err(|_| self.err("immediate does not fit in 32 bits"))
    }

    fn stack_base(&self, instruction: &Instruction, index: usize) -> Result<u8, AsmError> {
        let (_, base) = self.mem_operand(instruction, index)?;
        if base != 2 {
            return Err(self.err("compressed stack instruction requires `sp` as its base"));
        }
        Ok(base)
    }

    fn c_target(
        &mut self,
        expr: &Expr,
        pc: u64,
        min: i128,
        max: i128,
        mnemonic: &str,
    ) -> Result<i32, AsmError> {
        if expr_contains_reloc(expr)
            || matches!(
                data_expr_class(expr, self.layout, self.order, &mut Vec::new()),
                DataExprClass::Invalid | DataExprClass::NegativeAddress
            )
        {
            return Err(self.err(format!(
                "`{mnemonic}` target must be an address or integer offset"
            )));
        }
        let target = self.eval(expr, pc)?;
        let delta = if expr_is_address(expr, self.layout, self.order, &mut Vec::new()) {
            target - pc as i128
        } else {
            self.signed_imm(target)
        };
        if delta.rem_euclid(2) != 0 {
            return Err(self.err(format!("`{mnemonic}` target is not 2-byte aligned")));
        }
        if !(min..=max).contains(&delta) {
            self.relax_request = expr_is_address(expr, self.layout, self.order, &mut Vec::new());
            return Err(self.err(format!(
                "`{mnemonic}` target out of range (offset {delta}, range {min}..={max})"
            )));
        }
        Ok(delta as i32)
    }

    fn encode_lui(&mut self, instruction: &Instruction) -> Result<u32, AsmError> {
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        let expr = self.expr_operand(instruction, 1)?;
        if !instruction_expr_is_valid(expr, self.layout, self.order, &[RelocKind::Hi]) {
            return Err(self.err(
                "`lui` immediate must be an integer or a `%hi` relocation expression",
            ));
        }
        let expr = fold_reloc_addends(expr, self.layout, self.order);
        let field = match &expr {
            Expr::Reloc {
                kind: RelocKind::Hi,
                value,
            } => {
                let target = self.eval(value, self.pc)?;
                self.check_hi_rounding("%hi", target)?;
                ((high_part(target) >> 12) & 0xfffff) as u32
            }
            _ => u32::try_from(self.eval(&expr, self.pc)?)
                .ok()
                .filter(|value| *value <= 0xfffff)
                .ok_or_else(|| self.err("`lui` immediate must be in 0..=1048575"))?,
        };
        Ok(enc_u(0x37, rd, field))
    }

    fn encode_auipc(&mut self, instruction: &Instruction, pc: u64) -> Result<u32, AsmError> {
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        let expr = self.expr_operand(instruction, 1)?;
        if !instruction_expr_is_valid(expr, self.layout, self.order, &[RelocKind::PcrelHi]) {
            return Err(self.err(
                "`auipc` immediate must be an integer or a `%pcrel_hi` relocation expression",
            ));
        }
        let expr = fold_reloc_addends(expr, self.layout, self.order);
        match &expr {
            Expr::Reloc {
                kind: RelocKind::PcrelHi,
                value,
            } => {
                let target = self.eval(value, pc)?;
                let delta = target - pc as i128;
                if !pcrel_delta_fits(delta) {
                    return Err(self.err("PC-relative offset does not fit signed 32 bits"));
                }
                let high = high_part(delta);
                self.record_pcrel(pc, target);
                Ok(enc_u(0x17, rd, ((high >> 12) & 0xfffff) as u32))
            }
            _ => {
                let value = self.eval(&expr, pc)?;
                let value = u32::try_from(value)
                    .ok()
                    .filter(|value| *value <= 0xfffff)
                    .ok_or_else(|| self.err("`auipc` immediate must be in 0..=1048575"))?;
                Ok(enc_u(0x17, rd, value))
            }
        }
    }

    /// On RV64 `lui`/`auipc` sign-extend their result, so a `%hi` whose
    /// rounded value leaves the signed 32-bit range cannot be materialised.
    /// A linker rejects the same values as an out-of-range `R_RISCV_HI20`.
    fn check_hi_rounding(&self, name: &str, value: i128) -> Result<(), AsmError> {
        if self.target.xlen == Xlen::X64 {
            // Literals above `i64::MAX` denote the same 64-bit pattern as
            // their negative two's-complement value.
            let value = if (0..=i128::from(u64::MAX)).contains(&value) {
                i128::from(value as u64 as i64)
            } else {
                value
            };
            let rounded = value.checked_add(0x800).ok_or_else(|| {
                self.err(format!(
                    "`{name}` target {value:#x} overflows the address space"
                ))
            })?;
            if !(i128::from(i32::MIN)..=i128::from(i32::MAX)).contains(&rounded) {
                return Err(self.err(format!(
                    "`{name}` target {value:#x} rounds outside signed 32 bits on RV64"
                )));
            }
        }
        Ok(())
    }

    fn encode_load(&mut self, instruction: &Instruction) -> Result<u32, AsmError> {
        let mnemonic = instruction.mnemonic.as_str();
        let funct3 = match mnemonic {
            "lb" => 0,
            "lh" => 1,
            "lw" => 2,
            "ld" => 3,
            "lbu" => 4,
            "lhu" => 5,
            "lwu" => 6,
            _ => unreachable!(),
        };
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        if mnemonic == "ld" {
            self.require_rv64_or_zilsd(mnemonic, rd)?;
        } else if mnemonic == "lwu" {
            self.require_rv64(mnemonic)?;
        }
        let (offset, base) = self.mem_operand(instruction, 1)?;
        let immediate = self.i12_value(offset)?;
        Ok(enc_i(0x03, funct3, rd, base, immediate))
    }

    fn encode_store(&mut self, instruction: &Instruction) -> Result<u32, AsmError> {
        let mnemonic = instruction.mnemonic.as_str();
        let funct3 = match mnemonic {
            "sb" => 0,
            "sh" => 1,
            "sw" => 2,
            "sd" => 3,
            _ => unreachable!(),
        };
        self.expect_operands(instruction, 2)?;
        let source = self.reg_operand(instruction, 0)?;
        if mnemonic == "sd" {
            self.require_rv64_or_zilsd(mnemonic, source)?;
        }
        let (offset, base) = self.mem_operand(instruction, 1)?;
        let immediate = self.i12_value(offset)?;
        Ok(enc_s(0x23, funct3, source, base, immediate))
    }

    fn encode_symbol_load(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        let mnemonic = instruction.mnemonic.as_str();
        let funct3 = match mnemonic {
            "lb" => 0,
            "lh" => 1,
            "lw" => 2,
            "ld" => 3,
            "lbu" => 4,
            "lhu" => 5,
            "lwu" => 6,
            _ => unreachable!(),
        };
        if matches!(mnemonic, "ld" | "lwu") {
            self.require_rv64(mnemonic)?;
        }
        self.expect_operands(instruction, 2)?;
        let rd = self.reg_operand(instruction, 0)?;
        let expr = self.expr_operand(instruction, 1)?;
        if matches!(expr, Expr::Reloc { .. })
            || !expr_has_address_provenance(expr, self.layout, self.order, &mut Vec::new())
        {
            return Err(self.err("load from a symbol requires an address symbol"));
        }
        let (target, high, low) = self.pcrel_parts(expr, self.pc)?;
        self.record_pcrel(self.pc, target);
        Ok(vec![
            enc_u(0x17, rd, high),
            enc_i(0x03, funct3, rd, rd, low),
        ])
    }

    fn encode_symbol_store(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        let mnemonic = instruction.mnemonic.as_str();
        let funct3 = match mnemonic {
            "sb" => 0,
            "sh" => 1,
            "sw" => 2,
            "sd" => 3,
            _ => unreachable!(),
        };
        if mnemonic == "sd" {
            self.require_rv64(mnemonic)?;
        }
        self.expect_operands(instruction, 3)?;
        let source = self.reg_operand(instruction, 0)?;
        let expr = self.expr_operand(instruction, 1)?;
        if matches!(expr, Expr::Reloc { .. })
            || !expr_has_address_provenance(expr, self.layout, self.order, &mut Vec::new())
        {
            return Err(self.err("store to a symbol requires an address symbol"));
        }
        let temp = self.reg_operand(instruction, 2)?;
        let (target, high, low) = self.pcrel_parts(expr, self.pc)?;
        self.record_pcrel(self.pc, target);
        Ok(vec![
            enc_u(0x17, temp, high),
            enc_s(0x23, funct3, source, temp, low),
        ])
    }

    fn encode_jal(&mut self, rd: u8, target: &Expr, pc: u64) -> Result<u32, AsmError> {
        if expr_contains_reloc(target)
            || matches!(
                data_expr_class(target, self.layout, self.order, &mut Vec::new()),
                DataExprClass::Invalid | DataExprClass::NegativeAddress
            )
        {
            return Err(self.err("`jal` target must be an address or integer offset"));
        }
        let target_value = self.eval(target, pc)?;
        let target_is_address = expr_is_address(target, self.layout, self.order, &mut Vec::new());
        let delta = if target_is_address {
            target_value - pc as i128
        } else {
            self.signed_imm(target_value)
        };
        // Like LLVM, accept any 2-byte multiple even without C: a misaligned
        // target only traps when the branch is taken.
        let alignment = C_INSN_SIZE;
        if delta % alignment as i128 != 0 {
            return Err(self.err(format!(
                "`jal` target offset {delta} is not {alignment}-byte aligned"
            )));
        }
        if !(J_IMM_MIN..=J_IMM_MAX).contains(&delta) {
            return Err(self.err(format!(
                "`jal` target out of range (offset {delta}, range {J_IMM_MIN}..={J_IMM_MAX})"
            )));
        }
        Ok(enc_j(0x6f, rd, delta as i32))
    }

    /// The relaxed form of a branch, as LLVM emits it: an inverted branch
    /// over a `jal` for a conditional branch, the 32-bit instruction for a
    /// compressed one.
    fn encode_relaxed(
        &mut self,
        instruction: &Instruction,
        pc: u64,
    ) -> Result<Option<Vec<u8>>, AsmError> {
        let mnemonic = instruction.mnemonic.as_str();
        let words = |words: Vec<u32>| words.into_iter().flat_map(u32::to_le_bytes).collect();
        let (funct3, rs1, rs2, target) = match mnemonic {
            "beq" | "bne" | "blt" | "bge" | "bltu" | "bgeu" => {
                self.expect_operands(instruction, 3)?;
                let funct3 = match mnemonic {
                    "beq" => 0,
                    "bne" => 1,
                    "blt" => 4,
                    "bge" => 5,
                    "bltu" => 6,
                    _ => 7,
                };
                (
                    funct3,
                    self.reg_operand(instruction, 0)?,
                    self.reg_operand(instruction, 1)?,
                    self.expr_operand(instruction, 2)?,
                )
            }
            "beqz" | "bnez" | "blez" | "bgez" | "bltz" | "bgtz" => {
                self.expect_operands(instruction, 2)?;
                let rs = self.reg_operand(instruction, 0)?;
                let (funct3, rs1, rs2) = match mnemonic {
                    "beqz" => (0, rs, 0),
                    "bnez" => (1, rs, 0),
                    "blez" => (5, 0, rs),
                    "bgez" => (5, rs, 0),
                    "bltz" => (4, rs, 0),
                    _ => (4, 0, rs),
                };
                (funct3, rs1, rs2, self.expr_operand(instruction, 1)?)
            }
            "bgt" | "ble" | "bgtu" | "bleu" => {
                self.expect_operands(instruction, 3)?;
                let funct3 = match mnemonic {
                    "bgt" => 4,
                    "ble" => 5,
                    "bgtu" => 6,
                    _ => 7,
                };
                let left = self.reg_operand(instruction, 0)?;
                let right = self.reg_operand(instruction, 1)?;
                (funct3, right, left, self.expr_operand(instruction, 2)?)
            }
            "c.j" | "c.jal" => {
                self.expect_operands(instruction, 1)?;
                let target = self.expr_operand(instruction, 0)?;
                let rd = if mnemonic == "c.jal" { 1 } else { 0 };
                return Ok(Some(words(vec![self.encode_jal(rd, target, pc)?])));
            }
            "c.beqz" | "c.bnez" => {
                self.expect_operands(instruction, 2)?;
                let rs1 = self.compressed_reg_operand(instruction, 0)?;
                let target = self.expr_operand(instruction, 1)?;
                let equal = mnemonic == "c.beqz";
                if self.relax_level >= 2 {
                    // Inverted compressed branch over a `jal`.
                    let skip = enc_cb(if equal { 7 } else { 6 }, rs1, 6);
                    let jal = self.encode_jal(0, target, pc + C_INSN_SIZE)?;
                    let mut bytes = skip.to_le_bytes().to_vec();
                    bytes.extend_from_slice(&jal.to_le_bytes());
                    return Ok(Some(bytes));
                }
                let word = self.encode_branch(u32::from(!equal), rs1 + 8, 0, target, pc)?;
                return Ok(Some(words(vec![word])));
            }
            _ => return Ok(None),
        };
        let skip = enc_b(0x63, funct3 ^ 1, rs1, rs2, 8);
        let jal = self.encode_jal(0, target, pc + INSN_SIZE)?;
        Ok(Some(words(vec![skip, jal])))
    }

    fn encode_branch(
        &mut self,
        funct3: u32,
        rs1: u8,
        rs2: u8,
        target: &Expr,
        pc: u64,
    ) -> Result<u32, AsmError> {
        if expr_contains_reloc(target)
            || matches!(
                data_expr_class(target, self.layout, self.order, &mut Vec::new()),
                DataExprClass::Invalid | DataExprClass::NegativeAddress
            )
        {
            return Err(self.err("branch target must be an address or integer offset"));
        }
        let target_value = self.eval(target, pc)?;
        let target_is_address = expr_is_address(target, self.layout, self.order, &mut Vec::new());
        let delta = if target_is_address {
            target_value - pc as i128
        } else {
            self.signed_imm(target_value)
        };
        // Like LLVM, accept any 2-byte multiple even without C: a misaligned
        // target only traps when the branch is taken.
        let alignment = C_INSN_SIZE;
        if delta % alignment as i128 != 0 {
            return Err(self.err(format!(
                "branch target offset {delta} is not {alignment}-byte aligned"
            )));
        }
        if !(B_IMM_MIN..=B_IMM_MAX).contains(&delta) {
            self.relax_request = target_is_address;
            return Err(self.err(format!(
                "branch target out of range (offset {delta}, range {B_IMM_MIN}..={B_IMM_MAX})"
            )));
        }
        Ok(enc_b(0x63, funct3, rs1, rs2, delta as i32))
    }

    fn encode_jalr(&mut self, instruction: &Instruction) -> Result<u32, AsmError> {
        match instruction.operands.len() {
            1 => match &instruction.operands[0] {
                Operand::Reg(reg) => Ok(enc_i(0x67, 0, 1, reg.0, 0)),
                Operand::Mem { base, offset } => {
                    let immediate = self.i12_value(offset)?;
                    Ok(enc_i(0x67, 0, 1, base.0, immediate))
                }
                other => Err(self.err(format!(
                    "operand 1 of `jalr` must be a register or `(base)`, got {other}"
                ))),
            },
            2 => {
                let rd = self.reg_operand(instruction, 0)?;
                match &instruction.operands[1] {
                    Operand::Reg(reg) => Ok(enc_i(0x67, 0, rd, reg.0, 0)),
                    Operand::Mem { base, offset } => {
                        let immediate = self.i12_value(offset)?;
                        Ok(enc_i(0x67, 0, rd, base.0, immediate))
                    }
                    Operand::Expr(expr) => {
                        // LLVM's `jalr rs1, imm` shorthand links into `ra`.
                        let immediate = self.i12_value(expr)?;
                        Ok(enc_i(0x67, 0, 1, rd, immediate))
                    }
                    Operand::RegList { .. } => Err(self.err("`jalr` takes no register list")),
                    other => Err(self.err(format!(
                        "operand 2 of `jalr` must be a register or memory operand, got {other}"
                    ))),
                }
            }
            3 => {
                let rd = self.reg_operand(instruction, 0)?;
                let rs1 = self.reg_operand(instruction, 1)?;
                let immediate = self.immediate_i12(instruction, 2)?;
                Ok(enc_i(0x67, 0, rd, rs1, immediate))
            }
            _ => Err(self.err("`jalr` expects one to three operands")),
        }
    }

    fn encode_jr(&mut self, instruction: &Instruction) -> Result<Vec<u32>, AsmError> {
        match instruction.operands.as_slice() {
            [Operand::Reg(rs)] => Ok(vec![enc_i(0x67, 0, 0, rs.0, 0)]),
            [Operand::Mem { base, offset }] => {
                let immediate = self.i12_value(offset)?;
                Ok(vec![enc_i(0x67, 0, 0, base.0, immediate)])
            }
            [Operand::Reg(base), Operand::Expr(offset)] => {
                let immediate = self.i12_value(offset)?;
                Ok(vec![enc_i(0x67, 0, 0, base.0, immediate)])
            }
            _ => Err(self.err("`jr` expects a register or `offset(base)`")),
        }
    }

    fn encode_fence(&mut self, instruction: &Instruction) -> Result<u32, AsmError> {
        match instruction.operands.len() {
            0 => Ok(enc_i(0x0f, 0, 0, 0, 0x0ff)),
            2 => {
                let pred = self.fence_mask(instruction, 0)?;
                let succ = self.fence_mask(instruction, 1)?;
                // The first operand is the predecessor set (imm[7:4]); the
                // second is the successor set (imm[3:0]).
                Ok(enc_i(0x0f, 0, 0, 0, ((pred << 4) | succ) as i32))
            }
            _ => Err(self.err("`fence` expects zero or two operands")),
        }
    }

    fn fence_mask(&mut self, instruction: &Instruction, index: usize) -> Result<u32, AsmError> {
        match &instruction.operands[index] {
            // As in LLVM: letters taken in order from `iorw` (lowercase), or `0`.
            Operand::Expr(Expr::Symbol(value)) => {
                let mut mask = 0u32;
                let mut last = 0u32;
                for ch in value.chars() {
                    let bit = match ch {
                        'i' => 8,
                        'o' => 4,
                        'r' => 2,
                        'w' => 1,
                        _ => 0,
                    };
                    // The letters must be a strictly in-order subset of `iorw`
                    // (bit values decrease from `i` to `w`).
                    if bit == 0 || (last != 0 && bit >= last) {
                        return Err(self.err(format!(
                            "invalid fence operand `{value}` (expected letters selected \
                             in-order from `iorw`, or 0)"
                        )));
                    }
                    mask |= bit;
                    last = bit;
                }
                Ok(mask)
            }
            // Only the literal `0` (not an expression that evaluates to 0).
            Operand::Expr(expr) => {
                if matches!(expr, Expr::Const(0)) {
                    Ok(0)
                } else {
                    Err(self
                        .err("fence operand must be letters selected in-order from `iorw`, or 0"))
                }
            }
            Operand::Reg(_)
            | Operand::FpReg(_)
            | Operand::VReg(_)
            | Operand::VMask
            | Operand::Real(_)
            | Operand::Mem { .. }
            | Operand::RegList { .. } => Err(self.err("fence operands must be masks such as `rw`")),
        }
    }

    fn encode_csr_real(&mut self, instruction: &Instruction) -> Result<u32, AsmError> {
        self.require_extension(Extensions::ZICSR, "Zicsr")?;
        self.expect_operands(instruction, 3)?;
        let mnemonic = instruction.mnemonic.as_str();
        let (mut funct3, immediate_form) = match mnemonic {
            "csrrw" => (1, false),
            "csrrs" => (2, false),
            "csrrc" => (3, false),
            "csrrwi" => (5, true),
            "csrrsi" => (6, true),
            "csrrci" => (7, true),
            _ => unreachable!(),
        };
        let rd = self.reg_operand(instruction, 0)?;
        let csr = self.csr_operand(instruction, 1)?;
        let source = if immediate_form {
            self.zimm_operand(instruction, 2)?
        } else if matches!(instruction.operands.get(2), Some(Operand::Expr(_))) {
            funct3 += 4;
            self.zimm_operand(instruction, 2)?
        } else {
            self.reg_operand(instruction, 2)?
        };
        Ok(enc_i(0x73, funct3, rd, source, csr))
    }

    fn encode_amo(&mut self, instruction: &Instruction, spec: AmoSpec) -> Result<u32, AsmError> {
        let (subset, name) = match spec.op {
            AmoOp::Lr | AmoOp::Sc => (Extensions::ZALRSC, "Zalrsc"),
            _ => (Extensions::ZAAMO, "Zaamo"),
        };
        if !self.extensions.intersects(Extensions::A | subset) {
            return Err(self.err(format!(
                "instruction requires the `A` or `{name}` extension (not enabled for this target)"
            )));
        }
        if spec.width == AmoWidth::D {
            self.require_rv64(&instruction.mnemonic)?;
        }
        let funct3 = match spec.width {
            AmoWidth::W => 2,
            AmoWidth::D => 3,
        };

        let (rd, rs2, rs1) = match spec.op {
            AmoOp::Lr => {
                self.expect_operands(instruction, 2)?;
                let rd = self.reg_operand(instruction, 0)?;
                let (offset, base) = self.mem_operand(instruction, 1)?;
                if self.i12_value(offset)? != 0 {
                    return Err(self.err("LR memory operand must have zero offset"));
                }
                (rd, 0, base)
            }
            AmoOp::Sc => {
                self.expect_operands(instruction, 3)?;
                let rd = self.reg_operand(instruction, 0)?;
                let rs2 = self.reg_operand(instruction, 1)?;
                let (offset, base) = self.mem_operand(instruction, 2)?;
                if self.i12_value(offset)? != 0 {
                    return Err(self.err("SC memory operand must have zero offset"));
                }
                (rd, rs2, base)
            }
            AmoOp::Amo(funct5) => {
                self.expect_operands(instruction, 3)?;
                let rd = self.reg_operand(instruction, 0)?;
                let rs2 = self.reg_operand(instruction, 1)?;
                let (offset, base) = self.mem_operand(instruction, 2)?;
                if self.i12_value(offset)? != 0 {
                    return Err(self.err("AMO memory operand must have zero offset"));
                }
                return Ok(amo_word(funct5, spec.aq, spec.rl, funct3, rd, base, rs2));
            }
        };

        let funct5 = match spec.op {
            AmoOp::Lr => 0x02,
            AmoOp::Sc => 0x03,
            AmoOp::Amo(_) => unreachable!(),
        };
        Ok(amo_word(funct5, spec.aq, spec.rl, funct3, rd, rs1, rs2))
    }

    fn expect_operands(&self, instruction: &Instruction, count: usize) -> Result<(), AsmError> {
        if instruction.operands.len() == count {
            Ok(())
        } else {
            Err(self.err(format!(
                "`{}` expects {count} operand(s), got {}",
                instruction.mnemonic,
                instruction.operands.len()
            )))
        }
    }

    fn reg_operand(&self, instruction: &Instruction, index: usize) -> Result<u8, AsmError> {
        match instruction.operands.get(index) {
            Some(Operand::Reg(reg)) => Ok(reg.0),
            Some(other) => Err(self.err(format!(
                "operand {} of `{}` must be a register, got {other}",
                index + 1,
                instruction.mnemonic
            ))),
            None => Err(self.err(format!(
                "`{}` is missing operand {}",
                instruction.mnemonic,
                index + 1
            ))),
        }
    }

    fn expr_operand<'b>(
        &self,
        instruction: &'b Instruction,
        index: usize,
    ) -> Result<&'b Expr, AsmError> {
        match instruction.operands.get(index) {
            Some(Operand::Expr(expr)) => Ok(expr),
            Some(other) => Err(self.err(format!(
                "operand {} of `{}` must be an expression, got {other}",
                index + 1,
                instruction.mnemonic
            ))),
            None => Err(self.err(format!(
                "`{}` is missing operand {}",
                instruction.mnemonic,
                index + 1
            ))),
        }
    }

    fn mem_operand<'b>(
        &self,
        instruction: &'b Instruction,
        index: usize,
    ) -> Result<(&'b Expr, u8), AsmError> {
        match instruction.operands.get(index) {
            Some(Operand::Mem { base, offset }) => Ok((offset, base.0)),
            Some(other) => Err(self.err(format!(
                "operand {} of `{}` must be a memory operand, got {other}",
                index + 1,
                instruction.mnemonic
            ))),
            None => Err(self.err(format!(
                "`{}` is missing operand {}",
                instruction.mnemonic,
                index + 1
            ))),
        }
    }

    fn immediate_i12(&mut self, instruction: &Instruction, index: usize) -> Result<i32, AsmError> {
        let expr = self.expr_operand(instruction, index)?;
        self.i12_value(expr)
    }

    fn i12_value(&mut self, expr: &Expr) -> Result<i32, AsmError> {
        let value = self.eval_operand_checked(
            expr,
            &[RelocKind::Lo, RelocKind::PcrelLo],
            "immediate operand must be an integer or a supported relocation expression",
        )?;
        let value = self.signed_imm(value);
        if !(-2048..=2047).contains(&value) {
            return Err(self.err(format!(
                "immediate {value} is out of range for a signed 12-bit field (-2048..=2047)"
            )));
        }
        Ok(value as i32)
    }

    fn csr_operand(&mut self, instruction: &Instruction, index: usize) -> Result<i32, AsmError> {
        let expr = match instruction.operands.get(index) {
            Some(Operand::Expr(expr)) => expr,
            Some(other) => {
                return Err(self.err(format!(
                    "operand {} of `{}` must be a CSR name or number, got {other}",
                    index + 1,
                    instruction.mnemonic
                )));
            }
            None => {
                return Err(self.err(format!(
                    "`{}` is missing operand {}",
                    instruction.mnemonic,
                    index + 1
                )));
            }
        };

        let value = if let Expr::Symbol(name) = expr {
            if self.target.xlen == Xlen::X64 && csr_name_is_rv32_only(name) {
                return Err(self.err(format!("unknown CSR `{name}`")));
            }
            if let Some(number) = csr_number(name) {
                number as i128
            } else if let Some((number, rv32_only)) = csr::lookup(name) {
                if rv32_only && self.target.xlen == Xlen::X64 {
                    return Err(self.err(format!("unknown CSR `{name}`")));
                }
                number as i128
            } else {
                if !instruction_expr_is_valid(expr, self.layout, self.order, &[]) {
                    return Err(self.err(format!("unknown CSR `{name}`")));
                }
                pure_constant_instruction_expr(expr, self.layout, self.order)
                    .ok_or_else(|| self.err(format!("unknown CSR `{name}`")))?
            }
        } else {
            if !instruction_expr_is_valid(expr, self.layout, self.order, &[]) {
                return Err(self.err("CSR number must be in 0..=4095"));
            }
            pure_constant_instruction_expr(expr, self.layout, self.order)
                .ok_or_else(|| self.err("CSR number must be in 0..=4095"))?
        };
        i32::try_from(value)
            .ok()
            .filter(|value| (0..=0xfff).contains(value))
            .ok_or_else(|| self.err("CSR number must be in 0..=4095"))
    }

    fn zimm_operand(&mut self, instruction: &Instruction, index: usize) -> Result<u8, AsmError> {
        let value = match instruction.operands.get(index) {
            Some(Operand::Expr(expr)) => self.eval_operand_checked(
                expr,
                &[],
                "CSR immediate must be an integer constant",
            )?,
            Some(other) => {
                return Err(self.err(format!(
                    "operand {} of `{}` must be a 5-bit immediate, got {other}",
                    index + 1,
                    instruction.mnemonic
                )));
            }
            None => {
                return Err(self.err(format!(
                    "`{}` is missing operand {}",
                    instruction.mnemonic,
                    index + 1
                )));
            }
        };
        u8::try_from(value)
            .ok()
            .filter(|value| *value <= 31)
            .ok_or_else(|| self.err("CSR immediate must be in 0..=31"))
    }

    fn pcrel_parts(&mut self, expr: &Expr, pc: u64) -> Result<(i128, u32, i32), AsmError> {
        self.pcrel_parts_with_kind(expr, pc, true)
    }

    fn pcrel_parts_with_kind(
        &mut self,
        expr: &Expr,
        pc: u64,
        is_address: bool,
    ) -> Result<(i128, u32, i32), AsmError> {
        let target = self.eval(expr, pc)?;
        let delta = if is_address {
            target - pc as i128
        } else {
            target
        };
        if !pcrel_delta_fits(delta) {
            return Err(self.err("PC-relative offset does not fit signed 32 bits"));
        }
        let high = high_part(delta);
        let low = low_part(delta);
        Ok((
            pc as i128 + delta,
            ((high >> 12) & 0xfffff) as u32,
            low as i32,
        ))
    }
}

// ---------------------------------------------------------------------------
// Low-level encoders and operand helpers
// ---------------------------------------------------------------------------

fn reg_from_operand(operand: &Operand, line: usize, column: usize) -> Result<u8, AsmError> {
    match operand {
        Operand::Reg(reg) => Ok(reg.0),
        other => Err(AsmError::at(
            line,
            column,
            format!("expected a register operand, got {other}"),
        )),
    }
}

fn expect_expr(operand: &Operand, line: usize, column: usize) -> Result<&Expr, AsmError> {
    match operand {
        Operand::Expr(expr) => Ok(expr),
        other => Err(AsmError::at(
            line,
            column,
            format!("expected an expression operand, got {other}"),
        )),
    }
}

fn compressed_reg(reg: u8) -> Option<u8> {
    (8..=15).contains(&reg).then(|| reg - 8)
}

fn enc_cj(funct3: u16, immediate: i32) -> u16 {
    let imm = immediate as u32 & 0xfff;
    funct3 << 13
        | (((imm >> 11) & 1) << 12) as u16
        | (((imm >> 4) & 1) << 11) as u16
        | (((imm >> 8) & 3) << 9) as u16
        | (((imm >> 10) & 1) << 8) as u16
        | (((imm >> 6) & 1) << 7) as u16
        | (((imm >> 7) & 1) << 6) as u16
        | (((imm >> 1) & 7) << 3) as u16
        | (((imm >> 5) & 1) << 2) as u16
        | 1
}

fn enc_cb(funct3: u16, rs1: u8, immediate: i32) -> u16 {
    let imm = immediate as u32 & 0x1ff;
    funct3 << 13
        | (((imm >> 8) & 1) << 12) as u16
        | (((imm >> 3) & 3) << 10) as u16
        | (rs1 as u16) << 7
        | (((imm >> 6) & 3) << 5) as u16
        | (((imm >> 1) & 3) << 3) as u16
        | (((imm >> 5) & 1) << 2) as u16
        | 1
}

fn enc_r(opcode: u32, funct3: u32, funct7: u32, rd: u8, rs1: u8, rs2: u8) -> u32 {
    (funct7 << 25)
        | ((rs2 as u32) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | ((rd as u32) << 7)
        | opcode
}

fn enc_i(opcode: u32, funct3: u32, rd: u8, rs1: u8, immediate: i32) -> u32 {
    (((immediate as u32) & 0xfff) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | ((rd as u32) << 7)
        | opcode
}

fn enc_s(opcode: u32, funct3: u32, rs2: u8, rs1: u8, immediate: i32) -> u32 {
    let immediate = immediate as u32;
    (((immediate >> 5) & 0x7f) << 25)
        | ((rs2 as u32) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | ((immediate & 0x1f) << 7)
        | opcode
}

fn enc_b(opcode: u32, funct3: u32, rs1: u8, rs2: u8, immediate: i32) -> u32 {
    let immediate = immediate as u32;
    (((immediate >> 12) & 1) << 31)
        | (((immediate >> 5) & 0x3f) << 25)
        | ((rs2 as u32) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | (((immediate >> 1) & 0xf) << 8)
        | (((immediate >> 11) & 1) << 7)
        | opcode
}

fn enc_u(opcode: u32, rd: u8, immediate: u32) -> u32 {
    ((immediate & 0xfffff) << 12) | ((rd as u32) << 7) | opcode
}

fn enc_j(opcode: u32, rd: u8, immediate: i32) -> u32 {
    let immediate = immediate as u32;
    (((immediate >> 20) & 1) << 31)
        | (((immediate >> 1) & 0x3ff) << 21)
        | (((immediate >> 11) & 1) << 20)
        | (((immediate >> 12) & 0xff) << 12)
        | ((rd as u32) << 7)
        | opcode
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AmoWidth {
    W,
    D,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AmoOp {
    Lr,
    Sc,
    Amo(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AmoSpec {
    op: AmoOp,
    width: AmoWidth,
    aq: bool,
    rl: bool,
}

fn parse_amo_mnemonic(mnemonic: &str) -> Option<AmoSpec> {
    let mut parts = mnemonic.split('.');
    let base = parts.next()?;
    if !matches!(base, "lr" | "sc")
        && !matches!(
            base,
            "amoswap"
                | "amoadd"
                | "amoxor"
                | "amoand"
                | "amoor"
                | "amomin"
                | "amomax"
                | "amominu"
                | "amomaxu"
        )
    {
        return None;
    }

    let width = match parts.next()? {
        "w" => AmoWidth::W,
        "d" => AmoWidth::D,
        _ => return None,
    };
    let (aq, rl) = match (parts.next(), parts.next()) {
        (None, None) => (false, false),
        (Some("aq"), None) => (true, false),
        (Some("rl"), None) => (false, true),
        (Some("aqrl"), None) => (true, true),
        _ => return None,
    };

    let op = match base {
        "lr" => AmoOp::Lr,
        "sc" => AmoOp::Sc,
        "amoswap" => AmoOp::Amo(0x01),
        "amoadd" => AmoOp::Amo(0x00),
        "amoxor" => AmoOp::Amo(0x04),
        "amoand" => AmoOp::Amo(0x0c),
        "amoor" => AmoOp::Amo(0x08),
        "amomin" => AmoOp::Amo(0x10),
        "amomax" => AmoOp::Amo(0x14),
        "amominu" => AmoOp::Amo(0x18),
        "amomaxu" => AmoOp::Amo(0x1c),
        _ => unreachable!(),
    };

    Some(AmoSpec { op, width, aq, rl })
}

fn amo_word(funct5: u32, aq: bool, rl: bool, funct3: u32, rd: u8, rs1: u8, rs2: u8) -> u32 {
    (funct5 << 27)
        | ((aq as u32) << 26)
        | ((rl as u32) << 25)
        | ((rs2 as u32) << 20)
        | ((rs1 as u32) << 15)
        | (funct3 << 12)
        | ((rd as u32) << 7)
        | 0x2f
}

fn csr_number(name: &str) -> Option<u16> {
    let lower = name.to_ascii_lowercase();
    let number = match lower.as_str() {
        "fflags" => 0x001,
        "frm" => 0x002,
        "fcsr" => 0x003,
        "vstart" => 0x008,
        "vxsat" => 0x009,
        "vxrm" => 0x00a,
        "vcsr" => 0x00f,
        "vl" => 0xc20,
        "vtype" => 0xc21,
        "vlenb" => 0xc22,
        // Legacy aliases LLVM still accepts.
        "sbadaddr" => 0x143,
        "mbadaddr" => 0x343,
        "sptbr" => 0x180,
        "dscratch" => 0x7b2,
        "sstatus" => 0x100,
        "sie" => 0x104,
        "stvec" => 0x105,
        "scounteren" => 0x106,
        "senvcfg" => 0x10a,
        "sscratch" => 0x140,
        "sepc" => 0x141,
        "scause" => 0x142,
        "stval" => 0x143,
        "sip" => 0x144,
        "satp" => 0x180,
        "mstatus" => 0x300,
        "misa" => 0x301,
        "medeleg" => 0x302,
        "mideleg" => 0x303,
        "mie" => 0x304,
        "mtvec" => 0x305,
        "mcounteren" => 0x306,
        "mstatush" => 0x310,
        "menvcfg" => 0x30a,
        "menvcfgh" => 0x31a,
        "mscratch" => 0x340,
        "mepc" => 0x341,
        "mcause" => 0x342,
        "mtval" => 0x343,
        "mip" => 0x344,
        "mcountinhibit" => 0x320,
        "mtval2" => 0x34b,
        "mtinst" => 0x34a,
        "mcycle" => 0xb00,
        "minstret" => 0xb02,
        "mcycleh" => 0xb80,
        "minstreth" => 0xb82,
        "cycle" => 0xc00,
        "time" => 0xc01,
        "instret" => 0xc02,
        "cycleh" => 0xc80,
        "timeh" => 0xc81,
        "instreth" => 0xc82,
        "mvendorid" => 0xf11,
        "marchid" => 0xf12,
        "mimpid" => 0xf13,
        "mhartid" => 0xf14,
        "mconfigptr" => 0xf15,
        "hstatus" => 0x600,
        "henvcfgh" => 0x61a,
        "scountovf" => 0xda0,
        "sstateen0" => 0x10c,
        "mstateen0" => 0x30c,
        "mstateen0h" => 0x31c,
        "scontext" => 0x5a8,
        "mnscratch" => 0x740,
        "vstimecmp" => 0x24d,
        "vstimecmph" => 0x25d,
        "mseccfg" => 0x747,
        "mseccfgh" => 0x757,
        "stimecmp" => 0x14d,
        "stimecmph" => 0x15d,
        "tselect" => 0x7a0,
        "tdata1" => 0x7a1,
        "tdata2" => 0x7a2,
        "tdata3" => 0x7a3,
        "dcsr" => 0x7b0,
        "dpc" => 0x7b1,
        "dscratch0" => 0x7b2,
        "dscratch1" => 0x7b3,
        _ if lower.starts_with("mhpmcounter") => {
            let suffix = lower.strip_prefix("mhpmcounter")?;
            let (digits, high) = match suffix.strip_suffix('h') {
                Some(digits) => (digits, true),
                None => (suffix, false),
            };
            let index = parse_csr_index(digits)?;
            if (3..=31).contains(&index) {
                if high { 0xb80 + index } else { 0xb00 + index }
            } else {
                return None;
            }
        }
        _ if lower.starts_with("mhpmevent") => {
            let suffix = lower.strip_prefix("mhpmevent")?;
            let (digits, high) = match suffix.strip_suffix('h') {
                Some(digits) => (digits, true),
                None => (suffix, false),
            };
            let index = parse_csr_index(digits)?;
            if (3..=31).contains(&index) {
                if high { 0x720 + index } else { 0x320 + index }
            } else {
                return None;
            }
        }
        _ if lower.starts_with("hpmcounter") => {
            let suffix = lower.strip_prefix("hpmcounter")?;
            let (digits, high) = match suffix.strip_suffix('h') {
                Some(digits) => (digits, true),
                None => (suffix, false),
            };
            let index = parse_csr_index(digits)?;
            if (3..=31).contains(&index) {
                if high { 0xc80 + index } else { 0xc00 + index }
            } else {
                return None;
            }
        }
        _ if lower.starts_with("pmpcfg") => {
            let index = parse_csr_index(lower.strip_prefix("pmpcfg")?)?;
            if index < 16 {
                0x3a0 + index
            } else {
                return None;
            }
        }
        _ if lower.starts_with("pmpaddr") => {
            let index = parse_csr_index(lower.strip_prefix("pmpaddr")?)?;
            if index < 64 {
                0x3b0 + index
            } else {
                return None;
            }
        }
        _ => return None,
    };
    Some(number)
}

fn parse_csr_index(digits: &str) -> Option<u16> {
    if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
        return None;
    }
    digits.parse().ok()
}

fn csr_name_is_rv32_only(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "mstatush"
            | "menvcfgh"
            | "mseccfgh"
            | "henvcfgh"
            | "mstateen0h"
            | "vstimecmph"
            | "stimecmph"
            | "mcycleh"
            | "minstreth"
            | "cycleh"
            | "timeh"
            | "instreth"
    ) {
        return true;
    }
    // Odd-numbered `pmpcfg` registers hold the upper half of an RV64 register.
    if let Some(index) = lower.strip_prefix("pmpcfg").and_then(parse_csr_index) {
        return index % 2 == 1;
    }
    for prefix in ["mhpmcounter", "mhpmevent", "hpmcounter"] {
        if let Some(suffix) = lower.strip_prefix(prefix) {
            return suffix.ends_with('h') && suffix.len() > 1;
        }
    }
    false
}

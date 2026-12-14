use std::fmt;

#[derive(Debug, Clone)]
pub struct AsmError {
    pub line: usize,
    /// 1-based source column, or 0 when the error has no precise location.
    pub column: usize,
    pub message: String,
}

impl AsmError {
    pub fn new(line: usize, msg: impl Into<String>) -> Self {
        Self {
            line,
            column: 0,
            message: msg.into(),
        }
    }

    pub fn at(line: usize, column: usize, msg: impl Into<String>) -> Self {
        Self {
            line,
            column,
            message: msg.into(),
        }
    }
}

impl fmt::Display for AsmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.column == 0 {
            write!(f, "line {}: {}", self.line, self.message)
        } else {
            write!(
                f,
                "line {}, column {}: {}",
                self.line, self.column, self.message
            )
        }
    }
}

impl std::error::Error for AsmError {}

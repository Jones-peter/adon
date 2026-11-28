//! Structured compiler diagnostics with file, line, column, and fix hints.

use serde::Serialize;
use std::fmt;

/// 1-based source position inside an `.adon` or `.adon.css` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Position {
    /// 1-based line number.
    pub line: usize,
    /// 1-based column number (in Unicode scalar values).
    pub col: usize,
}

impl Position {
    /// Creates a new 1-based source position.
    #[must_use]
    pub const fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }
}

/// An actionable compiler error or warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    /// Path or logical filename where the diagnostic occurred.
    pub file: String,
    /// 1-based line and column.
    pub pos: Position,
    /// Human-readable description of what went wrong.
    pub message: String,
    /// Optional suggested fix for developers and coding assistants.
    pub help: Option<String>,
}

impl Diagnostic {
    /// Builds a diagnostic without a help hint.
    #[must_use]
    pub fn new(file: impl Into<String>, pos: Position, message: impl Into<String>) -> Self {
        Self { file: file.into(), pos, message: message.into(), help: None }
    }

    /// Attaches an actionable fix suggestion.
    #[must_use]
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: error at {}:{}: {}", self.file, self.pos.line, self.pos.col, self.message)?;
        if let Some(help) = &self.help {
            write!(f, "\n  help: {help}")?;
        }
        Ok(())
    }
}

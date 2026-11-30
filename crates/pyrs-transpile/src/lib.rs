//! pyrs-transpile: turns Python 3 source into Rust source that runs on
//! `pyrs-rt`. Parsing uses RustPython's parser (its fork of Ruff's parser).

mod codegen;
mod scope;

pub use codegen::transpile;

/// A transpile failure with a 1-based source position.
#[derive(Debug, Clone)]
pub struct Error {
    pub line: usize,
    pub col: usize,
    pub msg: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.col, self.msg)
    }
}

impl std::error::Error for Error {}

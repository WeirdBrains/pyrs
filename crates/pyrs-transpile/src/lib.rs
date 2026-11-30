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

#[cfg(test)]
mod tests {
    use super::transpile;

    #[test]
    fn emits_a_main() {
        let rs = transpile("import math\nprint(math.pi)\n", "t.py").unwrap();
        assert!(rs.contains("fn main()"));
        assert!(rs.contains("rt::import(vm, \"math\")"));
    }

    #[test]
    fn unsupported_features_are_clean_errors() {
        for (src, needle) in [
            ("def g():\n    yield 1\n", "generators"),
            ("async def f():\n    pass\n", "async def"),
            ("match x:\n    case 1:\n        pass\n", "match"),
            ("from . import x\n", "relative imports"),
        ] {
            let e = transpile(src, "t.py").unwrap_err();
            assert!(e.msg.contains(needle), "{src:?}: {e}");
            assert_eq!(e.line, 1);
        }
    }

    #[test]
    fn syntax_errors_have_positions() {
        let e = transpile("x = (1,\n", "t.py").unwrap_err();
        assert!(e.msg.starts_with("SyntaxError"), "{e}");
    }

    #[test]
    fn break_outside_loop_is_rejected() {
        let e = transpile("try:\n    break\nfinally:\n    pass\n", "t.py").unwrap_err();
        assert!(e.msg.contains("'break' outside loop"), "{e}");
    }
}

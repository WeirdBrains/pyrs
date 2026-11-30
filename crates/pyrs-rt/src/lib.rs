//! pyrs-rt: the stable runtime layer that pyrs-generated Rust code calls.
//!
//! Generated code only uses items from this crate (`Obj`, `Vm`, `Flow`, the
//! `tq!` macro and the free functions below). Everything else about
//! RustPython's VM stays an implementation detail, so upstream changes inside
//! RustPython only need fixes here, not in the transpiler or generated code.

pub use rustpython_vm;

mod function;
mod ops;

pub use function::{PyrsFunction, Sig};
pub use ops::*;

use rustpython_vm::{PyObjectRef, PyResult, VirtualMachine, builtins::PyBaseExceptionRef};

/// A Python object reference.
pub type Obj = PyObjectRef;
/// A module globals dict.
pub type Globals = rustpython_vm::builtins::PyDictRef;
/// The virtual machine handle every runtime call takes.
pub type Vm = VirtualMachine;
/// A raised Python exception.
pub type Exc = PyBaseExceptionRef;
/// Result of a fallible runtime call.
pub type R<T = Obj> = PyResult<T>;

/// How a `try`/`with` block (or an `except` handler) was left.
pub enum Flow {
    Normal,
    Exc(Exc),
    Return(Obj),
    Break,
    Continue,
}

/// `tq!(expr)` is `expr?`; `tq!(expr, 'label)` routes the error to the
/// enclosing `try` block labelled `'label` as `Flow::Exc`.
#[macro_export]
macro_rules! tq {
    ($e:expr) => {
        $e?
    };
    ($e:expr, $l:lifetime) => {
        match $e {
            Ok(v) => v,
            Err(e) => break $l $crate::Flow::Exc(e),
        }
    };
}

/// A shared variable cell for closures (`nonlocal`, captured locals).
#[derive(Clone, Default)]
pub struct Cell(std::sync::Arc<rustpython_vm::common::lock::PyMutex<Option<Obj>>>);

impl Cell {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set(&self, v: Obj) {
        *self.0.lock() = Some(v);
    }
    pub fn clear(&self) {
        *self.0.lock() = None;
    }
    pub fn take_bound(&self) -> Option<Obj> {
        self.0.lock().take()
    }
    pub fn get(&self, vm: &Vm, name: &str) -> R {
        match &*self.0.lock() {
            Some(v) => Ok(v.clone()),
            None => Err(vm.new_name_error(
                format!("cannot access free variable '{name}' where it is not associated with a value in enclosing scope"),
                vm.ctx.new_str(name),
            )),
        }
    }
    pub fn is_bound(&self) -> bool {
        self.0.lock().is_some()
    }
}

/// Program entry used by generated `main`: builds an interpreter with the
/// frozen stdlib, creates `__main__`, runs `body`, flushes stdio and exits
/// with CPython's exit code conventions (uncaught exception -> traceback, 1).
pub fn run_main(file: &str, body: fn(&Vm, &Globals) -> R<()>) -> ! {
    use rustpython::InterpreterBuilderExt;
    let mut settings = rustpython_vm::Settings::default();
    settings.argv = std::env::args_os().collect();
    if settings.argv.is_empty() {
        settings.argv.push(file.into());
    }
    settings.import_site = false;
    let builder = rustpython::Interpreter::builder(settings);
    let interp = builder.init_stdlib().build();
    let file = file.to_owned();
    let code = interp.run(move |vm| {
        function::init_types(vm);
        let globals = ops::new_main_module(vm, &file)?;
        body(vm, &globals)
    });
    std::process::exit(code as i32)
}

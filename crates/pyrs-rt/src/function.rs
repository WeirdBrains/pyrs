//! `function`: the callable object pyrs uses for every transpiled `def` and
//! `lambda`. It binds like a Python function (so it works as a method), keeps
//! a `__dict__` (so decorators like `functools.wraps` work) and calls a native
//! Rust closure, never bytecode.

use crate::{Obj, R, Vm};
use rustpython_vm::{
    AsObject, Py, PyObject, PyPayload, PyRef, PyResult,
    builtins::{PyBoundMethod, PyDict, PyStr, PyTuple},
    class::{PyClassImpl, StaticType},
    function::FuncArgs,
    pyclass,
    types::{Callable, GetDescriptor, Representable},
};

/// A function signature, mirroring CPython's code-object argument layout.
pub struct Sig {
    pub name: &'static str,
    /// positional-or-keyword parameters, posonly first
    pub params: &'static [&'static str],
    pub posonly: usize,
    pub varargs: bool,
    pub kwonly: &'static [&'static str],
    pub varkw: bool,
}

pub type Body = Box<dyn Fn(&Vm, Vec<Obj>) -> R + Send + Sync + 'static>;

#[pyclass(module = false, name = "function")]
#[derive(PyPayload)]
pub struct PyrsFunction {
    sig: &'static Sig,
    defaults: Vec<Obj>,
    kwdefaults: Vec<Option<Obj>>,
    body: Body,
}

impl std::fmt::Debug for PyrsFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<pyrs function {}>", self.sig.name)
    }
}

#[pyclass(with(Callable, GetDescriptor, Representable), flags(HAS_DICT))]
impl PyrsFunction {}

pub(crate) fn init_types(_vm: &Vm) {
    let _ = PyrsFunction::make_static_type();
}

impl PyrsFunction {
    /// Create a function object. `defaults` align with the last
    /// `defaults.len()` positional params; `kwdefaults` align with `sig.kwonly`.
    #[allow(clippy::new_ret_no_self, clippy::too_many_arguments)]
    pub fn new(
        vm: &Vm,
        sig: &'static Sig,
        qualname: &str,
        module: Obj,
        doc: Option<Obj>,
        defaults: Vec<Obj>,
        kwdefaults: Vec<Option<Obj>>,
        body: Body,
    ) -> Obj {
        let dict = vm.ctx.new_dict();
        let _ = dict.set_item("__name__", vm.ctx.new_str(sig.name).into(), vm);
        let _ = dict.set_item("__qualname__", vm.ctx.new_str(qualname).into(), vm);
        let _ = dict.set_item("__module__", module, vm);
        let _ = dict.set_item("__doc__", doc.unwrap_or_else(|| vm.ctx.none()), vm);
        let f = PyrsFunction {
            sig,
            defaults,
            kwdefaults,
            body,
        };
        PyRef::new_ref(f, Self::static_type().to_owned(), Some(dict)).into()
    }

    fn display_name(zelf: &Py<Self>, vm: &Vm) -> String {
        zelf.as_object()
            .get_attr("__qualname__", vm)
            .ok()
            .and_then(|o| o.downcast::<PyStr>().ok())
            .map(|s| s.to_string())
            .unwrap_or_else(|| zelf.sig.name.to_owned())
    }

    fn bind(zelf: &Py<Self>, args: FuncArgs, vm: &Vm) -> R<Vec<Obj>> {
        let sig = zelf.sig;
        let fname = Self::display_name(zelf, vm);
        let np = sig.params.len();
        let mut slots: Vec<Option<Obj>> = vec![None; np];
        let FuncArgs { args: pos, kwargs } = args;
        let npos = pos.len();
        let mut extra = Vec::new();
        for (i, a) in pos.into_iter().enumerate() {
            if i < np {
                slots[i] = Some(a);
            } else {
                extra.push(a);
            }
        }
        if !extra.is_empty() && !sig.varargs {
            let ndef = zelf.defaults.len();
            let takes = if ndef > 0 {
                format!("from {} to {} positional arguments", np - ndef, np)
            } else {
                format!(
                    "{} positional argument{}",
                    np,
                    if np == 1 { "" } else { "s" }
                )
            };
            let given = if npos == 1 { "was" } else { "were" };
            return Err(
                vm.new_type_error(format!("{fname}() takes {takes} but {npos} {given} given"))
            );
        }
        let mut kwslots: Vec<Option<Obj>> = vec![None; sig.kwonly.len()];
        let varkw = if sig.varkw {
            Some(vm.ctx.new_dict())
        } else {
            None
        };
        let mut posonly_as_kw = Vec::new();
        for (k, v) in kwargs {
            let k = k.to_string();
            if let Some(i) = sig.params.iter().position(|p| *p == k.as_str()) {
                if i < sig.posonly {
                    if let Some(d) = &varkw {
                        d.set_item(k.as_str(), v, vm)?;
                        continue;
                    }
                    posonly_as_kw.push(k);
                    continue;
                }
                if slots[i].is_some() {
                    return Err(vm.new_type_error(format!(
                        "{fname}() got multiple values for argument '{k}'"
                    )));
                }
                slots[i] = Some(v);
            } else if let Some(i) = sig.kwonly.iter().position(|p| *p == k.as_str()) {
                kwslots[i] = Some(v);
            } else if let Some(d) = &varkw {
                d.set_item(k.as_str(), v, vm)?;
            } else {
                return Err(vm.new_type_error(format!(
                    "{fname}() got an unexpected keyword argument '{k}'"
                )));
            }
        }
        if !posonly_as_kw.is_empty() {
            return Err(vm.new_type_error(format!(
                "{fname}() got some positional-only arguments passed as keyword arguments: '{}'",
                posonly_as_kw.join(", ")
            )));
        }
        // defaults
        let ndef = zelf.defaults.len();
        let first_def = np - ndef;
        let mut missing = Vec::new();
        for i in 0..np {
            if slots[i].is_none() {
                if i >= first_def {
                    slots[i] = Some(zelf.defaults[i - first_def].clone());
                } else {
                    missing.push(sig.params[i]);
                }
            }
        }
        if !missing.is_empty() {
            return Err(vm.new_type_error(missing_msg(&fname, "positional", &missing)));
        }
        let mut kwmissing = Vec::new();
        for (i, slot) in kwslots.iter_mut().enumerate() {
            if slot.is_none() {
                match zelf.kwdefaults.get(i).cloned().flatten() {
                    Some(d) => *slot = Some(d),
                    None => kwmissing.push(sig.kwonly[i]),
                }
            }
        }
        if !kwmissing.is_empty() {
            return Err(vm.new_type_error(missing_msg(&fname, "keyword-only", &kwmissing)));
        }
        let mut out: Vec<Obj> = slots.into_iter().map(|s| s.unwrap()).collect();
        if sig.varargs {
            out.push(vm.ctx.new_tuple(extra).into());
        }
        out.extend(kwslots.into_iter().map(|s| s.unwrap()));
        if let Some(d) = varkw {
            out.push(d.into());
        }
        Ok(out)
    }
}

fn missing_msg(fname: &str, kind: &str, names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|n| format!("'{n}'")).collect();
    let list = match quoted.len() {
        1 => quoted[0].clone(),
        2 => format!("{} and {}", quoted[0], quoted[1]),
        _ => format!(
            "{}, and {}",
            quoted[..quoted.len() - 1].join(", "),
            quoted[quoted.len() - 1]
        ),
    };
    format!(
        "{fname}() missing {} required {kind} argument{}: {list}",
        names.len(),
        if names.len() == 1 { "" } else { "s" }
    )
}

impl Callable for PyrsFunction {
    type Args = FuncArgs;
    fn call(zelf: &Py<Self>, args: FuncArgs, vm: &Vm) -> PyResult {
        let bound = Self::bind(zelf, args, vm)?;
        vm.with_recursion(" while calling a Python object", || (zelf.body)(vm, bound))
    }
}

impl GetDescriptor for PyrsFunction {
    fn descr_get(
        zelf: &PyObject,
        obj: Option<&PyObject>,
        cls: Option<&PyObject>,
        vm: &Vm,
    ) -> PyResult {
        let (_zelf, obj) = Self::_unwrap(zelf, obj, vm)?;
        Ok(if vm.is_none(obj) && !Self::_cls_is(&cls, obj.class()) {
            zelf.to_owned()
        } else {
            PyBoundMethod::new(obj.to_owned(), zelf.to_owned())
                .into_ref(&vm.ctx)
                .into()
        })
    }
}

impl Representable for PyrsFunction {
    fn repr_str(zelf: &Py<Self>, vm: &Vm) -> PyResult<String> {
        Ok(format!(
            "<function {} at {:#x}>",
            Self::display_name(zelf, vm),
            zelf.as_object().get_id()
        ))
    }
}

#[allow(unused)]
fn _assert_types(_: &PyDict, _: &PyTuple) {}

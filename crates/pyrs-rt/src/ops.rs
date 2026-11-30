//! The operations generated code is allowed to call.

use crate::{Exc, Globals, Obj, R, Vm};
use rustpython_vm::{
    AsObject, PyObjectRef, PyRef, TryFromObject,
    builtins::{PyBaseException, PyDict, PyStr, PyTuple, PyType},
    exceptions::ExceptionCtor,
    function::{FuncArgs, KwArgs},
    protocol::PyIterReturn,
    types::PyComparisonOp,
};

#[inline]
fn name(vm: &Vm, s: &'static str) -> &'static rustpython_vm::builtins::PyStrInterned {
    vm.ctx.intern_str(s)
}

// ---------- module setup ----------

pub(crate) fn new_main_module(vm: &Vm, file: &str) -> R<Globals> {
    let dict = vm.ctx.new_dict();
    dict.set_item("__name__", vm.ctx.new_str("__main__").into(), vm)?;
    dict.set_item("__builtins__", vm.builtins.clone().into(), vm)?;
    dict.set_item("__file__", vm.ctx.new_str(file).into(), vm)?;
    dict.set_item("__doc__", vm.ctx.none(), vm)?;
    dict.set_item("__spec__", vm.ctx.none(), vm)?;
    dict.set_item("__package__", vm.ctx.none(), vm)?;
    let module = vm.new_module("__main__", dict.clone(), None);
    vm.sys_module
        .get_attr("modules", vm)?
        .set_item("__main__", module.into(), vm)?;
    Ok(dict)
}

// ---------- constants ----------

#[inline]
pub fn none(vm: &Vm) -> Obj {
    vm.ctx.none()
}
#[inline]
pub fn bool_(vm: &Vm, b: bool) -> Obj {
    vm.ctx.new_bool(b).into()
}
#[inline]
pub fn int(vm: &Vm, v: i64) -> Obj {
    vm.ctx.new_int(v).into()
}
/// Integer literal too big for i64; `text` is the source token.
pub fn int_big(vm: &Vm, text: &str) -> R {
    let t: String = text.chars().filter(|c| *c != '_').collect();
    let int_t: Obj = vm.ctx.types.int_type.to_owned().into();
    int_t.call((vm.ctx.new_str(t), 0), vm)
}
#[inline]
pub fn float(vm: &Vm, v: f64) -> Obj {
    vm.ctx.new_float(v).into()
}
pub fn complex(vm: &Vm, re: f64, im: f64) -> R {
    let t: Obj = vm.ctx.types.complex_type.to_owned().into();
    t.call((re, im), vm)
}
#[inline]
pub fn str(vm: &Vm, s: &str) -> Obj {
    vm.ctx.new_str(s).into()
}
pub fn bytes(vm: &Vm, b: &[u8]) -> Obj {
    vm.ctx.new_bytes(b.to_vec()).into()
}
pub fn ellipsis(vm: &Vm) -> Obj {
    vm.ctx.ellipsis.clone().into()
}

// ---------- names ----------

pub fn load_global(vm: &Vm, g: &Globals, n: &'static str) -> R {
    let key = name(vm, n);
    if let Some(v) = g.get_item_opt(key, vm)? {
        return Ok(v);
    }
    load_builtin(vm, n)
}

pub fn load_builtin(vm: &Vm, n: &'static str) -> R {
    let key = name(vm, n);
    if let Some(v) = vm.builtins.dict().get_item_opt(key, vm)? {
        return Ok(v);
    }
    Err(vm.new_name_error(format!("name '{n}' is not defined"), key.to_owned()))
}

pub fn store_global(vm: &Vm, g: &Globals, n: &'static str, v: Obj) -> R<()> {
    g.set_item(name(vm, n), v, vm)
}

pub fn del_global(vm: &Vm, g: &Globals, n: &'static str) -> R<()> {
    let key = name(vm, n);
    if g.get_item_opt(key, vm)?.is_none() {
        return Err(vm.new_name_error(format!("name '{n}' is not defined"), key.to_owned()));
    }
    g.del_item(key, vm)
}

/// Read a function-local variable.
pub fn load_local(vm: &Vm, slot: &Option<Obj>, n: &'static str) -> R {
    match slot {
        Some(v) => Ok(v.clone()),
        None => Err(unbound_local(vm, n)),
    }
}

pub fn unbound_local(vm: &Vm, n: &'static str) -> Exc {
    let e = vm.new_exception_msg(
        vm.ctx.exceptions.unbound_local_error.to_owned(),
        format!("cannot access local variable '{n}' where it is not associated with a value")
            .into(),
    );
    let _ = e.as_object().set_attr("name", vm.ctx.new_str(n), vm);
    e
}

pub fn del_local(vm: &Vm, slot: &mut Option<Obj>, n: &'static str) -> R<()> {
    match slot.take() {
        Some(_) => Ok(()),
        None => Err(unbound_local(vm, n)),
    }
}

pub fn load_cell(vm: &Vm, c: &crate::Cell, n: &'static str, is_local: bool) -> R {
    if is_local && !c.is_bound() {
        return Err(unbound_local(vm, n));
    }
    c.get(vm, n)
}

/// Class-body name lookup: class namespace, then the fallback (globals/builtins or a cell).
pub fn ns_load(vm: &Vm, ns: &Obj, n: &'static str) -> R<Option<Obj>> {
    let key = name(vm, n);
    if let Some(d) = ns.downcast_ref::<PyDict>() {
        return d.get_item_opt(key, vm);
    }
    match ns.get_item(key, vm) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.fast_isinstance(vm.ctx.exceptions.key_error) => Ok(None),
        Err(e) => Err(e),
    }
}
pub fn ns_store(vm: &Vm, ns: &Obj, n: &'static str, v: Obj) -> R<()> {
    ns.set_item(name(vm, n), v, vm)
}
pub fn ns_del(vm: &Vm, ns: &Obj, n: &'static str) -> R<()> {
    ns.del_item(name(vm, n), vm)
}

// ---------- truthiness / operators ----------

#[inline]
pub fn truthy(vm: &Vm, o: &Obj) -> R<bool> {
    o.clone().try_to_bool(vm)
}
pub fn not_(vm: &Vm, o: &Obj) -> R {
    Ok(bool_(vm, !truthy(vm, o)?))
}

macro_rules! bin {
    ($($name:ident => $vmf:ident),* $(,)?) => {
        $(#[inline] pub fn $name(vm: &Vm, a: &Obj, b: &Obj) -> R { vm.$vmf(a, b) })*
    };
}
bin!(
    add => _add, sub => _sub, mul => _mul, matmul => _matmul, truediv => _truediv,
    floordiv => _floordiv, mod_ => _mod, lshift => _lshift, rshift => _rshift,
    bitand => _and, bitor => _or, bitxor => _xor,
    iadd => _iadd, isub => _isub, imul => _imul, imatmul => _imatmul, itruediv => _itruediv,
    ifloordiv => _ifloordiv, imod => _imod, ilshift => _ilshift, irshift => _irshift,
    ibitand => _iand, ibitor => _ior, ibitxor => _ixor,
);
pub fn pow(vm: &Vm, a: &Obj, b: &Obj) -> R {
    vm._pow(a, b, vm.ctx.none.as_object())
}
pub fn ipow(vm: &Vm, a: &Obj, b: &Obj) -> R {
    vm._ipow(a, b, vm.ctx.none.as_object())
}
pub fn neg(vm: &Vm, a: &Obj) -> R {
    vm._neg(a)
}
pub fn pos(vm: &Vm, a: &Obj) -> R {
    vm._pos(a)
}
pub fn invert(vm: &Vm, a: &Obj) -> R {
    vm._invert(a)
}

macro_rules! cmp {
    ($($name:ident => $op:ident),*) => {
        $(#[inline] pub fn $name(vm: &Vm, a: &Obj, b: &Obj) -> R { a.as_object().rich_compare(b.as_object(), PyComparisonOp::$op, vm) })*
    };
}
cmp!(lt => Lt, le => Le, eq => Eq, ne => Ne, gt => Gt, ge => Ge);

pub fn is_(vm: &Vm, a: &Obj, b: &Obj) -> R {
    Ok(bool_(vm, a.is(b)))
}
pub fn is_not(vm: &Vm, a: &Obj, b: &Obj) -> R {
    Ok(bool_(vm, !a.is(b)))
}
/// `a in b`
pub fn in_(vm: &Vm, a: &Obj, b: &Obj) -> R {
    Ok(bool_(vm, vm._contains(b, a)?))
}
pub fn not_in(vm: &Vm, a: &Obj, b: &Obj) -> R {
    Ok(bool_(vm, !vm._contains(b, a)?))
}

// ---------- attributes / items ----------

#[inline]
pub fn getattr(vm: &Vm, o: &Obj, n: &'static str) -> R {
    o.get_attr(name(vm, n), vm)
}
pub fn setattr(vm: &Vm, o: &Obj, n: &'static str, v: Obj) -> R<()> {
    o.set_attr(name(vm, n), v, vm)
}
pub fn delattr(vm: &Vm, o: &Obj, n: &'static str) -> R<()> {
    o.del_attr(name(vm, n), vm)
}
#[inline]
pub fn getitem(vm: &Vm, o: &Obj, k: &Obj) -> R {
    o.get_item(k.as_object(), vm)
}
pub fn setitem(vm: &Vm, o: &Obj, k: &Obj, v: Obj) -> R<()> {
    o.set_item(k.as_object(), v, vm)
}
pub fn delitem(vm: &Vm, o: &Obj, k: &Obj) -> R<()> {
    o.del_item(k.as_object(), vm)
}
pub fn slice(vm: &Vm, lo: Option<Obj>, hi: Option<Obj>, step: Option<Obj>) -> R {
    let t: Obj = vm.ctx.types.slice_type.to_owned().into();
    let n = || vm.ctx.none();
    t.call(
        (
            lo.unwrap_or_else(n),
            hi.unwrap_or_else(n),
            step.unwrap_or_else(n),
        ),
        vm,
    )
}

// ---------- calls ----------

#[inline]
pub fn call(vm: &Vm, f: &Obj, args: Vec<Obj>) -> R {
    f.call_with_args(FuncArgs::from(args), vm)
}

/// Call-argument builder for calls with keywords or `*`/`**` unpacking.
pub struct Args {
    pos: Vec<Obj>,
    kw: Vec<(String, Obj)>,
}

impl Args {
    pub fn new() -> Self {
        Args {
            pos: Vec::new(),
            kw: Vec::new(),
        }
    }
    pub fn pos(mut self, v: Obj) -> Self {
        self.pos.push(v);
        self
    }
    pub fn star(mut self, vm: &Vm, it: Obj) -> R<Self> {
        let v: Vec<Obj> = it.try_to_value(vm).map_err(|e| {
            if e.fast_isinstance(vm.ctx.exceptions.type_error) {
                vm.new_type_error(format!(
                    "Value after * must be an iterable, not {}",
                    it.class().name()
                ))
            } else {
                e
            }
        })?;
        self.pos.extend(v);
        Ok(self)
    }
    pub fn kw(mut self, k: &str, v: Obj) -> Self {
        self.kw.push((k.to_owned(), v));
        self
    }
    pub fn starstar(mut self, vm: &Vm, m: Obj) -> R<Self> {
        let keys = call(
            vm,
            &getattr(vm, &m, "keys").map_err(|_| {
                vm.new_type_error(format!(
                    "argument after ** must be a mapping, not {}",
                    m.class().name()
                ))
            })?,
            vec![],
        )?;
        let it = iter(vm, &keys)?;
        while let Some(k) = next(vm, &it)? {
            let ks = k
                .downcast_ref::<PyStr>()
                .ok_or_else(|| vm.new_type_error("keywords must be strings"))?
                .to_string();
            if self.kw.iter().any(|(e, _)| *e == ks) {
                return Err(
                    vm.new_type_error(format!("got multiple values for keyword argument '{ks}'"))
                );
            }
            let v = getitem(vm, &m, &k)?;
            self.kw.push((ks, v));
        }
        Ok(self)
    }
    pub fn call(self, vm: &Vm, f: &Obj) -> R {
        let kwargs: KwArgs = self.kw.into_iter().collect();
        f.call_with_args(FuncArgs::new(self.pos, kwargs), vm)
    }
}

impl Default for Args {
    fn default() -> Self {
        Self::new()
    }
}

// ---------- iteration / unpacking ----------

pub fn iter(vm: &Vm, o: &Obj) -> R {
    Ok(o.get_iter(vm)?.into())
}

#[inline]
pub fn next(vm: &Vm, it: &Obj) -> R<Option<Obj>> {
    match rustpython_vm::protocol::PyIter::new(it.as_object()).next(vm)? {
        PyIterReturn::Return(v) => Ok(Some(v)),
        PyIterReturn::StopIteration(_) => Ok(None),
    }
}

pub fn unpack(vm: &Vm, o: Obj, n: usize) -> R<Vec<Obj>> {
    if let Some(t) = o.downcast_ref::<PyTuple>()
        && t.len() == n
    {
        return Ok(t.as_slice().to_vec());
    }
    let it = o.get_iter(vm).map_err(|e| {
        if e.fast_isinstance(vm.ctx.exceptions.type_error) {
            vm.new_type_error(format!(
                "cannot unpack non-iterable {} object",
                o.class().name()
            ))
        } else {
            e
        }
    })?;
    let it: Obj = it.into();
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        match next(vm, &it)? {
            Some(v) => out.push(v),
            None => {
                return Err(vm.new_value_error(format!(
                    "not enough values to unpack (expected {}, got {})",
                    n,
                    out.len()
                )));
            }
        }
    }
    if next(vm, &it)?.is_some() {
        return Err(vm.new_value_error(format!("too many values to unpack (expected {n})")));
    }
    Ok(out)
}

/// Starred unpacking `a, *b, c = o`: returns `before + [list] + after` values.
pub fn unpack_ex(vm: &Vm, o: Obj, before: usize, after: usize) -> R<Vec<Obj>> {
    let mut elems: Vec<Obj> = o.try_to_value(vm).map_err(|e| {
        if e.fast_isinstance(vm.ctx.exceptions.type_error) {
            vm.new_type_error(format!(
                "cannot unpack non-iterable {} object",
                o.class().name()
            ))
        } else {
            e
        }
    })?;
    if elems.len() < before + after {
        return Err(vm.new_value_error(format!(
            "not enough values to unpack (expected at least {}, got {})",
            before + after,
            elems.len()
        )));
    }
    let tail = elems.split_off(elems.len() - after);
    let mid = elems.split_off(before);
    elems.push(vm.ctx.new_list(mid).into());
    elems.extend(tail);
    Ok(elems)
}

// ---------- containers ----------

pub fn tuple(vm: &Vm, v: Vec<Obj>) -> Obj {
    vm.ctx.new_tuple(v).into()
}
pub fn list(vm: &Vm, v: Vec<Obj>) -> Obj {
    vm.ctx.new_list(v).into()
}
pub fn set(vm: &Vm, v: Vec<Obj>) -> R {
    let t: Obj = vm.ctx.types.set_type.to_owned().into();
    t.call((list(vm, v),), vm)
}
pub fn frozen_or_set_add(vm: &Vm, s: &Obj, v: Obj) -> R<()> {
    call(vm, &getattr(vm, s, "add")?, vec![v]).map(drop)
}
pub fn list_append(vm: &Vm, l: &Obj, v: Obj) -> R<()> {
    call(vm, &getattr(vm, l, "append")?, vec![v]).map(drop)
}
pub fn dict(vm: &Vm, items: Vec<(Obj, Obj)>) -> R {
    let d = vm.ctx.new_dict();
    for (k, v) in items {
        d.set_item(k.as_object(), v, vm)?;
    }
    Ok(d.into())
}

/// Builder for `[*a, b]`, `(*a, b)`, `{*a, b}` displays.
pub struct Seq(Vec<Obj>);
impl Seq {
    pub fn new() -> Self {
        Seq(Vec::new())
    }
    pub fn push(mut self, v: Obj) -> Self {
        self.0.push(v);
        self
    }
    pub fn extend(mut self, vm: &Vm, it: Obj) -> R<Self> {
        let v: Vec<Obj> = it.try_to_value(vm)?;
        self.0.extend(v);
        Ok(self)
    }
    pub fn list(self, vm: &Vm) -> Obj {
        list(vm, self.0)
    }
    pub fn tuple(self, vm: &Vm) -> Obj {
        tuple(vm, self.0)
    }
    pub fn set(self, vm: &Vm) -> R {
        set(vm, self.0)
    }
    pub fn vec(self) -> Vec<Obj> {
        self.0
    }
}
impl Default for Seq {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder for dict displays with `**` unpacking.
pub struct DictB(Obj);
impl DictB {
    pub fn new(vm: &Vm) -> Self {
        DictB(vm.ctx.new_dict().into())
    }
    pub fn item(self, vm: &Vm, k: Obj, v: Obj) -> R<Self> {
        setitem(vm, &self.0, &k, v)?;
        Ok(self)
    }
    pub fn update(self, vm: &Vm, m: Obj) -> R<Self> {
        call(vm, &getattr(vm, &self.0, "update")?, vec![m])?;
        Ok(self)
    }
    pub fn done(self) -> Obj {
        self.0
    }
}

// ---------- strings ----------

pub fn format(vm: &Vm, o: &Obj, spec: &Obj) -> R {
    let spec: PyRef<PyStr> = spec
        .clone()
        .downcast()
        .map_err(|_| vm.new_type_error("format spec must be str"))?;
    Ok(vm.format(o, spec)?.into())
}
pub fn format_plain(vm: &Vm, o: &Obj) -> R {
    Ok(vm.format(o, vm.ctx.empty_str.to_owned())?.into())
}
pub fn to_str(vm: &Vm, o: &Obj) -> R {
    Ok(o.str(vm)?.into())
}
pub fn repr(vm: &Vm, o: &Obj) -> R {
    Ok(o.repr(vm)?.into())
}
pub fn ascii(vm: &Vm, o: &Obj) -> R {
    Ok(o.ascii(vm)?.into())
}
/// Concatenate already-formatted string pieces (f-strings).
pub fn join(vm: &Vm, parts: Vec<Obj>) -> R {
    let mut s = rustpython_vm::common::wtf8::Wtf8Buf::new();
    for p in parts {
        let p = p
            .downcast::<PyStr>()
            .map_err(|_| vm.new_type_error("f-string piece is not a str"))?;
        s.push_wtf8(p.as_wtf8());
    }
    Ok(vm.ctx.new_str(s).into())
}

// ---------- exceptions ----------

/// `raise exc [from cause]`. Returns the exception to propagate.
pub fn raise(vm: &Vm, exc: Obj, cause: Option<Obj>) -> Exc {
    match raise_inner(vm, exc, cause) {
        Ok(e) | Err(e) => {
            contextualize(vm, &e);
            e
        }
    }
}

fn raise_inner(vm: &Vm, exc: Obj, cause: Option<Obj>) -> R<Exc> {
    let ctor = ExceptionCtor::try_from_object(vm, exc)
        .map_err(|_| vm.new_type_error("exceptions must derive from BaseException"))?;
    let e = ctor.instantiate(vm)?;
    if let Some(c) = cause {
        if vm.is_none(&c) {
            e.set_cause(None);
        } else {
            let cctor = ExceptionCtor::try_from_object(vm, c).map_err(|_| {
                vm.new_type_error("exception causes must derive from BaseException")
            })?;
            e.set_cause(Some(cctor.instantiate(vm)?));
        }
    }
    Ok(e)
}

/// Set `__context__` of a newly raised exception to the one being handled.
fn contextualize(vm: &Vm, e: &Exc) {
    if let Some(ctx) = vm.current_exception()
        && !ctx.is(e)
    {
        // break cycles
        let mut o = ctx.clone();
        while let Some(c) = o.__context__() {
            if c.is(e) {
                o.set_context(None);
                break;
            }
            o = c;
        }
        e.set_context(Some(ctx));
    }
}

/// Bare `raise` inside an `except` block.
pub fn reraise(vm: &Vm) -> Exc {
    vm.current_exception()
        .unwrap_or_else(|| vm.new_runtime_error("No active exception to reraise"))
}

/// Does exception `e` match the `except T:` clause type (class or tuple)?
pub fn exc_matches(vm: &Vm, e: &Exc, t: &Obj) -> R<bool> {
    let check = |c: &Obj| -> R<bool> {
        let ok = c
            .downcast_ref::<PyType>()
            .is_some_and(|ty| ty.fast_issubclass(vm.ctx.exceptions.base_exception_type));
        if !ok {
            return Err(vm.new_type_error(
                "catching classes that do not inherit from BaseException is not allowed",
            ));
        }
        e.as_object().is_instance(c, vm)
    };
    if let Some(tup) = t.downcast_ref::<PyTuple>() {
        for c in tup.as_slice() {
            if check(c)? {
                return Ok(true);
            }
        }
        Ok(false)
    } else {
        check(t)
    }
}

pub fn exc_obj(e: &Exc) -> Obj {
    e.clone().into()
}

/// Mark `e` as the exception being handled; returns the previous one to restore.
pub fn begin_handler(vm: &Vm, e: &Exc) -> Option<Exc> {
    let prev = vm.current_exception();
    vm.set_exception(Some(e.clone()));
    prev
}
pub fn end_handler(vm: &Vm, prev: Option<Exc>) {
    vm.set_exception(prev);
}

pub fn assert_fail(vm: &Vm, msg: Option<Obj>) -> Exc {
    let t: Obj = vm.ctx.exceptions.assertion_error.to_owned().into();
    let args = msg.into_iter().collect();
    match call(vm, &t, args) {
        Ok(o) => match o.downcast::<PyBaseException>() {
            Ok(e) => {
                contextualize(vm, &e);
                e
            }
            Err(_) => vm.new_runtime_error("bad AssertionError"),
        },
        Err(e) => e,
    }
}

// ---------- imports ----------

/// `import a.b.c` binds `a`: returns the top-level package.
pub fn import(vm: &Vm, module: &'static str) -> R {
    vm.import(module, 0)
}

/// `import a.b.c as x` binds the submodule itself.
pub fn import_as(vm: &Vm, module: &'static str) -> R {
    let mut m = vm.import(module, 0)?;
    for part in module.split('.').skip(1) {
        m = m.get_attr(&*vm.ctx.new_str(part), vm)?;
    }
    Ok(m)
}

/// `from module import names...` (level = number of leading dots).
pub fn import_from_module(vm: &Vm, module: &'static str, names: &[&str], level: usize) -> R {
    let fromlist: Vec<Obj> = names.iter().map(|n| str(vm, n)).collect();
    vm.import_from(module, vm.ctx.new_tuple(fromlist), level)
}

pub fn import_from(vm: &Vm, module: &Obj, n: &'static str) -> R {
    if let Some(v) = vm.get_attribute_opt(module, name(vm, n))? {
        return Ok(v);
    }
    let modname = module
        .get_attr("__name__", vm)
        .ok()
        .and_then(|o| o.downcast::<PyStr>().ok())
        .map(|s| s.to_string());
    if let Some(mn) = &modname
        && let Ok(sub) = vm
            .sys_module
            .get_attr("modules", vm)?
            .get_item(&*vm.ctx.new_str(format!("{mn}.{n}")), vm)
    {
        return Ok(sub);
    }
    let mn = modname.unwrap_or_else(|| "<unknown module name>".to_owned());
    let loc = module
        .get_attr("__file__", vm)
        .ok()
        .and_then(|o| o.downcast::<PyStr>().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "unknown location".to_owned());
    Err(vm.new_import_error(
        format!("cannot import name '{n}' from '{mn}' ({loc})"),
        vm.ctx.new_str(mn),
    ))
}

/// `from module import *` into a globals dict.
pub fn import_star(vm: &Vm, module: &Obj, g: &Globals) -> R<()> {
    if let Ok(all) = module.get_attr("__all__", vm) {
        let names: Vec<Obj> = all.try_to_value(vm)?;
        for n in names {
            let ns = n
                .clone()
                .downcast::<PyStr>()
                .map_err(|_| vm.new_type_error("__all__ must contain str"))?;
            let v = module.get_attr(&*ns, vm)?;
            g.set_item(n.as_object(), v, vm)?;
        }
    } else if let Some(d) = module.dict() {
        for (k, v) in d {
            if let Some(s) = k.downcast_ref::<PyStr>()
                && !s.to_string().starts_with('_')
            {
                g.set_item(k.as_object(), v, vm)?;
            }
        }
    }
    Ok(())
}

// ---------- functions / classes ----------

#[allow(clippy::too_many_arguments)]
pub fn new_function(
    vm: &Vm,
    g: &Globals,
    sig: &'static crate::Sig,
    qualname: &str,
    doc: Option<&str>,
    defaults: Vec<Obj>,
    kwdefaults: Vec<Option<Obj>>,
    body: impl Fn(&Vm, Vec<Obj>) -> R + Send + Sync + 'static,
) -> Obj {
    let module = g
        .get_item_opt("__name__", vm)
        .ok()
        .flatten()
        .unwrap_or_else(|| vm.ctx.none());
    crate::PyrsFunction::new(
        vm,
        sig,
        qualname,
        module,
        doc.map(|d| str(vm, d)),
        defaults,
        kwdefaults,
        Box::new(body),
    )
}

/// Steps 1-2 of class creation: pick the metaclass and prepare the namespace.
pub fn class_prepare(
    vm: &Vm,
    g: &Globals,
    nm: &'static str,
    qualname: &str,
    bases: &[Obj],
    kwargs: &mut Vec<(String, Obj)>,
) -> R<(Obj, Obj)> {
    let mut meta: Option<Obj> = None;
    if let Some(i) = kwargs.iter().position(|(k, _)| k == "metaclass") {
        meta = Some(kwargs.remove(i).1);
    }
    let meta = match meta {
        Some(m) => m,
        None => {
            let mut winner: PyRef<PyType> = vm.ctx.types.type_type.to_owned();
            for b in bases {
                let bt = b.class().to_owned();
                if bt.fast_issubclass(&winner) {
                    winner = bt;
                }
            }
            winner.into()
        }
    };
    let bases_t = tuple(vm, bases.to_vec());
    let ns = match vm.get_attribute_opt(&meta, "__prepare__")? {
        Some(prep) => {
            let mut a = Args::new().pos(str(vm, nm)).pos(bases_t);
            for (k, v) in kwargs.iter() {
                a = a.kw(k, v.clone());
            }
            a.call(vm, &prep)?
        }
        None => vm.ctx.new_dict().into(),
    };
    let module = g
        .get_item_opt("__name__", vm)?
        .unwrap_or_else(|| vm.ctx.none());
    ns.set_item("__module__", module, vm)?;
    ns.set_item("__qualname__", str(vm, qualname), vm)?;
    Ok((meta, ns))
}

/// Step 3: call the metaclass with the filled namespace.
pub fn class_finish(
    vm: &Vm,
    meta: &Obj,
    nm: &'static str,
    bases: Vec<Obj>,
    ns: Obj,
    kwargs: Vec<(String, Obj)>,
) -> R {
    let mut a = Args::new().pos(str(vm, nm)).pos(tuple(vm, bases)).pos(ns);
    for (k, v) in kwargs {
        a = a.kw(&k, v);
    }
    a.call(vm, meta)
}

/// Zero-argument `super()` inside a method.
pub fn super_(vm: &Vm, class_cell: &crate::Cell, first_arg: Option<Obj>) -> R {
    let cls = class_cell
        .get(vm, "__class__")
        .map_err(|_| vm.new_runtime_error("super(): __class__ cell not found"))?;
    let first = first_arg.ok_or_else(|| vm.new_runtime_error("super(): no arguments"))?;
    let t: Obj = vm.ctx.types.super_type.to_owned().into();
    call(vm, &t, vec![cls, first])
}

// ---------- with ----------

/// `with mgr:` entry: returns (exit-callable, value of `__enter__`).
pub fn with_enter(vm: &Vm, mgr: &Obj) -> R<(Obj, Obj)> {
    let cls: Obj = mgr.class().to_owned().into();
    let enter = vm.get_attribute_opt(&cls, "__enter__")?;
    let exit = vm.get_attribute_opt(&cls, "__exit__")?;
    let (Some(enter), Some(exit)) = (enter, exit) else {
        let missing = if mgr.class().get_attr(name(vm, "__enter__")).is_none() {
            "the context manager protocol"
        } else {
            "the context manager protocol (missed __exit__ method)"
        };
        return Err(vm.new_type_error(format!(
            "'{}' object does not support {missing}",
            mgr.class().name()
        )));
    };
    let bound_exit = bind(vm, &exit, mgr)?;
    let v = call(vm, &bind(vm, &enter, mgr)?, vec![])?;
    Ok((bound_exit, v))
}

fn bind(vm: &Vm, f: &Obj, obj: &Obj) -> R {
    if let Some(descr_get) = f.class().slots.descr_get.load() {
        descr_get(f, Some(obj), Some(obj.class().as_object()), vm)
    } else {
        Ok(f.clone())
    }
}

pub fn with_exit_ok(vm: &Vm, exit: &Obj) -> R<()> {
    let n = vm.ctx.none();
    call(vm, exit, vec![n.clone(), n.clone(), n]).map(drop)
}

/// Returns true when `__exit__` suppressed the exception.
pub fn with_exit_exc(vm: &Vm, exit: &Obj, e: &Exc) -> R<bool> {
    let prev = begin_handler(vm, e);
    let tb = e
        .__traceback__()
        .map(|t| -> PyObjectRef { t.into() })
        .unwrap_or_else(|| vm.ctx.none());
    let r = call(
        vm,
        exit,
        vec![e.class().to_owned().into(), e.clone().into(), tb],
    );
    end_handler(vm, prev);
    truthy(vm, &r?)
}

/// `globals()` at module/function level.
pub fn globals_obj(g: &Globals) -> Obj {
    g.clone().into()
}

/// Python int -> i64 (for small internal arguments like annotation formats).
pub fn as_i64(vm: &Vm, o: &Obj) -> R<i64> {
    let i = o.try_index(vm)?;
    i.try_to_primitive::<i64>(vm)
}

pub fn not_implemented_error(vm: &Vm) -> Exc {
    vm.new_exception_empty(vm.ctx.exceptions.not_implemented_error.to_owned())
}

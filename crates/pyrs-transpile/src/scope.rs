//! Symbol analysis: which names a scope binds, which it reads from enclosing
//! scopes, and which of its locals must live in shared cells for closures.

use ruff_python_ast::{
    self as ast, Expr, ExprContext, Stmt,
    visitor::{self, Visitor},
};
use std::collections::BTreeSet;

pub type Names = BTreeSet<String>;

#[derive(Default, Debug, Clone)]
pub struct ScopeInfo {
    /// Names bound in this scope (assignment, def, import, params, ...).
    pub bound: Names,
    /// `global` declarations.
    pub globals: Names,
    /// `nonlocal` declarations.
    pub nonlocals: Names,
    /// Every name read, written or deleted here (excluding comprehension vars).
    pub refs: Names,
    /// Union of the free candidates of directly nested scopes.
    pub nested_free: Names,
}

impl ScopeInfo {
    /// Locals of a function scope (params included by the caller).
    pub fn locals(&self) -> Names {
        self.bound
            .iter()
            .filter(|n| !self.globals.contains(*n) && !self.nonlocals.contains(*n))
            .cloned()
            .collect()
    }

    /// Names a function scope wants from enclosing function scopes.
    pub fn function_free(&self) -> Names {
        let locals = self.locals();
        let mut out: Names = self
            .refs
            .iter()
            .chain(self.nested_free.iter())
            .chain(self.nonlocals.iter())
            .filter(|n| !locals.contains(*n) && !self.globals.contains(*n))
            .cloned()
            .collect();
        if self.refs.contains("super") {
            out.insert("__class__".into());
        }
        out
    }

    /// Names a class body wants from enclosing function scopes.
    pub fn class_free(&self) -> Names {
        self.refs
            .iter()
            .filter(|n| !self.bound.contains(*n))
            .chain(self.nested_free.iter().filter(|n| *n != "__class__"))
            .filter(|n| !self.globals.contains(*n))
            .cloned()
            .collect()
    }

    /// Locals captured by nested scopes: these become cells.
    pub fn cells(&self) -> Names {
        self.locals()
            .intersection(&self.nested_free)
            .cloned()
            .collect()
    }
}

struct Collector {
    info: ScopeInfo,
    comp_vars: Vec<Names>,
    comp_target_mode: bool,
}

impl Collector {
    fn new() -> Self {
        Collector {
            info: ScopeInfo::default(),
            comp_vars: vec![],
            comp_target_mode: false,
        }
    }
    fn is_comp_var(&self, n: &str) -> bool {
        self.comp_vars.iter().any(|s| s.contains(n))
    }
    fn bind(&mut self, n: &str) {
        self.info.bound.insert(n.to_owned());
        self.info.refs.insert(n.to_owned());
    }
    fn nested(&mut self, free: Names) {
        for n in free {
            if !self.is_comp_var(&n) {
                self.info.nested_free.insert(n);
            }
        }
    }
    fn visit_params_defaults(&mut self, p: &ast::Parameters) {
        for a in p
            .posonlyargs
            .iter()
            .chain(p.args.iter())
            .chain(p.kwonlyargs.iter())
        {
            if let Some(d) = &a.default {
                self.visit_expr(d);
            }
        }
    }
    fn comprehension(&mut self, gens: &[ast::Comprehension], elts: &[&Expr]) {
        // The first iterable is evaluated in the enclosing scope.
        let mut first = true;
        self.comp_vars.push(Names::new());
        for g in gens {
            if first {
                let saved = self.comp_vars.pop().unwrap();
                self.visit_expr(&g.iter);
                self.comp_vars.push(saved);
                first = false;
            } else {
                self.visit_expr(&g.iter);
            }
            self.comp_target_mode = true;
            self.visit_expr(&g.target);
            self.comp_target_mode = false;
            for i in &g.ifs {
                self.visit_expr(i);
            }
        }
        for e in elts {
            self.visit_expr(e);
        }
        self.comp_vars.pop();
    }
}

pub fn param_names(p: &ast::Parameters) -> Vec<String> {
    let mut v = vec![];
    for a in p.posonlyargs.iter().chain(p.args.iter()) {
        v.push(a.parameter.name.id.to_string());
    }
    if let Some(a) = &p.vararg {
        v.push(a.name.id.to_string());
    }
    for a in &p.kwonlyargs {
        v.push(a.parameter.name.id.to_string());
    }
    if let Some(a) = &p.kwarg {
        v.push(a.name.id.to_string());
    }
    v
}

pub fn analyze_function(params: Option<&ast::Parameters>, body: &[Stmt]) -> ScopeInfo {
    let mut c = Collector::new();
    if let Some(p) = params {
        for n in param_names(p) {
            c.bind(&n);
        }
    }
    for s in body {
        c.visit_stmt(s);
    }
    c.info
}

pub fn analyze_lambda(params: Option<&ast::Parameters>, body: &Expr) -> ScopeInfo {
    let mut c = Collector::new();
    if let Some(p) = params {
        for n in param_names(p) {
            c.bind(&n);
        }
    }
    c.visit_expr(body);
    c.info
}

pub fn analyze_class(body: &[Stmt]) -> ScopeInfo {
    analyze_function(None, body)
}

impl<'a> Visitor<'a> for Collector {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(f) => {
                for d in &f.decorator_list {
                    self.visit_expr(&d.expression);
                }
                self.visit_params_defaults(&f.parameters);
                self.bind(f.name.id.as_str());
                let inner = analyze_function(Some(&f.parameters), &f.body);
                self.nested(inner.function_free());
            }
            Stmt::ClassDef(c) => {
                for d in &c.decorator_list {
                    self.visit_expr(&d.expression);
                }
                if let Some(a) = &c.arguments {
                    self.visit_arguments(a);
                }
                self.bind(c.name.id.as_str());
                let inner = analyze_class(&c.body);
                self.nested(inner.class_free());
            }
            Stmt::Global(g) => {
                for n in &g.names {
                    self.info.globals.insert(n.id.to_string());
                }
            }
            Stmt::Nonlocal(g) => {
                for n in &g.names {
                    self.info.nonlocals.insert(n.id.to_string());
                }
            }
            Stmt::Import(i) => {
                for a in &i.names {
                    let n = match &a.asname {
                        Some(x) => x.id.to_string(),
                        None => a.name.id.split('.').next().unwrap().to_owned(),
                    };
                    self.bind(&n);
                }
            }
            Stmt::ImportFrom(i) => {
                for a in &i.names {
                    let n = a.asname.as_ref().unwrap_or(&a.name).id.to_string();
                    if n != "*" {
                        self.bind(&n);
                    }
                }
            }
            Stmt::Try(t) => {
                for h in &t.handlers {
                    let ast::ExceptHandler::ExceptHandler(h) = h;
                    if let Some(n) = &h.name {
                        self.bind(n.id.as_str());
                    }
                }
                visitor::walk_stmt(self, stmt);
            }
            Stmt::AnnAssign(a) => {
                // annotations are lazily evaluated (PEP 649) and never run here
                self.visit_expr(&a.target);
                if let Some(v) = &a.value {
                    self.visit_expr(v);
                }
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_annotation(&mut self, _expr: &'a Expr) {}

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Name(n) => {
                let id = n.id.as_str();
                if self.comp_target_mode {
                    self.comp_vars.last_mut().unwrap().insert(id.to_owned());
                    return;
                }
                if self.is_comp_var(id) {
                    return;
                }
                match n.ctx {
                    ExprContext::Store | ExprContext::Del => self.bind(id),
                    _ => {
                        self.info.refs.insert(id.to_owned());
                    }
                }
            }
            Expr::Named(n) => {
                // walrus binds in the enclosing function scope, even in comprehensions
                let saved = std::mem::take(&mut self.comp_vars);
                self.visit_expr(&n.target);
                self.comp_vars = saved;
                self.visit_expr(&n.value);
            }
            Expr::Lambda(l) => {
                if let Some(p) = &l.parameters {
                    self.visit_params_defaults(p);
                }
                let inner = analyze_lambda(l.parameters.as_deref(), &l.body);
                self.nested(inner.function_free());
            }
            Expr::ListComp(c) => self.comprehension(&c.generators, &[&c.elt]),
            Expr::SetComp(c) => self.comprehension(&c.generators, &[&c.elt]),
            Expr::Generator(c) => self.comprehension(&c.generators, &[&c.elt]),
            Expr::DictComp(c) => match &c.key {
                Some(k) => self.comprehension(&c.generators, &[k, &c.value]),
                None => self.comprehension(&c.generators, &[&c.value]),
            },
            _ => visitor::walk_expr(self, expr),
        }
    }
}

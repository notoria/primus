#![allow(dead_code)]
use prolog_parser::{Interner, Sym};

/// Predicate Indicator.
#[derive(Debug, Clone, PartialEq)]
pub enum Pi {
    Call(usize), // Module: builtins.
    Func((Sym, Sym), usize), // (Module, Name), Arity.
                      // System(SystemClause),
}

impl Pi {
    pub fn arity(&self) -> usize {
        match *self {
            Pi::Call(n) => n,
            Pi::Func(_, n) => n,
        }
    }
}

/*
impl Clause {
    pub fn new(interner: &mut Interner, module: &str, name: &str, arity: usize) -> Clause {
        let module_sym = interner.get_or_intern(module);
        match name {
            "$call" => Clause::CallN(module_sym),
            _ => {
                let name_sym = interner.get_or_intern(name);
                Clause::Func((module_sym, name_sym), arity)
            }
        }
    }

    pub fn name<'a, 'b: 'a>(&'a self, interner: &'b Interner) -> Option<&'a str> {
        match *self {
            Clause::Call(_) => Some("$call"),
            Clause::Func((_, sym), _) => interner.resolve(sym),
        }
    }
}
// */

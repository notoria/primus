#![allow(dead_code)]
use prolog_parser::{Interner, Sym};

/// Predicate Indicator.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pi<'sym>(pub Sym<'sym>, pub usize);

impl<'sym> Pi<'sym> {
    pub fn new(s: Sym<'sym>, arity: usize) -> Pi {
        Pi(s, arity)
    }

    pub fn arity(&self) -> usize {
        let Pi(_, n) = *self;
        n
    }
}

/*
/// Predicate Indicator.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Pi {
    Call(usize), // Module: builtins.
    // The issue of module can be solved once a Prolog loader is written.
    Func(Sym, usize), // (Module, Name), Arity.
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
// */

use prolog_parser::ast;
use prolog_parser::{Interner, Sym, Term};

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

#[derive(Debug, Clone)]
pub enum Clause<'sym> {
    Fact(Term<'sym>),
    Rule(Term<'sym>, Vec<Term<'sym>>), // Head :- Body.
}

impl<'sym> From<Term<'sym>> for Clause<'sym> {
    fn from(term: Term<'sym>) -> Clause<'sym> {
        match term {
            Term::Compound(sym, mut args) if sym == ":-" && args.len() == 2 => {
                let body = args.pop().unwrap();
                let head = args.pop().unwrap();
                Clause::Rule(head, ast::unfold_by_str(body, ","))
            }
            term => Clause::Fact(term),
        }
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

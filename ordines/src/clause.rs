use prolog_parser::ast;
use prolog_parser::Constant;
use prolog_parser::{Sym, Term};

use std::convert::TryFrom;
use std::fmt;

/// Predicate Indicator.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Pi<'sym>(pub Sym<'sym>, pub usize);

impl<'sym> fmt::Debug for Pi<'sym> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Pi(sym, arity) = self;
        write!(f, "{:?}/{:?}", sym, arity)
    }
}

impl<'sym> Pi<'sym> {
    pub fn new(s: Sym<'sym>, arity: usize) -> Pi {
        Pi(s, arity)
    }

    pub fn arity(&self) -> usize {
        let Pi(_, n) = *self;
        n
    }

    pub fn pair(&self) -> (Sym<'sym>, usize) {
        (self.0, self.1)
    }
}

#[derive(Debug, Clone)]
pub enum Clause<'sym> {
    Fact(Term<'sym>),
    Rule(Term<'sym>, Vec<Term<'sym>>), // Head :- Body.
}

impl<'sym> Clause<'sym> {
    pub fn name(&self) -> Option<Sym<'sym>> {
        match self {
            Clause::Fact(term) => term.name(),
            Clause::Rule(term, ..) => term.name(),
        }
    }

    pub fn arity(&self) -> usize {
        match self {
            Clause::Fact(term) => term.arity(),
            Clause::Rule(term, ..) => term.arity(),
        }
    }
}

impl<'sym> TryFrom<Term<'sym>> for Clause<'sym> {
    type Error = Term<'sym>;

    fn try_from(term: Term<'sym>) -> Result<Clause<'sym>, Term<'sym>> {
        // TODO: Check even deeper that a 'Term' is a valid `Clause`.
        // Example: ?- 1.
        match term {
            Term::Compound(sym, ref args) if sym == ":-" && args.len() == 2 => {
                match args.first().unwrap() {
                    Term::Atomic(Constant::Atom(_)) | Term::Compound(..) => (),
                    _ => return Err(term),
                }
            }
            Term::Atomic(Constant::Atom(_)) | Term::Compound(..) => (),
            term => return Err(term),
        }
        match term {
            Term::Compound(sym, mut args) if sym == ":-" && args.len() == 2 => {
                let body = args.pop().unwrap();
                let head = args.pop().unwrap();
                Ok(Clause::Rule(head, ast::unfold_by_str(body, ",")))
            }
            term => Ok(Clause::Fact(term)),
        }
    }
}

pub type Predicate<'sym> = Vec<Clause<'sym>>;

pub fn gather_predicates<'sym>(
    mut clauses: &[Clause<'sym>],
) -> Vec<Predicate<'sym>> {
    let mut predicates = Vec::with_capacity(clauses.len());
    while !clauses.is_empty() {
        let mut i = 0;
        for clauses2 in clauses.windows(2) {
            if clauses2[0].arity() == clauses2[1].arity()
                && clauses2[0].name() == clauses2[1].name()
            {
                i += 1;
            } else {
                break;
            }
        }
        i += 1;
        predicates.push(Predicate::from(&clauses[..i]));
        clauses = &clauses[i..];
    }
    predicates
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

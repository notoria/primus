use prolog_parser::Constant;
use prolog_parser::{Atom, Term};

use std::convert::TryFrom;
use std::fmt;

/// Predicate Indicator.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pi(pub Atom, pub usize);

impl fmt::Debug for Pi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Pi(atom, arity) = self;
        write!(f, "{:?}/{:?}", atom, arity)
    }
}

impl Pi {
    pub fn new(atom: Atom, arity: usize) -> Pi {
        Pi(atom, arity)
    }

    pub fn arity(&self) -> usize {
        let Pi(_, n) = *self;
        n
    }

    pub fn pair(&self) -> (&str, usize) {
        (&*self.0, self.1)
    }
}

#[derive(Debug, Clone)]
pub enum Clause {
    Fact(Term),
    Rule(Term, Vec<Term>), // Head :- Body.
}

impl Clause {
    pub fn name(&self) -> Option<&Atom> {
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

impl TryFrom<Term> for Clause {
    type Error = Term;

    fn try_from(term: Term) -> Result<Clause, Term> {
        // TODO: Check even deeper that a 'Term' is a valid `Clause`.
        // Example: ?- 1.
        match term {
            Term::Compound(ref atom, ref args)
                if &**atom == ":-" && args.len() == 2 =>
            {
                match args.first().unwrap() {
                    Term::Atomic(Constant::Atom(_)) | Term::Compound(..) => (),
                    _ => return Err(term),
                }
            }
            Term::Atomic(Constant::Atom(_)) | Term::Compound(..) => (),
            term => return Err(term),
        }
        match term {
            Term::Compound(ref atom, mut args)
                if &**atom == ":-" && args.len() == 2 =>
            {
                let body = args.pop().unwrap();
                let head = args.pop().unwrap();
                // Ok(Clause::Rule(head, body.unfold_by_str(",")))
                Ok(Clause::Rule(head, body.unfold_by_pi((",", 2))))
            }
            term => Ok(Clause::Fact(term)),
        }
    }
}

pub type Predicate = Vec<Clause>;

pub fn gather_predicates(mut clauses: &[Clause]) -> Vec<Predicate> {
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

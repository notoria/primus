use prolog_parser::Atom;

mod clause;

pub use clause::Clause;

use std::fmt::{self, Debug};

pub type Predicate = Vec<Clause>;

/// Predicate Indicator.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pi(pub Atom, pub usize);

impl Debug for Pi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Pi(atom, arity) = self;
        write!(f, "{:?}/{:?}", atom, arity)
    }
}

impl Pi {
    // Maybe from instead?
    #[allow(dead_code)]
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

pub fn gather_from_clauses(clauses: Vec<Clause>) -> Vec<Predicate> {
    let mut predicates = Vec::with_capacity(clauses.len());
    let mut predicate = Predicate::new();
    for clause in clauses.into_iter() {
        match predicate.last() {
            None => predicate.push(clause),
            Some(cl)
                if cl.name() == clause.name()
                    && cl.arity() == clause.arity() =>
            {
                predicate.push(clause)
            }
            Some(_) => {
                predicates.push(predicate);
                predicate = vec![clause];
            }
        }
    }
    if !predicate.is_empty() {
        predicates.push(predicate);
    }

    predicates
}

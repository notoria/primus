use prolog::{Atom, Constant, Term};

// Invariant: It must be a valid clause.
#[derive(Debug, Clone)]
pub enum Clause {
    Fact(Term),
    Rule(Term, Vec<Term>), // Head :- Body.
}

impl Clause {
    pub fn name(&self) -> &Atom {
        match self {
            Clause::Rule(term, ..) | Clause::Fact(term) => term.name().unwrap(),
        }
    }

    pub fn arity(&self) -> usize {
        match self {
            Clause::Rule(term, ..) | Clause::Fact(term) => {
                term.arity().unwrap()
            }
        }
    }

    pub fn args(&self) -> Option<&[Term]> {
        match self {
            Clause::Fact(term) | Clause::Rule(term, _) => match term {
                Term::Compound(_, args) => Some(args),
                Term::Atomic(_) => None,
                _ => unreachable!(),
            },
        }
    }
}

impl TryFrom<Term> for Clause {
    type Error = Term;

    fn try_from(term: Term) -> Result<Clause, Term> {
        let is_valid = |term: &Term| -> bool {
            match term {
                Term::Atomic(Constant::Atom(_)) | Term::Compound(..) => true,
                _ => false,
            }
        };
        match term {
            Term::Compound(ref atom, ref args)
                if &**atom == ":-" && args.len() == 2 =>
            {
                if !is_valid(&args[0]) {
                    return Err(term);
                }
                let terms = args[1].unfold_by_pi_ref((",", 2));
                if terms.into_iter().any(|term| !is_valid(term)) {
                    return Err(term);
                }
            }
            Term::Compound(ref atom, ref args)
                if &**atom == "?-" && args.len() == 1 =>
            {
                let terms = args[0].unfold_by_pi_ref((",", 2));
                if terms.into_iter().any(|term| !is_valid(term)) {
                    return Err(term);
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
                Ok(Clause::Rule(head, body.unfold_by_pi((",", 2))))
            }
            term => Ok(Clause::Fact(term)),
        }
    }
}

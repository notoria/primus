use prolog::{Atom, Term};

#[derive(Debug, Clone)]
pub struct Clause {
    head: Term,
    body: Vec<Term>,
}

impl Clause {
    pub fn indicator(&self) -> (&Atom, usize) {
        self.head.indicator().unwrap()
    }

    pub fn name(&self) -> &Atom {
        self.head.name().unwrap()
    }

    pub fn arity(&self) -> usize {
        self.head.arity().unwrap()
    }

    pub fn args(&self) -> &[Term] {
        self.head.args().unwrap()
    }

    pub fn goals(&self) -> &[Term] {
        &self.body
    }
}

impl TryFrom<Term> for Clause {
    type Error = Term;

    fn try_from(term: Term) -> Result<Clause, Term> {
        match term.indicator() {
            Some((name, 2)) if &**name == ":-" => {
                let args = term.args().unwrap();
                if args[0].indicator().is_none() {
                    return Err(term);
                }
                let terms = args[1].unfold_by_pi_ref((",", 2));
                if terms.into_iter().any(|term| term.indicator().is_none()) {
                    return Err(term);
                }
            }
            Some(_) => (),
            None => return Err(term),
        }
        let clause = match term {
            Term::Compound(ref name, mut args)
                if &**name == ":-" && args.len() == 2 =>
            {
                let body = args.pop().unwrap().unfold_by_pi((",", 2));
                let head = args.pop().unwrap();
                Clause { head, body }
            }
            term => {
                let head = term;
                let body = Vec::new();
                Clause { head, body }
            }
        };
        Ok(clause)
    }
}

impl Into<(Option<Term>, Vec<Term>)> for Clause {
    fn into(self) -> (Option<Term>, Vec<Term>) {
        (Some(self.head), self.body)
    }
}

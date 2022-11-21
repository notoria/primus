use prolog::Term;

#[derive(Debug, Clone)]
pub struct Query {
    body: Vec<Term>,
}

impl Query {
    pub fn goals(&self) -> &[Term] {
        &self.body
    }
}

impl TryFrom<Term> for Query {
    type Error = Term;

    fn try_from(term: Term) -> Result<Query, Term> {
        match term.indicator() {
            Some((name, 1)) if &**name == "?-" || &**name == ":-" => {
                let terms = term.args().unwrap()[0].unfold_by_pi_ref((",", 2));
                if terms.into_iter().any(|term| term.indicator().is_none()) {
                    return Err(term);
                }
            }
            _ => return Err(term),
        }
        let query = match term {
            Term::Compound(_, mut args) => {
                let body = args.pop().unwrap().unfold_by_pi((",", 2));
                Query { body }
            }
            _ => unreachable!(),
        };
        Ok(query)
    }
}

impl Into<(Option<Term>, Vec<Term>)> for Query {
    fn into(self) -> (Option<Term>, Vec<Term>) {
        (None, self.body)
    }
}

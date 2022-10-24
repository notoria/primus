mod clause;

pub use clause::Clause;
pub type Predicate = Vec<Clause>;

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

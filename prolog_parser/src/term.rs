use crate::ast::{Atom, Constant, Var};

use std::mem;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Term {
    Variable(Var),
    Atomic(Constant),
    Compound(Atom, Vec<Term>),
}

impl Term {
    pub fn try_into_constant(self) -> Result<Constant, Term> {
        match self {
            Term::Atomic(c) => Ok(c),
            term => Err(term),
        }
    }

    pub fn args(&self) -> Option<&[Term]> {
        match *self {
            Term::Compound(_, ref args) => {
                if args.is_empty() {
                    None
                } else {
                    Some(args)
                }
            }
            _ => None,
        }
    }

    pub fn name(&self) -> Option<&Atom> {
        match *self {
            Term::Atomic(Constant::Atom(ref atom))
            | Term::Compound(ref atom, ..) => Some(atom),
            _ => None,
        }
    }

    pub fn arity(&self) -> usize {
        match *self {
            Term::Compound(_, ref child_terms, ..) => child_terms.len(),
            _ => 0,
        }
    }

    pub fn unfold_by_pi(self, pi: (&str, usize)) -> Vec<Term> {
        unfold_by_pi(self, pi, Vec::new())
    }

    pub fn unfold_by_pi_ref(&self, pi: (&str, usize)) -> Vec<&Term> {
        unfold_by_pi_ref(self, pi, Vec::new())
    }

    pub fn unfold_by_str(self, s: &str) -> Vec<Term> {
        let mut terms = vec![];
        let mut term = self;
        loop {
            if let Term::Compound(ref atom, ref mut subterms) = term {
                if &**atom == s && subterms.len() == 2 {
                    let next = subterms.pop().unwrap();
                    terms.push(subterms.pop().unwrap());
                    term = next;
                    continue;
                }
            }
            break;
        }
        terms.push(term);
        terms
    }

    /* TODO: Try to write a non-recursive one.
    pub fn tree_walk<F>(self, f: &mut F) -> Term
    where
        F: FnMut(Term) -> Term,
    {
        match self {
            term @ Term::Variable(_) => f(term),
            term @ Term::Atomic(_) => f(term),
            Term::Compound(atom, args) => {
                let args =
                    args.into_iter().map(|term| term.tree_walk(f)).collect();
                Term::Compound(atom, args)
            }
        }
    }
    // */

    pub fn pre_order_walk<F>(self, f: &mut F) -> Term
    where
        F: FnMut(Term) -> Term,
    {
        let mut pairs = Vec::new();
        let mut indices = Vec::new();
        let mut input = vec![self];
        let mut output = Vec::new();
        loop {
            match (pairs.last(), indices.last()) {
                (Some((_, arity)), Some(i)) => {
                    let arity = *arity;
                    let i = *i;
                    let len = output[i..].len();
                    if len == arity {
                        let _ = indices.pop();
                        let (atom, _) = pairs.pop().unwrap();
                        let args = output.split_off(i);
                        let term = Term::Compound(atom, args);
                        output.push(term);
                        continue;
                    } else if len > arity {
                        unreachable!()
                    }
                }
                (None, None) => (),
                _ => unreachable!(),
            }
            let term = match input.pop() {
                Some(term) => term,
                None => break,
            };
            match term {
                term @ Term::Variable(_) => output.push(f(term)),
                term @ Term::Atomic(_) => output.push(f(term)),
                Term::Compound(atom, args) => {
                    pairs.push((atom, args.len()));
                    indices.push(output.len());
                    input.extend(args.into_iter().rev());
                }
            }
        }
        assert!(output.len() == 1);
        output.pop().unwrap()
    }

    pub fn pre_order_walk_by_ref<F>(&self, f: &mut F)
    where
        F: FnMut(&Term),
    {
        /*
        f(self);
        match self {
            Term::Variable(..) => (),
            Term::Atomic(..) => (),
            Term::Compound(.., args) => {
                args.iter().for_each(|arg| arg.pre_order_walk_by_ref(f))
            }
        }
        // */
        let mut terms = vec![self];
        while let Some(term) = terms.pop() {
            f(term);
            match term {
                Term::Variable(..) => (),
                Term::Atomic(..) => (),
                Term::Compound(.., args) => terms.extend(args.iter().rev()),
            }
        }
    }

    pub fn post_order_walk_by_ref<F>(&self, f: &mut F)
    where
        F: FnMut(&Term),
    {
        /*
        match self {
            Term::Variable(..) => (),
            Term::Atomic(..) => (),
            Term::Compound(.., args) => {
                args.iter().for_each(|arg| arg.post_order_walk_by_ref(f))
            }
        }
        f(self);
        // */
        /* It doesn't seem to be easy.
        let mut terms = vec![self];
        while let Some(term) = terms.pop() {
            match term {
                Term::Variable(..) => (),
                Term::Atomic(..) => (),
                Term::Compound(.., args) => terms.extend(args.iter().rev()),
            }
            f(term);
        }
        // */
        self.post_order_iter().for_each(f);
    }

    pub fn post_order_iter<'a>(&'a self) -> PostOrderIter<'a> {
        PostOrderIter::new(self)
    }
}

fn unfold_by_pi(
    term: Term,
    pi: (&str, usize),
    mut terms: Vec<Term>,
) -> Vec<Term> {
    match term {
        Term::Compound(atom, subterms)
            if &*atom == pi.0 && subterms.len() == pi.1 =>
        {
            for term in subterms.into_iter() {
                terms = unfold_by_pi(term, pi, terms);
            }
        }
        term => terms.push(term),
    }
    terms
}

fn unfold_by_pi_ref<'term>(
    term: &'term Term,
    pi: (&str, usize),
    mut terms: Vec<&'term Term>,
) -> Vec<&'term Term> {
    match term {
        Term::Compound(atom, subterms)
            if &**atom == pi.0 && subterms.len() == pi.1 =>
        {
            for term in subterms.into_iter() {
                terms = unfold_by_pi_ref(term, pi, terms);
            }
        }
        term => terms.push(term),
    }
    terms
}
pub struct PostOrderIter<'term> {
    stack: Vec<&'term Term>,
    stacks: Vec<Vec<&'term Term>>,
}

impl<'term> PostOrderIter<'term> {
    fn new(term: &'term Term) -> PostOrderIter<'term> {
        PostOrderIter {
            stack: vec![term],
            stacks: Vec::new(),
        }
    }
}

// Implementation of the Depth First tree walk algorithm.
impl<'term> Iterator for PostOrderIter<'term> {
    type Item = &'term Term;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            return match self.stack.pop() {
                Some(term) => {
                    if let Term::Compound(.., ref args) = term {
                        let new = args.iter().rev().collect();
                        self.stack.push(term);
                        let stack = mem::replace(&mut self.stack, new);
                        self.stacks.push(stack);
                        continue;
                    } else {
                        Some(term)
                    }
                }
                None => match self.stacks.pop() {
                    Some(stack) => {
                        self.stack = stack;
                        self.stack.pop()
                    }
                    None => None,
                },
            };
        }
    }
}

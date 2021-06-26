use crate::ast::{Atom, Constant, Var};

use std::mem;

#[derive(Debug, PartialEq, Clone)]
pub enum Term {
    AnonVar,
    Atomic(Constant),
    Compound(Atom, Vec<Term>),
    // Compound(Sym, Box<[Term]>),
    Cons(Box<Term>, Box<Term>),
    Var(Var),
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

    pub fn post_order_iter<'a>(&'a self) -> PostOrderIter<'a> {
        PostOrderIter::new(self)
    }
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
                    } else if let Term::Cons(ref left, ref right) = term {
                        let new = vec![&**right, &**left];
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

use crate::ast::Constant;
use crate::interner::Sym;

use std::mem;

#[derive(Debug, PartialEq, Clone)]
pub enum Term<'sym> {
    AnonVar,
    Atomic(Constant<'sym>),
    Compound(Sym<'sym>, Vec<Term<'sym>>),
    // Compound(Sym, Box<[Term]>),
    Cons(Box<Term<'sym>>, Box<Term<'sym>>),
    Var(Sym<'sym>),
}

impl<'sym> Term<'sym> {
    pub fn try_into_constant(self) -> Result<Constant<'sym>, Term<'sym>> {
        match self {
            Term::Atomic(c) => Ok(c),
            term => Err(term),
        }
    }

    pub fn args(&self) -> Option<&[Term<'sym>]> {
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

    pub fn name(&self) -> Option<Sym<'sym>> {
        match *self {
            Term::Atomic(Constant::Atom(ref atom))
            | Term::Compound(ref atom, ..) => Some(atom.clone()),
            _ => None,
        }
    }

    pub fn arity(&self) -> usize {
        match *self {
            Term::Compound(_, ref child_terms, ..) => child_terms.len(),
            _ => 0,
        }
    }

    pub fn unfold_by_str(self, s: &str) -> Vec<Term<'sym>> {
        let mut terms = vec![];
        let mut term = self;
        loop {
            if let Term::Compound(sym, ref mut subterms) = term {
                if sym == s && subterms.len() == 2 {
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

    pub fn post_order_iter(&self) -> PostOrderIter<'_, 'sym> {
        PostOrderIter::new(self)
    }
}

pub struct PostOrderIter<'term, 'sym: 'term> {
    stack: Vec<&'term Term<'sym>>,
    stacks: Vec<Vec<&'term Term<'sym>>>,
}

impl<'term, 'sym: 'term> PostOrderIter<'term, 'sym> {
    fn new(term: &'term Term<'sym>) -> PostOrderIter<'term, 'sym> {
        PostOrderIter {
            stack: vec![term],
            stacks: Vec::new(),
        }
    }
}

// Implementation of the Depth First tree walk algorithm.
impl<'term, 'sym: 'term> Iterator for PostOrderIter<'term, 'sym> {
    type Item = &'term Term<'sym>;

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

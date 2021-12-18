use prolog_number::Number;

use std::mem;
use std::rc::Rc;

pub type Var = Rc<str>;
pub type Num = Rc<Number>;
pub type Atom = Rc<str>;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Constant {
    Number(Num),
    Atom(Atom),
}

impl From<Num> for Constant {
    fn from(num: Num) -> Constant {
        Constant::Number(num)
    }
}

impl From<Atom> for Constant {
    fn from(atom: Atom) -> Constant {
        Constant::Atom(atom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Term {
    Variable(Var),
    Atomic(Constant),
    Compound(Atom, Vec<Term>),
}

impl Term {
    pub fn name(&self) -> Option<&Atom> {
        match self {
            Term::Atomic(Constant::Atom(atom)) | Term::Compound(atom, _) => {
                Some(atom)
            }
            _ => None,
        }
    }

    pub fn arity(&self) -> usize {
        // Arity of a variable?
        match self {
            Term::Variable(_) | Term::Atomic(_) => 0,
            Term::Compound(_, args) => args.len(),
        }
    }

    pub fn unfold_by_pi(self, pi: (&str, usize)) -> Vec<Term> {
        let mut input = vec![self];
        let mut terms = Vec::new();
        while let Some(term) = input.pop() {
            match term {
                Term::Compound(atom, mut subterms)
                    if &*atom == pi.0 && subterms.len() == pi.1 =>
                {
                    subterms.reverse();
                    subterms.extend(input);
                    input = subterms;
                }
                term => terms.push(term),
            }
        }
        terms
    }

    pub fn unfold_by_pi_ref(&self, pi: (&str, usize)) -> Vec<&Term> {
        let mut input = vec![self];
        let mut terms = Vec::new();
        while let Some(term) = input.pop() {
            match term {
                Term::Compound(atom, subterms)
                    if &**atom == pi.0 && subterms.len() == pi.1 =>
                {
                    input = subterms.iter().rev().chain(input).collect()
                }
                term => terms.push(term),
            }
        }
        terms
    }

    pub fn pre_order_walk<F>(self, f: &mut F) -> Term
    where
        F: FnMut(Term) -> Term,
    {
        let mut stack = Vec::new();
        let mut input = vec![self];
        let mut output = Vec::new();
        loop {
            match stack.last() {
                Some(&(_, arity, i)) => {
                    let len = output[i..].len();
                    if len == arity {
                        let (atom, _, _) = stack.pop().unwrap();
                        let args = output.split_off(i);
                        let term = Term::Compound(atom, args);
                        output.push(term);
                        continue;
                    } else if len > arity {
                        unreachable!()
                    }
                }
                None => (),
            }
            let term = match input.pop() {
                Some(term) => term,
                None => break,
            };
            match term {
                term @ Term::Variable(_) => output.push(f(term)),
                term @ Term::Atomic(_) => output.push(f(term)),
                Term::Compound(atom, args) => {
                    stack.push((atom, args.len(), output.len()));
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

/*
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
// */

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

// Implementation of the post order tree walk algorithm.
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

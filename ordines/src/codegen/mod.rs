use prolog_parser::{Constant, Sym, Term};

mod fact_instruction;
mod query_instruction;

use crate::clause;
use crate::instructions::{FactInstruction, Instr, QueryInstruction};
use crate::machine::Code;

use std::collections::{HashMap, HashSet};
use std::mem;
use std::vec;

#[derive(Debug, Clone)]
pub enum TermRef<'term, 'sym: 'term> {
    // Is argument and which, register number.
    AnonVar(Option<usize>, usize),
    Compound(Option<usize>, usize, Sym<'sym>, Vec<TermRef<'term, 'sym>>),
    Cons(
        Option<usize>,
        usize,
        Box<TermRef<'term, 'sym>>,
        Box<TermRef<'term, 'sym>>,
    ),
    Atomic(Option<usize>, usize, &'term Constant<'sym>),
    Var(Option<usize>, usize, Sym<'sym>),
}

impl<'term, 'sym: 'term> TermRef<'term, 'sym> {
    pub(crate) fn symbol(&self) -> Option<Sym<'sym>> {
        match *self {
            TermRef::Compound(_, _, sym, ..) => Some(sym),
            TermRef::Atomic(_, _, Constant::Atom(sym)) => Some(*sym),
            TermRef::Var(_, _, sym, ..) => Some(sym),
            _ => None,
        }
    }

    pub(crate) fn set_register(&mut self, idx: usize) {
        match *self {
            TermRef::AnonVar(_, ref mut i) => *i = idx,
            TermRef::Compound(_, ref mut i, ..) => *i = idx,
            TermRef::Cons(_, ref mut i, ..) => *i = idx,
            TermRef::Atomic(_, ref mut i, ..) => *i = idx,
            TermRef::Var(_, ref mut i, ..) => *i = idx,
        }
    }

    pub(crate) fn set_argument(&mut self, idx: usize) {
        match *self {
            TermRef::AnonVar(ref mut arg, ..) => *arg = Some(idx),
            TermRef::Compound(ref mut arg, ..) => *arg = Some(idx),
            TermRef::Cons(ref mut arg, ..) => *arg = Some(idx),
            TermRef::Atomic(ref mut arg, ..) => *arg = Some(idx),
            TermRef::Var(ref mut arg, ..) => *arg = Some(idx),
        }
    }

    pub(crate) fn is_atom(&self) -> bool {
        match *self {
            TermRef::Atomic(.., Constant::Atom(_)) => true,
            _ => false,
        }
    }

    pub(crate) fn is_variable(&self) -> bool {
        match self {
            TermRef::AnonVar(..) | TermRef::Var(..) => true,
            _ => false,
        }
    }

    // Breadth-first tree walk algorithm.
    pub(crate) fn allocate_registers(&mut self) {
        /*
         * This function updates the argument index and the indices for register
         * of the terms to obtain.
         * Example with `p(Z, h(Z, W), f(W)`:
         * A1 = X4
         * A2 = h(X4, X5)
         * A3 = f(X5)
         * X4 = Z
         * X5 = W
         * No "optimization" like A1 = Z.
         */
        let mut idx = 0; // 1?
        let mut stack = match self {
            TermRef::Compound(.., ref mut args) => {
                args.iter_mut()
                    .enumerate()
                    .map(|(i, arg)| {
                        let i = i + idx; // Temporary shift.
                        arg.set_argument(i); // Set argument only here.
                        if !arg.is_variable() {
                            arg.set_register(i);
                        } else if let TermRef::AnonVar(..) = arg {
                            arg.set_register(i);
                        }
                        arg
                    })
                    .rev()
                    .collect()
            }
            _ => Vec::new(),
        };

        idx += stack.len();
        let mut vbindings = HashMap::new();
        // FIXME: Simplify the code, the extra loop shouldn't be necessary.
        while !stack.is_empty() {
            let mut next = Vec::new();
            while let Some(term_ref) = stack.pop() {
                if let TermRef::Compound(.., ref mut args) = term_ref {
                    let mut new: Vec<_> = args
                        .iter_mut()
                        .map(|arg| {
                            if !arg.is_variable() {
                                arg.set_register(idx);
                                idx += 1;
                            } else {
                                if let TermRef::Var(_, ref mut i, sym) = arg {
                                    let v_idx =
                                        *vbindings.entry(*sym).or_insert(idx);
                                    *i = v_idx;
                                    if v_idx == idx {
                                        idx += 1;
                                    }
                                } else {
                                    // Anonymous variables are always unique.
                                    arg.set_register(idx);
                                    idx += 1;
                                }
                            }
                            arg
                        })
                        // .rev() // Cannot use it now.
                        .collect();
                    new.reverse();
                    mem::swap(&mut new, &mut next);
                    next.append(&mut new);
                } else if let TermRef::Var(_, ref mut i, sym) = term_ref {
                    let v_idx = *vbindings.entry(*sym).or_insert(idx);
                    *i = v_idx;
                    if v_idx == idx {
                        idx += 1;
                    }
                }
                /* It should have been set.
                else if let TermRef::AnonVar(_, ref mut i) = term_ref {
                    // Anonymous variables are always unique.
                    *i = v_idx;
                }
                // */
            }
            stack = next;
        }
    }
}

impl<'term, 'sym: 'term> From<&'term Term<'sym>> for TermRef<'term, 'sym> {
    fn from(term: &'term Term<'sym>) -> TermRef<'term, 'sym> {
        match term {
            Term::AnonVar => TermRef::AnonVar(None, 0),
            Term::Compound(sym, args) => {
                let args = args.iter().map(TermRef::from).collect();
                TermRef::Compound(None, 0, *sym, args)
            }
            Term::Cons(left, right) => {
                let left = TermRef::from(&**left);
                let right = TermRef::from(&**right);
                TermRef::Cons(None, 0, Box::new(left), Box::new(right))
            }
            Term::Atomic(constant) => TermRef::Atomic(None, 0, constant),
            Term::Var(sym) => TermRef::Var(None, 0, *sym),
        }
    }
}

/*
pub(crate) struct BreadthFirstWalker<'a> {
    stack: Vec<&'a Term>,
}

impl<'a> BreadthFirstWalker<'a> {
    pub fn new(term: &'a Term) -> BreadthFirstWalker<'a> {
        BreadthFirstWalker { stack: vec![term] }
    }
}

impl<'a> Iterator for BreadthFirstWalker<'a> {
    type Item = &'a Term;

    fn next(&mut self) -> Option<Self::Item> {
        match self.stack.pop() {
            Some(term) => {
                if let Term::Compound(.., args) = term {
                    let mut stack: Vec<_> = args.iter().rev().collect();
                    mem::swap(&mut self.stack, &mut stack);
                    // stack.extend(self.stack.into_iter());
                    // self.stack = stack;
                    self.stack.extend(stack.into_iter());
                }
                Some(term)
            }
            None => None,
        }
    }
}
// */

#[allow(dead_code)]
fn pre_order_tree_walk<'a, 'term: 'a, 'sym: 'term, F>(
    f: &mut F,
    term: &'a TermRef<'term, 'sym>,
) where
    F: FnMut(&'a TermRef<'term, 'sym>),
{
    f(term);
    match term {
        TermRef::AnonVar(..) => (),
        TermRef::Compound(.., args) => {
            args.iter().for_each(|l| pre_order_tree_walk(f, l))
        }
        TermRef::Cons(..) => (),
        TermRef::Atomic(..) => (),
        TermRef::Var(..) => (),
    }
}

#[allow(dead_code)]
fn post_order_tree_walk<'a, 'term: 'a, 'sym: 'term, F>(
    f: &mut F,
    term: &'a TermRef<'term, 'sym>,
) where
    F: FnMut(&'a TermRef<'term, 'sym>),
{
    match term {
        TermRef::AnonVar(..) => (),
        TermRef::Compound(.., ref args) => {
            args.iter().for_each(|l| post_order_tree_walk(f, l))
        }
        TermRef::Cons(..) => (),
        TermRef::Atomic(..) => (),
        TermRef::Var(..) => (),
    }
    f(term);
}

pub trait TermCompilation<'term, 'sym: 'term> {
    type Iterator: Iterator<Item = TermRef<'term, 'sym>>;

    // TODO: Use Rust IntoIterator (or Iterator) trait.
    fn into_iter(_: TermRef<'term, 'sym>) -> Self::Iterator;

    fn structure(pi: (Sym<'sym>, usize), i: usize) -> Instr<'sym>;
    fn value(i: usize) -> Instr<'sym>;
    fn variable(i: usize) -> Instr<'sym>;

    fn arg_value(n: usize, i: usize) -> Instr<'sym>;
    fn arg_variable(n: usize, i: usize) -> Instr<'sym>;

    fn control(term: &'term Term<'sym>) -> Option<Instr<'sym>>;

    // fn to_constant(_: Level, _: Constant, _: RegType) -> Self;
    // fn to_list(_: Level, _: RegType) -> Self;
    // fn to_structure(_: ClauseType, _: usize, _: RegType) -> Self;

    // fn to_void(_: usize) -> Self;
    // fn is_void_instr(&self) -> bool;

    // fn to_pstr(lvl: Level, string: String, r: RegType, has_tail: bool) -> Self;

    // fn incr_void_instr(&mut self);

    // fn constant_subterm(_: Constant) -> Self;

    // fn argument_to_variable(_: RegType, _: usize) -> Self;
    // fn argument_to_value(_: RegType, _: usize) -> Self;

    // fn move_to_register(_: RegType, _: usize) -> Self;

    // fn subterm_to_variable(_: RegType) -> Self;
    // fn subterm_to_value(_: RegType) -> Self;

    // fn clause_arg_to_instr(_: RegType) -> Self;
}

fn argument_to_instr<'term, 'sym: 'term, T>(
    term: TermRef<'term, 'sym>,
    bindings: &mut HashSet<usize>,
) -> Instr<'sym>
where
    T: TermCompilation<'term, 'sym>,
{
    match term {
        TermRef::Atomic(_, i, Constant::Atom(_)) => {
            if bindings.contains(&i) {
                T::value(i)
            } else {
                bindings.insert(i);
                T::variable(i)
            }
        }
        TermRef::Var(_, i, ..) | TermRef::AnonVar(_, i) => {
            if bindings.contains(&i) {
                T::value(i)
            } else {
                bindings.insert(i);
                T::variable(i)
            }
        }
        TermRef::Compound(_, i, ..) => {
            if bindings.contains(&i) {
                T::value(i)
            } else {
                bindings.insert(i);
                T::variable(i)
            }
        }
        term => panic!("Unexpected term: {:?}", term),
    }
}

pub fn compile_term<'term, 'sym: 'term, T>(
    term: &'term Term<'sym>,
) -> Code<'sym>
where
    T: TermCompilation<'term, 'sym>,
{
    let mut term_ref = TermRef::from(term);
    term_ref.allocate_registers();
    let mut code = Code::new();
    let mut bindings = HashSet::new();

    let iter = T::into_iter(term_ref);
    for term_ref in iter {
        // eprintln!("term_ref: {:?}", term_ref);
        match term_ref {
            TermRef::Atomic(_, i, Constant::Atom(atom)) => {
                bindings.insert(i);
                code.push(T::structure((*atom, 0), i));
            }
            TermRef::Compound(_, i, atom, ref args) => {
                bindings.insert(i);
                code.push(T::structure((atom, args.len()), i));

                for arg in args {
                    code.push(argument_to_instr::<T>(
                        arg.clone(),
                        &mut bindings,
                    ));
                }
            }
            TermRef::Var(Some(i), n, _) => {
                if bindings.contains(&n) {
                    code.push(T::arg_value(n, i));
                } else {
                    bindings.insert(n);
                    code.push(T::arg_variable(n, i));
                }
            }
            term_ref if false => eprintln!("missing: {:?}", term_ref),
            _ => (), // Everything here have been dealt with.
        }
    }
    match T::control(term) {
        Some(instr) => code.push(instr),
        None => eprintln!("Unexpected term: {:?}", term), // Panic?
    }
    code
}

use prolog_parser::{Constant, Sym, Term};

mod fact_instruction;
mod query_instruction;

use crate::clause;
use crate::instructions::{FactInstruction, Instr, QueryInstruction};

use std::collections::{HashMap, HashSet};
use std::mem;
use std::vec;

#[derive(Debug, Clone)]
pub enum TermRef<'a> {
    AnonVar(usize),
    Clause(usize, Sym, Vec<TermRef<'a>>),
    Cons(usize, Box<TermRef<'a>>, Box<TermRef<'a>>),
    Constant(usize, &'a Constant),
    Var(usize, Sym),
}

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
                if let Term::Clause(.., leaves) = term {
                    let mut stack: Vec<_> = leaves.iter().rev().collect();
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

#[allow(dead_code)]
fn depth_first_walk0<'a, F>(f: &mut F, term: TermRef<'a>)
where
    F: FnMut(TermRef<'a>),
{
    f(term.clone());
    match term {
        TermRef::AnonVar(..) => (),
        TermRef::Clause(.., leaves) => {
            leaves.iter().for_each(|l| depth_first_walk0(f, l.clone()))
        }
        TermRef::Cons(..) => (),
        TermRef::Constant(..) => (),
        TermRef::Var(..) => (),
    }
}

#[allow(dead_code)]
fn depth_first_walk1<'a, F>(f: &mut F, term: TermRef<'a>)
where
    F: FnMut(TermRef<'a>),
{
    match term {
        TermRef::AnonVar(..) => (),
        TermRef::Clause(.., ref leaves) => {
            leaves.iter().cloned().for_each(|l| depth_first_walk1(f, l))
        }
        TermRef::Cons(..) => (),
        TermRef::Constant(..) => (),
        TermRef::Var(..) => (),
    }
    f(term);
}

fn into_term_ref(term: &Term) -> TermRef<'_> {
    match term {
        Term::AnonVar => TermRef::AnonVar(0),
        Term::Clause(sym, args) => {
            let args = args.iter().map(into_term_ref).collect();
            TermRef::Clause(0, *sym, args)
        }
        Term::Cons(left, right) => {
            let left = into_term_ref(left);
            let right = into_term_ref(right);
            TermRef::Cons(0, Box::new(left), Box::new(right))
        }
        Term::Constant(constant) => TermRef::Constant(0, constant),
        Term::Var(sym) => TermRef::Var(0, *sym),
    }
}

// Breadth-first tree walk algorithm.
fn update_term_ref_index<'a, 'b: 'a>(term_ref: &'a mut TermRef<'b>) {
    let mut idx = 0; // 1?
    let mut vbindings = HashMap::new();
    let mut stack = vec![term_ref];
    while let Some(term_ref) = stack.pop() {
        match term_ref {
            TermRef::AnonVar(ref mut i) => *i = idx,
            TermRef::Clause(ref mut i, _, ref mut leaves) => {
                *i = idx;
                let mut new: Vec<_> = leaves.iter_mut().rev().collect();
                mem::swap(&mut new, &mut stack);
                stack.append(&mut new);
            }
            TermRef::Cons(ref mut i, ref mut left, ref mut right) => {
                *i = idx;
                let mut new = vec![&mut **right, &mut **left];
                mem::swap(&mut new, &mut stack);
                stack.append(&mut new);
            }
            TermRef::Constant(ref mut i, ..) => *i = idx,
            TermRef::Var(ref mut i, sym) => {
                let v_idx = *vbindings.entry(*sym).or_insert(idx);
                *i = v_idx;
                if v_idx != idx {
                    continue;
                }
            }
        }
        idx += 1;
    }
}

pub type Code = Vec<Instr>;

pub trait CompilationTarget<'a> {
    type Iterator: Iterator<Item = TermRef<'a>>;

    fn make_iter(_: TermRef<'a>) -> Self::Iterator;

    fn structure(cell_num: usize, pi: (Sym, usize)) -> Self;
    fn value(cell_num: usize) -> Self;
    fn variable(cell_num: usize) -> Self;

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

fn subterm_to_instr<'a, T>(
    subterm: TermRef<'a>,
    bindings: &mut HashSet<usize>,
) -> T
where
    T: CompilationTarget<'a>,
{
    match subterm {
        TermRef::Constant(cell_num, Constant::Atom(_)) => {
            if bindings.contains(&cell_num) {
                T::value(cell_num)
            } else {
                bindings.insert(cell_num);
                T::variable(cell_num)
            }
        }
        TermRef::Var(cell_num, ..) => {
            if bindings.contains(&cell_num) {
                T::value(cell_num)
            } else {
                bindings.insert(cell_num);
                T::variable(cell_num)
            }
        }
        TermRef::Clause(cell_num, ..) => {
            if bindings.contains(&cell_num) {
                T::value(cell_num)
            } else {
                bindings.insert(cell_num);
                T::variable(cell_num)
            }
        }
        term => panic!("Unexpected term: {:?}", term),
    }
}

pub fn compile_target<'a, T>(term: &'a Term) -> Vec<T>
where
    T: CompilationTarget<'a>,
{
    let mut term_ref0 = into_term_ref(term);
    update_term_ref_index(&mut term_ref0);
    let mut target = Vec::<T>::new();
    let mut bindings = HashSet::new();

    for term_ref in T::make_iter(term_ref0) {
        // eprintln!("term_ref: {:?}", term_ref);
        match term_ref {
            TermRef::Constant(cell_num, Constant::Atom(atom)) => {
                bindings.insert(cell_num);
                target.push(T::structure(cell_num, (*atom, 0)));
            }
            TermRef::Clause(cell_num, atom, ref terms) => {
                bindings.insert(cell_num);
                target.push(T::structure(cell_num, (atom, terms.len())));

                for subterm in terms {
                    target
                        .push(subterm_to_instr(subterm.clone(), &mut bindings));
                }
            }
            _ => (), // Everything here have been dealt with.
        }
    }

    target
}

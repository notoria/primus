// TODO: Rewrite this module.
#![allow(unused_imports)]
use prolog_parser::{Constant, Sym, Term};

mod fact_instruction;
mod query_instruction;

use crate::clause;
use crate::clause::Clause;
use crate::instructions::{
    ChoiceInstruction, ControlInstruction, CutInstruction, FactInstruction,
    Instr, QueryInstruction, Reg,
};
use crate::machine::Code;

use std::cmp;
use std::collections::{HashMap, HashSet};
use std::mem;
use std::vec;

#[derive(Debug, Clone)]
pub enum TermRef<'term, 'sym: 'term> {
    // Is argument and which, register number and type.
    AnonVar(Option<usize>, Reg),
    Atomic(Option<usize>, Reg, &'term Constant<'sym>),
    Compound(Option<usize>, Reg, Sym<'sym>, Vec<TermRef<'term, 'sym>>),
    Cons(
        Option<usize>,
        Reg,
        Box<TermRef<'term, 'sym>>,
        Box<TermRef<'term, 'sym>>,
    ),
    Var(Option<usize>, Reg, Sym<'sym>),
}

impl<'term, 'sym: 'term> TermRef<'term, 'sym> {
    #[allow(dead_code)]
    pub(crate) fn symbol(&self) -> Option<Sym<'sym>> {
        match *self {
            TermRef::Compound(_, _, sym, ..) => Some(sym),
            TermRef::Atomic(_, _, Constant::Atom(sym)) => Some(*sym),
            TermRef::Var(_, _, sym) => Some(sym),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub(crate) fn register(&self) -> Reg {
        match *self {
            TermRef::AnonVar(_, reg) => reg,
            TermRef::Compound(_, reg, ..) => reg,
            TermRef::Cons(_, reg, ..) => reg,
            TermRef::Atomic(_, reg, ..) => reg,
            TermRef::Var(_, reg, ..) => reg,
        }
    }

    pub(crate) fn set_register(&mut self, idx: usize) -> bool {
        match *self {
            TermRef::AnonVar(_, Reg::X(ref mut i)) => *i = idx,
            TermRef::Compound(_, Reg::X(ref mut i), ..) => *i = idx,
            TermRef::Cons(_, Reg::X(ref mut i), ..) => *i = idx,
            TermRef::Atomic(_, Reg::X(ref mut i), ..) => *i = idx,
            TermRef::Var(_, Reg::X(ref mut i), ..) => *i = idx,
            _ => return false,
        }
        true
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

    #[allow(dead_code)]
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
    pub(crate) fn allocate_registers(
        &mut self,
        shift: usize,
        bindings: &mut Vec<(Reg, Option<Sym<'sym>>, bool, bool)>,
    ) -> usize {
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
                        }
                        arg
                    })
                    .rev()
                    .collect()
            }
            _ => Vec::new(),
        };

        idx += cmp::max(shift, stack.len());
        let noa = stack.len();
        // let mut vbindings = HashMap::new();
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
                                idx += 1; // FIXME: Not for all.
                            } else {
                                if let TermRef::Var(_, ref mut reg, sym) = arg {
                                    match bindings
                                        .iter()
                                        .filter(|&binding| binding.1.is_some())
                                        .find(|&binding| {
                                            binding.1.unwrap() == *sym
                                        }) {
                                        Some(binding) => *reg = binding.0,
                                        None => {
                                            *reg = Reg::X(idx);
                                            idx += 1;
                                            bindings.push((
                                                *reg,
                                                Some(sym),
                                                false,
                                                false,
                                            ));
                                        }
                                    }
                                } else if let TermRef::AnonVar(..) = arg {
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
                } else if let TermRef::Cons(.., ref mut left, ref mut right) =
                    term_ref
                {
                    let mut new = vec![&mut **left, &mut **right];
                    new.iter_mut().for_each(|arg| {
                        if !arg.is_variable() {
                            arg.set_register(idx);
                            idx += 1;
                        } else {
                            if let TermRef::Var(_, ref mut reg, sym) = arg {
                                match bindings
                                    .iter()
                                    .filter(|&binding| binding.1.is_some())
                                    .find(|&binding| binding.1.unwrap() == *sym)
                                {
                                    Some(binding) => *reg = binding.0,
                                    None => {
                                        *reg = Reg::X(idx);
                                        idx += 1;
                                        bindings.push((
                                            *reg,
                                            Some(sym),
                                            false,
                                            false,
                                        ));
                                    }
                                }
                            } else if let TermRef::AnonVar(..) = arg {
                                // Anonymous variables are always unique.
                                arg.set_register(idx);
                                idx += 1;
                            }
                        }
                    });
                    new.reverse();
                    mem::swap(&mut new, &mut next);
                    next.append(&mut new);
                } else if let TermRef::Var(_, ref mut reg, sym) = term_ref {
                    // Likely redundant.
                    match bindings
                        .iter()
                        .filter(|&binding| binding.1.is_some())
                        .find(|&binding| binding.1.unwrap() == *sym)
                    {
                        Some(binding) => *reg = binding.0,
                        None => {
                            *reg = Reg::X(idx);
                            idx += 1;
                            bindings.push((*reg, Some(sym), false, false));
                        }
                    }
                } else if let TermRef::AnonVar(.., Reg::X(ref mut i)) = term_ref
                {
                    // Anonymous variables are always unique.
                    if *i < noa {
                        *i = idx;
                        idx += 1;
                    }
                }
            }
            stack = next;
        }
        idx
    }
}

impl<'term, 'sym: 'term> From<&'term Term<'sym>> for TermRef<'term, 'sym> {
    fn from(term: &'term Term<'sym>) -> TermRef<'term, 'sym> {
        match term {
            Term::AnonVar => TermRef::AnonVar(None, Reg::X(0)),
            Term::Compound(sym, args) => {
                let args = args.iter().map(TermRef::from).collect();
                TermRef::Compound(None, Reg::X(0), *sym, args)
            }
            Term::Cons(left, right) => {
                let left = TermRef::from(&**left);
                let right = TermRef::from(&**right);
                TermRef::Cons(None, Reg::X(0), Box::new(left), Box::new(right))
            }
            Term::Atomic(constant) => {
                TermRef::Atomic(None, Reg::X(0), constant)
            }
            Term::Var(sym) => TermRef::Var(None, Reg::X(0), *sym),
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
fn term_pre_order_tree_walk<'a, 'sym: 'a, F>(f: &mut F, term: &'a Term<'sym>)
where
    F: FnMut(&'a Term<'sym>),
{
    f(term);
    match term {
        Term::AnonVar => (),
        Term::Compound(.., args) => {
            args.iter().for_each(|l| term_pre_order_tree_walk(f, l))
        }
        Term::Cons(.., left, right) => {
            term_pre_order_tree_walk(f, left);
            term_pre_order_tree_walk(f, right);
        }
        Term::Atomic(..) => (),
        Term::Var(..) => (),
    }
}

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

/*
#[allow(dead_code)]
fn post_order_tree_walk_mut<'a, 'term: 'a, 'sym: 'term, F>(
    f: &mut F,
    term: &'a mut TermRef<'term, 'sym>,
) where
    F: FnMut(&'a mut TermRef<'term, 'sym>),
{
    match term {
        TermRef::AnonVar(..) => (),
        TermRef::Compound(.., ref mut args) => {
            args.iter_mut().for_each(|l| post_order_tree_walk_mut(f, l))
        }
        TermRef::Cons(..) => (),
        TermRef::Atomic(..) => (),
        TermRef::Var(..) => (),
    }
    // If this is possible then it's possible to modify `term` and its
    // arguments.
    f(term);
}
// */

pub trait TermCompilation<'term, 'sym: 'term> {
    type Iterator: Iterator<Item = TermRef<'term, 'sym>>;

    // TODO: Use Rust IntoIterator (or Iterator) trait.
    fn into_iter(_: TermRef<'term, 'sym>) -> Self::Iterator;

    fn structure(pi: (Sym<'sym>, usize), i: Reg) -> Instr<'sym>;
    fn variable(i: Reg) -> Instr<'sym>;
    fn value(i: Reg) -> Instr<'sym>;
    fn unsafe_value(i: Reg) -> Instr<'sym>;
    fn constant(c: Constant<'sym>) -> Instr<'sym>;
    fn void(n: usize) -> Instr<'sym>;
    fn list(i: usize) -> Instr<'sym>;

    fn arg_variable(n: Reg, i: usize) -> Instr<'sym>;
    fn arg_value(n: Reg, i: usize) -> Instr<'sym>;
    fn arg_unsafe_value(_n: Reg, _i: usize) -> Instr<'sym> {
        panic!("Unexpected unsafe value")
    }
    fn arg_constant(c: Constant<'sym>, i: usize) -> Instr<'sym>;

    fn is_fact() -> bool {
        !Self::is_query()
    }

    fn is_query() -> bool {
        !Self::is_fact()
    }

    fn control(term: &'term Term<'sym>) -> Option<Instr<'sym>>;
}

fn argument_to_instr<'term, 'sym: 'term, T>(
    term: &TermRef<'term, 'sym>,
    singletons: &[Sym<'sym>],
    bindings: &mut [(Reg, Option<Sym<'sym>>, bool, bool)],
) -> Instr<'sym>
where
    T: TermCompilation<'term, 'sym>,
{
    match *term {
        TermRef::Atomic(_, _i, c) => T::constant(c.clone()),
        /*
        TermRef::Atomic(_, i, Constant::Atom(_)) => {
            if bindings.contains(&i) {
                T::value(i)
            } else {
                bindings.insert(i);
                T::variable(i)
            }
        }
        // */
        TermRef::Var(_, i, .., sym) => {
            if singletons.contains(&sym) {
                T::void(1)
            } else {
                let binding = bindings
                    .iter_mut()
                    .filter(|binding| binding.1.is_some())
                    .find(|binding| binding.1.unwrap() == sym)
                    .unwrap();
                if binding.2 {
                    if binding.3 {
                        T::value(i)
                    } else {
                        binding.3 = true; // Heap.
                        T::unsafe_value(i)
                    }
                } else {
                    binding.2 = true;
                    binding.3 = true;
                    T::variable(i)
                }
            }
        }
        TermRef::AnonVar(_, _) => T::void(1),
        TermRef::Compound(_, r, ..) => {
            let binding =
                bindings.iter_mut().find(|binding| binding.0 == r).unwrap();
            if binding.2 {
                T::value(r)
            } else {
                binding.2 = true;
                T::variable(r)
            }
        }
        TermRef::Cons(_, r, _, _) => {
            let binding =
                bindings.iter_mut().find(|binding| binding.0 == r).unwrap();
            if binding.2 {
                T::value(r)
            } else {
                binding.2 = true; // Seen.
                binding.3 = true; // Heap.
                T::variable(r)
            }
        }
    }
}

pub fn compile_term<'term, 'sym: 'term, T>(
    code: &mut Code<'sym>,
    shift: usize,
    singletons: &[Sym<'sym>],
    bindings: &mut Vec<(Reg, Option<Sym<'sym>>, bool, bool)>,
    is_last: bool,
    term: &'term Term<'sym>,
) -> usize
where
    T: TermCompilation<'term, 'sym>,
{
    let mut term_ref = TermRef::from(term);
    let next_available_reg = term_ref.allocate_registers(shift, bindings);

    // eprintln!("--> term_ref: {:?}", term_ref);
    let iter = T::into_iter(term_ref.clone());
    for term_ref in iter {
        // eprintln!("term_ref: {:?}", term_ref);
        match term_ref {
            TermRef::Atomic(Some(i), _, c) => {
                // bindings.insert(Reg::X(i));
                code.push(T::arg_constant(c.clone(), i));
            }
            // TermRef::Atomic(_, i, Constant::Atom(atom)) => {
            //     bindings.insert(i);
            //     code.push(T::structure((*atom, 0), i));
            // }
            TermRef::Compound(_, r, atom, ref args) => {
                match bindings.iter_mut().find(|binding| binding.0 == r) {
                    Some(ref mut binding) => {
                        binding.2 = true; // Seen
                                          // TODO: Fact instruction too?
                        binding.3 = true; // Is on heap.
                    }
                    None => bindings.push((r, None, true, true)),
                }
                // bindings.insert(r);
                code.push(T::structure((atom, args.len()), r));

                for arg in args {
                    if T::is_fact() {
                        if let TermRef::Compound(_, r0, _, _) = arg {
                            match bindings
                                .iter_mut()
                                .find(|binding| binding.0 == *r0)
                            {
                                Some(_) => (),
                                None => {
                                    bindings.push((*r0, None, false, false))
                                }
                            }
                        }
                        if let TermRef::Cons(_, r0, _, _) = arg {
                            match bindings
                                .iter_mut()
                                .find(|binding| binding.0 == *r0)
                            {
                                Some(_) => (),
                                None => {
                                    bindings.push((*r0, None, false, false))
                                }
                            }
                        }
                    }
                    let instr =
                        argument_to_instr::<T>(arg, singletons, bindings);
                    let is_void = match instr {
                        Instr::Fact(FactInstruction::UnifyVoid(_))
                        | Instr::Query(QueryInstruction::SetVoid(_)) => true,
                        _ => false,
                    };
                    if is_void && !code.is_empty() {
                        match code.last_mut().unwrap() {
                            Instr::Fact(FactInstruction::UnifyVoid(
                                ref mut n,
                            ))
                            | Instr::Query(QueryInstruction::SetVoid(
                                ref mut n,
                            )) => {
                                *n += 1;
                            }
                            _ => code.push(instr),
                        }
                    } else {
                        code.push(instr);
                    }
                }
            }
            // TermRef::Cons(Some(i), n, left, right) => {
            //     code.push(T::list(i));
            //     for arg in [left, right].iter() {
            //         code.push(argument_to_instr::<T>(
            //             arg, singletons, bindings,
            //         ));
            //     }
            //     code.push(T::arg_value(n, i));
            // }
            TermRef::Cons(_, Reg::X(i), left, right) => {
                let r = Reg::X(i);
                match bindings.iter_mut().find(|binding| binding.0 == r) {
                    Some(ref mut binding) => {
                        binding.2 = true; // Seen
                                          // TODO: Fact instruction too?
                        binding.3 = true; // Is on heap.
                    }
                    None => bindings.push((r, None, true, true)),
                }
                // bindings.insert(Reg::X(i));
                code.push(T::list(i));
                for arg in [&*left, &*right].iter() {
                    if T::is_fact() {
                        if let TermRef::Compound(_, r0, _, _) = arg {
                            match bindings
                                .iter_mut()
                                .find(|binding| binding.0 == *r0)
                            {
                                Some(_) => (),
                                None => {
                                    bindings.push((*r0, None, false, false))
                                }
                            }
                        }
                        if let TermRef::Cons(_, r0, _, _) = arg {
                            match bindings
                                .iter_mut()
                                .find(|binding| binding.0 == *r0)
                            {
                                Some(_) => (),
                                None => {
                                    bindings.push((*r0, None, false, false))
                                }
                            }
                        }
                    }
                    code.push(argument_to_instr::<T>(
                        arg, singletons, bindings,
                    ));
                }
            }
            // TODO: Compile singleton variables with `unify_void`/`set_void`.
            TermRef::AnonVar(Some(i), n) => {
                match bindings.iter_mut().find(|binding| binding.0 == n) {
                    Some(ref mut binding) => {
                        binding.2 = true; // Seen
                                          // TODO: Fact instruction too?
                        binding.3 = true; // Is on heap.
                    }
                    None => bindings.push((n, None, true, true)),
                }
                // bindings.insert(n);
                code.push(T::arg_variable(n, i));
                /*
                if let Some(instr) = code.last_mut() {
                    match instr {
                        Instr::Fact(FactInstruction::UnifyVoid(ref mut n))
                        | Instr::Query(QueryInstruction::SetVoid(ref mut n)) => {
                            *n += 1;
                        }
                        _ => code.push(T::void(1)),
                    }
                } else {
                    code.push(T::void(1));
                }
                // */
            }
            TermRef::Var(Some(i), n, ..) => {
                /*
                if singletons.contains(&sym) {
                    if let Some(instr) = code.last_mut() {
                        match instr {
                            Instr::Fact(FactInstruction::UnifyVoid(
                                ref mut n,
                            ))
                            | Instr::Query(QueryInstruction::SetVoid(
                                ref mut n,
                            )) => {
                                *n += 1;
                            }
                            _ => code.push(T::void(1)),
                        }
                    } else {
                        code.push(T::void(1));
                    }
                } else
                // */
                match bindings.iter_mut().find(|binding| binding.0 == n) {
                    // Permanent variable or temporary variable.
                    Some(ref mut binding) => {
                        if binding.2 {
                            if let Reg::X(_) = n {
                                code.push(T::arg_value(n, i));
                            } else if T::is_query() && is_last && !binding.3 {
                                code.push(T::arg_unsafe_value(n, i));
                                binding.3 = true; // Heap.
                                                  // eprintln!("unsafe: {:?} {:?}", n, i);
                                                  // code.push(T::arg_value(n, i));
                            } else {
                                code.push(T::arg_value(n, i));
                            }
                        } else {
                            binding.2 = true; // Seen.
                            code.push(T::arg_variable(n, i));
                            if T::is_fact() {
                                binding.3 = false;
                            } else if T::is_query() {
                                // TODO: Fact instruction too?
                                match n {
                                    // This is safe.
                                    Reg::X(_) => binding.3 = true, // Heap.
                                    _ => (), // TODO: Check this.
                                }
                            }
                        }
                    }
                    // Temporary variable (unvisited).
                    None => bindings.push((n, None, true, true)),
                }
                // if bindings.contains(&n) {
                //     code.push(T::arg_value(n, i));
                // } else {
                //     bindings.insert(n);
                //     code.push(T::arg_variable(n, i));
                // }
            }
            term_ref if false => eprintln!("missing: {:?}", term_ref),
            _ => (), // Everything here have been dealt with.
        }
    }
    match term_ref {
        TermRef::Atomic(.., Constant::Atom(sym))
            if *sym == "!" && T::is_query() =>
        {
            let n = bindings
                .iter()
                .filter(|b| b.1 == Some("!"))
                .map(|b| match b.0 {
                    Reg::Y(n) => n,
                    Reg::X(_) => unreachable!(),
                })
                .next()
                .unwrap();
            match code.last().unwrap() {
                // NeckCut
                Instr::Control(ControlInstruction::Allocate(_)) => (),
                // NeckCut or GetLevel(_)
                Instr::Cut(_) => (),
                _ => code.push(Instr::Cut(CutInstruction::Cut(Reg::Y(n)))),
            }
        }
        _ => (),
    }
    next_available_reg
}

pub fn compile_clause<'clause, 'sym: 'clause>(
    code: &mut Code<'sym>,
    clause: &'clause Clause<'sym>,
) {
    let (head, body) = match clause.clone() {
        Clause::Fact(term) => match term {
            Term::Compound(sym, mut args) if sym == "?-" && args.len() == 1 => {
                let term = args.pop().unwrap();
                (None, Some(term.unfold_by_str(",")))
            }
            _ => (Some(term), None),
        },
        Clause::Rule(head, body) => {
            (Some(head), Some(body.into_iter().collect()))
        }
    };
    let mut ys: Vec<Sym> = Vec::new(); // Permanent variables.
    let mut vs_num: HashMap<Sym, usize> = HashMap::new();
    let singletons; // Singletons variables
    let mut head_vs = Vec::new();
    if let Some(ref head) = head {
        term_pre_order_tree_walk(
            &mut |term: &Term<'sym>| match term {
                Term::Var(sym) => head_vs.push(*sym),
                _ => (),
            },
            head,
        );
    }
    let mut body_vss = Vec::new();
    if let Some(ref body) = body {
        for goal in body.iter() {
            let mut body_vs = Vec::new();
            match goal {
                Term::Atomic(Constant::Atom(sym)) if *sym == "!" => {
                    body_vs.push(*sym)
                }
                _ => {
                    term_pre_order_tree_walk(
                        &mut |term: &Term<'sym>| match term {
                            Term::Var(sym) => body_vs.push(*sym),
                            _ => (),
                        },
                        goal,
                    );
                }
            }
            body_vss.push(body_vs);
        }
    }
    // eprintln!("Head: {:?}", head_vs);
    // eprintln!("Body: {:?}", body_vss);
    let body_len = body_vss.len();
    if body_len > 0 {
        for vs in [&head_vs, &body_vss[0]].iter() {
            vs.iter().for_each(|v| {
                *vs_num.entry(*v).or_insert(0) += 1;
                if !ys.contains(v) {
                    if *v != "!" {
                        body_vss.iter().skip(1).any(|body_vs| {
                            if body_vs.contains(v) {
                                ys.push(v);
                                true
                            } else {
                                false
                            }
                        });
                    } else {
                        ys.push(v);
                    }
                }
            });
        }
        for i in 1..body_len {
            body_vss[i].iter().for_each(|v| {
                *vs_num.entry(*v).or_insert(0) += 1;
                if !ys.contains(v) {
                    if *v != "!" {
                        body_vss.iter().skip(i + 1).any(|body_vs| {
                            if body_vs.contains(v) {
                                ys.push(v);
                                true
                            } else {
                                false
                            }
                        });
                    } else {
                        ys.push(v);
                    }
                }
            });
        }
    } else {
        // Head only case.
        head_vs
            .iter()
            .for_each(|v| *vs_num.entry(*v).or_insert(0) += 1);
    }
    singletons = vs_num
        .iter()
        .filter_map(|(k, v)| if *v == 1 { Some(*k) } else { None })
        .collect::<Vec<_>>();
    // eprintln!("Permanent: {:?}", ys);
    // eprintln!("Singletons: {:?}", singletons);
    // eprintln!("vs_num: {:?}", vs_num);
    // Symbol, Register, Seen, on the Heap.
    let mut bindings: Vec<(Reg, _, bool, bool)> = ys
        .iter()
        .enumerate()
        .map(|(i, &sym)| (Reg::Y(i), Some(sym), false, false))
        .collect();
    // eprintln!("bindings: {:?}", bindings);
    // TODO: Reset temporary variables bindings', "optimize" head and first
    // body's goal.
    // TODO: Information to track: is on heap for unsafe variable.
    if let Some(ref terms) = body {
        let is_neck_cut = match terms.get(0).unwrap() {
            Term::Atomic(Constant::Atom(sym)) if *sym == "!" => true,
            _ => false,
        };
        if is_neck_cut {
            if terms.len() > 2 {
                code.push(Instr::from(ControlInstruction::Allocate(ys.len())));
                if vs_num["!"] > 1 {
                    let n = match bindings.iter().find(|&b| b.1 == Some("!")) {
                        Some(binding) => {
                            if let Reg::Y(n) = binding.0 {
                                n
                            } else {
                                unreachable!()
                            }
                        }
                        None => unreachable!(),
                    };
                    code.push(Instr::from(CutInstruction::GetLevel(Reg::Y(n))));
                }
            }
        } else if terms.len() > 1 {
            code.push(Instr::from(ControlInstruction::Allocate(ys.len())));
            if vs_num.get(&"!").is_some() {
                let n = match bindings.iter().find(|&b| b.1 == Some("!")) {
                    Some(binding) => {
                        if let Reg::Y(n) = binding.0 {
                            n
                        } else {
                            unreachable!()
                        }
                    }
                    None => unreachable!(),
                };
                code.push(Instr::from(CutInstruction::GetLevel(Reg::Y(n))));
            }
        }
        // code.push(Instr::from(ControlInstruction::Allocate(ys.len())));
    }
    let mut shift = 0;
    if let Some(term) = head {
        shift = cmp::max(
            term.arity(),
            body.as_ref().map(|terms| terms[0].arity()).unwrap_or(0),
        );
        // eprintln!("shift-in: {}", shift);
        shift = compile_term::<FactInstruction>(
            code,
            shift,
            &singletons,
            &mut bindings,
            false,
            &term,
        );
        // eprintln!("shift-out: {}", shift);
        if body.is_none() {
            // code.push(FactInstruction::control(term).unwrap());
            code.push(Instr::from(ControlInstruction::Proceed));
        }
    }
    // eprintln!("bindings: {:?}", bindings);
    if let Some(ref terms) = body {
        let len = terms.len();
        let has_neck_cut = match terms.get(0).unwrap() {
            Term::Atomic(Constant::Atom(sym)) if *sym == "!" => {
                code.push(Instr::from(CutInstruction::NeckCut));
                true
            }
            _ => false,
        };
        let mut skip_once = has_neck_cut;
        for term in terms[..len - 1].iter() {
            if skip_once {
                skip_once = false;
                continue;
            }
            compile_term::<QueryInstruction>(
                code,
                shift,
                &singletons,
                &mut bindings,
                false,
                term,
            );
            shift = 0;
            bindings.retain(|b| if let Reg::X(_) = b.0 { false } else { true });
            match term {
                Term::Atomic(Constant::Atom(sym)) if *sym == "!" => (),
                _ => match QueryInstruction::control(term) {
                    Some(instr) => code.push(instr),
                    None => panic!("Unexpected term: {:?}", term),
                },
            }
        }
        let term = terms.last().unwrap();
        compile_term::<QueryInstruction>(
            code,
            shift,
            &singletons,
            &mut bindings,
            true,
            term,
        );
        // shift = 0;
        // bindings.retain(|b| if let Reg::X(_) = b.0 { false } else { true });
        let pi = clause::Pi(term.name().unwrap(), term.arity());
        if has_neck_cut {
            if len > 2 {
                code.push(Instr::from(ControlInstruction::Deallocate));
            }
        } else if len > 1 {
            code.push(Instr::from(ControlInstruction::Deallocate));
        }
        // code.push(Instr::from(ControlInstruction::Call(pi)));
        match term {
            Term::Atomic(Constant::Atom(sym)) if *sym == "!" => {
                code.push(Instr::from(ControlInstruction::Proceed))
            }
            _ => code.push(Instr::from(ControlInstruction::Execute(pi))),
        }
    }
    // if body.is_some() {
    //     code.push(Instr::from(ControlInstruction::Deallocate));
    // }
}

// FIXME: The query isn't compiled correctly.
pub fn compile_predicates<'sym>(
    clauses: &[Clause<'sym>],
) -> (Vec<clause::Pi<'sym>>, Vec<Code<'sym>>) {
    let predicates = clause::gather_predicates(&clauses);
    let mut pis = Vec::new();
    let mut codes = Vec::new();
    for predicate in predicates {
        let clause = predicate.first().unwrap();
        pis.push(clause::Pi(clause.name().unwrap(), clause.arity()));
        let mut code = Code::new();
        // FIXME: The instruction `BlockCut` should be added only to predicate
        // that contains a cut.
        code.push(Instr::from(CutInstruction::BlockCut));
        if predicate.len() == 1 {
            compile_clause(&mut code, clause);
        } else {
            let mut choice = code.len();
            code.push(Instr::from(ChoiceInstruction::TryMeElse(0)));
            let len = predicate.len();
            for clause in predicate[..len - 1].iter() {
                // let len = code.len();
                compile_clause(&mut code, clause);
                let jump = code.len() - choice;
                match &mut code[choice] {
                    Instr::Choice(ChoiceInstruction::RetryMeElse(
                        ref mut i,
                    ))
                    | Instr::Choice(ChoiceInstruction::TryMeElse(ref mut i)) => {
                        *i = jump;
                    }
                    _ => unreachable!(),
                }
                choice = code.len();
                code.push(Instr::from(ChoiceInstruction::RetryMeElse(0)));
            }
            match code.last_mut().unwrap() {
                Instr::Choice(ref mut choice) => {
                    *choice = ChoiceInstruction::TrustMe
                }
                _ => unreachable!(),
            }
            compile_clause(&mut code, predicate.last().unwrap());
        }
        codes.push(code);
    }
    (pis, codes)
}

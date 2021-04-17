// TODO: Rewrite this module.
use prolog_parser::{Constant, Sym, Term};

mod fact_instruction;
mod query_instruction;

use crate::clause;
use crate::clause::Clause;
use crate::instructions::{
    ChoiceInstruction, ControlInstruction, FactInstruction, Instr,
    QueryInstruction, Reg,
};
use crate::machine::Code;

use std::collections::{HashMap, HashSet};
use std::mem;
use std::vec;

#[derive(Debug, Clone)]
pub enum TermRef<'term, 'sym: 'term> {
    // Is argument and which, register number and type.
    AnonVar(Option<usize>, Reg),
    Compound(Option<usize>, Reg, Sym<'sym>, Vec<TermRef<'term, 'sym>>),
    Cons(
        Option<usize>,
        Reg,
        Box<TermRef<'term, 'sym>>,
        Box<TermRef<'term, 'sym>>,
    ),
    Atomic(Option<usize>, Reg, &'term Constant<'sym>),
    Var(Option<usize>, Reg, Sym<'sym>),
}

impl<'term, 'sym: 'term> TermRef<'term, 'sym> {
    pub(crate) fn symbol(&self) -> Option<Sym<'sym>> {
        match *self {
            TermRef::Compound(_, _, sym, ..) => Some(sym),
            TermRef::Atomic(_, _, Constant::Atom(sym)) => Some(*sym),
            TermRef::Var(_, _, sym) => Some(sym),
            _ => None,
        }
    }

    pub(crate) fn register(&mut self) -> Reg {
        match *self {
            TermRef::AnonVar(_, ref reg_type) => reg_type.clone(),
            TermRef::Compound(_, ref reg_type, ..) => reg_type.clone(),
            TermRef::Cons(_, ref reg_type, ..) => reg_type.clone(),
            TermRef::Atomic(_, ref reg_type, ..) => reg_type.clone(),
            TermRef::Var(_, ref reg_type, ..) => reg_type.clone(),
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
    pub(crate) fn allocate_registers(&mut self, ys: &[Sym<'sym>]) {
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
                                if let TermRef::Var(_, ref mut reg, sym) = arg {
                                    match ys.iter().position(|s| s == sym) {
                                        Some(i) => *reg = Reg::Y(i),
                                        None => {
                                            let i = *vbindings
                                                .entry(*sym)
                                                .or_insert(idx);
                                            *reg = Reg::X(i);
                                            if i == idx {
                                                idx += 1;
                                            }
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
                } else if let TermRef::Var(_, ref mut reg, sym) = term_ref {
                    match ys.iter().position(|s| s == sym) {
                        Some(i) => *reg = Reg::Y(i),
                        None => {
                            let i = *vbindings.entry(*sym).or_insert(idx);
                            *reg = Reg::X(i);
                            if i == idx {
                                idx += 1;
                            }
                        }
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
        Term::Cons(..) => (),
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
    fn value(i: Reg) -> Instr<'sym>;
    fn variable(i: Reg) -> Instr<'sym>;

    fn arg_value(n: Reg, i: usize) -> Instr<'sym>;
    fn arg_variable(n: Reg, i: usize) -> Instr<'sym>;

    fn control(term: &'term Term<'sym>) -> Option<Instr<'sym>>;
}

fn argument_to_instr<'term, 'sym: 'term, T>(
    term: &TermRef<'term, 'sym>,
    bindings: &mut HashSet<Reg>,
) -> Instr<'sym>
where
    T: TermCompilation<'term, 'sym>,
{
    match *term {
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
        ref term => panic!("Unexpected term: {:?}", term),
    }
}

pub fn compile_term<'term, 'sym: 'term, T>(
    code: &mut Code<'sym>,
    ys: &[Sym<'sym>],
    bindings: &mut HashSet<Reg>,
    term: &'term Term<'sym>,
) where
    T: TermCompilation<'term, 'sym>,
{
    let mut term_ref = TermRef::from(term);
    term_ref.allocate_registers(ys);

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
                    code.push(argument_to_instr::<T>(arg, bindings));
                }
            }
            // Likely wrong.
            // TermRef::AnonVar(Some(i), n) => code.push(T::arg_variable(n, i)),
            TermRef::Var(Some(i), n, ..) => {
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
}

// TODO: Put this in `Term<'_>`.
pub fn unfold_by_str<'term, 'sym: 'term>(
    mut t: &'term Term<'sym>,
    s: &str,
) -> Vec<&'term Term<'sym>> {
    let mut ts = Vec::new();
    while let Term::Compound(sym, args) = t {
        if *sym == s && args.len() == 2 {
            ts.push(&args[0]);
            t = &args[1];
        } else {
            break;
        }
    }
    ts.push(t);
    ts
}

pub fn compile_clause<'clause, 'sym: 'clause>(
    code: &mut Code<'sym>,
    clause: &'clause Clause<'sym>,
) {
    let (head, body) = match clause {
        Clause::Fact(term) => match term {
            Term::Compound(sym, args) if *sym == "?-" && args.len() == 1 => {
                let term = args.first().unwrap();
                (None, Some(unfold_by_str(term, ",")))
            }
            _ => (Some(term), None),
        },
        Clause::Rule(head, body) => (Some(head), Some(body.iter().collect())),
    };
    let mut ys: Vec<Sym> = Vec::new();
    // let mut variables: Vec<Sym> = Vec::new();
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
            term_pre_order_tree_walk(
                &mut |term: &Term<'sym>| match term {
                    Term::Var(sym) => body_vs.push(*sym),
                    _ => (),
                },
                goal,
            );
            body_vss.push(body_vs);
        }
    }
    // eprintln!("Head: {:?}", head_vs);
    // eprintln!("Body: {:?}", body_vss);
    let body_len = body_vss.len();
    if body_len > 0 {
        for vs in [&head_vs, &body_vss[0]].iter() {
            vs.iter().for_each(|v| {
                if !ys.contains(v) {
                    body_vss.iter().skip(1).any(|body_vs| {
                        if body_vs.contains(v) {
                            ys.push(v);
                            true
                        } else {
                            false
                        }
                    });
                }
            });
        }
        for i in 1..body_len {
            body_vss[i].iter().for_each(|v| {
                if !ys.contains(v) {
                    body_vss.iter().skip(i + 1).any(|body_vs| {
                        if body_vs.contains(v) {
                            ys.push(v);
                            true
                        } else {
                            false
                        }
                    });
                }
            });
        }
    }
    // eprintln!("Variables: {:?}", ys);
    let mut bindings = HashSet::new();
    if body.is_some() {
        code.push(Instr::from(ControlInstruction::Allocate(ys.len())));
    }
    if let Some(term) = head {
        compile_term::<FactInstruction>(code, &ys, &mut bindings, term);
        if body.is_none() {
            code.push(FactInstruction::control(term).unwrap());
        }
    }
    if let Some(ref terms) = body {
        for term in terms.iter() {
            compile_term::<QueryInstruction>(code, &ys, &mut bindings, term);
            match QueryInstruction::control(term) {
                Some(instr) => code.push(instr),
                None => panic!("Unexpected term: {:?}", term),
            }
        }
    }
    if body.is_some() {
        code.push(Instr::from(ControlInstruction::Deallocate));
    }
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
        pis.push(clause::Pi(clause.name(), clause.arity()));
        let mut code = Code::new();
        if predicate.len() == 1 {
            compile_clause(&mut code, clause);
        } else {
            let mut choice = 0;
            code.push(Instr::from(ChoiceInstruction::TryMeElse(0)));
            let len = predicate.len();
            for clause in predicate[..len - 1].iter() {
                let len = code.len();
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
